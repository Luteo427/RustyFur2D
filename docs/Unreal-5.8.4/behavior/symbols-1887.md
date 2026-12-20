# Записи 1886001–1887000

[По модулям](README.md) · [Предыдущий том](symbols-1886.md) · [Следующий том](symbols-1888.md)

<a id="sym-1886001"></a>

## google::protobuf::ExtensionRangeOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14308 · function

```
void google::protobuf::ExtensionRangeOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 14308–14327

```
14309 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
14310 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14311 Если (message_arena == nullptr)
14312   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
14315 Если (value != nullptr)
14316   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
14317   Если (message_arena != submessage_arena)
14318     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
14320   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14321 Иначе
14322   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
14325 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886002"></a>

## google::protobuf::ExtensionRangeOptions::has_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14330 · function

```
bool google::protobuf::ExtensionRangeOptions::has_verification() const
```

AST · строки 14330–14333

```
14331 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
14332 Возвращает value
```

<a id="sym-1886003"></a>

## google::protobuf::ExtensionRangeOptions::clear_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14334 · function

```
void google::protobuf::ExtensionRangeOptions::clear_verification()
```

AST · строки 14334–14338

```
14335 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14336 Записывает в _impl_.verification_ значение 1
14337 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886004"></a>

## google::protobuf::ExtensionRangeOptions::verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14339 · function

```
::google::protobuf::ExtensionRangeOptions_VerificationState google::protobuf::ExtensionRangeOptions::verification() const
```

Возвращает результат _internal_verification без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14339–14342

```
14341 Возвращает _internal_verification()
```

<a id="sym-1886005"></a>

## google::protobuf::ExtensionRangeOptions::set_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14343 · function

```
void google::protobuf::ExtensionRangeOptions::set_verification(::google::protobuf::ExtensionRangeOptions_VerificationState value)
```

AST · строки 14343–14347

```
14344 Вызывает _internal_set_verification(value)
14345 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886006"></a>

## google::protobuf::ExtensionRangeOptions::_internal_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14348 · function

```
::google::protobuf::ExtensionRangeOptions_VerificationState google::protobuf::ExtensionRangeOptions::_internal_verification() const
```

AST · строки 14348–14351

```
14349 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14350 Возвращает static_cast<::google::protobuf::ExtensionRangeOptions_VerificationState>(_impl_.verification_)
```

<a id="sym-1886007"></a>

## google::protobuf::ExtensionRangeOptions::_internal_set_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14352 · function

```
void google::protobuf::ExtensionRangeOptions::_internal_set_verification(::google::protobuf::ExtensionRangeOptions_VerificationState value)
```

AST · строки 14352–14358

```
14353 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14355 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::ExtensionRangeOptions_VerificationState_internal_data_))
14357 Записывает в _impl_.verification_ значение value
```

<a id="sym-1886008"></a>

## google::protobuf::FieldDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14365 · function

```
bool google::protobuf::FieldDescriptorProto::has_name() const
```

AST · строки 14365–14368

```
14366 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
14367 Возвращает value
```

<a id="sym-1886009"></a>

## google::protobuf::FieldDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14369 · function

```
void google::protobuf::FieldDescriptorProto::clear_name()
```

AST · строки 14369–14373

```
14370 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14371 Вызывает _impl_.name_.ClearToEmpty()
14372 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886010"></a>

## google::protobuf::FieldDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14374 · function

```
const std::string & google::protobuf::FieldDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14374–14378

```
14377 Возвращает _internal_name()
```

<a id="sym-1886011"></a>

## google::protobuf::FieldDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14380 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 14380–14385

```
14381 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14382 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14383 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886012"></a>

## google::protobuf::FieldDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14386 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_name()
```

Границы Ctags · строки 14386–14391

```
14388 Объявляет — std::string* _s = _internal_mutable_name();
14390 Возвращает _s
```

<a id="sym-1886013"></a>

## google::protobuf::FieldDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14392 · function

```
const std::string & google::protobuf::FieldDescriptorProto::_internal_name() const
```

Границы Ctags · строки 14392–14395

```
14393 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14394 Возвращает _impl_.name_.Get()
```

<a id="sym-1886014"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14396 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 14396–14400

```
14397 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14398 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14399 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886015"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14401 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 14401–14405

```
14402 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14403 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14404 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886016"></a>

## google::protobuf::FieldDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14406 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_name()
```

Границы Ctags · строки 14406–14418

```
14407 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14409 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
14410   Возвращает nullptr
14412 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
14413 Объявляет — auto* released = _impl_.name_.Release();
14414 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
14415   Вызывает _impl_.name_.Set("", GetArena())
14417 Возвращает released
```

<a id="sym-1886017"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14419 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 14419–14431

```
14420 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14421 Если (value != nullptr)
14422   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14423 Иначе
14424   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
14426 Вызывает _impl_.name_.SetAllocated(value, GetArena())
14427 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
14428   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886018"></a>

## google::protobuf::FieldDescriptorProto::has_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14434 · function

```
bool google::protobuf::FieldDescriptorProto::has_number() const
```

AST · строки 14434–14437

```
14435 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000040u) != 0;
14436 Возвращает value
```

<a id="sym-1886019"></a>

## google::protobuf::FieldDescriptorProto::clear_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14438 · function

```
void google::protobuf::FieldDescriptorProto::clear_number()
```

AST · строки 14438–14442

```
14439 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14440 Записывает в _impl_.number_ значение 0
14441 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-1886020"></a>

## google::protobuf::FieldDescriptorProto::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14443 · function

```
::int32_t google::protobuf::FieldDescriptorProto::number() const
```

Возвращает результат _internal_number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14443–14446

```
14445 Возвращает _internal_number()
```

<a id="sym-1886021"></a>

## google::protobuf::FieldDescriptorProto::set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14447 · function

```
void google::protobuf::FieldDescriptorProto::set_number(::int32_t value)
```

AST · строки 14447–14451

```
14448 Вызывает _internal_set_number(value)
14449 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
```

<a id="sym-1886022"></a>

## google::protobuf::FieldDescriptorProto::_internal_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14452 · function

```
::int32_t google::protobuf::FieldDescriptorProto::_internal_number() const
```

AST · строки 14452–14455

```
14453 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14454 Возвращает _impl_.number_
```

<a id="sym-1886023"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14456 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_number(::int32_t value)
```

AST · строки 14456–14459

```
14457 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14458 Записывает в _impl_.number_ значение value
```

<a id="sym-1886024"></a>

## google::protobuf::FieldDescriptorProto::has_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14462 · function

```
bool google::protobuf::FieldDescriptorProto::has_label() const
```

AST · строки 14462–14465

```
14463 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000200u) != 0;
14464 Возвращает value
```

<a id="sym-1886025"></a>

## google::protobuf::FieldDescriptorProto::clear_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14466 · function

```
void google::protobuf::FieldDescriptorProto::clear_label()
```

AST · строки 14466–14470

```
14467 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14468 Записывает в _impl_.label_ значение 1
14469 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000200u
```

<a id="sym-1886026"></a>

## google::protobuf::FieldDescriptorProto::label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14471 · function

```
::google::protobuf::FieldDescriptorProto_Label google::protobuf::FieldDescriptorProto::label() const
```

Возвращает результат _internal_label без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14471–14474

```
14473 Возвращает _internal_label()
```

<a id="sym-1886027"></a>

## google::protobuf::FieldDescriptorProto::set_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14475 · function

```
void google::protobuf::FieldDescriptorProto::set_label(::google::protobuf::FieldDescriptorProto_Label value)
```

AST · строки 14475–14479

```
14476 Вызывает _internal_set_label(value)
14477 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
```

<a id="sym-1886028"></a>

## google::protobuf::FieldDescriptorProto::_internal_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14480 · function

```
::google::protobuf::FieldDescriptorProto_Label google::protobuf::FieldDescriptorProto::_internal_label() const
```

AST · строки 14480–14483

```
14481 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14482 Возвращает static_cast<::google::protobuf::FieldDescriptorProto_Label>(_impl_.label_)
```

<a id="sym-1886029"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14484 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_label(::google::protobuf::FieldDescriptorProto_Label value)
```

AST · строки 14484–14490

```
14485 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14487 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldDescriptorProto_Label_internal_data_))
14489 Записывает в _impl_.label_ значение value
```

<a id="sym-1886030"></a>

## google::protobuf::FieldDescriptorProto::has_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14493 · function

```
bool google::protobuf::FieldDescriptorProto::has_type() const
```

AST · строки 14493–14496

```
14494 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000400u) != 0;
14495 Возвращает value
```

<a id="sym-1886031"></a>

## google::protobuf::FieldDescriptorProto::clear_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14497 · function

```
void google::protobuf::FieldDescriptorProto::clear_type()
```

AST · строки 14497–14501

```
14498 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14499 Записывает в _impl_.type_ значение 1
14500 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
```

<a id="sym-1886032"></a>

## google::protobuf::FieldDescriptorProto::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14502 · function

```
::google::protobuf::FieldDescriptorProto_Type google::protobuf::FieldDescriptorProto::type() const
```

Возвращает результат _internal_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14502–14505

```
14504 Возвращает _internal_type()
```

<a id="sym-1886033"></a>

## google::protobuf::FieldDescriptorProto::set_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14506 · function

```
void google::protobuf::FieldDescriptorProto::set_type(::google::protobuf::FieldDescriptorProto_Type value)
```

AST · строки 14506–14510

```
14507 Вызывает _internal_set_type(value)
14508 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000400u
```

<a id="sym-1886034"></a>

## google::protobuf::FieldDescriptorProto::_internal_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14511 · function

```
::google::protobuf::FieldDescriptorProto_Type google::protobuf::FieldDescriptorProto::_internal_type() const
```

AST · строки 14511–14514

```
14512 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14513 Возвращает static_cast<::google::protobuf::FieldDescriptorProto_Type>(_impl_.type_)
```

<a id="sym-1886035"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14515 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_type(::google::protobuf::FieldDescriptorProto_Type value)
```

AST · строки 14515–14521

```
14516 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14518 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldDescriptorProto_Type_internal_data_))
14520 Записывает в _impl_.type_ значение value
```

<a id="sym-1886036"></a>

## google::protobuf::FieldDescriptorProto::has_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14524 · function

```
bool google::protobuf::FieldDescriptorProto::has_type_name() const
```

AST · строки 14524–14527

```
14525 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
14526 Возвращает value
```

<a id="sym-1886037"></a>

## google::protobuf::FieldDescriptorProto::clear_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14528 · function

```
void google::protobuf::FieldDescriptorProto::clear_type_name()
```

AST · строки 14528–14532

```
14529 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14530 Вызывает _impl_.type_name_.ClearToEmpty()
14531 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886038"></a>

## google::protobuf::FieldDescriptorProto::type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14533 · function

```
const std::string & google::protobuf::FieldDescriptorProto::type_name() const
```

Возвращает результат _internal_type_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14533–14537

```
14536 Возвращает _internal_type_name()
```

<a id="sym-1886039"></a>

## google::protobuf::FieldDescriptorProto::set_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14539 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldDescriptorProto::set_type_name(Arg_ && arg,Args_...args)
```

AST · строки 14539–14544

```
14540 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14541 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
14542 Вызывает _impl_.type_name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886040"></a>

## google::protobuf::FieldDescriptorProto::mutable_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14545 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_type_name()
```

Границы Ctags · строки 14545–14550

```
14547 Объявляет — std::string* _s = _internal_mutable_type_name();
14549 Возвращает _s
```

<a id="sym-1886041"></a>

## google::protobuf::FieldDescriptorProto::_internal_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14551 · function

```
const std::string & google::protobuf::FieldDescriptorProto::_internal_type_name() const
```

Границы Ctags · строки 14551–14554

```
14552 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14553 Возвращает _impl_.type_name_.Get()
```

<a id="sym-1886042"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14555 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_type_name(const std::string & value)
```

AST · строки 14555–14559

```
14556 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14557 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
14558 Вызывает _impl_.type_name_.Set(value, GetArena())
```

<a id="sym-1886043"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14560 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_type_name()
```

Границы Ctags · строки 14560–14564

```
14561 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14562 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
14563 Возвращает _impl_.type_name_.Mutable( GetArena())
```

<a id="sym-1886044"></a>

## google::protobuf::FieldDescriptorProto::release_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14565 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_type_name()
```

Границы Ctags · строки 14565–14577

```
14566 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14568 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
14569   Возвращает nullptr
14571 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
14572 Объявляет — auto* released = _impl_.type_name_.Release();
14573 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
14574   Вызывает _impl_.type_name_.Set("", GetArena())
14576 Возвращает released
```

<a id="sym-1886045"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14578 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_type_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 14578–14590

```
14579 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14580 Если (value != nullptr)
14581   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
14582 Иначе
14583   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
14585 Вызывает _impl_.type_name_.SetAllocated(value, GetArena())
14586 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.type_name_.IsDefault())
14587   Вызывает _impl_.type_name_.Set("", GetArena())
```

<a id="sym-1886046"></a>

## google::protobuf::FieldDescriptorProto::has_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14593 · function

```
bool google::protobuf::FieldDescriptorProto::has_extendee() const
```

AST · строки 14593–14596

```
14594 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
14595 Возвращает value
```

<a id="sym-1886047"></a>

## google::protobuf::FieldDescriptorProto::clear_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14597 · function

```
void google::protobuf::FieldDescriptorProto::clear_extendee()
```

AST · строки 14597–14601

```
14598 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14599 Вызывает _impl_.extendee_.ClearToEmpty()
14600 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886048"></a>

## google::protobuf::FieldDescriptorProto::extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14602 · function

```
const std::string & google::protobuf::FieldDescriptorProto::extendee() const
```

Возвращает результат _internal_extendee без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14602–14606

```
14605 Возвращает _internal_extendee()
```

<a id="sym-1886049"></a>

## google::protobuf::FieldDescriptorProto::set_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14608 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldDescriptorProto::set_extendee(Arg_ && arg,Args_...args)
```

AST · строки 14608–14613

```
14609 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14610 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
14611 Вызывает _impl_.extendee_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886050"></a>

## google::protobuf::FieldDescriptorProto::mutable_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14614 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_extendee()
```

Границы Ctags · строки 14614–14619

```
14616 Объявляет — std::string* _s = _internal_mutable_extendee();
14618 Возвращает _s
```

<a id="sym-1886051"></a>

## google::protobuf::FieldDescriptorProto::_internal_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14620 · function

```
const std::string & google::protobuf::FieldDescriptorProto::_internal_extendee() const
```

Границы Ctags · строки 14620–14623

```
14621 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14622 Возвращает _impl_.extendee_.Get()
```

<a id="sym-1886052"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14624 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_extendee(const std::string & value)
```

AST · строки 14624–14628

```
14625 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14626 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
14627 Вызывает _impl_.extendee_.Set(value, GetArena())
```

<a id="sym-1886053"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14629 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_extendee()
```

Границы Ctags · строки 14629–14633

```
14630 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14631 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
14632 Возвращает _impl_.extendee_.Mutable( GetArena())
```

<a id="sym-1886054"></a>

## google::protobuf::FieldDescriptorProto::release_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14634 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_extendee()
```

Границы Ctags · строки 14634–14646

```
14635 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14637 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
14638   Возвращает nullptr
14640 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
14641 Объявляет — auto* released = _impl_.extendee_.Release();
14642 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
14643   Вызывает _impl_.extendee_.Set("", GetArena())
14645 Возвращает released
```

<a id="sym-1886055"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14647 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_extendee(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 14647–14659

```
14648 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14649 Если (value != nullptr)
14650   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
14651 Иначе
14652   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
14654 Вызывает _impl_.extendee_.SetAllocated(value, GetArena())
14655 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.extendee_.IsDefault())
14656   Вызывает _impl_.extendee_.Set("", GetArena())
```

<a id="sym-1886056"></a>

## google::protobuf::FieldDescriptorProto::has_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14662 · function

```
bool google::protobuf::FieldDescriptorProto::has_default_value() const
```

AST · строки 14662–14665

```
14663 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
14664 Возвращает value
```

<a id="sym-1886057"></a>

## google::protobuf::FieldDescriptorProto::clear_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14666 · function

```
void google::protobuf::FieldDescriptorProto::clear_default_value()
```

AST · строки 14666–14670

```
14667 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14668 Вызывает _impl_.default_value_.ClearToEmpty()
14669 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886058"></a>

## google::protobuf::FieldDescriptorProto::default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14671 · function

```
const std::string & google::protobuf::FieldDescriptorProto::default_value() const
```

Возвращает результат _internal_default_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14671–14675

```
14674 Возвращает _internal_default_value()
```

<a id="sym-1886059"></a>

## google::protobuf::FieldDescriptorProto::set_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14677 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldDescriptorProto::set_default_value(Arg_ && arg,Args_...args)
```

AST · строки 14677–14682

```
14678 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14679 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
14680 Вызывает _impl_.default_value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886060"></a>

## google::protobuf::FieldDescriptorProto::mutable_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14683 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_default_value()
```

Границы Ctags · строки 14683–14688

```
14685 Объявляет — std::string* _s = _internal_mutable_default_value();
14687 Возвращает _s
```

<a id="sym-1886061"></a>

## google::protobuf::FieldDescriptorProto::_internal_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14689 · function

```
const std::string & google::protobuf::FieldDescriptorProto::_internal_default_value() const
```

Границы Ctags · строки 14689–14692

```
14690 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14691 Возвращает _impl_.default_value_.Get()
```

<a id="sym-1886062"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14693 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_default_value(const std::string & value)
```

AST · строки 14693–14697

```
14694 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14695 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
14696 Вызывает _impl_.default_value_.Set(value, GetArena())
```

<a id="sym-1886063"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14698 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_default_value()
```

Границы Ctags · строки 14698–14702

```
14699 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14700 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
14701 Возвращает _impl_.default_value_.Mutable( GetArena())
```

<a id="sym-1886064"></a>

## google::protobuf::FieldDescriptorProto::release_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14703 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_default_value()
```

Границы Ctags · строки 14703–14715

```
14704 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14706 Если ((_impl_._has_bits_[0] & 0x00000008u) == 0)
14707   Возвращает nullptr
14709 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
14710 Объявляет — auto* released = _impl_.default_value_.Release();
14711 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
14712   Вызывает _impl_.default_value_.Set("", GetArena())
14714 Возвращает released
```

<a id="sym-1886065"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14716 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_default_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 14716–14728

```
14717 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14718 Если (value != nullptr)
14719   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
14720 Иначе
14721   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
14723 Вызывает _impl_.default_value_.SetAllocated(value, GetArena())
14724 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.default_value_.IsDefault())
14725   Вызывает _impl_.default_value_.Set("", GetArena())
```

<a id="sym-1886066"></a>

## google::protobuf::FieldDescriptorProto::has_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14731 · function

```
bool google::protobuf::FieldDescriptorProto::has_oneof_index() const
```

AST · строки 14731–14734

```
14732 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000080u) != 0;
14733 Возвращает value
```

<a id="sym-1886067"></a>

## google::protobuf::FieldDescriptorProto::clear_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14735 · function

```
void google::protobuf::FieldDescriptorProto::clear_oneof_index()
```

AST · строки 14735–14739

```
14736 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14737 Записывает в _impl_.oneof_index_ значение 0
14738 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000080u
```

<a id="sym-1886068"></a>

## google::protobuf::FieldDescriptorProto::oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14740 · function

```
::int32_t google::protobuf::FieldDescriptorProto::oneof_index() const
```

Возвращает результат _internal_oneof_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14740–14743

```
14742 Возвращает _internal_oneof_index()
```

<a id="sym-1886069"></a>

## google::protobuf::FieldDescriptorProto::set_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14744 · function

```
void google::protobuf::FieldDescriptorProto::set_oneof_index(::int32_t value)
```

AST · строки 14744–14748

```
14745 Вызывает _internal_set_oneof_index(value)
14746 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
```

<a id="sym-1886070"></a>

## google::protobuf::FieldDescriptorProto::_internal_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14749 · function

```
::int32_t google::protobuf::FieldDescriptorProto::_internal_oneof_index() const
```

AST · строки 14749–14752

```
14750 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14751 Возвращает _impl_.oneof_index_
```

<a id="sym-1886071"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14753 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_oneof_index(::int32_t value)
```

AST · строки 14753–14756

```
14754 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14755 Записывает в _impl_.oneof_index_ значение value
```

<a id="sym-1886072"></a>

## google::protobuf::FieldDescriptorProto::has_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14759 · function

```
bool google::protobuf::FieldDescriptorProto::has_json_name() const
```

AST · строки 14759–14762

```
14760 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
14761 Возвращает value
```

<a id="sym-1886073"></a>

## google::protobuf::FieldDescriptorProto::clear_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14763 · function

```
void google::protobuf::FieldDescriptorProto::clear_json_name()
```

AST · строки 14763–14767

```
14764 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14765 Вызывает _impl_.json_name_.ClearToEmpty()
14766 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886074"></a>

## google::protobuf::FieldDescriptorProto::json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14768 · function

```
const std::string & google::protobuf::FieldDescriptorProto::json_name() const
```

Возвращает результат _internal_json_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14768–14772

```
14771 Возвращает _internal_json_name()
```

<a id="sym-1886075"></a>

## google::protobuf::FieldDescriptorProto::set_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14774 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldDescriptorProto::set_json_name(Arg_ && arg,Args_...args)
```

AST · строки 14774–14779

```
14775 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14776 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
14777 Вызывает _impl_.json_name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886076"></a>

## google::protobuf::FieldDescriptorProto::mutable_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14780 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_json_name()
```

Границы Ctags · строки 14780–14785

```
14782 Объявляет — std::string* _s = _internal_mutable_json_name();
14784 Возвращает _s
```

<a id="sym-1886077"></a>

## google::protobuf::FieldDescriptorProto::_internal_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14786 · function

```
const std::string & google::protobuf::FieldDescriptorProto::_internal_json_name() const
```

Границы Ctags · строки 14786–14789

```
14787 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14788 Возвращает _impl_.json_name_.Get()
```

<a id="sym-1886078"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14790 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_json_name(const std::string & value)
```

AST · строки 14790–14794

```
14791 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14792 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
14793 Вызывает _impl_.json_name_.Set(value, GetArena())
```

<a id="sym-1886079"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14795 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_json_name()
```

Границы Ctags · строки 14795–14799

```
14796 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14797 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
14798 Возвращает _impl_.json_name_.Mutable( GetArena())
```

<a id="sym-1886080"></a>

## google::protobuf::FieldDescriptorProto::release_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14800 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_json_name()
```

Границы Ctags · строки 14800–14812

```
14801 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14803 Если ((_impl_._has_bits_[0] & 0x00000010u) == 0)
14804   Возвращает nullptr
14806 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
14807 Объявляет — auto* released = _impl_.json_name_.Release();
14808 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
14809   Вызывает _impl_.json_name_.Set("", GetArena())
14811 Возвращает released
```

<a id="sym-1886081"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14813 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_json_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 14813–14825

```
14814 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14815 Если (value != nullptr)
14816   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
14817 Иначе
14818   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
14820 Вызывает _impl_.json_name_.SetAllocated(value, GetArena())
14821 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.json_name_.IsDefault())
14822   Вызывает _impl_.json_name_.Set("", GetArena())
```

<a id="sym-1886082"></a>

## google::protobuf::FieldDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14828 · function

```
bool google::protobuf::FieldDescriptorProto::has_options() const
```

AST · строки 14828–14832

```
14829 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
14830 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
14831 Возвращает value
```

<a id="sym-1886083"></a>

## google::protobuf::FieldDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14833 · function

```
void google::protobuf::FieldDescriptorProto::clear_options()
```

AST · строки 14833–14837

```
14834 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14835 Если (_impl_.options_ != nullptr)
14835   Вызывает _impl_.options_->Clear()
14836 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886084"></a>

## google::protobuf::FieldDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14838 · function

```
const::google::protobuf::FieldOptions & google::protobuf::FieldDescriptorProto::_internal_options() const
```

Границы Ctags · строки 14838–14842

```
14839 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14840 Объявляет — const ::google::protobuf::FieldOptions* p = _impl_.options_;
14841 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FieldOptions&>(::google::protobuf::_FieldOptions_default_instance_)
```

<a id="sym-1886085"></a>

## google::protobuf::FieldDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14843 · function

```
const::google::protobuf::FieldOptions & google::protobuf::FieldDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14843–14846

```
14845 Возвращает _internal_options()
```

<a id="sym-1886086"></a>

## google::protobuf::FieldDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14847 · function

```
void google::protobuf::FieldDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::FieldOptions * PROTOBUF_NULLABLE value)
```

AST · строки 14847–14860

```
14849 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14850 Если (GetArena() == nullptr)
14851   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
14853 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::FieldOptions*>(value)
14854 Если (value != nullptr)
14855   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
14856 Иначе
14857   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886087"></a>

## google::protobuf::FieldDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14861 · function

```
::google::protobuf::FieldOptions * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::release_options()
```

Границы Ctags · строки 14861–14879

```
14862 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14864 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
14865 Объявляет — ::google::protobuf::FieldOptions* released = _impl_.options_;
14866 Записывает в _impl_.options_ значение nullptr
14867 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
14868   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
14869   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
14870   Если (GetArena() == nullptr)
14871     Операция — delete old
14873 Иначе
14874   Если (GetArena() != nullptr)
14875     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
14878 Возвращает released
```

<a id="sym-1886088"></a>

## google::protobuf::FieldDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14880 · function

```
::google::protobuf::FieldOptions * PROTOBUF_NULLABLE google::protobuf::FieldDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 14880–14888

```
14881 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14884 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
14885 Объявляет — ::google::protobuf::FieldOptions* temp = _impl_.options_;
14886 Записывает в _impl_.options_ значение nullptr
14887 Возвращает temp
```

<a id="sym-1886089"></a>

## google::protobuf::FieldDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14889 · function

```
::google::protobuf::FieldOptions * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 14889–14896

```
14890 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14891 Если (_impl_.options_ == nullptr)
14892   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FieldOptions>(GetArena());
14893   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::FieldOptions*>(p)
14895 Возвращает _impl_.options_
```

<a id="sym-1886090"></a>

## google::protobuf::FieldDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14897 · function

```
::google::protobuf::FieldOptions * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto::mutable_options()
```

Границы Ctags · строки 14897–14903

```
14899 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
14900 Объявляет — ::google::protobuf::FieldOptions* _msg = _internal_mutable_options();
14902 Возвращает _msg
```

<a id="sym-1886091"></a>

## google::protobuf::FieldDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14904 · function

```
void google::protobuf::FieldDescriptorProto::set_allocated_options(::google::protobuf::FieldOptions * PROTOBUF_NULLABLE value)
```

AST · строки 14904–14923

```
14905 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
14906 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14907 Если (message_arena == nullptr)
14908   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
14911 Если (value != nullptr)
14912   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
14913   Если (message_arena != submessage_arena)
14914     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
14916   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
14917 Иначе
14918   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
14921 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::FieldOptions*>(value)
```

<a id="sym-1886092"></a>

## google::protobuf::FieldDescriptorProto::has_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14926 · function

```
bool google::protobuf::FieldDescriptorProto::has_proto3_optional() const
```

AST · строки 14926–14929

```
14927 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000100u) != 0;
14928 Возвращает value
```

<a id="sym-1886093"></a>

## google::protobuf::FieldDescriptorProto::clear_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14930 · function

```
void google::protobuf::FieldDescriptorProto::clear_proto3_optional()
```

AST · строки 14930–14934

```
14931 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14932 Записывает в _impl_.proto3_optional_ значение false
14933 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000100u
```

<a id="sym-1886094"></a>

## google::protobuf::FieldDescriptorProto::proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14935 · function

```
bool google::protobuf::FieldDescriptorProto::proto3_optional() const
```

Возвращает результат _internal_proto3_optional без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14935–14938

```
14937 Возвращает _internal_proto3_optional()
```

<a id="sym-1886095"></a>

## google::protobuf::FieldDescriptorProto::set_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14939 · function

```
void google::protobuf::FieldDescriptorProto::set_proto3_optional(bool value)
```

AST · строки 14939–14943

```
14940 Вызывает _internal_set_proto3_optional(value)
14941 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
```

<a id="sym-1886096"></a>

## google::protobuf::FieldDescriptorProto::_internal_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14944 · function

```
bool google::protobuf::FieldDescriptorProto::_internal_proto3_optional() const
```

AST · строки 14944–14947

```
14945 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14946 Возвращает _impl_.proto3_optional_
```

<a id="sym-1886097"></a>

## google::protobuf::FieldDescriptorProto::_internal_set_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14948 · function

```
void google::protobuf::FieldDescriptorProto::_internal_set_proto3_optional(bool value)
```

AST · строки 14948–14951

```
14949 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14950 Записывает в _impl_.proto3_optional_ значение value
```

<a id="sym-1886098"></a>

## google::protobuf::OneofDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14958 · function

```
bool google::protobuf::OneofDescriptorProto::has_name() const
```

AST · строки 14958–14961

```
14959 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
14960 Возвращает value
```

<a id="sym-1886099"></a>

## google::protobuf::OneofDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14962 · function

```
void google::protobuf::OneofDescriptorProto::clear_name()
```

AST · строки 14962–14966

```
14963 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14964 Вызывает _impl_.name_.ClearToEmpty()
14965 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886100"></a>

## google::protobuf::OneofDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14967 · function

```
const std::string & google::protobuf::OneofDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14967–14971

```
14970 Возвращает _internal_name()
```

<a id="sym-1886101"></a>

## google::protobuf::OneofDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14973 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::OneofDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 14973–14978

```
14974 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14975 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14976 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886102"></a>

## google::protobuf::OneofDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14979 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::OneofDescriptorProto::mutable_name()
```

Границы Ctags · строки 14979–14984

```
14981 Объявляет — std::string* _s = _internal_mutable_name();
14983 Возвращает _s
```

<a id="sym-1886103"></a>

## google::protobuf::OneofDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14985 · function

```
const std::string & google::protobuf::OneofDescriptorProto::_internal_name() const
```

Границы Ctags · строки 14985–14988

```
14986 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
14987 Возвращает _impl_.name_.Get()
```

<a id="sym-1886104"></a>

## google::protobuf::OneofDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14989 · function

```
void google::protobuf::OneofDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 14989–14993

```
14990 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14991 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14992 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886105"></a>

## google::protobuf::OneofDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14994 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::OneofDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 14994–14998

```
14995 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
14996 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
14997 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886106"></a>

## google::protobuf::OneofDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 14999 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::OneofDescriptorProto::release_name()
```

Границы Ctags · строки 14999–15011

```
15000 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15002 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
15003   Возвращает nullptr
15005 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15006 Объявляет — auto* released = _impl_.name_.Release();
15007 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
15008   Вызывает _impl_.name_.Set("", GetArena())
15010 Возвращает released
```

<a id="sym-1886107"></a>

## google::protobuf::OneofDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15012 · function

```
void google::protobuf::OneofDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 15012–15024

```
15013 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15014 Если (value != nullptr)
15015   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15016 Иначе
15017   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15019 Вызывает _impl_.name_.SetAllocated(value, GetArena())
15020 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
15021   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886108"></a>

## google::protobuf::OneofDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15027 · function

```
bool google::protobuf::OneofDescriptorProto::has_options() const
```

AST · строки 15027–15031

```
15028 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
15029 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
15030 Возвращает value
```

<a id="sym-1886109"></a>

## google::protobuf::OneofDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15032 · function

```
void google::protobuf::OneofDescriptorProto::clear_options()
```

AST · строки 15032–15036

```
15033 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15034 Если (_impl_.options_ != nullptr)
15034   Вызывает _impl_.options_->Clear()
15035 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886110"></a>

## google::protobuf::OneofDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15037 · function

```
const::google::protobuf::OneofOptions & google::protobuf::OneofDescriptorProto::_internal_options() const
```

Границы Ctags · строки 15037–15041

```
15038 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15039 Объявляет — const ::google::protobuf::OneofOptions* p = _impl_.options_;
15040 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::OneofOptions&>(::google::protobuf::_OneofOptions_default_instance_)
```

<a id="sym-1886111"></a>

## google::protobuf::OneofDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15042 · function

```
const::google::protobuf::OneofOptions & google::protobuf::OneofDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15042–15045

```
15044 Возвращает _internal_options()
```

<a id="sym-1886112"></a>

## google::protobuf::OneofDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15046 · function

```
void google::protobuf::OneofDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::OneofOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15046–15059

```
15048 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15049 Если (GetArena() == nullptr)
15050   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15052 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::OneofOptions*>(value)
15053 Если (value != nullptr)
15054   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15055 Иначе
15056   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886113"></a>

## google::protobuf::OneofDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15060 · function

```
::google::protobuf::OneofOptions * PROTOBUF_NULLABLE google::protobuf::OneofDescriptorProto::release_options()
```

Границы Ctags · строки 15060–15078

```
15061 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15063 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15064 Объявляет — ::google::protobuf::OneofOptions* released = _impl_.options_;
15065 Записывает в _impl_.options_ значение nullptr
15066 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
15067   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
15068   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15069   Если (GetArena() == nullptr)
15070     Операция — delete old
15072 Иначе
15073   Если (GetArena() != nullptr)
15074     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15077 Возвращает released
```

<a id="sym-1886114"></a>

## google::protobuf::OneofDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15079 · function

```
::google::protobuf::OneofOptions * PROTOBUF_NULLABLE google::protobuf::OneofDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 15079–15087

```
15080 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15083 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15084 Объявляет — ::google::protobuf::OneofOptions* temp = _impl_.options_;
15085 Записывает в _impl_.options_ значение nullptr
15086 Возвращает temp
```

<a id="sym-1886115"></a>

## google::protobuf::OneofDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15088 · function

```
::google::protobuf::OneofOptions * PROTOBUF_NONNULL google::protobuf::OneofDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 15088–15095

```
15089 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15090 Если (_impl_.options_ == nullptr)
15091   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::OneofOptions>(GetArena());
15092   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::OneofOptions*>(p)
15094 Возвращает _impl_.options_
```

<a id="sym-1886116"></a>

## google::protobuf::OneofDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15096 · function

```
::google::protobuf::OneofOptions * PROTOBUF_NONNULL google::protobuf::OneofDescriptorProto::mutable_options()
```

Границы Ctags · строки 15096–15102

```
15098 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15099 Объявляет — ::google::protobuf::OneofOptions* _msg = _internal_mutable_options();
15101 Возвращает _msg
```

<a id="sym-1886117"></a>

## google::protobuf::OneofDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15103 · function

```
void google::protobuf::OneofDescriptorProto::set_allocated_options(::google::protobuf::OneofOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15103–15122

```
15104 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
15105 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15106 Если (message_arena == nullptr)
15107   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15110 Если (value != nullptr)
15111   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
15112   Если (message_arena != submessage_arena)
15113     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
15115   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15116 Иначе
15117   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15120 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::OneofOptions*>(value)
```

<a id="sym-1886118"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::has_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15129 · function

```
bool google::protobuf::EnumDescriptorProto_EnumReservedRange::has_start() const
```

AST · строки 15129–15132

```
15130 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
15131 Возвращает value
```

<a id="sym-1886119"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::clear_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15133 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::clear_start()
```

AST · строки 15133–15137

```
15134 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15135 Записывает в _impl_.start_ значение 0
15136 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886120"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15138 · function

```
::int32_t google::protobuf::EnumDescriptorProto_EnumReservedRange::start() const
```

Возвращает результат _internal_start без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15138–15141

```
15140 Возвращает _internal_start()
```

<a id="sym-1886121"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::set_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15142 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::set_start(::int32_t value)
```

AST · строки 15142–15146

```
15143 Вызывает _internal_set_start(value)
15144 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1886122"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15147 · function

```
::int32_t google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_start() const
```

AST · строки 15147–15150

```
15148 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15149 Возвращает _impl_.start_
```

<a id="sym-1886123"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_set_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15151 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_set_start(::int32_t value)
```

AST · строки 15151–15154

```
15152 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15153 Записывает в _impl_.start_ значение value
```

<a id="sym-1886124"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15157 · function

```
bool google::protobuf::EnumDescriptorProto_EnumReservedRange::has_end() const
```

AST · строки 15157–15160

```
15158 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
15159 Возвращает value
```

<a id="sym-1886125"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15161 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::clear_end()
```

AST · строки 15161–15165

```
15162 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15163 Записывает в _impl_.end_ значение 0
15164 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886126"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15166 · function

```
::int32_t google::protobuf::EnumDescriptorProto_EnumReservedRange::end() const
```

Возвращает результат _internal_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15166–15169

```
15168 Возвращает _internal_end()
```

<a id="sym-1886127"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15170 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::set_end(::int32_t value)
```

AST · строки 15170–15174

```
15171 Вызывает _internal_set_end(value)
15172 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886128"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15175 · function

```
::int32_t google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_end() const
```

AST · строки 15175–15178

```
15176 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15177 Возвращает _impl_.end_
```

<a id="sym-1886129"></a>

## google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15179 · function

```
void google::protobuf::EnumDescriptorProto_EnumReservedRange::_internal_set_end(::int32_t value)
```

AST · строки 15179–15182

```
15180 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15181 Записывает в _impl_.end_ значение value
```

<a id="sym-1886130"></a>

## google::protobuf::EnumDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15189 · function

```
bool google::protobuf::EnumDescriptorProto::has_name() const
```

AST · строки 15189–15192

```
15190 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
15191 Возвращает value
```

<a id="sym-1886131"></a>

## google::protobuf::EnumDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15193 · function

```
void google::protobuf::EnumDescriptorProto::clear_name()
```

AST · строки 15193–15197

```
15194 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15195 Вызывает _impl_.name_.ClearToEmpty()
15196 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886132"></a>

## google::protobuf::EnumDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15198 · function

```
const std::string & google::protobuf::EnumDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15198–15202

```
15201 Возвращает _internal_name()
```

<a id="sym-1886133"></a>

## google::protobuf::EnumDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15204 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::EnumDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 15204–15209

```
15205 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15206 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15207 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886134"></a>

## google::protobuf::EnumDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15210 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_name()
```

Границы Ctags · строки 15210–15215

```
15212 Объявляет — std::string* _s = _internal_mutable_name();
15214 Возвращает _s
```

<a id="sym-1886135"></a>

## google::protobuf::EnumDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15216 · function

```
const std::string & google::protobuf::EnumDescriptorProto::_internal_name() const
```

Границы Ctags · строки 15216–15219

```
15217 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15218 Возвращает _impl_.name_.Get()
```

<a id="sym-1886136"></a>

## google::protobuf::EnumDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15220 · function

```
void google::protobuf::EnumDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 15220–15224

```
15221 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15222 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15223 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886137"></a>

## google::protobuf::EnumDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15225 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 15225–15229

```
15226 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15227 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15228 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886138"></a>

## google::protobuf::EnumDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15230 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::EnumDescriptorProto::release_name()
```

Границы Ctags · строки 15230–15242

```
15231 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15233 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
15234   Возвращает nullptr
15236 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15237 Объявляет — auto* released = _impl_.name_.Release();
15238 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
15239   Вызывает _impl_.name_.Set("", GetArena())
15241 Возвращает released
```

<a id="sym-1886139"></a>

## google::protobuf::EnumDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15243 · function

```
void google::protobuf::EnumDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 15243–15255

```
15244 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15245 Если (value != nullptr)
15246   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15247 Иначе
15248   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15250 Вызывает _impl_.name_.SetAllocated(value, GetArena())
15251 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
15252   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886140"></a>

## google::protobuf::EnumDescriptorProto::_internal_value_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15258 · function

```
int google::protobuf::EnumDescriptorProto::_internal_value_size() const
```

AST · строки 15258–15260

```
15259 Возвращает _internal_value().size()
```

<a id="sym-1886141"></a>

## google::protobuf::EnumDescriptorProto::value_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15261 · function

```
int google::protobuf::EnumDescriptorProto::value_size() const
```

Возвращает результат _internal_value_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15261–15263

```
15262 Возвращает _internal_value_size()
```

<a id="sym-1886142"></a>

## google::protobuf::EnumDescriptorProto::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15264 · function

```
void google::protobuf::EnumDescriptorProto::clear_value()
```

AST · строки 15264–15267

```
15265 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15266 Вызывает _impl_.value_.Clear()
```

<a id="sym-1886143"></a>

## google::protobuf::EnumDescriptorProto::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15268 · function

```
::google::protobuf::EnumValueDescriptorProto * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_value(int index)
```

Границы Ctags · строки 15268–15272

```
15271 Возвращает _internal_mutable_value()->Mutable(index)
```

<a id="sym-1886144"></a>

## google::protobuf::EnumDescriptorProto::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15273 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::EnumValueDescriptorProto> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_value()
```

Границы Ctags · строки 15273–15278

```
15276 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15277 Возвращает _internal_mutable_value()
```

<a id="sym-1886145"></a>

## google::protobuf::EnumDescriptorProto::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15279 · function

```
const::google::protobuf::EnumValueDescriptorProto & google::protobuf::EnumDescriptorProto::value(int index) const
```

Границы Ctags · строки 15279–15283

```
15282 Возвращает _internal_value().Get(index)
```

<a id="sym-1886146"></a>

## google::protobuf::EnumDescriptorProto::add_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15284 · function

```
::google::protobuf::EnumValueDescriptorProto * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::add_value()
```

Границы Ctags · строки 15284–15290

```
15286 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15287 Объявляет — ::google::protobuf::EnumValueDescriptorProto* _add = _internal_mutable_value()->Add();
15289 Возвращает _add
```

<a id="sym-1886147"></a>

## google::protobuf::EnumDescriptorProto::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15291 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::EnumValueDescriptorProto> & google::protobuf::EnumDescriptorProto::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15291–15295

```
15294 Возвращает _internal_value()
```

<a id="sym-1886148"></a>

## google::protobuf::EnumDescriptorProto::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15297 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::EnumValueDescriptorProto> & google::protobuf::EnumDescriptorProto::_internal_value() const
```

AST · строки 15297–15300

```
15298 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15299 Возвращает _impl_.value_
```

<a id="sym-1886149"></a>

## google::protobuf::EnumDescriptorProto::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15302 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::EnumValueDescriptorProto> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::_internal_mutable_value()
```

AST · строки 15302–15305

```
15303 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15304 Возвращает &_impl_.value_
```

<a id="sym-1886150"></a>

## google::protobuf::EnumDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15308 · function

```
bool google::protobuf::EnumDescriptorProto::has_options() const
```

AST · строки 15308–15312

```
15309 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
15310 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
15311 Возвращает value
```

<a id="sym-1886151"></a>

## google::protobuf::EnumDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15313 · function

```
void google::protobuf::EnumDescriptorProto::clear_options()
```

AST · строки 15313–15317

```
15314 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15315 Если (_impl_.options_ != nullptr)
15315   Вызывает _impl_.options_->Clear()
15316 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886152"></a>

## google::protobuf::EnumDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15318 · function

```
const::google::protobuf::EnumOptions & google::protobuf::EnumDescriptorProto::_internal_options() const
```

Границы Ctags · строки 15318–15322

```
15319 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15320 Объявляет — const ::google::protobuf::EnumOptions* p = _impl_.options_;
15321 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::EnumOptions&>(::google::protobuf::_EnumOptions_default_instance_)
```

<a id="sym-1886153"></a>

## google::protobuf::EnumDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15323 · function

```
const::google::protobuf::EnumOptions & google::protobuf::EnumDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15323–15326

```
15325 Возвращает _internal_options()
```

<a id="sym-1886154"></a>

## google::protobuf::EnumDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15327 · function

```
void google::protobuf::EnumDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::EnumOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15327–15340

```
15329 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15330 Если (GetArena() == nullptr)
15331   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15333 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumOptions*>(value)
15334 Если (value != nullptr)
15335   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15336 Иначе
15337   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886155"></a>

## google::protobuf::EnumDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15341 · function

```
::google::protobuf::EnumOptions * PROTOBUF_NULLABLE google::protobuf::EnumDescriptorProto::release_options()
```

Границы Ctags · строки 15341–15359

```
15342 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15344 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15345 Объявляет — ::google::protobuf::EnumOptions* released = _impl_.options_;
15346 Записывает в _impl_.options_ значение nullptr
15347 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
15348   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
15349   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15350   Если (GetArena() == nullptr)
15351     Операция — delete old
15353 Иначе
15354   Если (GetArena() != nullptr)
15355     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15358 Возвращает released
```

<a id="sym-1886156"></a>

## google::protobuf::EnumDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15360 · function

```
::google::protobuf::EnumOptions * PROTOBUF_NULLABLE google::protobuf::EnumDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 15360–15368

```
15361 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15364 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15365 Объявляет — ::google::protobuf::EnumOptions* temp = _impl_.options_;
15366 Записывает в _impl_.options_ значение nullptr
15367 Возвращает temp
```

<a id="sym-1886157"></a>

## google::protobuf::EnumDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15369 · function

```
::google::protobuf::EnumOptions * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 15369–15376

```
15370 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15371 Если (_impl_.options_ == nullptr)
15372   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::EnumOptions>(GetArena());
15373   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumOptions*>(p)
15375 Возвращает _impl_.options_
```

<a id="sym-1886158"></a>

## google::protobuf::EnumDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15377 · function

```
::google::protobuf::EnumOptions * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_options()
```

Границы Ctags · строки 15377–15383

```
15379 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15380 Объявляет — ::google::protobuf::EnumOptions* _msg = _internal_mutable_options();
15382 Возвращает _msg
```

<a id="sym-1886159"></a>

## google::protobuf::EnumDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15384 · function

```
void google::protobuf::EnumDescriptorProto::set_allocated_options(::google::protobuf::EnumOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15384–15403

```
15385 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
15386 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15387 Если (message_arena == nullptr)
15388   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15391 Если (value != nullptr)
15392   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
15393   Если (message_arena != submessage_arena)
15394     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
15396   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15397 Иначе
15398   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15401 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumOptions*>(value)
```

<a id="sym-1886160"></a>

## google::protobuf::EnumDescriptorProto::_internal_reserved_range_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15406 · function

```
int google::protobuf::EnumDescriptorProto::_internal_reserved_range_size() const
```

AST · строки 15406–15408

```
15407 Возвращает _internal_reserved_range().size()
```

<a id="sym-1886161"></a>

## google::protobuf::EnumDescriptorProto::reserved_range_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15409 · function

```
int google::protobuf::EnumDescriptorProto::reserved_range_size() const
```

Возвращает результат _internal_reserved_range_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15409–15411

```
15410 Возвращает _internal_reserved_range_size()
```

<a id="sym-1886162"></a>

## google::protobuf::EnumDescriptorProto::clear_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15412 · function

```
void google::protobuf::EnumDescriptorProto::clear_reserved_range()
```

AST · строки 15412–15415

```
15413 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15414 Вызывает _impl_.reserved_range_.Clear()
```

<a id="sym-1886163"></a>

## google::protobuf::EnumDescriptorProto::mutable_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15416 · function

```
::google::protobuf::EnumDescriptorProto_EnumReservedRange * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_reserved_range(int index)
```

Границы Ctags · строки 15416–15420

```
15419 Возвращает _internal_mutable_reserved_range()->Mutable(index)
```

<a id="sym-1886164"></a>

## google::protobuf::EnumDescriptorProto::mutable_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15421 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::EnumDescriptorProto_EnumReservedRange> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_reserved_range()
```

Границы Ctags · строки 15421–15426

```
15424 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15425 Возвращает _internal_mutable_reserved_range()
```

<a id="sym-1886165"></a>

## google::protobuf::EnumDescriptorProto::reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15427 · function

```
const::google::protobuf::EnumDescriptorProto_EnumReservedRange & google::protobuf::EnumDescriptorProto::reserved_range(int index) const
```

Границы Ctags · строки 15427–15431

```
15430 Возвращает _internal_reserved_range().Get(index)
```

<a id="sym-1886166"></a>

## google::protobuf::EnumDescriptorProto::add_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15432 · function

```
::google::protobuf::EnumDescriptorProto_EnumReservedRange * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::add_reserved_range()
```

Границы Ctags · строки 15432–15438

```
15434 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15435 Объявляет — ::google::protobuf::EnumDescriptorProto_EnumReservedRange* _add = _internal_mutable_reserved_range()->Add();
15437 Возвращает _add
```

<a id="sym-1886167"></a>

## google::protobuf::EnumDescriptorProto::reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15439 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::EnumDescriptorProto_EnumReservedRange> & google::protobuf::EnumDescriptorProto::reserved_range() const
```

Возвращает результат _internal_reserved_range без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15439–15443

```
15442 Возвращает _internal_reserved_range()
```

<a id="sym-1886168"></a>

## google::protobuf::EnumDescriptorProto::_internal_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15445 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::EnumDescriptorProto_EnumReservedRange> & google::protobuf::EnumDescriptorProto::_internal_reserved_range() const
```

AST · строки 15445–15448

```
15446 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15447 Возвращает _impl_.reserved_range_
```

<a id="sym-1886169"></a>

## google::protobuf::EnumDescriptorProto::_internal_mutable_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15450 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::EnumDescriptorProto_EnumReservedRange> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::_internal_mutable_reserved_range()
```

AST · строки 15450–15453

```
15451 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15452 Возвращает &_impl_.reserved_range_
```

<a id="sym-1886170"></a>

## google::protobuf::EnumDescriptorProto::_internal_reserved_name_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15456 · function

```
int google::protobuf::EnumDescriptorProto::_internal_reserved_name_size() const
```

AST · строки 15456–15458

```
15457 Возвращает _internal_reserved_name().size()
```

<a id="sym-1886171"></a>

## google::protobuf::EnumDescriptorProto::reserved_name_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15459 · function

```
int google::protobuf::EnumDescriptorProto::reserved_name_size() const
```

Возвращает результат _internal_reserved_name_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15459–15461

```
15460 Возвращает _internal_reserved_name_size()
```

<a id="sym-1886172"></a>

## google::protobuf::EnumDescriptorProto::clear_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15462 · function

```
void google::protobuf::EnumDescriptorProto::clear_reserved_name()
```

AST · строки 15462–15465

```
15463 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15464 Вызывает _impl_.reserved_name_.Clear()
```

<a id="sym-1886173"></a>

## google::protobuf::EnumDescriptorProto::add_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15466 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::add_reserved_name()
```

Границы Ctags · строки 15466–15472

```
15468 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15469 Объявляет — std::string* _s = _internal_mutable_reserved_name()->Add();
15471 Возвращает _s
```

<a id="sym-1886174"></a>

## google::protobuf::EnumDescriptorProto::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15473 · function

```
const std::string & google::protobuf::EnumDescriptorProto::reserved_name(int index) const
```

Границы Ctags · строки 15473–15477

```
15476 Возвращает _internal_reserved_name().Get(index)
```

<a id="sym-1886175"></a>

## google::protobuf::EnumDescriptorProto::mutable_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15478 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_reserved_name(int index)
```

Границы Ctags · строки 15478–15482

```
15481 Возвращает _internal_mutable_reserved_name()->Mutable(index)
```

<a id="sym-1886176"></a>

## google::protobuf::EnumDescriptorProto::set_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15484 · function

```
void google::protobuf::EnumDescriptorProto::set_reserved_name(int index,Arg_ && value,Args_...args)
```

AST · строки 15484–15488

```
15485 Вызывает ::google::protobuf::internal::AssignToString(*_internal_mutable_reserved_name()->Mutable(index), std::forward<Arg_>(value), args... )
```

<a id="sym-1886177"></a>

## google::protobuf::EnumDescriptorProto::add_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15490 · function

```
void google::protobuf::EnumDescriptorProto::add_reserved_name(Arg_ && value,Args_...args)
```

AST · строки 15490–15496

```
15491 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15492 Вызывает ::google::protobuf::internal::AddToRepeatedPtrField(*_internal_mutable_reserved_name(), std::forward<Arg_>(value), args... )
```

<a id="sym-1886178"></a>

## google::protobuf::EnumDescriptorProto::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15497 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::EnumDescriptorProto::reserved_name() const
```

Возвращает результат _internal_reserved_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15497–15501

```
15500 Возвращает _internal_reserved_name()
```

<a id="sym-1886179"></a>

## google::protobuf::EnumDescriptorProto::mutable_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15503 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::mutable_reserved_name()
```

Границы Ctags · строки 15503–15507

```
15505 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15506 Возвращает _internal_mutable_reserved_name()
```

<a id="sym-1886180"></a>

## google::protobuf::EnumDescriptorProto::_internal_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15509 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::EnumDescriptorProto::_internal_reserved_name() const
```

AST · строки 15509–15512

```
15510 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15511 Возвращает _impl_.reserved_name_
```

<a id="sym-1886181"></a>

## google::protobuf::EnumDescriptorProto::_internal_mutable_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15514 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::EnumDescriptorProto::_internal_mutable_reserved_name()
```

AST · строки 15514–15517

```
15515 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15516 Возвращает &_impl_.reserved_name_
```

<a id="sym-1886182"></a>

## google::protobuf::EnumValueDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15524 · function

```
bool google::protobuf::EnumValueDescriptorProto::has_name() const
```

AST · строки 15524–15527

```
15525 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
15526 Возвращает value
```

<a id="sym-1886183"></a>

## google::protobuf::EnumValueDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15528 · function

```
void google::protobuf::EnumValueDescriptorProto::clear_name()
```

AST · строки 15528–15532

```
15529 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15530 Вызывает _impl_.name_.ClearToEmpty()
15531 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886184"></a>

## google::protobuf::EnumValueDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15533 · function

```
const std::string & google::protobuf::EnumValueDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15533–15537

```
15536 Возвращает _internal_name()
```

<a id="sym-1886185"></a>

## google::protobuf::EnumValueDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15539 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::EnumValueDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 15539–15544

```
15540 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15541 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15542 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886186"></a>

## google::protobuf::EnumValueDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15545 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumValueDescriptorProto::mutable_name()
```

Границы Ctags · строки 15545–15550

```
15547 Объявляет — std::string* _s = _internal_mutable_name();
15549 Возвращает _s
```

<a id="sym-1886187"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15551 · function

```
const std::string & google::protobuf::EnumValueDescriptorProto::_internal_name() const
```

Границы Ctags · строки 15551–15554

```
15552 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15553 Возвращает _impl_.name_.Get()
```

<a id="sym-1886188"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15555 · function

```
void google::protobuf::EnumValueDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 15555–15559

```
15556 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15557 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15558 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886189"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15560 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::EnumValueDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 15560–15564

```
15561 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15562 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15563 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886190"></a>

## google::protobuf::EnumValueDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15565 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::EnumValueDescriptorProto::release_name()
```

Границы Ctags · строки 15565–15577

```
15566 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15568 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
15569   Возвращает nullptr
15571 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15572 Объявляет — auto* released = _impl_.name_.Release();
15573 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
15574   Вызывает _impl_.name_.Set("", GetArena())
15576 Возвращает released
```

<a id="sym-1886191"></a>

## google::protobuf::EnumValueDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15578 · function

```
void google::protobuf::EnumValueDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 15578–15590

```
15579 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15580 Если (value != nullptr)
15581   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15582 Иначе
15583   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15585 Вызывает _impl_.name_.SetAllocated(value, GetArena())
15586 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
15587   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886192"></a>

## google::protobuf::EnumValueDescriptorProto::has_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15593 · function

```
bool google::protobuf::EnumValueDescriptorProto::has_number() const
```

AST · строки 15593–15596

```
15594 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
15595 Возвращает value
```

<a id="sym-1886193"></a>

## google::protobuf::EnumValueDescriptorProto::clear_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15597 · function

```
void google::protobuf::EnumValueDescriptorProto::clear_number()
```

AST · строки 15597–15601

```
15598 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15599 Записывает в _impl_.number_ значение 0
15600 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886194"></a>

## google::protobuf::EnumValueDescriptorProto::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15602 · function

```
::int32_t google::protobuf::EnumValueDescriptorProto::number() const
```

Возвращает результат _internal_number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15602–15605

```
15604 Возвращает _internal_number()
```

<a id="sym-1886195"></a>

## google::protobuf::EnumValueDescriptorProto::set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15606 · function

```
void google::protobuf::EnumValueDescriptorProto::set_number(::int32_t value)
```

AST · строки 15606–15610

```
15607 Вызывает _internal_set_number(value)
15608 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886196"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15611 · function

```
::int32_t google::protobuf::EnumValueDescriptorProto::_internal_number() const
```

AST · строки 15611–15614

```
15612 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15613 Возвращает _impl_.number_
```

<a id="sym-1886197"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15615 · function

```
void google::protobuf::EnumValueDescriptorProto::_internal_set_number(::int32_t value)
```

AST · строки 15615–15618

```
15616 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15617 Записывает в _impl_.number_ значение value
```

<a id="sym-1886198"></a>

## google::protobuf::EnumValueDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15621 · function

```
bool google::protobuf::EnumValueDescriptorProto::has_options() const
```

AST · строки 15621–15625

```
15622 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
15623 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
15624 Возвращает value
```

<a id="sym-1886199"></a>

## google::protobuf::EnumValueDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15626 · function

```
void google::protobuf::EnumValueDescriptorProto::clear_options()
```

AST · строки 15626–15630

```
15627 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15628 Если (_impl_.options_ != nullptr)
15628   Вызывает _impl_.options_->Clear()
15629 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886200"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15631 · function

```
const::google::protobuf::EnumValueOptions & google::protobuf::EnumValueDescriptorProto::_internal_options() const
```

Границы Ctags · строки 15631–15635

```
15632 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15633 Объявляет — const ::google::protobuf::EnumValueOptions* p = _impl_.options_;
15634 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::EnumValueOptions&>(::google::protobuf::_EnumValueOptions_default_instance_)
```

<a id="sym-1886201"></a>

## google::protobuf::EnumValueDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15636 · function

```
const::google::protobuf::EnumValueOptions & google::protobuf::EnumValueDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15636–15639

```
15638 Возвращает _internal_options()
```

<a id="sym-1886202"></a>

## google::protobuf::EnumValueDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15640 · function

```
void google::protobuf::EnumValueDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::EnumValueOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15640–15653

```
15642 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15643 Если (GetArena() == nullptr)
15644   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15646 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumValueOptions*>(value)
15647 Если (value != nullptr)
15648   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15649 Иначе
15650   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886203"></a>

## google::protobuf::EnumValueDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15654 · function

```
::google::protobuf::EnumValueOptions * PROTOBUF_NULLABLE google::protobuf::EnumValueDescriptorProto::release_options()
```

Границы Ctags · строки 15654–15672

```
15655 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15657 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15658 Объявляет — ::google::protobuf::EnumValueOptions* released = _impl_.options_;
15659 Записывает в _impl_.options_ значение nullptr
15660 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
15661   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
15662   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15663   Если (GetArena() == nullptr)
15664     Операция — delete old
15666 Иначе
15667   Если (GetArena() != nullptr)
15668     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15671 Возвращает released
```

<a id="sym-1886204"></a>

## google::protobuf::EnumValueDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15673 · function

```
::google::protobuf::EnumValueOptions * PROTOBUF_NULLABLE google::protobuf::EnumValueDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 15673–15681

```
15674 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15677 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15678 Объявляет — ::google::protobuf::EnumValueOptions* temp = _impl_.options_;
15679 Записывает в _impl_.options_ значение nullptr
15680 Возвращает temp
```

<a id="sym-1886205"></a>

## google::protobuf::EnumValueDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15682 · function

```
::google::protobuf::EnumValueOptions * PROTOBUF_NONNULL google::protobuf::EnumValueDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 15682–15689

```
15683 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15684 Если (_impl_.options_ == nullptr)
15685   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::EnumValueOptions>(GetArena());
15686   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumValueOptions*>(p)
15688 Возвращает _impl_.options_
```

<a id="sym-1886206"></a>

## google::protobuf::EnumValueDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15690 · function

```
::google::protobuf::EnumValueOptions * PROTOBUF_NONNULL google::protobuf::EnumValueDescriptorProto::mutable_options()
```

Границы Ctags · строки 15690–15696

```
15692 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15693 Объявляет — ::google::protobuf::EnumValueOptions* _msg = _internal_mutable_options();
15695 Возвращает _msg
```

<a id="sym-1886207"></a>

## google::protobuf::EnumValueDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15697 · function

```
void google::protobuf::EnumValueDescriptorProto::set_allocated_options(::google::protobuf::EnumValueOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15697–15716

```
15698 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
15699 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15700 Если (message_arena == nullptr)
15701   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15704 Если (value != nullptr)
15705   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
15706   Если (message_arena != submessage_arena)
15707     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
15709   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15710 Иначе
15711   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15714 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::EnumValueOptions*>(value)
```

<a id="sym-1886208"></a>

## google::protobuf::ServiceDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15723 · function

```
bool google::protobuf::ServiceDescriptorProto::has_name() const
```

AST · строки 15723–15726

```
15724 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
15725 Возвращает value
```

<a id="sym-1886209"></a>

## google::protobuf::ServiceDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15727 · function

```
void google::protobuf::ServiceDescriptorProto::clear_name()
```

AST · строки 15727–15731

```
15728 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15729 Вызывает _impl_.name_.ClearToEmpty()
15730 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886210"></a>

## google::protobuf::ServiceDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15732 · function

```
const std::string & google::protobuf::ServiceDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15732–15736

```
15735 Возвращает _internal_name()
```

<a id="sym-1886211"></a>

## google::protobuf::ServiceDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15738 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::ServiceDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 15738–15743

```
15739 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15740 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15741 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886212"></a>

## google::protobuf::ServiceDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15744 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::mutable_name()
```

Границы Ctags · строки 15744–15749

```
15746 Объявляет — std::string* _s = _internal_mutable_name();
15748 Возвращает _s
```

<a id="sym-1886213"></a>

## google::protobuf::ServiceDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15750 · function

```
const std::string & google::protobuf::ServiceDescriptorProto::_internal_name() const
```

Границы Ctags · строки 15750–15753

```
15751 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15752 Возвращает _impl_.name_.Get()
```

<a id="sym-1886214"></a>

## google::protobuf::ServiceDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15754 · function

```
void google::protobuf::ServiceDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 15754–15758

```
15755 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15756 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15757 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886215"></a>

## google::protobuf::ServiceDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15759 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 15759–15763

```
15760 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15761 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15762 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886216"></a>

## google::protobuf::ServiceDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15764 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::ServiceDescriptorProto::release_name()
```

Границы Ctags · строки 15764–15776

```
15765 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15767 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
15768   Возвращает nullptr
15770 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15771 Объявляет — auto* released = _impl_.name_.Release();
15772 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
15773   Вызывает _impl_.name_.Set("", GetArena())
15775 Возвращает released
```

<a id="sym-1886217"></a>

## google::protobuf::ServiceDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15777 · function

```
void google::protobuf::ServiceDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 15777–15789

```
15778 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15779 Если (value != nullptr)
15780   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15781 Иначе
15782   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15784 Вызывает _impl_.name_.SetAllocated(value, GetArena())
15785 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
15786   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886218"></a>

## google::protobuf::ServiceDescriptorProto::_internal_method_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15792 · function

```
int google::protobuf::ServiceDescriptorProto::_internal_method_size() const
```

AST · строки 15792–15794

```
15793 Возвращает _internal_method().size()
```

<a id="sym-1886219"></a>

## google::protobuf::ServiceDescriptorProto::method_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15795 · function

```
int google::protobuf::ServiceDescriptorProto::method_size() const
```

Возвращает результат _internal_method_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15795–15797

```
15796 Возвращает _internal_method_size()
```

<a id="sym-1886220"></a>

## google::protobuf::ServiceDescriptorProto::clear_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15798 · function

```
void google::protobuf::ServiceDescriptorProto::clear_method()
```

AST · строки 15798–15801

```
15799 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15800 Вызывает _impl_.method_.Clear()
```

<a id="sym-1886221"></a>

## google::protobuf::ServiceDescriptorProto::mutable_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15802 · function

```
::google::protobuf::MethodDescriptorProto * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::mutable_method(int index)
```

Границы Ctags · строки 15802–15806

```
15805 Возвращает _internal_mutable_method()->Mutable(index)
```

<a id="sym-1886222"></a>

## google::protobuf::ServiceDescriptorProto::mutable_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15807 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::MethodDescriptorProto> * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::mutable_method()
```

Границы Ctags · строки 15807–15812

```
15810 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15811 Возвращает _internal_mutable_method()
```

<a id="sym-1886223"></a>

## google::protobuf::ServiceDescriptorProto::method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15813 · function

```
const::google::protobuf::MethodDescriptorProto & google::protobuf::ServiceDescriptorProto::method(int index) const
```

Границы Ctags · строки 15813–15817

```
15816 Возвращает _internal_method().Get(index)
```

<a id="sym-1886224"></a>

## google::protobuf::ServiceDescriptorProto::add_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15818 · function

```
::google::protobuf::MethodDescriptorProto * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::add_method()
```

Границы Ctags · строки 15818–15824

```
15820 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15821 Объявляет — ::google::protobuf::MethodDescriptorProto* _add = _internal_mutable_method()->Add();
15823 Возвращает _add
```

<a id="sym-1886225"></a>

## google::protobuf::ServiceDescriptorProto::method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15825 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::MethodDescriptorProto> & google::protobuf::ServiceDescriptorProto::method() const
```

Возвращает результат _internal_method без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15825–15829

```
15828 Возвращает _internal_method()
```

<a id="sym-1886226"></a>

## google::protobuf::ServiceDescriptorProto::_internal_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15831 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::MethodDescriptorProto> & google::protobuf::ServiceDescriptorProto::_internal_method() const
```

AST · строки 15831–15834

```
15832 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15833 Возвращает _impl_.method_
```

<a id="sym-1886227"></a>

## google::protobuf::ServiceDescriptorProto::_internal_mutable_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15836 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::MethodDescriptorProto> * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::_internal_mutable_method()
```

AST · строки 15836–15839

```
15837 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15838 Возвращает &_impl_.method_
```

<a id="sym-1886228"></a>

## google::protobuf::ServiceDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15842 · function

```
bool google::protobuf::ServiceDescriptorProto::has_options() const
```

AST · строки 15842–15846

```
15843 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
15844 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
15845 Возвращает value
```

<a id="sym-1886229"></a>

## google::protobuf::ServiceDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15847 · function

```
void google::protobuf::ServiceDescriptorProto::clear_options()
```

AST · строки 15847–15851

```
15848 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15849 Если (_impl_.options_ != nullptr)
15849   Вызывает _impl_.options_->Clear()
15850 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886230"></a>

## google::protobuf::ServiceDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15852 · function

```
const::google::protobuf::ServiceOptions & google::protobuf::ServiceDescriptorProto::_internal_options() const
```

Границы Ctags · строки 15852–15856

```
15853 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15854 Объявляет — const ::google::protobuf::ServiceOptions* p = _impl_.options_;
15855 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::ServiceOptions&>(::google::protobuf::_ServiceOptions_default_instance_)
```

<a id="sym-1886231"></a>

## google::protobuf::ServiceDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15857 · function

```
const::google::protobuf::ServiceOptions & google::protobuf::ServiceDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15857–15860

```
15859 Возвращает _internal_options()
```

<a id="sym-1886232"></a>

## google::protobuf::ServiceDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15861 · function

```
void google::protobuf::ServiceDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::ServiceOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15861–15874

```
15863 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15864 Если (GetArena() == nullptr)
15865   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15867 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::ServiceOptions*>(value)
15868 Если (value != nullptr)
15869   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15870 Иначе
15871   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886233"></a>

## google::protobuf::ServiceDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15875 · function

```
::google::protobuf::ServiceOptions * PROTOBUF_NULLABLE google::protobuf::ServiceDescriptorProto::release_options()
```

Границы Ctags · строки 15875–15893

```
15876 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15878 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15879 Объявляет — ::google::protobuf::ServiceOptions* released = _impl_.options_;
15880 Записывает в _impl_.options_ значение nullptr
15881 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
15882   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
15883   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15884   Если (GetArena() == nullptr)
15885     Операция — delete old
15887 Иначе
15888   Если (GetArena() != nullptr)
15889     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
15892 Возвращает released
```

<a id="sym-1886234"></a>

## google::protobuf::ServiceDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15894 · function

```
::google::protobuf::ServiceOptions * PROTOBUF_NULLABLE google::protobuf::ServiceDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 15894–15902

```
15895 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15898 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15899 Объявляет — ::google::protobuf::ServiceOptions* temp = _impl_.options_;
15900 Записывает в _impl_.options_ значение nullptr
15901 Возвращает temp
```

<a id="sym-1886235"></a>

## google::protobuf::ServiceDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15903 · function

```
::google::protobuf::ServiceOptions * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 15903–15910

```
15904 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15905 Если (_impl_.options_ == nullptr)
15906   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::ServiceOptions>(GetArena());
15907   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::ServiceOptions*>(p)
15909 Возвращает _impl_.options_
```

<a id="sym-1886236"></a>

## google::protobuf::ServiceDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15911 · function

```
::google::protobuf::ServiceOptions * PROTOBUF_NONNULL google::protobuf::ServiceDescriptorProto::mutable_options()
```

Границы Ctags · строки 15911–15917

```
15913 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15914 Объявляет — ::google::protobuf::ServiceOptions* _msg = _internal_mutable_options();
15916 Возвращает _msg
```

<a id="sym-1886237"></a>

## google::protobuf::ServiceDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15918 · function

```
void google::protobuf::ServiceDescriptorProto::set_allocated_options(::google::protobuf::ServiceOptions * PROTOBUF_NULLABLE value)
```

AST · строки 15918–15937

```
15919 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
15920 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15921 Если (message_arena == nullptr)
15922   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
15925 Если (value != nullptr)
15926   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
15927   Если (message_arena != submessage_arena)
15928     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
15930   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
15931 Иначе
15932   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
15935 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::ServiceOptions*>(value)
```

<a id="sym-1886238"></a>

## google::protobuf::MethodDescriptorProto::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15944 · function

```
bool google::protobuf::MethodDescriptorProto::has_name() const
```

AST · строки 15944–15947

```
15945 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
15946 Возвращает value
```

<a id="sym-1886239"></a>

## google::protobuf::MethodDescriptorProto::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15948 · function

```
void google::protobuf::MethodDescriptorProto::clear_name()
```

AST · строки 15948–15952

```
15949 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15950 Вызывает _impl_.name_.ClearToEmpty()
15951 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886240"></a>

## google::protobuf::MethodDescriptorProto::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15953 · function

```
const std::string & google::protobuf::MethodDescriptorProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15953–15957

```
15956 Возвращает _internal_name()
```

<a id="sym-1886241"></a>

## google::protobuf::MethodDescriptorProto::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15959 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::MethodDescriptorProto::set_name(Arg_ && arg,Args_...args)
```

AST · строки 15959–15964

```
15960 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15961 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15962 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886242"></a>

## google::protobuf::MethodDescriptorProto::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15965 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::mutable_name()
```

Границы Ctags · строки 15965–15970

```
15967 Объявляет — std::string* _s = _internal_mutable_name();
15969 Возвращает _s
```

<a id="sym-1886243"></a>

## google::protobuf::MethodDescriptorProto::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15971 · function

```
const std::string & google::protobuf::MethodDescriptorProto::_internal_name() const
```

Границы Ctags · строки 15971–15974

```
15972 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
15973 Возвращает _impl_.name_.Get()
```

<a id="sym-1886244"></a>

## google::protobuf::MethodDescriptorProto::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15975 · function

```
void google::protobuf::MethodDescriptorProto::_internal_set_name(const std::string & value)
```

AST · строки 15975–15979

```
15976 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15977 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15978 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1886245"></a>

## google::protobuf::MethodDescriptorProto::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15980 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::_internal_mutable_name()
```

Границы Ctags · строки 15980–15984

```
15981 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15982 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
15983 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1886246"></a>

## google::protobuf::MethodDescriptorProto::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15985 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::MethodDescriptorProto::release_name()
```

Границы Ctags · строки 15985–15997

```
15986 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
15988 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
15989   Возвращает nullptr
15991 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
15992 Объявляет — auto* released = _impl_.name_.Release();
15993 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
15994   Вызывает _impl_.name_.Set("", GetArena())
15996 Возвращает released
```

<a id="sym-1886247"></a>

## google::protobuf::MethodDescriptorProto::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 15998 · function

```
void google::protobuf::MethodDescriptorProto::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 15998–16010

```
15999 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16000 Если (value != nullptr)
16001   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
16002 Иначе
16003   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
16005 Вызывает _impl_.name_.SetAllocated(value, GetArena())
16006 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
16007   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1886248"></a>

## google::protobuf::MethodDescriptorProto::has_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16013 · function

```
bool google::protobuf::MethodDescriptorProto::has_input_type() const
```

AST · строки 16013–16016

```
16014 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
16015 Возвращает value
```

<a id="sym-1886249"></a>

## google::protobuf::MethodDescriptorProto::clear_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16017 · function

```
void google::protobuf::MethodDescriptorProto::clear_input_type()
```

AST · строки 16017–16021

```
16018 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16019 Вызывает _impl_.input_type_.ClearToEmpty()
16020 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886250"></a>

## google::protobuf::MethodDescriptorProto::input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16022 · function

```
const std::string & google::protobuf::MethodDescriptorProto::input_type() const
```

Возвращает результат _internal_input_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16022–16026

```
16025 Возвращает _internal_input_type()
```

<a id="sym-1886251"></a>

## google::protobuf::MethodDescriptorProto::set_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16028 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::MethodDescriptorProto::set_input_type(Arg_ && arg,Args_...args)
```

AST · строки 16028–16033

```
16029 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16030 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16031 Вызывает _impl_.input_type_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886252"></a>

## google::protobuf::MethodDescriptorProto::mutable_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16034 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::mutable_input_type()
```

Границы Ctags · строки 16034–16039

```
16036 Объявляет — std::string* _s = _internal_mutable_input_type();
16038 Возвращает _s
```

<a id="sym-1886253"></a>

## google::protobuf::MethodDescriptorProto::_internal_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16040 · function

```
const std::string & google::protobuf::MethodDescriptorProto::_internal_input_type() const
```

Границы Ctags · строки 16040–16043

```
16041 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16042 Возвращает _impl_.input_type_.Get()
```

<a id="sym-1886254"></a>

## google::protobuf::MethodDescriptorProto::_internal_set_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16044 · function

```
void google::protobuf::MethodDescriptorProto::_internal_set_input_type(const std::string & value)
```

AST · строки 16044–16048

```
16045 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16046 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16047 Вызывает _impl_.input_type_.Set(value, GetArena())
```

<a id="sym-1886255"></a>

## google::protobuf::MethodDescriptorProto::_internal_mutable_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16049 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::_internal_mutable_input_type()
```

Границы Ctags · строки 16049–16053

```
16050 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16051 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16052 Возвращает _impl_.input_type_.Mutable( GetArena())
```

<a id="sym-1886256"></a>

## google::protobuf::MethodDescriptorProto::release_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16054 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::MethodDescriptorProto::release_input_type()
```

Границы Ctags · строки 16054–16066

```
16055 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16057 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
16058   Возвращает nullptr
16060 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
16061 Объявляет — auto* released = _impl_.input_type_.Release();
16062 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16063   Вызывает _impl_.input_type_.Set("", GetArena())
16065 Возвращает released
```

<a id="sym-1886257"></a>

## google::protobuf::MethodDescriptorProto::set_allocated_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16067 · function

```
void google::protobuf::MethodDescriptorProto::set_allocated_input_type(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16067–16079

```
16068 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16069 Если (value != nullptr)
16070   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16071 Иначе
16072   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
16074 Вызывает _impl_.input_type_.SetAllocated(value, GetArena())
16075 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.input_type_.IsDefault())
16076   Вызывает _impl_.input_type_.Set("", GetArena())
```

<a id="sym-1886258"></a>

## google::protobuf::MethodDescriptorProto::has_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16082 · function

```
bool google::protobuf::MethodDescriptorProto::has_output_type() const
```

AST · строки 16082–16085

```
16083 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
16084 Возвращает value
```

<a id="sym-1886259"></a>

## google::protobuf::MethodDescriptorProto::clear_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16086 · function

```
void google::protobuf::MethodDescriptorProto::clear_output_type()
```

AST · строки 16086–16090

```
16087 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16088 Вызывает _impl_.output_type_.ClearToEmpty()
16089 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886260"></a>

## google::protobuf::MethodDescriptorProto::output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16091 · function

```
const std::string & google::protobuf::MethodDescriptorProto::output_type() const
```

Возвращает результат _internal_output_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16091–16095

```
16094 Возвращает _internal_output_type()
```

<a id="sym-1886261"></a>

## google::protobuf::MethodDescriptorProto::set_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16097 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::MethodDescriptorProto::set_output_type(Arg_ && arg,Args_...args)
```

AST · строки 16097–16102

```
16098 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16099 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16100 Вызывает _impl_.output_type_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886262"></a>

## google::protobuf::MethodDescriptorProto::mutable_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16103 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::mutable_output_type()
```

Границы Ctags · строки 16103–16108

```
16105 Объявляет — std::string* _s = _internal_mutable_output_type();
16107 Возвращает _s
```

<a id="sym-1886263"></a>

## google::protobuf::MethodDescriptorProto::_internal_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16109 · function

```
const std::string & google::protobuf::MethodDescriptorProto::_internal_output_type() const
```

Границы Ctags · строки 16109–16112

```
16110 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16111 Возвращает _impl_.output_type_.Get()
```

<a id="sym-1886264"></a>

## google::protobuf::MethodDescriptorProto::_internal_set_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16113 · function

```
void google::protobuf::MethodDescriptorProto::_internal_set_output_type(const std::string & value)
```

AST · строки 16113–16117

```
16114 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16115 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16116 Вызывает _impl_.output_type_.Set(value, GetArena())
```

<a id="sym-1886265"></a>

## google::protobuf::MethodDescriptorProto::_internal_mutable_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16118 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::_internal_mutable_output_type()
```

Границы Ctags · строки 16118–16122

```
16119 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16120 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16121 Возвращает _impl_.output_type_.Mutable( GetArena())
```

<a id="sym-1886266"></a>

## google::protobuf::MethodDescriptorProto::release_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16123 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::MethodDescriptorProto::release_output_type()
```

Границы Ctags · строки 16123–16135

```
16124 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16126 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
16127   Возвращает nullptr
16129 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
16130 Объявляет — auto* released = _impl_.output_type_.Release();
16131 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16132   Вызывает _impl_.output_type_.Set("", GetArena())
16134 Возвращает released
```

<a id="sym-1886267"></a>

## google::protobuf::MethodDescriptorProto::set_allocated_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16136 · function

```
void google::protobuf::MethodDescriptorProto::set_allocated_output_type(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16136–16148

```
16137 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16138 Если (value != nullptr)
16139   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16140 Иначе
16141   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
16143 Вызывает _impl_.output_type_.SetAllocated(value, GetArena())
16144 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.output_type_.IsDefault())
16145   Вызывает _impl_.output_type_.Set("", GetArena())
```

<a id="sym-1886268"></a>

## google::protobuf::MethodDescriptorProto::has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16151 · function

```
bool google::protobuf::MethodDescriptorProto::has_options() const
```

AST · строки 16151–16155

```
16152 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
16153 Вызывает PROTOBUF_ASSUME(!value || _impl_.options_ != nullptr)
16154 Возвращает value
```

<a id="sym-1886269"></a>

## google::protobuf::MethodDescriptorProto::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16156 · function

```
void google::protobuf::MethodDescriptorProto::clear_options()
```

AST · строки 16156–16160

```
16157 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16158 Если (_impl_.options_ != nullptr)
16158   Вызывает _impl_.options_->Clear()
16159 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886270"></a>

## google::protobuf::MethodDescriptorProto::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16161 · function

```
const::google::protobuf::MethodOptions & google::protobuf::MethodDescriptorProto::_internal_options() const
```

Границы Ctags · строки 16161–16165

```
16162 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16163 Объявляет — const ::google::protobuf::MethodOptions* p = _impl_.options_;
16164 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::MethodOptions&>(::google::protobuf::_MethodOptions_default_instance_)
```

<a id="sym-1886271"></a>

## google::protobuf::MethodDescriptorProto::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16166 · function

```
const::google::protobuf::MethodOptions & google::protobuf::MethodDescriptorProto::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16166–16169

```
16168 Возвращает _internal_options()
```

<a id="sym-1886272"></a>

## google::protobuf::MethodDescriptorProto::unsafe_arena_set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16170 · function

```
void google::protobuf::MethodDescriptorProto::unsafe_arena_set_allocated_options(::google::protobuf::MethodOptions * PROTOBUF_NULLABLE value)
```

AST · строки 16170–16183

```
16172 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16173 Если (GetArena() == nullptr)
16174   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
16176 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::MethodOptions*>(value)
16177 Если (value != nullptr)
16178   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16179 Иначе
16180   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886273"></a>

## google::protobuf::MethodDescriptorProto::release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16184 · function

```
::google::protobuf::MethodOptions * PROTOBUF_NULLABLE google::protobuf::MethodDescriptorProto::release_options()
```

Границы Ctags · строки 16184–16202

```
16185 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16187 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
16188 Объявляет — ::google::protobuf::MethodOptions* released = _impl_.options_;
16189 Записывает в _impl_.options_ значение nullptr
16190 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
16191   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
16192   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
16193   Если (GetArena() == nullptr)
16194     Операция — delete old
16196 Иначе
16197   Если (GetArena() != nullptr)
16198     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
16201 Возвращает released
```

<a id="sym-1886274"></a>

## google::protobuf::MethodDescriptorProto::unsafe_arena_release_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16203 · function

```
::google::protobuf::MethodOptions * PROTOBUF_NULLABLE google::protobuf::MethodDescriptorProto::unsafe_arena_release_options()
```

Границы Ctags · строки 16203–16211

```
16204 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16207 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
16208 Объявляет — ::google::protobuf::MethodOptions* temp = _impl_.options_;
16209 Записывает в _impl_.options_ значение nullptr
16210 Возвращает temp
```

<a id="sym-1886275"></a>

## google::protobuf::MethodDescriptorProto::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16212 · function

```
::google::protobuf::MethodOptions * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::_internal_mutable_options()
```

Границы Ctags · строки 16212–16219

```
16213 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16214 Если (_impl_.options_ == nullptr)
16215   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::MethodOptions>(GetArena());
16216   Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::MethodOptions*>(p)
16218 Возвращает _impl_.options_
```

<a id="sym-1886276"></a>

## google::protobuf::MethodDescriptorProto::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16220 · function

```
::google::protobuf::MethodOptions * PROTOBUF_NONNULL google::protobuf::MethodDescriptorProto::mutable_options()
```

Границы Ctags · строки 16220–16226

```
16222 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16223 Объявляет — ::google::protobuf::MethodOptions* _msg = _internal_mutable_options();
16225 Возвращает _msg
```

<a id="sym-1886277"></a>

## google::protobuf::MethodDescriptorProto::set_allocated_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16227 · function

```
void google::protobuf::MethodDescriptorProto::set_allocated_options(::google::protobuf::MethodOptions * PROTOBUF_NULLABLE value)
```

AST · строки 16227–16246

```
16228 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
16229 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16230 Если (message_arena == nullptr)
16231   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.options_)
16234 Если (value != nullptr)
16235   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
16236   Если (message_arena != submessage_arena)
16237     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
16239   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16240 Иначе
16241   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
16244 Записывает в _impl_.options_ значение reinterpret_cast<::google::protobuf::MethodOptions*>(value)
```

<a id="sym-1886278"></a>

## google::protobuf::MethodDescriptorProto::has_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16249 · function

```
bool google::protobuf::MethodDescriptorProto::has_client_streaming() const
```

AST · строки 16249–16252

```
16250 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
16251 Возвращает value
```

<a id="sym-1886279"></a>

## google::protobuf::MethodDescriptorProto::clear_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16253 · function

```
void google::protobuf::MethodDescriptorProto::clear_client_streaming()
```

AST · строки 16253–16257

```
16254 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16255 Записывает в _impl_.client_streaming_ значение false
16256 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886280"></a>

## google::protobuf::MethodDescriptorProto::client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16258 · function

```
bool google::protobuf::MethodDescriptorProto::client_streaming() const
```

Возвращает результат _internal_client_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16258–16261

```
16260 Возвращает _internal_client_streaming()
```

<a id="sym-1886281"></a>

## google::protobuf::MethodDescriptorProto::set_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16262 · function

```
void google::protobuf::MethodDescriptorProto::set_client_streaming(bool value)
```

AST · строки 16262–16266

```
16263 Вызывает _internal_set_client_streaming(value)
16264 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1886282"></a>

## google::protobuf::MethodDescriptorProto::_internal_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16267 · function

```
bool google::protobuf::MethodDescriptorProto::_internal_client_streaming() const
```

AST · строки 16267–16270

```
16268 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16269 Возвращает _impl_.client_streaming_
```

<a id="sym-1886283"></a>

## google::protobuf::MethodDescriptorProto::_internal_set_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16271 · function

```
void google::protobuf::MethodDescriptorProto::_internal_set_client_streaming(bool value)
```

AST · строки 16271–16274

```
16272 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16273 Записывает в _impl_.client_streaming_ значение value
```

<a id="sym-1886284"></a>

## google::protobuf::MethodDescriptorProto::has_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16277 · function

```
bool google::protobuf::MethodDescriptorProto::has_server_streaming() const
```

AST · строки 16277–16280

```
16278 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
16279 Возвращает value
```

<a id="sym-1886285"></a>

## google::protobuf::MethodDescriptorProto::clear_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16281 · function

```
void google::protobuf::MethodDescriptorProto::clear_server_streaming()
```

AST · строки 16281–16285

```
16282 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16283 Записывает в _impl_.server_streaming_ значение false
16284 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886286"></a>

## google::protobuf::MethodDescriptorProto::server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16286 · function

```
bool google::protobuf::MethodDescriptorProto::server_streaming() const
```

Возвращает результат _internal_server_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16286–16289

```
16288 Возвращает _internal_server_streaming()
```

<a id="sym-1886287"></a>

## google::protobuf::MethodDescriptorProto::set_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16290 · function

```
void google::protobuf::MethodDescriptorProto::set_server_streaming(bool value)
```

AST · строки 16290–16294

```
16291 Вызывает _internal_set_server_streaming(value)
16292 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1886288"></a>

## google::protobuf::MethodDescriptorProto::_internal_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16295 · function

```
bool google::protobuf::MethodDescriptorProto::_internal_server_streaming() const
```

AST · строки 16295–16298

```
16296 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16297 Возвращает _impl_.server_streaming_
```

<a id="sym-1886289"></a>

## google::protobuf::MethodDescriptorProto::_internal_set_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16299 · function

```
void google::protobuf::MethodDescriptorProto::_internal_set_server_streaming(bool value)
```

AST · строки 16299–16302

```
16300 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16301 Записывает в _impl_.server_streaming_ значение value
```

<a id="sym-1886290"></a>

## google::protobuf::FileOptions::has_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16309 · function

```
bool google::protobuf::FileOptions::has_java_package() const
```

AST · строки 16309–16312

```
16310 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
16311 Возвращает value
```

<a id="sym-1886291"></a>

## google::protobuf::FileOptions::clear_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16313 · function

```
void google::protobuf::FileOptions::clear_java_package()
```

AST · строки 16313–16317

```
16314 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16315 Вызывает _impl_.java_package_.ClearToEmpty()
16316 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886292"></a>

## google::protobuf::FileOptions::java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16318 · function

```
const std::string & google::protobuf::FileOptions::java_package() const
```

Возвращает результат _internal_java_package без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16318–16322

```
16321 Возвращает _internal_java_package()
```

<a id="sym-1886293"></a>

## google::protobuf::FileOptions::set_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16324 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_java_package(Arg_ && arg,Args_...args)
```

AST · строки 16324–16329

```
16325 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16326 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
16327 Вызывает _impl_.java_package_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886294"></a>

## google::protobuf::FileOptions::mutable_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16330 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_java_package()
```

Границы Ctags · строки 16330–16335

```
16332 Объявляет — std::string* _s = _internal_mutable_java_package();
16334 Возвращает _s
```

<a id="sym-1886295"></a>

## google::protobuf::FileOptions::_internal_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16336 · function

```
const std::string & google::protobuf::FileOptions::_internal_java_package() const
```

Границы Ctags · строки 16336–16339

```
16337 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16338 Возвращает _impl_.java_package_.Get()
```

<a id="sym-1886296"></a>

## google::protobuf::FileOptions::_internal_set_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16340 · function

```
void google::protobuf::FileOptions::_internal_set_java_package(const std::string & value)
```

AST · строки 16340–16344

```
16341 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16342 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
16343 Вызывает _impl_.java_package_.Set(value, GetArena())
```

<a id="sym-1886297"></a>

## google::protobuf::FileOptions::_internal_mutable_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16345 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_java_package()
```

Границы Ctags · строки 16345–16349

```
16346 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16347 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
16348 Возвращает _impl_.java_package_.Mutable( GetArena())
```

<a id="sym-1886298"></a>

## google::protobuf::FileOptions::release_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16350 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_java_package()
```

Границы Ctags · строки 16350–16362

```
16351 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16353 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
16354   Возвращает nullptr
16356 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
16357 Объявляет — auto* released = _impl_.java_package_.Release();
16358 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16359   Вызывает _impl_.java_package_.Set("", GetArena())
16361 Возвращает released
```

<a id="sym-1886299"></a>

## google::protobuf::FileOptions::set_allocated_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16363 · function

```
void google::protobuf::FileOptions::set_allocated_java_package(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16363–16375

```
16364 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16365 Если (value != nullptr)
16366   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
16367 Иначе
16368   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
16370 Вызывает _impl_.java_package_.SetAllocated(value, GetArena())
16371 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.java_package_.IsDefault())
16372   Вызывает _impl_.java_package_.Set("", GetArena())
```

<a id="sym-1886300"></a>

## google::protobuf::FileOptions::has_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16378 · function

```
bool google::protobuf::FileOptions::has_java_outer_classname() const
```

AST · строки 16378–16381

```
16379 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
16380 Возвращает value
```

<a id="sym-1886301"></a>

## google::protobuf::FileOptions::clear_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16382 · function

```
void google::protobuf::FileOptions::clear_java_outer_classname()
```

AST · строки 16382–16386

```
16383 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16384 Вызывает _impl_.java_outer_classname_.ClearToEmpty()
16385 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886302"></a>

## google::protobuf::FileOptions::java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16387 · function

```
const std::string & google::protobuf::FileOptions::java_outer_classname() const
```

Возвращает результат _internal_java_outer_classname без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16387–16391

```
16390 Возвращает _internal_java_outer_classname()
```

<a id="sym-1886303"></a>

## google::protobuf::FileOptions::set_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16393 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_java_outer_classname(Arg_ && arg,Args_...args)
```

AST · строки 16393–16398

```
16394 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16395 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16396 Вызывает _impl_.java_outer_classname_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886304"></a>

## google::protobuf::FileOptions::mutable_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16399 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_java_outer_classname()
```

Границы Ctags · строки 16399–16404

```
16401 Объявляет — std::string* _s = _internal_mutable_java_outer_classname();
16403 Возвращает _s
```

<a id="sym-1886305"></a>

## google::protobuf::FileOptions::_internal_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16405 · function

```
const std::string & google::protobuf::FileOptions::_internal_java_outer_classname() const
```

Границы Ctags · строки 16405–16408

```
16406 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16407 Возвращает _impl_.java_outer_classname_.Get()
```

<a id="sym-1886306"></a>

## google::protobuf::FileOptions::_internal_set_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16409 · function

```
void google::protobuf::FileOptions::_internal_set_java_outer_classname(const std::string & value)
```

AST · строки 16409–16413

```
16410 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16411 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16412 Вызывает _impl_.java_outer_classname_.Set(value, GetArena())
```

<a id="sym-1886307"></a>

## google::protobuf::FileOptions::_internal_mutable_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16414 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_java_outer_classname()
```

Границы Ctags · строки 16414–16418

```
16415 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16416 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16417 Возвращает _impl_.java_outer_classname_.Mutable( GetArena())
```

<a id="sym-1886308"></a>

## google::protobuf::FileOptions::release_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16419 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_java_outer_classname()
```

Границы Ctags · строки 16419–16431

```
16420 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16422 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
16423   Возвращает nullptr
16425 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
16426 Объявляет — auto* released = _impl_.java_outer_classname_.Release();
16427 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16428   Вызывает _impl_.java_outer_classname_.Set("", GetArena())
16430 Возвращает released
```

<a id="sym-1886309"></a>

## google::protobuf::FileOptions::set_allocated_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16432 · function

```
void google::protobuf::FileOptions::set_allocated_java_outer_classname(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16432–16444

```
16433 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16434 Если (value != nullptr)
16435   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
16436 Иначе
16437   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
16439 Вызывает _impl_.java_outer_classname_.SetAllocated(value, GetArena())
16440 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.java_outer_classname_.IsDefault())
16441   Вызывает _impl_.java_outer_classname_.Set("", GetArena())
```

<a id="sym-1886310"></a>

## google::protobuf::FileOptions::has_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16447 · function

```
bool google::protobuf::FileOptions::has_java_multiple_files() const
```

AST · строки 16447–16450

```
16448 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000800u) != 0;
16449 Возвращает value
```

<a id="sym-1886311"></a>

## google::protobuf::FileOptions::clear_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16451 · function

```
void google::protobuf::FileOptions::clear_java_multiple_files()
```

AST · строки 16451–16455

```
16452 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16453 Записывает в _impl_.java_multiple_files_ значение false
16454 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000800u
```

<a id="sym-1886312"></a>

## google::protobuf::FileOptions::java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16456 · function

```
bool google::protobuf::FileOptions::java_multiple_files() const
```

Возвращает результат _internal_java_multiple_files без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16456–16459

```
16458 Возвращает _internal_java_multiple_files()
```

<a id="sym-1886313"></a>

## google::protobuf::FileOptions::set_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16460 · function

```
void google::protobuf::FileOptions::set_java_multiple_files(bool value)
```

AST · строки 16460–16464

```
16461 Вызывает _internal_set_java_multiple_files(value)
16462 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000800u
```

<a id="sym-1886314"></a>

## google::protobuf::FileOptions::_internal_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16465 · function

```
bool google::protobuf::FileOptions::_internal_java_multiple_files() const
```

AST · строки 16465–16468

```
16466 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16467 Возвращает _impl_.java_multiple_files_
```

<a id="sym-1886315"></a>

## google::protobuf::FileOptions::_internal_set_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16469 · function

```
void google::protobuf::FileOptions::_internal_set_java_multiple_files(bool value)
```

AST · строки 16469–16472

```
16470 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16471 Записывает в _impl_.java_multiple_files_ значение value
```

<a id="sym-1886316"></a>

## google::protobuf::FileOptions::has_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16475 · function

```
bool google::protobuf::FileOptions::has_java_generate_equals_and_hash() const
```

AST · строки 16475–16478

```
16476 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00001000u) != 0;
16477 Возвращает value
```

<a id="sym-1886317"></a>

## google::protobuf::FileOptions::clear_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16479 · function

```
void google::protobuf::FileOptions::clear_java_generate_equals_and_hash()
```

AST · строки 16479–16483

```
16480 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16481 Записывает в _impl_.java_generate_equals_and_hash_ значение false
16482 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00001000u
```

<a id="sym-1886318"></a>

## google::protobuf::FileOptions::java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16484 · function

```
bool google::protobuf::FileOptions::java_generate_equals_and_hash() const
```

Возвращает результат _internal_java_generate_equals_and_hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16484–16487

```
16486 Возвращает _internal_java_generate_equals_and_hash()
```

<a id="sym-1886319"></a>

## google::protobuf::FileOptions::set_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16488 · function

```
void google::protobuf::FileOptions::set_java_generate_equals_and_hash(bool value)
```

AST · строки 16488–16492

```
16489 Вызывает _internal_set_java_generate_equals_and_hash(value)
16490 Обновляет _impl_._has_bits_[0] операцией |= с 0x00001000u
```

<a id="sym-1886320"></a>

## google::protobuf::FileOptions::_internal_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16493 · function

```
bool google::protobuf::FileOptions::_internal_java_generate_equals_and_hash() const
```

AST · строки 16493–16496

```
16494 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16495 Возвращает _impl_.java_generate_equals_and_hash_
```

<a id="sym-1886321"></a>

## google::protobuf::FileOptions::_internal_set_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16497 · function

```
void google::protobuf::FileOptions::_internal_set_java_generate_equals_and_hash(bool value)
```

AST · строки 16497–16500

```
16498 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16499 Записывает в _impl_.java_generate_equals_and_hash_ значение value
```

<a id="sym-1886322"></a>

## google::protobuf::FileOptions::has_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16503 · function

```
bool google::protobuf::FileOptions::has_java_string_check_utf8() const
```

AST · строки 16503–16506

```
16504 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00002000u) != 0;
16505 Возвращает value
```

<a id="sym-1886323"></a>

## google::protobuf::FileOptions::clear_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16507 · function

```
void google::protobuf::FileOptions::clear_java_string_check_utf8()
```

AST · строки 16507–16511

```
16508 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16509 Записывает в _impl_.java_string_check_utf8_ значение false
16510 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00002000u
```

<a id="sym-1886324"></a>

## google::protobuf::FileOptions::java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16512 · function

```
bool google::protobuf::FileOptions::java_string_check_utf8() const
```

Возвращает результат _internal_java_string_check_utf8 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16512–16515

```
16514 Возвращает _internal_java_string_check_utf8()
```

<a id="sym-1886325"></a>

## google::protobuf::FileOptions::set_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16516 · function

```
void google::protobuf::FileOptions::set_java_string_check_utf8(bool value)
```

AST · строки 16516–16520

```
16517 Вызывает _internal_set_java_string_check_utf8(value)
16518 Обновляет _impl_._has_bits_[0] операцией |= с 0x00002000u
```

<a id="sym-1886326"></a>

## google::protobuf::FileOptions::_internal_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16521 · function

```
bool google::protobuf::FileOptions::_internal_java_string_check_utf8() const
```

AST · строки 16521–16524

```
16522 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16523 Возвращает _impl_.java_string_check_utf8_
```

<a id="sym-1886327"></a>

## google::protobuf::FileOptions::_internal_set_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16525 · function

```
void google::protobuf::FileOptions::_internal_set_java_string_check_utf8(bool value)
```

AST · строки 16525–16528

```
16526 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16527 Записывает в _impl_.java_string_check_utf8_ значение value
```

<a id="sym-1886328"></a>

## google::protobuf::FileOptions::has_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16531 · function

```
bool google::protobuf::FileOptions::has_optimize_for() const
```

AST · строки 16531–16534

```
16532 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00040000u) != 0;
16533 Возвращает value
```

<a id="sym-1886329"></a>

## google::protobuf::FileOptions::clear_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16535 · function

```
void google::protobuf::FileOptions::clear_optimize_for()
```

AST · строки 16535–16539

```
16536 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16537 Записывает в _impl_.optimize_for_ значение 1
16538 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00040000u
```

<a id="sym-1886330"></a>

## google::protobuf::FileOptions::optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16540 · function

```
::google::protobuf::FileOptions_OptimizeMode google::protobuf::FileOptions::optimize_for() const
```

Возвращает результат _internal_optimize_for без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16540–16543

```
16542 Возвращает _internal_optimize_for()
```

<a id="sym-1886331"></a>

## google::protobuf::FileOptions::set_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16544 · function

```
void google::protobuf::FileOptions::set_optimize_for(::google::protobuf::FileOptions_OptimizeMode value)
```

AST · строки 16544–16548

```
16545 Вызывает _internal_set_optimize_for(value)
16546 Обновляет _impl_._has_bits_[0] операцией |= с 0x00040000u
```

<a id="sym-1886332"></a>

## google::protobuf::FileOptions::_internal_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16549 · function

```
::google::protobuf::FileOptions_OptimizeMode google::protobuf::FileOptions::_internal_optimize_for() const
```

AST · строки 16549–16552

```
16550 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16551 Возвращает static_cast<::google::protobuf::FileOptions_OptimizeMode>(_impl_.optimize_for_)
```

<a id="sym-1886333"></a>

## google::protobuf::FileOptions::_internal_set_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16553 · function

```
void google::protobuf::FileOptions::_internal_set_optimize_for(::google::protobuf::FileOptions_OptimizeMode value)
```

AST · строки 16553–16559

```
16554 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16556 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FileOptions_OptimizeMode_internal_data_))
16558 Записывает в _impl_.optimize_for_ значение value
```

<a id="sym-1886334"></a>

## google::protobuf::FileOptions::has_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16562 · function

```
bool google::protobuf::FileOptions::has_go_package() const
```

AST · строки 16562–16565

```
16563 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
16564 Возвращает value
```

<a id="sym-1886335"></a>

## google::protobuf::FileOptions::clear_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16566 · function

```
void google::protobuf::FileOptions::clear_go_package()
```

AST · строки 16566–16570

```
16567 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16568 Вызывает _impl_.go_package_.ClearToEmpty()
16569 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886336"></a>

## google::protobuf::FileOptions::go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16571 · function

```
const std::string & google::protobuf::FileOptions::go_package() const
```

Возвращает результат _internal_go_package без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16571–16575

```
16574 Возвращает _internal_go_package()
```

<a id="sym-1886337"></a>

## google::protobuf::FileOptions::set_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16577 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_go_package(Arg_ && arg,Args_...args)
```

AST · строки 16577–16582

```
16578 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16579 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16580 Вызывает _impl_.go_package_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886338"></a>

## google::protobuf::FileOptions::mutable_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16583 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_go_package()
```

Границы Ctags · строки 16583–16588

```
16585 Объявляет — std::string* _s = _internal_mutable_go_package();
16587 Возвращает _s
```

<a id="sym-1886339"></a>

## google::protobuf::FileOptions::_internal_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16589 · function

```
const std::string & google::protobuf::FileOptions::_internal_go_package() const
```

Границы Ctags · строки 16589–16592

```
16590 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16591 Возвращает _impl_.go_package_.Get()
```

<a id="sym-1886340"></a>

## google::protobuf::FileOptions::_internal_set_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16593 · function

```
void google::protobuf::FileOptions::_internal_set_go_package(const std::string & value)
```

AST · строки 16593–16597

```
16594 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16595 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16596 Вызывает _impl_.go_package_.Set(value, GetArena())
```

<a id="sym-1886341"></a>

## google::protobuf::FileOptions::_internal_mutable_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16598 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_go_package()
```

Границы Ctags · строки 16598–16602

```
16599 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16600 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16601 Возвращает _impl_.go_package_.Mutable( GetArena())
```

<a id="sym-1886342"></a>

## google::protobuf::FileOptions::release_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16603 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_go_package()
```

Границы Ctags · строки 16603–16615

```
16604 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16606 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
16607   Возвращает nullptr
16609 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
16610 Объявляет — auto* released = _impl_.go_package_.Release();
16611 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16612   Вызывает _impl_.go_package_.Set("", GetArena())
16614 Возвращает released
```

<a id="sym-1886343"></a>

## google::protobuf::FileOptions::set_allocated_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16616 · function

```
void google::protobuf::FileOptions::set_allocated_go_package(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16616–16628

```
16617 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16618 Если (value != nullptr)
16619   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
16620 Иначе
16621   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
16623 Вызывает _impl_.go_package_.SetAllocated(value, GetArena())
16624 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.go_package_.IsDefault())
16625   Вызывает _impl_.go_package_.Set("", GetArena())
```

<a id="sym-1886344"></a>

## google::protobuf::FileOptions::has_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16631 · function

```
bool google::protobuf::FileOptions::has_cc_generic_services() const
```

AST · строки 16631–16634

```
16632 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00004000u) != 0;
16633 Возвращает value
```

<a id="sym-1886345"></a>

## google::protobuf::FileOptions::clear_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16635 · function

```
void google::protobuf::FileOptions::clear_cc_generic_services()
```

AST · строки 16635–16639

```
16636 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16637 Записывает в _impl_.cc_generic_services_ значение false
16638 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00004000u
```

<a id="sym-1886346"></a>

## google::protobuf::FileOptions::cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16640 · function

```
bool google::protobuf::FileOptions::cc_generic_services() const
```

Возвращает результат _internal_cc_generic_services без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16640–16643

```
16642 Возвращает _internal_cc_generic_services()
```

<a id="sym-1886347"></a>

## google::protobuf::FileOptions::set_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16644 · function

```
void google::protobuf::FileOptions::set_cc_generic_services(bool value)
```

AST · строки 16644–16648

```
16645 Вызывает _internal_set_cc_generic_services(value)
16646 Обновляет _impl_._has_bits_[0] операцией |= с 0x00004000u
```

<a id="sym-1886348"></a>

## google::protobuf::FileOptions::_internal_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16649 · function

```
bool google::protobuf::FileOptions::_internal_cc_generic_services() const
```

AST · строки 16649–16652

```
16650 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16651 Возвращает _impl_.cc_generic_services_
```

<a id="sym-1886349"></a>

## google::protobuf::FileOptions::_internal_set_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16653 · function

```
void google::protobuf::FileOptions::_internal_set_cc_generic_services(bool value)
```

AST · строки 16653–16656

```
16654 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16655 Записывает в _impl_.cc_generic_services_ значение value
```

<a id="sym-1886350"></a>

## google::protobuf::FileOptions::has_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16659 · function

```
bool google::protobuf::FileOptions::has_java_generic_services() const
```

AST · строки 16659–16662

```
16660 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00008000u) != 0;
16661 Возвращает value
```

<a id="sym-1886351"></a>

## google::protobuf::FileOptions::clear_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16663 · function

```
void google::protobuf::FileOptions::clear_java_generic_services()
```

AST · строки 16663–16667

```
16664 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16665 Записывает в _impl_.java_generic_services_ значение false
16666 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00008000u
```

<a id="sym-1886352"></a>

## google::protobuf::FileOptions::java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16668 · function

```
bool google::protobuf::FileOptions::java_generic_services() const
```

Возвращает результат _internal_java_generic_services без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16668–16671

```
16670 Возвращает _internal_java_generic_services()
```

<a id="sym-1886353"></a>

## google::protobuf::FileOptions::set_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16672 · function

```
void google::protobuf::FileOptions::set_java_generic_services(bool value)
```

AST · строки 16672–16676

```
16673 Вызывает _internal_set_java_generic_services(value)
16674 Обновляет _impl_._has_bits_[0] операцией |= с 0x00008000u
```

<a id="sym-1886354"></a>

## google::protobuf::FileOptions::_internal_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16677 · function

```
bool google::protobuf::FileOptions::_internal_java_generic_services() const
```

AST · строки 16677–16680

```
16678 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16679 Возвращает _impl_.java_generic_services_
```

<a id="sym-1886355"></a>

## google::protobuf::FileOptions::_internal_set_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16681 · function

```
void google::protobuf::FileOptions::_internal_set_java_generic_services(bool value)
```

AST · строки 16681–16684

```
16682 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16683 Записывает в _impl_.java_generic_services_ значение value
```

<a id="sym-1886356"></a>

## google::protobuf::FileOptions::has_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16687 · function

```
bool google::protobuf::FileOptions::has_py_generic_services() const
```

AST · строки 16687–16690

```
16688 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00010000u) != 0;
16689 Возвращает value
```

<a id="sym-1886357"></a>

## google::protobuf::FileOptions::clear_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16691 · function

```
void google::protobuf::FileOptions::clear_py_generic_services()
```

AST · строки 16691–16695

```
16692 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16693 Записывает в _impl_.py_generic_services_ значение false
16694 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00010000u
```

<a id="sym-1886358"></a>

## google::protobuf::FileOptions::py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16696 · function

```
bool google::protobuf::FileOptions::py_generic_services() const
```

Возвращает результат _internal_py_generic_services без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16696–16699

```
16698 Возвращает _internal_py_generic_services()
```

<a id="sym-1886359"></a>

## google::protobuf::FileOptions::set_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16700 · function

```
void google::protobuf::FileOptions::set_py_generic_services(bool value)
```

AST · строки 16700–16704

```
16701 Вызывает _internal_set_py_generic_services(value)
16702 Обновляет _impl_._has_bits_[0] операцией |= с 0x00010000u
```

<a id="sym-1886360"></a>

## google::protobuf::FileOptions::_internal_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16705 · function

```
bool google::protobuf::FileOptions::_internal_py_generic_services() const
```

AST · строки 16705–16708

```
16706 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16707 Возвращает _impl_.py_generic_services_
```

<a id="sym-1886361"></a>

## google::protobuf::FileOptions::_internal_set_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16709 · function

```
void google::protobuf::FileOptions::_internal_set_py_generic_services(bool value)
```

AST · строки 16709–16712

```
16710 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16711 Записывает в _impl_.py_generic_services_ значение value
```

<a id="sym-1886362"></a>

## google::protobuf::FileOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16715 · function

```
bool google::protobuf::FileOptions::has_deprecated() const
```

AST · строки 16715–16718

```
16716 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00020000u) != 0;
16717 Возвращает value
```

<a id="sym-1886363"></a>

## google::protobuf::FileOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16719 · function

```
void google::protobuf::FileOptions::clear_deprecated()
```

AST · строки 16719–16723

```
16720 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16721 Записывает в _impl_.deprecated_ значение false
16722 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00020000u
```

<a id="sym-1886364"></a>

## google::protobuf::FileOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16724 · function

```
bool google::protobuf::FileOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16724–16727

```
16726 Возвращает _internal_deprecated()
```

<a id="sym-1886365"></a>

## google::protobuf::FileOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16728 · function

```
void google::protobuf::FileOptions::set_deprecated(bool value)
```

AST · строки 16728–16732

```
16729 Вызывает _internal_set_deprecated(value)
16730 Обновляет _impl_._has_bits_[0] операцией |= с 0x00020000u
```

<a id="sym-1886366"></a>

## google::protobuf::FileOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16733 · function

```
bool google::protobuf::FileOptions::_internal_deprecated() const
```

AST · строки 16733–16736

```
16734 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16735 Возвращает _impl_.deprecated_
```

<a id="sym-1886367"></a>

## google::protobuf::FileOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16737 · function

```
void google::protobuf::FileOptions::_internal_set_deprecated(bool value)
```

AST · строки 16737–16740

```
16738 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16739 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886368"></a>

## google::protobuf::FileOptions::has_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16743 · function

```
bool google::protobuf::FileOptions::has_cc_enable_arenas() const
```

AST · строки 16743–16746

```
16744 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00080000u) != 0;
16745 Возвращает value
```

<a id="sym-1886369"></a>

## google::protobuf::FileOptions::clear_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16747 · function

```
void google::protobuf::FileOptions::clear_cc_enable_arenas()
```

AST · строки 16747–16751

```
16748 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16749 Записывает в _impl_.cc_enable_arenas_ значение true
16750 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00080000u
```

<a id="sym-1886370"></a>

## google::protobuf::FileOptions::cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16752 · function

```
bool google::protobuf::FileOptions::cc_enable_arenas() const
```

Возвращает результат _internal_cc_enable_arenas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16752–16755

```
16754 Возвращает _internal_cc_enable_arenas()
```

<a id="sym-1886371"></a>

## google::protobuf::FileOptions::set_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16756 · function

```
void google::protobuf::FileOptions::set_cc_enable_arenas(bool value)
```

AST · строки 16756–16760

```
16757 Вызывает _internal_set_cc_enable_arenas(value)
16758 Обновляет _impl_._has_bits_[0] операцией |= с 0x00080000u
```

<a id="sym-1886372"></a>

## google::protobuf::FileOptions::_internal_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16761 · function

```
bool google::protobuf::FileOptions::_internal_cc_enable_arenas() const
```

AST · строки 16761–16764

```
16762 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16763 Возвращает _impl_.cc_enable_arenas_
```

<a id="sym-1886373"></a>

## google::protobuf::FileOptions::_internal_set_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16765 · function

```
void google::protobuf::FileOptions::_internal_set_cc_enable_arenas(bool value)
```

AST · строки 16765–16768

```
16766 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16767 Записывает в _impl_.cc_enable_arenas_ значение value
```

<a id="sym-1886374"></a>

## google::protobuf::FileOptions::has_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16771 · function

```
bool google::protobuf::FileOptions::has_objc_class_prefix() const
```

AST · строки 16771–16774

```
16772 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
16773 Возвращает value
```

<a id="sym-1886375"></a>

## google::protobuf::FileOptions::clear_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16775 · function

```
void google::protobuf::FileOptions::clear_objc_class_prefix()
```

AST · строки 16775–16779

```
16776 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16777 Вызывает _impl_.objc_class_prefix_.ClearToEmpty()
16778 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886376"></a>

## google::protobuf::FileOptions::objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16780 · function

```
const std::string & google::protobuf::FileOptions::objc_class_prefix() const
```

Возвращает результат _internal_objc_class_prefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16780–16784

```
16783 Возвращает _internal_objc_class_prefix()
```

<a id="sym-1886377"></a>

## google::protobuf::FileOptions::set_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16786 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_objc_class_prefix(Arg_ && arg,Args_...args)
```

AST · строки 16786–16791

```
16787 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16788 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16789 Вызывает _impl_.objc_class_prefix_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886378"></a>

## google::protobuf::FileOptions::mutable_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16792 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_objc_class_prefix()
```

Границы Ctags · строки 16792–16797

```
16794 Объявляет — std::string* _s = _internal_mutable_objc_class_prefix();
16796 Возвращает _s
```

<a id="sym-1886379"></a>

## google::protobuf::FileOptions::_internal_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16798 · function

```
const std::string & google::protobuf::FileOptions::_internal_objc_class_prefix() const
```

Границы Ctags · строки 16798–16801

```
16799 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16800 Возвращает _impl_.objc_class_prefix_.Get()
```

<a id="sym-1886380"></a>

## google::protobuf::FileOptions::_internal_set_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16802 · function

```
void google::protobuf::FileOptions::_internal_set_objc_class_prefix(const std::string & value)
```

AST · строки 16802–16806

```
16803 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16804 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16805 Вызывает _impl_.objc_class_prefix_.Set(value, GetArena())
```

<a id="sym-1886381"></a>

## google::protobuf::FileOptions::_internal_mutable_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16807 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_objc_class_prefix()
```

Границы Ctags · строки 16807–16811

```
16808 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16809 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16810 Возвращает _impl_.objc_class_prefix_.Mutable( GetArena())
```

<a id="sym-1886382"></a>

## google::protobuf::FileOptions::release_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16812 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_objc_class_prefix()
```

Границы Ctags · строки 16812–16824

```
16813 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16815 Если ((_impl_._has_bits_[0] & 0x00000008u) == 0)
16816   Возвращает nullptr
16818 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
16819 Объявляет — auto* released = _impl_.objc_class_prefix_.Release();
16820 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16821   Вызывает _impl_.objc_class_prefix_.Set("", GetArena())
16823 Возвращает released
```

<a id="sym-1886383"></a>

## google::protobuf::FileOptions::set_allocated_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16825 · function

```
void google::protobuf::FileOptions::set_allocated_objc_class_prefix(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16825–16837

```
16826 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16827 Если (value != nullptr)
16828   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
16829 Иначе
16830   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
16832 Вызывает _impl_.objc_class_prefix_.SetAllocated(value, GetArena())
16833 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.objc_class_prefix_.IsDefault())
16834   Вызывает _impl_.objc_class_prefix_.Set("", GetArena())
```

<a id="sym-1886384"></a>

## google::protobuf::FileOptions::has_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16840 · function

```
bool google::protobuf::FileOptions::has_csharp_namespace() const
```

AST · строки 16840–16843

```
16841 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
16842 Возвращает value
```

<a id="sym-1886385"></a>

## google::protobuf::FileOptions::clear_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16844 · function

```
void google::protobuf::FileOptions::clear_csharp_namespace()
```

AST · строки 16844–16848

```
16845 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16846 Вызывает _impl_.csharp_namespace_.ClearToEmpty()
16847 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886386"></a>

## google::protobuf::FileOptions::csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16849 · function

```
const std::string & google::protobuf::FileOptions::csharp_namespace() const
```

Возвращает результат _internal_csharp_namespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16849–16853

```
16852 Возвращает _internal_csharp_namespace()
```

<a id="sym-1886387"></a>

## google::protobuf::FileOptions::set_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16855 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_csharp_namespace(Arg_ && arg,Args_...args)
```

AST · строки 16855–16860

```
16856 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16857 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
16858 Вызывает _impl_.csharp_namespace_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886388"></a>

## google::protobuf::FileOptions::mutable_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16861 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_csharp_namespace()
```

Границы Ctags · строки 16861–16866

```
16863 Объявляет — std::string* _s = _internal_mutable_csharp_namespace();
16865 Возвращает _s
```

<a id="sym-1886389"></a>

## google::protobuf::FileOptions::_internal_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16867 · function

```
const std::string & google::protobuf::FileOptions::_internal_csharp_namespace() const
```

Границы Ctags · строки 16867–16870

```
16868 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16869 Возвращает _impl_.csharp_namespace_.Get()
```

<a id="sym-1886390"></a>

## google::protobuf::FileOptions::_internal_set_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16871 · function

```
void google::protobuf::FileOptions::_internal_set_csharp_namespace(const std::string & value)
```

AST · строки 16871–16875

```
16872 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16873 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
16874 Вызывает _impl_.csharp_namespace_.Set(value, GetArena())
```

<a id="sym-1886391"></a>

## google::protobuf::FileOptions::_internal_mutable_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16876 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_csharp_namespace()
```

Границы Ctags · строки 16876–16880

```
16877 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16878 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
16879 Возвращает _impl_.csharp_namespace_.Mutable( GetArena())
```

<a id="sym-1886392"></a>

## google::protobuf::FileOptions::release_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16881 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_csharp_namespace()
```

Границы Ctags · строки 16881–16893

```
16882 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16884 Если ((_impl_._has_bits_[0] & 0x00000010u) == 0)
16885   Возвращает nullptr
16887 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
16888 Объявляет — auto* released = _impl_.csharp_namespace_.Release();
16889 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16890   Вызывает _impl_.csharp_namespace_.Set("", GetArena())
16892 Возвращает released
```

<a id="sym-1886393"></a>

## google::protobuf::FileOptions::set_allocated_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16894 · function

```
void google::protobuf::FileOptions::set_allocated_csharp_namespace(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16894–16906

```
16895 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16896 Если (value != nullptr)
16897   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
16898 Иначе
16899   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
16901 Вызывает _impl_.csharp_namespace_.SetAllocated(value, GetArena())
16902 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.csharp_namespace_.IsDefault())
16903   Вызывает _impl_.csharp_namespace_.Set("", GetArena())
```

<a id="sym-1886394"></a>

## google::protobuf::FileOptions::has_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16909 · function

```
bool google::protobuf::FileOptions::has_swift_prefix() const
```

AST · строки 16909–16912

```
16910 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
16911 Возвращает value
```

<a id="sym-1886395"></a>

## google::protobuf::FileOptions::clear_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16913 · function

```
void google::protobuf::FileOptions::clear_swift_prefix()
```

AST · строки 16913–16917

```
16914 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16915 Вызывает _impl_.swift_prefix_.ClearToEmpty()
16916 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886396"></a>

## google::protobuf::FileOptions::swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16918 · function

```
const std::string & google::protobuf::FileOptions::swift_prefix() const
```

Возвращает результат _internal_swift_prefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16918–16922

```
16921 Возвращает _internal_swift_prefix()
```

<a id="sym-1886397"></a>

## google::protobuf::FileOptions::set_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16924 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_swift_prefix(Arg_ && arg,Args_...args)
```

AST · строки 16924–16929

```
16925 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16926 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
16927 Вызывает _impl_.swift_prefix_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886398"></a>

## google::protobuf::FileOptions::mutable_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16930 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_swift_prefix()
```

Границы Ctags · строки 16930–16935

```
16932 Объявляет — std::string* _s = _internal_mutable_swift_prefix();
16934 Возвращает _s
```

<a id="sym-1886399"></a>

## google::protobuf::FileOptions::_internal_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16936 · function

```
const std::string & google::protobuf::FileOptions::_internal_swift_prefix() const
```

Границы Ctags · строки 16936–16939

```
16937 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
16938 Возвращает _impl_.swift_prefix_.Get()
```

<a id="sym-1886400"></a>

## google::protobuf::FileOptions::_internal_set_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16940 · function

```
void google::protobuf::FileOptions::_internal_set_swift_prefix(const std::string & value)
```

AST · строки 16940–16944

```
16941 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16942 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
16943 Вызывает _impl_.swift_prefix_.Set(value, GetArena())
```

<a id="sym-1886401"></a>

## google::protobuf::FileOptions::_internal_mutable_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16945 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_swift_prefix()
```

Границы Ctags · строки 16945–16949

```
16946 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16947 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
16948 Возвращает _impl_.swift_prefix_.Mutable( GetArena())
```

<a id="sym-1886402"></a>

## google::protobuf::FileOptions::release_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16950 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_swift_prefix()
```

Границы Ctags · строки 16950–16962

```
16951 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16953 Если ((_impl_._has_bits_[0] & 0x00000020u) == 0)
16954   Возвращает nullptr
16956 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
16957 Объявляет — auto* released = _impl_.swift_prefix_.Release();
16958 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
16959   Вызывает _impl_.swift_prefix_.Set("", GetArena())
16961 Возвращает released
```

<a id="sym-1886403"></a>

## google::protobuf::FileOptions::set_allocated_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16963 · function

```
void google::protobuf::FileOptions::set_allocated_swift_prefix(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 16963–16975

```
16964 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16965 Если (value != nullptr)
16966   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
16967 Иначе
16968   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
16970 Вызывает _impl_.swift_prefix_.SetAllocated(value, GetArena())
16971 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.swift_prefix_.IsDefault())
16972   Вызывает _impl_.swift_prefix_.Set("", GetArena())
```

<a id="sym-1886404"></a>

## google::protobuf::FileOptions::has_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16978 · function

```
bool google::protobuf::FileOptions::has_php_class_prefix() const
```

AST · строки 16978–16981

```
16979 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000040u) != 0;
16980 Возвращает value
```

<a id="sym-1886405"></a>

## google::protobuf::FileOptions::clear_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16982 · function

```
void google::protobuf::FileOptions::clear_php_class_prefix()
```

AST · строки 16982–16986

```
16983 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16984 Вызывает _impl_.php_class_prefix_.ClearToEmpty()
16985 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-1886406"></a>

## google::protobuf::FileOptions::php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16987 · function

```
const std::string & google::protobuf::FileOptions::php_class_prefix() const
```

Возвращает результат _internal_php_class_prefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16987–16991

```
16990 Возвращает _internal_php_class_prefix()
```

<a id="sym-1886407"></a>

## google::protobuf::FileOptions::set_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16993 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_php_class_prefix(Arg_ && arg,Args_...args)
```

AST · строки 16993–16998

```
16994 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
16995 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
16996 Вызывает _impl_.php_class_prefix_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886408"></a>

## google::protobuf::FileOptions::mutable_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 16999 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_php_class_prefix()
```

Границы Ctags · строки 16999–17004

```
17001 Объявляет — std::string* _s = _internal_mutable_php_class_prefix();
17003 Возвращает _s
```

<a id="sym-1886409"></a>

## google::protobuf::FileOptions::_internal_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17005 · function

```
const std::string & google::protobuf::FileOptions::_internal_php_class_prefix() const
```

Границы Ctags · строки 17005–17008

```
17006 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17007 Возвращает _impl_.php_class_prefix_.Get()
```

<a id="sym-1886410"></a>

## google::protobuf::FileOptions::_internal_set_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17009 · function

```
void google::protobuf::FileOptions::_internal_set_php_class_prefix(const std::string & value)
```

AST · строки 17009–17013

```
17010 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17011 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
17012 Вызывает _impl_.php_class_prefix_.Set(value, GetArena())
```

<a id="sym-1886411"></a>

## google::protobuf::FileOptions::_internal_mutable_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17014 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_php_class_prefix()
```

Границы Ctags · строки 17014–17018

```
17015 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17016 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
17017 Возвращает _impl_.php_class_prefix_.Mutable( GetArena())
```

<a id="sym-1886412"></a>

## google::protobuf::FileOptions::release_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17019 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_php_class_prefix()
```

Границы Ctags · строки 17019–17031

```
17020 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17022 Если ((_impl_._has_bits_[0] & 0x00000040u) == 0)
17023   Возвращает nullptr
17025 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
17026 Объявляет — auto* released = _impl_.php_class_prefix_.Release();
17027 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17028   Вызывает _impl_.php_class_prefix_.Set("", GetArena())
17030 Возвращает released
```

<a id="sym-1886413"></a>

## google::protobuf::FileOptions::set_allocated_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17032 · function

```
void google::protobuf::FileOptions::set_allocated_php_class_prefix(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17032–17044

```
17033 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17034 Если (value != nullptr)
17035   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
17036 Иначе
17037   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
17039 Вызывает _impl_.php_class_prefix_.SetAllocated(value, GetArena())
17040 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.php_class_prefix_.IsDefault())
17041   Вызывает _impl_.php_class_prefix_.Set("", GetArena())
```

<a id="sym-1886414"></a>

## google::protobuf::FileOptions::has_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17047 · function

```
bool google::protobuf::FileOptions::has_php_namespace() const
```

AST · строки 17047–17050

```
17048 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000080u) != 0;
17049 Возвращает value
```

<a id="sym-1886415"></a>

## google::protobuf::FileOptions::clear_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17051 · function

```
void google::protobuf::FileOptions::clear_php_namespace()
```

AST · строки 17051–17055

```
17052 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17053 Вызывает _impl_.php_namespace_.ClearToEmpty()
17054 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000080u
```

<a id="sym-1886416"></a>

## google::protobuf::FileOptions::php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17056 · function

```
const std::string & google::protobuf::FileOptions::php_namespace() const
```

Возвращает результат _internal_php_namespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17056–17060

```
17059 Возвращает _internal_php_namespace()
```

<a id="sym-1886417"></a>

## google::protobuf::FileOptions::set_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17062 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_php_namespace(Arg_ && arg,Args_...args)
```

AST · строки 17062–17067

```
17063 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17064 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
17065 Вызывает _impl_.php_namespace_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886418"></a>

## google::protobuf::FileOptions::mutable_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17068 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_php_namespace()
```

Границы Ctags · строки 17068–17073

```
17070 Объявляет — std::string* _s = _internal_mutable_php_namespace();
17072 Возвращает _s
```

<a id="sym-1886419"></a>

## google::protobuf::FileOptions::_internal_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17074 · function

```
const std::string & google::protobuf::FileOptions::_internal_php_namespace() const
```

Границы Ctags · строки 17074–17077

```
17075 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17076 Возвращает _impl_.php_namespace_.Get()
```

<a id="sym-1886420"></a>

## google::protobuf::FileOptions::_internal_set_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17078 · function

```
void google::protobuf::FileOptions::_internal_set_php_namespace(const std::string & value)
```

AST · строки 17078–17082

```
17079 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17080 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
17081 Вызывает _impl_.php_namespace_.Set(value, GetArena())
```

<a id="sym-1886421"></a>

## google::protobuf::FileOptions::_internal_mutable_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17083 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_php_namespace()
```

Границы Ctags · строки 17083–17087

```
17084 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17085 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
17086 Возвращает _impl_.php_namespace_.Mutable( GetArena())
```

<a id="sym-1886422"></a>

## google::protobuf::FileOptions::release_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17088 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_php_namespace()
```

Границы Ctags · строки 17088–17100

```
17089 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17091 Если ((_impl_._has_bits_[0] & 0x00000080u) == 0)
17092   Возвращает nullptr
17094 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000080u
17095 Объявляет — auto* released = _impl_.php_namespace_.Release();
17096 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17097   Вызывает _impl_.php_namespace_.Set("", GetArena())
17099 Возвращает released
```

<a id="sym-1886423"></a>

## google::protobuf::FileOptions::set_allocated_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17101 · function

```
void google::protobuf::FileOptions::set_allocated_php_namespace(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17101–17113

```
17102 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17103 Если (value != nullptr)
17104   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
17105 Иначе
17106   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000080u
17108 Вызывает _impl_.php_namespace_.SetAllocated(value, GetArena())
17109 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.php_namespace_.IsDefault())
17110   Вызывает _impl_.php_namespace_.Set("", GetArena())
```

<a id="sym-1886424"></a>

## google::protobuf::FileOptions::has_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17116 · function

```
bool google::protobuf::FileOptions::has_php_metadata_namespace() const
```

AST · строки 17116–17119

```
17117 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000100u) != 0;
17118 Возвращает value
```

<a id="sym-1886425"></a>

## google::protobuf::FileOptions::clear_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17120 · function

```
void google::protobuf::FileOptions::clear_php_metadata_namespace()
```

AST · строки 17120–17124

```
17121 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17122 Вызывает _impl_.php_metadata_namespace_.ClearToEmpty()
17123 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000100u
```

<a id="sym-1886426"></a>

## google::protobuf::FileOptions::php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17125 · function

```
const std::string & google::protobuf::FileOptions::php_metadata_namespace() const
```

Возвращает результат _internal_php_metadata_namespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17125–17129

```
17128 Возвращает _internal_php_metadata_namespace()
```

<a id="sym-1886427"></a>

## google::protobuf::FileOptions::set_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17131 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_php_metadata_namespace(Arg_ && arg,Args_...args)
```

AST · строки 17131–17136

```
17132 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17133 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
17134 Вызывает _impl_.php_metadata_namespace_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886428"></a>

## google::protobuf::FileOptions::mutable_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17137 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_php_metadata_namespace()
```

Границы Ctags · строки 17137–17142

```
17139 Объявляет — std::string* _s = _internal_mutable_php_metadata_namespace();
17141 Возвращает _s
```

<a id="sym-1886429"></a>

## google::protobuf::FileOptions::_internal_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17143 · function

```
const std::string & google::protobuf::FileOptions::_internal_php_metadata_namespace() const
```

Границы Ctags · строки 17143–17146

```
17144 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17145 Возвращает _impl_.php_metadata_namespace_.Get()
```

<a id="sym-1886430"></a>

## google::protobuf::FileOptions::_internal_set_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17147 · function

```
void google::protobuf::FileOptions::_internal_set_php_metadata_namespace(const std::string & value)
```

AST · строки 17147–17151

```
17148 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17149 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
17150 Вызывает _impl_.php_metadata_namespace_.Set(value, GetArena())
```

<a id="sym-1886431"></a>

## google::protobuf::FileOptions::_internal_mutable_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17152 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_php_metadata_namespace()
```

Границы Ctags · строки 17152–17156

```
17153 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17154 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
17155 Возвращает _impl_.php_metadata_namespace_.Mutable( GetArena())
```

<a id="sym-1886432"></a>

## google::protobuf::FileOptions::release_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17157 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_php_metadata_namespace()
```

Границы Ctags · строки 17157–17169

```
17158 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17160 Если ((_impl_._has_bits_[0] & 0x00000100u) == 0)
17161   Возвращает nullptr
17163 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000100u
17164 Объявляет — auto* released = _impl_.php_metadata_namespace_.Release();
17165 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17166   Вызывает _impl_.php_metadata_namespace_.Set("", GetArena())
17168 Возвращает released
```

<a id="sym-1886433"></a>

## google::protobuf::FileOptions::set_allocated_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17170 · function

```
void google::protobuf::FileOptions::set_allocated_php_metadata_namespace(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17170–17182

```
17171 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17172 Если (value != nullptr)
17173   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
17174 Иначе
17175   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000100u
17177 Вызывает _impl_.php_metadata_namespace_.SetAllocated(value, GetArena())
17178 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.php_metadata_namespace_.IsDefault())
17179   Вызывает _impl_.php_metadata_namespace_.Set("", GetArena())
```

<a id="sym-1886434"></a>

## google::protobuf::FileOptions::has_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17185 · function

```
bool google::protobuf::FileOptions::has_ruby_package() const
```

AST · строки 17185–17188

```
17186 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000200u) != 0;
17187 Возвращает value
```

<a id="sym-1886435"></a>

## google::protobuf::FileOptions::clear_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17189 · function

```
void google::protobuf::FileOptions::clear_ruby_package()
```

AST · строки 17189–17193

```
17190 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17191 Вызывает _impl_.ruby_package_.ClearToEmpty()
17192 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000200u
```

<a id="sym-1886436"></a>

## google::protobuf::FileOptions::ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17194 · function

```
const std::string & google::protobuf::FileOptions::ruby_package() const
```

Возвращает результат _internal_ruby_package без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17194–17198

```
17197 Возвращает _internal_ruby_package()
```

<a id="sym-1886437"></a>

## google::protobuf::FileOptions::set_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17200 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FileOptions::set_ruby_package(Arg_ && arg,Args_...args)
```

AST · строки 17200–17205

```
17201 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17202 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
17203 Вызывает _impl_.ruby_package_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886438"></a>

## google::protobuf::FileOptions::mutable_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17206 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_ruby_package()
```

Границы Ctags · строки 17206–17211

```
17208 Объявляет — std::string* _s = _internal_mutable_ruby_package();
17210 Возвращает _s
```

<a id="sym-1886439"></a>

## google::protobuf::FileOptions::_internal_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17212 · function

```
const std::string & google::protobuf::FileOptions::_internal_ruby_package() const
```

Границы Ctags · строки 17212–17215

```
17213 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17214 Возвращает _impl_.ruby_package_.Get()
```

<a id="sym-1886440"></a>

## google::protobuf::FileOptions::_internal_set_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17216 · function

```
void google::protobuf::FileOptions::_internal_set_ruby_package(const std::string & value)
```

AST · строки 17216–17220

```
17217 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17218 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
17219 Вызывает _impl_.ruby_package_.Set(value, GetArena())
```

<a id="sym-1886441"></a>

## google::protobuf::FileOptions::_internal_mutable_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17221 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_ruby_package()
```

Границы Ctags · строки 17221–17225

```
17222 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17223 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
17224 Возвращает _impl_.ruby_package_.Mutable( GetArena())
```

<a id="sym-1886442"></a>

## google::protobuf::FileOptions::release_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17226 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_ruby_package()
```

Границы Ctags · строки 17226–17238

```
17227 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17229 Если ((_impl_._has_bits_[0] & 0x00000200u) == 0)
17230   Возвращает nullptr
17232 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000200u
17233 Объявляет — auto* released = _impl_.ruby_package_.Release();
17234 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17235   Вызывает _impl_.ruby_package_.Set("", GetArena())
17237 Возвращает released
```

<a id="sym-1886443"></a>

## google::protobuf::FileOptions::set_allocated_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17239 · function

```
void google::protobuf::FileOptions::set_allocated_ruby_package(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17239–17251

```
17240 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17241 Если (value != nullptr)
17242   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
17243 Иначе
17244   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000200u
17246 Вызывает _impl_.ruby_package_.SetAllocated(value, GetArena())
17247 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.ruby_package_.IsDefault())
17248   Вызывает _impl_.ruby_package_.Set("", GetArena())
```

<a id="sym-1886444"></a>

## google::protobuf::FileOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17254 · function

```
bool google::protobuf::FileOptions::has_features() const
```

AST · строки 17254–17258

```
17255 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000400u) != 0;
17256 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
17257 Возвращает value
```

<a id="sym-1886445"></a>

## google::protobuf::FileOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17259 · function

```
void google::protobuf::FileOptions::clear_features()
```

AST · строки 17259–17263

```
17260 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17261 Если (_impl_.features_ != nullptr)
17261   Вызывает _impl_.features_->Clear()
17262 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
```

<a id="sym-1886446"></a>

## google::protobuf::FileOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17264 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FileOptions::_internal_features() const
```

Границы Ctags · строки 17264–17268

```
17265 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17266 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
17267 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886447"></a>

## google::protobuf::FileOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17269 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FileOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17269–17272

```
17271 Возвращает _internal_features()
```

<a id="sym-1886448"></a>

## google::protobuf::FileOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17273 · function

```
void google::protobuf::FileOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 17273–17286

```
17275 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17276 Если (GetArena() == nullptr)
17277   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
17279 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
17280 Если (value != nullptr)
17281   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000400u
17282 Иначе
17283   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
```

<a id="sym-1886449"></a>

## google::protobuf::FileOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17287 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FileOptions::release_features()
```

Границы Ctags · строки 17287–17305

```
17288 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17290 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
17291 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
17292 Записывает в _impl_.features_ значение nullptr
17293 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
17294   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
17295   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
17296   Если (GetArena() == nullptr)
17297     Операция — delete old
17299 Иначе
17300   Если (GetArena() != nullptr)
17301     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
17304 Возвращает released
```

<a id="sym-1886450"></a>

## google::protobuf::FileOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17306 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FileOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 17306–17314

```
17307 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17310 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
17311 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
17312 Записывает в _impl_.features_ значение nullptr
17313 Возвращает temp
```

<a id="sym-1886451"></a>

## google::protobuf::FileOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17315 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_features()
```

Границы Ctags · строки 17315–17322

```
17316 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17317 Если (_impl_.features_ == nullptr)
17318   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
17319   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
17321 Возвращает _impl_.features_
```

<a id="sym-1886452"></a>

## google::protobuf::FileOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17323 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_features()
```

Границы Ctags · строки 17323–17329

```
17325 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000400u
17326 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
17328 Возвращает _msg
```

<a id="sym-1886453"></a>

## google::protobuf::FileOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17330 · function

```
void google::protobuf::FileOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 17330–17349

```
17331 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
17332 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17333 Если (message_arena == nullptr)
17334   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
17337 Если (value != nullptr)
17338   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
17339   Если (message_arena != submessage_arena)
17340     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
17342   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000400u
17343 Иначе
17344   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
17347 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886454"></a>

## google::protobuf::FileOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17352 · function

```
int google::protobuf::FileOptions::_internal_uninterpreted_option_size() const
```

AST · строки 17352–17354

```
17353 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886455"></a>

## google::protobuf::FileOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17355 · function

```
int google::protobuf::FileOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17355–17357

```
17356 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886456"></a>

## google::protobuf::FileOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17358 · function

```
void google::protobuf::FileOptions::clear_uninterpreted_option()
```

AST · строки 17358–17361

```
17359 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17360 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886457"></a>

## google::protobuf::FileOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17362 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 17362–17366

```
17365 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886458"></a>

## google::protobuf::FileOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17367 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::FileOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 17367–17372

```
17370 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17371 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886459"></a>

## google::protobuf::FileOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17373 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::FileOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 17373–17377

```
17376 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886460"></a>

## google::protobuf::FileOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17378 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::FileOptions::add_uninterpreted_option()
```

Границы Ctags · строки 17378–17384

```
17380 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17381 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
17383 Возвращает _add
```

<a id="sym-1886461"></a>

## google::protobuf::FileOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17385 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::FileOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17385–17389

```
17388 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886462"></a>

## google::protobuf::FileOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17391 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::FileOptions::_internal_uninterpreted_option() const
```

AST · строки 17391–17394

```
17392 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17393 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886463"></a>

## google::protobuf::FileOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17396 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::FileOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 17396–17399

```
17397 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17398 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886464"></a>

## google::protobuf::MessageOptions::has_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17406 · function

```
bool google::protobuf::MessageOptions::has_message_set_wire_format() const
```

AST · строки 17406–17409

```
17407 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
17408 Возвращает value
```

<a id="sym-1886465"></a>

## google::protobuf::MessageOptions::clear_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17410 · function

```
void google::protobuf::MessageOptions::clear_message_set_wire_format()
```

AST · строки 17410–17414

```
17411 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17412 Записывает в _impl_.message_set_wire_format_ значение false
17413 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886466"></a>

## google::protobuf::MessageOptions::message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17415 · function

```
bool google::protobuf::MessageOptions::message_set_wire_format() const
```

Возвращает результат _internal_message_set_wire_format без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17415–17418

```
17417 Возвращает _internal_message_set_wire_format()
```

<a id="sym-1886467"></a>

## google::protobuf::MessageOptions::set_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17419 · function

```
void google::protobuf::MessageOptions::set_message_set_wire_format(bool value)
```

AST · строки 17419–17423

```
17420 Вызывает _internal_set_message_set_wire_format(value)
17421 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886468"></a>

## google::protobuf::MessageOptions::_internal_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17424 · function

```
bool google::protobuf::MessageOptions::_internal_message_set_wire_format() const
```

AST · строки 17424–17427

```
17425 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17426 Возвращает _impl_.message_set_wire_format_
```

<a id="sym-1886469"></a>

## google::protobuf::MessageOptions::_internal_set_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17428 · function

```
void google::protobuf::MessageOptions::_internal_set_message_set_wire_format(bool value)
```

AST · строки 17428–17431

```
17429 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17430 Записывает в _impl_.message_set_wire_format_ значение value
```

<a id="sym-1886470"></a>

## google::protobuf::MessageOptions::has_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17434 · function

```
bool google::protobuf::MessageOptions::has_no_standard_descriptor_accessor() const
```

AST · строки 17434–17437

```
17435 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
17436 Возвращает value
```

<a id="sym-1886471"></a>

## google::protobuf::MessageOptions::clear_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17438 · function

```
void google::protobuf::MessageOptions::clear_no_standard_descriptor_accessor()
```

AST · строки 17438–17442

```
17439 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17440 Записывает в _impl_.no_standard_descriptor_accessor_ значение false
17441 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886472"></a>

## google::protobuf::MessageOptions::no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17443 · function

```
bool google::protobuf::MessageOptions::no_standard_descriptor_accessor() const
```

Возвращает результат _internal_no_standard_descriptor_accessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17443–17446

```
17445 Возвращает _internal_no_standard_descriptor_accessor()
```

<a id="sym-1886473"></a>

## google::protobuf::MessageOptions::set_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17447 · function

```
void google::protobuf::MessageOptions::set_no_standard_descriptor_accessor(bool value)
```

AST · строки 17447–17451

```
17448 Вызывает _internal_set_no_standard_descriptor_accessor(value)
17449 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886474"></a>

## google::protobuf::MessageOptions::_internal_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17452 · function

```
bool google::protobuf::MessageOptions::_internal_no_standard_descriptor_accessor() const
```

AST · строки 17452–17455

```
17453 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17454 Возвращает _impl_.no_standard_descriptor_accessor_
```

<a id="sym-1886475"></a>

## google::protobuf::MessageOptions::_internal_set_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17456 · function

```
void google::protobuf::MessageOptions::_internal_set_no_standard_descriptor_accessor(bool value)
```

AST · строки 17456–17459

```
17457 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17458 Записывает в _impl_.no_standard_descriptor_accessor_ значение value
```

<a id="sym-1886476"></a>

## google::protobuf::MessageOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17462 · function

```
bool google::protobuf::MessageOptions::has_deprecated() const
```

AST · строки 17462–17465

```
17463 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
17464 Возвращает value
```

<a id="sym-1886477"></a>

## google::protobuf::MessageOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17466 · function

```
void google::protobuf::MessageOptions::clear_deprecated()
```

AST · строки 17466–17470

```
17467 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17468 Записывает в _impl_.deprecated_ значение false
17469 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886478"></a>

## google::protobuf::MessageOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17471 · function

```
bool google::protobuf::MessageOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17471–17474

```
17473 Возвращает _internal_deprecated()
```

<a id="sym-1886479"></a>

## google::protobuf::MessageOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17475 · function

```
void google::protobuf::MessageOptions::set_deprecated(bool value)
```

AST · строки 17475–17479

```
17476 Вызывает _internal_set_deprecated(value)
17477 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886480"></a>

## google::protobuf::MessageOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17480 · function

```
bool google::protobuf::MessageOptions::_internal_deprecated() const
```

AST · строки 17480–17483

```
17481 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17482 Возвращает _impl_.deprecated_
```

<a id="sym-1886481"></a>

## google::protobuf::MessageOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17484 · function

```
void google::protobuf::MessageOptions::_internal_set_deprecated(bool value)
```

AST · строки 17484–17487

```
17485 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17486 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886482"></a>

## google::protobuf::MessageOptions::has_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17490 · function

```
bool google::protobuf::MessageOptions::has_map_entry() const
```

AST · строки 17490–17493

```
17491 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
17492 Возвращает value
```

<a id="sym-1886483"></a>

## google::protobuf::MessageOptions::clear_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17494 · function

```
void google::protobuf::MessageOptions::clear_map_entry()
```

AST · строки 17494–17498

```
17495 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17496 Записывает в _impl_.map_entry_ значение false
17497 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886484"></a>

## google::protobuf::MessageOptions::map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17499 · function

```
bool google::protobuf::MessageOptions::map_entry() const
```

Возвращает результат _internal_map_entry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17499–17502

```
17501 Возвращает _internal_map_entry()
```

<a id="sym-1886485"></a>

## google::protobuf::MessageOptions::set_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17503 · function

```
void google::protobuf::MessageOptions::set_map_entry(bool value)
```

AST · строки 17503–17507

```
17504 Вызывает _internal_set_map_entry(value)
17505 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1886486"></a>

## google::protobuf::MessageOptions::_internal_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17508 · function

```
bool google::protobuf::MessageOptions::_internal_map_entry() const
```

AST · строки 17508–17511

```
17509 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17510 Возвращает _impl_.map_entry_
```

<a id="sym-1886487"></a>

## google::protobuf::MessageOptions::_internal_set_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17512 · function

```
void google::protobuf::MessageOptions::_internal_set_map_entry(bool value)
```

AST · строки 17512–17515

```
17513 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17514 Записывает в _impl_.map_entry_ значение value
```

<a id="sym-1886488"></a>

## google::protobuf::MessageOptions::has_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17518 · function

```
bool google::protobuf::MessageOptions::has_deprecated_legacy_json_field_conflicts() const
```

AST · строки 17518–17521

```
17519 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
17520 Возвращает value
```

<a id="sym-1886489"></a>

## google::protobuf::MessageOptions::clear_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17522 · function

```
void google::protobuf::MessageOptions::clear_deprecated_legacy_json_field_conflicts()
```

AST · строки 17522–17526

```
17523 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17524 Записывает в _impl_.deprecated_legacy_json_field_conflicts_ значение false
17525 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886490"></a>

## google::protobuf::MessageOptions::deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17527 · function

```
bool google::protobuf::MessageOptions::deprecated_legacy_json_field_conflicts() const
```

Возвращает результат _internal_deprecated_legacy_json_field_conflicts без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17527–17530

```
17529 Возвращает _internal_deprecated_legacy_json_field_conflicts()
```

<a id="sym-1886491"></a>

## google::protobuf::MessageOptions::set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17531 · function

```
void google::protobuf::MessageOptions::set_deprecated_legacy_json_field_conflicts(bool value)
```

AST · строки 17531–17535

```
17532 Вызывает _internal_set_deprecated_legacy_json_field_conflicts(value)
17533 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1886492"></a>

## google::protobuf::MessageOptions::_internal_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17536 · function

```
bool google::protobuf::MessageOptions::_internal_deprecated_legacy_json_field_conflicts() const
```

AST · строки 17536–17539

```
17537 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17538 Возвращает _impl_.deprecated_legacy_json_field_conflicts_
```

<a id="sym-1886493"></a>

## google::protobuf::MessageOptions::_internal_set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17540 · function

```
void google::protobuf::MessageOptions::_internal_set_deprecated_legacy_json_field_conflicts(bool value)
```

AST · строки 17540–17543

```
17541 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17542 Записывает в _impl_.deprecated_legacy_json_field_conflicts_ значение value
```

<a id="sym-1886494"></a>

## google::protobuf::MessageOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17546 · function

```
bool google::protobuf::MessageOptions::has_features() const
```

AST · строки 17546–17550

```
17547 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
17548 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
17549 Возвращает value
```

<a id="sym-1886495"></a>

## google::protobuf::MessageOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17551 · function

```
void google::protobuf::MessageOptions::clear_features()
```

AST · строки 17551–17555

```
17552 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17553 Если (_impl_.features_ != nullptr)
17553   Вызывает _impl_.features_->Clear()
17554 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886496"></a>

## google::protobuf::MessageOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17556 · function

```
const::google::protobuf::FeatureSet & google::protobuf::MessageOptions::_internal_features() const
```

Границы Ctags · строки 17556–17560

```
17557 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17558 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
17559 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886497"></a>

## google::protobuf::MessageOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17561 · function

```
const::google::protobuf::FeatureSet & google::protobuf::MessageOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17561–17564

```
17563 Возвращает _internal_features()
```

<a id="sym-1886498"></a>

## google::protobuf::MessageOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17565 · function

```
void google::protobuf::MessageOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 17565–17578

```
17567 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17568 Если (GetArena() == nullptr)
17569   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
17571 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
17572 Если (value != nullptr)
17573   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17574 Иначе
17575   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886499"></a>

## google::protobuf::MessageOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17579 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::MessageOptions::release_features()
```

Границы Ctags · строки 17579–17597

```
17580 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17582 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17583 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
17584 Записывает в _impl_.features_ значение nullptr
17585 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
17586   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
17587   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
17588   Если (GetArena() == nullptr)
17589     Операция — delete old
17591 Иначе
17592   Если (GetArena() != nullptr)
17593     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
17596 Возвращает released
```

<a id="sym-1886500"></a>

## google::protobuf::MessageOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17598 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::MessageOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 17598–17606

```
17599 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17602 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17603 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
17604 Записывает в _impl_.features_ значение nullptr
17605 Возвращает temp
```

<a id="sym-1886501"></a>

## google::protobuf::MessageOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17607 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::MessageOptions::_internal_mutable_features()
```

Границы Ctags · строки 17607–17614

```
17608 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17609 Если (_impl_.features_ == nullptr)
17610   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
17611   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
17613 Возвращает _impl_.features_
```

<a id="sym-1886502"></a>

## google::protobuf::MessageOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17615 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::MessageOptions::mutable_features()
```

Границы Ctags · строки 17615–17621

```
17617 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17618 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
17620 Возвращает _msg
```

<a id="sym-1886503"></a>

## google::protobuf::MessageOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17622 · function

```
void google::protobuf::MessageOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 17622–17641

```
17623 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
17624 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17625 Если (message_arena == nullptr)
17626   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
17629 Если (value != nullptr)
17630   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
17631   Если (message_arena != submessage_arena)
17632     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
17634   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17635 Иначе
17636   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17639 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886504"></a>

## google::protobuf::MessageOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17644 · function

```
int google::protobuf::MessageOptions::_internal_uninterpreted_option_size() const
```

AST · строки 17644–17646

```
17645 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886505"></a>

## google::protobuf::MessageOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17647 · function

```
int google::protobuf::MessageOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17647–17649

```
17648 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886506"></a>

## google::protobuf::MessageOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17650 · function

```
void google::protobuf::MessageOptions::clear_uninterpreted_option()
```

AST · строки 17650–17653

```
17651 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17652 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886507"></a>

## google::protobuf::MessageOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17654 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::MessageOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 17654–17658

```
17657 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886508"></a>

## google::protobuf::MessageOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17659 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::MessageOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 17659–17664

```
17662 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17663 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886509"></a>

## google::protobuf::MessageOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17665 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::MessageOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 17665–17669

```
17668 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886510"></a>

## google::protobuf::MessageOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17670 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::MessageOptions::add_uninterpreted_option()
```

Границы Ctags · строки 17670–17676

```
17672 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17673 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
17675 Возвращает _add
```

<a id="sym-1886511"></a>

## google::protobuf::MessageOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17677 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::MessageOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17677–17681

```
17680 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886512"></a>

## google::protobuf::MessageOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17683 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::MessageOptions::_internal_uninterpreted_option() const
```

AST · строки 17683–17686

```
17684 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17685 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886513"></a>

## google::protobuf::MessageOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17688 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::MessageOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 17688–17691

```
17689 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17690 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886514"></a>

## google::protobuf::FieldOptions_EditionDefault::has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17698 · function

```
bool google::protobuf::FieldOptions_EditionDefault::has_edition() const
```

AST · строки 17698–17701

```
17699 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
17700 Возвращает value
```

<a id="sym-1886515"></a>

## google::protobuf::FieldOptions_EditionDefault::clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17702 · function

```
void google::protobuf::FieldOptions_EditionDefault::clear_edition()
```

AST · строки 17702–17706

```
17703 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17704 Записывает в _impl_.edition_ значение 0
17705 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886516"></a>

## google::protobuf::FieldOptions_EditionDefault::edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17707 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_EditionDefault::edition() const
```

Возвращает результат _internal_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17707–17710

```
17709 Возвращает _internal_edition()
```

<a id="sym-1886517"></a>

## google::protobuf::FieldOptions_EditionDefault::set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17711 · function

```
void google::protobuf::FieldOptions_EditionDefault::set_edition(::google::protobuf::Edition value)
```

AST · строки 17711–17715

```
17712 Вызывает _internal_set_edition(value)
17713 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886518"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17716 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_EditionDefault::_internal_edition() const
```

AST · строки 17716–17719

```
17717 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17718 Возвращает static_cast<::google::protobuf::Edition>(_impl_.edition_)
```

<a id="sym-1886519"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17720 · function

```
void google::protobuf::FieldOptions_EditionDefault::_internal_set_edition(::google::protobuf::Edition value)
```

AST · строки 17720–17726

```
17721 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17723 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
17725 Записывает в _impl_.edition_ значение value
```

<a id="sym-1886520"></a>

## google::protobuf::FieldOptions_EditionDefault::has_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17729 · function

```
bool google::protobuf::FieldOptions_EditionDefault::has_value() const
```

AST · строки 17729–17732

```
17730 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
17731 Возвращает value
```

<a id="sym-1886521"></a>

## google::protobuf::FieldOptions_EditionDefault::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17733 · function

```
void google::protobuf::FieldOptions_EditionDefault::clear_value()
```

AST · строки 17733–17737

```
17734 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17735 Вызывает _impl_.value_.ClearToEmpty()
17736 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886522"></a>

## google::protobuf::FieldOptions_EditionDefault::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17738 · function

```
const std::string & google::protobuf::FieldOptions_EditionDefault::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17738–17742

```
17741 Возвращает _internal_value()
```

<a id="sym-1886523"></a>

## google::protobuf::FieldOptions_EditionDefault::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17744 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldOptions_EditionDefault::set_value(Arg_ && arg,Args_...args)
```

AST · строки 17744–17749

```
17745 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17746 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17747 Вызывает _impl_.value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886524"></a>

## google::protobuf::FieldOptions_EditionDefault::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17750 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::mutable_value()
```

Границы Ctags · строки 17750–17755

```
17752 Объявляет — std::string* _s = _internal_mutable_value();
17754 Возвращает _s
```

<a id="sym-1886525"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17756 · function

```
const std::string & google::protobuf::FieldOptions_EditionDefault::_internal_value() const
```

Границы Ctags · строки 17756–17759

```
17757 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17758 Возвращает _impl_.value_.Get()
```

<a id="sym-1886526"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17760 · function

```
void google::protobuf::FieldOptions_EditionDefault::_internal_set_value(const std::string & value)
```

AST · строки 17760–17764

```
17761 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17762 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17763 Вызывает _impl_.value_.Set(value, GetArena())
```

<a id="sym-1886527"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17765 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::_internal_mutable_value()
```

Границы Ctags · строки 17765–17769

```
17766 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17767 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17768 Возвращает _impl_.value_.Mutable( GetArena())
```

<a id="sym-1886528"></a>

## google::protobuf::FieldOptions_EditionDefault::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17770 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldOptions_EditionDefault::release_value()
```

Границы Ctags · строки 17770–17782

```
17771 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17773 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
17774   Возвращает nullptr
17776 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17777 Объявляет — auto* released = _impl_.value_.Release();
17778 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17779   Вызывает _impl_.value_.Set("", GetArena())
17781 Возвращает released
```

<a id="sym-1886529"></a>

## google::protobuf::FieldOptions_EditionDefault::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17783 · function

```
void google::protobuf::FieldOptions_EditionDefault::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17783–17795

```
17784 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17785 Если (value != nullptr)
17786   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17787 Иначе
17788   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17790 Вызывает _impl_.value_.SetAllocated(value, GetArena())
17791 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.value_.IsDefault())
17792   Вызывает _impl_.value_.Set("", GetArena())
```

<a id="sym-1886530"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17802 · function

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_introduced() const
```

AST · строки 17802–17805

```
17803 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
17804 Возвращает value
```

<a id="sym-1886531"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17806 · function

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_introduced()
```

AST · строки 17806–17810

```
17807 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17808 Записывает в _impl_.edition_introduced_ значение 0
17809 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886532"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17811 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_introduced() const
```

Возвращает результат _internal_edition_introduced без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17811–17814

```
17813 Возвращает _internal_edition_introduced()
```

<a id="sym-1886533"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17815 · function

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_introduced(::google::protobuf::Edition value)
```

AST · строки 17815–17819

```
17816 Вызывает _internal_set_edition_introduced(value)
17817 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886534"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17820 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_introduced() const
```

AST · строки 17820–17823

```
17821 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17822 Возвращает static_cast<::google::protobuf::Edition>(_impl_.edition_introduced_)
```

<a id="sym-1886535"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17824 · function

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_introduced(::google::protobuf::Edition value)
```

AST · строки 17824–17830

```
17825 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17827 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
17829 Записывает в _impl_.edition_introduced_ значение value
```

<a id="sym-1886536"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17833 · function

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_deprecated() const
```

AST · строки 17833–17836

```
17834 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
17835 Возвращает value
```

<a id="sym-1886537"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17837 · function

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_deprecated()
```

AST · строки 17837–17841

```
17838 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17839 Записывает в _impl_.edition_deprecated_ значение 0
17840 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886538"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17842 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_deprecated() const
```

Возвращает результат _internal_edition_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17842–17845

```
17844 Возвращает _internal_edition_deprecated()
```

<a id="sym-1886539"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17846 · function

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_deprecated(::google::protobuf::Edition value)
```

AST · строки 17846–17850

```
17847 Вызывает _internal_set_edition_deprecated(value)
17848 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886540"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17851 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_deprecated() const
```

AST · строки 17851–17854

```
17852 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17853 Возвращает static_cast<::google::protobuf::Edition>(_impl_.edition_deprecated_)
```

<a id="sym-1886541"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17855 · function

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_deprecated(::google::protobuf::Edition value)
```

AST · строки 17855–17861

```
17856 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17858 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
17860 Записывает в _impl_.edition_deprecated_ значение value
```

<a id="sym-1886542"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17864 · function

```
bool google::protobuf::FieldOptions_FeatureSupport::has_deprecation_warning() const
```

AST · строки 17864–17867

```
17865 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
17866 Возвращает value
```

<a id="sym-1886543"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17868 · function

```
void google::protobuf::FieldOptions_FeatureSupport::clear_deprecation_warning()
```

AST · строки 17868–17872

```
17869 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17870 Вызывает _impl_.deprecation_warning_.ClearToEmpty()
17871 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886544"></a>

## google::protobuf::FieldOptions_FeatureSupport::deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17873 · function

```
const std::string & google::protobuf::FieldOptions_FeatureSupport::deprecation_warning() const
```

Возвращает результат _internal_deprecation_warning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17873–17877

```
17876 Возвращает _internal_deprecation_warning()
```

<a id="sym-1886545"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17879 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldOptions_FeatureSupport::set_deprecation_warning(Arg_ && arg,Args_...args)
```

AST · строки 17879–17884

```
17880 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17881 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17882 Вызывает _impl_.deprecation_warning_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886546"></a>

## google::protobuf::FieldOptions_FeatureSupport::mutable_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17885 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::mutable_deprecation_warning()
```

Границы Ctags · строки 17885–17890

```
17887 Объявляет — std::string* _s = _internal_mutable_deprecation_warning();
17889 Возвращает _s
```

<a id="sym-1886547"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17891 · function

```
const std::string & google::protobuf::FieldOptions_FeatureSupport::_internal_deprecation_warning() const
```

Границы Ctags · строки 17891–17894

```
17892 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17893 Возвращает _impl_.deprecation_warning_.Get()
```

<a id="sym-1886548"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17895 · function

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_deprecation_warning(const std::string & value)
```

AST · строки 17895–17899

```
17896 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17897 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17898 Вызывает _impl_.deprecation_warning_.Set(value, GetArena())
```

<a id="sym-1886549"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_mutable_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17900 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::_internal_mutable_deprecation_warning()
```

Границы Ctags · строки 17900–17904

```
17901 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17902 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17903 Возвращает _impl_.deprecation_warning_.Mutable( GetArena())
```

<a id="sym-1886550"></a>

## google::protobuf::FieldOptions_FeatureSupport::release_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17905 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldOptions_FeatureSupport::release_deprecation_warning()
```

Границы Ctags · строки 17905–17917

```
17906 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17908 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
17909   Возвращает nullptr
17911 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17912 Объявляет — auto* released = _impl_.deprecation_warning_.Release();
17913 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
17914   Вызывает _impl_.deprecation_warning_.Set("", GetArena())
17916 Возвращает released
```

<a id="sym-1886551"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_allocated_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17918 · function

```
void google::protobuf::FieldOptions_FeatureSupport::set_allocated_deprecation_warning(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 17918–17930

```
17919 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17920 Если (value != nullptr)
17921   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
17922 Иначе
17923   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
17925 Вызывает _impl_.deprecation_warning_.SetAllocated(value, GetArena())
17926 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.deprecation_warning_.IsDefault())
17927   Вызывает _impl_.deprecation_warning_.Set("", GetArena())
```

<a id="sym-1886552"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17933 · function

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_removed() const
```

AST · строки 17933–17936

```
17934 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
17935 Возвращает value
```

<a id="sym-1886553"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17937 · function

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_removed()
```

AST · строки 17937–17941

```
17938 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17939 Записывает в _impl_.edition_removed_ значение 0
17940 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886554"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17942 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_removed() const
```

Возвращает результат _internal_edition_removed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17942–17945

```
17944 Возвращает _internal_edition_removed()
```

<a id="sym-1886555"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17946 · function

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_removed(::google::protobuf::Edition value)
```

AST · строки 17946–17950

```
17947 Вызывает _internal_set_edition_removed(value)
17948 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886556"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17951 · function

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_removed() const
```

AST · строки 17951–17954

```
17952 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17953 Возвращает static_cast<::google::protobuf::Edition>(_impl_.edition_removed_)
```

<a id="sym-1886557"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17955 · function

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_removed(::google::protobuf::Edition value)
```

AST · строки 17955–17961

```
17956 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17958 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
17960 Записывает в _impl_.edition_removed_ значение value
```

<a id="sym-1886558"></a>

## google::protobuf::FieldOptions::has_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17968 · function

```
bool google::protobuf::FieldOptions::has_ctype() const
```

AST · строки 17968–17971

```
17969 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
17970 Возвращает value
```

<a id="sym-1886559"></a>

## google::protobuf::FieldOptions::clear_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17972 · function

```
void google::protobuf::FieldOptions::clear_ctype()
```

AST · строки 17972–17976

```
17973 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17974 Записывает в _impl_.ctype_ значение 0
17975 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886560"></a>

## google::protobuf::FieldOptions::ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17977 · function

```
::google::protobuf::FieldOptions_CType google::protobuf::FieldOptions::ctype() const
```

Возвращает результат _internal_ctype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17977–17980

```
17979 Возвращает _internal_ctype()
```

<a id="sym-1886561"></a>

## google::protobuf::FieldOptions::set_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17981 · function

```
void google::protobuf::FieldOptions::set_ctype(::google::protobuf::FieldOptions_CType value)
```

AST · строки 17981–17985

```
17982 Вызывает _internal_set_ctype(value)
17983 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886562"></a>

## google::protobuf::FieldOptions::_internal_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17986 · function

```
::google::protobuf::FieldOptions_CType google::protobuf::FieldOptions::_internal_ctype() const
```

AST · строки 17986–17989

```
17987 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
17988 Возвращает static_cast<::google::protobuf::FieldOptions_CType>(_impl_.ctype_)
```

<a id="sym-1886563"></a>

## google::protobuf::FieldOptions::_internal_set_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17990 · function

```
void google::protobuf::FieldOptions::_internal_set_ctype(::google::protobuf::FieldOptions_CType value)
```

AST · строки 17990–17996

```
17991 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
17993 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldOptions_CType_internal_data_))
17995 Записывает в _impl_.ctype_ значение value
```

<a id="sym-1886564"></a>

## google::protobuf::FieldOptions::has_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 17999 · function

```
bool google::protobuf::FieldOptions::has_packed() const
```

AST · строки 17999–18002

```
18000 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
18001 Возвращает value
```

<a id="sym-1886565"></a>

## google::protobuf::FieldOptions::clear_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18003 · function

```
void google::protobuf::FieldOptions::clear_packed()
```

AST · строки 18003–18007

```
18004 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18005 Записывает в _impl_.packed_ значение false
18006 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886566"></a>

## google::protobuf::FieldOptions::packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18008 · function

```
bool google::protobuf::FieldOptions::packed() const
```

Возвращает результат _internal_packed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18008–18011

```
18010 Возвращает _internal_packed()
```

<a id="sym-1886567"></a>

## google::protobuf::FieldOptions::set_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18012 · function

```
void google::protobuf::FieldOptions::set_packed(bool value)
```

AST · строки 18012–18016

```
18013 Вызывает _internal_set_packed(value)
18014 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1886568"></a>

## google::protobuf::FieldOptions::_internal_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18017 · function

```
bool google::protobuf::FieldOptions::_internal_packed() const
```

AST · строки 18017–18020

```
18018 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18019 Возвращает _impl_.packed_
```

<a id="sym-1886569"></a>

## google::protobuf::FieldOptions::_internal_set_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18021 · function

```
void google::protobuf::FieldOptions::_internal_set_packed(bool value)
```

AST · строки 18021–18024

```
18022 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18023 Записывает в _impl_.packed_ значение value
```

<a id="sym-1886570"></a>

## google::protobuf::FieldOptions::has_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18027 · function

```
bool google::protobuf::FieldOptions::has_jstype() const
```

AST · строки 18027–18030

```
18028 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
18029 Возвращает value
```

<a id="sym-1886571"></a>

## google::protobuf::FieldOptions::clear_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18031 · function

```
void google::protobuf::FieldOptions::clear_jstype()
```

AST · строки 18031–18035

```
18032 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18033 Записывает в _impl_.jstype_ значение 0
18034 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886572"></a>

## google::protobuf::FieldOptions::jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18036 · function

```
::google::protobuf::FieldOptions_JSType google::protobuf::FieldOptions::jstype() const
```

Возвращает результат _internal_jstype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18036–18039

```
18038 Возвращает _internal_jstype()
```

<a id="sym-1886573"></a>

## google::protobuf::FieldOptions::set_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18040 · function

```
void google::protobuf::FieldOptions::set_jstype(::google::protobuf::FieldOptions_JSType value)
```

AST · строки 18040–18044

```
18041 Вызывает _internal_set_jstype(value)
18042 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886574"></a>

## google::protobuf::FieldOptions::_internal_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18045 · function

```
::google::protobuf::FieldOptions_JSType google::protobuf::FieldOptions::_internal_jstype() const
```

AST · строки 18045–18048

```
18046 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18047 Возвращает static_cast<::google::protobuf::FieldOptions_JSType>(_impl_.jstype_)
```

<a id="sym-1886575"></a>

## google::protobuf::FieldOptions::_internal_set_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18049 · function

```
void google::protobuf::FieldOptions::_internal_set_jstype(::google::protobuf::FieldOptions_JSType value)
```

AST · строки 18049–18055

```
18050 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18052 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldOptions_JSType_internal_data_))
18054 Записывает в _impl_.jstype_ значение value
```

<a id="sym-1886576"></a>

## google::protobuf::FieldOptions::has_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18058 · function

```
bool google::protobuf::FieldOptions::has_lazy() const
```

AST · строки 18058–18061

```
18059 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
18060 Возвращает value
```

<a id="sym-1886577"></a>

## google::protobuf::FieldOptions::clear_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18062 · function

```
void google::protobuf::FieldOptions::clear_lazy()
```

AST · строки 18062–18066

```
18063 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18064 Записывает в _impl_.lazy_ значение false
18065 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886578"></a>

## google::protobuf::FieldOptions::lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18067 · function

```
bool google::protobuf::FieldOptions::lazy() const
```

Возвращает результат _internal_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18067–18070

```
18069 Возвращает _internal_lazy()
```

<a id="sym-1886579"></a>

## google::protobuf::FieldOptions::set_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18071 · function

```
void google::protobuf::FieldOptions::set_lazy(bool value)
```

AST · строки 18071–18075

```
18072 Вызывает _internal_set_lazy(value)
18073 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1886580"></a>

## google::protobuf::FieldOptions::_internal_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18076 · function

```
bool google::protobuf::FieldOptions::_internal_lazy() const
```

AST · строки 18076–18079

```
18077 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18078 Возвращает _impl_.lazy_
```

<a id="sym-1886581"></a>

## google::protobuf::FieldOptions::_internal_set_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18080 · function

```
void google::protobuf::FieldOptions::_internal_set_lazy(bool value)
```

AST · строки 18080–18083

```
18081 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18082 Записывает в _impl_.lazy_ значение value
```

<a id="sym-1886582"></a>

## google::protobuf::FieldOptions::has_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18086 · function

```
bool google::protobuf::FieldOptions::has_unverified_lazy() const
```

AST · строки 18086–18089

```
18087 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000040u) != 0;
18088 Возвращает value
```

<a id="sym-1886583"></a>

## google::protobuf::FieldOptions::clear_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18090 · function

```
void google::protobuf::FieldOptions::clear_unverified_lazy()
```

AST · строки 18090–18094

```
18091 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18092 Записывает в _impl_.unverified_lazy_ значение false
18093 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-1886584"></a>

## google::protobuf::FieldOptions::unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18095 · function

```
bool google::protobuf::FieldOptions::unverified_lazy() const
```

Возвращает результат _internal_unverified_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18095–18098

```
18097 Возвращает _internal_unverified_lazy()
```

<a id="sym-1886585"></a>

## google::protobuf::FieldOptions::set_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18099 · function

```
void google::protobuf::FieldOptions::set_unverified_lazy(bool value)
```

AST · строки 18099–18103

```
18100 Вызывает _internal_set_unverified_lazy(value)
18101 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
```

<a id="sym-1886586"></a>

## google::protobuf::FieldOptions::_internal_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18104 · function

```
bool google::protobuf::FieldOptions::_internal_unverified_lazy() const
```

AST · строки 18104–18107

```
18105 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18106 Возвращает _impl_.unverified_lazy_
```

<a id="sym-1886587"></a>

## google::protobuf::FieldOptions::_internal_set_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18108 · function

```
void google::protobuf::FieldOptions::_internal_set_unverified_lazy(bool value)
```

AST · строки 18108–18111

```
18109 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18110 Записывает в _impl_.unverified_lazy_ значение value
```

<a id="sym-1886588"></a>

## google::protobuf::FieldOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18114 · function

```
bool google::protobuf::FieldOptions::has_deprecated() const
```

AST · строки 18114–18117

```
18115 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000080u) != 0;
18116 Возвращает value
```

<a id="sym-1886589"></a>

## google::protobuf::FieldOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18118 · function

```
void google::protobuf::FieldOptions::clear_deprecated()
```

AST · строки 18118–18122

```
18119 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18120 Записывает в _impl_.deprecated_ значение false
18121 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000080u
```

<a id="sym-1886590"></a>

## google::protobuf::FieldOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18123 · function

```
bool google::protobuf::FieldOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18123–18126

```
18125 Возвращает _internal_deprecated()
```

<a id="sym-1886591"></a>

## google::protobuf::FieldOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18127 · function

```
void google::protobuf::FieldOptions::set_deprecated(bool value)
```

AST · строки 18127–18131

```
18128 Вызывает _internal_set_deprecated(value)
18129 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000080u
```

<a id="sym-1886592"></a>

## google::protobuf::FieldOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18132 · function

```
bool google::protobuf::FieldOptions::_internal_deprecated() const
```

AST · строки 18132–18135

```
18133 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18134 Возвращает _impl_.deprecated_
```

<a id="sym-1886593"></a>

## google::protobuf::FieldOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18136 · function

```
void google::protobuf::FieldOptions::_internal_set_deprecated(bool value)
```

AST · строки 18136–18139

```
18137 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18138 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886594"></a>

## google::protobuf::FieldOptions::has_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18142 · function

```
bool google::protobuf::FieldOptions::has_weak() const
```

AST · строки 18142–18145

```
18143 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000100u) != 0;
18144 Возвращает value
```

<a id="sym-1886595"></a>

## google::protobuf::FieldOptions::clear_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18146 · function

```
void google::protobuf::FieldOptions::clear_weak()
```

AST · строки 18146–18150

```
18147 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18148 Записывает в _impl_.weak_ значение false
18149 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000100u
```

<a id="sym-1886596"></a>

## google::protobuf::FieldOptions::weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18151 · function

```
bool google::protobuf::FieldOptions::weak() const
```

Возвращает результат _internal_weak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18151–18154

```
18153 Возвращает _internal_weak()
```

<a id="sym-1886597"></a>

## google::protobuf::FieldOptions::set_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18155 · function

```
void google::protobuf::FieldOptions::set_weak(bool value)
```

AST · строки 18155–18159

```
18156 Вызывает _internal_set_weak(value)
18157 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000100u
```

<a id="sym-1886598"></a>

## google::protobuf::FieldOptions::_internal_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18160 · function

```
bool google::protobuf::FieldOptions::_internal_weak() const
```

AST · строки 18160–18163

```
18161 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18162 Возвращает _impl_.weak_
```

<a id="sym-1886599"></a>

## google::protobuf::FieldOptions::_internal_set_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18164 · function

```
void google::protobuf::FieldOptions::_internal_set_weak(bool value)
```

AST · строки 18164–18167

```
18165 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18166 Записывает в _impl_.weak_ значение value
```

<a id="sym-1886600"></a>

## google::protobuf::FieldOptions::has_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18170 · function

```
bool google::protobuf::FieldOptions::has_debug_redact() const
```

AST · строки 18170–18173

```
18171 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000200u) != 0;
18172 Возвращает value
```

<a id="sym-1886601"></a>

## google::protobuf::FieldOptions::clear_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18174 · function

```
void google::protobuf::FieldOptions::clear_debug_redact()
```

AST · строки 18174–18178

```
18175 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18176 Записывает в _impl_.debug_redact_ значение false
18177 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000200u
```

<a id="sym-1886602"></a>

## google::protobuf::FieldOptions::debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18179 · function

```
bool google::protobuf::FieldOptions::debug_redact() const
```

Возвращает результат _internal_debug_redact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18179–18182

```
18181 Возвращает _internal_debug_redact()
```

<a id="sym-1886603"></a>

## google::protobuf::FieldOptions::set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18183 · function

```
void google::protobuf::FieldOptions::set_debug_redact(bool value)
```

AST · строки 18183–18187

```
18184 Вызывает _internal_set_debug_redact(value)
18185 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000200u
```

<a id="sym-1886604"></a>

## google::protobuf::FieldOptions::_internal_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18188 · function

```
bool google::protobuf::FieldOptions::_internal_debug_redact() const
```

AST · строки 18188–18191

```
18189 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18190 Возвращает _impl_.debug_redact_
```

<a id="sym-1886605"></a>

## google::protobuf::FieldOptions::_internal_set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18192 · function

```
void google::protobuf::FieldOptions::_internal_set_debug_redact(bool value)
```

AST · строки 18192–18195

```
18193 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18194 Записывает в _impl_.debug_redact_ значение value
```

<a id="sym-1886606"></a>

## google::protobuf::FieldOptions::has_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18198 · function

```
bool google::protobuf::FieldOptions::has_retention() const
```

AST · строки 18198–18201

```
18199 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000400u) != 0;
18200 Возвращает value
```

<a id="sym-1886607"></a>

## google::protobuf::FieldOptions::clear_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18202 · function

```
void google::protobuf::FieldOptions::clear_retention()
```

AST · строки 18202–18206

```
18203 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18204 Записывает в _impl_.retention_ значение 0
18205 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000400u
```

<a id="sym-1886608"></a>

## google::protobuf::FieldOptions::retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18207 · function

```
::google::protobuf::FieldOptions_OptionRetention google::protobuf::FieldOptions::retention() const
```

Возвращает результат _internal_retention без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18207–18210

```
18209 Возвращает _internal_retention()
```

<a id="sym-1886609"></a>

## google::protobuf::FieldOptions::set_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18211 · function

```
void google::protobuf::FieldOptions::set_retention(::google::protobuf::FieldOptions_OptionRetention value)
```

AST · строки 18211–18215

```
18212 Вызывает _internal_set_retention(value)
18213 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000400u
```

<a id="sym-1886610"></a>

## google::protobuf::FieldOptions::_internal_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18216 · function

```
::google::protobuf::FieldOptions_OptionRetention google::protobuf::FieldOptions::_internal_retention() const
```

AST · строки 18216–18219

```
18217 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18218 Возвращает static_cast<::google::protobuf::FieldOptions_OptionRetention>(_impl_.retention_)
```

<a id="sym-1886611"></a>

## google::protobuf::FieldOptions::_internal_set_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18220 · function

```
void google::protobuf::FieldOptions::_internal_set_retention(::google::protobuf::FieldOptions_OptionRetention value)
```

AST · строки 18220–18226

```
18221 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18223 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldOptions_OptionRetention_internal_data_))
18225 Записывает в _impl_.retention_ значение value
```

<a id="sym-1886612"></a>

## google::protobuf::FieldOptions::_internal_targets_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18229 · function

```
int google::protobuf::FieldOptions::_internal_targets_size() const
```

AST · строки 18229–18231

```
18230 Возвращает _internal_targets().size()
```

<a id="sym-1886613"></a>

## google::protobuf::FieldOptions::targets_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18232 · function

```
int google::protobuf::FieldOptions::targets_size() const
```

Возвращает результат _internal_targets_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18232–18234

```
18233 Возвращает _internal_targets_size()
```

<a id="sym-1886614"></a>

## google::protobuf::FieldOptions::clear_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18235 · function

```
void google::protobuf::FieldOptions::clear_targets()
```

AST · строки 18235–18238

```
18236 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18237 Вызывает _impl_.targets_.Clear()
```

<a id="sym-1886615"></a>

## google::protobuf::FieldOptions::targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18239 · function

```
::google::protobuf::FieldOptions_OptionTargetType google::protobuf::FieldOptions::targets(int index) const
```

AST · строки 18239–18242

```
18241 Возвращает static_cast<::google::protobuf::FieldOptions_OptionTargetType>(_internal_targets().Get(index))
```

<a id="sym-1886616"></a>

## google::protobuf::FieldOptions::set_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18243 · function

```
void google::protobuf::FieldOptions::set_targets(int index,::google::protobuf::FieldOptions_OptionTargetType value)
```

AST · строки 18243–18249

```
18245 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldOptions_OptionTargetType_internal_data_))
18247 Вызывает _internal_mutable_targets()->Set(index, value)
```

<a id="sym-1886617"></a>

## google::protobuf::FieldOptions::add_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18250 · function

```
void google::protobuf::FieldOptions::add_targets(::google::protobuf::FieldOptions_OptionTargetType value)
```

AST · строки 18250–18257

```
18252 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FieldOptions_OptionTargetType_internal_data_))
18254 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18255 Вызывает _internal_mutable_targets()->Add(value)
```

<a id="sym-1886618"></a>

## google::protobuf::FieldOptions::targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18258 · function

```
const::google::protobuf::RepeatedField<int> & google::protobuf::FieldOptions::targets() const
```

Возвращает результат _internal_targets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18258–18262

```
18261 Возвращает _internal_targets()
```

<a id="sym-1886619"></a>

## google::protobuf::FieldOptions::mutable_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18263 · function

```
::google::protobuf::RepeatedField<int> * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_targets()
```

Границы Ctags · строки 18263–18268

```
18266 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18267 Возвращает _internal_mutable_targets()
```

<a id="sym-1886620"></a>

## google::protobuf::FieldOptions::_internal_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18269 · function

```
const::google::protobuf::RepeatedField<int> & google::protobuf::FieldOptions::_internal_targets() const
```

Границы Ctags · строки 18269–18273

```
18271 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18272 Возвращает _impl_.targets_
```

<a id="sym-1886621"></a>

## google::protobuf::FieldOptions::_internal_mutable_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18275 · function

```
::google::protobuf::RepeatedField<int> * PROTOBUF_NONNULL google::protobuf::FieldOptions::_internal_mutable_targets()
```

AST · строки 18275–18278

```
18276 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18277 Возвращает &_impl_.targets_
```

<a id="sym-1886622"></a>

## google::protobuf::FieldOptions::_internal_edition_defaults_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18281 · function

```
int google::protobuf::FieldOptions::_internal_edition_defaults_size() const
```

AST · строки 18281–18283

```
18282 Возвращает _internal_edition_defaults().size()
```

<a id="sym-1886623"></a>

## google::protobuf::FieldOptions::edition_defaults_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18284 · function

```
int google::protobuf::FieldOptions::edition_defaults_size() const
```

Возвращает результат _internal_edition_defaults_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18284–18286

```
18285 Возвращает _internal_edition_defaults_size()
```

<a id="sym-1886624"></a>

## google::protobuf::FieldOptions::clear_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18287 · function

```
void google::protobuf::FieldOptions::clear_edition_defaults()
```

AST · строки 18287–18290

```
18288 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18289 Вызывает _impl_.edition_defaults_.Clear()
```

<a id="sym-1886625"></a>

## google::protobuf::FieldOptions::mutable_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18291 · function

```
::google::protobuf::FieldOptions_EditionDefault * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_edition_defaults(int index)
```

Границы Ctags · строки 18291–18295

```
18294 Возвращает _internal_mutable_edition_defaults()->Mutable(index)
```

<a id="sym-1886626"></a>

## google::protobuf::FieldOptions::mutable_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18296 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FieldOptions_EditionDefault> * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_edition_defaults()
```

Границы Ctags · строки 18296–18301

```
18299 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18300 Возвращает _internal_mutable_edition_defaults()
```

<a id="sym-1886627"></a>

## google::protobuf::FieldOptions::edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18302 · function

```
const::google::protobuf::FieldOptions_EditionDefault & google::protobuf::FieldOptions::edition_defaults(int index) const
```

Границы Ctags · строки 18302–18306

```
18305 Возвращает _internal_edition_defaults().Get(index)
```

<a id="sym-1886628"></a>

## google::protobuf::FieldOptions::add_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18307 · function

```
::google::protobuf::FieldOptions_EditionDefault * PROTOBUF_NONNULL google::protobuf::FieldOptions::add_edition_defaults()
```

Границы Ctags · строки 18307–18313

```
18309 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18310 Объявляет — ::google::protobuf::FieldOptions_EditionDefault* _add = _internal_mutable_edition_defaults()->Add();
18312 Возвращает _add
```

<a id="sym-1886629"></a>

## google::protobuf::FieldOptions::edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18314 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FieldOptions_EditionDefault> & google::protobuf::FieldOptions::edition_defaults() const
```

Возвращает результат _internal_edition_defaults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18314–18318

```
18317 Возвращает _internal_edition_defaults()
```

<a id="sym-1886630"></a>

## google::protobuf::FieldOptions::_internal_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18320 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FieldOptions_EditionDefault> & google::protobuf::FieldOptions::_internal_edition_defaults() const
```

AST · строки 18320–18323

```
18321 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18322 Возвращает _impl_.edition_defaults_
```

<a id="sym-1886631"></a>

## google::protobuf::FieldOptions::_internal_mutable_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18325 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FieldOptions_EditionDefault> * PROTOBUF_NONNULL google::protobuf::FieldOptions::_internal_mutable_edition_defaults()
```

AST · строки 18325–18328

```
18326 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18327 Возвращает &_impl_.edition_defaults_
```

<a id="sym-1886632"></a>

## google::protobuf::FieldOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18331 · function

```
bool google::protobuf::FieldOptions::has_features() const
```

AST · строки 18331–18335

```
18332 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
18333 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
18334 Возвращает value
```

<a id="sym-1886633"></a>

## google::protobuf::FieldOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18336 · function

```
void google::protobuf::FieldOptions::clear_features()
```

AST · строки 18336–18340

```
18337 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18338 Если (_impl_.features_ != nullptr)
18338   Вызывает _impl_.features_->Clear()
18339 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886634"></a>

## google::protobuf::FieldOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18341 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FieldOptions::_internal_features() const
```

Границы Ctags · строки 18341–18345

```
18342 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18343 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
18344 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886635"></a>

## google::protobuf::FieldOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18346 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FieldOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18346–18349

```
18348 Возвращает _internal_features()
```

<a id="sym-1886636"></a>

## google::protobuf::FieldOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18350 · function

```
void google::protobuf::FieldOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18350–18363

```
18352 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18353 Если (GetArena() == nullptr)
18354   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18356 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
18357 Если (value != nullptr)
18358   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18359 Иначе
18360   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886637"></a>

## google::protobuf::FieldOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18364 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FieldOptions::release_features()
```

Границы Ctags · строки 18364–18382

```
18365 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18367 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18368 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
18369 Записывает в _impl_.features_ значение nullptr
18370 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
18371   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
18372   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18373   Если (GetArena() == nullptr)
18374     Операция — delete old
18376 Иначе
18377   Если (GetArena() != nullptr)
18378     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18381 Возвращает released
```

<a id="sym-1886638"></a>

## google::protobuf::FieldOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18383 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FieldOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 18383–18391

```
18384 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18387 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18388 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
18389 Записывает в _impl_.features_ значение nullptr
18390 Возвращает temp
```

<a id="sym-1886639"></a>

## google::protobuf::FieldOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18392 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FieldOptions::_internal_mutable_features()
```

Границы Ctags · строки 18392–18399

```
18393 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18394 Если (_impl_.features_ == nullptr)
18395   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
18396   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
18398 Возвращает _impl_.features_
```

<a id="sym-1886640"></a>

## google::protobuf::FieldOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18400 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_features()
```

Границы Ctags · строки 18400–18406

```
18402 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18403 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
18405 Возвращает _msg
```

<a id="sym-1886641"></a>

## google::protobuf::FieldOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18407 · function

```
void google::protobuf::FieldOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18407–18426

```
18408 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
18409 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18410 Если (message_arena == nullptr)
18411   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18414 Если (value != nullptr)
18415   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
18416   Если (message_arena != submessage_arena)
18417     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
18419   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18420 Иначе
18421   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18424 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886642"></a>

## google::protobuf::FieldOptions::has_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18429 · function

```
bool google::protobuf::FieldOptions::has_feature_support() const
```

AST · строки 18429–18433

```
18430 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
18431 Вызывает PROTOBUF_ASSUME(!value || _impl_.feature_support_ != nullptr)
18432 Возвращает value
```

<a id="sym-1886643"></a>

## google::protobuf::FieldOptions::clear_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18434 · function

```
void google::protobuf::FieldOptions::clear_feature_support()
```

AST · строки 18434–18438

```
18435 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18436 Если (_impl_.feature_support_ != nullptr)
18436   Вызывает _impl_.feature_support_->Clear()
18437 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886644"></a>

## google::protobuf::FieldOptions::_internal_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18439 · function

```
const::google::protobuf::FieldOptions_FeatureSupport & google::protobuf::FieldOptions::_internal_feature_support() const
```

Границы Ctags · строки 18439–18443

```
18440 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18441 Объявляет — const ::google::protobuf::FieldOptions_FeatureSupport* p = _impl_.feature_support_;
18442 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FieldOptions_FeatureSupport&>(::google::protobuf::_FieldOptions_FeatureSupport_default_instance_)
```

<a id="sym-1886645"></a>

## google::protobuf::FieldOptions::feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18444 · function

```
const::google::protobuf::FieldOptions_FeatureSupport & google::protobuf::FieldOptions::feature_support() const
```

Возвращает результат _internal_feature_support без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18444–18447

```
18446 Возвращает _internal_feature_support()
```

<a id="sym-1886646"></a>

## google::protobuf::FieldOptions::unsafe_arena_set_allocated_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18448 · function

```
void google::protobuf::FieldOptions::unsafe_arena_set_allocated_feature_support(::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE value)
```

AST · строки 18448–18461

```
18450 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18451 Если (GetArena() == nullptr)
18452   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.feature_support_)
18454 Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(value)
18455 Если (value != nullptr)
18456   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
18457 Иначе
18458   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886647"></a>

## google::protobuf::FieldOptions::release_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18462 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE google::protobuf::FieldOptions::release_feature_support()
```

Границы Ctags · строки 18462–18480

```
18463 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18465 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
18466 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* released = _impl_.feature_support_;
18467 Записывает в _impl_.feature_support_ значение nullptr
18468 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
18469   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
18470   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18471   Если (GetArena() == nullptr)
18472     Операция — delete old
18474 Иначе
18475   Если (GetArena() != nullptr)
18476     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18479 Возвращает released
```

<a id="sym-1886648"></a>

## google::protobuf::FieldOptions::unsafe_arena_release_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18481 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE google::protobuf::FieldOptions::unsafe_arena_release_feature_support()
```

Границы Ctags · строки 18481–18489

```
18482 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18485 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
18486 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* temp = _impl_.feature_support_;
18487 Записывает в _impl_.feature_support_ значение nullptr
18488 Возвращает temp
```

<a id="sym-1886649"></a>

## google::protobuf::FieldOptions::_internal_mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18490 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NONNULL google::protobuf::FieldOptions::_internal_mutable_feature_support()
```

Границы Ctags · строки 18490–18497

```
18491 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18492 Если (_impl_.feature_support_ == nullptr)
18493   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FieldOptions_FeatureSupport>(GetArena());
18494   Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(p)
18496 Возвращает _impl_.feature_support_
```

<a id="sym-1886650"></a>

## google::protobuf::FieldOptions::mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18498 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_feature_support()
```

Границы Ctags · строки 18498–18504

```
18500 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
18501 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* _msg = _internal_mutable_feature_support();
18503 Возвращает _msg
```

<a id="sym-1886651"></a>

## google::protobuf::FieldOptions::set_allocated_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18505 · function

```
void google::protobuf::FieldOptions::set_allocated_feature_support(::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE value)
```

AST · строки 18505–18524

```
18506 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
18507 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18508 Если (message_arena == nullptr)
18509   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.feature_support_)
18512 Если (value != nullptr)
18513   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
18514   Если (message_arena != submessage_arena)
18515     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
18517   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
18518 Иначе
18519   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
18522 Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(value)
```

<a id="sym-1886652"></a>

## google::protobuf::FieldOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18527 · function

```
int google::protobuf::FieldOptions::_internal_uninterpreted_option_size() const
```

AST · строки 18527–18529

```
18528 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886653"></a>

## google::protobuf::FieldOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18530 · function

```
int google::protobuf::FieldOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18530–18532

```
18531 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886654"></a>

## google::protobuf::FieldOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18533 · function

```
void google::protobuf::FieldOptions::clear_uninterpreted_option()
```

AST · строки 18533–18536

```
18534 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18535 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886655"></a>

## google::protobuf::FieldOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18537 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 18537–18541

```
18540 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886656"></a>

## google::protobuf::FieldOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18542 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::FieldOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 18542–18547

```
18545 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18546 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886657"></a>

## google::protobuf::FieldOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18548 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::FieldOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 18548–18552

```
18551 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886658"></a>

## google::protobuf::FieldOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18553 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::FieldOptions::add_uninterpreted_option()
```

Границы Ctags · строки 18553–18559

```
18555 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18556 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
18558 Возвращает _add
```

<a id="sym-1886659"></a>

## google::protobuf::FieldOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18560 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::FieldOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18560–18564

```
18563 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886660"></a>

## google::protobuf::FieldOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18566 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::FieldOptions::_internal_uninterpreted_option() const
```

AST · строки 18566–18569

```
18567 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18568 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886661"></a>

## google::protobuf::FieldOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18571 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::FieldOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 18571–18574

```
18572 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18573 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886662"></a>

## google::protobuf::OneofOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18581 · function

```
bool google::protobuf::OneofOptions::has_features() const
```

AST · строки 18581–18585

```
18582 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
18583 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
18584 Возвращает value
```

<a id="sym-1886663"></a>

## google::protobuf::OneofOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18586 · function

```
void google::protobuf::OneofOptions::clear_features()
```

AST · строки 18586–18590

```
18587 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18588 Если (_impl_.features_ != nullptr)
18588   Вызывает _impl_.features_->Clear()
18589 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886664"></a>

## google::protobuf::OneofOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18591 · function

```
const::google::protobuf::FeatureSet & google::protobuf::OneofOptions::_internal_features() const
```

Границы Ctags · строки 18591–18595

```
18592 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18593 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
18594 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886665"></a>

## google::protobuf::OneofOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18596 · function

```
const::google::protobuf::FeatureSet & google::protobuf::OneofOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18596–18599

```
18598 Возвращает _internal_features()
```

<a id="sym-1886666"></a>

## google::protobuf::OneofOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18600 · function

```
void google::protobuf::OneofOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18600–18613

```
18602 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18603 Если (GetArena() == nullptr)
18604   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18606 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
18607 Если (value != nullptr)
18608   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18609 Иначе
18610   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886667"></a>

## google::protobuf::OneofOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18614 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::OneofOptions::release_features()
```

Границы Ctags · строки 18614–18632

```
18615 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18617 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18618 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
18619 Записывает в _impl_.features_ значение nullptr
18620 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
18621   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
18622   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18623   Если (GetArena() == nullptr)
18624     Операция — delete old
18626 Иначе
18627   Если (GetArena() != nullptr)
18628     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18631 Возвращает released
```

<a id="sym-1886668"></a>

## google::protobuf::OneofOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18633 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::OneofOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 18633–18641

```
18634 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18637 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18638 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
18639 Записывает в _impl_.features_ значение nullptr
18640 Возвращает temp
```

<a id="sym-1886669"></a>

## google::protobuf::OneofOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18642 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::OneofOptions::_internal_mutable_features()
```

Границы Ctags · строки 18642–18649

```
18643 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18644 Если (_impl_.features_ == nullptr)
18645   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
18646   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
18648 Возвращает _impl_.features_
```

<a id="sym-1886670"></a>

## google::protobuf::OneofOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18650 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::OneofOptions::mutable_features()
```

Границы Ctags · строки 18650–18656

```
18652 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18653 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
18655 Возвращает _msg
```

<a id="sym-1886671"></a>

## google::protobuf::OneofOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18657 · function

```
void google::protobuf::OneofOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18657–18676

```
18658 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
18659 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18660 Если (message_arena == nullptr)
18661   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18664 Если (value != nullptr)
18665   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
18666   Если (message_arena != submessage_arena)
18667     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
18669   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18670 Иначе
18671   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18674 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886672"></a>

## google::protobuf::OneofOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18679 · function

```
int google::protobuf::OneofOptions::_internal_uninterpreted_option_size() const
```

AST · строки 18679–18681

```
18680 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886673"></a>

## google::protobuf::OneofOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18682 · function

```
int google::protobuf::OneofOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18682–18684

```
18683 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886674"></a>

## google::protobuf::OneofOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18685 · function

```
void google::protobuf::OneofOptions::clear_uninterpreted_option()
```

AST · строки 18685–18688

```
18686 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18687 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886675"></a>

## google::protobuf::OneofOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18689 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::OneofOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 18689–18693

```
18692 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886676"></a>

## google::protobuf::OneofOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18694 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::OneofOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 18694–18699

```
18697 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18698 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886677"></a>

## google::protobuf::OneofOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18700 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::OneofOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 18700–18704

```
18703 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886678"></a>

## google::protobuf::OneofOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18705 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::OneofOptions::add_uninterpreted_option()
```

Границы Ctags · строки 18705–18711

```
18707 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18708 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
18710 Возвращает _add
```

<a id="sym-1886679"></a>

## google::protobuf::OneofOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18712 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::OneofOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18712–18716

```
18715 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886680"></a>

## google::protobuf::OneofOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18718 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::OneofOptions::_internal_uninterpreted_option() const
```

AST · строки 18718–18721

```
18719 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18720 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886681"></a>

## google::protobuf::OneofOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18723 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::OneofOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 18723–18726

```
18724 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18725 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886682"></a>

## google::protobuf::EnumOptions::has_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18733 · function

```
bool google::protobuf::EnumOptions::has_allow_alias() const
```

AST · строки 18733–18736

```
18734 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
18735 Возвращает value
```

<a id="sym-1886683"></a>

## google::protobuf::EnumOptions::clear_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18737 · function

```
void google::protobuf::EnumOptions::clear_allow_alias()
```

AST · строки 18737–18741

```
18738 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18739 Записывает в _impl_.allow_alias_ значение false
18740 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886684"></a>

## google::protobuf::EnumOptions::allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18742 · function

```
bool google::protobuf::EnumOptions::allow_alias() const
```

Возвращает результат _internal_allow_alias без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18742–18745

```
18744 Возвращает _internal_allow_alias()
```

<a id="sym-1886685"></a>

## google::protobuf::EnumOptions::set_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18746 · function

```
void google::protobuf::EnumOptions::set_allow_alias(bool value)
```

AST · строки 18746–18750

```
18747 Вызывает _internal_set_allow_alias(value)
18748 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886686"></a>

## google::protobuf::EnumOptions::_internal_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18751 · function

```
bool google::protobuf::EnumOptions::_internal_allow_alias() const
```

AST · строки 18751–18754

```
18752 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18753 Возвращает _impl_.allow_alias_
```

<a id="sym-1886687"></a>

## google::protobuf::EnumOptions::_internal_set_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18755 · function

```
void google::protobuf::EnumOptions::_internal_set_allow_alias(bool value)
```

AST · строки 18755–18758

```
18756 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18757 Записывает в _impl_.allow_alias_ значение value
```

<a id="sym-1886688"></a>

## google::protobuf::EnumOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18761 · function

```
bool google::protobuf::EnumOptions::has_deprecated() const
```

AST · строки 18761–18764

```
18762 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
18763 Возвращает value
```

<a id="sym-1886689"></a>

## google::protobuf::EnumOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18765 · function

```
void google::protobuf::EnumOptions::clear_deprecated()
```

AST · строки 18765–18769

```
18766 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18767 Записывает в _impl_.deprecated_ значение false
18768 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886690"></a>

## google::protobuf::EnumOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18770 · function

```
bool google::protobuf::EnumOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18770–18773

```
18772 Возвращает _internal_deprecated()
```

<a id="sym-1886691"></a>

## google::protobuf::EnumOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18774 · function

```
void google::protobuf::EnumOptions::set_deprecated(bool value)
```

AST · строки 18774–18778

```
18775 Вызывает _internal_set_deprecated(value)
18776 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886692"></a>

## google::protobuf::EnumOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18779 · function

```
bool google::protobuf::EnumOptions::_internal_deprecated() const
```

AST · строки 18779–18782

```
18780 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18781 Возвращает _impl_.deprecated_
```

<a id="sym-1886693"></a>

## google::protobuf::EnumOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18783 · function

```
void google::protobuf::EnumOptions::_internal_set_deprecated(bool value)
```

AST · строки 18783–18786

```
18784 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18785 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886694"></a>

## google::protobuf::EnumOptions::has_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18789 · function

```
bool google::protobuf::EnumOptions::has_deprecated_legacy_json_field_conflicts() const
```

AST · строки 18789–18792

```
18790 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
18791 Возвращает value
```

<a id="sym-1886695"></a>

## google::protobuf::EnumOptions::clear_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18793 · function

```
void google::protobuf::EnumOptions::clear_deprecated_legacy_json_field_conflicts()
```

AST · строки 18793–18797

```
18794 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18795 Записывает в _impl_.deprecated_legacy_json_field_conflicts_ значение false
18796 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886696"></a>

## google::protobuf::EnumOptions::deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18798 · function

```
bool google::protobuf::EnumOptions::deprecated_legacy_json_field_conflicts() const
```

Возвращает результат _internal_deprecated_legacy_json_field_conflicts без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18798–18801

```
18800 Возвращает _internal_deprecated_legacy_json_field_conflicts()
```

<a id="sym-1886697"></a>

## google::protobuf::EnumOptions::set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18802 · function

```
void google::protobuf::EnumOptions::set_deprecated_legacy_json_field_conflicts(bool value)
```

AST · строки 18802–18806

```
18803 Вызывает _internal_set_deprecated_legacy_json_field_conflicts(value)
18804 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886698"></a>

## google::protobuf::EnumOptions::_internal_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18807 · function

```
bool google::protobuf::EnumOptions::_internal_deprecated_legacy_json_field_conflicts() const
```

AST · строки 18807–18810

```
18808 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18809 Возвращает _impl_.deprecated_legacy_json_field_conflicts_
```

<a id="sym-1886699"></a>

## google::protobuf::EnumOptions::_internal_set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18811 · function

```
void google::protobuf::EnumOptions::_internal_set_deprecated_legacy_json_field_conflicts(bool value)
```

AST · строки 18811–18814

```
18812 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18813 Записывает в _impl_.deprecated_legacy_json_field_conflicts_ значение value
```

<a id="sym-1886700"></a>

## google::protobuf::EnumOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18817 · function

```
bool google::protobuf::EnumOptions::has_features() const
```

AST · строки 18817–18821

```
18818 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
18819 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
18820 Возвращает value
```

<a id="sym-1886701"></a>

## google::protobuf::EnumOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18822 · function

```
void google::protobuf::EnumOptions::clear_features()
```

AST · строки 18822–18826

```
18823 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18824 Если (_impl_.features_ != nullptr)
18824   Вызывает _impl_.features_->Clear()
18825 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886702"></a>

## google::protobuf::EnumOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18827 · function

```
const::google::protobuf::FeatureSet & google::protobuf::EnumOptions::_internal_features() const
```

Границы Ctags · строки 18827–18831

```
18828 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18829 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
18830 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886703"></a>

## google::protobuf::EnumOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18832 · function

```
const::google::protobuf::FeatureSet & google::protobuf::EnumOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18832–18835

```
18834 Возвращает _internal_features()
```

<a id="sym-1886704"></a>

## google::protobuf::EnumOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18836 · function

```
void google::protobuf::EnumOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18836–18849

```
18838 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18839 Если (GetArena() == nullptr)
18840   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18842 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
18843 Если (value != nullptr)
18844   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18845 Иначе
18846   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886705"></a>

## google::protobuf::EnumOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18850 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::EnumOptions::release_features()
```

Границы Ctags · строки 18850–18868

```
18851 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18853 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18854 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
18855 Записывает в _impl_.features_ значение nullptr
18856 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
18857   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
18858   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18859   Если (GetArena() == nullptr)
18860     Операция — delete old
18862 Иначе
18863   Если (GetArena() != nullptr)
18864     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
18867 Возвращает released
```

<a id="sym-1886706"></a>

## google::protobuf::EnumOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18869 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::EnumOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 18869–18877

```
18870 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18873 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18874 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
18875 Записывает в _impl_.features_ значение nullptr
18876 Возвращает temp
```

<a id="sym-1886707"></a>

## google::protobuf::EnumOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18878 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::EnumOptions::_internal_mutable_features()
```

Границы Ctags · строки 18878–18885

```
18879 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18880 Если (_impl_.features_ == nullptr)
18881   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
18882   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
18884 Возвращает _impl_.features_
```

<a id="sym-1886708"></a>

## google::protobuf::EnumOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18886 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::EnumOptions::mutable_features()
```

Границы Ctags · строки 18886–18892

```
18888 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18889 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
18891 Возвращает _msg
```

<a id="sym-1886709"></a>

## google::protobuf::EnumOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18893 · function

```
void google::protobuf::EnumOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 18893–18912

```
18894 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
18895 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18896 Если (message_arena == nullptr)
18897   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
18900 Если (value != nullptr)
18901   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
18902   Если (message_arena != submessage_arena)
18903     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
18905   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
18906 Иначе
18907   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
18910 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886710"></a>

## google::protobuf::EnumOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18915 · function

```
int google::protobuf::EnumOptions::_internal_uninterpreted_option_size() const
```

AST · строки 18915–18917

```
18916 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886711"></a>

## google::protobuf::EnumOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18918 · function

```
int google::protobuf::EnumOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18918–18920

```
18919 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886712"></a>

## google::protobuf::EnumOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18921 · function

```
void google::protobuf::EnumOptions::clear_uninterpreted_option()
```

AST · строки 18921–18924

```
18922 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18923 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886713"></a>

## google::protobuf::EnumOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18925 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::EnumOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 18925–18929

```
18928 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886714"></a>

## google::protobuf::EnumOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18930 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::EnumOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 18930–18935

```
18933 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18934 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886715"></a>

## google::protobuf::EnumOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18936 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::EnumOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 18936–18940

```
18939 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886716"></a>

## google::protobuf::EnumOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18941 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::EnumOptions::add_uninterpreted_option()
```

Границы Ctags · строки 18941–18947

```
18943 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18944 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
18946 Возвращает _add
```

<a id="sym-1886717"></a>

## google::protobuf::EnumOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18948 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::EnumOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18948–18952

```
18951 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886718"></a>

## google::protobuf::EnumOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18954 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::EnumOptions::_internal_uninterpreted_option() const
```

AST · строки 18954–18957

```
18955 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18956 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886719"></a>

## google::protobuf::EnumOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18959 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::EnumOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 18959–18962

```
18960 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18961 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886720"></a>

## google::protobuf::EnumValueOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18969 · function

```
bool google::protobuf::EnumValueOptions::has_deprecated() const
```

AST · строки 18969–18972

```
18970 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
18971 Возвращает value
```

<a id="sym-1886721"></a>

## google::protobuf::EnumValueOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18973 · function

```
void google::protobuf::EnumValueOptions::clear_deprecated()
```

AST · строки 18973–18977

```
18974 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18975 Записывает в _impl_.deprecated_ значение false
18976 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886722"></a>

## google::protobuf::EnumValueOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18978 · function

```
bool google::protobuf::EnumValueOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18978–18981

```
18980 Возвращает _internal_deprecated()
```

<a id="sym-1886723"></a>

## google::protobuf::EnumValueOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18982 · function

```
void google::protobuf::EnumValueOptions::set_deprecated(bool value)
```

AST · строки 18982–18986

```
18983 Вызывает _internal_set_deprecated(value)
18984 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886724"></a>

## google::protobuf::EnumValueOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18987 · function

```
bool google::protobuf::EnumValueOptions::_internal_deprecated() const
```

AST · строки 18987–18990

```
18988 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
18989 Возвращает _impl_.deprecated_
```

<a id="sym-1886725"></a>

## google::protobuf::EnumValueOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18991 · function

```
void google::protobuf::EnumValueOptions::_internal_set_deprecated(bool value)
```

AST · строки 18991–18994

```
18992 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
18993 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886726"></a>

## google::protobuf::EnumValueOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 18997 · function

```
bool google::protobuf::EnumValueOptions::has_features() const
```

AST · строки 18997–19001

```
18998 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
18999 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
19000 Возвращает value
```

<a id="sym-1886727"></a>

## google::protobuf::EnumValueOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19002 · function

```
void google::protobuf::EnumValueOptions::clear_features()
```

AST · строки 19002–19006

```
19003 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19004 Если (_impl_.features_ != nullptr)
19004   Вызывает _impl_.features_->Clear()
19005 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886728"></a>

## google::protobuf::EnumValueOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19007 · function

```
const::google::protobuf::FeatureSet & google::protobuf::EnumValueOptions::_internal_features() const
```

Границы Ctags · строки 19007–19011

```
19008 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19009 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
19010 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886729"></a>

## google::protobuf::EnumValueOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19012 · function

```
const::google::protobuf::FeatureSet & google::protobuf::EnumValueOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19012–19015

```
19014 Возвращает _internal_features()
```

<a id="sym-1886730"></a>

## google::protobuf::EnumValueOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19016 · function

```
void google::protobuf::EnumValueOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19016–19029

```
19018 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19019 Если (GetArena() == nullptr)
19020   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19022 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
19023 Если (value != nullptr)
19024   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19025 Иначе
19026   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886731"></a>

## google::protobuf::EnumValueOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19030 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::EnumValueOptions::release_features()
```

Границы Ctags · строки 19030–19048

```
19031 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19033 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19034 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
19035 Записывает в _impl_.features_ значение nullptr
19036 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
19037   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
19038   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19039   Если (GetArena() == nullptr)
19040     Операция — delete old
19042 Иначе
19043   Если (GetArena() != nullptr)
19044     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19047 Возвращает released
```

<a id="sym-1886732"></a>

## google::protobuf::EnumValueOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19049 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::EnumValueOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 19049–19057

```
19050 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19053 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19054 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
19055 Записывает в _impl_.features_ значение nullptr
19056 Возвращает temp
```

<a id="sym-1886733"></a>

## google::protobuf::EnumValueOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19058 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::_internal_mutable_features()
```

Границы Ctags · строки 19058–19065

```
19059 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19060 Если (_impl_.features_ == nullptr)
19061   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
19062   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
19064 Возвращает _impl_.features_
```

<a id="sym-1886734"></a>

## google::protobuf::EnumValueOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19066 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::mutable_features()
```

Границы Ctags · строки 19066–19072

```
19068 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19069 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
19071 Возвращает _msg
```

<a id="sym-1886735"></a>

## google::protobuf::EnumValueOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19073 · function

```
void google::protobuf::EnumValueOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19073–19092

```
19074 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
19075 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19076 Если (message_arena == nullptr)
19077   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19080 Если (value != nullptr)
19081   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
19082   Если (message_arena != submessage_arena)
19083     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
19085   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19086 Иначе
19087   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19090 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886736"></a>

## google::protobuf::EnumValueOptions::has_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19095 · function

```
bool google::protobuf::EnumValueOptions::has_debug_redact() const
```

AST · строки 19095–19098

```
19096 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
19097 Возвращает value
```

<a id="sym-1886737"></a>

## google::protobuf::EnumValueOptions::clear_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19099 · function

```
void google::protobuf::EnumValueOptions::clear_debug_redact()
```

AST · строки 19099–19103

```
19100 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19101 Записывает в _impl_.debug_redact_ значение false
19102 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886738"></a>

## google::protobuf::EnumValueOptions::debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19104 · function

```
bool google::protobuf::EnumValueOptions::debug_redact() const
```

Возвращает результат _internal_debug_redact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19104–19107

```
19106 Возвращает _internal_debug_redact()
```

<a id="sym-1886739"></a>

## google::protobuf::EnumValueOptions::set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19108 · function

```
void google::protobuf::EnumValueOptions::set_debug_redact(bool value)
```

AST · строки 19108–19112

```
19109 Вызывает _internal_set_debug_redact(value)
19110 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886740"></a>

## google::protobuf::EnumValueOptions::_internal_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19113 · function

```
bool google::protobuf::EnumValueOptions::_internal_debug_redact() const
```

AST · строки 19113–19116

```
19114 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19115 Возвращает _impl_.debug_redact_
```

<a id="sym-1886741"></a>

## google::protobuf::EnumValueOptions::_internal_set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19117 · function

```
void google::protobuf::EnumValueOptions::_internal_set_debug_redact(bool value)
```

AST · строки 19117–19120

```
19118 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19119 Записывает в _impl_.debug_redact_ значение value
```

<a id="sym-1886742"></a>

## google::protobuf::EnumValueOptions::has_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19123 · function

```
bool google::protobuf::EnumValueOptions::has_feature_support() const
```

AST · строки 19123–19127

```
19124 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
19125 Вызывает PROTOBUF_ASSUME(!value || _impl_.feature_support_ != nullptr)
19126 Возвращает value
```

<a id="sym-1886743"></a>

## google::protobuf::EnumValueOptions::clear_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19128 · function

```
void google::protobuf::EnumValueOptions::clear_feature_support()
```

AST · строки 19128–19132

```
19129 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19130 Если (_impl_.feature_support_ != nullptr)
19130   Вызывает _impl_.feature_support_->Clear()
19131 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886744"></a>

## google::protobuf::EnumValueOptions::_internal_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19133 · function

```
const::google::protobuf::FieldOptions_FeatureSupport & google::protobuf::EnumValueOptions::_internal_feature_support() const
```

Границы Ctags · строки 19133–19137

```
19134 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19135 Объявляет — const ::google::protobuf::FieldOptions_FeatureSupport* p = _impl_.feature_support_;
19136 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FieldOptions_FeatureSupport&>(::google::protobuf::_FieldOptions_FeatureSupport_default_instance_)
```

<a id="sym-1886745"></a>

## google::protobuf::EnumValueOptions::feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19138 · function

```
const::google::protobuf::FieldOptions_FeatureSupport & google::protobuf::EnumValueOptions::feature_support() const
```

Возвращает результат _internal_feature_support без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19138–19141

```
19140 Возвращает _internal_feature_support()
```

<a id="sym-1886746"></a>

## google::protobuf::EnumValueOptions::unsafe_arena_set_allocated_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19142 · function

```
void google::protobuf::EnumValueOptions::unsafe_arena_set_allocated_feature_support(::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE value)
```

AST · строки 19142–19155

```
19144 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19145 Если (GetArena() == nullptr)
19146   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.feature_support_)
19148 Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(value)
19149 Если (value != nullptr)
19150   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
19151 Иначе
19152   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886747"></a>

## google::protobuf::EnumValueOptions::release_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19156 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE google::protobuf::EnumValueOptions::release_feature_support()
```

Границы Ctags · строки 19156–19174

```
19157 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19159 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
19160 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* released = _impl_.feature_support_;
19161 Записывает в _impl_.feature_support_ значение nullptr
19162 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
19163   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
19164   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19165   Если (GetArena() == nullptr)
19166     Операция — delete old
19168 Иначе
19169   Если (GetArena() != nullptr)
19170     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19173 Возвращает released
```

<a id="sym-1886748"></a>

## google::protobuf::EnumValueOptions::unsafe_arena_release_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19175 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE google::protobuf::EnumValueOptions::unsafe_arena_release_feature_support()
```

Границы Ctags · строки 19175–19183

```
19176 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19179 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
19180 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* temp = _impl_.feature_support_;
19181 Записывает в _impl_.feature_support_ значение nullptr
19182 Возвращает temp
```

<a id="sym-1886749"></a>

## google::protobuf::EnumValueOptions::_internal_mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19184 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::_internal_mutable_feature_support()
```

Границы Ctags · строки 19184–19191

```
19185 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19186 Если (_impl_.feature_support_ == nullptr)
19187   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FieldOptions_FeatureSupport>(GetArena());
19188   Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(p)
19190 Возвращает _impl_.feature_support_
```

<a id="sym-1886750"></a>

## google::protobuf::EnumValueOptions::mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19192 · function

```
::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::mutable_feature_support()
```

Границы Ctags · строки 19192–19198

```
19194 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
19195 Объявляет — ::google::protobuf::FieldOptions_FeatureSupport* _msg = _internal_mutable_feature_support();
19197 Возвращает _msg
```

<a id="sym-1886751"></a>

## google::protobuf::EnumValueOptions::set_allocated_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19199 · function

```
void google::protobuf::EnumValueOptions::set_allocated_feature_support(::google::protobuf::FieldOptions_FeatureSupport * PROTOBUF_NULLABLE value)
```

AST · строки 19199–19218

```
19200 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
19201 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19202 Если (message_arena == nullptr)
19203   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.feature_support_)
19206 Если (value != nullptr)
19207   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
19208   Если (message_arena != submessage_arena)
19209     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
19211   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
19212 Иначе
19213   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
19216 Записывает в _impl_.feature_support_ значение reinterpret_cast<::google::protobuf::FieldOptions_FeatureSupport*>(value)
```

<a id="sym-1886752"></a>

## google::protobuf::EnumValueOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19221 · function

```
int google::protobuf::EnumValueOptions::_internal_uninterpreted_option_size() const
```

AST · строки 19221–19223

```
19222 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886753"></a>

## google::protobuf::EnumValueOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19224 · function

```
int google::protobuf::EnumValueOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19224–19226

```
19225 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886754"></a>

## google::protobuf::EnumValueOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19227 · function

```
void google::protobuf::EnumValueOptions::clear_uninterpreted_option()
```

AST · строки 19227–19230

```
19228 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19229 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886755"></a>

## google::protobuf::EnumValueOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19231 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 19231–19235

```
19234 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886756"></a>

## google::protobuf::EnumValueOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19236 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 19236–19241

```
19239 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19240 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886757"></a>

## google::protobuf::EnumValueOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19242 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::EnumValueOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 19242–19246

```
19245 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886758"></a>

## google::protobuf::EnumValueOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19247 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::add_uninterpreted_option()
```

Границы Ctags · строки 19247–19253

```
19249 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19250 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
19252 Возвращает _add
```

<a id="sym-1886759"></a>

## google::protobuf::EnumValueOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19254 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::EnumValueOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19254–19258

```
19257 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886760"></a>

## google::protobuf::EnumValueOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19260 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::EnumValueOptions::_internal_uninterpreted_option() const
```

AST · строки 19260–19263

```
19261 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19262 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886761"></a>

## google::protobuf::EnumValueOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19265 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::EnumValueOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 19265–19268

```
19266 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19267 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886762"></a>

## google::protobuf::ServiceOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19275 · function

```
bool google::protobuf::ServiceOptions::has_features() const
```

AST · строки 19275–19279

```
19276 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
19277 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
19278 Возвращает value
```

<a id="sym-1886763"></a>

## google::protobuf::ServiceOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19280 · function

```
void google::protobuf::ServiceOptions::clear_features()
```

AST · строки 19280–19284

```
19281 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19282 Если (_impl_.features_ != nullptr)
19282   Вызывает _impl_.features_->Clear()
19283 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886764"></a>

## google::protobuf::ServiceOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19285 · function

```
const::google::protobuf::FeatureSet & google::protobuf::ServiceOptions::_internal_features() const
```

Границы Ctags · строки 19285–19289

```
19286 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19287 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
19288 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886765"></a>

## google::protobuf::ServiceOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19290 · function

```
const::google::protobuf::FeatureSet & google::protobuf::ServiceOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19290–19293

```
19292 Возвращает _internal_features()
```

<a id="sym-1886766"></a>

## google::protobuf::ServiceOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19294 · function

```
void google::protobuf::ServiceOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19294–19307

```
19296 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19297 Если (GetArena() == nullptr)
19298   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19300 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
19301 Если (value != nullptr)
19302   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19303 Иначе
19304   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886767"></a>

## google::protobuf::ServiceOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19308 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::ServiceOptions::release_features()
```

Границы Ctags · строки 19308–19326

```
19309 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19311 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19312 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
19313 Записывает в _impl_.features_ значение nullptr
19314 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
19315   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
19316   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19317   Если (GetArena() == nullptr)
19318     Операция — delete old
19320 Иначе
19321   Если (GetArena() != nullptr)
19322     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19325 Возвращает released
```

<a id="sym-1886768"></a>

## google::protobuf::ServiceOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19327 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::ServiceOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 19327–19335

```
19328 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19331 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19332 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
19333 Записывает в _impl_.features_ значение nullptr
19334 Возвращает temp
```

<a id="sym-1886769"></a>

## google::protobuf::ServiceOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19336 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::ServiceOptions::_internal_mutable_features()
```

Границы Ctags · строки 19336–19343

```
19337 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19338 Если (_impl_.features_ == nullptr)
19339   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
19340   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
19342 Возвращает _impl_.features_
```

<a id="sym-1886770"></a>

## google::protobuf::ServiceOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19344 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::ServiceOptions::mutable_features()
```

Границы Ctags · строки 19344–19350

```
19346 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19347 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
19349 Возвращает _msg
```

<a id="sym-1886771"></a>

## google::protobuf::ServiceOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19351 · function

```
void google::protobuf::ServiceOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19351–19370

```
19352 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
19353 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19354 Если (message_arena == nullptr)
19355   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19358 Если (value != nullptr)
19359   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
19360   Если (message_arena != submessage_arena)
19361     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
19363   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19364 Иначе
19365   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19368 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886772"></a>

## google::protobuf::ServiceOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19373 · function

```
bool google::protobuf::ServiceOptions::has_deprecated() const
```

AST · строки 19373–19376

```
19374 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
19375 Возвращает value
```

<a id="sym-1886773"></a>

## google::protobuf::ServiceOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19377 · function

```
void google::protobuf::ServiceOptions::clear_deprecated()
```

AST · строки 19377–19381

```
19378 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19379 Записывает в _impl_.deprecated_ значение false
19380 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886774"></a>

## google::protobuf::ServiceOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19382 · function

```
bool google::protobuf::ServiceOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19382–19385

```
19384 Возвращает _internal_deprecated()
```

<a id="sym-1886775"></a>

## google::protobuf::ServiceOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19386 · function

```
void google::protobuf::ServiceOptions::set_deprecated(bool value)
```

AST · строки 19386–19390

```
19387 Вызывает _internal_set_deprecated(value)
19388 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886776"></a>

## google::protobuf::ServiceOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19391 · function

```
bool google::protobuf::ServiceOptions::_internal_deprecated() const
```

AST · строки 19391–19394

```
19392 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19393 Возвращает _impl_.deprecated_
```

<a id="sym-1886777"></a>

## google::protobuf::ServiceOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19395 · function

```
void google::protobuf::ServiceOptions::_internal_set_deprecated(bool value)
```

AST · строки 19395–19398

```
19396 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19397 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886778"></a>

## google::protobuf::ServiceOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19401 · function

```
int google::protobuf::ServiceOptions::_internal_uninterpreted_option_size() const
```

AST · строки 19401–19403

```
19402 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886779"></a>

## google::protobuf::ServiceOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19404 · function

```
int google::protobuf::ServiceOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19404–19406

```
19405 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886780"></a>

## google::protobuf::ServiceOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19407 · function

```
void google::protobuf::ServiceOptions::clear_uninterpreted_option()
```

AST · строки 19407–19410

```
19408 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19409 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886781"></a>

## google::protobuf::ServiceOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19411 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::ServiceOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 19411–19415

```
19414 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886782"></a>

## google::protobuf::ServiceOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19416 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::ServiceOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 19416–19421

```
19419 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19420 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886783"></a>

## google::protobuf::ServiceOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19422 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::ServiceOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 19422–19426

```
19425 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886784"></a>

## google::protobuf::ServiceOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19427 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::ServiceOptions::add_uninterpreted_option()
```

Границы Ctags · строки 19427–19433

```
19429 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19430 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
19432 Возвращает _add
```

<a id="sym-1886785"></a>

## google::protobuf::ServiceOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19434 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::ServiceOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19434–19438

```
19437 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886786"></a>

## google::protobuf::ServiceOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19440 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::ServiceOptions::_internal_uninterpreted_option() const
```

AST · строки 19440–19443

```
19441 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19442 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886787"></a>

## google::protobuf::ServiceOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19445 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::ServiceOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 19445–19448

```
19446 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19447 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886788"></a>

## google::protobuf::MethodOptions::has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19455 · function

```
bool google::protobuf::MethodOptions::has_deprecated() const
```

AST · строки 19455–19458

```
19456 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
19457 Возвращает value
```

<a id="sym-1886789"></a>

## google::protobuf::MethodOptions::clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19459 · function

```
void google::protobuf::MethodOptions::clear_deprecated()
```

AST · строки 19459–19463

```
19460 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19461 Записывает в _impl_.deprecated_ значение false
19462 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886790"></a>

## google::protobuf::MethodOptions::deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19464 · function

```
bool google::protobuf::MethodOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19464–19467

```
19466 Возвращает _internal_deprecated()
```

<a id="sym-1886791"></a>

## google::protobuf::MethodOptions::set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19468 · function

```
void google::protobuf::MethodOptions::set_deprecated(bool value)
```

AST · строки 19468–19472

```
19469 Вызывает _internal_set_deprecated(value)
19470 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886792"></a>

## google::protobuf::MethodOptions::_internal_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19473 · function

```
bool google::protobuf::MethodOptions::_internal_deprecated() const
```

AST · строки 19473–19476

```
19474 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19475 Возвращает _impl_.deprecated_
```

<a id="sym-1886793"></a>

## google::protobuf::MethodOptions::_internal_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19477 · function

```
void google::protobuf::MethodOptions::_internal_set_deprecated(bool value)
```

AST · строки 19477–19480

```
19478 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19479 Записывает в _impl_.deprecated_ значение value
```

<a id="sym-1886794"></a>

## google::protobuf::MethodOptions::has_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19483 · function

```
bool google::protobuf::MethodOptions::has_idempotency_level() const
```

AST · строки 19483–19486

```
19484 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
19485 Возвращает value
```

<a id="sym-1886795"></a>

## google::protobuf::MethodOptions::clear_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19487 · function

```
void google::protobuf::MethodOptions::clear_idempotency_level()
```

AST · строки 19487–19491

```
19488 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19489 Записывает в _impl_.idempotency_level_ значение 0
19490 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886796"></a>

## google::protobuf::MethodOptions::idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19492 · function

```
::google::protobuf::MethodOptions_IdempotencyLevel google::protobuf::MethodOptions::idempotency_level() const
```

Возвращает результат _internal_idempotency_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19492–19495

```
19494 Возвращает _internal_idempotency_level()
```

<a id="sym-1886797"></a>

## google::protobuf::MethodOptions::set_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19496 · function

```
void google::protobuf::MethodOptions::set_idempotency_level(::google::protobuf::MethodOptions_IdempotencyLevel value)
```

AST · строки 19496–19500

```
19497 Вызывает _internal_set_idempotency_level(value)
19498 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886798"></a>

## google::protobuf::MethodOptions::_internal_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19501 · function

```
::google::protobuf::MethodOptions_IdempotencyLevel google::protobuf::MethodOptions::_internal_idempotency_level() const
```

AST · строки 19501–19504

```
19502 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19503 Возвращает static_cast<::google::protobuf::MethodOptions_IdempotencyLevel>(_impl_.idempotency_level_)
```

<a id="sym-1886799"></a>

## google::protobuf::MethodOptions::_internal_set_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19505 · function

```
void google::protobuf::MethodOptions::_internal_set_idempotency_level(::google::protobuf::MethodOptions_IdempotencyLevel value)
```

AST · строки 19505–19511

```
19506 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19508 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::MethodOptions_IdempotencyLevel_internal_data_))
19510 Записывает в _impl_.idempotency_level_ значение value
```

<a id="sym-1886800"></a>

## google::protobuf::MethodOptions::has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19514 · function

```
bool google::protobuf::MethodOptions::has_features() const
```

AST · строки 19514–19518

```
19515 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
19516 Вызывает PROTOBUF_ASSUME(!value || _impl_.features_ != nullptr)
19517 Возвращает value
```

<a id="sym-1886801"></a>

## google::protobuf::MethodOptions::clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19519 · function

```
void google::protobuf::MethodOptions::clear_features()
```

AST · строки 19519–19523

```
19520 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19521 Если (_impl_.features_ != nullptr)
19521   Вызывает _impl_.features_->Clear()
19522 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886802"></a>

## google::protobuf::MethodOptions::_internal_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19524 · function

```
const::google::protobuf::FeatureSet & google::protobuf::MethodOptions::_internal_features() const
```

Границы Ctags · строки 19524–19528

```
19525 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19526 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.features_;
19527 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886803"></a>

## google::protobuf::MethodOptions::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19529 · function

```
const::google::protobuf::FeatureSet & google::protobuf::MethodOptions::features() const
```

Возвращает результат _internal_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19529–19532

```
19531 Возвращает _internal_features()
```

<a id="sym-1886804"></a>

## google::protobuf::MethodOptions::unsafe_arena_set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19533 · function

```
void google::protobuf::MethodOptions::unsafe_arena_set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19533–19546

```
19535 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19536 Если (GetArena() == nullptr)
19537   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19539 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
19540 Если (value != nullptr)
19541   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19542 Иначе
19543   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886805"></a>

## google::protobuf::MethodOptions::release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19547 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::MethodOptions::release_features()
```

Границы Ctags · строки 19547–19565

```
19548 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19550 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19551 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.features_;
19552 Записывает в _impl_.features_ значение nullptr
19553 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
19554   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
19555   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19556   Если (GetArena() == nullptr)
19557     Операция — delete old
19559 Иначе
19560   Если (GetArena() != nullptr)
19561     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
19564 Возвращает released
```

<a id="sym-1886806"></a>

## google::protobuf::MethodOptions::unsafe_arena_release_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19566 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::MethodOptions::unsafe_arena_release_features()
```

Границы Ctags · строки 19566–19574

```
19567 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19570 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19571 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.features_;
19572 Записывает в _impl_.features_ значение nullptr
19573 Возвращает temp
```

<a id="sym-1886807"></a>

## google::protobuf::MethodOptions::_internal_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19575 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::MethodOptions::_internal_mutable_features()
```

Границы Ctags · строки 19575–19582

```
19576 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19577 Если (_impl_.features_ == nullptr)
19578   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
19579   Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
19581 Возвращает _impl_.features_
```

<a id="sym-1886808"></a>

## google::protobuf::MethodOptions::mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19583 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::MethodOptions::mutable_features()
```

Границы Ctags · строки 19583–19589

```
19585 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19586 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_features();
19588 Возвращает _msg
```

<a id="sym-1886809"></a>

## google::protobuf::MethodOptions::set_allocated_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19590 · function

```
void google::protobuf::MethodOptions::set_allocated_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 19590–19609

```
19591 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
19592 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19593 Если (message_arena == nullptr)
19594   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.features_)
19597 Если (value != nullptr)
19598   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
19599   Если (message_arena != submessage_arena)
19600     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
19602   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19603 Иначе
19604   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19607 Записывает в _impl_.features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886810"></a>

## google::protobuf::MethodOptions::_internal_uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19612 · function

```
int google::protobuf::MethodOptions::_internal_uninterpreted_option_size() const
```

AST · строки 19612–19614

```
19613 Возвращает _internal_uninterpreted_option().size()
```

<a id="sym-1886811"></a>

## google::protobuf::MethodOptions::uninterpreted_option_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19615 · function

```
int google::protobuf::MethodOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19615–19617

```
19616 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-1886812"></a>

## google::protobuf::MethodOptions::clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19618 · function

```
void google::protobuf::MethodOptions::clear_uninterpreted_option()
```

AST · строки 19618–19621

```
19619 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19620 Вызывает _impl_.uninterpreted_option_.Clear()
```

<a id="sym-1886813"></a>

## google::protobuf::MethodOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19622 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::MethodOptions::mutable_uninterpreted_option(int index)
```

Границы Ctags · строки 19622–19626

```
19625 Возвращает _internal_mutable_uninterpreted_option()->Mutable(index)
```

<a id="sym-1886814"></a>

## google::protobuf::MethodOptions::mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19627 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::MethodOptions::mutable_uninterpreted_option()
```

Границы Ctags · строки 19627–19632

```
19630 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19631 Возвращает _internal_mutable_uninterpreted_option()
```

<a id="sym-1886815"></a>

## google::protobuf::MethodOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19633 · function

```
const::google::protobuf::UninterpretedOption & google::protobuf::MethodOptions::uninterpreted_option(int index) const
```

Границы Ctags · строки 19633–19637

```
19636 Возвращает _internal_uninterpreted_option().Get(index)
```

<a id="sym-1886816"></a>

## google::protobuf::MethodOptions::add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19638 · function

```
::google::protobuf::UninterpretedOption * PROTOBUF_NONNULL google::protobuf::MethodOptions::add_uninterpreted_option()
```

Границы Ctags · строки 19638–19644

```
19640 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19641 Объявляет — ::google::protobuf::UninterpretedOption* _add = _internal_mutable_uninterpreted_option()->Add();
19643 Возвращает _add
```

<a id="sym-1886817"></a>

## google::protobuf::MethodOptions::uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19645 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::MethodOptions::uninterpreted_option() const
```

Возвращает результат _internal_uninterpreted_option без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19645–19649

```
19648 Возвращает _internal_uninterpreted_option()
```

<a id="sym-1886818"></a>

## google::protobuf::MethodOptions::_internal_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19651 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> & google::protobuf::MethodOptions::_internal_uninterpreted_option() const
```

AST · строки 19651–19654

```
19652 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19653 Возвращает _impl_.uninterpreted_option_
```

<a id="sym-1886819"></a>

## google::protobuf::MethodOptions::_internal_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19656 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption> * PROTOBUF_NONNULL google::protobuf::MethodOptions::_internal_mutable_uninterpreted_option()
```

AST · строки 19656–19659

```
19657 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19658 Возвращает &_impl_.uninterpreted_option_
```

<a id="sym-1886820"></a>

## google::protobuf::UninterpretedOption_NamePart::has_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19666 · function

```
bool google::protobuf::UninterpretedOption_NamePart::has_name_part() const
```

AST · строки 19666–19669

```
19667 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
19668 Возвращает value
```

<a id="sym-1886821"></a>

## google::protobuf::UninterpretedOption_NamePart::clear_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19670 · function

```
void google::protobuf::UninterpretedOption_NamePart::clear_name_part()
```

AST · строки 19670–19674

```
19671 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19672 Вызывает _impl_.name_part_.ClearToEmpty()
19673 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886822"></a>

## google::protobuf::UninterpretedOption_NamePart::name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19675 · function

```
const std::string & google::protobuf::UninterpretedOption_NamePart::name_part() const
```

Возвращает результат _internal_name_part без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19675–19679

```
19678 Возвращает _internal_name_part()
```

<a id="sym-1886823"></a>

## google::protobuf::UninterpretedOption_NamePart::set_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19681 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::UninterpretedOption_NamePart::set_name_part(Arg_ && arg,Args_...args)
```

AST · строки 19681–19686

```
19682 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19683 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19684 Вызывает _impl_.name_part_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886824"></a>

## google::protobuf::UninterpretedOption_NamePart::mutable_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19687 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::mutable_name_part()
```

Границы Ctags · строки 19687–19692

```
19689 Объявляет — std::string* _s = _internal_mutable_name_part();
19691 Возвращает _s
```

<a id="sym-1886825"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19693 · function

```
const std::string & google::protobuf::UninterpretedOption_NamePart::_internal_name_part() const
```

Границы Ctags · строки 19693–19696

```
19694 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19695 Возвращает _impl_.name_part_.Get()
```

<a id="sym-1886826"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_set_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19697 · function

```
void google::protobuf::UninterpretedOption_NamePart::_internal_set_name_part(const std::string & value)
```

AST · строки 19697–19701

```
19698 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19699 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19700 Вызывает _impl_.name_part_.Set(value, GetArena())
```

<a id="sym-1886827"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_mutable_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19702 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::_internal_mutable_name_part()
```

Границы Ctags · строки 19702–19706

```
19703 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19704 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19705 Возвращает _impl_.name_part_.Mutable( GetArena())
```

<a id="sym-1886828"></a>

## google::protobuf::UninterpretedOption_NamePart::release_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19707 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::UninterpretedOption_NamePart::release_name_part()
```

Границы Ctags · строки 19707–19719

```
19708 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19710 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
19711   Возвращает nullptr
19713 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19714 Объявляет — auto* released = _impl_.name_part_.Release();
19715 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
19716   Вызывает _impl_.name_part_.Set("", GetArena())
19718 Возвращает released
```

<a id="sym-1886829"></a>

## google::protobuf::UninterpretedOption_NamePart::set_allocated_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19720 · function

```
void google::protobuf::UninterpretedOption_NamePart::set_allocated_name_part(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 19720–19732

```
19721 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19722 Если (value != nullptr)
19723   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19724 Иначе
19725   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19727 Вызывает _impl_.name_part_.SetAllocated(value, GetArena())
19728 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_part_.IsDefault())
19729   Вызывает _impl_.name_part_.Set("", GetArena())
```

<a id="sym-1886830"></a>

## google::protobuf::UninterpretedOption_NamePart::has_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19735 · function

```
bool google::protobuf::UninterpretedOption_NamePart::has_is_extension() const
```

AST · строки 19735–19738

```
19736 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
19737 Возвращает value
```

<a id="sym-1886831"></a>

## google::protobuf::UninterpretedOption_NamePart::clear_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19739 · function

```
void google::protobuf::UninterpretedOption_NamePart::clear_is_extension()
```

AST · строки 19739–19743

```
19740 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19741 Записывает в _impl_.is_extension_ значение false
19742 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886832"></a>

## google::protobuf::UninterpretedOption_NamePart::is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19744 · function

```
bool google::protobuf::UninterpretedOption_NamePart::is_extension() const
```

Возвращает результат _internal_is_extension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19744–19747

```
19746 Возвращает _internal_is_extension()
```

<a id="sym-1886833"></a>

## google::protobuf::UninterpretedOption_NamePart::set_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19748 · function

```
void google::protobuf::UninterpretedOption_NamePart::set_is_extension(bool value)
```

AST · строки 19748–19752

```
19749 Вызывает _internal_set_is_extension(value)
19750 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886834"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19753 · function

```
bool google::protobuf::UninterpretedOption_NamePart::_internal_is_extension() const
```

AST · строки 19753–19756

```
19754 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19755 Возвращает _impl_.is_extension_
```

<a id="sym-1886835"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_set_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19757 · function

```
void google::protobuf::UninterpretedOption_NamePart::_internal_set_is_extension(bool value)
```

AST · строки 19757–19760

```
19758 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19759 Записывает в _impl_.is_extension_ значение value
```

<a id="sym-1886836"></a>

## google::protobuf::UninterpretedOption::_internal_name_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19767 · function

```
int google::protobuf::UninterpretedOption::_internal_name_size() const
```

AST · строки 19767–19769

```
19768 Возвращает _internal_name().size()
```

<a id="sym-1886837"></a>

## google::protobuf::UninterpretedOption::name_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19770 · function

```
int google::protobuf::UninterpretedOption::name_size() const
```

Возвращает результат _internal_name_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19770–19772

```
19771 Возвращает _internal_name_size()
```

<a id="sym-1886838"></a>

## google::protobuf::UninterpretedOption::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19773 · function

```
void google::protobuf::UninterpretedOption::clear_name()
```

AST · строки 19773–19776

```
19774 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19775 Вызывает _impl_.name_.Clear()
```

<a id="sym-1886839"></a>

## google::protobuf::UninterpretedOption::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19777 · function

```
::google::protobuf::UninterpretedOption_NamePart * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::mutable_name(int index)
```

Границы Ctags · строки 19777–19781

```
19780 Возвращает _internal_mutable_name()->Mutable(index)
```

<a id="sym-1886840"></a>

## google::protobuf::UninterpretedOption::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19782 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption_NamePart> * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::mutable_name()
```

Границы Ctags · строки 19782–19787

```
19785 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19786 Возвращает _internal_mutable_name()
```

<a id="sym-1886841"></a>

## google::protobuf::UninterpretedOption::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19788 · function

```
const::google::protobuf::UninterpretedOption_NamePart & google::protobuf::UninterpretedOption::name(int index) const
```

Границы Ctags · строки 19788–19792

```
19791 Возвращает _internal_name().Get(index)
```

<a id="sym-1886842"></a>

## google::protobuf::UninterpretedOption::add_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19793 · function

```
::google::protobuf::UninterpretedOption_NamePart * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::add_name()
```

Границы Ctags · строки 19793–19799

```
19795 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19796 Объявляет — ::google::protobuf::UninterpretedOption_NamePart* _add = _internal_mutable_name()->Add();
19798 Возвращает _add
```

<a id="sym-1886843"></a>

## google::protobuf::UninterpretedOption::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19800 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption_NamePart> & google::protobuf::UninterpretedOption::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19800–19804

```
19803 Возвращает _internal_name()
```

<a id="sym-1886844"></a>

## google::protobuf::UninterpretedOption::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19806 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption_NamePart> & google::protobuf::UninterpretedOption::_internal_name() const
```

AST · строки 19806–19809

```
19807 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19808 Возвращает _impl_.name_
```

<a id="sym-1886845"></a>

## google::protobuf::UninterpretedOption::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19811 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::UninterpretedOption_NamePart> * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::_internal_mutable_name()
```

AST · строки 19811–19814

```
19812 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19813 Возвращает &_impl_.name_
```

<a id="sym-1886846"></a>

## google::protobuf::UninterpretedOption::has_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19817 · function

```
bool google::protobuf::UninterpretedOption::has_identifier_value() const
```

AST · строки 19817–19820

```
19818 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
19819 Возвращает value
```

<a id="sym-1886847"></a>

## google::protobuf::UninterpretedOption::clear_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19821 · function

```
void google::protobuf::UninterpretedOption::clear_identifier_value()
```

AST · строки 19821–19825

```
19822 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19823 Вызывает _impl_.identifier_value_.ClearToEmpty()
19824 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886848"></a>

## google::protobuf::UninterpretedOption::identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19826 · function

```
const std::string & google::protobuf::UninterpretedOption::identifier_value() const
```

Возвращает результат _internal_identifier_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19826–19830

```
19829 Возвращает _internal_identifier_value()
```

<a id="sym-1886849"></a>

## google::protobuf::UninterpretedOption::set_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19832 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::UninterpretedOption::set_identifier_value(Arg_ && arg,Args_...args)
```

AST · строки 19832–19837

```
19833 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19834 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19835 Вызывает _impl_.identifier_value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886850"></a>

## google::protobuf::UninterpretedOption::mutable_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19838 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::mutable_identifier_value()
```

Границы Ctags · строки 19838–19843

```
19840 Объявляет — std::string* _s = _internal_mutable_identifier_value();
19842 Возвращает _s
```

<a id="sym-1886851"></a>

## google::protobuf::UninterpretedOption::_internal_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19844 · function

```
const std::string & google::protobuf::UninterpretedOption::_internal_identifier_value() const
```

Границы Ctags · строки 19844–19847

```
19845 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19846 Возвращает _impl_.identifier_value_.Get()
```

<a id="sym-1886852"></a>

## google::protobuf::UninterpretedOption::_internal_set_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19848 · function

```
void google::protobuf::UninterpretedOption::_internal_set_identifier_value(const std::string & value)
```

AST · строки 19848–19852

```
19849 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19850 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19851 Вызывает _impl_.identifier_value_.Set(value, GetArena())
```

<a id="sym-1886853"></a>

## google::protobuf::UninterpretedOption::_internal_mutable_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19853 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::_internal_mutable_identifier_value()
```

Границы Ctags · строки 19853–19857

```
19854 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19855 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19856 Возвращает _impl_.identifier_value_.Mutable( GetArena())
```

<a id="sym-1886854"></a>

## google::protobuf::UninterpretedOption::release_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19858 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::UninterpretedOption::release_identifier_value()
```

Границы Ctags · строки 19858–19870

```
19859 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19861 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
19862   Возвращает nullptr
19864 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19865 Объявляет — auto* released = _impl_.identifier_value_.Release();
19866 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
19867   Вызывает _impl_.identifier_value_.Set("", GetArena())
19869 Возвращает released
```

<a id="sym-1886855"></a>

## google::protobuf::UninterpretedOption::set_allocated_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19871 · function

```
void google::protobuf::UninterpretedOption::set_allocated_identifier_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 19871–19883

```
19872 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19873 Если (value != nullptr)
19874   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
19875 Иначе
19876   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
19878 Вызывает _impl_.identifier_value_.SetAllocated(value, GetArena())
19879 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.identifier_value_.IsDefault())
19880   Вызывает _impl_.identifier_value_.Set("", GetArena())
```

<a id="sym-1886856"></a>

## google::protobuf::UninterpretedOption::has_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19886 · function

```
bool google::protobuf::UninterpretedOption::has_positive_int_value() const
```

AST · строки 19886–19889

```
19887 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
19888 Возвращает value
```

<a id="sym-1886857"></a>

## google::protobuf::UninterpretedOption::clear_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19890 · function

```
void google::protobuf::UninterpretedOption::clear_positive_int_value()
```

AST · строки 19890–19894

```
19891 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19892 Записывает в _impl_.positive_int_value_ значение ::uint64_t{0u}
19893 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886858"></a>

## google::protobuf::UninterpretedOption::positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19895 · function

```
::uint64_t google::protobuf::UninterpretedOption::positive_int_value() const
```

Возвращает результат _internal_positive_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19895–19898

```
19897 Возвращает _internal_positive_int_value()
```

<a id="sym-1886859"></a>

## google::protobuf::UninterpretedOption::set_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19899 · function

```
void google::protobuf::UninterpretedOption::set_positive_int_value(::uint64_t value)
```

AST · строки 19899–19903

```
19900 Вызывает _internal_set_positive_int_value(value)
19901 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886860"></a>

## google::protobuf::UninterpretedOption::_internal_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19904 · function

```
::uint64_t google::protobuf::UninterpretedOption::_internal_positive_int_value() const
```

AST · строки 19904–19907

```
19905 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19906 Возвращает _impl_.positive_int_value_
```

<a id="sym-1886861"></a>

## google::protobuf::UninterpretedOption::_internal_set_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19908 · function

```
void google::protobuf::UninterpretedOption::_internal_set_positive_int_value(::uint64_t value)
```

AST · строки 19908–19911

```
19909 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19910 Записывает в _impl_.positive_int_value_ значение value
```

<a id="sym-1886862"></a>

## google::protobuf::UninterpretedOption::has_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19914 · function

```
bool google::protobuf::UninterpretedOption::has_negative_int_value() const
```

AST · строки 19914–19917

```
19915 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
19916 Возвращает value
```

<a id="sym-1886863"></a>

## google::protobuf::UninterpretedOption::clear_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19918 · function

```
void google::protobuf::UninterpretedOption::clear_negative_int_value()
```

AST · строки 19918–19922

```
19919 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19920 Записывает в _impl_.negative_int_value_ значение ::int64_t{0}
19921 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886864"></a>

## google::protobuf::UninterpretedOption::negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19923 · function

```
::int64_t google::protobuf::UninterpretedOption::negative_int_value() const
```

Возвращает результат _internal_negative_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19923–19926

```
19925 Возвращает _internal_negative_int_value()
```

<a id="sym-1886865"></a>

## google::protobuf::UninterpretedOption::set_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19927 · function

```
void google::protobuf::UninterpretedOption::set_negative_int_value(::int64_t value)
```

AST · строки 19927–19931

```
19928 Вызывает _internal_set_negative_int_value(value)
19929 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1886866"></a>

## google::protobuf::UninterpretedOption::_internal_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19932 · function

```
::int64_t google::protobuf::UninterpretedOption::_internal_negative_int_value() const
```

AST · строки 19932–19935

```
19933 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19934 Возвращает _impl_.negative_int_value_
```

<a id="sym-1886867"></a>

## google::protobuf::UninterpretedOption::_internal_set_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19936 · function

```
void google::protobuf::UninterpretedOption::_internal_set_negative_int_value(::int64_t value)
```

AST · строки 19936–19939

```
19937 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19938 Записывает в _impl_.negative_int_value_ значение value
```

<a id="sym-1886868"></a>

## google::protobuf::UninterpretedOption::has_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19942 · function

```
bool google::protobuf::UninterpretedOption::has_double_value() const
```

AST · строки 19942–19945

```
19943 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
19944 Возвращает value
```

<a id="sym-1886869"></a>

## google::protobuf::UninterpretedOption::clear_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19946 · function

```
void google::protobuf::UninterpretedOption::clear_double_value()
```

AST · строки 19946–19950

```
19947 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19948 Записывает в _impl_.double_value_ значение 0
19949 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886870"></a>

## google::protobuf::UninterpretedOption::double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19951 · function

```
double google::protobuf::UninterpretedOption::double_value() const
```

Возвращает результат _internal_double_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19951–19954

```
19953 Возвращает _internal_double_value()
```

<a id="sym-1886871"></a>

## google::protobuf::UninterpretedOption::set_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19955 · function

```
void google::protobuf::UninterpretedOption::set_double_value(double value)
```

AST · строки 19955–19959

```
19956 Вызывает _internal_set_double_value(value)
19957 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1886872"></a>

## google::protobuf::UninterpretedOption::_internal_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19960 · function

```
double google::protobuf::UninterpretedOption::_internal_double_value() const
```

AST · строки 19960–19963

```
19961 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19962 Возвращает _impl_.double_value_
```

<a id="sym-1886873"></a>

## google::protobuf::UninterpretedOption::_internal_set_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19964 · function

```
void google::protobuf::UninterpretedOption::_internal_set_double_value(double value)
```

AST · строки 19964–19967

```
19965 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19966 Записывает в _impl_.double_value_ значение value
```

<a id="sym-1886874"></a>

## google::protobuf::UninterpretedOption::has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19970 · function

```
bool google::protobuf::UninterpretedOption::has_string_value() const
```

AST · строки 19970–19973

```
19971 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
19972 Возвращает value
```

<a id="sym-1886875"></a>

## google::protobuf::UninterpretedOption::clear_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19974 · function

```
void google::protobuf::UninterpretedOption::clear_string_value()
```

AST · строки 19974–19978

```
19975 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19976 Вызывает _impl_.string_value_.ClearToEmpty()
19977 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886876"></a>

## google::protobuf::UninterpretedOption::string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19979 · function

```
const std::string & google::protobuf::UninterpretedOption::string_value() const
```

Возвращает результат _internal_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19979–19983

```
19982 Возвращает _internal_string_value()
```

<a id="sym-1886877"></a>

## google::protobuf::UninterpretedOption::set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19985 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::UninterpretedOption::set_string_value(Arg_ && arg,Args_...args)
```

AST · строки 19985–19990

```
19986 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
19987 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
19988 Вызывает _impl_.string_value_.SetBytes(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886878"></a>

## google::protobuf::UninterpretedOption::mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19991 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::mutable_string_value()
```

Границы Ctags · строки 19991–19996

```
19993 Объявляет — std::string* _s = _internal_mutable_string_value();
19995 Возвращает _s
```

<a id="sym-1886879"></a>

## google::protobuf::UninterpretedOption::_internal_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 19997 · function

```
const std::string & google::protobuf::UninterpretedOption::_internal_string_value() const
```

Границы Ctags · строки 19997–20000

```
19998 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
19999 Возвращает _impl_.string_value_.Get()
```

<a id="sym-1886880"></a>

## google::protobuf::UninterpretedOption::_internal_set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20001 · function

```
void google::protobuf::UninterpretedOption::_internal_set_string_value(const std::string & value)
```

AST · строки 20001–20005

```
20002 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20003 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20004 Вызывает _impl_.string_value_.Set(value, GetArena())
```

<a id="sym-1886881"></a>

## google::protobuf::UninterpretedOption::_internal_mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20006 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::_internal_mutable_string_value()
```

Границы Ctags · строки 20006–20010

```
20007 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20008 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20009 Возвращает _impl_.string_value_.Mutable( GetArena())
```

<a id="sym-1886882"></a>

## google::protobuf::UninterpretedOption::release_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20011 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::UninterpretedOption::release_string_value()
```

Границы Ctags · строки 20011–20023

```
20012 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20014 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
20015   Возвращает nullptr
20017 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20018 Объявляет — auto* released = _impl_.string_value_.Release();
20019 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
20020   Вызывает _impl_.string_value_.Set("", GetArena())
20022 Возвращает released
```

<a id="sym-1886883"></a>

## google::protobuf::UninterpretedOption::set_allocated_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20024 · function

```
void google::protobuf::UninterpretedOption::set_allocated_string_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 20024–20036

```
20025 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20026 Если (value != nullptr)
20027   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20028 Иначе
20029   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20031 Вызывает _impl_.string_value_.SetAllocated(value, GetArena())
20032 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.string_value_.IsDefault())
20033   Вызывает _impl_.string_value_.Set("", GetArena())
```

<a id="sym-1886884"></a>

## google::protobuf::UninterpretedOption::has_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20039 · function

```
bool google::protobuf::UninterpretedOption::has_aggregate_value() const
```

AST · строки 20039–20042

```
20040 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
20041 Возвращает value
```

<a id="sym-1886885"></a>

## google::protobuf::UninterpretedOption::clear_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20043 · function

```
void google::protobuf::UninterpretedOption::clear_aggregate_value()
```

AST · строки 20043–20047

```
20044 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20045 Вызывает _impl_.aggregate_value_.ClearToEmpty()
20046 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886886"></a>

## google::protobuf::UninterpretedOption::aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20048 · function

```
const std::string & google::protobuf::UninterpretedOption::aggregate_value() const
```

Возвращает результат _internal_aggregate_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20048–20052

```
20051 Возвращает _internal_aggregate_value()
```

<a id="sym-1886887"></a>

## google::protobuf::UninterpretedOption::set_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20054 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::UninterpretedOption::set_aggregate_value(Arg_ && arg,Args_...args)
```

AST · строки 20054–20059

```
20055 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20056 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
20057 Вызывает _impl_.aggregate_value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1886888"></a>

## google::protobuf::UninterpretedOption::mutable_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20060 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::mutable_aggregate_value()
```

Границы Ctags · строки 20060–20065

```
20062 Объявляет — std::string* _s = _internal_mutable_aggregate_value();
20064 Возвращает _s
```

<a id="sym-1886889"></a>

## google::protobuf::UninterpretedOption::_internal_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20066 · function

```
const std::string & google::protobuf::UninterpretedOption::_internal_aggregate_value() const
```

Границы Ctags · строки 20066–20069

```
20067 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20068 Возвращает _impl_.aggregate_value_.Get()
```

<a id="sym-1886890"></a>

## google::protobuf::UninterpretedOption::_internal_set_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20070 · function

```
void google::protobuf::UninterpretedOption::_internal_set_aggregate_value(const std::string & value)
```

AST · строки 20070–20074

```
20071 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20072 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
20073 Вызывает _impl_.aggregate_value_.Set(value, GetArena())
```

<a id="sym-1886891"></a>

## google::protobuf::UninterpretedOption::_internal_mutable_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20075 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption::_internal_mutable_aggregate_value()
```

Границы Ctags · строки 20075–20079

```
20076 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20077 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
20078 Возвращает _impl_.aggregate_value_.Mutable( GetArena())
```

<a id="sym-1886892"></a>

## google::protobuf::UninterpretedOption::release_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20080 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::UninterpretedOption::release_aggregate_value()
```

Границы Ctags · строки 20080–20092

```
20081 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20083 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
20084   Возвращает nullptr
20086 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
20087 Объявляет — auto* released = _impl_.aggregate_value_.Release();
20088 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
20089   Вызывает _impl_.aggregate_value_.Set("", GetArena())
20091 Возвращает released
```

<a id="sym-1886893"></a>

## google::protobuf::UninterpretedOption::set_allocated_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20093 · function

```
void google::protobuf::UninterpretedOption::set_allocated_aggregate_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 20093–20105

```
20094 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20095 Если (value != nullptr)
20096   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
20097 Иначе
20098   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
20100 Вызывает _impl_.aggregate_value_.SetAllocated(value, GetArena())
20101 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.aggregate_value_.IsDefault())
20102   Вызывает _impl_.aggregate_value_.Set("", GetArena())
```

<a id="sym-1886894"></a>

## google::protobuf::FeatureSet::has_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20112 · function

```
bool google::protobuf::FeatureSet::has_field_presence() const
```

AST · строки 20112–20115

```
20113 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
20114 Возвращает value
```

<a id="sym-1886895"></a>

## google::protobuf::FeatureSet::clear_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20116 · function

```
void google::protobuf::FeatureSet::clear_field_presence()
```

AST · строки 20116–20120

```
20117 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20118 Записывает в _impl_.field_presence_ значение 0
20119 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886896"></a>

## google::protobuf::FeatureSet::field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20121 · function

```
::google::protobuf::FeatureSet_FieldPresence google::protobuf::FeatureSet::field_presence() const
```

Возвращает результат _internal_field_presence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20121–20124

```
20123 Возвращает _internal_field_presence()
```

<a id="sym-1886897"></a>

## google::protobuf::FeatureSet::set_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20125 · function

```
void google::protobuf::FeatureSet::set_field_presence(::google::protobuf::FeatureSet_FieldPresence value)
```

AST · строки 20125–20129

```
20126 Вызывает _internal_set_field_presence(value)
20127 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1886898"></a>

## google::protobuf::FeatureSet::_internal_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20130 · function

```
::google::protobuf::FeatureSet_FieldPresence google::protobuf::FeatureSet::_internal_field_presence() const
```

AST · строки 20130–20133

```
20131 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20132 Возвращает static_cast<::google::protobuf::FeatureSet_FieldPresence>(_impl_.field_presence_)
```

<a id="sym-1886899"></a>

## google::protobuf::FeatureSet::_internal_set_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20134 · function

```
void google::protobuf::FeatureSet::_internal_set_field_presence(::google::protobuf::FeatureSet_FieldPresence value)
```

AST · строки 20134–20140

```
20135 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20137 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_FieldPresence_internal_data_))
20139 Записывает в _impl_.field_presence_ значение value
```

<a id="sym-1886900"></a>

## google::protobuf::FeatureSet::has_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20143 · function

```
bool google::protobuf::FeatureSet::has_enum_type() const
```

AST · строки 20143–20146

```
20144 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
20145 Возвращает value
```

<a id="sym-1886901"></a>

## google::protobuf::FeatureSet::clear_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20147 · function

```
void google::protobuf::FeatureSet::clear_enum_type()
```

AST · строки 20147–20151

```
20148 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20149 Записывает в _impl_.enum_type_ значение 0
20150 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886902"></a>

## google::protobuf::FeatureSet::enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20152 · function

```
::google::protobuf::FeatureSet_EnumType google::protobuf::FeatureSet::enum_type() const
```

Возвращает результат _internal_enum_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20152–20155

```
20154 Возвращает _internal_enum_type()
```

<a id="sym-1886903"></a>

## google::protobuf::FeatureSet::set_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20156 · function

```
void google::protobuf::FeatureSet::set_enum_type(::google::protobuf::FeatureSet_EnumType value)
```

AST · строки 20156–20160

```
20157 Вызывает _internal_set_enum_type(value)
20158 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886904"></a>

## google::protobuf::FeatureSet::_internal_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20161 · function

```
::google::protobuf::FeatureSet_EnumType google::protobuf::FeatureSet::_internal_enum_type() const
```

AST · строки 20161–20164

```
20162 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20163 Возвращает static_cast<::google::protobuf::FeatureSet_EnumType>(_impl_.enum_type_)
```

<a id="sym-1886905"></a>

## google::protobuf::FeatureSet::_internal_set_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20165 · function

```
void google::protobuf::FeatureSet::_internal_set_enum_type(::google::protobuf::FeatureSet_EnumType value)
```

AST · строки 20165–20171

```
20166 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20168 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_EnumType_internal_data_))
20170 Записывает в _impl_.enum_type_ значение value
```

<a id="sym-1886906"></a>

## google::protobuf::FeatureSet::has_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20174 · function

```
bool google::protobuf::FeatureSet::has_repeated_field_encoding() const
```

AST · строки 20174–20177

```
20175 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
20176 Возвращает value
```

<a id="sym-1886907"></a>

## google::protobuf::FeatureSet::clear_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20178 · function

```
void google::protobuf::FeatureSet::clear_repeated_field_encoding()
```

AST · строки 20178–20182

```
20179 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20180 Записывает в _impl_.repeated_field_encoding_ значение 0
20181 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886908"></a>

## google::protobuf::FeatureSet::repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20183 · function

```
::google::protobuf::FeatureSet_RepeatedFieldEncoding google::protobuf::FeatureSet::repeated_field_encoding() const
```

Возвращает результат _internal_repeated_field_encoding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20183–20186

```
20185 Возвращает _internal_repeated_field_encoding()
```

<a id="sym-1886909"></a>

## google::protobuf::FeatureSet::set_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20187 · function

```
void google::protobuf::FeatureSet::set_repeated_field_encoding(::google::protobuf::FeatureSet_RepeatedFieldEncoding value)
```

AST · строки 20187–20191

```
20188 Вызывает _internal_set_repeated_field_encoding(value)
20189 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886910"></a>

## google::protobuf::FeatureSet::_internal_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20192 · function

```
::google::protobuf::FeatureSet_RepeatedFieldEncoding google::protobuf::FeatureSet::_internal_repeated_field_encoding() const
```

AST · строки 20192–20195

```
20193 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20194 Возвращает static_cast<::google::protobuf::FeatureSet_RepeatedFieldEncoding>(_impl_.repeated_field_encoding_)
```

<a id="sym-1886911"></a>

## google::protobuf::FeatureSet::_internal_set_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20196 · function

```
void google::protobuf::FeatureSet::_internal_set_repeated_field_encoding(::google::protobuf::FeatureSet_RepeatedFieldEncoding value)
```

AST · строки 20196–20202

```
20197 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20199 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_RepeatedFieldEncoding_internal_data_))
20201 Записывает в _impl_.repeated_field_encoding_ значение value
```

<a id="sym-1886912"></a>

## google::protobuf::FeatureSet::has_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20205 · function

```
bool google::protobuf::FeatureSet::has_utf8_validation() const
```

AST · строки 20205–20208

```
20206 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
20207 Возвращает value
```

<a id="sym-1886913"></a>

## google::protobuf::FeatureSet::clear_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20209 · function

```
void google::protobuf::FeatureSet::clear_utf8_validation()
```

AST · строки 20209–20213

```
20210 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20211 Записывает в _impl_.utf8_validation_ значение 0
20212 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1886914"></a>

## google::protobuf::FeatureSet::utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20214 · function

```
::google::protobuf::FeatureSet_Utf8Validation google::protobuf::FeatureSet::utf8_validation() const
```

Возвращает результат _internal_utf8_validation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20214–20217

```
20216 Возвращает _internal_utf8_validation()
```

<a id="sym-1886915"></a>

## google::protobuf::FeatureSet::set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20218 · function

```
void google::protobuf::FeatureSet::set_utf8_validation(::google::protobuf::FeatureSet_Utf8Validation value)
```

AST · строки 20218–20222

```
20219 Вызывает _internal_set_utf8_validation(value)
20220 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1886916"></a>

## google::protobuf::FeatureSet::_internal_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20223 · function

```
::google::protobuf::FeatureSet_Utf8Validation google::protobuf::FeatureSet::_internal_utf8_validation() const
```

AST · строки 20223–20226

```
20224 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20225 Возвращает static_cast<::google::protobuf::FeatureSet_Utf8Validation>(_impl_.utf8_validation_)
```

<a id="sym-1886917"></a>

## google::protobuf::FeatureSet::_internal_set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20227 · function

```
void google::protobuf::FeatureSet::_internal_set_utf8_validation(::google::protobuf::FeatureSet_Utf8Validation value)
```

AST · строки 20227–20233

```
20228 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20230 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_Utf8Validation_internal_data_))
20232 Записывает в _impl_.utf8_validation_ значение value
```

<a id="sym-1886918"></a>

## google::protobuf::FeatureSet::has_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20236 · function

```
bool google::protobuf::FeatureSet::has_message_encoding() const
```

AST · строки 20236–20239

```
20237 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000010u) != 0;
20238 Возвращает value
```

<a id="sym-1886919"></a>

## google::protobuf::FeatureSet::clear_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20240 · function

```
void google::protobuf::FeatureSet::clear_message_encoding()
```

AST · строки 20240–20244

```
20241 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20242 Записывает в _impl_.message_encoding_ значение 0
20243 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1886920"></a>

## google::protobuf::FeatureSet::message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20245 · function

```
::google::protobuf::FeatureSet_MessageEncoding google::protobuf::FeatureSet::message_encoding() const
```

Возвращает результат _internal_message_encoding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20245–20248

```
20247 Возвращает _internal_message_encoding()
```

<a id="sym-1886921"></a>

## google::protobuf::FeatureSet::set_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20249 · function

```
void google::protobuf::FeatureSet::set_message_encoding(::google::protobuf::FeatureSet_MessageEncoding value)
```

AST · строки 20249–20253

```
20250 Вызывает _internal_set_message_encoding(value)
20251 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1886922"></a>

## google::protobuf::FeatureSet::_internal_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20254 · function

```
::google::protobuf::FeatureSet_MessageEncoding google::protobuf::FeatureSet::_internal_message_encoding() const
```

AST · строки 20254–20257

```
20255 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20256 Возвращает static_cast<::google::protobuf::FeatureSet_MessageEncoding>(_impl_.message_encoding_)
```

<a id="sym-1886923"></a>

## google::protobuf::FeatureSet::_internal_set_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20258 · function

```
void google::protobuf::FeatureSet::_internal_set_message_encoding(::google::protobuf::FeatureSet_MessageEncoding value)
```

AST · строки 20258–20264

```
20259 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20261 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_MessageEncoding_internal_data_))
20263 Записывает в _impl_.message_encoding_ значение value
```

<a id="sym-1886924"></a>

## google::protobuf::FeatureSet::has_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20267 · function

```
bool google::protobuf::FeatureSet::has_json_format() const
```

AST · строки 20267–20270

```
20268 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000020u) != 0;
20269 Возвращает value
```

<a id="sym-1886925"></a>

## google::protobuf::FeatureSet::clear_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20271 · function

```
void google::protobuf::FeatureSet::clear_json_format()
```

AST · строки 20271–20275

```
20272 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20273 Записывает в _impl_.json_format_ значение 0
20274 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1886926"></a>

## google::protobuf::FeatureSet::json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20276 · function

```
::google::protobuf::FeatureSet_JsonFormat google::protobuf::FeatureSet::json_format() const
```

Возвращает результат _internal_json_format без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20276–20279

```
20278 Возвращает _internal_json_format()
```

<a id="sym-1886927"></a>

## google::protobuf::FeatureSet::set_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20280 · function

```
void google::protobuf::FeatureSet::set_json_format(::google::protobuf::FeatureSet_JsonFormat value)
```

AST · строки 20280–20284

```
20281 Вызывает _internal_set_json_format(value)
20282 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1886928"></a>

## google::protobuf::FeatureSet::_internal_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20285 · function

```
::google::protobuf::FeatureSet_JsonFormat google::protobuf::FeatureSet::_internal_json_format() const
```

AST · строки 20285–20288

```
20286 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20287 Возвращает static_cast<::google::protobuf::FeatureSet_JsonFormat>(_impl_.json_format_)
```

<a id="sym-1886929"></a>

## google::protobuf::FeatureSet::_internal_set_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20289 · function

```
void google::protobuf::FeatureSet::_internal_set_json_format(::google::protobuf::FeatureSet_JsonFormat value)
```

AST · строки 20289–20295

```
20290 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20292 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_JsonFormat_internal_data_))
20294 Записывает в _impl_.json_format_ значение value
```

<a id="sym-1886930"></a>

## google::protobuf::FeatureSet::has_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20298 · function

```
bool google::protobuf::FeatureSet::has_enforce_naming_style() const
```

AST · строки 20298–20301

```
20299 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000040u) != 0;
20300 Возвращает value
```

<a id="sym-1886931"></a>

## google::protobuf::FeatureSet::clear_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20302 · function

```
void google::protobuf::FeatureSet::clear_enforce_naming_style()
```

AST · строки 20302–20306

```
20303 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20304 Записывает в _impl_.enforce_naming_style_ значение 0
20305 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-1886932"></a>

## google::protobuf::FeatureSet::enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20307 · function

```
::google::protobuf::FeatureSet_EnforceNamingStyle google::protobuf::FeatureSet::enforce_naming_style() const
```

Возвращает результат _internal_enforce_naming_style без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20307–20310

```
20309 Возвращает _internal_enforce_naming_style()
```

<a id="sym-1886933"></a>

## google::protobuf::FeatureSet::set_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20311 · function

```
void google::protobuf::FeatureSet::set_enforce_naming_style(::google::protobuf::FeatureSet_EnforceNamingStyle value)
```

AST · строки 20311–20315

```
20312 Вызывает _internal_set_enforce_naming_style(value)
20313 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000040u
```

<a id="sym-1886934"></a>

## google::protobuf::FeatureSet::_internal_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20316 · function

```
::google::protobuf::FeatureSet_EnforceNamingStyle google::protobuf::FeatureSet::_internal_enforce_naming_style() const
```

AST · строки 20316–20319

```
20317 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20318 Возвращает static_cast<::google::protobuf::FeatureSet_EnforceNamingStyle>(_impl_.enforce_naming_style_)
```

<a id="sym-1886935"></a>

## google::protobuf::FeatureSet::_internal_set_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20320 · function

```
void google::protobuf::FeatureSet::_internal_set_enforce_naming_style(::google::protobuf::FeatureSet_EnforceNamingStyle value)
```

AST · строки 20320–20326

```
20321 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20323 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::FeatureSet_EnforceNamingStyle_internal_data_))
20325 Записывает в _impl_.enforce_naming_style_ значение value
```

<a id="sym-1886936"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20333 · function

```
bool google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_edition() const
```

AST · строки 20333–20336

```
20334 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
20335 Возвращает value
```

<a id="sym-1886937"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20337 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_edition()
```

AST · строки 20337–20341

```
20338 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20339 Записывает в _impl_.edition_ значение 0
20340 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1886938"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20342 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::edition() const
```

Возвращает результат _internal_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20342–20345

```
20344 Возвращает _internal_edition()
```

<a id="sym-1886939"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20346 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_edition(::google::protobuf::Edition value)
```

AST · строки 20346–20350

```
20347 Вызывает _internal_set_edition(value)
20348 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1886940"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20351 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_edition() const
```

AST · строки 20351–20354

```
20352 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20353 Возвращает static_cast<::google::protobuf::Edition>(_impl_.edition_)
```

<a id="sym-1886941"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20355 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_set_edition(::google::protobuf::Edition value)
```

AST · строки 20355–20361

```
20356 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20358 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
20360 Записывает в _impl_.edition_ значение value
```

<a id="sym-1886942"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20364 · function

```
bool google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_overridable_features() const
```

AST · строки 20364–20368

```
20365 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
20366 Вызывает PROTOBUF_ASSUME(!value || _impl_.overridable_features_ != nullptr)
20367 Возвращает value
```

<a id="sym-1886943"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20369 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_overridable_features()
```

AST · строки 20369–20373

```
20370 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20371 Если (_impl_.overridable_features_ != nullptr)
20371   Вызывает _impl_.overridable_features_->Clear()
20372 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886944"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20374 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_overridable_features() const
```

Границы Ctags · строки 20374–20378

```
20375 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20376 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.overridable_features_;
20377 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886945"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20379 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::overridable_features() const
```

Возвращает результат _internal_overridable_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20379–20382

```
20381 Возвращает _internal_overridable_features()
```

<a id="sym-1886946"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_set_allocated_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20383 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_set_allocated_overridable_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 20383–20396

```
20385 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20386 Если (GetArena() == nullptr)
20387   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.overridable_features_)
20389 Записывает в _impl_.overridable_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
20390 Если (value != nullptr)
20391   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20392 Иначе
20393   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886947"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::release_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20397 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::release_overridable_features()
```

Границы Ctags · строки 20397–20415

```
20398 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20400 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
20401 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.overridable_features_;
20402 Записывает в _impl_.overridable_features_ значение nullptr
20403 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
20404   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
20405   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
20406   Если (GetArena() == nullptr)
20407     Операция — delete old
20409 Иначе
20410   Если (GetArena() != nullptr)
20411     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
20414 Возвращает released
```

<a id="sym-1886948"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_release_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20416 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_release_overridable_features()
```

Границы Ctags · строки 20416–20424

```
20417 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20420 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
20421 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.overridable_features_;
20422 Записывает в _impl_.overridable_features_ значение nullptr
20423 Возвращает temp
```

<a id="sym-1886949"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_mutable_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20425 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_mutable_overridable_features()
```

Границы Ctags · строки 20425–20432

```
20426 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20427 Если (_impl_.overridable_features_ == nullptr)
20428   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
20429   Записывает в _impl_.overridable_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
20431 Возвращает _impl_.overridable_features_
```

<a id="sym-1886950"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::mutable_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20433 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::mutable_overridable_features()
```

Границы Ctags · строки 20433–20439

```
20435 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20436 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_overridable_features();
20438 Возвращает _msg
```

<a id="sym-1886951"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_allocated_overridable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20440 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_allocated_overridable_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 20440–20459

```
20441 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
20442 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20443 Если (message_arena == nullptr)
20444   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.overridable_features_)
20447 Если (value != nullptr)
20448   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
20449   Если (message_arena != submessage_arena)
20450     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
20452   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20453 Иначе
20454   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
20457 Записывает в _impl_.overridable_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886952"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20462 · function

```
bool google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::has_fixed_features() const
```

AST · строки 20462–20466

```
20463 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
20464 Вызывает PROTOBUF_ASSUME(!value || _impl_.fixed_features_ != nullptr)
20465 Возвращает value
```

<a id="sym-1886953"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20467 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::clear_fixed_features()
```

AST · строки 20467–20471

```
20468 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20469 Если (_impl_.fixed_features_ != nullptr)
20469   Вызывает _impl_.fixed_features_->Clear()
20470 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886954"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20472 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_fixed_features() const
```

Границы Ctags · строки 20472–20476

```
20473 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20474 Объявляет — const ::google::protobuf::FeatureSet* p = _impl_.fixed_features_;
20475 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::FeatureSet&>(::google::protobuf::_FeatureSet_default_instance_)
```

<a id="sym-1886955"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20477 · function

```
const::google::protobuf::FeatureSet & google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::fixed_features() const
```

Возвращает результат _internal_fixed_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20477–20480

```
20479 Возвращает _internal_fixed_features()
```

<a id="sym-1886956"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_set_allocated_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20481 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_set_allocated_fixed_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 20481–20494

```
20483 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20484 Если (GetArena() == nullptr)
20485   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.fixed_features_)
20487 Записывает в _impl_.fixed_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
20488 Если (value != nullptr)
20489   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20490 Иначе
20491   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886957"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::release_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20495 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::release_fixed_features()
```

Границы Ctags · строки 20495–20513

```
20496 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20498 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20499 Объявляет — ::google::protobuf::FeatureSet* released = _impl_.fixed_features_;
20500 Записывает в _impl_.fixed_features_ значение nullptr
20501 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
20502   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
20503   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
20504   Если (GetArena() == nullptr)
20505     Операция — delete old
20507 Иначе
20508   Если (GetArena() != nullptr)
20509     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
20512 Возвращает released
```

<a id="sym-1886958"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_release_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20514 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NULLABLE google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::unsafe_arena_release_fixed_features()
```

Границы Ctags · строки 20514–20522

```
20515 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20518 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20519 Объявляет — ::google::protobuf::FeatureSet* temp = _impl_.fixed_features_;
20520 Записывает в _impl_.fixed_features_ значение nullptr
20521 Возвращает temp
```

<a id="sym-1886959"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_mutable_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20523 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::_internal_mutable_fixed_features()
```

Границы Ctags · строки 20523–20530

```
20524 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20525 Если (_impl_.fixed_features_ == nullptr)
20526   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::FeatureSet>(GetArena());
20527   Записывает в _impl_.fixed_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(p)
20529 Возвращает _impl_.fixed_features_
```

<a id="sym-1886960"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::mutable_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20531 · function

```
::google::protobuf::FeatureSet * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::mutable_fixed_features()
```

Границы Ctags · строки 20531–20537

```
20533 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20534 Объявляет — ::google::protobuf::FeatureSet* _msg = _internal_mutable_fixed_features();
20536 Возвращает _msg
```

<a id="sym-1886961"></a>

## google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_allocated_fixed_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20538 · function

```
void google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault::set_allocated_fixed_features(::google::protobuf::FeatureSet * PROTOBUF_NULLABLE value)
```

AST · строки 20538–20557

```
20539 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
20540 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20541 Если (message_arena == nullptr)
20542   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.fixed_features_)
20545 Если (value != nullptr)
20546   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
20547   Если (message_arena != submessage_arena)
20548     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
20550   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20551 Иначе
20552   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20555 Записывает в _impl_.fixed_features_ значение reinterpret_cast<::google::protobuf::FeatureSet*>(value)
```

<a id="sym-1886962"></a>

## google::protobuf::FeatureSetDefaults::_internal_defaults_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20564 · function

```
int google::protobuf::FeatureSetDefaults::_internal_defaults_size() const
```

AST · строки 20564–20566

```
20565 Возвращает _internal_defaults().size()
```

<a id="sym-1886963"></a>

## google::protobuf::FeatureSetDefaults::defaults_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20567 · function

```
int google::protobuf::FeatureSetDefaults::defaults_size() const
```

Возвращает результат _internal_defaults_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20567–20569

```
20568 Возвращает _internal_defaults_size()
```

<a id="sym-1886964"></a>

## google::protobuf::FeatureSetDefaults::clear_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20570 · function

```
void google::protobuf::FeatureSetDefaults::clear_defaults()
```

AST · строки 20570–20573

```
20571 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20572 Вызывает _impl_.defaults_.Clear()
```

<a id="sym-1886965"></a>

## google::protobuf::FeatureSetDefaults::mutable_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20574 · function

```
::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults::mutable_defaults(int index)
```

Границы Ctags · строки 20574–20578

```
20577 Возвращает _internal_mutable_defaults()->Mutable(index)
```

<a id="sym-1886966"></a>

## google::protobuf::FeatureSetDefaults::mutable_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20579 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault> * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults::mutable_defaults()
```

Границы Ctags · строки 20579–20584

```
20582 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20583 Возвращает _internal_mutable_defaults()
```

<a id="sym-1886967"></a>

## google::protobuf::FeatureSetDefaults::defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20585 · function

```
const::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault & google::protobuf::FeatureSetDefaults::defaults(int index) const
```

Границы Ctags · строки 20585–20589

```
20588 Возвращает _internal_defaults().Get(index)
```

<a id="sym-1886968"></a>

## google::protobuf::FeatureSetDefaults::add_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20590 · function

```
::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults::add_defaults()
```

Границы Ctags · строки 20590–20596

```
20592 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20593 Объявляет — ::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault* _add = _internal_mutable_defaults()->Add();
20595 Возвращает _add
```

<a id="sym-1886969"></a>

## google::protobuf::FeatureSetDefaults::defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20597 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault> & google::protobuf::FeatureSetDefaults::defaults() const
```

Возвращает результат _internal_defaults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20597–20601

```
20600 Возвращает _internal_defaults()
```

<a id="sym-1886970"></a>

## google::protobuf::FeatureSetDefaults::_internal_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20603 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault> & google::protobuf::FeatureSetDefaults::_internal_defaults() const
```

AST · строки 20603–20606

```
20604 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20605 Возвращает _impl_.defaults_
```

<a id="sym-1886971"></a>

## google::protobuf::FeatureSetDefaults::_internal_mutable_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20608 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FeatureSetDefaults_FeatureSetEditionDefault> * PROTOBUF_NONNULL google::protobuf::FeatureSetDefaults::_internal_mutable_defaults()
```

AST · строки 20608–20611

```
20609 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20610 Возвращает &_impl_.defaults_
```

<a id="sym-1886972"></a>

## google::protobuf::FeatureSetDefaults::has_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20614 · function

```
bool google::protobuf::FeatureSetDefaults::has_minimum_edition() const
```

AST · строки 20614–20617

```
20615 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
20616 Возвращает value
```

<a id="sym-1886973"></a>

## google::protobuf::FeatureSetDefaults::clear_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20618 · function

```
void google::protobuf::FeatureSetDefaults::clear_minimum_edition()
```

AST · строки 20618–20622

```
20619 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20620 Записывает в _impl_.minimum_edition_ значение 0
20621 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1886974"></a>

## google::protobuf::FeatureSetDefaults::minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20623 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults::minimum_edition() const
```

Возвращает результат _internal_minimum_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20623–20626

```
20625 Возвращает _internal_minimum_edition()
```

<a id="sym-1886975"></a>

## google::protobuf::FeatureSetDefaults::set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20627 · function

```
void google::protobuf::FeatureSetDefaults::set_minimum_edition(::google::protobuf::Edition value)
```

AST · строки 20627–20631

```
20628 Вызывает _internal_set_minimum_edition(value)
20629 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1886976"></a>

## google::protobuf::FeatureSetDefaults::_internal_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20632 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults::_internal_minimum_edition() const
```

AST · строки 20632–20635

```
20633 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20634 Возвращает static_cast<::google::protobuf::Edition>(_impl_.minimum_edition_)
```

<a id="sym-1886977"></a>

## google::protobuf::FeatureSetDefaults::_internal_set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20636 · function

```
void google::protobuf::FeatureSetDefaults::_internal_set_minimum_edition(::google::protobuf::Edition value)
```

AST · строки 20636–20642

```
20637 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20639 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
20641 Записывает в _impl_.minimum_edition_ значение value
```

<a id="sym-1886978"></a>

## google::protobuf::FeatureSetDefaults::has_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20645 · function

```
bool google::protobuf::FeatureSetDefaults::has_maximum_edition() const
```

AST · строки 20645–20648

```
20646 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
20647 Возвращает value
```

<a id="sym-1886979"></a>

## google::protobuf::FeatureSetDefaults::clear_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20649 · function

```
void google::protobuf::FeatureSetDefaults::clear_maximum_edition()
```

AST · строки 20649–20653

```
20650 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20651 Записывает в _impl_.maximum_edition_ значение 0
20652 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1886980"></a>

## google::protobuf::FeatureSetDefaults::maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20654 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults::maximum_edition() const
```

Возвращает результат _internal_maximum_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20654–20657

```
20656 Возвращает _internal_maximum_edition()
```

<a id="sym-1886981"></a>

## google::protobuf::FeatureSetDefaults::set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20658 · function

```
void google::protobuf::FeatureSetDefaults::set_maximum_edition(::google::protobuf::Edition value)
```

AST · строки 20658–20662

```
20659 Вызывает _internal_set_maximum_edition(value)
20660 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1886982"></a>

## google::protobuf::FeatureSetDefaults::_internal_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20663 · function

```
::google::protobuf::Edition google::protobuf::FeatureSetDefaults::_internal_maximum_edition() const
```

AST · строки 20663–20666

```
20664 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20665 Возвращает static_cast<::google::protobuf::Edition>(_impl_.maximum_edition_)
```

<a id="sym-1886983"></a>

## google::protobuf::FeatureSetDefaults::_internal_set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20667 · function

```
void google::protobuf::FeatureSetDefaults::_internal_set_maximum_edition(::google::protobuf::Edition value)
```

AST · строки 20667–20673

```
20668 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20670 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::Edition_internal_data_))
20672 Записывает в _impl_.maximum_edition_ значение value
```

<a id="sym-1886984"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20680 · function

```
int google::protobuf::SourceCodeInfo_Location::_internal_path_size() const
```

AST · строки 20680–20682

```
20681 Возвращает _internal_path().size()
```

<a id="sym-1886985"></a>

## google::protobuf::SourceCodeInfo_Location::path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20683 · function

```
int google::protobuf::SourceCodeInfo_Location::path_size() const
```

Возвращает результат _internal_path_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20683–20685

```
20684 Возвращает _internal_path_size()
```

<a id="sym-1886986"></a>

## google::protobuf::SourceCodeInfo_Location::clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20686 · function

```
void google::protobuf::SourceCodeInfo_Location::clear_path()
```

AST · строки 20686–20689

```
20687 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20688 Вызывает _impl_.path_.Clear()
```

<a id="sym-1886987"></a>

## google::protobuf::SourceCodeInfo_Location::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20690 · function

```
::int32_t google::protobuf::SourceCodeInfo_Location::path(int index) const
```

AST · строки 20690–20693

```
20692 Возвращает _internal_path().Get(index)
```

<a id="sym-1886988"></a>

## google::protobuf::SourceCodeInfo_Location::set_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20694 · function

```
void google::protobuf::SourceCodeInfo_Location::set_path(int index,::int32_t value)
```

AST · строки 20694–20697

```
20695 Вызывает _internal_mutable_path()->Set(index, value)
```

<a id="sym-1886989"></a>

## google::protobuf::SourceCodeInfo_Location::add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20698 · function

```
void google::protobuf::SourceCodeInfo_Location::add_path(::int32_t value)
```

AST · строки 20698–20702

```
20699 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20700 Вызывает _internal_mutable_path()->Add(value)
```

<a id="sym-1886990"></a>

## google::protobuf::SourceCodeInfo_Location::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20703 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::path() const
```

Возвращает результат _internal_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20703–20707

```
20706 Возвращает _internal_path()
```

<a id="sym-1886991"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20708 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_path()
```

Границы Ctags · строки 20708–20713

```
20711 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20712 Возвращает _internal_mutable_path()
```

<a id="sym-1886992"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20715 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::_internal_path() const
```

AST · строки 20715–20718

```
20716 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20717 Возвращает _impl_.path_
```

<a id="sym-1886993"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20720 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_path()
```

AST · строки 20720–20723

```
20721 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20722 Возвращает &_impl_.path_
```

<a id="sym-1886994"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_span_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20726 · function

```
int google::protobuf::SourceCodeInfo_Location::_internal_span_size() const
```

AST · строки 20726–20728

```
20727 Возвращает _internal_span().size()
```

<a id="sym-1886995"></a>

## google::protobuf::SourceCodeInfo_Location::span_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20729 · function

```
int google::protobuf::SourceCodeInfo_Location::span_size() const
```

Возвращает результат _internal_span_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20729–20731

```
20730 Возвращает _internal_span_size()
```

<a id="sym-1886996"></a>

## google::protobuf::SourceCodeInfo_Location::clear_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20732 · function

```
void google::protobuf::SourceCodeInfo_Location::clear_span()
```

AST · строки 20732–20735

```
20733 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20734 Вызывает _impl_.span_.Clear()
```

<a id="sym-1886997"></a>

## google::protobuf::SourceCodeInfo_Location::span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20736 · function

```
::int32_t google::protobuf::SourceCodeInfo_Location::span(int index) const
```

AST · строки 20736–20739

```
20738 Возвращает _internal_span().Get(index)
```

<a id="sym-1886998"></a>

## google::protobuf::SourceCodeInfo_Location::set_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20740 · function

```
void google::protobuf::SourceCodeInfo_Location::set_span(int index,::int32_t value)
```

AST · строки 20740–20743

```
20741 Вызывает _internal_mutable_span()->Set(index, value)
```

<a id="sym-1886999"></a>

## google::protobuf::SourceCodeInfo_Location::add_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20744 · function

```
void google::protobuf::SourceCodeInfo_Location::add_span(::int32_t value)
```

AST · строки 20744–20748

```
20745 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20746 Вызывает _internal_mutable_span()->Add(value)
```

<a id="sym-1887000"></a>

## google::protobuf::SourceCodeInfo_Location::span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20749 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::span() const
```

Возвращает результат _internal_span без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20749–20753

```
20752 Возвращает _internal_span()
```

