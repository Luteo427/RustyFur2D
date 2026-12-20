# Записи 297001–298000

[По модулям](README.md) · [Предыдущий том](symbols-0297.md) · [Следующий том](symbols-0299.md)

<a id="sym-297001"></a>

## google::protobuf::internal::TcParser::FastMS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 370 · prototype

```
const char * google::protobuf::internal::TcParser::FastMS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297002"></a>

## google::protobuf::internal::TcParser::FastMR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 371 · prototype

```
const char * google::protobuf::internal::TcParser::FastMR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297003"></a>

## google::protobuf::internal::TcParser::FastMR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 372 · prototype

```
const char * google::protobuf::internal::TcParser::FastMR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297004"></a>

## google::protobuf::internal::TcParser::FastGS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 373 · prototype

```
const char * google::protobuf::internal::TcParser::FastGS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297005"></a>

## google::protobuf::internal::TcParser::FastGS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 374 · prototype

```
const char * google::protobuf::internal::TcParser::FastGS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297006"></a>

## google::protobuf::internal::TcParser::FastGR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 375 · prototype

```
const char * google::protobuf::internal::TcParser::FastGR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297007"></a>

## google::protobuf::internal::TcParser::FastGR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 376 · prototype

```
const char * google::protobuf::internal::TcParser::FastGR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297008"></a>

## google::protobuf::internal::TcParser::RefAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 379 · function

```
T & google::protobuf::internal::TcParser::RefAt(void * x,size_t offset)
```

Границы Ctags · строки 379–388

```
380 Объявляет — T* target = reinterpret_cast<T*>(static_cast<char*>(x) + offset);
381 Ветка препроцессора — #ifndef NDEBUG
382   Если (PROTOBUF_PREDICT_FALSE( reinterpret_cast<uintptr_t>(target) % alignof(T) != 0))
384     Вызывает AlignFail<alignof(T)>(reinterpret_cast<uintptr_t>(target))
387 Возвращает *target
```

<a id="sym-297009"></a>

## google::protobuf::internal::TcParser::RefAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 391 · function

```
const T & google::protobuf::internal::TcParser::RefAt(const void * x,size_t offset)
```

Границы Ctags · строки 391–401

```
392 Объявляет — const T* target = reinterpret_cast<const T*>(static_cast<const char*>(x) + offset);
394 Ветка препроцессора — #ifndef NDEBUG
395   Если (PROTOBUF_PREDICT_FALSE( reinterpret_cast<uintptr_t>(target) % alignof(T) != 0))
397     Вызывает AlignFail<alignof(T)>(reinterpret_cast<uintptr_t>(target))
400 Возвращает *target
```

<a id="sym-297010"></a>

## google::protobuf::internal::TcParser::MiniParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 412 · prototype

```
const char * google::protobuf::internal::TcParser::MiniParse(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Mini parsing:

This function parses a field from incoming data based on metadata stored in
the message definition. If the field is not defined in the message, it is
stored in either the ExtensionSet (if applicable) or the UnknownFieldSet.

NOTE: Currently, this function only calls the table-level fallback
function, so it should only be called as the fallback from fast table
parsing.
```

<a id="sym-297011"></a>

## google::protobuf::internal::TcParser::SingularParseMessageAuxImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 418 · prototype

```
const char * google::protobuf::internal::TcParser::SingularParseMessageAuxImpl(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297012"></a>

## google::protobuf::internal::TcParser::RepeatedParseMessageAuxImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 420 · prototype

```
const char * google::protobuf::internal::TcParser::RepeatedParseMessageAuxImpl(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297013"></a>

## google::protobuf::internal::TcParser::SyncHasbits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 422 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TcParser::SyncHasbits(MessageLite * msg,uint64_t hasbits,const TcParseTableBase * table)
```

AST · строки 422–430

```
424 Объявляет — const uint32_t has_bits_offset = table->has_bits_offset;
425 Если (has_bits_offset)
428   Записывает в RefAt<uint32_t>(msg, has_bits_offset) значение static_cast<uint32_t>(hasbits)
```

<a id="sym-297014"></a>

## google::protobuf::internal::TcParser::TagDispatch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 432 · prototype

```
const char * google::protobuf::internal::TcParser::TagDispatch(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297015"></a>

## google::protobuf::internal::TcParser::ToTagDispatch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 433 · prototype

```
const char * google::protobuf::internal::TcParser::ToTagDispatch(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297016"></a>

## google::protobuf::internal::TcParser::ToParseLoop

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 434 · prototype

```
const char * google::protobuf::internal::TcParser::ToParseLoop(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297017"></a>

## google::protobuf::internal::TcParser::Error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 435 · prototype

```
const char * google::protobuf::internal::TcParser::Error(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297018"></a>

## google::protobuf::internal::TcParser::FastUnknownEnumFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 437 · prototype

```
const char * google::protobuf::internal::TcParser::FastUnknownEnumFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297019"></a>

## google::protobuf::internal::TcParser::GenericFallbackImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 442 · function

```
const char * google::protobuf::internal::TcParser::GenericFallbackImpl(PROTOBUF_TC_PARAM_DECL)
```

AST · строки 442–465

```
443 Операция — #define CHK_(x) \ if (PROTOBUF_PREDICT_FALSE(!(x))) return nullptr /* NOLINT */
446 Вызывает SyncHasbits(msg, hasbits, table)
447 Вызывает CHK_(ptr)
448 Объявляет — uint32_t tag = data.tag();
449 Если ((tag & 7) == WireFormatLite::WIRETYPE_END_GROUP || tag == 0)
450   Вызывает ctx->SetLastTag(tag)
451   Возвращает ptr
453 Объявляет — uint32_t num = tag >> 3;
454 Если (table->extension_range_low <= num && num <= table->extension_range_high)
456   Возвращает RefAt<ExtensionSet>(msg, table->extension_offset) .ParseField(tag, ptr, static_cast<const MessageBaseT*>(table->default_instance), &msg->_internal_metadata_, ctx)
461 Возвращает UnknownFieldParse( tag, msg->_internal_metadata_.mutable_unknown_fields<UnknownFieldsT>(), ptr, ctx)
464 Операция — #undef CHK_
```

<a id="sym-297020"></a>

## google::protobuf::internal::TcParser::SingularFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 472 · prototype

```
const char * google::protobuf::internal::TcParser::SingularFixed(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast fixed field parsing functions:
```

<a id="sym-297021"></a>

## google::protobuf::internal::TcParser::RepeatedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 474 · prototype

```
const char * google::protobuf::internal::TcParser::RepeatedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297022"></a>

## google::protobuf::internal::TcParser::PackedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 476 · prototype

```
const char * google::protobuf::internal::TcParser::PackedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297023"></a>

## google::protobuf::internal::TcParser::SingularVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 480 · prototype

```
const char * google::protobuf::internal::TcParser::SingularVarint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast varint field parsing functions:
```

<a id="sym-297024"></a>

## google::protobuf::internal::TcParser::RepeatedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 482 · prototype

```
const char * google::protobuf::internal::TcParser::RepeatedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297025"></a>

## google::protobuf::internal::TcParser::PackedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 484 · prototype

```
const char * google::protobuf::internal::TcParser::PackedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297026"></a>

## google::protobuf::internal::TcParser::SingularVarBigint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 488 · prototype

```
const char * google::protobuf::internal::TcParser::SingularVarBigint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Helper for ints > 127:
```

<a id="sym-297027"></a>

## google::protobuf::internal::TcParser::SingularEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 492 · prototype

```
const char * google::protobuf::internal::TcParser::SingularEnum(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast enum field parsing functions:
```

<a id="sym-297028"></a>

## google::protobuf::internal::TcParser::RepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 494 · prototype

```
const char * google::protobuf::internal::TcParser::RepeatedEnum(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297029"></a>

## google::protobuf::internal::TcParser::SingularString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 499 · prototype

```
const char * google::protobuf::internal::TcParser::SingularString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297030"></a>

## google::protobuf::internal::TcParser::RepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 501 · prototype

```
const char * google::protobuf::internal::TcParser::RepeatedString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297031"></a>

## google::protobuf::internal::TcParser::FindFieldEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 504 · prototype

```
const TcParseTableBase::FieldEntry * google::protobuf::internal::TcParser::FindFieldEntry(const TcParseTableBase * table,uint32_t field_num)
```

Комментарий исходника

```
Mini field lookup:
```

<a id="sym-297032"></a>

## google::protobuf::internal::TcParser::MessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 506 · prototype

```
StringPiece google::protobuf::internal::TcParser::MessageName(const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-297033"></a>

## google::protobuf::internal::TcParser::FieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 507 · prototype

```
StringPiece google::protobuf::internal::TcParser::FieldName(const TcParseTableBase * table,const TcParseTableBase::FieldEntry *)
```

Реализация для этой записи пока не установлена.

<a id="sym-297034"></a>

## google::protobuf::internal::TcParser::ChangeOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 509 · prototype

```
bool google::protobuf::internal::TcParser::ChangeOneof(const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,uint32_t field_num,ParseContext * ctx,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-297035"></a>

## google::protobuf::internal::TcParser::ReportFastUtf8Error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 515 · prototype

```
void google::protobuf::internal::TcParser::ReportFastUtf8Error(uint32_t decoded_tag,const TcParseTableBase * table)
```

Комментарий исходника

```
UTF-8 validation:
```

<a id="sym-297036"></a>

## google::protobuf::internal::TcParser::MpVerifyUtf8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 517 · prototype

```
bool google::protobuf::internal::TcParser::MpVerifyUtf8(StringPiece wire_bytes,const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,uint16_t xform_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-297037"></a>

## google::protobuf::internal::TcParser::MpVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 527 · prototype

```
const char * google::protobuf::internal::TcParser::MpVarint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Mini parsing:
```

<a id="sym-297038"></a>

## google::protobuf::internal::TcParser::MpRepeatedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 528 · prototype

```
const char * google::protobuf::internal::TcParser::MpRepeatedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297039"></a>

## google::protobuf::internal::TcParser::MpPackedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 529 · prototype

```
const char * google::protobuf::internal::TcParser::MpPackedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297040"></a>

## google::protobuf::internal::TcParser::MpFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 530 · prototype

```
const char * google::protobuf::internal::TcParser::MpFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297041"></a>

## google::protobuf::internal::TcParser::MpRepeatedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 531 · prototype

```
const char * google::protobuf::internal::TcParser::MpRepeatedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297042"></a>

## google::protobuf::internal::TcParser::MpPackedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 532 · prototype

```
const char * google::protobuf::internal::TcParser::MpPackedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297043"></a>

## google::protobuf::internal::TcParser::MpString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 533 · prototype

```
const char * google::protobuf::internal::TcParser::MpString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297044"></a>

## google::protobuf::internal::TcParser::MpRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 534 · prototype

```
const char * google::protobuf::internal::TcParser::MpRepeatedString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297045"></a>

## google::protobuf::internal::TcParser::MpMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 535 · prototype

```
const char * google::protobuf::internal::TcParser::MpMessage(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297046"></a>

## google::protobuf::internal::TcParser::MpRepeatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 536 · prototype

```
const char * google::protobuf::internal::TcParser::MpRepeatedMessage(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297047"></a>

## google::protobuf::internal::TcParser::MpMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 537 · prototype

```
const char * google::protobuf::internal::TcParser::MpMap(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297048"></a>

## google::protobuf::internal::DownCast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 80 · function

```
To google::protobuf::internal::DownCast(From * f)
```

AST · строки 80–82

```
81 Возвращает PROTOBUF_NAMESPACE_ID::internal::down_cast<To>(f)
```

<a id="sym-297049"></a>

## google::protobuf::internal::DownCast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 84 · function

```
To google::protobuf::internal::DownCast(From & f)
```

AST · строки 84–86

```
85 Возвращает PROTOBUF_NAMESPACE_ID::internal::down_cast<To>(f)
```

<a id="sym-297050"></a>

## google::protobuf::internal::InitProtobufDefaultsSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 93 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InitProtobufDefaultsSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97](symbols-0298.md#sym-297051)

<a id="sym-297051"></a>

## google::protobuf::internal::InitProtobufDefaults

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 94 · function

```
PROTOBUF_EXPORT void google::protobuf::internal::InitProtobufDefaults()
```

AST · строки 94–99

```
95 Если (PROTOBUF_PREDICT_FALSE( !init_protobuf_defaults_state.load(std::memory_order_acquire)))
97   Вызывает InitProtobufDefaultsSlow()
```

<a id="sym-297052"></a>

## google::protobuf::internal::GetEmptyString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 102 · function

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::GetEmptyString()
```

Границы Ctags · строки 102–105

```
103 Вызывает InitProtobufDefaults()
104 Возвращает GetEmptyStringAlreadyInited()
```

<a id="sym-297053"></a>

## google::protobuf::internal::AllAreInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 114 · function

```
bool google::protobuf::internal::AllAreInitialized(const RepeatedPtrField<Msg> & t)
```

AST · строки 114–119

```
115 Цикл — for (int i = t.size(); --i >= 0;)
116   Если (!t.Get(i).IsInitialized())
116     Возвращает false
118 Возвращает true
```

<a id="sym-297054"></a>

## google::protobuf::internal::AllAreInitializedWeak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 125 · function

```
bool google::protobuf::internal::AllAreInitializedWeak(const RepeatedPtrField<T> & t)
```

AST · строки 125–134

```
126 Цикл — for (int i = t.size(); --i >= 0;)
127   Если (!reinterpret_cast<const RepeatedPtrFieldBase&>(t) .Get<ImplicitWeakTypeHandler<T> >(i) .IsInitialized())
130     Возвращает false
133 Возвращает true
```

<a id="sym-297055"></a>

## google::protobuf::internal::IsPresent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 136 · function

```
bool google::protobuf::internal::IsPresent(const void * base,uint32_t hasbit)
```

AST · строки 136–139

```
137 Объявляет — const uint32_t* has_bits_array = static_cast<const uint32_t*>(base);
138 Возвращает (has_bits_array[hasbit / 32] & (1u << (hasbit & 31))) != 0
```

<a id="sym-297056"></a>

## google::protobuf::internal::IsOneofPresent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 141 · function

```
bool google::protobuf::internal::IsOneofPresent(const void * base,uint32_t offset,uint32_t tag)
```

AST · строки 141–145

```
142 Объявляет — const uint32_t* oneof = reinterpret_cast<const uint32_t*>( static_cast<const uint8_t*>(base) + offset);
144 Возвращает *oneof == tag >> 3
```

<a id="sym-297057"></a>

## google::protobuf::internal::ExtensionSerializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 151 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::ExtensionSerializer(const MessageLite * extendee,const uint8_t * ptr,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-297058"></a>

## google::protobuf::internal::UnknownFieldSerializerLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 155 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::UnknownFieldSerializerLite(const uint8_t * base,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-297059"></a>

## google::protobuf::internal::DuplicateIfNonNullInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 160 · prototype

```
PROTOBUF_EXPORT MessageLite * google::protobuf::internal::DuplicateIfNonNullInternal(MessageLite * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-297060"></a>

## google::protobuf::internal::GetOwnedMessageInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 161 · prototype

```
PROTOBUF_EXPORT MessageLite * google::protobuf::internal::GetOwnedMessageInternal(Arena * message_arena,MessageLite * submessage,Arena * submessage_arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-297061"></a>

## google::protobuf::internal::GenericSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 164 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::GenericSwap(MessageLite * m1,MessageLite * m2)
```

Реализация для этой записи пока не установлена.

<a id="sym-297062"></a>

## google::protobuf::internal::GenericSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 166 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::GenericSwap(Message * m1,Message * m2)
```

Комментарий исходника

```
We specialize GenericSwap for non-lite messages to benefit from reflection.
```

<a id="sym-297063"></a>

## google::protobuf::internal::DuplicateIfNonNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 169 · function

```
T * google::protobuf::internal::DuplicateIfNonNull(T * message)
```

AST · строки 169–174

```
172 Возвращает reinterpret_cast<T*>( DuplicateIfNonNullInternal(reinterpret_cast<MessageLite*>(message)))
```

<a id="sym-297064"></a>

## google::protobuf::internal::GetOwnedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 177 · function

```
T * google::protobuf::internal::GetOwnedMessage(Arena * message_arena,T * submessage,Arena * submessage_arena)
```

AST · строки 177–184

```
181 Возвращает reinterpret_cast<T*>(GetOwnedMessageInternal( message_arena, reinterpret_cast<MessageLite*>(submessage), submessage_arena))
```

<a id="sym-297065"></a>

## google::protobuf::internal::CachedSize::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 190 · function

```
int google::protobuf::internal::CachedSize::Get() const
```

Возвращает результат size_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает size_.load(std::memory_order_relaxed)
```

<a id="sym-297066"></a>

## google::protobuf::internal::CachedSize::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 191 · function

```
void google::protobuf::internal::CachedSize::Set(int size)
```

Передаёт управление size_.store с аргументами size, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает size_.store(size, std::memory_order_relaxed)
```

<a id="sym-297067"></a>

## google::protobuf::internal::DestroyMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 197 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::DestroyMessage(const void * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-297068"></a>

## google::protobuf::internal::DestroyString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 198 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::DestroyString(const void * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-297069"></a>

## google::protobuf::internal::OnShutdownDestroyMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 200 · function

```
void google::protobuf::internal::OnShutdownDestroyMessage(const void * ptr)
```

Передаёт управление OnShutdownRun с аргументами DestroyMessage, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 200–202

```
201 Вызывает OnShutdownRun(DestroyMessage, ptr)
```

<a id="sym-297070"></a>

## google::protobuf::internal::OnShutdownDestroyString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_util.h, строка 204 · function

```
void google::protobuf::internal::OnShutdownDestroyString(const std::string * ptr)
```

Передаёт управление OnShutdownRun с аргументами DestroyString, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 204–206

```
205 Вызывает OnShutdownRun(DestroyString, ptr)
```

<a id="sym-297071"></a>

## google::protobuf::internal::HasBits::HasBits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 51 · function

```
PROTOBUF_NDEBUG_INLINE  google::protobuf::internal::HasBits::HasBits()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-297072"></a>

## google::protobuf::internal::HasBits::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 53 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::HasBits::Clear()
```

AST · строки 53–55

```
54 Вызывает memset(has_bits_, 0, sizeof(has_bits_))
```

<a id="sym-297073"></a>

## google::protobuf::internal::HasBits::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 57 · function

```
PROTOBUF_NDEBUG_INLINE uint32_t & google::protobuf::internal::HasBits::operator [](int index)
```

Возвращает результат индексирования has_bits_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа has_bits_.

Границы Ctags · строки 57–59

```
58 Возвращает has_bits_[index]
```

<a id="sym-297074"></a>

## google::protobuf::internal::HasBits::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 61 · function

```
PROTOBUF_NDEBUG_INLINE const uint32_t & google::protobuf::internal::HasBits::operator [](int index) const
```

Возвращает результат индексирования has_bits_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа has_bits_.

Границы Ctags · строки 61–63

```
62 Возвращает has_bits_[index]
```

<a id="sym-297075"></a>

## google::protobuf::internal::HasBits::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 65 · function

```
bool google::protobuf::internal::HasBits::operator ==(const HasBits<doublewords> & rhs) const
```

AST · строки 65–67

```
66 Возвращает memcmp(has_bits_, rhs.has_bits_, sizeof(has_bits_)) == 0
```

<a id="sym-297076"></a>

## google::protobuf::internal::HasBits::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 69 · function

```
bool google::protobuf::internal::HasBits::operator !=(const HasBits<doublewords> & rhs) const
```

AST · строки 69–71

```
70 Возвращает !(*this == rhs)
```

<a id="sym-297077"></a>

## google::protobuf::internal::HasBits::Or

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 73 · function

```
void google::protobuf::internal::HasBits::Or(const HasBits<doublewords> & rhs)
```

AST · строки 73–75

```
74 Цикл — for (size_t i = 0; i < doublewords; i++)
74   Обновляет has_bits_[i] операцией |= с rhs[i]
```

<a id="sym-297078"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 77 · prototype

```
bool google::protobuf::internal::HasBits::empty() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0298.md#sym-297079) · [вариант 2](symbols-0298.md#sym-297080) · [вариант 3](symbols-0298.md#sym-297081) · [вариант 4](symbols-0298.md#sym-297082) · [вариант 5](symbols-0298.md#sym-297083)

<a id="sym-297079"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 84 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 84–86

```
85 Возвращает !has_bits_[0]
```

<a id="sym-297080"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 89 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 89–91

```
90 Возвращает !(has_bits_[0] | has_bits_[1])
```

<a id="sym-297081"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 94 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 94–96

```
95 Возвращает !(has_bits_[0] | has_bits_[1] | has_bits_[2])
```

<a id="sym-297082"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 99 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 99–101

```
100 Возвращает !(has_bits_[0] | has_bits_[1] | has_bits_[2] | has_bits_[3])
```

<a id="sym-297083"></a>

## google::protobuf::internal::HasBits::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/has_bits.h, строка 104 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 104–109

```
105 Цикл — for (size_t i = 0; i < doublewords; ++i)
106   Если (has_bits_[i])
106     Возвращает false
108 Возвращает true
```

<a id="sym-297084"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 60 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage()
```

AST · строки 60–60

```
60 Инициализирует — : data_(new std::string)
60 Пустое тело функции.
```

<a id="sym-297085"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 61 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(ConstantInitialized)
```

AST · строки 61–62

```
62 Инициализирует — : data_(nullptr)
62 Пустое тело функции.
```

<a id="sym-297086"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 63 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(Arena * arena)
```

AST · строки 63–64

```
64 Инициализирует — : MessageLite(arena), data_(new std::string)
64 Пустое тело функции.
```

<a id="sym-297087"></a>

## google::protobuf::internal::ImplicitWeakMessage::~ImplicitWeakMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 66 · function

```
google::protobuf::internal::ImplicitWeakMessage::~ImplicitWeakMessage()
```

AST · строки 66–70

```
69 Операция — delete data_
```

<a id="sym-297088"></a>

## google::protobuf::internal::ImplicitWeakMessage::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 72 · prototype

```
const ImplicitWeakMessage * google::protobuf::internal::ImplicitWeakMessage::default_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-297089"></a>

## google::protobuf::internal::ImplicitWeakMessage::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 74 · function

```
std::string google::protobuf::internal::ImplicitWeakMessage::GetTypeName() const
```

AST · строки 74–74

```
74 Возвращает ""
```

<a id="sym-297090"></a>

## google::protobuf::internal::ImplicitWeakMessage::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 76 · function

```
MessageLite * google::protobuf::internal::ImplicitWeakMessage::New(Arena * arena) const
```

AST · строки 76–78

```
77 Возвращает Arena::CreateMessage<ImplicitWeakMessage>(arena)
```

<a id="sym-297091"></a>

## google::protobuf::internal::ImplicitWeakMessage::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 80 · function

```
void google::protobuf::internal::ImplicitWeakMessage::Clear()
```

Передаёт управление data_->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает data_->clear()
```

<a id="sym-297092"></a>

## google::protobuf::internal::ImplicitWeakMessage::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 82 · function

```
bool google::protobuf::internal::ImplicitWeakMessage::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-297093"></a>

## google::protobuf::internal::ImplicitWeakMessage::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 84 · function

```
void google::protobuf::internal::ImplicitWeakMessage::CheckTypeAndMergeFrom(const MessageLite & other)
```

AST · строки 84–90

```
85 Объявляет — const std::string* other_data = static_cast<const ImplicitWeakMessage&>(other).data_;
87 Если (other_data != nullptr)
88   Вызывает data_->append(*other_data)
```

<a id="sym-297094"></a>

## google::protobuf::internal::ImplicitWeakMessage::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 92 · prototype

```
const char * google::protobuf::internal::ImplicitWeakMessage::_InternalParse(const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-297095"></a>

## google::protobuf::internal::ImplicitWeakMessage::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 94 · function

```
size_t google::protobuf::internal::ImplicitWeakMessage::ByteSizeLong() const
```

AST · строки 94–96

```
95 Возвращает data_ == nullptr ? 0 : data_->size()
```

<a id="sym-297096"></a>

## google::protobuf::internal::ImplicitWeakMessage::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 98 · function

```
uint8_t * google::protobuf::internal::ImplicitWeakMessage::_InternalSerialize(uint8_t * target,io::EpsCopyOutputStream * stream) const
```

AST · строки 98–105

```
100 Если (data_ == nullptr)
101   Возвращает target
103 Возвращает stream->WriteRaw(data_->data(), static_cast<int>(data_->size()), target)
```

<a id="sym-297097"></a>

## google::protobuf::internal::ImplicitWeakMessage::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 107 · function

```
int google::protobuf::internal::ImplicitWeakMessage::GetCachedSize() const
```

AST · строки 107–109

```
108 Возвращает data_ == nullptr ? 0 : static_cast<int>(data_->size())
```

<a id="sym-297098"></a>

## google::protobuf::internal::ImplicitWeakMessage::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 118 · prototype

```
google::protobuf::internal::ImplicitWeakMessage::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ImplicitWeakMessage)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297099"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::NewFromPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 131 · function

```
MessageLite * google::protobuf::internal::ImplicitWeakTypeHandler::NewFromPrototype(const MessageLite * prototype,Arena * arena=nullptr)
```

Возвращает результат prototype->New с аргументами arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает prototype->New(arena)
```

<a id="sym-297100"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 136 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Delete(MessageLite * value,Arena * arena)
```

AST · строки 136–140

```
137 Если (arena == nullptr)
138   Операция — delete value
```

<a id="sym-297101"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 141 · function

```
Arena * google::protobuf::internal::ImplicitWeakTypeHandler::GetArena(MessageLite * value)
```

Возвращает результат value->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает value->GetArena()
```

<a id="sym-297102"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 144 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Clear(MessageLite * value)
```

Передаёт управление value->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает value->Clear()
```

<a id="sym-297103"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 145 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Merge(const MessageLite & from,MessageLite * to)
```

Передаёт управление to->CheckTypeAndMergeFrom с аргументами from. Сам вызов записан как отдельная инструкция.

AST · строки 145–147

```
146 Вызывает to->CheckTypeAndMergeFrom(from)
```

<a id="sym-297104"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 155 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField()
```

AST · строки 155–155

```
155 Инициализирует — : weak()
155 Пустое тело функции.
```

<a id="sym-297105"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 156 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(Arena * arena)
```

AST · строки 156–156

```
156 Инициализирует — : weak(arena)
156 Пустое тело функции.
```

<a id="sym-297106"></a>

## google::protobuf::WeakRepeatedPtrField::~WeakRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 157 · function

```
google::protobuf::WeakRepeatedPtrField::~WeakRepeatedPtrField()
```

AST · строки 157–157

```
157 Вызывает weak.template Destroy<TypeHandler>()
```

<a id="sym-297107"></a>

## google::protobuf::WeakRepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 167 · function

```
iterator google::protobuf::WeakRepeatedPtrField::begin()
```

AST · строки 167–167

```
167 Возвращает iterator(base().raw_data())
```

<a id="sym-297108"></a>

## google::protobuf::WeakRepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 168 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::begin() const
```

AST · строки 168–168

```
168 Возвращает iterator(base().raw_data())
```

<a id="sym-297109"></a>

## google::protobuf::WeakRepeatedPtrField::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 169 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает begin()
```

<a id="sym-297110"></a>

## google::protobuf::WeakRepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 170 · function

```
iterator google::protobuf::WeakRepeatedPtrField::end()
```

AST · строки 170–170

```
170 Возвращает begin() + base().size()
```

<a id="sym-297111"></a>

## google::protobuf::WeakRepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 171 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::end() const
```

AST · строки 171–171

```
171 Возвращает begin() + base().size()
```

<a id="sym-297112"></a>

## google::protobuf::WeakRepeatedPtrField::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 172 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает end()
```

<a id="sym-297113"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 173 · function

```
pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_begin()
```

AST · строки 173–175

```
174 Возвращает pointer_iterator(base().raw_mutable_data())
```

<a id="sym-297114"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 176 · function

```
const_pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_begin() const
```

AST · строки 176–178

```
177 Возвращает const_pointer_iterator(base().raw_mutable_data())
```

<a id="sym-297115"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 179 · function

```
pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_end()
```

AST · строки 179–181

```
180 Возвращает pointer_iterator(base().raw_mutable_data() + base().size())
```

<a id="sym-297116"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 182 · function

```
const_pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_end() const
```

AST · строки 182–184

```
183 Возвращает const_pointer_iterator(base().raw_mutable_data() + base().size())
```

<a id="sym-297117"></a>

## google::protobuf::WeakRepeatedPtrField::AddWeak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 186 · function

```
MessageLite * google::protobuf::WeakRepeatedPtrField::AddWeak(const MessageLite * prototype)
```

AST · строки 186–188

```
187 Возвращает base().AddWeak(prototype)
```

<a id="sym-297118"></a>

## google::protobuf::WeakRepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 189 · function

```
T * google::protobuf::WeakRepeatedPtrField::Add()
```

Возвращает результат weak.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает weak.Add()
```

<a id="sym-297119"></a>

## google::protobuf::WeakRepeatedPtrField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 190 · function

```
void google::protobuf::WeakRepeatedPtrField::Clear()
```

AST · строки 190–190

```
190 Вызывает base().template Clear<TypeHandler>()
```

<a id="sym-297120"></a>

## google::protobuf::WeakRepeatedPtrField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 191 · function

```
void google::protobuf::WeakRepeatedPtrField::MergeFrom(const WeakRepeatedPtrField & other)
```

AST · строки 191–193

```
192 Вызывает base().template MergeFrom<TypeHandler>(other.base())
```

<a id="sym-297121"></a>

## google::protobuf::WeakRepeatedPtrField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 194 · function

```
void google::protobuf::WeakRepeatedPtrField::InternalSwap(WeakRepeatedPtrField * other)
```

AST · строки 194–196

```
195 Вызывает base().InternalSwap(&other->base())
```

<a id="sym-297122"></a>

## google::protobuf::WeakRepeatedPtrField::base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 198 · function

```
const internal::RepeatedPtrFieldBase & google::protobuf::WeakRepeatedPtrField::base() const
```

Границы Ctags · строки 198–198

```
198 Возвращает weak
```

<a id="sym-297123"></a>

## google::protobuf::WeakRepeatedPtrField::base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/implicit_weak_message.h, строка 199 · function

```
internal::RepeatedPtrFieldBase & google::protobuf::WeakRepeatedPtrField::base()
```

Границы Ctags · строки 199–199

```
199 Возвращает weak
```

<a id="sym-297124"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 111 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает Init()
```

<a id="sym-297125"></a>

## google::protobuf::internal::InlinedStringField::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 112 · function

```
void google::protobuf::internal::InlinedStringField::Init()
```

AST · строки 112–112

```
112 Операция — new (get_mutable()) std::string()
```

<a id="sym-297126"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 115 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const ExplicitlyConstructed<std::string> *,bool)
```

AST · строки 115–118

```
118 Инициализирует — : value_{}
118 Пустое тело функции.
```

<a id="sym-297127"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 119 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const std::string & default_value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297184)

<a id="sym-297128"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 120 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena * arena)
```

[Разбор связанной реализации](symbols-0298.md#sym-297185)

<a id="sym-297129"></a>

## google::protobuf::internal::InlinedStringField::~InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 121 · function

```
google::protobuf::internal::InlinedStringField::~InlinedStringField()
```

Передаёт управление Destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает Destruct()
```

<a id="sym-297130"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 133 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(ConstStringParam value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297192)

Комментарий исходника

```
Lvalue Set. To save space, we pack the donating states of multiple
InlinedStringFields into an uint32_t `donating_states`. The `mask`
indicates the position of the bit for this InlinedStringField. `donated` is
whether this field is donated.

The caller should guarantee that:

`donated == ((donating_states & ~mask) != 0)`

This method never changes the `donating_states`.
```

<a id="sym-297131"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 138 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Комментарий исходника

```
Rvalue Set. If this field is donated, this method will undonate this field
by mutating the `donating_states` according to `mask`.
```

<a id="sym-297132"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 141 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297193)

<a id="sym-297133"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 144 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297194)

<a id="sym-297134"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 148 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297199)

<a id="sym-297135"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 152 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(ConstStringParam value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297195)

<a id="sym-297136"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 155 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297196)

<a id="sym-297137"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 158 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297197)

<a id="sym-297138"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 161 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297198)

<a id="sym-297139"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 166 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297200)

<a id="sym-297140"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 170 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::SetNoArena(StringPiece value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 453](symbols-0298.md#sym-297192)

<a id="sym-297141"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 171 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::SetNoArena(std::string && value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 453](symbols-0298.md#sym-297192)

<a id="sym-297142"></a>

## google::protobuf::internal::InlinedStringField::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 174 · function

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::InlinedStringField::Get() const
```

Возвращает результат GetNoArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–174

```
174 Возвращает GetNoArena()
```

<a id="sym-297143"></a>

## google::protobuf::internal::InlinedStringField::GetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 175 · prototype

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::InlinedStringField::GetNoArena() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-0298.md#sym-297142)

<a id="sym-297144"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 181 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Комментарий исходника

```
Mutable returns a std::string* instance that is heap-allocated. If this
field is donated, this method undonates this field by mutating the
`donating_states` according to `mask`, and copies the content of the
original string to the returning string.
```

<a id="sym-297145"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 183 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(const LazyString & default_value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-297146"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 190 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(std::nullptr_t)
```

[Разбор связанной реализации](symbols-0298.md#sym-297202)

Комментарий исходника

```
Mutable(nullptr_t) is an overload to explicitly support Mutable(nullptr)
calls used by the internal parser logic. This provides API equivalence with
ArenaStringPtr, while still protecting against calls with arena pointers.
```

<a id="sym-297147"></a>

## google::protobuf::internal::InlinedStringField::MutableNoCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 191 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::MutableNoCopy(std::nullptr_t)
```

[Разбор связанной реализации](symbols-0298.md#sym-297203)

<a id="sym-297148"></a>

## google::protobuf::internal::InlinedStringField::SetAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 199 · prototype

```
void google::protobuf::internal::InlinedStringField::SetAllocated(const std::string * default_value,std::string * value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Комментарий исходника

```
Takes a std::string that is heap-allocated, and takes ownership. The
std::string's destructor is registered with the arena. Used to implement
set_allocated_<field> in generated classes.

If this field is donated, this method undonates this field by mutating the
`donating_states` according to `mask`.
```

<a id="sym-297149"></a>

## google::protobuf::internal::InlinedStringField::SetAllocatedNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 203 · prototype

```
void google::protobuf::internal::InlinedStringField::SetAllocatedNoArena(const std::string * default_value,std::string * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297187)

<a id="sym-297150"></a>

## google::protobuf::internal::InlinedStringField::Release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 210 · prototype

```
PROTOBUF_NODISCARD std::string * google::protobuf::internal::InlinedStringField::Release(Arena * arena,bool donated)
```

Употребления имени в той же области · [строка 224](symbols-0298.md#sym-297153) · [строка 228](symbols-0298.md#sym-297154)

Комментарий исходника

```
Release returns a std::string* instance that is heap-allocated and is not
Own()'d by any arena. If the field is not set, this returns nullptr. The
caller retains ownership. Clears this field back to nullptr state. Used to
implement release_<field>() methods on generated classes.
```

<a id="sym-297151"></a>

## google::protobuf::internal::InlinedStringField::Release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 211 · prototype

```
PROTOBUF_NODISCARD std::string * google::protobuf::internal::InlinedStringField::Release()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 224](symbols-0298.md#sym-297153) · [строка 228](symbols-0298.md#sym-297154)

<a id="sym-297152"></a>

## google::protobuf::internal::InlinedStringField::Release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 217 · function

```
PROTOBUF_NODISCARD std::string * google::protobuf::internal::InlinedStringField::Release(const std::string *,Arena * arena,bool donated)
```

Возвращает результат Release с аргументами arena, donated. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–220

```
219 Возвращает Release(arena, donated)
```

<a id="sym-297153"></a>

## google::protobuf::internal::InlinedStringField::ReleaseNonDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 222 · function

```
PROTOBUF_NODISCARD std::string * google::protobuf::internal::InlinedStringField::ReleaseNonDefault(const std::string *,Arena * arena)
```

Возвращает результат Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–225

```
224 Возвращает Release()
```

<a id="sym-297154"></a>

## google::protobuf::internal::InlinedStringField::ReleaseNonDefaultNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 227 · function

```
std::string * google::protobuf::internal::InlinedStringField::ReleaseNonDefaultNoArena(const std::string * default_value)
```

Возвращает результат Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает Release()
```

<a id="sym-297155"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 231 · function

```
void google::protobuf::internal::InlinedStringField::Set(const std::string *,ConstStringParam value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 231–235

```
234 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-297156"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 237 · function

```
void google::protobuf::internal::InlinedStringField::Set(const std::string *,std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 237–240

```
239 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-297157"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 244 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam,const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает Set(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-297158"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 250 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam p1,const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, size, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 250–254

```
253 Вызывает Set(str, size, arena, donated, donating_states, mask, msg)
```

<a id="sym-297159"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 257 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam p1,std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами const_string_ref, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 257–262

```
261 Вызывает Set(const_string_ref, arena, donated, donating_states, mask, msg)
```

<a id="sym-297160"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 264 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const std::string *,ConstStringParam value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 264–268

```
267 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-297161"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 271 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const std::string *,std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 271–275

```
274 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-297162"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 278 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление SetBytes с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 278–282

```
281 Вызывает SetBytes(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-297163"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 285 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление SetBytes с аргументами p, size, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 285–289

```
288 Вызывает SetBytes(p, size, arena, donated, donating_states, mask, msg)
```

<a id="sym-297164"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 292 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 292–298

```
296 Вызывает SetBytes(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-297165"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 300 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(const std::string *,StringPiece value)
```

Передаёт управление SetNoArena с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 300–302

```
301 Вызывает SetNoArena(value)
```

<a id="sym-297166"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 303 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(const std::string *,std::string && value)
```

AST · строки 303–305

```
304 Вызывает SetNoArena(std::move(value))
```

<a id="sym-297167"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 307 · function

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(ArenaStringPtr::EmptyDefault,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Возвращает результат Mutable с аргументами arena, donated, donating_states, mask, msg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–311

```
310 Возвращает Mutable(arena, donated, donating_states, mask, msg)
```

<a id="sym-297168"></a>

## google::protobuf::internal::InlinedStringField::MutableNoArenaNoDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 313 · function

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::MutableNoArenaNoDefault(const std::string *)
```

Возвращает результат MutableNoCopy с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 313–316

```
315 Возвращает MutableNoCopy(nullptr)
```

<a id="sym-297169"></a>

## google::protobuf::internal::InlinedStringField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 323 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::InternalSwap(InlinedStringField * lhs,Arena * lhs_arena,bool lhs_arena_dtor_registered,MessageLite * lhs_msg,InlinedStringField * rhs,Arena * rhs_arena,bool rhs_arena_dtor_registered,MessageLite * rhs_msg)
```

[Разбор связанной реализации](symbols-0298.md#sym-297191)

Комментарий исходника

```
Arena-safety semantics: this is guarded by the logic in
Swap()/UnsafeArenaSwap() at the message level, so this method is
'unsafe' if called directly.
```

<a id="sym-297170"></a>

## google::protobuf::internal::InlinedStringField::Destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 330 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::Destroy(const std::string * default_value,Arena * arena)
```

AST · строки 330–335

```
332 Если (arena == nullptr)
333   Вызывает DestroyNoArena(default_value)
```

<a id="sym-297171"></a>

## google::protobuf::internal::InlinedStringField::DestroyNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 336 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::DestroyNoArena(const std::string * default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 333](symbols-0298.md#sym-297170)

<a id="sym-297172"></a>

## google::protobuf::internal::InlinedStringField::ClearToEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 341 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::ClearToEmpty()
```

Передаёт управление ClearNonDefaultToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 341–341

```
341 Вызывает ClearNonDefaultToEmpty()
```

<a id="sym-297173"></a>

## google::protobuf::internal::InlinedStringField::ClearNonDefaultToEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 342 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::ClearNonDefaultToEmpty()
```

AST · строки 342–344

```
343 Вызывает get_mutable()->clear()
```

<a id="sym-297174"></a>

## google::protobuf::internal::InlinedStringField::ClearToDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 349 · prototype

```
void google::protobuf::internal::InlinedStringField::ClearToDefault(const LazyString & default_value,Arena * arena,bool donated)
```

Комментарий исходника

```
Clears content, but keeps allocated std::string if arena != nullptr, to
avoid the overhead of heap operations. After this returns, the content (as
seen by the user) will always be equal to |default_value|.
```

<a id="sym-297175"></a>

## google::protobuf::internal::InlinedStringField::UnsafeMutablePointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 353 · prototype

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::UnsafeMutablePointer()
```

Комментарий исходника

```
Generated code / reflection only! Returns a mutable pointer to the string.
```

<a id="sym-297176"></a>

## google::protobuf::internal::InlinedStringField::IsDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 357 · function

```
bool google::protobuf::internal::InlinedStringField::IsDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–357

```
357 Возвращает false
```

<a id="sym-297177"></a>

## google::protobuf::internal::InlinedStringField::IsDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 358 · function

```
bool google::protobuf::internal::InlinedStringField::IsDefault(const std::string *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 358–358

```
358 Возвращает false
```

<a id="sym-297178"></a>

## google::protobuf::internal::InlinedStringField::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 361 · function

```
void google::protobuf::internal::InlinedStringField::Destruct()
```

AST · строки 361–361

```
361 Вызывает get_mutable()->~basic_string()
```

<a id="sym-297179"></a>

## google::protobuf::internal::InlinedStringField::get_mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 363 · prototype

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::get_mutable()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 343](symbols-0298.md#sym-297173) · [строка 361](symbols-0298.md#sym-297178) · [строка 403](symbols-0298.md#sym-297187) · [строка 417](symbols-0298.md#sym-297189)

<a id="sym-297180"></a>

## google::protobuf::internal::InlinedStringField::get_const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 364 · prototype

```
PROTOBUF_NDEBUG_INLINE const std::string * google::protobuf::internal::InlinedStringField::get_const() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297181"></a>

## google::protobuf::internal::InlinedStringField::MutableSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 368 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::MutableSlow(::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-297182"></a>

## google::protobuf::internal::InlinedStringField::get_mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 379 · function

```
std::string * google::protobuf::internal::InlinedStringField::get_mutable()
```

AST · строки 379–381

```
380 Возвращает reinterpret_cast<std::string*>(&value_)
```

<a id="sym-297183"></a>

## google::protobuf::internal::InlinedStringField::get_const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 383 · function

```
const std::string * google::protobuf::internal::InlinedStringField::get_const() const
```

AST · строки 383–385

```
384 Возвращает reinterpret_cast<const std::string*>(&value_)
```

<a id="sym-297184"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 387 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const std::string & default_value)
```

AST · строки 387–390

```
389 Операция — new (get_mutable()) std::string(default_value)
```

<a id="sym-297185"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 393 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena *)
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 393–393

```
393 Вызывает Init()
```

<a id="sym-297186"></a>

## google::protobuf::internal::InlinedStringField::GetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 395 · function

```
const std::string & google::protobuf::internal::InlinedStringField::GetNoArena() const
```

Границы Ctags · строки 395–397

```
396 Возвращает *get_const()
```

<a id="sym-297187"></a>

## google::protobuf::internal::InlinedStringField::SetAllocatedNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 399 · function

```
void google::protobuf::internal::InlinedStringField::SetAllocatedNoArena(const std::string *,std::string * value)
```

AST · строки 399–408

```
401 Если (value == nullptr)
403   Вызывает get_mutable()->clear()
404 Иначе
405   Вызывает get_mutable()->assign(std::move(*value))
406   Операция — delete value
```

<a id="sym-297188"></a>

## google::protobuf::internal::InlinedStringField::DestroyNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 410 · function

```
void google::protobuf::internal::InlinedStringField::DestroyNoArena(const std::string *)
```

AST · строки 410–414

```
413 Вызывает this->~InlinedStringField()
```

<a id="sym-297189"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 416 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(StringPiece value)
```

AST · строки 416–418

```
417 Вызывает get_mutable()->assign(value.data(), value.length())
```

<a id="sym-297190"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 420 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(std::string && value)
```

AST · строки 420–422

```
421 Вызывает get_mutable()->assign(std::move(value))
```

<a id="sym-297191"></a>

## google::protobuf::internal::InlinedStringField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 425 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::InternalSwap(InlinedStringField * lhs,Arena * lhs_arena,bool lhs_arena_dtor_registered,MessageLite * lhs_msg,InlinedStringField * rhs,Arena * rhs_arena,bool rhs_arena_dtor_registered,MessageLite * rhs_msg)
```

AST · строки 425–446

```
430 Ветка препроцессора — #if GOOGLE_PROTOBUF_INTERNAL_DONATE_STEAL_INLINE
431   Вызывает lhs->get_mutable()->swap(*rhs->get_mutable())
432   Если (!lhs_arena_dtor_registered && rhs_arena_dtor_registered)
433     Вызывает lhs_msg->OnDemandRegisterArenaDtor(lhs_arena)
434   Иначе
434     Если (lhs_arena_dtor_registered && !rhs_arena_dtor_registered)
435       Вызывает rhs_msg->OnDemandRegisterArenaDtor(rhs_arena)
437   Ветка препроцессора — #else
438     Операция — (void)lhs_arena
439     Операция — (void)rhs_arena
440     Операция — (void)lhs_arena_dtor_registered
441     Операция — (void)rhs_arena_dtor_registered
442     Операция — (void)lhs_msg
443     Операция — (void)rhs_msg
444     Вызывает lhs->get_mutable()->swap(*rhs->get_mutable())
```

<a id="sym-297192"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 448 · function

```
void google::protobuf::internal::InlinedStringField::Set(ConstStringParam value,Arena * arena,bool donated,uint32_t *,uint32_t,MessageLite *)
```

AST · строки 448–454

```
451 Операция — (void)arena
452 Операция — (void)donated
453 Вызывает SetNoArena(value)
```

<a id="sym-297193"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 456 · function

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 456–460

```
459 Вызывает Set(ConstStringParam(str), arena, donated, donating_states, mask, msg)
```

<a id="sym-297194"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 462 · function

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами ConstStringParam{str, size}, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 462–467

```
466 Вызывает Set(ConstStringParam{str, size}, arena, donated, donating_states, mask, msg)
```

<a id="sym-297195"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 469 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(ConstStringParam value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 469–474

```
473 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-297196"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 476 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 476–481

```
480 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-297197"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 483 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 483–488

```
487 Вызывает Set(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-297198"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 490 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 490–496

```
494 Вызывает Set(static_cast<const char*>(p), size, arena, donated, donating_states, mask, msg)
```

<a id="sym-297199"></a>

## google::protobuf::internal::InlinedStringField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 499 · function

```
void google::protobuf::internal::InlinedStringField::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 499–504

```
503 Вызывает Set(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-297200"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 507 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 507–512

```
511 Вызывает Set(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-297201"></a>

## google::protobuf::internal::InlinedStringField::UnsafeMutablePointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 514 · function

```
std::string * google::protobuf::internal::InlinedStringField::UnsafeMutablePointer()
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–516

```
515 Возвращает get_mutable()
```

<a id="sym-297202"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 518 · function

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(std::nullptr_t)
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–520

```
519 Возвращает get_mutable()
```

<a id="sym-297203"></a>

## google::protobuf::internal::InlinedStringField::MutableNoCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/inlined_string_field.h, строка 522 · function

```
std::string * google::protobuf::internal::InlinedStringField::MutableNoCopy(std::nullptr_t)
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–524

```
523 Возвращает get_mutable()
```

<a id="sym-297204"></a>

## google::protobuf::internal::MapTestForceDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 172 · prototype

```
void google::protobuf::internal::MapTestForceDeterministic()
```

Реализация для этой записи пока не установлена.

<a id="sym-297205"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 198 · prototype

```
google::protobuf::io::CodedInputStream::CodedInputStream(ZeroCopyInputStream * input)
```

[Разбор связанной реализации](symbols-0298.md#sym-297395)

Комментарий исходника

```
Create a CodedInputStream that reads from the given ZeroCopyInputStream.
```

<a id="sym-297206"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 203 · prototype

```
google::protobuf::io::CodedInputStream::CodedInputStream(const uint8_t * buffer,int size)
```

[Разбор связанной реализации](symbols-0298.md#sym-297396)

Комментарий исходника

```
Create a CodedInputStream that reads from the given flat array.  This is
faster than using an ArrayInputStream.  PushLimit(size) is implied by
this constructor.
```

<a id="sym-297207"></a>

## google::protobuf::io::CodedInputStream::~CodedInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 210 · prototype

```
google::protobuf::io::CodedInputStream::~CodedInputStream()
```

Комментарий исходника

```
Destroy the CodedInputStream and position the underlying
ZeroCopyInputStream at the first unread byte.  If an error occurred while
reading (causing a method to return false), then the exact position of
the input stream may be anywhere between the last value that was read
successfully and the stream's byte limit.
```

<a id="sym-297208"></a>

## google::protobuf::io::CodedInputStream::IsFlat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 214 · prototype

```
bool google::protobuf::io::CodedInputStream::IsFlat() const
```

[Разбор связанной реализации](symbols-0298.md#sym-297397)

Комментарий исходника

```
Return true if this CodedInputStream reads from a flat array instead of
a ZeroCopyInputStream.
```

<a id="sym-297209"></a>

## google::protobuf::io::CodedInputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 218 · prototype

```
bool google::protobuf::io::CodedInputStream::Skip(int count)
```

[Разбор связанной реализации](symbols-0298.md#sym-297398)

Комментарий исходника

```
Skips a number of bytes.  Returns false if an underlying read error
occurs.
```

<a id="sym-297210"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 227 · prototype

```
bool google::protobuf::io::CodedInputStream::GetDirectBufferPointer(const void ** data,int * size)
```

Комментарий исходника

```
Sets *data to point directly at the unread part of the CodedInputStream's
underlying buffer, and *size to the size of that buffer, but does not
advance the stream's current position.  This will always either produce
a non-empty buffer or return false.  If the caller consumes any of
this data, it should then call Skip() to skip over the consumed bytes.
This may be useful for implementing external fast parsing routines for
types of data not covered by the CodedInputStream interface.
```

<a id="sym-297211"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 232 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline(const void ** data,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297212"></a>

## google::protobuf::io::CodedInputStream::ReadRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 235 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadRaw(void * buffer,int size)
```

Комментарий исходника

```
Read raw bytes, copying them into the given buffer.
```

<a id="sym-297213"></a>

## google::protobuf::io::CodedInputStream::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 238 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadString(std::string * buffer,int size)
```

Комментарий исходника

```
Like ReadRaw, but reads into a string.
```

<a id="sym-297214"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 242 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32(uint32_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297375)

Комментарий исходника

```
Read a 32-bit little-endian integer.
```

<a id="sym-297215"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 244 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64(uint64_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297376)

Комментарий исходника

```
Read a 64-bit little-endian integer.
```

<a id="sym-297216"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 249 · prototype

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray(const uint8_t * buffer,uint32_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297373)

Комментарий исходника

```
These methods read from an externally provided buffer. The caller is
responsible for ensuring that the buffer has sufficient space.
Read a 32-bit little-endian integer.
```

<a id="sym-297217"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 252 · prototype

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray(const uint8_t * buffer,uint64_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297374)

Комментарий исходника

```
Read a 64-bit little-endian integer.
```

<a id="sym-297218"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 258 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint32(uint32_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297370)

Комментарий исходника

```
Read an unsigned integer with Varint encoding, truncating to 32 bits.
Reading a 32-bit value is equivalent to reading a 64-bit one and casting
it to uint32_t, but may be more efficient.
```

<a id="sym-297219"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 260 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint64(uint64_t * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297371)

Комментарий исходника

```
Read an unsigned integer with Varint encoding.
```

<a id="sym-297220"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 271 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt(int * value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297372)

Комментарий исходника

```
Reads a varint off the wire into an "int". This should be used for reading
sizes off the wire (sizes of strings, submessages, bytes fields, etc).

The value from the wire is interpreted as unsigned.  If its value exceeds
the representable value of an integer on this platform, instead of
truncating we return false. Truncating (as performed by ReadVarint32()
above) is an acceptable approach for fields representing an integer, but
when we are parsing a size from the wire, truncating the value would result
in us misparsing the payload.
```

<a id="sym-297221"></a>

## google::protobuf::io::CodedInputStream::ReadTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 281 · function

```
PROTOBUF_ALWAYS_INLINE uint32_t google::protobuf::io::CodedInputStream::ReadTag()
```

AST · строки 281–283

```
282 Возвращает last_tag_ = ReadTagNoLastTag()
```

<a id="sym-297222"></a>

## google::protobuf::io::CodedInputStream::ReadTagNoLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 285 · prototype

```
PROTOBUF_ALWAYS_INLINE uint32_t google::protobuf::io::CodedInputStream::ReadTagNoLastTag()
```

Реализация для этой записи пока не установлена.

<a id="sym-297223"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoff

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 296 · function

```
PROTOBUF_ALWAYS_INLINE std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoff(uint32_t cutoff)
```

AST · строки 296–300

```
297 Объявляет — std::pair<uint32_t, bool> result = ReadTagWithCutoffNoLastTag(cutoff);
298 Записывает в last_tag_ значение result.first
299 Возвращает result
```

<a id="sym-297224"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 303 · prototype

```
PROTOBUF_ALWAYS_INLINE std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag(uint32_t cutoff)
```

Реализация для этой записи пока не установлена.

<a id="sym-297225"></a>

## google::protobuf::io::CodedInputStream::ExpectTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 312 · prototype

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::io::CodedInputStream::ExpectTag(uint32_t expected)
```

Комментарий исходника

```
Usually returns true if calling ReadVarint32() now would produce the given
value.  Will always return false if ReadVarint32() would not return the
given value.  If ExpectTag() returns true, it also advances past
the varint.  For best performance, use a compile-time constant as the
parameter.
Always inline because this collapses to a small number of instructions
when given a constant parameter, but GCC doesn't want to inline by default.
```

<a id="sym-297226"></a>

## google::protobuf::io::CodedInputStream::ExpectTagFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 322 · prototype

```
PROTOBUF_ALWAYS_INLINE const uint8_t * google::protobuf::io::CodedInputStream::ExpectTagFromArray(const uint8_t * buffer,uint32_t expected)
```

Реализация для этой записи пока не установлена.

<a id="sym-297227"></a>

## google::protobuf::io::CodedInputStream::ExpectAtEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 329 · prototype

```
bool google::protobuf::io::CodedInputStream::ExpectAtEnd()
```

[Разбор связанной реализации](symbols-0298.md#sym-297384)

Комментарий исходника

```
Usually returns true if no more bytes can be read.  Always returns false
if more bytes can be read.  If ExpectAtEnd() returns true, a subsequent
call to LastTagWas() will act as if ReadTag() had been called and returned
zero, and ConsumedEntireMessage() will return true.
```

<a id="sym-297228"></a>

## google::protobuf::io::CodedInputStream::LastTagWas

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 342 · prototype

```
bool google::protobuf::io::CodedInputStream::LastTagWas(uint32_t expected)
```

[Разбор связанной реализации](symbols-0298.md#sym-297379)

Комментарий исходника

```
If the last call to ReadTag() or ReadTagWithCutoff() returned the given
value, returns true.  Otherwise, returns false.
ReadTagNoLastTag/ReadTagWithCutoffNoLastTag do not preserve the last
returned value.

This is needed because parsers for some types of embedded messages
(with field type TYPE_GROUP) don't actually know that they've reached the
end of a message until they see an ENDGROUP tag, which was actually part
of the enclosing message.  The enclosing message would like to check that
tag to make sure it had the right number, so it calls LastTagWas() on
return from the embedded parser to check.
```

<a id="sym-297229"></a>

## google::protobuf::io::CodedInputStream::SetLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 343 · function

```
void google::protobuf::io::CodedInputStream::SetLastTag(uint32_t tag)
```

Выполняет присваивание last_tag_ из tag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–343

```
343 Записывает в last_tag_ значение tag
```

<a id="sym-297230"></a>

## google::protobuf::io::CodedInputStream::ConsumedEntireMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 351 · prototype

```
bool google::protobuf::io::CodedInputStream::ConsumedEntireMessage()
```

[Разбор связанной реализации](symbols-0298.md#sym-297380)

Комментарий исходника

```
When parsing message (but NOT a group), this method must be called
immediately after MergeFromCodedStream() returns (if it returns true)
to further verify that the message ended in a legitimate way.  For
example, this verifies that parsing did not end on an end-group tag.
It also checks for some cases where, due to optimizations,
MergeFromCodedStream() can incorrectly return true.
```

<a id="sym-297231"></a>

## google::protobuf::io::CodedInputStream::SetConsumed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 352 · function

```
void google::protobuf::io::CodedInputStream::SetConsumed()
```

Выполняет присваивание legitimate_message_end_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–352

```
352 Записывает в legitimate_message_end_ значение true
```

<a id="sym-297232"></a>

## google::protobuf::io::CodedInputStream::PushLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 377 · prototype

```
Limit google::protobuf::io::CodedInputStream::PushLimit(int byte_limit)
```

Комментарий исходника

```
Places a limit on the number of bytes that the stream may read,
starting from the current position.  Once the stream hits this limit,
it will act like the end of the input has been reached until PopLimit()
is called.

As the names imply, the stream conceptually has a stack of limits.  The
shortest limit on the stack is always enforced, even if it is not the
top limit.

The value returned by PushLimit() is opaque to the caller, and must
be passed unchanged to the corresponding call to PopLimit().
```

<a id="sym-297233"></a>

## google::protobuf::io::CodedInputStream::PopLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 381 · prototype

```
void google::protobuf::io::CodedInputStream::PopLimit(Limit limit)
```

Комментарий исходника

```
Pops the last limit pushed by PushLimit().  The input must be the value
returned by that call to PushLimit().
```

<a id="sym-297234"></a>

## google::protobuf::io::CodedInputStream::BytesUntilLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 385 · prototype

```
int google::protobuf::io::CodedInputStream::BytesUntilLimit() const
```

Комментарий исходника

```
Returns the number of bytes left until the nearest limit on the
stack is hit, or -1 if no limits are in place.
```

<a id="sym-297235"></a>

## google::protobuf::io::CodedInputStream::CurrentPosition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 388 · prototype

```
int google::protobuf::io::CodedInputStream::CurrentPosition() const
```

[Разбор связанной реализации](symbols-0298.md#sym-297385)

Комментарий исходника

```
Returns current position relative to the beginning of the input stream.
```

<a id="sym-297236"></a>

## google::protobuf::io::CodedInputStream::SetTotalBytesLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 407 · prototype

```
void google::protobuf::io::CodedInputStream::SetTotalBytesLimit(int total_bytes_limit)
```

Комментарий исходника

```
Sets the maximum number of bytes that this CodedInputStream will read
before refusing to continue.  To prevent servers from allocating enormous
amounts of memory to hold parsed messages, the maximum message length
should be limited to the shortest length that will not harm usability.
The default limit is INT_MAX (~2GB) and apps should set shorter limits
if possible. An error will always be printed to stderr if the limit is
reached.

Note: setting a limit less than the current read position is interpreted
as a limit on the current position.

This is unrelated to PushLimit()/PopLimit().
```

<a id="sym-297237"></a>

## google::protobuf::io::CodedInputStream::BytesUntilTotalBytesLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 411 · prototype

```
int google::protobuf::io::CodedInputStream::BytesUntilTotalBytesLimit() const
```

Комментарий исходника

```
The Total Bytes Limit minus the Current Position, or -1 if the total bytes
limit is INT_MAX.
```

<a id="sym-297238"></a>

## google::protobuf::io::CodedInputStream::SetRecursionLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 420 · prototype

```
void google::protobuf::io::CodedInputStream::SetRecursionLimit(int limit)
```

[Разбор связанной реализации](symbols-0298.md#sym-297387)

Комментарий исходника

```
Sets the maximum recursion depth.  The default is 100.
```

<a id="sym-297239"></a>

## google::protobuf::io::CodedInputStream::RecursionBudget

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 421 · function

```
int google::protobuf::io::CodedInputStream::RecursionBudget()
```

AST · строки 421–421

```
421 Возвращает recursion_budget_
```

<a id="sym-297240"></a>

## google::protobuf::io::CodedInputStream::GetDefaultRecursionLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 423 · function

```
int google::protobuf::io::CodedInputStream::GetDefaultRecursionLimit()
```

AST · строки 423–423

```
423 Возвращает default_recursion_limit_
```

<a id="sym-297241"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 427 · prototype

```
bool google::protobuf::io::CodedInputStream::IncrementRecursionDepth()
```

[Разбор связанной реализации](symbols-0298.md#sym-297388)

Комментарий исходника

```
Increments the current recursion depth.  Returns true if the depth is
under the limit, false if it has gone over.
```

<a id="sym-297242"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 430 · prototype

```
void google::protobuf::io::CodedInputStream::DecrementRecursionDepth()
```

[Разбор связанной реализации](symbols-0298.md#sym-297389)

Комментарий исходника

```
Decrements the recursion depth if possible.
```

<a id="sym-297243"></a>

## google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 435 · prototype

```
void google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth()
```

[Разбор связанной реализации](symbols-0298.md#sym-297390)

Комментарий исходника

```
Decrements the recursion depth blindly.  This is faster than
DecrementRecursionDepth().  It should be used only if all previous
increments to recursion depth were successful.
```

<a id="sym-297244"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepthAndPushLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 442 · prototype

```
std::pair<CodedInputStream::Limit,int> google::protobuf::io::CodedInputStream::IncrementRecursionDepthAndPushLimit(int byte_limit)
```

Комментарий исходника

```
Shorthand for make_pair(PushLimit(byte_limit), --recursion_budget_).
Using this can reduce code size and complexity in some cases.  The caller
is expected to check that the second part of the result is non-negative (to
bail out if the depth of recursion is too high) and, if all is well, to
later pass the first part of the result to PopLimit() or similar.
```

<a id="sym-297245"></a>

## google::protobuf::io::CodedInputStream::ReadLengthAndPushLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 446 · prototype

```
Limit google::protobuf::io::CodedInputStream::ReadLengthAndPushLimit()
```

Комментарий исходника

```
Shorthand for PushLimit(ReadVarint32(&length) ? length : 0).
```

<a id="sym-297246"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepthAndPopLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 455 · prototype

```
bool google::protobuf::io::CodedInputStream::DecrementRecursionDepthAndPopLimit(Limit limit)
```

Комментарий исходника

```
Helper that is equivalent to: {
bool result = ConsumedEntireMessage();
PopLimit(limit);
UnsafeDecrementRecursionDepth();
return result; }
Using this can reduce code size and complexity in some cases.
Do not use unless the current recursion depth is greater than zero.
```

<a id="sym-297247"></a>

## google::protobuf::io::CodedInputStream::CheckEntireMessageConsumedAndPopLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 462 · prototype

```
bool google::protobuf::io::CodedInputStream::CheckEntireMessageConsumedAndPopLimit(Limit limit)
```

Комментарий исходника

```
Helper that is equivalent to: {
bool result = ConsumedEntireMessage();
PopLimit(limit);
return result; }
Using this can reduce code size and complexity in some cases.
```

<a id="sym-297248"></a>

## google::protobuf::io::CodedInputStream::SetExtensionRegistry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 532 · prototype

```
void google::protobuf::io::CodedInputStream::SetExtensionRegistry(const DescriptorPool * pool,MessageFactory * factory)
```

[Разбор связанной реализации](symbols-0298.md#sym-297391)

Комментарий исходника

```
Set the pool used to look up extensions.  Most users do not need to call
this as the correct pool will be chosen automatically.

WARNING:  It is very easy to misuse this.  Carefully read the requirements
below.  Do not use this unless you are sure you need it.  Almost no one
does.

Let's say you are parsing a message into message object m, and you want
to take advantage of SetExtensionRegistry().  You must follow these
requirements:

The given DescriptorPool must contain m->GetDescriptor().  It is not
sufficient for it to simply contain a descriptor that has the same name
and content -- it must be the *exact object*.  In other words:
assert(pool->FindMessageTypeByName(m->GetDescriptor()->full_name()) ==
m->GetDescriptor());
There are two ways to satisfy this requirement:
1) Use m->GetDescriptor()->pool() as the pool.  This is generally useless
because this is the pool that would be used anyway if you didn't call
SetExtensionRegistry() at all.
2) Use a DescriptorPool which has m->GetDescriptor()->pool() as an
"underlay".  Read the documentation for DescriptorPool for more
information about underlays.

You must also provide a MessageFactory.  This factory will be used to
construct Message objects representing extensions.  The factory's
GetPrototype() MUST return non-NULL for any Descriptor which can be found
through the provided pool.

If the provided factory might return instances of protocol-compiler-
generated (i.e. compiled-in) types, or if the outer message object m is
a generated type, then the given factory MUST have this property:  If
GetPrototype() is given a Descriptor which resides in
DescriptorPool::generated_pool(), the factory MUST return the same
prototype which MessageFactory::generated_factory() would return.  That
is, given a descriptor for a generated type, the factory must return an
instance of the generated class (NOT DynamicMessage).  However, when
given a descriptor for a type that is NOT in generated_pool, the factory
is free to return any implementation.

The reason for this requirement is that generated sub-objects may be
accessed via the standard (non-reflection) extension accessor methods,
and these methods will down-cast the object to the generated class type.
If the object is not actually of that type, the results would be undefined.
On the other hand, if an extension is not compiled in, then there is no
way the code could end up accessing it via the standard accessors -- the
only way to access the extension is via reflection.  When using reflection,
DynamicMessage and generated messages are indistinguishable, so it's fine
if these objects are represented using DynamicMessage.

Using DynamicMessageFactory on which you have called
SetDelegateToGeneratedFactory(true) should be sufficient to satisfy the
above requirement.

If either pool or factory is NULL, both must be NULL.

Note that this feature is ignored when parsing "lite" messages as they do
not have descriptors.
```

<a id="sym-297249"></a>

## google::protobuf::io::CodedInputStream::GetExtensionPool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 537 · prototype

```
const DescriptorPool * google::protobuf::io::CodedInputStream::GetExtensionPool()
```

[Разбор связанной реализации](symbols-0298.md#sym-297392)

Комментарий исходника

```
Get the DescriptorPool set via SetExtensionRegistry(), or NULL if no pool
has been provided.
```

<a id="sym-297250"></a>

## google::protobuf::io::CodedInputStream::GetExtensionFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 541 · prototype

```
MessageFactory * google::protobuf::io::CodedInputStream::GetExtensionFactory()
```

[Разбор связанной реализации](symbols-0298.md#sym-297393)

Комментарий исходника

```
Get the MessageFactory set via SetExtensionRegistry(), or NULL if no
factory has been provided.
```

<a id="sym-297251"></a>

## google::protobuf::io::CodedInputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 544 · prototype

```
google::protobuf::io::CodedInputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CodedInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297252"></a>

## google::protobuf::io::CodedInputStream::SkipFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 597 · prototype

```
bool google::protobuf::io::CodedInputStream::SkipFallback(int count,int original_buffer_size)
```

Комментарий исходника

```
Fallback when Skip() goes past the end of the current buffer.
```

<a id="sym-297253"></a>

## google::protobuf::io::CodedInputStream::Advance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 600 · prototype

```
void google::protobuf::io::CodedInputStream::Advance(int amount)
```

[Разбор связанной реализации](symbols-0298.md#sym-297386)

Комментарий исходника

```
Advance the buffer by a given number of bytes.
```

<a id="sym-297254"></a>

## google::protobuf::io::CodedInputStream::BackUpInputToCurrentPosition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 603 · prototype

```
void google::protobuf::io::CodedInputStream::BackUpInputToCurrentPosition()
```

Комментарий исходника

```
Back up input_ to the current buffer position.
```

<a id="sym-297255"></a>

## google::protobuf::io::CodedInputStream::RecomputeBufferLimits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 607 · prototype

```
void google::protobuf::io::CodedInputStream::RecomputeBufferLimits()
```

Комментарий исходника

```
Recomputes the value of buffer_size_after_limit_.  Must be called after
current_limit_ or total_bytes_limit_ changes.
```

<a id="sym-297256"></a>

## google::protobuf::io::CodedInputStream::PrintTotalBytesLimitError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 610 · prototype

```
void google::protobuf::io::CodedInputStream::PrintTotalBytesLimitError()
```

Комментарий исходника

```
Writes an error message saying that we hit total_bytes_limit_.
```

<a id="sym-297257"></a>

## google::protobuf::io::CodedInputStream::Refresh

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 614 · prototype

```
bool google::protobuf::io::CodedInputStream::Refresh()
```

Комментарий исходника

```
Called when the buffer runs out to request more data.  Implies an
Advance(BufferSize()).
```

<a id="sym-297258"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32Fallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 627 · prototype

```
int64_t google::protobuf::io::CodedInputStream::ReadVarint32Fallback(uint32_t first_byte_or_zero)
```

Комментарий исходника

```
When parsing varints, we optimize for the common case of small values, and
then optimize for the case when the varint fits within the current buffer
piece. The Fallback method is used when we can't use the one-byte
optimization. The Slow method is yet another fallback when the buffer is
not large enough. Making the slow path out-of-line speeds up the common
case by 10-15%. The slow path is fairly uncommon: it only triggers when a
message crosses multiple buffers.  Note: ReadVarint32Fallback() and
ReadVarint64Fallback() are called frequently and generally not inlined, so
they have been optimized to avoid "out" parameters.  The former returns -1
if it fails and the uint32_t it read otherwise.  The latter has a bool
indicating success or failure as part of its return type.
```

<a id="sym-297259"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 628 · prototype

```
int google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntFallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-297260"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64Fallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 629 · prototype

```
std::pair<uint64_t,bool> google::protobuf::io::CodedInputStream::ReadVarint64Fallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-297261"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32Slow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 630 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint32Slow(uint32_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-297262"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64Slow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 631 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint64Slow(uint64_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-297263"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 632 · prototype

```
int google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-297264"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32Fallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 633 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32Fallback(uint32_t * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1397](symbols-0298.md#sym-297375)

<a id="sym-297265"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64Fallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 634 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64Fallback(uint64_t * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-0298.md#sym-297376)

<a id="sym-297266"></a>

## google::protobuf::io::CodedInputStream::ReadTagFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 639 · prototype

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagFallback(uint32_t first_byte_or_zero)
```

Комментарий исходника

```
Fallback/slow methods for reading tags. These do not update last_tag_,
but will set legitimate_message_end_ if we are at the end of the input
stream.
```

<a id="sym-297267"></a>

## google::protobuf::io::CodedInputStream::ReadTagSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 640 · prototype

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-297268"></a>

## google::protobuf::io::CodedInputStream::ReadStringFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 641 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadStringFallback(std::string * buffer,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297269"></a>

## google::protobuf::io::CodedInputStream::BufferSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 644 · prototype

```
int google::protobuf::io::CodedInputStream::BufferSize() const
```

[Разбор связанной реализации](symbols-0298.md#sym-297394)

Комментарий исходника

```
Return the size of the buffer.
```

<a id="sym-297270"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 665 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(ZeroCopyOutputStream * stream,bool deterministic,uint8_t ** pp)
```

AST · строки 665–671

```
667 Инициализирует — : end_(buffer_), stream_(stream), is_serialization_deterministic_(deterministic)
670 Записывает в *pp значение buffer_
```

<a id="sym-297271"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 676 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(void * data,int size,bool deterministic)
```

AST · строки 676–680

```
677 Инициализирует — : end_(static_cast<uint8_t*>(data) + size), buffer_end_(nullptr), stream_(nullptr), is_serialization_deterministic_(deterministic)
680 Пустое тело функции.
```

<a id="sym-297272"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 683 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(void * data,int size,ZeroCopyOutputStream * stream,bool deterministic,uint8_t ** pp)
```

AST · строки 683–687

```
685 Инициализирует — : stream_(stream), is_serialization_deterministic_(deterministic)
686 Записывает в *pp значение SetInitialBuffer(data, size)
```

<a id="sym-297273"></a>

## google::protobuf::io::EpsCopyOutputStream::Trim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 691 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Trim(uint8_t * ptr)
```

Комментарий исходника

```
Flush everything that's written into the underlying ZeroCopyOutputStream
and trims the underlying stream to the location of ptr.
```

<a id="sym-297274"></a>

## google::protobuf::io::EpsCopyOutputStream::EnsureSpace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 696 · function

```
PROTOBUF_NODISCARD uint8_t * google::protobuf::io::EpsCopyOutputStream::EnsureSpace(uint8_t * ptr)
```

AST · строки 696–701

```
697 Если (PROTOBUF_PREDICT_FALSE(ptr >= end_))
698   Возвращает EnsureSpaceFallback(ptr)
700 Возвращает ptr
```

<a id="sym-297275"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 703 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRaw(const void * data,int size,uint8_t * ptr)
```

AST · строки 703–709

```
704 Если (PROTOBUF_PREDICT_FALSE(end_ - ptr < size))
705   Возвращает WriteRawFallback(data, size, ptr)
707 Вызывает std::memcpy(ptr, data, size)
708 Возвращает ptr + size
```

<a id="sym-297276"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 717 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawMaybeAliased(const void * data,int size,uint8_t * ptr)
```

AST · строки 717–723

```
718 Если (aliasing_enabled_)
719   Возвращает WriteAliasedRaw(data, size, ptr)
720 Иначе
721   Возвращает WriteRaw(data, size, ptr)
```

<a id="sym-297277"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 729 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliased(uint32_t num,const std::string & s,uint8_t * ptr)
```

AST · строки 729–740

```
731 Объявляет — std::ptrdiff_t size = s.size();
732 Если (PROTOBUF_PREDICT_FALSE( size >= 128 || end_ - ptr + 16 - TagSize(num << 3) - 1 < size))
734   Возвращает WriteStringMaybeAliasedOutline(num, s, ptr)
736 Записывает в ptr значение UnsafeVarint((num << 3) | 2, ptr)
737 Записывает в *ptr++ значение static_cast<uint8_t>(size)
738 Вызывает std::memcpy(ptr, s.data(), size)
739 Возвращает ptr + size
```

<a id="sym-297278"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteBytesMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 741 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteBytesMaybeAliased(uint32_t num,const std::string & s,uint8_t * ptr)
```

Возвращает результат WriteStringMaybeAliased с аргументами num, s, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает WriteStringMaybeAliased(num, s, ptr)
```

<a id="sym-297279"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 747 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteString(uint32_t num,const T & s,uint8_t * ptr)
```

AST · строки 747–758

```
749 Объявляет — std::ptrdiff_t size = s.size();
750 Если (PROTOBUF_PREDICT_FALSE( size >= 128 || end_ - ptr + 16 - TagSize(num << 3) - 1 < size))
752   Возвращает WriteStringOutline(num, s, ptr)
754 Записывает в ptr значение UnsafeVarint((num << 3) | 2, ptr)
755 Записывает в *ptr++ значение static_cast<uint8_t>(size)
756 Вызывает std::memcpy(ptr, s.data(), size)
757 Возвращает ptr + size
```

<a id="sym-297280"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 763 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteBytes(uint32_t num,const T & s,uint8_t * ptr)
```

Возвращает результат WriteString с аргументами num, s, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–765

```
764 Возвращает WriteString(num, s, ptr)
```

<a id="sym-297281"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteInt32Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 768 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-297282"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteUInt32Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 773 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteUInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает WriteVarintPacked(num, r, size, ptr, Encode32)
```

<a id="sym-297283"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteSInt32Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 778 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteSInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, ZigZagEncode32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает WriteVarintPacked(num, r, size, ptr, ZigZagEncode32)
```

<a id="sym-297284"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteInt64Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 783 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-297285"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteUInt64Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 788 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteUInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–791

```
790 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-297286"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteSInt64Packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 793 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteSInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, ZigZagEncode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает WriteVarintPacked(num, r, size, ptr, ZigZagEncode64)
```

<a id="sym-297287"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteEnumPacked

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 798 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteEnumPacked(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-297288"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteFixedPacked

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 804 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteFixedPacked(int num,const T & r,uint8_t * ptr)
```

AST · строки 804–812

```
806 Записывает в ptr значение EnsureSpace(ptr)
807 Объявляет — constexpr auto element_size = sizeof(typename T::value_type);
808 Объявляет — auto size = r.size() * element_size;
809 Записывает в ptr значение WriteLengthDelim(num, size, ptr)
810 Возвращает WriteRawLittleEndian<element_size>(r.data(), static_cast<int>(size), ptr)
```

<a id="sym-297289"></a>

## google::protobuf::io::EpsCopyOutputStream::HadError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 816 · function

```
bool google::protobuf::io::EpsCopyOutputStream::HadError() const
```

AST · строки 816–816

```
816 Возвращает had_error_
```

<a id="sym-297290"></a>

## google::protobuf::io::EpsCopyOutputStream::EnableAliasing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 827 · prototype

```
void google::protobuf::io::EpsCopyOutputStream::EnableAliasing(bool enabled)
```

Комментарий исходника

```
Instructs the EpsCopyOutputStream to allow the underlying
ZeroCopyOutputStream to hold pointers to the original structure instead of
copying, if it supports it (i.e. output->AllowsAliasing() is true).  If the
underlying stream does not support aliasing, then enabling it has no
affect.  For now, this only affects the behavior of
WriteRawMaybeAliased().

NOTE: It is caller's responsibility to ensure that the chunk of memory
remains live until all of the data has been consumed from the stream.
```

<a id="sym-297291"></a>

## google::protobuf::io::EpsCopyOutputStream::SetSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 830 · function

```
void google::protobuf::io::EpsCopyOutputStream::SetSerializationDeterministic(bool value)
```

Выполняет присваивание is_serialization_deterministic_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 830–832

```
831 Записывает в is_serialization_deterministic_ значение value
```

<a id="sym-297292"></a>

## google::protobuf::io::EpsCopyOutputStream::IsSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 835 · function

```
bool google::protobuf::io::EpsCopyOutputStream::IsSerializationDeterministic() const
```

AST · строки 835–837

```
836 Возвращает is_serialization_deterministic_
```

<a id="sym-297293"></a>

## google::protobuf::io::EpsCopyOutputStream::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 841 · prototype

```
int64_t google::protobuf::io::EpsCopyOutputStream::ByteCount(uint8_t * ptr) const
```

Комментарий исходника

```
The number of bytes written to the stream at position ptr, relative to the
stream's overall position.
```

<a id="sym-297294"></a>

## google::protobuf::io::EpsCopyOutputStream::EnsureSpaceFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 854 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::EnsureSpaceFallback(uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 698](symbols-0298.md#sym-297274)

<a id="sym-297295"></a>

## google::protobuf::io::EpsCopyOutputStream::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 855 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-297296"></a>

## google::protobuf::io::EpsCopyOutputStream::Flush

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 856 · prototype

```
int google::protobuf::io::EpsCopyOutputStream::Flush(uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-297297"></a>

## google::protobuf::io::EpsCopyOutputStream::GetSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 857 · function

```
std::ptrdiff_t google::protobuf::io::EpsCopyOutputStream::GetSize(uint8_t * ptr) const
```

AST · строки 857–860

```
858 Вызывает GOOGLE_DCHECK(ptr <= end_ + kSlopBytes)
859 Возвращает end_ + kSlopBytes - ptr
```

<a id="sym-297298"></a>

## google::protobuf::io::EpsCopyOutputStream::Error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 862 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Error()
```

AST · строки 862–867

```
863 Записывает в had_error_ значение true
865 Записывает в end_ значение buffer_ + kSlopBytes
866 Возвращает buffer_
```

<a id="sym-297299"></a>

## google::protobuf::io::EpsCopyOutputStream::TagSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 869 · function

```
int google::protobuf::io::EpsCopyOutputStream::TagSize(uint32_t tag)
```

AST · строки 869–875

```
870 Возвращает (tag < (1 << 7)) ? 1 : (tag < (1 << 14)) ? 2 : (tag < (1 << 21)) ? 3 : (tag < (1 << 28)) ? 4 : 5
```

<a id="sym-297300"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 877 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteTag(uint32_t num,uint32_t wt,uint8_t * ptr)
```

AST · строки 877–881

```
879 Вызывает GOOGLE_DCHECK(ptr < end_)
880 Возвращает UnsafeVarint((num << 3) | wt, ptr)
```

<a id="sym-297301"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteLengthDelim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 883 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteLengthDelim(int num,uint32_t size,uint8_t * ptr)
```

AST · строки 883–887

```
885 Записывает в ptr значение WriteTag(num, 2, ptr)
886 Возвращает UnsafeWriteSize(size, ptr)
```

<a id="sym-297302"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 889 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawFallback(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 705](symbols-0298.md#sym-297275)

<a id="sym-297303"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteAliasedRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 891 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteAliasedRaw(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 719](symbols-0298.md#sym-297276)

<a id="sym-297304"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliasedOutline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 893 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliasedOutline(uint32_t num,const std::string & s,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 734](symbols-0298.md#sym-297277)

<a id="sym-297305"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringOutline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 895 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringOutline(uint32_t num,const std::string & s,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 752](symbols-0298.md#sym-297279)

<a id="sym-297306"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteVarintPacked

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 898 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteVarintPacked(int num,const T & r,int size,uint8_t * ptr,const E & encode)
```

AST · строки 898–910

```
901 Записывает в ptr значение EnsureSpace(ptr)
902 Записывает в ptr значение WriteLengthDelim(num, size, ptr)
903 Объявляет — auto it = r.data();
904 Объявляет — auto end = it + r.size();
905 Тело цикла — do
906   Записывает в ptr значение EnsureSpace(ptr)
907   Записывает в ptr значение UnsafeVarint(encode(*it++), ptr)
905 Условие продолжения — (it < end)
909 Возвращает ptr
```

<a id="sym-297307"></a>

## google::protobuf::io::EpsCopyOutputStream::Encode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 912 · function

```
uint32_t google::protobuf::io::EpsCopyOutputStream::Encode32(uint32_t v)
```

AST · строки 912–912

```
912 Возвращает v
```

<a id="sym-297308"></a>

## google::protobuf::io::EpsCopyOutputStream::Encode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 913 · function

```
uint64_t google::protobuf::io::EpsCopyOutputStream::Encode64(uint64_t v)
```

AST · строки 913–913

```
913 Возвращает v
```

<a id="sym-297309"></a>

## google::protobuf::io::EpsCopyOutputStream::ZigZagEncode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 914 · function

```
uint32_t google::protobuf::io::EpsCopyOutputStream::ZigZagEncode32(int32_t v)
```

AST · строки 914–916

```
915 Возвращает (static_cast<uint32_t>(v) << 1) ^ static_cast<uint32_t>(v >> 31)
```

<a id="sym-297310"></a>

## google::protobuf::io::EpsCopyOutputStream::ZigZagEncode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 917 · function

```
uint64_t google::protobuf::io::EpsCopyOutputStream::ZigZagEncode64(int64_t v)
```

AST · строки 917–919

```
918 Возвращает (static_cast<uint64_t>(v) << 1) ^ static_cast<uint64_t>(v >> 63)
```

<a id="sym-297311"></a>

## google::protobuf::io::EpsCopyOutputStream::UnsafeVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 922 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::UnsafeVarint(T value,uint8_t * ptr)
```

AST · строки 922–945

```
923 Операция — static_assert(std::is_unsigned<T>::value, "Varint serialization must be unsigned");
925 Записывает в ptr[0] значение static_cast<uint8_t>(value)
926 Если (value < 0x80)
927   Возвращает ptr + 1
930 Обновляет ptr[0] операцией |= с static_cast<uint8_t>(0x80)
931 Обновляет value операцией >>= с 7
932 Записывает в ptr[1] значение static_cast<uint8_t>(value)
933 Если (value < 0x80)
934   Возвращает ptr + 2
936 Обновляет ptr операцией += с 2
937 Тело цикла — do
939   Обновляет ptr[-1] операцией |= с static_cast<uint8_t>(0x80)
940   Обновляет value операцией >>= с 7
941   Записывает в *ptr значение static_cast<uint8_t>(value)
942   Операция — ++ptr
937 Условие продолжения — (value >= 0x80)
944 Возвращает ptr
```

<a id="sym-297312"></a>

## google::protobuf::io::EpsCopyOutputStream::UnsafeWriteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 947 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::UnsafeWriteSize(uint32_t value,uint8_t * ptr)
```

AST · строки 947–956

```
949 Цикл с условием — while (PROTOBUF_PREDICT_FALSE(value >= 0x80))
950   Записывает в *ptr значение static_cast<uint8_t>(value | 0x80)
951   Обновляет value операцией >>= с 7
952   Операция — ++ptr
954 Записывает в *ptr++ значение static_cast<uint8_t>(value)
955 Возвращает ptr
```

<a id="sym-297313"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 959 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0298.md#sym-297321) · [вариант 2](symbols-0298.md#sym-297322) · [вариант 3](symbols-0298.md#sym-297323)

<a id="sym-297314"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 961 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian32(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1010](symbols-0298.md#sym-297322)

<a id="sym-297315"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 962 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian64(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-0298.md#sym-297323)

<a id="sym-297316"></a>

## google::protobuf::io::EpsCopyOutputStream::SetInitialBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 969 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::SetInitialBuffer(void * data,int size)
```

AST · строки 969–980

```
970 Объявляет — auto ptr = static_cast<uint8_t*>(data);
971 Если (size > kSlopBytes)
972   Записывает в end_ значение ptr + size - kSlopBytes
973   Записывает в buffer_end_ значение nullptr
974   Возвращает ptr
975 Иначе
976   Записывает в end_ значение buffer_ + size
977   Записывает в buffer_end_ значение ptr
978   Возвращает buffer_
```

<a id="sym-297317"></a>

## google::protobuf::io::EpsCopyOutputStream::FlushAndResetBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 985 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::FlushAndResetBuffer(uint8_t *)
```

Комментарий исходника

```
Needed by CodedOutputStream HadError. HadError needs to flush the patch
buffers to ensure there is no error as of yet.
```

<a id="sym-297318"></a>

## google::protobuf::io::EpsCopyOutputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 990 · prototype

```
bool google::protobuf::io::EpsCopyOutputStream::Skip(int count,uint8_t ** pp)
```

Комментарий исходника

```
The following functions mimic the old CodedOutputStream behavior as close
as possible. They flush the current state to the stream, behave as
the old CodedOutputStream and then return to normal operation.
```

<a id="sym-297319"></a>

## google::protobuf::io::EpsCopyOutputStream::GetDirectBufferPointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 991 · prototype

```
bool google::protobuf::io::EpsCopyOutputStream::GetDirectBufferPointer(void ** data,int * size,uint8_t ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-297320"></a>

## google::protobuf::io::EpsCopyOutputStream::GetDirectBufferForNBytesAndAdvance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 992 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::GetDirectBufferForNBytesAndAdvance(int size,uint8_t ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-297321"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 998 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Возвращает результат WriteRaw с аргументами data, size, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 998–1002

```
1001 Возвращает WriteRaw(data, size, ptr)
```

<a id="sym-297322"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1004 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Границы Ctags · строки 1004–1012

```
1007 Ветка препроцессора — #ifdef PROTOBUF_LITTLE_ENDIAN
1008   Возвращает WriteRaw(data, size, ptr)
1009   Ветка препроцессора — #else
1010     Возвращает WriteRawLittleEndian32(data, size, ptr)
```

<a id="sym-297323"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1014 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Границы Ctags · строки 1014–1022

```
1017 Ветка препроцессора — #ifdef PROTOBUF_LITTLE_ENDIAN
1018   Возвращает WriteRaw(data, size, ptr)
1019   Ветка препроцессора — #else
1020     Возвращает WriteRawLittleEndian64(data, size, ptr)
```

<a id="sym-297324"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1076 · prototype

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream)
```

[Разбор связанной реализации](symbols-0298.md#sym-297399)

<a id="sym-297325"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1083 · prototype

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream,bool eager_init)
```

[Разбор связанной реализации](symbols-0298.md#sym-297400)

<a id="sym-297326"></a>

## google::protobuf::io::CodedOutputStream::~CodedOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1087 · prototype

```
google::protobuf::io::CodedOutputStream::~CodedOutputStream()
```

Комментарий исходника

```
Destroy the CodedOutputStream and position the underlying
ZeroCopyOutputStream immediately after the last byte written.
```

<a id="sym-297327"></a>

## google::protobuf::io::CodedOutputStream::HadError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1092 · function

```
bool google::protobuf::io::CodedOutputStream::HadError()
```

AST · строки 1092–1096

```
1093 Записывает в cur_ значение impl_.FlushAndResetBuffer(cur_)
1094 Вызывает GOOGLE_DCHECK(cur_)
1095 Возвращает impl_.HadError()
```

<a id="sym-297328"></a>

## google::protobuf::io::CodedOutputStream::Trim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1103 · function

```
void google::protobuf::io::CodedOutputStream::Trim()
```

AST · строки 1103–1103

```
1103 Записывает в cur_ значение impl_.Trim(cur_)
```

<a id="sym-297329"></a>

## google::protobuf::io::CodedOutputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1111 · function

```
bool google::protobuf::io::CodedOutputStream::Skip(int count)
```

Возвращает результат impl_.Skip с аргументами count, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1111

```
1111 Возвращает impl_.Skip(count, &cur_)
```

<a id="sym-297330"></a>

## google::protobuf::io::CodedOutputStream::GetDirectBufferPointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1121 · function

```
bool google::protobuf::io::CodedOutputStream::GetDirectBufferPointer(void ** data,int * size)
```

Возвращает результат impl_.GetDirectBufferPointer с аргументами data, size, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1123

```
1122 Возвращает impl_.GetDirectBufferPointer(data, size, &cur_)
```

<a id="sym-297331"></a>

## google::protobuf::io::CodedOutputStream::GetDirectBufferForNBytesAndAdvance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1132 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::GetDirectBufferForNBytesAndAdvance(int size)
```

Возвращает результат impl_.GetDirectBufferForNBytesAndAdvance с аргументами size, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1134

```
1133 Возвращает impl_.GetDirectBufferForNBytesAndAdvance(size, &cur_)
```

<a id="sym-297332"></a>

## google::protobuf::io::CodedOutputStream::WriteRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1137 · function

```
void google::protobuf::io::CodedOutputStream::WriteRaw(const void * buffer,int size)
```

AST · строки 1137–1139

```
1138 Записывает в cur_ значение impl_.WriteRaw(buffer, size, cur_)
```

<a id="sym-297333"></a>

## google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1142 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased(const void * data,int size)
```

[Разбор связанной реализации](symbols-0298.md#sym-297420)

Комментарий исходника

```
Like WriteRaw()  but will try to write aliased data if aliasing is
turned on.
```

<a id="sym-297334"></a>

## google::protobuf::io::CodedOutputStream::WriteRawToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1148 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteRawToArray(const void * buffer,int size,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297421)

Комментарий исходника

```
Like WriteRaw()  but writing directly to the target array.
This is _not_ inlined, as the compiler often optimizes memcpy into inline
copy loops. Since this gets called by every field with string or bytes
type, inlining may lead to a significant amount of code bloat, with only a
minor performance gain.
```

<a id="sym-297335"></a>

## google::protobuf::io::CodedOutputStream::WriteString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1152 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteString(const std::string & str)
```

[Разбор связанной реализации](symbols-0298.md#sym-297419)

Комментарий исходника

```
Equivalent to WriteRaw(str.data(), str.size()).
```

<a id="sym-297336"></a>

## google::protobuf::io::CodedOutputStream::WriteStringToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1154 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringToArray(const std::string & str,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297422)

Комментарий исходника

```
Like WriteString()  but writing directly to the target array.
```

<a id="sym-297337"></a>

## google::protobuf::io::CodedOutputStream::WriteStringWithSizeToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1156 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringWithSizeToArray(const std::string & str,uint8_t * target)
```

Комментарий исходника

```
Write the varint-encoded size of str followed by str.
```

<a id="sym-297338"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1161 · function

```
void google::protobuf::io::CodedOutputStream::WriteLittleEndian32(uint32_t value)
```

AST · строки 1161–1164

```
1162 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1163 Вызывает SetCur(WriteLittleEndian32ToArray(value, Cur()))
```

<a id="sym-297339"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1166 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray(uint32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297407)

Комментарий исходника

```
Like WriteLittleEndian32()  but writing directly to the target array.
```

<a id="sym-297340"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1168 · function

```
void google::protobuf::io::CodedOutputStream::WriteLittleEndian64(uint64_t value)
```

AST · строки 1168–1171

```
1169 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1170 Вызывает SetCur(WriteLittleEndian64ToArray(value, Cur()))
```

<a id="sym-297341"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1173 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray(uint64_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297408)

Комментарий исходника

```
Like WriteLittleEndian64()  but writing directly to the target array.
```

<a id="sym-297342"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1178 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint32(uint32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297409)

Комментарий исходника

```
Write an unsigned integer with Varint encoding.  Writing a 32-bit value
is equivalent to casting it to uint64_t and writing it as a 64-bit value,
but may be more efficient.
```

<a id="sym-297343"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1180 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArray(uint32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297402)

Комментарий исходника

```
Like WriteVarint32()  but writing directly to the target array.
```

<a id="sym-297344"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1183 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine(uint32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297403)

Комментарий исходника

```
Like WriteVarint32()  but writing directly to the target array, and with
the less common-case paths being out of line rather than inlined.
```

<a id="sym-297345"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1186 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint64(uint64_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297410)

Комментарий исходника

```
Write an unsigned integer with Varint encoding.
```

<a id="sym-297346"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1188 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint64ToArray(uint64_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297404)

Комментарий исходника

```
Like WriteVarint64()  but writing directly to the target array.
```

<a id="sym-297347"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1192 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended(int32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297405)

Комментарий исходника

```
Equivalent to WriteVarint32() except when the value is negative,
in which case it must be sign-extended to a full 10 bytes.
```

<a id="sym-297348"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1194 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray(int32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-0298.md#sym-297406)

Комментарий исходника

```
Like WriteVarint32SignExtended()  but writing directly to the target array.
```

<a id="sym-297349"></a>

## google::protobuf::io::CodedOutputStream::WriteTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1202 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteTag(uint32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297411)

Комментарий исходника

```
This is identical to WriteVarint32(), but optimized for writing tags.
In particular, if the input is a compile-time constant, this method
compiles down to a couple instructions.
Always inline because otherwise the aforementioned optimization can't work,
but GCC by default doesn't want to inline this.
```

<a id="sym-297350"></a>

## google::protobuf::io::CodedOutputStream::WriteTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1205 · prototype

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::CodedOutputStream::WriteTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-297351"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1208 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32(uint32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297413)

Комментарий исходника

```
Returns the number of bytes needed to encode the given value as a varint.
```

<a id="sym-297352"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1210 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64(uint64_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297415)

Комментарий исходника

```
Returns the number of bytes needed to encode the given value as a varint.
```

<a id="sym-297353"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtended

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1213 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtended(int32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297417)

Комментарий исходника

```
If negative, 10 bytes.  Otherwise, same as VarintSize32().
```

<a id="sym-297354"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32PlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1216 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32PlusOne(uint32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297414)

Комментарий исходника

```
Same as above, plus one.  The additional one comes at no compute cost.
```

<a id="sym-297355"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64PlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1217 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64PlusOne(uint64_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297416)

<a id="sym-297356"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1218 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-0298.md#sym-297418)

<a id="sym-297357"></a>

## google::protobuf::io::CodedOutputStream::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1231 · function

```
int google::protobuf::io::CodedOutputStream::ByteCount() const
```

AST · строки 1231–1233

```
1232 Возвращает static_cast<int>(impl_.ByteCount(cur_) - start_count_)
```

<a id="sym-297358"></a>

## google::protobuf::io::CodedOutputStream::EnableAliasing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1244 · function

```
void google::protobuf::io::CodedOutputStream::EnableAliasing(bool enabled)
```

Передаёт управление impl_.EnableAliasing с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 1244–1244

```
1244 Вызывает impl_.EnableAliasing(enabled)
```

<a id="sym-297359"></a>

## google::protobuf::io::CodedOutputStream::SetSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1267 · function

```
void google::protobuf::io::CodedOutputStream::SetSerializationDeterministic(bool value)
```

Передаёт управление impl_.SetSerializationDeterministic с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1267–1269

```
1268 Вызывает impl_.SetSerializationDeterministic(value)
```

<a id="sym-297360"></a>

## google::protobuf::io::CodedOutputStream::IsSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1272 · function

```
bool google::protobuf::io::CodedOutputStream::IsSerializationDeterministic() const
```

Возвращает результат impl_.IsSerializationDeterministic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1272–1274

```
1273 Возвращает impl_.IsSerializationDeterministic()
```

<a id="sym-297361"></a>

## google::protobuf::io::CodedOutputStream::IsDefaultSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1276 · function

```
bool google::protobuf::io::CodedOutputStream::IsDefaultSerializationDeterministic()
```

AST · строки 1276–1279

```
1277 Возвращает default_serialization_deterministic_.load( std::memory_order_relaxed) != 0
```

<a id="sym-297362"></a>

## google::protobuf::io::CodedOutputStream::Serialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1282 · prototype

```
void google::protobuf::io::CodedOutputStream::Serialize(const Func & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-297363"></a>

## google::protobuf::io::CodedOutputStream::Cur

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1284 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::Cur() const
```

AST · строки 1284–1284

```
1284 Возвращает cur_
```

<a id="sym-297364"></a>

## google::protobuf::io::CodedOutputStream::SetCur

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1285 · function

```
void google::protobuf::io::CodedOutputStream::SetCur(uint8_t * ptr)
```

Выполняет присваивание cur_ из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1285–1285

```
1285 Записывает в cur_ значение ptr
```

<a id="sym-297365"></a>

## google::protobuf::io::CodedOutputStream::EpsCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1286 · function

```
EpsCopyOutputStream * google::protobuf::io::CodedOutputStream::EpsCopy()
```

Применяет унарный оператор & к impl_ и возвращает результат.

AST · строки 1286–1286

```
1286 Возвращает &impl_
```

<a id="sym-297366"></a>

## google::protobuf::io::CodedOutputStream::InitEagerly

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1290 · prototype

```
void google::protobuf::io::CodedOutputStream::InitEagerly(Stream * stream)
```

[Разбор связанной реализации](symbols-0298.md#sym-297401)

<a id="sym-297367"></a>

## google::protobuf::io::CodedOutputStream::SetDefaultSerializationDeterministic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1305 · function

```
void google::protobuf::io::CodedOutputStream::SetDefaultSerializationDeterministic()
```

Передаёт управление default_serialization_deterministic_.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1307

```
1306 Вызывает default_serialization_deterministic_.store(true, std::memory_order_relaxed)
```

<a id="sym-297368"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLineHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1309 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLineHelper(uint32_t value,uint8_t * target)
```

Комментарий исходника

```
REQUIRES: value >= 0x80, and that (value & 7f) has been written to *target.
```

<a id="sym-297369"></a>

## google::protobuf::io::CodedOutputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1311 · prototype

```
google::protobuf::io::CodedOutputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CodedOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297370"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1318 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarint32(uint32_t * value)
```

AST · строки 1318–1331

```
1319 Объявляет — uint32_t v = 0;
1320 Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_))
1321   Записывает в v значение *buffer_
1322   Если (v < 0x80)
1323     Записывает в *value значение v
1324     Вызывает Advance(1)
1325     Возвращает true
1328 Объявляет — int64_t result = ReadVarint32Fallback(v);
1329 Записывает в *value значение static_cast<uint32_t>(result)
1330 Возвращает result >= 0
```

<a id="sym-297371"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1333 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarint64(uint64_t * value)
```

AST · строки 1333–1342

```
1334 Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_) && *buffer_ < 0x80)
1335   Записывает в *value значение *buffer_
1336   Вызывает Advance(1)
1337   Возвращает true
1339 Объявляет — std::pair<uint64_t, bool> p = ReadVarint64Fallback();
1340 Записывает в *value значение p.first
1341 Возвращает p.second
```

<a id="sym-297372"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1344 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt(int * value)
```

AST · строки 1344–1355

```
1345 Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_))
1346   Объявляет — int v = *buffer_;
1347   Если (v < 0x80)
1348     Записывает в *value значение v
1349     Вызывает Advance(1)
1350     Возвращает true
1353 Записывает в *value значение ReadVarintSizeAsIntFallback()
1354 Возвращает *value >= 0
```

<a id="sym-297373"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1358 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray(const uint8_t * buffer,uint32_t * value)
```

AST · строки 1358–1370

```
1360 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1361   Вызывает memcpy(value, buffer, sizeof(*value))
1362   Возвращает buffer + sizeof(*value)
1363   Ветка препроцессора — #else
1364     Записывает в *value значение (static_cast<uint32_t>(buffer[0])) | (static_cast<uint32_t>(buffer[1]) << 8) | (static_cast<uint32_t>(buffer[2]) << 16) | (static_cast<uint32_t>(buffer[3]) << 24)
1368     Возвращает buffer + sizeof(*value)
```

<a id="sym-297374"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1372 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray(const uint8_t * buffer,uint64_t * value)
```

AST · строки 1372–1389

```
1374 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1375   Вызывает memcpy(value, buffer, sizeof(*value))
1376   Возвращает buffer + sizeof(*value)
1377   Ветка препроцессора — #else
1378     Объявляет — uint32_t part0 = (static_cast<uint32_t>(buffer[0])) | (static_cast<uint32_t>(buffer[1]) << 8) | (static_cast<uint32_t>(buffer[2]) << 16) | (static_cast<uint32_t>(buffer[3]) << 24);
1382     Объявляет — uint32_t part1 = (static_cast<uint32_t>(buffer[4])) | (static_cast<uint32_t>(buffer[5]) << 8) | (static_cast<uint32_t>(buffer[6]) << 16) | (static_cast<uint32_t>(buffer[7]) << 24);
1386     Записывает в *value значение static_cast<uint64_t>(part0) | (static_cast<uint64_t>(part1) << 32)
1387     Возвращает buffer + sizeof(*value)
```

<a id="sym-297375"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1391 · function

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32(uint32_t * value)
```

AST · строки 1391–1402

```
1392 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1393   Если (PROTOBUF_PREDICT_TRUE(BufferSize() >= static_cast<int>(sizeof(*value))))
1394     Записывает в buffer_ значение ReadLittleEndian32FromArray(buffer_, value)
1395     Возвращает true
1396   Иначе
1397     Возвращает ReadLittleEndian32Fallback(value)
1399   Ветка препроцессора — #else
1400     Возвращает ReadLittleEndian32Fallback(value)
```

<a id="sym-297376"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1404 · function

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64(uint64_t * value)
```

AST · строки 1404–1415

```
1405 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1406   Если (PROTOBUF_PREDICT_TRUE(BufferSize() >= static_cast<int>(sizeof(*value))))
1407     Записывает в buffer_ значение ReadLittleEndian64FromArray(buffer_, value)
1408     Возвращает true
1409   Иначе
1410     Возвращает ReadLittleEndian64Fallback(value)
1412   Ветка препроцессора — #else
1413     Возвращает ReadLittleEndian64Fallback(value)
```

<a id="sym-297377"></a>

## google::protobuf::io::CodedInputStream::ReadTagNoLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1417 · function

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagNoLastTag()
```

AST · строки 1417–1428

```
1418 Объявляет — uint32_t v = 0;
1419 Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_))
1420   Записывает в v значение *buffer_
1421   Если (v < 0x80)
1422     Вызывает Advance(1)
1423     Возвращает v
1426 Записывает в v значение ReadTagFallback(v)
1427 Возвращает v
```

<a id="sym-297378"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1430 · function

```
std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag(uint32_t cutoff)
```

AST · строки 1430–1468

```
1435 Объявляет — uint32_t first_byte_or_zero = 0;
1436 Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_))
1440   Записывает в first_byte_or_zero значение buffer_[0]
1441   Если (static_cast<int8_t>(buffer_[0]) > 0)
1442     Объявляет — const uint32_t kMax1ByteVarint = 0x7f;
1443     Объявляет — uint32_t tag = buffer_[0];
1444     Вызывает Advance(1)
1445     Возвращает std::make_pair(tag, cutoff >= kMax1ByteVarint || tag <= cutoff)
1450   Если (cutoff >= 0x80 && PROTOBUF_PREDICT_TRUE(buffer_ + 1 < buffer_end_) && PROTOBUF_PREDICT_TRUE((buffer_[0] & ~buffer_[1]) >= 0x80))
1452     Объявляет — const uint32_t kMax2ByteVarint = (0x7f << 7) + 0x7f;
1453     Объявляет — uint32_t tag = (1u << 7) * buffer_[1] + (buffer_[0] - 0x80);
1454     Вызывает Advance(2)
1461     Объявляет — bool at_or_below_cutoff = cutoff >= kMax2ByteVarint || tag <= cutoff;
1462     Возвращает std::make_pair(tag, at_or_below_cutoff)
1466 Объявляет — const uint32_t tag = ReadTagFallback(first_byte_or_zero);
1467 Возвращает std::make_pair(tag, static_cast<uint32_t>(tag - 1) < cutoff)
```

<a id="sym-297379"></a>

## google::protobuf::io::CodedInputStream::LastTagWas

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1470 · function

```
bool google::protobuf::io::CodedInputStream::LastTagWas(uint32_t expected)
```

Результат определяет оператор == для левого операнда last_tag_ и правого операнда expected.

AST · строки 1470–1472

```
1471 Возвращает last_tag_ == expected
```

<a id="sym-297380"></a>

## google::protobuf::io::CodedInputStream::ConsumedEntireMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1474 · function

```
bool google::protobuf::io::CodedInputStream::ConsumedEntireMessage()
```

AST · строки 1474–1476

```
1475 Возвращает legitimate_message_end_
```

<a id="sym-297381"></a>

## google::protobuf::io::CodedInputStream::ExpectTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1478 · function

```
bool google::protobuf::io::CodedInputStream::ExpectTag(uint32_t expected)
```

AST · строки 1478–1500

```
1479 Если (expected < (1 << 7))
1480   Если (PROTOBUF_PREDICT_TRUE(buffer_ < buffer_end_) && buffer_[0] == expected)
1482     Вызывает Advance(1)
1483     Возвращает true
1484   Иначе
1485     Возвращает false
1487 Иначе
1487   Если (expected < (1 << 14))
1488     Если (PROTOBUF_PREDICT_TRUE(BufferSize() >= 2) && buffer_[0] == static_cast<uint8_t>(expected | 0x80) && buffer_[1] == static_cast<uint8_t>(expected >> 7))
1491       Вызывает Advance(2)
1492       Возвращает true
1493     Иначе
1494       Возвращает false
1496   Иначе
1498     Возвращает false
```

<a id="sym-297382"></a>

## google::protobuf::io::CodedInputStream::ExpectTagFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1502 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ExpectTagFromArray(const uint8_t * buffer,uint32_t expected)
```

AST · строки 1502–1515

```
1504 Если (expected < (1 << 7))
1505   Если (buffer[0] == expected)
1506     Возвращает buffer + 1
1508 Иначе
1508   Если (expected < (1 << 14))
1509     Если (buffer[0] == static_cast<uint8_t>(expected | 0x80) && buffer[1] == static_cast<uint8_t>(expected >> 7))
1511       Возвращает buffer + 2
1514 Возвращает nullptr
```

<a id="sym-297383"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1517 · function

```
void google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline(const void ** data,int * size)
```

AST · строки 1517–1521

```
1519 Записывает в *data значение buffer_
1520 Записывает в *size значение static_cast<int>(buffer_end_ - buffer_)
```

<a id="sym-297384"></a>

## google::protobuf::io::CodedInputStream::ExpectAtEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1523 · function

```
bool google::protobuf::io::CodedInputStream::ExpectAtEnd()
```

AST · строки 1523–1535

```
1527 Если (buffer_ == buffer_end_ && ((buffer_size_after_limit_ != 0) || (total_bytes_read_ == current_limit_)))
1529   Записывает в last_tag_ значение 0
1530   Записывает в legitimate_message_end_ значение true
1531   Возвращает true
1532 Иначе
1533   Возвращает false
```

<a id="sym-297385"></a>

## google::protobuf::io::CodedInputStream::CurrentPosition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1537 · function

```
int google::protobuf::io::CodedInputStream::CurrentPosition() const
```

AST · строки 1537–1539

```
1538 Возвращает total_bytes_read_ - (BufferSize() + buffer_size_after_limit_)
```

<a id="sym-297386"></a>

## google::protobuf::io::CodedInputStream::Advance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1541 · function

```
void google::protobuf::io::CodedInputStream::Advance(int amount)
```

AST · строки 1541–1541

```
1541 Обновляет buffer_ операцией += с amount
```

<a id="sym-297387"></a>

## google::protobuf::io::CodedInputStream::SetRecursionLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1543 · function

```
void google::protobuf::io::CodedInputStream::SetRecursionLimit(int limit)
```

AST · строки 1543–1546

```
1544 Обновляет recursion_budget_ операцией += с limit - recursion_limit_
1545 Записывает в recursion_limit_ значение limit
```

<a id="sym-297388"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1548 · function

```
bool google::protobuf::io::CodedInputStream::IncrementRecursionDepth()
```

AST · строки 1548–1551

```
1549 Операция — --recursion_budget_
1550 Возвращает recursion_budget_ >= 0
```

<a id="sym-297389"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1553 · function

```
void google::protobuf::io::CodedInputStream::DecrementRecursionDepth()
```

AST · строки 1553–1555

```
1554 Если (recursion_budget_ < recursion_limit_)
1554   Операция — ++recursion_budget_
```

<a id="sym-297390"></a>

## google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1557 · function

```
void google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth()
```

AST · строки 1557–1560

```
1558 Вызывает assert(recursion_budget_ < recursion_limit_)
1559 Операция — ++recursion_budget_
```

<a id="sym-297391"></a>

## google::protobuf::io::CodedInputStream::SetExtensionRegistry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1562 · function

```
void google::protobuf::io::CodedInputStream::SetExtensionRegistry(const DescriptorPool * pool,MessageFactory * factory)
```

AST · строки 1562–1566

```
1564 Записывает в extension_pool_ значение pool
1565 Записывает в extension_factory_ значение factory
```

<a id="sym-297392"></a>

## google::protobuf::io::CodedInputStream::GetExtensionPool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1568 · function

```
const DescriptorPool * google::protobuf::io::CodedInputStream::GetExtensionPool()
```

AST · строки 1568–1570

```
1569 Возвращает extension_pool_
```

<a id="sym-297393"></a>

## google::protobuf::io::CodedInputStream::GetExtensionFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1572 · function

```
MessageFactory * google::protobuf::io::CodedInputStream::GetExtensionFactory()
```

AST · строки 1572–1574

```
1573 Возвращает extension_factory_
```

<a id="sym-297394"></a>

## google::protobuf::io::CodedInputStream::BufferSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1576 · function

```
int google::protobuf::io::CodedInputStream::BufferSize() const
```

AST · строки 1576–1578

```
1577 Возвращает static_cast<int>(buffer_end_ - buffer_)
```

<a id="sym-297395"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1580 · function

```
google::protobuf::io::CodedInputStream::CodedInputStream(ZeroCopyInputStream * input)
```

AST · строки 1580–1598

```
1581 Инициализирует — : buffer_(nullptr), buffer_end_(nullptr), input_(input), total_bytes_read_(0), overflow_bytes_(0), last_tag_(0), legitimate_message_end_(false), aliasing_enabled_(false), current_limit_(std::numeric_limits<int32_t>::max()), buffer_size_after_limit_(0), total_bytes_limit_(kDefaultTotalBytesLimit), recursion_budget_(default_recursion_limit_), recursion_limit_(default_recursion_limit_), extension_pool_(nullptr), extension_factory_(nullptr)
1597 Вызывает Refresh()
```

<a id="sym-297396"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1600 · function

```
google::protobuf::io::CodedInputStream::CodedInputStream(const uint8_t * buffer,int size)
```

AST · строки 1600–1618

```
1601 Инициализирует — : buffer_(buffer), buffer_end_(buffer + size), input_(nullptr), total_bytes_read_(size), overflow_bytes_(0), last_tag_(0), legitimate_message_end_(false), aliasing_enabled_(false), current_limit_(size), buffer_size_after_limit_(0), total_bytes_limit_(kDefaultTotalBytesLimit), recursion_budget_(default_recursion_limit_), recursion_limit_(default_recursion_limit_), extension_pool_(nullptr), extension_factory_(nullptr)
1615 Пустое тело функции.
```

<a id="sym-297397"></a>

## google::protobuf::io::CodedInputStream::IsFlat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1620 · function

```
bool google::protobuf::io::CodedInputStream::IsFlat() const
```

Результат определяет оператор == для левого операнда input_ и правого операнда nullptr.

AST · строки 1620–1620

```
1620 Возвращает input_ == nullptr
```

<a id="sym-297398"></a>

## google::protobuf::io::CodedInputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1622 · function

```
bool google::protobuf::io::CodedInputStream::Skip(int count)
```

AST · строки 1622–1634

```
1623 Если (count < 0)
1623   Возвращает false
1625 Объявляет — const int original_buffer_size = BufferSize();
1627 Если (count <= original_buffer_size)
1629   Вызывает Advance(count)
1630   Возвращает true
1633 Возвращает SkipFallback(count, original_buffer_size)
```

<a id="sym-297399"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1637 · function

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream)
```

AST · строки 1637–1641

```
1638 Инициализирует — : impl_(stream, IsDefaultSerializationDeterministic(), &cur_), start_count_(stream->ByteCount())
1640 Вызывает InitEagerly(stream)
```

<a id="sym-297400"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1644 · function

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream,bool eager_init)
```

AST · строки 1644–1650

```
1645 Инициализирует — : impl_(stream, IsDefaultSerializationDeterministic(), &cur_), start_count_(stream->ByteCount())
1647 Если (eager_init)
1648   Вызывает InitEagerly(stream)
```

<a id="sym-297401"></a>

## google::protobuf::io::CodedOutputStream::InitEagerly

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1653 · function

```
void google::protobuf::io::CodedOutputStream::InitEagerly(Stream * stream)
```

AST · строки 1653–1659

```
1654 Объявляет — void* data;
1655 Объявляет — int size;
1656 Если (PROTOBUF_PREDICT_TRUE(stream->Next(&data, &size) && size > 0))
1657   Записывает в cur_ значение impl_.SetInitialBuffer(data, size)
```

<a id="sym-297402"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1661 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArray(uint32_t value,uint8_t * target)
```

Возвращает результат EpsCopyOutputStream::UnsafeVarint с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1664

```
1663 Возвращает EpsCopyOutputStream::UnsafeVarint(value, target)
```

<a id="sym-297403"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1666 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine(uint32_t value,uint8_t * target)
```

AST · строки 1666–1674

```
1668 Записывает в target[0] значение static_cast<uint8_t>(value)
1669 Если (value < 0x80)
1670   Возвращает target + 1
1671 Иначе
1672   Возвращает WriteVarint32ToArrayOutOfLineHelper(value, target)
```

<a id="sym-297404"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1676 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint64ToArray(uint64_t value,uint8_t * target)
```

Возвращает результат EpsCopyOutputStream::UnsafeVarint с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1679

```
1678 Возвращает EpsCopyOutputStream::UnsafeVarint(value, target)
```

<a id="sym-297405"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1681 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended(int32_t value)
```

AST · строки 1681–1683

```
1682 Вызывает WriteVarint64(static_cast<uint64_t>(value))
```

<a id="sym-297406"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1685 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray(int32_t value,uint8_t * target)
```

AST · строки 1685–1688

```
1687 Возвращает WriteVarint64ToArray(static_cast<uint64_t>(value), target)
```

<a id="sym-297407"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1690 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray(uint32_t value,uint8_t * target)
```

AST · строки 1690–1701

```
1692 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1693   Вызывает memcpy(target, &value, sizeof(value))
1694   Ветка препроцессора — #else
1695     Записывает в target[0] значение static_cast<uint8_t>(value)
1696     Записывает в target[1] значение static_cast<uint8_t>(value >> 8)
1697     Записывает в target[2] значение static_cast<uint8_t>(value >> 16)
1698     Записывает в target[3] значение static_cast<uint8_t>(value >> 24)
1700 Возвращает target + sizeof(value)
```

<a id="sym-297408"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1703 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray(uint64_t value,uint8_t * target)
```

AST · строки 1703–1721

```
1705 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1706   Вызывает memcpy(target, &value, sizeof(value))
1707   Ветка препроцессора — #else
1708     Объявляет — uint32_t part0 = static_cast<uint32_t>(value);
1709     Объявляет — uint32_t part1 = static_cast<uint32_t>(value >> 32);
1711     Записывает в target[0] значение static_cast<uint8_t>(part0)
1712     Записывает в target[1] значение static_cast<uint8_t>(part0 >> 8)
1713     Записывает в target[2] значение static_cast<uint8_t>(part0 >> 16)
1714     Записывает в target[3] значение static_cast<uint8_t>(part0 >> 24)
1715     Записывает в target[4] значение static_cast<uint8_t>(part1)
1716     Записывает в target[5] значение static_cast<uint8_t>(part1 >> 8)
1717     Записывает в target[6] значение static_cast<uint8_t>(part1 >> 16)
1718     Записывает в target[7] значение static_cast<uint8_t>(part1 >> 24)
1720 Возвращает target + sizeof(value)
```

<a id="sym-297409"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1723 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint32(uint32_t value)
```

AST · строки 1723–1726

```
1724 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1725 Вызывает SetCur(WriteVarint32ToArray(value, Cur()))
```

<a id="sym-297410"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1728 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint64(uint64_t value)
```

AST · строки 1728–1731

```
1729 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1730 Вызывает SetCur(WriteVarint64ToArray(value, Cur()))
```

<a id="sym-297411"></a>

## google::protobuf::io::CodedOutputStream::WriteTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1733 · function

```
void google::protobuf::io::CodedOutputStream::WriteTag(uint32_t value)
```

Передаёт управление WriteVarint32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1733–1735

```
1734 Вызывает WriteVarint32(value)
```

<a id="sym-297412"></a>

## google::protobuf::io::CodedOutputStream::WriteTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1737 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат WriteVarint32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1740

```
1739 Возвращает WriteVarint32ToArray(value, target)
```

<a id="sym-297413"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1742 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32(uint32_t value)
```

AST · строки 1742–1750

```
1748 Объявляет — uint32_t log2value = Bits::Log2FloorNonZero(value | 0x1);
1749 Возвращает static_cast<size_t>((log2value * 9 + 73) / 64)
```

<a id="sym-297414"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32PlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1752 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32PlusOne(uint32_t value)
```

AST · строки 1752–1756

```
1754 Объявляет — uint32_t log2value = Bits::Log2FloorNonZero(value | 0x1);
1755 Возвращает static_cast<size_t>((log2value * 9 + 73 + 64) / 64)
```

<a id="sym-297415"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1758 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64(uint64_t value)
```

AST · строки 1758–1766

```
1764 Объявляет — uint32_t log2value = Bits::Log2FloorNonZero64(value | 0x1);
1765 Возвращает static_cast<size_t>((log2value * 9 + 73) / 64)
```

<a id="sym-297416"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64PlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1768 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64PlusOne(uint64_t value)
```

AST · строки 1768–1772

```
1770 Объявляет — uint32_t log2value = Bits::Log2FloorNonZero64(value | 0x1);
1771 Возвращает static_cast<size_t>((log2value * 9 + 73 + 64) / 64)
```

<a id="sym-297417"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtended

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1774 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtended(int32_t value)
```

AST · строки 1774–1776

```
1775 Возвращает VarintSize64(static_cast<uint64_t>(int64_t{value}))
```

<a id="sym-297418"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1778 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne(int32_t value)
```

AST · строки 1778–1781

```
1780 Возвращает VarintSize64PlusOne(static_cast<uint64_t>(int64_t{value}))
```

<a id="sym-297419"></a>

## google::protobuf::io::CodedOutputStream::WriteString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1783 · function

```
void google::protobuf::io::CodedOutputStream::WriteString(const std::string & str)
```

AST · строки 1783–1785

```
1784 Вызывает WriteRaw(str.data(), static_cast<int>(str.size()))
```

<a id="sym-297420"></a>

## google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1787 · function

```
void google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased(const void * data,int size)
```

AST · строки 1787–1790

```
1789 Записывает в cur_ значение impl_.WriteRawMaybeAliased(data, size, cur_)
```

<a id="sym-297421"></a>

## google::protobuf::io::CodedOutputStream::WriteRawToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1792 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteRawToArray(const void * data,int size,uint8_t * target)
```

AST · строки 1792–1796

```
1794 Вызывает memcpy(target, data, size)
1795 Возвращает target + size
```

<a id="sym-297422"></a>

## google::protobuf::io::CodedOutputStream::WriteStringToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/coded_stream.h, строка 1798 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringToArray(const std::string & str,uint8_t * target)
```

AST · строки 1798–1801

```
1800 Возвращает WriteRawToArray(str.data(), static_cast<int>(str.size()), target)
```

<a id="sym-297423"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 76 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipInputStream(ZeroCopyInputStream * sub_stream,Format format=AUTO,int buffer_size=-1)
```

Комментарий исходника

```
buffer_size and format may be -1 for default of 64kB and GZIP format
```

<a id="sym-297424"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~GzipInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 78 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~GzipInputStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-297425"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 81 · function

```
const char * google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorMessage() const
```

AST · строки 81–81

```
81 Возвращает zcontext_.msg
```

<a id="sym-297426"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 82 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorCode() const
```

AST · строки 82–82

```
82 Возвращает zerror_
```

<a id="sym-297427"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 85 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297428"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 86 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297429"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 87 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297430"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 88 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297431"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Inflate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 103 · prototype

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::Inflate(int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-297432"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::DoNextOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 104 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::DoNextOutput(const void ** data,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297433"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 106 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(GzipInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297434"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Options::Options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 137 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::Options::Options()
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается Options(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297435"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 141 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipOutputStream(ZeroCopyOutputStream * sub_stream)
```

Комментарий исходника

```
Create a GzipOutputStream with default options.
```

<a id="sym-297436"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 144 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GzipOutputStream(ZeroCopyOutputStream * sub_stream,const Options & options)
```

Комментарий исходника

```
Create a GzipOutputStream with the given options.
```

<a id="sym-297437"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~GzipOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 146 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~GzipOutputStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-297438"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 149 · function

```
const char * google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorMessage() const
```

AST · строки 149–149

```
149 Возвращает zcontext_.msg
```

<a id="sym-297439"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 150 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::ZlibErrorCode() const
```

AST · строки 150–150

```
150 Возвращает zerror_
```

<a id="sym-297440"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Flush

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 164 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Flush()
```

Комментарий исходника

```
Flushes data written so far to zipped data in the underlying stream.
It is the caller's responsibility to flush the underlying stream if
necessary.
Compression may be less efficient stopping and starting around flushes.
Returns true if no error.

Please ensure that block size is > 6. Here is an excerpt from the zlib
doc that explains why:

In the case of a Z_FULL_FLUSH or Z_SYNC_FLUSH, make sure that avail_out
is greater than six to avoid repeated flush markers due to
avail_out == 0 on return.
```

<a id="sym-297441"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 170 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close()
```

Комментарий исходника

```
Writes out all data and closes the gzip stream.
It is the caller's responsibility to close the underlying stream if
necessary.
Returns true if no error.
```

<a id="sym-297442"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 173 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-297443"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 174 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297444"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 175 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297445"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 189 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::Init(ZeroCopyOutputStream * sub_stream,const Options & options)
```

Комментарий исходника

```
Shared constructor code.
```

<a id="sym-297446"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Deflate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 194 · prototype

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::Deflate(int flush)
```

Комментарий исходника

```
Do some compression.
Takes zlib flush mode.
Returns zlib error code.
```

<a id="sym-297447"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/gzip_stream.h, строка 196 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(GzipOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297448"></a>

## google::protobuf::io::win32::fopen

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 67 · prototype

```
PROTOBUF_EXPORT FILE * google::protobuf::io::win32::fopen(const char * path,const char * mode)
```

[Одноимённые определения макроса](macros.md#macro-2289)

<a id="sym-297449"></a>

## google::protobuf::io::win32::access

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 68 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::access(const char * path,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-297450"></a>

## google::protobuf::io::win32::chdir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 69 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::chdir(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-297451"></a>

## google::protobuf::io::win32::close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 70 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::close(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-297452"></a>

## google::protobuf::io::win32::dup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 71 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::dup(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-297453"></a>

## google::protobuf::io::win32::dup2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 72 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::dup2(int fd1,int fd2)
```

Реализация для этой записи пока не установлена.

<a id="sym-297454"></a>

## google::protobuf::io::win32::mkdir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 73 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::mkdir(const char * path,int _mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-297455"></a>

## google::protobuf::io::win32::open

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 74 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::open(const char * path,int flags,int mode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-297456"></a>

## google::protobuf::io::win32::read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 75 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::read(int fd,void * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297457"></a>

## google::protobuf::io::win32::setmode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 76 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::setmode(int fd,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-297458"></a>

## google::protobuf::io::win32::stat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 77 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::stat(const char * path,struct _stat * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-297459"></a>

## google::protobuf::io::win32::write

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 78 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::write(int fd,const void * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297460"></a>

## google::protobuf::io::win32::testonly_utf8_to_winpath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 79 · prototype

```
PROTOBUF_EXPORT std::wstring google::protobuf::io::win32::testonly_utf8_to_winpath(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-297461"></a>

## google::protobuf::io::win32::ExpandWildcards

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 96 · prototype

```
PROTOBUF_EXPORT ExpandWildcardsResult google::protobuf::io::win32::ExpandWildcards(const std::string & path,std::function<void (const std::string &)> consume)
```

Комментарий исходника

```
Expand wildcards in a path pattern, feed the result to a consumer function.

`path` must be a valid, Windows-style path. It may be absolute, or relative
to the current working directory, and it may contain wildcards ("*" and "?")
in the last path segment. This function passes all matching file names to
`consume`. The resulting paths may not be absolute nor normalized.

The function returns a value from `ExpandWildcardsResult`.
```

<a id="sym-297462"></a>

## google::protobuf::io::win32::strings::wcs_to_mbs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 102 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::wcs_to_mbs(const wchar_t * s,std::string * out,bool outUtf8)
```

Комментарий исходника

```
Convert from UTF-16 to Active-Code-Page-encoded or to UTF-8-encoded text.
```

<a id="sym-297463"></a>

## google::protobuf::io::win32::strings::mbs_to_wcs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 106 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::mbs_to_wcs(const char * s,std::wstring * out,bool inUtf8)
```

Комментарий исходника

```
Convert from Active-Code-Page-encoded or UTF-8-encoded text to UTF-16.
```

<a id="sym-297464"></a>

## google::protobuf::io::win32::strings::utf8_to_wcs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 109 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::utf8_to_wcs(const char * input,std::wstring * out)
```

Комментарий исходника

```
Convert from UTF-8-encoded text to UTF-16.
```

<a id="sym-297465"></a>

## google::protobuf::io::win32::strings::wcs_to_utf8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/io_win32.h, строка 112 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::wcs_to_utf8(const wchar_t * input,std::string * out)
```

Комментарий исходника

```
Convert from UTF-16-encoded text to UTF-8.
```

<a id="sym-297466"></a>

## google::protobuf::io::AnnotationCollector::AddAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 64 · prototype

```
void google::protobuf::io::AnnotationCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297467"></a>

## google::protobuf::io::AnnotationCollector::AddAnnotationNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 70 · function

```
void google::protobuf::io::AnnotationCollector::AddAnnotationNew(Annotation &)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-297468"></a>

## google::protobuf::io::AnnotationCollector::~AnnotationCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 72 · function

```
google::protobuf::io::AnnotationCollector::~AnnotationCollector()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-297469"></a>

## google::protobuf::io::AnnotationProtoCollector::AnnotationProtoCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 83 · function

```
google::protobuf::io::AnnotationProtoCollector::AnnotationProtoCollector(AnnotationProto * annotation_proto)
```

AST · строки 83–84

```
84 Инициализирует — : annotation_proto_(annotation_proto)
84 Пустое тело функции.
```

<a id="sym-297470"></a>

## google::protobuf::io::AnnotationProtoCollector::AddAnnotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 87 · function

```
void google::protobuf::io::AnnotationProtoCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path)
```

AST · строки 87–98

```
90 Объявляет — typename AnnotationProto::Annotation* annotation = annotation_proto_->add_annotation();
92 Цикл — for (int i = 0; i < path.size(); ++i)
93   Вызывает annotation->add_path(path[i])
95 Вызывает annotation->set_source_file(file_path)
96 Вызывает annotation->set_begin(begin_offset)
97 Вызывает annotation->set_end(end_offset)
```

<a id="sym-297471"></a>

## google::protobuf::io::AnnotationProtoCollector::AddAnnotationNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 100 · function

```
void google::protobuf::io::AnnotationProtoCollector::AddAnnotationNew(Annotation & a)
```

AST · строки 100–105

```
101 Объявляет — auto* annotation = annotation_proto_->add_annotation();
102 Вызывает annotation->ParseFromString(a.second)
103 Вызывает annotation->set_begin(a.first.first)
104 Вызывает annotation->set_end(a.first.second)
```

<a id="sym-297472"></a>

## google::protobuf::io::Printer::Printer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 188 · prototype

```
google::protobuf::io::Printer::Printer(ZeroCopyOutputStream * output,char variable_delimiter)
```

Комментарий исходника

```
Create a printer that writes text to the given output stream.  Use the
given character as the delimiter for variables.
```

<a id="sym-297473"></a>

## google::protobuf::io::Printer::Printer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 194 · prototype

```
google::protobuf::io::Printer::Printer(ZeroCopyOutputStream * output,char variable_delimiter,AnnotationCollector * annotation_collector)
```

Комментарий исходника

```
Create a printer that writes text to the given output stream.  Use the
given character as the delimiter for variables.  If annotation_collector
is not null, Printer will provide it with annotations about code written
to the stream.  annotation_collector is not owned by Printer.
```

<a id="sym-297474"></a>

## google::protobuf::io::Printer::~Printer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 197 · prototype

```
google::protobuf::io::Printer::~Printer()
```

Реализация для этой записи пока не установлена.

<a id="sym-297475"></a>

## google::protobuf::io::Printer::Annotate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 202 · function

```
void google::protobuf::io::Printer::Annotate(const char * varname,const SomeDescriptor * descriptor)
```

Передаёт управление Annotate с аргументами varname, varname, descriptor. Сам вызов записан как отдельная инструкция.

AST · строки 202–204

```
203 Вызывает Annotate(varname, varname, descriptor)
```

<a id="sym-297476"></a>

## google::protobuf::io::Printer::Annotate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 211 · function

```
void google::protobuf::io::Printer::Annotate(const char * begin_varname,const char * end_varname,const SomeDescriptor * descriptor)
```

AST · строки 211–221

```
213 Если (annotation_collector_ == NULL)
216   Завершает вызов без значения
218 Объявляет — std::vector<int> path;
219 Вызывает descriptor->GetLocationPath(&path)
220 Вызывает Annotate(begin_varname, end_varname, descriptor->file()->name(), path)
```

<a id="sym-297477"></a>

## google::protobuf::io::Printer::Annotate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 225 · function

```
void google::protobuf::io::Printer::Annotate(const char * varname,const std::string & file_name)
```

Передаёт управление Annotate с аргументами varname, varname, file_name. Сам вызов записан как отдельная инструкция.

AST · строки 225–227

```
226 Вызывает Annotate(varname, varname, file_name)
```

<a id="sym-297478"></a>

## google::protobuf::io::Printer::Annotate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 233 · function

```
void google::protobuf::io::Printer::Annotate(const char * begin_varname,const char * end_varname,const std::string & file_name)
```

AST · строки 233–241

```
235 Если (annotation_collector_ == NULL)
237   Завершает вызов без значения
239 Объявляет — std::vector<int> empty_path;
240 Вызывает Annotate(begin_varname, end_varname, file_name, empty_path)
```

<a id="sym-297479"></a>

## google::protobuf::io::Printer::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 248 · prototype

```
void google::protobuf::io::Printer::Print(const std::map<std::string,std::string> & variables,const char * text)
```

Комментарий исходника

```
Print some text after applying variable substitutions.  If a particular
variable in the text is not defined, this will crash.  Variables to be
substituted are identified by their names surrounded by delimiter
characters (as given to the constructor).  The variable bindings are
defined by the given map.
```

<a id="sym-297480"></a>

## google::protobuf::io::Printer::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 253 · function

```
void google::protobuf::io::Printer::Print(const char * text,const Args &...args)
```

AST · строки 253–256

```
254 Объявляет — std::map<std::string, std::string> vars;
255 Вызывает PrintInternal(&vars, text, args...)
```

<a id="sym-297481"></a>

## google::protobuf::io::Printer::Indent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 261 · prototype

```
void google::protobuf::io::Printer::Indent()
```

Комментарий исходника

```
Indent text by two spaces.  After calling Indent(), two spaces will be
inserted at the beginning of each line of text.  Indent() may be called
multiple times to produce deeper indents.
```

<a id="sym-297482"></a>

## google::protobuf::io::Printer::Outdent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 265 · prototype

```
void google::protobuf::io::Printer::Outdent()
```

Комментарий исходника

```
Reduces the current indent level by two spaces, or crashes if the indent
level is zero.
```

<a id="sym-297483"></a>

## google::protobuf::io::Printer::PrintRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 269 · prototype

```
void google::protobuf::io::Printer::PrintRaw(const std::string & data)
```

Комментарий исходника

```
Write a string to the output buffer.
This method does not look for newlines to add indentation.
```

<a id="sym-297484"></a>

## google::protobuf::io::Printer::PrintRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 273 · prototype

```
void google::protobuf::io::Printer::PrintRaw(const char * data)
```

Комментарий исходника

```
Write a zero-delimited string to output buffer.
This method does not look for newlines to add indentation.
```

<a id="sym-297485"></a>

## google::protobuf::io::Printer::WriteRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 277 · prototype

```
void google::protobuf::io::Printer::WriteRaw(const char * data,int size)
```

Комментарий исходника

```
Write some bytes to the output buffer.
This method does not look for newlines to add indentation.
```

<a id="sym-297486"></a>

## google::protobuf::io::Printer::FormatInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 284 · prototype

```
void google::protobuf::io::Printer::FormatInternal(const std::vector<std::string> & args,const std::map<std::string,std::string> & vars,const char * format)
```

Комментарий исходника

```
FormatInternal is a helper function not meant to use directly, use
compiler::cpp::Formatter instead. This function is meant to support
formatting text using named variables (eq. "$foo$) from a lookup map (vars)
and variables directly supplied by arguments (eq "$1$" meaning first
argument which is the zero index element of args).
```

<a id="sym-297487"></a>

## google::protobuf::io::Printer::failed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 291 · function

```
bool google::protobuf::io::Printer::failed() const
```

AST · строки 291–291

```
291 Возвращает failed_
```

<a id="sym-297488"></a>

## google::protobuf::io::Printer::Annotate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 300 · prototype

```
void google::protobuf::io::Printer::Annotate(const char * begin_varname,const char * end_varname,const std::string & file_path,const std::vector<int> & path)
```

Комментарий исходника

```
Link the output range defined by the substitution variables as emitted by
the last call to Print to the object found at the SourceCodeInfo-style path
in a file with path file_path. The range begins at the start of
begin_varname's value and ends after the last character of the value
substituted for end_varname. Note that begin_varname and end_varname
may refer to the same variable.
```

<a id="sym-297489"></a>

## google::protobuf::io::Printer::PrintInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 304 · function

```
void google::protobuf::io::Printer::PrintInternal(std::map<std::string,std::string> * vars,const char * text)
```

Передаёт управление Print с аргументами *vars, text. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает Print(*vars, text)
```

<a id="sym-297490"></a>

## google::protobuf::io::Printer::PrintInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 310 · function

```
void google::protobuf::io::Printer::PrintInternal(std::map<std::string,std::string> * vars,const char * text,const char * key,const std::string & value,const Args &...args)
```

AST · строки 310–315

```
313 Записывает в (*vars)[key] значение value
314 Вызывает PrintInternal(vars, text, args...)
```

<a id="sym-297491"></a>

## google::protobuf::io::Printer::CopyToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 318 · prototype

```
void google::protobuf::io::Printer::CopyToBuffer(const char * data,int size)
```

Комментарий исходника

```
Copy size worth of bytes from data to buffer_.
```

<a id="sym-297492"></a>

## google::protobuf::io::Printer::push_back

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 320 · function

```
void google::protobuf::io::Printer::push_back(char c)
```

AST · строки 320–328

```
321 Если (failed_)
321   Завершает вызов без значения
322 Если (buffer_size_ == 0)
323   Если (!Next())
323     Завершает вызов без значения
325 Записывает в *buffer_++ значение c
326 Операция — buffer_size_--
327 Операция — offset_++
```

<a id="sym-297493"></a>

## google::protobuf::io::Printer::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 330 · prototype

```
bool google::protobuf::io::Printer::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-297494"></a>

## google::protobuf::io::Printer::IndentIfAtStart

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 332 · prototype

```
void google::protobuf::io::Printer::IndentIfAtStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-297495"></a>

## google::protobuf::io::Printer::WriteVariable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 333 · prototype

```
const char * google::protobuf::io::Printer::WriteVariable(const std::vector<std::string> & args,const std::map<std::string,std::string> & vars,const char * format,int * arg_index,std::vector<AnnotationCollector::Annotation> * annotations)
```

Реализация для этой записи пока не установлена.

<a id="sym-297496"></a>

## google::protobuf::io::Printer::GetSubstitutionRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 371 · prototype

```
bool google::protobuf::io::Printer::GetSubstitutionRange(const char * varname,std::pair<size_t,size_t> * range)
```

Комментарий исходника

```
Returns true and sets range to the substitution range in the output for
varname if varname was used once in the last call to Print. If varname
was not used, or if it was used multiple times, returns false (and
fails a debug assertion).
```

<a id="sym-297497"></a>

## google::protobuf::io::Printer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/printer.h, строка 378 · prototype

```
google::protobuf::io::Printer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Printer)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297498"></a>

## google::protobuf::io::NoLocaleStrtod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/strtod.h, строка 44 · prototype

```
double google::protobuf::io::NoLocaleStrtod(const char * str,char ** endptr)
```

Комментарий исходника

```
A locale-independent version of the standard strtod(), which always
uses a dot as the decimal separator.
```

<a id="sym-297499"></a>

## google::protobuf::io::SafeDoubleToFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/strtod.h, строка 49 · prototype

```
float google::protobuf::io::SafeDoubleToFloat(double value)
```

Комментарий исходника

```
Casts a double value to a float value. If the value is outside of the
representable range of float, it will be converted to positive or negative
infinity.
```

<a id="sym-297500"></a>

## google::protobuf::io::ErrorCollector::ErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 71 · function

```
google::protobuf::io::ErrorCollector::ErrorCollector()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-297501"></a>

## google::protobuf::io::ErrorCollector::~ErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 72 · prototype

```
google::protobuf::io::ErrorCollector::~ErrorCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-297502"></a>

## google::protobuf::io::ErrorCollector::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 77 · prototype

```
void google::protobuf::io::ErrorCollector::AddError(int line,ColumnNumber column,const std::string & message)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297503"></a>

## google::protobuf::io::ErrorCollector::AddWarning

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 83 · function

```
void google::protobuf::io::ErrorCollector::AddWarning(int,ColumnNumber,const std::string &)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-297504"></a>

## google::protobuf::io::ErrorCollector::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 87 · prototype

```
google::protobuf::io::ErrorCollector::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ErrorCollector)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297505"></a>

## google::protobuf::io::Tokenizer::Tokenizer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 101 · prototype

```
google::protobuf::io::Tokenizer::Tokenizer(ZeroCopyInputStream * input,ErrorCollector * error_collector)
```

Комментарий исходника

```
Construct a Tokenizer that reads and tokenizes text from the given
input stream and writes errors to the given error_collector.
The caller keeps ownership of input and error_collector.
```

<a id="sym-297506"></a>

## google::protobuf::io::Tokenizer::~Tokenizer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 102 · prototype

```
google::protobuf::io::Tokenizer::~Tokenizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-297507"></a>

## google::protobuf::io::Tokenizer::current

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 152 · prototype

```
const Token & google::protobuf::io::Tokenizer::current()
```

Комментарий исходника

```
Get the current token.  This is updated when Next() is called.  Before
the first call to Next(), current() has type TYPE_START and no contents.
```

<a id="sym-297508"></a>

## google::protobuf::io::Tokenizer::previous

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 156 · prototype

```
const Token & google::protobuf::io::Tokenizer::previous()
```

Комментарий исходника

```
Return the previous token -- i.e. what current() returned before the
previous call to Next().
```

<a id="sym-297509"></a>

## google::protobuf::io::Tokenizer::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 160 · prototype

```
bool google::protobuf::io::Tokenizer::Next()
```

Комментарий исходника

```
Advance to the next token.  Returns false if the end of the input is
reached.
```

<a id="sym-297510"></a>

## google::protobuf::io::Tokenizer::NextWithComments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 205 · prototype

```
bool google::protobuf::io::Tokenizer::NextWithComments(std::string * prev_trailing_comments,std::vector<std::string> * detached_comments,std::string * next_leading_comments)
```

Комментарий исходника

```
Like Next(), but also collects comments which appear between the previous
and next tokens.

Comments which appear to be attached to the previous token are stored
in *prev_tailing_comments.  Comments which appear to be attached to the
next token are stored in *next_leading_comments.  Comments appearing in
between which do not appear to be attached to either will be added to
detached_comments.  Any of these parameters can be NULL to simply discard
the comments.

A series of line comments appearing on consecutive lines, with no other
tokens appearing on those lines, will be treated as a single comment.

Only the comment content is returned; comment markers (e.g. //) are
stripped out.  For block comments, leading whitespace and an asterisk will
be stripped from the beginning of each line other than the first.  Newlines
are included in the output.

Examples:

optional int32 foo = 1;  // Comment attached to foo.
// Comment attached to bar.
optional int32 bar = 2;

optional string baz = 3;
// Comment attached to baz.
// Another line attached to baz.

// Comment attached to qux.
//
// Another line attached to qux.
optional double qux = 4;

// Detached comment.  This is not attached to qux or corge
// because there are blank lines separating it from both.

optional string corge = 5;
/* Block comment attached
* to corge.  Leading asterisks
* will be removed. */
/* Block comment attached to
* grault. */
optional int32 grault = 6;
```

<a id="sym-297511"></a>

## google::protobuf::io::Tokenizer::ParseFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 214 · prototype

```
double google::protobuf::io::Tokenizer::ParseFloat(const std::string & text)
```

Комментарий исходника

```
Parses a TYPE_FLOAT token.  This never fails, so long as the text actually
comes from a TYPE_FLOAT token parsed by Tokenizer.  If it doesn't, the
result is undefined (possibly an assert failure).
```

<a id="sym-297512"></a>

## google::protobuf::io::Tokenizer::ParseString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 219 · prototype

```
void google::protobuf::io::Tokenizer::ParseString(const std::string & text,std::string * output)
```

[Разбор связанной реализации](symbols-0298.md#sym-297546)

Комментарий исходника

```
Parses a TYPE_STRING token.  This never fails, so long as the text actually
comes from a TYPE_STRING token parsed by Tokenizer.  If it doesn't, the
result is undefined (possibly an assert failure).
```

<a id="sym-297513"></a>

## google::protobuf::io::Tokenizer::ParseStringAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 222 · prototype

```
void google::protobuf::io::Tokenizer::ParseStringAppend(const std::string & text,std::string * output)
```

Комментарий исходника

```
Identical to ParseString, but appends to output.
```

<a id="sym-297514"></a>

## google::protobuf::io::Tokenizer::ParseInteger

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 229 · prototype

```
bool google::protobuf::io::Tokenizer::ParseInteger(const std::string & text,uint64_t max_value,uint64_t * output)
```

Комментарий исходника

```
Parses a TYPE_INTEGER token.  Returns false if the result would be
greater than max_value.  Otherwise, returns true and sets *output to the
result.  If the text is not from a Token of type TYPE_INTEGER originally
parsed by a Tokenizer, the result is undefined (possibly an assert
failure).
```

<a id="sym-297515"></a>

## google::protobuf::io::Tokenizer::set_allow_f_after_float

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 238 · function

```
void google::protobuf::io::Tokenizer::set_allow_f_after_float(bool value)
```

Выполняет присваивание allow_f_after_float_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–238

```
238 Записывает в allow_f_after_float_ значение value
```

<a id="sym-297516"></a>

## google::protobuf::io::Tokenizer::set_comment_style

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 250 · function

```
void google::protobuf::io::Tokenizer::set_comment_style(CommentStyle style)
```

Выполняет присваивание comment_style_ из style. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в comment_style_ значение style
```

<a id="sym-297517"></a>

## google::protobuf::io::Tokenizer::set_require_space_after_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 254 · function

```
void google::protobuf::io::Tokenizer::set_require_space_after_number(bool require)
```

Выполняет присваивание require_space_after_number_ из require. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–256

```
255 Записывает в require_space_after_number_ значение require
```

<a id="sym-297518"></a>

## google::protobuf::io::Tokenizer::set_allow_multiline_strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 260 · function

```
void google::protobuf::io::Tokenizer::set_allow_multiline_strings(bool allow)
```

Выполняет присваивание allow_multiline_strings_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–262

```
261 Записывает в allow_multiline_strings_ значение allow
```

<a id="sym-297519"></a>

## google::protobuf::io::Tokenizer::report_whitespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 266 · prototype

```
bool google::protobuf::io::Tokenizer::report_whitespace() const
```

Комментарий исходника

```
If true, whitespace tokens are reported by Next().
Note: `set_report_whitespace(false)` implies `set_report_newlines(false)`.
```

<a id="sym-297520"></a>

## google::protobuf::io::Tokenizer::set_report_whitespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 267 · prototype

```
void google::protobuf::io::Tokenizer::set_report_whitespace(bool report)
```

Реализация для этой записи пока не установлена.

<a id="sym-297521"></a>

## google::protobuf::io::Tokenizer::report_newlines

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 271 · prototype

```
bool google::protobuf::io::Tokenizer::report_newlines() const
```

Комментарий исходника

```
If true, newline tokens are reported by Next().
Note: `set_report_newlines(true)` implies `set_report_whitespace(true)`.
```

<a id="sym-297522"></a>

## google::protobuf::io::Tokenizer::set_report_newlines

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 272 · prototype

```
void google::protobuf::io::Tokenizer::set_report_newlines(bool report)
```

Реализация для этой записи пока не установлена.

<a id="sym-297523"></a>

## google::protobuf::io::Tokenizer::IsIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 275 · prototype

```
bool google::protobuf::io::Tokenizer::IsIdentifier(const std::string & text)
```

Комментарий исходника

```
External helper: validate an identifier.
```

<a id="sym-297524"></a>

## google::protobuf::io::Tokenizer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 279 · prototype

```
google::protobuf::io::Tokenizer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Tokenizer)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297525"></a>

## google::protobuf::io::Tokenizer::NextChar

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 321 · prototype

```
void google::protobuf::io::Tokenizer::NextChar()
```

Комментарий исходника

```
Consume this character and advance to the next one.
```

<a id="sym-297526"></a>

## google::protobuf::io::Tokenizer::Refresh

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 324 · prototype

```
void google::protobuf::io::Tokenizer::Refresh()
```

Комментарий исходника

```
Read a new buffer from the input.
```

<a id="sym-297527"></a>

## google::protobuf::io::Tokenizer::RecordTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 326 · prototype

```
void google::protobuf::io::Tokenizer::RecordTo(std::string * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-297528"></a>

## google::protobuf::io::Tokenizer::StopRecording

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 327 · prototype

```
void google::protobuf::io::Tokenizer::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-297529"></a>

## google::protobuf::io::Tokenizer::StartToken

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 331 · prototype

```
void google::protobuf::io::Tokenizer::StartToken()
```

Комментарий исходника

```
Called when the current character is the first character of a new
token (not including whitespace or comments).
```

<a id="sym-297530"></a>

## google::protobuf::io::Tokenizer::EndToken

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 335 · prototype

```
void google::protobuf::io::Tokenizer::EndToken()
```

Комментарий исходника

```
Called when the current character is the first character after the
end of the last token.  After this returns, current_.text will
contain all text consumed since StartToken() was called.
```

<a id="sym-297531"></a>

## google::protobuf::io::Tokenizer::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 338 · function

```
void google::protobuf::io::Tokenizer::AddError(const std::string & message)
```

Передаёт управление error_collector_->AddError с аргументами line_, column_, message. Сам вызов записан как отдельная инструкция.

AST · строки 338–340

```
339 Вызывает error_collector_->AddError(line_, column_, message)
```

<a id="sym-297532"></a>

## google::protobuf::io::Tokenizer::ConsumeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 350 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeString(char delimiter)
```

Комментарий исходника

```
Read and consume a string, ending when the given delimiter is
consumed.
```

<a id="sym-297533"></a>

## google::protobuf::io::Tokenizer::ConsumeNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 358 · prototype

```
TokenType google::protobuf::io::Tokenizer::ConsumeNumber(bool started_with_zero,bool started_with_dot)
```

Комментарий исходника

```
Read and consume a number, returning TYPE_FLOAT or TYPE_INTEGER
depending on what was read.  This needs to know if the first
character was a zero in order to correctly recognize hex and octal
numbers.
It also needs to know if the first character was a . to parse floating
point correctly.
```

<a id="sym-297534"></a>

## google::protobuf::io::Tokenizer::ConsumeLineComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 361 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeLineComment(std::string * content)
```

Комментарий исходника

```
Consume the rest of a line.
```

<a id="sym-297535"></a>

## google::protobuf::io::Tokenizer::ConsumeBlockComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 363 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeBlockComment(std::string * content)
```

Комментарий исходника

```
Consume until "*/".
```

<a id="sym-297536"></a>

## google::protobuf::io::Tokenizer::TryConsumeCommentStart

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 382 · prototype

```
NextCommentStatus google::protobuf::io::Tokenizer::TryConsumeCommentStart()
```

Комментарий исходника

```
If we're at the start of a new comment, consume it and return what kind
of comment it is.
```

<a id="sym-297537"></a>

## google::protobuf::io::Tokenizer::TryConsumeWhitespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 386 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeWhitespace()
```

Комментарий исходника

```
If we're looking at a TYPE_WHITESPACE token and `report_whitespace_` is
true, consume it and return true.
```

<a id="sym-297538"></a>

## google::protobuf::io::Tokenizer::TryConsumeNewline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 390 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeNewline()
```

Комментарий исходника

```
If we're looking at a TYPE_NEWLINE token and `report_newlines_` is true,
consume it and return true.
```

<a id="sym-297539"></a>

## google::protobuf::io::Tokenizer::LookingAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 403 · prototype

```
bool google::protobuf::io::Tokenizer::LookingAt()
```

Комментарий исходника

```
Returns true if the current character is of the given character
class, but does not consume anything.
```

<a id="sym-297540"></a>

## google::protobuf::io::Tokenizer::TryConsumeOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 409 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeOne()
```

Комментарий исходника

```
If the current character is in the given class, consume it and return
true.  Otherwise return false.
e.g. TryConsumeOne<Letter>()
```

<a id="sym-297541"></a>

## google::protobuf::io::Tokenizer::TryConsume

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 412 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsume(char c)
```

Комментарий исходника

```
Like above, but try to consume the specific character indicated.
```

<a id="sym-297542"></a>

## google::protobuf::io::Tokenizer::ConsumeZeroOrMore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 416 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeZeroOrMore()
```

Комментарий исходника

```
Consume zero or more of the given character class.
```

<a id="sym-297543"></a>

## google::protobuf::io::Tokenizer::ConsumeOneOrMore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 422 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeOneOrMore(const char * error)
```

Комментарий исходника

```
Consume one or more of the given character class or log the given
error message.
e.g. ConsumeOneOrMore<Digit>("Expected digits.");
```

<a id="sym-297544"></a>

## google::protobuf::io::Tokenizer::current

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 426 · function

```
const Tokenizer::Token & google::protobuf::io::Tokenizer::current()
```

Границы Ctags · строки 426–426

```
426 Возвращает current_
```

<a id="sym-297545"></a>

## google::protobuf::io::Tokenizer::previous

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 428 · function

```
const Tokenizer::Token & google::protobuf::io::Tokenizer::previous()
```

Границы Ctags · строки 428–428

```
428 Возвращает previous_
```

<a id="sym-297546"></a>

## google::protobuf::io::Tokenizer::ParseString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/tokenizer.h, строка 430 · function

```
void google::protobuf::io::Tokenizer::ParseString(const std::string & text,std::string * output)
```

AST · строки 430–434

```
432 Вызывает output->clear()
433 Вызывает ParseStringAppend(text, output)
```

<a id="sym-297547"></a>

## google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 131 · function

```
google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-297548"></a>

## google::protobuf::io::ZeroCopyInputStream::~ZeroCopyInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 132 · function

```
google::protobuf::io::ZeroCopyInputStream::~ZeroCopyInputStream()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-297549"></a>

## google::protobuf::io::ZeroCopyInputStream::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 150 · prototype

```
bool google::protobuf::io::ZeroCopyInputStream::Next(const void ** data,int * size)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297550"></a>

## google::protobuf::io::ZeroCopyInputStream::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 175 · prototype

```
void google::protobuf::io::ZeroCopyInputStream::BackUp(int count)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297551"></a>

## google::protobuf::io::ZeroCopyInputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 181 · prototype

```
bool google::protobuf::io::ZeroCopyInputStream::Skip(int count)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297552"></a>

## google::protobuf::io::ZeroCopyInputStream::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 184 · prototype

```
int64_t google::protobuf::io::ZeroCopyInputStream::ByteCount() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297553"></a>

## google::protobuf::io::ZeroCopyInputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 188 · prototype

```
google::protobuf::io::ZeroCopyInputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ZeroCopyInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297554"></a>

## google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 195 · function

```
google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-297555"></a>

## google::protobuf::io::ZeroCopyOutputStream::~ZeroCopyOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 196 · function

```
google::protobuf::io::ZeroCopyOutputStream::~ZeroCopyOutputStream()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-297556"></a>

## google::protobuf::io::ZeroCopyOutputStream::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 218 · prototype

```
bool google::protobuf::io::ZeroCopyOutputStream::Next(void ** data,int * size)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297557"></a>

## google::protobuf::io::ZeroCopyOutputStream::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 236 · prototype

```
void google::protobuf::io::ZeroCopyOutputStream::BackUp(int count)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297558"></a>

## google::protobuf::io::ZeroCopyOutputStream::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 239 · prototype

```
int64_t google::protobuf::io::ZeroCopyOutputStream::ByteCount() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297559"></a>

## google::protobuf::io::ZeroCopyOutputStream::WriteAliasedRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 248 · prototype

```
bool google::protobuf::io::ZeroCopyOutputStream::WriteAliasedRaw(const void * data,int size)
```

Комментарий исходника

```
Write a given chunk of data to the output.  Some output streams may
implement this in a way that avoids copying. Check AllowsAliasing() before
calling WriteAliasedRaw(). It will GOOGLE_CHECK fail if WriteAliasedRaw() is
called on a stream that does not allow aliasing.

NOTE: It is caller's responsibility to ensure that the chunk of memory
remains live until all of the data has been consumed from the stream.
```

<a id="sym-297560"></a>

## google::protobuf::io::ZeroCopyOutputStream::AllowsAliasing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 249 · function

```
bool google::protobuf::io::ZeroCopyOutputStream::AllowsAliasing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–249

```
249 Возвращает false
```

<a id="sym-297561"></a>

## google::protobuf::io::ZeroCopyOutputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream.h, строка 253 · prototype

```
google::protobuf::io::ZeroCopyOutputStream::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ZeroCopyOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297562"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::FileInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 73 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::FileInputStream(int file_descriptor,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that reads from the given Unix file descriptor.
If a block_size is given, it specifies the number of bytes that
should be read and returned with each call to Next().  Otherwise,
a reasonable default is used.
```

<a id="sym-297563"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 78 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close()
```

Комментарий исходника

```
Flushes any buffers and closes the underlying file.  Returns false if
an error occurs during the process; use GetErrno() to examine the error.
Even if an error occurs, the file descriptor is closed when this returns.
```

<a id="sym-297564"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 85 · function

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete(bool value)
```

Передаёт управление copying_input_.SetCloseOnDelete с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает copying_input_.SetCloseOnDelete(value)
```

<a id="sym-297565"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GetErrno

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 91 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::GetErrno() const
```

Возвращает результат copying_input_.GetErrno без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает copying_input_.GetErrno()
```

<a id="sym-297566"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 94 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297567"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 95 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297568"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 96 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297569"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 97 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297570"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingFileInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 103 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingFileInputStream(int file_descriptor)
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается CopyingFileInputStream(int file_descriptor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297571"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 106 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-297572"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 107 · function

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete(bool value)
```

Выполняет присваивание close_on_delete_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в close_on_delete_ значение value
```

<a id="sym-297573"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GetErrno

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 108 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GetErrno() const
```

AST · строки 108–108

```
108 Возвращает errno_
```

<a id="sym-297574"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 111 · prototype

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Read(void * buffer,int size)
```

Комментарий исходника

```
implements CopyingInputStream ---------------------------------
```

<a id="sym-297575"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 112 · prototype

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297576"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 127 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingFileInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297577"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 133 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FileInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297578"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::FileOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 152 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::FileOutputStream(int file_descriptor,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that writes to the given Unix file descriptor.
If a block_size is given, it specifies the size of the buffers
that should be returned by Next().  Otherwise, a reasonable default
is used.
```

<a id="sym-297579"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 159 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Close()
```

Комментарий исходника

```
Flushes any buffers and closes the underlying file.  Returns false if
an error occurs during the process; use GetErrno() to examine the error.
Even if an error occurs, the file descriptor is closed when this returns.
```

<a id="sym-297580"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 166 · function

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete(bool value)
```

Передаёт управление copying_output_.SetCloseOnDelete с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает copying_output_.SetCloseOnDelete(value)
```

<a id="sym-297581"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GetErrno

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 172 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::GetErrno() const
```

Возвращает результат copying_output_.GetErrno без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает copying_output_.GetErrno()
```

<a id="sym-297582"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingFileOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 178 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingFileOutputStream(int file_descriptor)
```

Вхождение вызова · строки 178–178

```
178 В теле другой функции вызывается CopyingFileOutputStream(int file_descriptor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297583"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Close

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 181 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-297584"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 182 · function

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::SetCloseOnDelete(bool value)
```

Выполняет присваивание close_on_delete_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в close_on_delete_ значение value
```

<a id="sym-297585"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GetErrno

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 183 · function

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GetErrno() const
```

AST · строки 183–183

```
183 Возвращает errno_
```

<a id="sym-297586"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Write

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 186 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Write(const void * buffer,int size)
```

Комментарий исходника

```
implements CopyingOutputStream --------------------------------
```

<a id="sym-297587"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 197 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingFileOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297588"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 202 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FileOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297589"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::IstreamInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 218 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::IstreamInputStream(std::istream * stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that reads from the given C++ istream.
If a block_size is given, it specifies the number of bytes that
should be read and returned with each call to Next().  Otherwise,
a reasonable default is used.
```

<a id="sym-297590"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 221 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297591"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 222 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297592"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 223 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297593"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 224 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297594"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingIstreamInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 230 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingIstreamInputStream(std::istream * input)
```

Вхождение вызова · строки 230–230

```
230 В теле другой функции вызывается CopyingIstreamInputStream(std::istream* input). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297595"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 234 · prototype

```
int google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Read(void * buffer,int size)
```

Комментарий исходника

```
implements CopyingInputStream ---------------------------------
```

<a id="sym-297596"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 241 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingIstreamInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297597"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 247 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(IstreamInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297598"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::OstreamOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 263 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::OstreamOutputStream(std::ostream * stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that writes to the given C++ ostream.
If a block_size is given, it specifies the size of the buffers
that should be returned by Next().  Otherwise, a reasonable default
is used.
```

<a id="sym-297599"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 267 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-297600"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 268 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297601"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 269 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297602"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingOstreamOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 275 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::CopyingOstreamOutputStream(std::ostream * output)
```

Вхождение вызова · строки 275–275

```
275 В теле другой функции вызывается CopyingOstreamOutputStream(std::ostream* output). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297603"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Write

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 279 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::Write(const void * buffer,int size)
```

Комментарий исходника

```
implements CopyingOutputStream --------------------------------
```

<a id="sym-297604"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 285 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingOstreamOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297605"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 291 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(OstreamOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297606"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ConcatenatingInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 308 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::ConcatenatingInputStream(ZeroCopyInputStream * const streams[],int count)
```

Комментарий исходника

```
All streams passed in as well as the array itself must remain valid
until the ConcatenatingInputStream is destroyed.
```

<a id="sym-297607"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ConcatenatingInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 309 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ConcatenatingInputStream()
```

Явное объявление · строки 309–309

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-297608"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 312 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297609"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 313 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297610"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 314 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297611"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 315 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297612"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl.h, строка 325 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ConcatenatingInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297613"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ArrayInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 78 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::ArrayInputStream(const void * data,int size,int block_size=-1)
```

Комментарий исходника

```
Create an InputStream that returns the bytes pointed to by "data".
"data" remains the property of the caller but must remain valid until
the stream is destroyed.  If a block_size is given, calls to Next()
will return data blocks no larger than the given size.  Otherwise, the
first call to Next() returns the entire array.  block_size is mainly
useful for testing; in production you would probably never want to set
it.
```

<a id="sym-297614"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ArrayInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 79 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ArrayInputStream()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-297615"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 82 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297616"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 83 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297617"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 84 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297618"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 85 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297619"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 97 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ArrayInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297620"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ArrayOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 113 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::ArrayOutputStream(void * data,int size,int block_size=-1)
```

Комментарий исходника

```
Create an OutputStream that writes to the bytes pointed to by "data".
"data" remains the property of the caller but must remain valid until
the stream is destroyed.  If a block_size is given, calls to Next()
will return data blocks no larger than the given size.  Otherwise, the
first call to Next() returns the entire array.  block_size is mainly
useful for testing; in production you would probably never want to set
it.
```

<a id="sym-297621"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ArrayOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 114 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~ArrayOutputStream()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-297622"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 117 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-297623"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 118 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297624"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 119 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297625"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 130 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ArrayOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297626"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::StringOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 148 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::StringOutputStream(std::string * target)
```

Комментарий исходника

```
Create a StringOutputStream which appends bytes to the given string.
The string remains property of the caller, but it is mutated in arbitrary
ways and MUST NOT be accessed in any way until you're done with the
stream. Either be sure there's no further usage, or (safest) destroy the
stream before using the contents.

Hint:  If you call target->reserve(n) before creating the stream,
the first call to Next() will return at least n bytes of buffer
space.
```

<a id="sym-297627"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::~StringOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 149 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::~StringOutputStream()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-297628"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 152 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-297629"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 153 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297630"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 154 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297631"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 161 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(StringOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297632"></a>

## google::protobuf::io::CopyingInputStream::~CopyingInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 183 · function

```
google::protobuf::io::CopyingInputStream::~CopyingInputStream()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-297633"></a>

## google::protobuf::io::CopyingInputStream::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 189 · prototype

```
int google::protobuf::io::CopyingInputStream::Read(void * buffer,int size)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297634"></a>

## google::protobuf::io::CopyingInputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 197 · prototype

```
int google::protobuf::io::CopyingInputStream::Skip(int count)
```

Комментарий исходника

```
Skips the next "count" bytes of input.  Returns the number of bytes
actually skipped.  This will always be exactly equal to "count" unless
EOF was reached or a permanent read error occurred.

The default implementation just repeatedly calls Read() into a scratch
buffer.
```

<a id="sym-297635"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::CopyingInputStreamAdaptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 214 · prototype

```
google::protobuf::io::CopyingInputStreamAdaptor::CopyingInputStreamAdaptor(CopyingInputStream * copying_stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that reads from the given CopyingInputStream.
If a block_size is given, it specifies the number of bytes that
should be read and returned with each call to Next().  Otherwise,
a reasonable default is used.  The caller retains ownership of
copying_stream unless SetOwnsCopyingStream(true) is called.
```

<a id="sym-297636"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::SetOwnsCopyingStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 220 · function

```
void google::protobuf::io::CopyingInputStreamAdaptor::SetOwnsCopyingStream(bool value)
```

Выполняет присваивание owns_copying_stream_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в owns_copying_stream_ значение value
```

<a id="sym-297637"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 223 · prototype

```
bool google::protobuf::io::CopyingInputStreamAdaptor::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297638"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 224 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297639"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 225 · prototype

```
bool google::protobuf::io::CopyingInputStreamAdaptor::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297640"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 226 · prototype

```
int64_t google::protobuf::io::CopyingInputStreamAdaptor::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297641"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::AllocateBufferIfNeeded

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 230 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::AllocateBufferIfNeeded()
```

Комментарий исходника

```
Insures that buffer_ is not NULL.
```

<a id="sym-297642"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::FreeBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 232 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::FreeBuffer()
```

Комментарий исходника

```
Frees the buffer and resets buffer_used_.
```

<a id="sym-297643"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 259 · prototype

```
google::protobuf::io::CopyingInputStreamAdaptor::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingInputStreamAdaptor)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297644"></a>

## google::protobuf::io::CopyingOutputStream::~CopyingOutputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 277 · function

```
google::protobuf::io::CopyingOutputStream::~CopyingOutputStream()
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-297645"></a>

## google::protobuf::io::CopyingOutputStream::Write

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 281 · prototype

```
bool google::protobuf::io::CopyingOutputStream::Write(const void * buffer,int size)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297646"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::CopyingOutputStreamAdaptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 297 · prototype

```
google::protobuf::io::CopyingOutputStreamAdaptor::CopyingOutputStreamAdaptor(CopyingOutputStream * copying_stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that writes to the given Unix file descriptor.
If a block_size is given, it specifies the size of the buffers
that should be returned by Next().  Otherwise, a reasonable default
is used.
```

<a id="sym-297647"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::Flush

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 304 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::Flush()
```

Комментарий исходника

```
Writes all pending data to the underlying stream.  Returns false if a
write error occurred on the underlying stream.  (The underlying
stream itself is not necessarily flushed.)
```

<a id="sym-297648"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::SetOwnsCopyingStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 308 · function

```
void google::protobuf::io::CopyingOutputStreamAdaptor::SetOwnsCopyingStream(bool value)
```

Выполняет присваивание owns_copying_stream_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–308

```
308 Записывает в owns_copying_stream_ значение value
```

<a id="sym-297649"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 311 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-297650"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 312 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297651"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 313 · prototype

```
int64_t google::protobuf::io::CopyingOutputStreamAdaptor::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297652"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::WriteAliasedRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 314 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::WriteAliasedRaw(const void * data,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-297653"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::AllowsAliasing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 315 · function

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::AllowsAliasing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-297654"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::WriteBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 319 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::WriteBuffer()
```

Комментарий исходника

```
Write the current buffer, if it is present.
```

<a id="sym-297655"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::AllocateBufferIfNeeded

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 321 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::AllocateBufferIfNeeded()
```

Комментарий исходника

```
Insures that buffer_ is not NULL.
```

<a id="sym-297656"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::FreeBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 323 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::FreeBuffer()
```

Комментарий исходника

```
Frees the buffer.
```

<a id="sym-297657"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 346 · prototype

```
google::protobuf::io::CopyingOutputStreamAdaptor::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CopyingOutputStreamAdaptor)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297658"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::LimitingInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 356 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::LimitingInputStream(ZeroCopyInputStream * input,int64_t limit)
```

Вхождение вызова · строки 356–356

```
356 В теле другой функции вызывается LimitingInputStream(ZeroCopyInputStream* input, int64_t limit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-297659"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 360 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-297660"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 361 · prototype

```
void google::protobuf::io::PROTOBUF_FUTURE_FINAL::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297661"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 362 · prototype

```
bool google::protobuf::io::PROTOBUF_FUTURE_FINAL::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-297662"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 363 · prototype

```
int64_t google::protobuf::io::PROTOBUF_FUTURE_FINAL::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297663"></a>

## google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 371 · prototype

```
google::protobuf::io::PROTOBUF_FUTURE_FINAL::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(LimitingInputStream)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297664"></a>

## google::protobuf::io::mutable_string_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 392 · function

```
char * google::protobuf::io::mutable_string_data(std::string * s)
```

AST · строки 392–396

```
395 Возвращает &(*s)[0]
```

<a id="sym-297665"></a>

## google::protobuf::io::as_string_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 402 · function

```
std::pair<char *,bool> google::protobuf::io::as_string_data(std::string * s)
```

AST · строки 402–405

```
403 Объявляет — char* p = mutable_string_data(s);
404 Возвращает std::make_pair(p, true)
```

<a id="sym-297666"></a>

## google::protobuf::internal::MapAllocator::MapAllocator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 115 · function

```
google::protobuf::internal::MapAllocator::MapAllocator()
```

AST · строки 115–115

```
115 Инициализирует — : arena_(nullptr)
115 Пустое тело функции.
```

<a id="sym-297667"></a>

## google::protobuf::internal::MapAllocator::MapAllocator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 116 · function

```
google::protobuf::internal::MapAllocator::MapAllocator(Arena * arena)
```

AST · строки 116–116

```
116 Инициализирует — : arena_(arena)
116 Пустое тело функции.
```

<a id="sym-297668"></a>

## google::protobuf::internal::MapAllocator::MapAllocator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 118 · function

```
google::protobuf::internal::MapAllocator::MapAllocator(const MapAllocator<X> & allocator)
```

AST · строки 118–119

```
119 Инициализирует — : arena_(allocator.arena())
119 Пустое тело функции.
```

<a id="sym-297669"></a>

## google::protobuf::internal::MapAllocator::allocate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 126 · function

```
pointer google::protobuf::internal::MapAllocator::allocate(size_type n,const void * =nullptr)
```

AST · строки 126–135

```
129 Если (arena_ == nullptr)
130   Возвращает static_cast<pointer>(::operator new(n * sizeof(value_type)))
131 Иначе
132   Возвращает reinterpret_cast<pointer>( Arena::CreateArray<uint8_t>(arena_, n * sizeof(value_type)))
```

<a id="sym-297670"></a>

## google::protobuf::internal::MapAllocator::deallocate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 137 · function

```
void google::protobuf::internal::MapAllocator::deallocate(pointer p,size_type n)
```

AST · строки 137–141

```
138 Если (arena_ == nullptr)
139   Вызывает internal::SizedDelete(p, n * sizeof(value_type))
```

<a id="sym-297671"></a>

## google::protobuf::internal::MapAllocator::construct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 146 · function

```
void google::protobuf::internal::MapAllocator::construct(NodeType * p,Args &&...args)
```

AST · строки 146–153

```
151 Операция — new (const_cast<void*>(static_cast<const void*>(p))) NodeType(std::forward<Args>(args)...)
```

<a id="sym-297672"></a>

## google::protobuf::internal::MapAllocator::destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 156 · function

```
void google::protobuf::internal::MapAllocator::destroy(NodeType * p)
```

AST · строки 156–158

```
157 Вызывает p->~NodeType()
```

<a id="sym-297673"></a>

## google::protobuf::internal::MapAllocator::construct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 160 · function

```
void google::protobuf::internal::MapAllocator::construct(pointer p,const_reference t)
```

AST · строки 160–160

```
160 Операция — new (p) value_type(t)
```

<a id="sym-297674"></a>

## google::protobuf::internal::MapAllocator::destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 162 · function

```
void google::protobuf::internal::MapAllocator::destroy(pointer p)
```

AST · строки 162–162

```
162 Вызывает p->~value_type()
```

<a id="sym-297675"></a>

## google::protobuf::internal::MapAllocator::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 171 · function

```
bool google::protobuf::internal::MapAllocator::operator ==(const MapAllocator<X> & other) const
```

Результат определяет оператор == для левого операнда arena_ и правого операнда other.arena_.

AST · строки 171–173

```
172 Возвращает arena_ == other.arena_
```

<a id="sym-297676"></a>

## google::protobuf::internal::MapAllocator::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 176 · function

```
bool google::protobuf::internal::MapAllocator::operator !=(const MapAllocator<X> & other) const
```

Результат определяет оператор != для левого операнда arena_ и правого операнда other.arena_.

AST · строки 176–178

```
177 Возвращает arena_ != other.arena_
```

<a id="sym-297677"></a>

## google::protobuf::internal::MapAllocator::max_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 181 · function

```
size_type google::protobuf::internal::MapAllocator::max_size() const
```

AST · строки 181–184

```
183 Возвращает (std::numeric_limits<size_type>::max)()
```

<a id="sym-297678"></a>

## google::protobuf::internal::MapAllocator::arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 188 · function

```
Arena * google::protobuf::internal::MapAllocator::arena() const
```

AST · строки 188–188

```
188 Возвращает arena_
```

<a id="sym-297679"></a>

## google::protobuf::internal::TransparentSupport::Equals

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 208 · function

```
bool google::protobuf::internal::TransparentSupport::Equals(const key_type & a,const key_type & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 208–208

```
208 Возвращает a == b
```

<a id="sym-297680"></a>

## google::protobuf::internal::TransparentSupport::ImplicitConvert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 221 · function

```
std::string_view google::protobuf::internal::TransparentSupport::ImplicitConvert(std::string_view str)
```

AST · строки 221–221

```
221 Возвращает str
```

<a id="sym-297681"></a>

## google::protobuf::internal::TransparentSupport::ImplicitConvert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 227 · function

```
std::string_view google::protobuf::internal::TransparentSupport::ImplicitConvert(const std::string & str)
```

AST · строки 227–229

```
228 Возвращает str
```

<a id="sym-297682"></a>

## google::protobuf::internal::TransparentSupport::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 235 · function

```
size_t google::protobuf::internal::TransparentSupport::hash::operator ()(const T & str) const
```

AST · строки 235–237

```
236 Возвращает base()(ImplicitConvert(str))
```

<a id="sym-297683"></a>

## google::protobuf::internal::TransparentSupport::hash::base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 240 · function

```
const std::hash<std::string_view> & google::protobuf::internal::TransparentSupport::hash::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 240–240

```
240 Возвращает *this
```

<a id="sym-297684"></a>

## google::protobuf::internal::TransparentSupport::less::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 246 · function

```
bool google::protobuf::internal::TransparentSupport::less::operator ()(const T & t,const U & u) const
```

AST · строки 246–248

```
247 Возвращает ImplicitConvert(t) < ImplicitConvert(u)
```

<a id="sym-297685"></a>

## google::protobuf::internal::TransparentSupport::Equals

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 252 · function

```
bool google::protobuf::internal::TransparentSupport::Equals(const T & t,const U & u)
```

AST · строки 252–254

```
253 Возвращает ImplicitConvert(t) == ImplicitConvert(u)
```

<a id="sym-297686"></a>

## google::protobuf::internal::TableEntryIsEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 266 · function

```
bool google::protobuf::internal::TableEntryIsEmpty(void * const * table,size_t b)
```

AST · строки 266–268

```
267 Возвращает table[b] == nullptr
```

<a id="sym-297687"></a>

## google::protobuf::internal::TableEntryIsNonEmptyList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 269 · function

```
bool google::protobuf::internal::TableEntryIsNonEmptyList(void * const * table,size_t b)
```

AST · строки 269–271

```
270 Возвращает table[b] != nullptr && table[b] != table[b ^ 1]
```

<a id="sym-297688"></a>

## google::protobuf::internal::TableEntryIsTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 272 · function

```
bool google::protobuf::internal::TableEntryIsTree(void * const * table,size_t b)
```

AST · строки 272–274

```
273 Возвращает !TableEntryIsEmpty(table, b) && !TableEntryIsNonEmptyList(table, b)
```

<a id="sym-297689"></a>

## google::protobuf::internal::TableEntryIsList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 275 · function

```
bool google::protobuf::internal::TableEntryIsList(void * const * table,size_t b)
```

AST · строки 275–277

```
276 Возвращает !TableEntryIsTree(table, b)
```

<a id="sym-297690"></a>

## google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 280 · function

```
size_t google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong(bool)
```

AST · строки 280–280

```
280 Возвращает 0
```

<a id="sym-297691"></a>

## google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 281 · function

```
size_t google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong(const std::string & str)
```

Возвращает результат StringSpaceUsedExcludingSelfLong с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает StringSpaceUsedExcludingSelfLong(str)
```

<a id="sym-297692"></a>

## google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 286 · function

```
size_t google::protobuf::internal::MapValueSpaceUsedExcludingSelfLong(const T & message)
```

AST · строки 286–288

```
287 Возвращает message.SpaceUsedLong() - sizeof(T)
```

<a id="sym-297693"></a>

## google::protobuf::internal::SpaceUsedInTable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 296 · function

```
PROTOBUF_NOINLINE size_t google::protobuf::internal::SpaceUsedInTable(void ** table,size_t num_buckets,size_t num_elements,size_t sizeof_node)
```

AST · строки 296–317

```
299 Объявляет — size_t size = 0;
301 Обновляет size операцией += с sizeof(void*) * num_buckets
303 Обновляет size операцией += с sizeof_node * num_elements
306 Цикл — for (size_t b = 0; b < num_buckets; b += 2)
307   Если (internal::TableEntryIsTree(table, b))
308     Операция — using Tree = TreeForMap<Key>;
309     Объявляет — Tree* tree = static_cast<Tree*>(table[b]);
312     Обновляет size операцией += с tree->size() * (sizeof(typename Tree::value_type) + sizeof(void*) * 4)
316 Возвращает size
```

<a id="sym-297694"></a>

## google::protobuf::internal::SpaceUsedInValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 323 · function

```
size_t google::protobuf::internal::SpaceUsedInValues(const Map * map)
```

AST · строки 323–330

```
324 Объявляет — size_t size = 0;
325 Перебор — for (const auto& v : *map)
326   Обновляет size операцией += с internal::MapValueSpaceUsedExcludingSelfLong(v.first) + internal::MapValueSpaceUsedExcludingSelfLong(v.second)
329 Возвращает size
```

<a id="sym-297695"></a>

## google::protobuf::internal::SpaceUsedInValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 332 · function

```
size_t google::protobuf::internal::SpaceUsedInValues(const void *)
```

AST · строки 332–332

```
332 Возвращает 0
```

<a id="sym-297696"></a>

## google::protobuf::MapPair::MapPair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 344 · function

```
google::protobuf::MapPair::MapPair(const Key & other_first,const T & other_second)
```

AST · строки 344–345

```
345 Инициализирует — : first(other_first), second(other_second)
345 Пустое тело функции.
```

<a id="sym-297697"></a>

## google::protobuf::MapPair::MapPair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 346 · function

```
google::protobuf::MapPair::MapPair(const Key & other_first)
```

AST · строки 346–346

```
346 Инициализирует — : first(other_first), second()
346 Пустое тело функции.
```

<a id="sym-297698"></a>

## google::protobuf::MapPair::MapPair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 347 · function

```
google::protobuf::MapPair::MapPair(Key && other_first)
```

AST · строки 347–348

```
348 Инициализирует — : first(std::move(other_first)), second()
348 Пустое тело функции.
```

<a id="sym-297699"></a>

## google::protobuf::MapPair::MapPair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 349 · function

```
google::protobuf::MapPair::MapPair(const MapPair & other)
```

AST · строки 349–349

```
349 Инициализирует — : first(other.first), second(other.second)
349 Пустое тело функции.
```

<a id="sym-297700"></a>

## google::protobuf::MapPair::~MapPair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 351 · function

```
google::protobuf::MapPair::~MapPair()
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-297701"></a>

## google::protobuf::MapPair::operator std::pair<T1,T2>

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 355 · function

```
google::protobuf::MapPair::operator std::pair<T1,T2>() const
```

Границы Ctags · строки 355–357

```
356 Возвращает std::pair<T1, T2>(first, second)
```

<a id="sym-297702"></a>

## google::protobuf::Map::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 392 · function

```
google::protobuf::Map::Map()
```

AST · строки 392–392

```
392 Инициализирует — : elements_(nullptr)
392 Пустое тело функции.
```

<a id="sym-297703"></a>

## google::protobuf::Map::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 393 · function

```
google::protobuf::Map::Map(Arena * arena)
```

AST · строки 393–393

```
393 Инициализирует — : elements_(arena)
393 Пустое тело функции.
```

<a id="sym-297704"></a>

## google::protobuf::Map::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 395 · function

```
google::protobuf::Map::Map(const Map & other)
```

AST · строки 395–395

```
395 Инициализирует — : Map()
395 Вызывает insert(other.begin(), other.end())
```

<a id="sym-297705"></a>

## google::protobuf::Map::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 397 · function

```
google::protobuf::Map::Map(Map && other)
```

AST · строки 397–403

```
397 Инициализирует — : Map()
398 Если (other.arena() != nullptr)
399   Записывает в *this значение other
400 Иначе
401   Вызывает swap(other)
```

<a id="sym-297706"></a>

## google::protobuf::Map::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 405 · function

```
Map & google::protobuf::Map::operator =(Map && other)
```

Границы Ctags · строки 405–414

```
406 Если (this != &other)
407   Если (arena() != other.arena())
408     Записывает в *this значение other
409   Иначе
410     Вызывает swap(other)
413 Возвращает *this
```

<a id="sym-297707"></a>

## google::protobuf::Map::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 417 · function

```
google::protobuf::Map::Map(const InputIt & first,const InputIt & last)
```

AST · строки 417–419

```
417 Инициализирует — : Map()
418 Вызывает insert(first, last)
```

<a id="sym-297708"></a>

## google::protobuf::Map::~Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 421 · function

```
google::protobuf::Map::~Map()
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-297709"></a>

## google::protobuf::Map::InnerMap::InnerMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 460 · function

```
google::protobuf::Map::InnerMap::InnerMap(Arena * arena)
```

AST · строки 460–467

```
461 Инициализирует — : hasher(), num_elements_(0), num_buckets_(internal::kGlobalEmptyTableSize), seed_(0), index_of_first_non_null_(internal::kGlobalEmptyTableSize), table_(const_cast<void**>(internal::kGlobalEmptyTable)), alloc_(arena)
467 Пустое тело функции.
```

<a id="sym-297710"></a>

## google::protobuf::Map::InnerMap::~InnerMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 469 · function

```
google::protobuf::Map::InnerMap::~InnerMap()
```

AST · строки 469–475

```
470 Если (alloc_.arena() == nullptr && num_buckets_ != internal::kGlobalEmptyTableSize)
472   Вызывает clear()
473   Вызывает Dealloc<void*>(table_, num_buckets_)
```

<a id="sym-297711"></a>

## google::protobuf::Map::InnerMap::NodeFromTreeIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 494 · function

```
Node * google::protobuf::Map::InnerMap::NodeFromTreeIterator(TreeIterator it)
```

AST · строки 494–496

```
495 Возвращает static_cast<Node*>(it->second)
```

<a id="sym-297712"></a>

## google::protobuf::Map::InnerMap::iterator_base::iterator_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 512 · function

```
google::protobuf::Map::InnerMap::iterator_base::iterator_base()
```

AST · строки 512–512

```
512 Инициализирует — : node_(nullptr), m_(nullptr), bucket_index_(0)
512 Пустое тело функции.
```

<a id="sym-297713"></a>

## google::protobuf::Map::InnerMap::iterator_base::iterator_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 514 · function

```
google::protobuf::Map::InnerMap::iterator_base::iterator_base(const InnerMap * m)
```

AST · строки 514–516

```
514 Инициализирует — : m_(m)
515 Вызывает SearchFrom(m->index_of_first_non_null_)
```

<a id="sym-297714"></a>

## google::protobuf::Map::InnerMap::iterator_base::iterator_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 522 · function

```
google::protobuf::Map::InnerMap::iterator_base::iterator_base(const iterator_base<U> & it)
```

AST · строки 522–523

```
523 Инициализирует — : node_(it.node_), m_(it.m_), bucket_index_(it.bucket_index_)
523 Пустое тело функции.
```

<a id="sym-297715"></a>

## google::protobuf::Map::InnerMap::iterator_base::iterator_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 525 · function

```
google::protobuf::Map::InnerMap::iterator_base::iterator_base(Node * n,const InnerMap * m,size_type index)
```

AST · строки 525–526

```
526 Инициализирует — : node_(n), m_(m), bucket_index_(index)
526 Пустое тело функции.
```

<a id="sym-297716"></a>

## google::protobuf::Map::InnerMap::iterator_base::iterator_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 528 · function

```
google::protobuf::Map::InnerMap::iterator_base::iterator_base(TreeIterator tree_it,const InnerMap * m,size_type index)
```

AST · строки 528–533

```
529 Инициализирует — : node_(NodeFromTreeIterator(tree_it)), m_(m), bucket_index_(index)
532 Вызывает GOOGLE_DCHECK_EQ(bucket_index_ % 2, 0u)
```

<a id="sym-297717"></a>

## google::protobuf::Map::InnerMap::iterator_base::SearchFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 537 · function

```
void google::protobuf::Map::InnerMap::iterator_base::SearchFrom(size_type start_bucket)
```

AST · строки 537–553

```
538 Вызывает GOOGLE_DCHECK(m_->index_of_first_non_null_ == m_->num_buckets_ || m_->table_[m_->index_of_first_non_null_] != nullptr)
540 Записывает в node_ значение nullptr
541 Цикл — for (bucket_index_ = start_bucket; bucket_index_ < m_->num_buckets_; bucket_index_++)
543   Если (m_->TableEntryIsNonEmptyList(bucket_index_))
544     Записывает в node_ значение static_cast<Node*>(m_->table_[bucket_index_])
545     Выходит из ближайшего цикла или switch — break;
546   Иначе
546     Если (m_->TableEntryIsTree(bucket_index_))
547       Объявляет — Tree* tree = static_cast<Tree*>(m_->table_[bucket_index_]);
548       Вызывает GOOGLE_DCHECK(!tree->empty())
549       Записывает в node_ значение NodeFromTreeIterator(tree->begin())
550       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-297718"></a>

## google::protobuf::Map::InnerMap::iterator_base::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 555 · function

```
reference google::protobuf::Map::InnerMap::iterator_base::operator *() const
```

AST · строки 555–555

```
555 Возвращает node_->kv
```

<a id="sym-297719"></a>

## google::protobuf::Map::InnerMap::iterator_base::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 556 · function

```
pointer google::protobuf::Map::InnerMap::iterator_base::operator ->() const
```

AST с фрагментами · строки 556–556

```
556 Возвращает &(operator*())
```

<a id="sym-297720"></a>

## google::protobuf::Map::InnerMap::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 558 · function

```
bool google::protobuf::Map::InnerMap::operator ==(const iterator_base & a,const iterator_base & b)
```

Результат определяет оператор == для левого операнда a.node_ и правого операнда b.node_.

AST · строки 558–560

```
559 Возвращает a.node_ == b.node_
```

<a id="sym-297721"></a>

## google::protobuf::Map::InnerMap::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 561 · function

```
bool google::protobuf::Map::InnerMap::operator !=(const iterator_base & a,const iterator_base & b)
```

Результат определяет оператор != для левого операнда a.node_ и правого операнда b.node_.

AST · строки 561–563

```
562 Возвращает a.node_ != b.node_
```

<a id="sym-297722"></a>

## google::protobuf::Map::InnerMap::iterator_base::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 565 · function

```
iterator_base & google::protobuf::Map::InnerMap::iterator_base::operator ++()
```

Границы Ctags · строки 565–584

```
566 Если (node_->next == nullptr)
567   Объявляет — TreeIterator tree_it;
568   Объявляет — const bool is_list = revalidate_if_necessary(&tree_it);
569   Если (is_list)
570     Вызывает SearchFrom(bucket_index_ + 1)
571   Иначе
572     Вызывает GOOGLE_DCHECK_EQ(bucket_index_ & 1, 0u)
573     Объявляет — Tree* tree = static_cast<Tree*>(m_->table_[bucket_index_]);
574     Если (++tree_it == tree->end())
575       Вызывает SearchFrom(bucket_index_ + 2)
576     Иначе
577       Записывает в node_ значение NodeFromTreeIterator(tree_it)
580 Иначе
581   Записывает в node_ значение node_->next
583 Возвращает *this
```

<a id="sym-297723"></a>

## google::protobuf::Map::InnerMap::iterator_base::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 586 · function

```
iterator_base google::protobuf::Map::InnerMap::iterator_base::operator ++(int)
```

AST · строки 586–590

```
587 Объявляет — iterator_base tmp = *this;
588 Операция — ++*this
589 Возвращает tmp
```

<a id="sym-297724"></a>

## google::protobuf::Map::InnerMap::iterator_base::revalidate_if_necessary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 596 · function

```
bool google::protobuf::Map::InnerMap::iterator_base::revalidate_if_necessary(TreeIterator * it)
```

AST · строки 596–619

```
597 Вызывает GOOGLE_DCHECK(node_ != nullptr && m_ != nullptr)
599 Обновляет bucket_index_ операцией &= с (m_->num_buckets_ - 1)
601 Если (m_->table_[bucket_index_] == static_cast<void*>(node_))
601   Возвращает true
604 Если (m_->TableEntryIsNonEmptyList(bucket_index_))
605   Объявляет — Node* l = static_cast<Node*>(m_->table_[bucket_index_]);
606   Цикл с условием — while ((l = l->next) != nullptr)
607     Если (l == node_)
608       Возвращает true
616 Объявляет — iterator_base i(m_->find(node_->kv.first, it));
617 Записывает в bucket_index_ значение i.bucket_index_
618 Возвращает m_->TableEntryIsList(bucket_index_)
```

<a id="sym-297725"></a>

## google::protobuf::Map::InnerMap::arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 630 · function

```
Arena * google::protobuf::Map::InnerMap::arena() const
```

Возвращает результат alloc_.arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает alloc_.arena()
```

<a id="sym-297726"></a>

## google::protobuf::Map::InnerMap::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 632 · function

```
void google::protobuf::Map::InnerMap::Swap(InnerMap * other)
```

AST · строки 632–639

```
633 Вызывает std::swap(num_elements_, other->num_elements_)
634 Вызывает std::swap(num_buckets_, other->num_buckets_)
635 Вызывает std::swap(seed_, other->seed_)
636 Вызывает std::swap(index_of_first_non_null_, other->index_of_first_non_null_)
637 Вызывает std::swap(table_, other->table_)
638 Вызывает std::swap(alloc_, other->alloc_)
```

<a id="sym-297727"></a>

## google::protobuf::Map::InnerMap::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 641 · function

```
iterator google::protobuf::Map::InnerMap::begin()
```

Возвращает результат iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–641

```
641 Возвращает iterator(this)
```

<a id="sym-297728"></a>

## google::protobuf::Map::InnerMap::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 642 · function

```
iterator google::protobuf::Map::InnerMap::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает iterator()
```

<a id="sym-297729"></a>

## google::protobuf::Map::InnerMap::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 643 · function

```
const_iterator google::protobuf::Map::InnerMap::begin() const
```

Возвращает результат const_iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–643

```
643 Возвращает const_iterator(this)
```

<a id="sym-297730"></a>

## google::protobuf::Map::InnerMap::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 644 · function

```
const_iterator google::protobuf::Map::InnerMap::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает const_iterator()
```

<a id="sym-297731"></a>

## google::protobuf::Map::InnerMap::clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 646 · function

```
void google::protobuf::Map::InnerMap::clear()
```

AST · строки 646–675

```
647 Цикл — for (size_type b = 0; b < num_buckets_; b++)
648   Если (TableEntryIsNonEmptyList(b))
649     Объявляет — Node* node = static_cast<Node*>(table_[b]);
650     Записывает в table_[b] значение nullptr
651     Тело цикла — do
652       Объявляет — Node* next = node->next;
653       Вызывает DestroyNode(node)
654       Записывает в node значение next
651     Условие продолжения — (node != nullptr)
656   Иначе
656     Если (TableEntryIsTree(b))
657       Объявляет — Tree* tree = static_cast<Tree*>(table_[b]);
658       Вызывает GOOGLE_DCHECK(table_[b] == table_[b + 1] && (b & 1) == 0)
659       Записывает в table_[b] значение table_[b + 1] = nullptr
660       Объявляет — typename Tree::iterator tree_it = tree->begin();
661       Тело цикла — do
662         Объявляет — Node* node = NodeFromTreeIterator(tree_it);
663         Объявляет — typename Tree::iterator next = tree_it;
664         Операция — ++next
665         Вызывает tree->erase(tree_it)
666         Вызывает DestroyNode(node)
667         Записывает в tree_it значение next
661       Условие продолжения — (tree_it != tree->end())
669       Вызывает DestroyTree(tree)
670       Операция — b++
673 Записывает в num_elements_ значение 0
674 Записывает в index_of_first_non_null_ значение num_buckets_
```

<a id="sym-297732"></a>

## google::protobuf::Map::InnerMap::hash_function

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 677 · function

```
const hasher & google::protobuf::Map::InnerMap::hash_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 677–677

```
677 Возвращает *this
```

<a id="sym-297733"></a>

## google::protobuf::Map::InnerMap::max_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 679 · function

```
size_type google::protobuf::Map::InnerMap::max_size()
```

AST · строки 679–681

```
680 Возвращает static_cast<size_type>(1) << (sizeof(void**) >= 8 ? 60 : 28)
```

<a id="sym-297734"></a>

## google::protobuf::Map::InnerMap::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 682 · function

```
size_type google::protobuf::Map::InnerMap::size() const
```

AST · строки 682–682

```
682 Возвращает num_elements_
```

<a id="sym-297735"></a>

## google::protobuf::Map::InnerMap::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 683 · function

```
bool google::protobuf::Map::InnerMap::empty() const
```

AST · строки 683–683

```
683 Возвращает size() == 0
```

<a id="sym-297736"></a>

## google::protobuf::Map::InnerMap::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 686 · function

```
iterator google::protobuf::Map::InnerMap::find(const K & k)
```

AST · строки 686–688

```
687 Возвращает iterator(FindHelper(k).first)
```

<a id="sym-297737"></a>

## google::protobuf::Map::InnerMap::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 691 · function

```
const_iterator google::protobuf::Map::InnerMap::find(const K & k) const
```

AST · строки 691–693

```
692 Возвращает FindHelper(k).first
```

<a id="sym-297738"></a>

## google::protobuf::Map::InnerMap::insert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 698 · function

```
std::pair<iterator,bool> google::protobuf::Map::InnerMap::insert(K && k)
```

AST · строки 698–724

```
699 Объявляет — std::pair<const_iterator, size_type> p = FindHelper(k);
701 Если (p.first.node_ != nullptr)
702   Возвращает std::make_pair(iterator(p.first), false)
704 Если (ResizeIfLoadIsOutOfRange(num_elements_ + 1))
705   Записывает в p значение FindHelper(k)
707 Объявляет — const size_type b = p.second;
709 Операция — using TypeToInit = typename std::conditional< std::is_same<typename std::decay<K>::type, key_type>::value, K&&, key_type>::type;
712 Объявляет — Node* node = Alloc<Node>(1);
716 Вызывает Arena::CreateInArenaStorage(const_cast<Key*>(&node->kv.first), alloc_.arena(), static_cast<TypeToInit>(std::forward<K>(k)))
719 Вызывает Arena::CreateInArenaStorage(&node->kv.second, alloc_.arena())
721 Объявляет — iterator result = InsertUnique(b, node);
722 Операция — ++num_elements_
723 Возвращает std::make_pair(result, true)
```

<a id="sym-297739"></a>

## google::protobuf::Map::InnerMap::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 727 · function

```
value_type & google::protobuf::Map::InnerMap::operator [](K && k)
```

Границы Ctags · строки 727–729

```
728 Возвращает *insert(std::forward<K>(k)).first
```

<a id="sym-297740"></a>

## google::protobuf::Map::InnerMap::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 731 · function

```
void google::protobuf::Map::InnerMap::erase(iterator it)
```

AST · строки 731–762

```
732 Вызывает GOOGLE_DCHECK_EQ(it.m_, this)
733 Объявляет — typename Tree::iterator tree_it;
734 Объявляет — const bool is_list = it.revalidate_if_necessary(&tree_it);
735 Объявляет — size_type b = it.bucket_index_;
736 Объявляет — Node* const item = it.node_;
737 Если (is_list)
738   Вызывает GOOGLE_DCHECK(TableEntryIsNonEmptyList(b))
739   Объявляет — Node* head = static_cast<Node*>(table_[b]);
740   Записывает в head значение EraseFromLinkedList(item, head)
741   Записывает в table_[b] значение static_cast<void*>(head)
742 Иначе
743   Вызывает GOOGLE_DCHECK(TableEntryIsTree(b))
744   Объявляет — Tree* tree = static_cast<Tree*>(table_[b]);
745   Вызывает tree->erase(tree_it)
746   Если (tree->empty())
749     Обновляет b операцией &= с ~static_cast<size_type>(1)
750     Вызывает DestroyTree(tree)
751     Записывает в table_[b] значение table_[b + 1] = nullptr
754 Вызывает DestroyNode(item)
755 Операция — --num_elements_
756 Если (PROTOBUF_PREDICT_FALSE(b == index_of_first_non_null_))
757   Цикл с условием — while (index_of_first_non_null_ < num_buckets_ && table_[index_of_first_non_null_] == nullptr)
759     Операция — ++index_of_first_non_null_
```

<a id="sym-297741"></a>

## google::protobuf::Map::InnerMap::SpaceUsedInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 764 · function

```
size_t google::protobuf::Map::InnerMap::SpaceUsedInternal() const
```

AST · строки 764–767

```
765 Возвращает internal::SpaceUsedInTable<Key>(table_, num_buckets_, num_elements_, sizeof(Node))
```

<a id="sym-297742"></a>

## google::protobuf::Map::InnerMap::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 770 · function

```
const_iterator google::protobuf::Map::InnerMap::find(const Key & k,TreeIterator * it) const
```

AST · строки 770–772

```
771 Возвращает FindHelper(k, it).first
```

<a id="sym-297743"></a>

## google::protobuf::Map::InnerMap::FindHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 774 · function

```
std::pair<const_iterator,size_type> google::protobuf::Map::InnerMap::FindHelper(const K & k) const
```

Возвращает результат FindHelper с аргументами k, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–776

```
775 Возвращает FindHelper(k, nullptr)
```

<a id="sym-297744"></a>

## google::protobuf::Map::InnerMap::FindHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 778 · function

```
std::pair<const_iterator,size_type> google::protobuf::Map::InnerMap::FindHelper(const K & k,TreeIterator * it) const
```

AST · строки 778–801

```
780 Объявляет — size_type b = BucketNumber(k);
781 Если (TableEntryIsNonEmptyList(b))
782   Объявляет — Node* node = static_cast<Node*>(table_[b]);
783   Тело цикла — do
784     Если (internal::TransparentSupport<Key>::Equals(node->kv.first, k))
785       Возвращает std::make_pair(const_iterator(node, this, b), b)
786     Иначе
787       Записывает в node значение node->next
783   Условие продолжения — (node != nullptr)
790 Иначе
790   Если (TableEntryIsTree(b))
791     Вызывает GOOGLE_DCHECK_EQ(table_[b], table_[b ^ 1])
792     Обновляет b операцией &= с ~static_cast<size_t>(1)
793     Объявляет — Tree* tree = static_cast<Tree*>(table_[b]);
794     Объявляет — auto tree_it = tree->find(k);
795     Если (tree_it != tree->end())
796       Если (it != nullptr)
796         Записывает в *it значение tree_it
797       Возвращает std::make_pair(const_iterator(tree_it, this, b), b)
800 Возвращает std::make_pair(end(), b)
```

<a id="sym-297745"></a>

## google::protobuf::Map::InnerMap::InsertUnique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 807 · function

```
iterator google::protobuf::Map::InnerMap::InsertUnique(size_type b,Node * node)
```

AST · строки 807–837

```
808 Вызывает GOOGLE_DCHECK(index_of_first_non_null_ == num_buckets_ || table_[index_of_first_non_null_] != nullptr)
814 Объявляет — iterator result;
815 Вызывает GOOGLE_DCHECK(find(node->kv.first) == end())
816 Если (TableEntryIsEmpty(b))
817   Записывает в result значение InsertUniqueInList(b, node)
818 Иначе
818   Если (TableEntryIsNonEmptyList(b))
819     Если (PROTOBUF_PREDICT_FALSE(TableEntryIsTooLong(b)))
820       Вызывает TreeConvert(b)
821       Записывает в result значение InsertUniqueInTree(b, node)
822       Вызывает GOOGLE_DCHECK_EQ(result.bucket_index_, b & ~static_cast<size_type>(1))
823     Иначе
826       Возвращает InsertUniqueInList(b, node)
828   Иначе
831     Возвращает InsertUniqueInTree(b, node)
834 Записывает в index_of_first_non_null_ значение (std::min)(index_of_first_non_null_, result.bucket_index_)
836 Возвращает result
```

<a id="sym-297746"></a>

## google::protobuf::Map::InnerMap::ShouldInsertAfterHead

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 843 · function

```
bool google::protobuf::Map::InnerMap::ShouldInsertAfterHead(void * node)
```

AST · строки 843–851

```
844 Ветка препроцессора — #ifdef NDEBUG
845   Операция — (void)node
846   Возвращает false
847   Ветка препроцессора — #else
849     Возвращает (reinterpret_cast<uintptr_t>(node) ^ seed_) % 13 > 6
```

<a id="sym-297747"></a>

## google::protobuf::Map::InnerMap::InsertUniqueInList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 855 · function

```
iterator google::protobuf::Map::InnerMap::InsertUniqueInList(size_type b,Node * node)
```

AST · строки 855–866

```
856 Если (table_[b] != nullptr && ShouldInsertAfterHead(node))
857   Объявляет — Node* first = static_cast<Node*>(table_[b]);
858   Записывает в node->next значение first->next
859   Записывает в first->next значение node
860   Возвращает iterator(node, this, b)
863 Записывает в node->next значение static_cast<Node*>(table_[b])
864 Записывает в table_[b] значение static_cast<void*>(node)
865 Возвращает iterator(node, this, b)
```

<a id="sym-297748"></a>

## google::protobuf::Map::InnerMap::InsertUniqueInTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 870 · function

```
iterator google::protobuf::Map::InnerMap::InsertUniqueInTree(size_type b,Node * node)
```

AST · строки 870–877

```
871 Вызывает GOOGLE_DCHECK_EQ(table_[b], table_[b ^ 1])
873 Записывает в node->next значение nullptr
874 Возвращает iterator( static_cast<Tree*>(table_[b])->insert({node->kv.first, node}).first, this, b & ~static_cast<size_t>(1))
```

<a id="sym-297749"></a>

## google::protobuf::Map::InnerMap::ResizeIfLoadIsOutOfRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 887 · function

```
bool google::protobuf::Map::InnerMap::ResizeIfLoadIsOutOfRange(size_type new_size)
```

AST · строки 887–918

```
888 Объявляет — const size_type kMaxMapLoadTimes16 = 12;
889 Объявляет — const size_type hi_cutoff = num_buckets_ * kMaxMapLoadTimes16 / 16;
890 Объявляет — const size_type lo_cutoff = hi_cutoff / 4;
894 Если (PROTOBUF_PREDICT_FALSE(new_size >= hi_cutoff))
895   Если (num_buckets_ <= max_size() / 2)
896     Вызывает Resize(num_buckets_ * 2)
897     Возвращает true
899 Иначе
899   Если (PROTOBUF_PREDICT_FALSE(new_size <= lo_cutoff && num_buckets_ > kMinTableSize))
901     Объявляет — size_type lg2_of_size_reduction_factor = 1;
905     Объявляет — const size_type hypothetical_size = new_size * 5 / 4 + 1;
906     Цикл с условием — while ((hypothetical_size << lg2_of_size_reduction_factor) < hi_cutoff)
908       Операция — ++lg2_of_size_reduction_factor
910     Объявляет — size_type new_num_buckets = std::max<size_type>( kMinTableSize, num_buckets_ >> lg2_of_size_reduction_factor);
912     Если (new_num_buckets != num_buckets_)
913       Вызывает Resize(new_num_buckets)
914       Возвращает true
917 Возвращает false
```

<a id="sym-297750"></a>

## google::protobuf::Map::InnerMap::Resize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 921 · function

```
void google::protobuf::Map::InnerMap::Resize(size_t new_num_buckets)
```

AST · строки 921–946

```
922 Если (num_buckets_ == internal::kGlobalEmptyTableSize)
925   Записывает в num_buckets_ значение index_of_first_non_null_ = kMinTableSize
926   Записывает в table_ значение CreateEmptyTable(num_buckets_)
927   Записывает в seed_ значение Seed()
928   Завершает вызов без значения
931 Вызывает GOOGLE_DCHECK_GE(new_num_buckets, kMinTableSize)
932 Объявляет — void** const old_table = table_;
933 Объявляет — const size_type old_table_size = num_buckets_;
934 Записывает в num_buckets_ значение new_num_buckets
935 Записывает в table_ значение CreateEmptyTable(num_buckets_)
936 Объявляет — const size_type start = index_of_first_non_null_;
937 Записывает в index_of_first_non_null_ значение num_buckets_
938 Цикл — for (size_type i = start; i < old_table_size; i++)
939   Если (internal::TableEntryIsNonEmptyList(old_table, i))
940     Вызывает TransferList(old_table, i)
941   Иначе
941     Если (internal::TableEntryIsTree(old_table, i))
942       Вызывает TransferTree(old_table, i++)
945 Вызывает Dealloc<void*>(old_table, old_table_size)
```

<a id="sym-297751"></a>

## google::protobuf::Map::InnerMap::TransferList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 948 · function

```
void google::protobuf::Map::InnerMap::TransferList(void * const * table,size_type index)
```

AST · строки 948–955

```
949 Объявляет — Node* node = static_cast<Node*>(table[index]);
950 Тело цикла — do
951   Объявляет — Node* next = node->next;
952   Вызывает InsertUnique(BucketNumber(node->kv.first), node)
953   Записывает в node значение next
950 Условие продолжения — (node != nullptr)
```

<a id="sym-297752"></a>

## google::protobuf::Map::InnerMap::TransferTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 957 · function

```
void google::protobuf::Map::InnerMap::TransferTree(void * const * table,size_type index)
```

AST · строки 957–965

```
958 Объявляет — Tree* tree = static_cast<Tree*>(table[index]);
959 Объявляет — typename Tree::iterator tree_it = tree->begin();
960 Тело цикла — do
961   Вызывает InsertUnique(BucketNumber(std::cref(tree_it->first).get()), NodeFromTreeIterator(tree_it))
960 Условие продолжения — (++tree_it != tree->end())
964 Вызывает DestroyTree(tree)
```

<a id="sym-297753"></a>

## google::protobuf::Map::InnerMap::EraseFromLinkedList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 967 · function

```
Node * google::protobuf::Map::InnerMap::EraseFromLinkedList(Node * item,Node * head)
```

AST · строки 967–974

```
968 Если (head == item)
969   Возвращает head->next
970 Иначе
971   Записывает в head->next значение EraseFromLinkedList(item, head->next)
972   Возвращает head
```

<a id="sym-297754"></a>

## google::protobuf::Map::InnerMap::TableEntryIsEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 976 · function

```
bool google::protobuf::Map::InnerMap::TableEntryIsEmpty(size_type b) const
```

Возвращает результат internal::TableEntryIsEmpty с аргументами table_, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 976–978

```
977 Возвращает internal::TableEntryIsEmpty(table_, b)
```

<a id="sym-297755"></a>

## google::protobuf::Map::InnerMap::TableEntryIsNonEmptyList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 979 · function

```
bool google::protobuf::Map::InnerMap::TableEntryIsNonEmptyList(size_type b) const
```

Возвращает результат internal::TableEntryIsNonEmptyList с аргументами table_, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–981

```
980 Возвращает internal::TableEntryIsNonEmptyList(table_, b)
```

<a id="sym-297756"></a>

## google::protobuf::Map::InnerMap::TableEntryIsTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 982 · function

```
bool google::protobuf::Map::InnerMap::TableEntryIsTree(size_type b) const
```

Возвращает результат internal::TableEntryIsTree с аргументами table_, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–984

```
983 Возвращает internal::TableEntryIsTree(table_, b)
```

<a id="sym-297757"></a>

## google::protobuf::Map::InnerMap::TableEntryIsList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 985 · function

```
bool google::protobuf::Map::InnerMap::TableEntryIsList(size_type b) const
```

Возвращает результат internal::TableEntryIsList с аргументами table_, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–987

```
986 Возвращает internal::TableEntryIsList(table_, b)
```

<a id="sym-297758"></a>

## google::protobuf::Map::InnerMap::TreeConvert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 989 · function

```
void google::protobuf::Map::InnerMap::TreeConvert(size_type b)
```

AST с фрагментами · строки 989–997

```
990 Вызывает GOOGLE_DCHECK(!TableEntryIsTree(b) && !TableEntryIsTree(b ^ 1))
991 Объявляет — Tree* tree = Arena::Create<Tree>(alloc_.arena(), typename Tree::key_compare(), typename Tree::allocator_type(alloc_));
994 Объявляет — size_type count = CopyListToTree(b, tree) + CopyListToTree(b ^ 1, tree);
995 Вызывает GOOGLE_DCHECK_EQ(count, tree->size())
996 Записывает в table_[b] значение table_[b ^ 1] = static_cast<void*>(tree)
```

<a id="sym-297759"></a>

## google::protobuf::Map::InnerMap::CopyListToTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1001 · function

```
size_type google::protobuf::Map::InnerMap::CopyListToTree(size_type b,Tree * tree)
```

AST · строки 1001–1012

```
1002 Объявляет — size_type count = 0;
1003 Объявляет — Node* node = static_cast<Node*>(table_[b]);
1004 Цикл с условием — while (node != nullptr)
1005   Вызывает tree->insert({node->kv.first, node})
1006   Операция — ++count
1007   Объявляет — Node* next = node->next;
1008   Записывает в node->next значение nullptr
1009   Записывает в node значение next
1011 Возвращает count
```

<a id="sym-297760"></a>

## google::protobuf::Map::InnerMap::TableEntryIsTooLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1016 · function

```
bool google::protobuf::Map::InnerMap::TableEntryIsTooLong(size_type b)
```

AST · строки 1016–1027

```
1017 Объявляет — const size_type kMaxLength = 8;
1018 Объявляет — size_type count = 0;
1019 Объявляет — Node* node = static_cast<Node*>(table_[b]);
1020 Тело цикла — do
1021   Операция — ++count
1022   Записывает в node значение node->next
1020 Условие продолжения — (node != nullptr)
1025 Вызывает GOOGLE_DCHECK_LE(count, kMaxLength)
1026 Возвращает count >= kMaxLength
```

<a id="sym-297761"></a>

## google::protobuf::Map::InnerMap::BucketNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1030 · function

```
size_type google::protobuf::Map::InnerMap::BucketNumber(const K & k) const
```

AST · строки 1030–1040

```
1033 Объявляет — uint64_t h = hash_function()(k) ^ seed_;
1038 Объявляет — constexpr uint64_t kPhi = uint64_t{0x9e3779b97f4a7c15};
1039 Возвращает ((kPhi * h) >> 32) & (num_buckets_ - 1)
```

<a id="sym-297762"></a>

## google::protobuf::Map::InnerMap::TableSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1044 · function

```
size_type google::protobuf::Map::InnerMap::TableSize(size_type n)
```

AST · строки 1044–1048

```
1045 Возвращает n < static_cast<size_type>(kMinTableSize) ? static_cast<size_type>(kMinTableSize) : n
```

<a id="sym-297763"></a>

## google::protobuf::Map::InnerMap::Alloc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1052 · function

```
U * google::protobuf::Map::InnerMap::Alloc(size_type n)
```

AST · строки 1052–1055

```
1053 Операция — using alloc_type = typename Allocator::template rebind<U>::other;
1054 Возвращает alloc_type(alloc_).allocate(n)
```

<a id="sym-297764"></a>

## google::protobuf::Map::InnerMap::Dealloc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1059 · function

```
void google::protobuf::Map::InnerMap::Dealloc(U * t,size_type n)
```

AST · строки 1059–1062

```
1060 Операция — using alloc_type = typename Allocator::template rebind<U>::other;
1061 Вызывает alloc_type(alloc_).deallocate(t, n)
```

<a id="sym-297765"></a>

## google::protobuf::Map::InnerMap::DestroyNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1064 · function

```
void google::protobuf::Map::InnerMap::DestroyNode(Node * node)
```

AST · строки 1064–1068

```
1065 Если (alloc_.arena() == nullptr)
1066   Операция — delete node
```

<a id="sym-297766"></a>

## google::protobuf::Map::InnerMap::DestroyTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1070 · function

```
void google::protobuf::Map::InnerMap::DestroyTree(Tree * tree)
```

AST · строки 1070–1074

```
1071 Если (alloc_.arena() == nullptr)
1072   Операция — delete tree
```

<a id="sym-297767"></a>

## google::protobuf::Map::InnerMap::CreateEmptyTable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1076 · function

```
void ** google::protobuf::Map::InnerMap::CreateEmptyTable(size_type n)
```

AST · строки 1076–1082

```
1077 Вызывает GOOGLE_DCHECK(n >= kMinTableSize)
1078 Вызывает GOOGLE_DCHECK_EQ(n & (n - 1), 0u)
1079 Объявляет — void** result = Alloc<void*>(n);
1080 Вызывает memset(result, 0, n * sizeof(result[0]))
1081 Возвращает result
```

<a id="sym-297768"></a>

## google::protobuf::Map::InnerMap::Seed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1085 · function

```
size_type google::protobuf::Map::InnerMap::Seed() const
```

AST · строки 1085–1109

```
1089 Объявляет — size_type s = reinterpret_cast<uintptr_t>(this) >> 4;
1090 Ветка препроцессора — #if !defined(GOOGLE_PROTOBUF_NO_RDTSC)
1091   Ветка препроцессора — #if defined(__APPLE__)
1094     Обновляет s операцией += с mach_absolute_time()
1095     Ветка препроцессора — #elif defined(__x86_64__) && defined(__GNUC__)
1096       Объявляет — uint32_t hi, lo;
1097       Операция — asm volatile("rdtsc" : "=a"(lo), "=d"(hi))
1098       Обновляет s операцией += с ((static_cast<uint64_t>(hi) << 32) | lo)
1099       Ветка препроцессора — #elif defined(__aarch64__) && defined(__GNUC__)
1103         Объявляет — uint64_t virtual_timer_value;
1104         Операция — asm volatile("mrs %0, cntvct_el0" : "=r"(virtual_timer_value))
1105         Обновляет s операцией += с virtual_timer_value
1108 Возвращает s
```

<a id="sym-297769"></a>

## google::protobuf::Map::InnerMap::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1121 · prototype

```
google::protobuf::Map::InnerMap::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(InnerMap)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297770"></a>

## google::protobuf::Map::const_iterator::const_iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1140 · function

```
google::protobuf::Map::const_iterator::const_iterator()
```

AST · строки 1140–1140

```
1140 Пустое тело функции.
```

<a id="sym-297771"></a>

## google::protobuf::Map::const_iterator::const_iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1141 · function

```
google::protobuf::Map::const_iterator::const_iterator(const InnerIt & it)
```

AST · строки 1141–1141

```
1141 Инициализирует — : it_(it)
1141 Пустое тело функции.
```

<a id="sym-297772"></a>

## google::protobuf::Map::const_iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1143 · function

```
const_reference google::protobuf::Map::const_iterator::operator *() const
```

AST · строки 1143–1143

```
1143 Возвращает *it_
```

<a id="sym-297773"></a>

## google::protobuf::Map::const_iterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1144 · function

```
const_pointer google::protobuf::Map::const_iterator::operator ->() const
```

AST с фрагментами · строки 1144–1144

```
1144 Возвращает &(operator*())
```

<a id="sym-297774"></a>

## google::protobuf::Map::const_iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1146 · function

```
const_iterator & google::protobuf::Map::const_iterator::operator ++()
```

Границы Ctags · строки 1146–1149

```
1147 Операция — ++it_
1148 Возвращает *this
```

<a id="sym-297775"></a>

## google::protobuf::Map::const_iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1150 · function

```
const_iterator google::protobuf::Map::const_iterator::operator ++(int)
```

Возвращает результат const_iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1150

```
1150 Возвращает const_iterator(it_++)
```

<a id="sym-297776"></a>

## google::protobuf::Map::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1152 · function

```
bool google::protobuf::Map::operator ==(const const_iterator & a,const const_iterator & b)
```

Результат определяет оператор == для левого операнда a.it_ и правого операнда b.it_.

AST · строки 1152–1154

```
1153 Возвращает a.it_ == b.it_
```

<a id="sym-297777"></a>

## google::protobuf::Map::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1155 · function

```
bool google::protobuf::Map::operator !=(const const_iterator & a,const const_iterator & b)
```

AST · строки 1155–1157

```
1156 Возвращает !(a == b)
```

<a id="sym-297778"></a>

## google::protobuf::Map::iterator::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1173 · function

```
google::protobuf::Map::iterator::iterator()
```

AST · строки 1173–1173

```
1173 Пустое тело функции.
```

<a id="sym-297779"></a>

## google::protobuf::Map::iterator::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1174 · function

```
google::protobuf::Map::iterator::iterator(const InnerIt & it)
```

AST · строки 1174–1174

```
1174 Инициализирует — : it_(it)
1174 Пустое тело функции.
```

<a id="sym-297780"></a>

## google::protobuf::Map::iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1176 · function

```
reference google::protobuf::Map::iterator::operator *() const
```

AST · строки 1176–1176

```
1176 Возвращает *it_
```

<a id="sym-297781"></a>

## google::protobuf::Map::iterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1177 · function

```
pointer google::protobuf::Map::iterator::operator ->() const
```

AST с фрагментами · строки 1177–1177

```
1177 Возвращает &(operator*())
```

<a id="sym-297782"></a>

## google::protobuf::Map::iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1179 · function

```
iterator & google::protobuf::Map::iterator::operator ++()
```

Границы Ctags · строки 1179–1182

```
1180 Операция — ++it_
1181 Возвращает *this
```

<a id="sym-297783"></a>

## google::protobuf::Map::iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1183 · function

```
iterator google::protobuf::Map::iterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1183

```
1183 Возвращает iterator(it_++)
```

<a id="sym-297784"></a>

## google::protobuf::Map::iterator::operator const_iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1186 · function

```
google::protobuf::Map::iterator::operator const_iterator() const
```

Границы Ctags с фрагментами · строки 1186–1188

```
1187 Возвращает const_iterator(typename InnerMap::const_iterator(it_))
```

<a id="sym-297785"></a>

## google::protobuf::Map::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1190 · function

```
bool google::protobuf::Map::operator ==(const iterator & a,const iterator & b)
```

Результат определяет оператор == для левого операнда a.it_ и правого операнда b.it_.

AST · строки 1190–1192

```
1191 Возвращает a.it_ == b.it_
```

<a id="sym-297786"></a>

## google::protobuf::Map::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1193 · function

```
bool google::protobuf::Map::operator !=(const iterator & a,const iterator & b)
```

AST · строки 1193–1195

```
1194 Возвращает !(a == b)
```

<a id="sym-297787"></a>

## google::protobuf::Map::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1203 · function

```
iterator google::protobuf::Map::begin()
```

AST · строки 1203–1203

```
1203 Возвращает iterator(elements_.begin())
```

<a id="sym-297788"></a>

## google::protobuf::Map::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1204 · function

```
iterator google::protobuf::Map::end()
```

AST · строки 1204–1204

```
1204 Возвращает iterator(elements_.end())
```

<a id="sym-297789"></a>

## google::protobuf::Map::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1205 · function

```
const_iterator google::protobuf::Map::begin() const
```

AST · строки 1205–1205

```
1205 Возвращает const_iterator(elements_.begin())
```

<a id="sym-297790"></a>

## google::protobuf::Map::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1206 · function

```
const_iterator google::protobuf::Map::end() const
```

AST · строки 1206–1206

```
1206 Возвращает const_iterator(elements_.end())
```

<a id="sym-297791"></a>

## google::protobuf::Map::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1207 · function

```
const_iterator google::protobuf::Map::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1207

```
1207 Возвращает begin()
```

<a id="sym-297792"></a>

## google::protobuf::Map::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1208 · function

```
const_iterator google::protobuf::Map::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1208

```
1208 Возвращает end()
```

<a id="sym-297793"></a>

## google::protobuf::Map::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1211 · function

```
size_type google::protobuf::Map::size() const
```

Возвращает результат elements_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1211–1211

```
1211 Возвращает elements_.size()
```

<a id="sym-297794"></a>

## google::protobuf::Map::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1212 · function

```
bool google::protobuf::Map::empty() const
```

AST · строки 1212–1212

```
1212 Возвращает size() == 0
```

<a id="sym-297795"></a>

## google::protobuf::Map::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1216 · function

```
T & google::protobuf::Map::operator [](const key_arg<K> & key)
```

Границы Ctags · строки 1216–1218

```
1217 Возвращает elements_[key].second
```

<a id="sym-297796"></a>

## google::protobuf::Map::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1223 · function

```
T & google::protobuf::Map::operator [](key_arg<K> && key)
```

Границы Ctags · строки 1223–1225

```
1224 Возвращает elements_[std::forward<K>(key)].second
```

<a id="sym-297797"></a>

## google::protobuf::Map::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1228 · function

```
const T & google::protobuf::Map::at(const key_arg<K> & key) const
```

Границы Ctags · строки 1228–1232

```
1229 Объявляет — const_iterator it = find(key);
1230 Операция — GOOGLE_CHECK(it != end()) << "key not found: " << static_cast<Key>(key)
1231 Возвращает it->second
```

<a id="sym-297798"></a>

## google::protobuf::Map::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1235 · function

```
T & google::protobuf::Map::at(const key_arg<K> & key)
```

Границы Ctags · строки 1235–1239

```
1236 Объявляет — iterator it = find(key);
1237 Операция — GOOGLE_CHECK(it != end()) << "key not found: " << static_cast<Key>(key)
1238 Возвращает it->second
```

<a id="sym-297799"></a>

## google::protobuf::Map::count

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1243 · function

```
size_type google::protobuf::Map::count(const key_arg<K> & key) const
```

AST · строки 1243–1245

```
1244 Возвращает find(key) == end() ? 0 : 1
```

<a id="sym-297800"></a>

## google::protobuf::Map::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1248 · function

```
const_iterator google::protobuf::Map::find(const key_arg<K> & key) const
```

AST · строки 1248–1250

```
1249 Возвращает const_iterator(elements_.find(key))
```

<a id="sym-297801"></a>

## google::protobuf::Map::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1252 · function

```
iterator google::protobuf::Map::find(const key_arg<K> & key)
```

AST · строки 1252–1254

```
1253 Возвращает iterator(elements_.find(key))
```

<a id="sym-297802"></a>

## google::protobuf::Map::contains

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1257 · function

```
bool google::protobuf::Map::contains(const key_arg<K> & key) const
```

AST · строки 1257–1259

```
1258 Возвращает find(key) != end()
```

<a id="sym-297803"></a>

## google::protobuf::Map::equal_range

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1262 · function

```
std::pair<const_iterator,const_iterator> google::protobuf::Map::equal_range(const key_arg<K> & key) const
```

AST · строки 1262–1271

```
1264 Объявляет — const_iterator it = find(key);
1265 Если (it == end())
1266   Возвращает std::pair<const_iterator, const_iterator>(it, it)
1267 Иначе
1268   Объявляет — const_iterator begin = it++;
1269   Возвращает std::pair<const_iterator, const_iterator>(begin, it)
```

<a id="sym-297804"></a>

## google::protobuf::Map::equal_range

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1274 · function

```
std::pair<iterator,iterator> google::protobuf::Map::equal_range(const key_arg<K> & key)
```

AST · строки 1274–1282

```
1275 Объявляет — iterator it = find(key);
1276 Если (it == end())
1277   Возвращает std::pair<iterator, iterator>(it, it)
1278 Иначе
1279   Объявляет — iterator begin = it++;
1280   Возвращает std::pair<iterator, iterator>(begin, it)
```

<a id="sym-297805"></a>

## google::protobuf::Map::insert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1285 · function

```
std::pair<iterator,bool> google::protobuf::Map::insert(const value_type & value)
```

AST · строки 1285–1292

```
1286 Объявляет — std::pair<typename InnerMap::iterator, bool> p = elements_.insert(value.first);
1288 Если (p.second)
1289   Записывает в p.first->second значение value.second
1291 Возвращает std::pair<iterator, bool>(iterator(p.first), p.second)
```

<a id="sym-297806"></a>

## google::protobuf::Map::insert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1294 · function

```
void google::protobuf::Map::insert(InputIt first,InputIt last)
```

AST с фрагментами · строки 1294–1301

```
1295 Цикл — for (InputIt it = first; it != last; ++it)
1296   Объявляет — iterator exist_it = find(it->first);
1297   Если (exist_it == end())
1298     Фрагмент с неоднозначным синтаксисом — operator[](it->first) =
1298     Операция — it->second
```

<a id="sym-297807"></a>

## google::protobuf::Map::insert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1302 · function

```
void google::protobuf::Map::insert(std::initializer_list<value_type> values)
```

AST · строки 1302–1304

```
1303 Вызывает insert(values.begin(), values.end())
```

<a id="sym-297808"></a>

## google::protobuf::Map::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1308 · function

```
size_type google::protobuf::Map::erase(const key_arg<K> & key)
```

AST · строки 1308–1316

```
1309 Объявляет — iterator it = find(key);
1310 Если (it == end())
1311   Возвращает 0
1312 Иначе
1313   Вызывает erase(it)
1314   Возвращает 1
```

<a id="sym-297809"></a>

## google::protobuf::Map::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1317 · function

```
iterator google::protobuf::Map::erase(iterator pos)
```

AST · строки 1317–1321

```
1318 Объявляет — iterator i = pos++;
1319 Вызывает elements_.erase(i.it_)
1320 Возвращает pos
```

<a id="sym-297810"></a>

## google::protobuf::Map::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1322 · function

```
void google::protobuf::Map::erase(iterator first,iterator last)
```

AST · строки 1322–1326

```
1323 Цикл с условием — while (first != last)
1324   Записывает в first значение erase(first)
```

<a id="sym-297811"></a>

## google::protobuf::Map::clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1327 · function

```
void google::protobuf::Map::clear()
```

Передаёт управление elements_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1327–1327

```
1327 Вызывает elements_.clear()
```

<a id="sym-297812"></a>

## google::protobuf::Map::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1330 · function

```
Map & google::protobuf::Map::operator =(const Map & other)
```

Границы Ctags · строки 1330–1336

```
1331 Если (this != &other)
1332   Вызывает clear()
1333   Вызывает insert(other.begin(), other.end())
1335 Возвращает *this
```

<a id="sym-297813"></a>

## google::protobuf::Map::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1338 · function

```
void google::protobuf::Map::swap(Map & other)
```

AST · строки 1338–1349

```
1339 Если (arena() == other.arena())
1340   Вызывает InternalSwap(other)
1341 Иначе
1345   Объявляет — Map copy = *this;
1346   Записывает в *this значение other
1347   Записывает в other значение copy
```

<a id="sym-297814"></a>

## google::protobuf::Map::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1351 · function

```
void google::protobuf::Map::InternalSwap(Map & other)
```

Передаёт управление elements_.Swap с аргументами &other.elements_. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1351

```
1351 Вызывает elements_.Swap(&other.elements_)
```

<a id="sym-297815"></a>

## google::protobuf::Map::hash_function

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1355 · function

```
hasher google::protobuf::Map::hash_function() const
```

Возвращает результат elements_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1355–1355

```
1355 Возвращает elements_.hash_function()
```

<a id="sym-297816"></a>

## google::protobuf::Map::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1357 · function

```
size_t google::protobuf::Map::SpaceUsedExcludingSelfLong() const
```

AST · строки 1357–1360

```
1358 Если (empty())
1358   Возвращает 0
1359 Возвращает elements_.SpaceUsedInternal() + internal::SpaceUsedInValues(this)
```

<a id="sym-297817"></a>

## google::protobuf::Map::arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map.h, строка 1363 · function

```
Arena * google::protobuf::Map::arena() const
```

Возвращает результат elements_.arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1363–1363

```
1363 Возвращает elements_.arena()
```

<a id="sym-297818"></a>

## google::protobuf::internal::MapEntry::MapEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry.h, строка 97 · function

```
google::protobuf::internal::MapEntry::MapEntry()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-297819"></a>

## google::protobuf::internal::MapEntry::MapEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry.h, строка 98 · function

```
google::protobuf::internal::MapEntry::MapEntry(Arena * arena)
```

AST · строки 98–100

```
99 Инициализирует — : MapEntryImpl<Derived, Message, Key, Value, kKeyFieldType, kValueFieldType>(arena)
100 Пустое тело функции.
```

<a id="sym-297820"></a>

## google::protobuf::internal::MapEntry::~MapEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry.h, строка 101 · function

```
google::protobuf::internal::MapEntry::~MapEntry()
```

AST · строки 101–103

```
102 Вызывает Message::_internal_metadata_.template Delete<UnknownFieldSet>()
```

<a id="sym-297821"></a>

## google::protobuf::internal::MapEntry::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry.h, строка 112 · function

```
size_t google::protobuf::internal::MapEntry::SpaceUsedLong() const
```

AST · строки 112–117

```
113 Объявляет — size_t size = sizeof(Derived);
114 Обновляет size операцией += с KeyTypeHandler::SpaceUsedInMapEntryLong(this->key_)
115 Обновляет size операцией += с ValueTypeHandler::SpaceUsedInMapEntryLong(this->value_)
116 Возвращает size
```

<a id="sym-297822"></a>

## google::protobuf::internal::MapEntry::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry.h, строка 125 · prototype

```
google::protobuf::internal::MapEntry::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapEntry)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297823"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 81 · function

```
void google::protobuf::internal::MoveHelper::Move(T * src,T * dest)
```

AST · строки 81–81

```
81 Записывает в *dest значение *src
```

<a id="sym-297824"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 86 · function

```
void google::protobuf::internal::MoveHelper::Move(T * src,T * dest)
```

AST · строки 86–86

```
86 Записывает в *dest значение *src
```

<a id="sym-297825"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 88 · function

```
void google::protobuf::internal::MoveHelper::Move(T * src,int * dest)
```

AST · строки 88–88

```
88 Записывает в *dest значение static_cast<int>(*src)
```

<a id="sym-297826"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 89 · function

```
void google::protobuf::internal::MoveHelper::Move(int * src,T * dest)
```

AST · строки 89–89

```
89 Записывает в *dest значение static_cast<T>(*src)
```

<a id="sym-297827"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 94 · function

```
void google::protobuf::internal::MoveHelper::Move(T * src,T * dest)
```

Передаёт управление dest->Swap с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает dest->Swap(src)
```

<a id="sym-297828"></a>

## google::protobuf::internal::MoveHelper::Move

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 99 · function

```
void google::protobuf::internal::MoveHelper::Move(T * src,T * dest)
```

AST · строки 99–101

```
100 Записывает в *dest значение std::move(*src)
```

<a id="sym-297829"></a>

## google::protobuf::internal::MapEntryImpl::MapEntryImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 151 · function

```
google::protobuf::internal::MapEntryImpl::MapEntryImpl()
```

AST · строки 151–154

```
152 Инициализирует — : key_(KeyTypeHandler::Constinit()), value_(ValueTypeHandler::Constinit()), _has_bits_{}
154 Пустое тело функции.
```

<a id="sym-297830"></a>

## google::protobuf::internal::MapEntryImpl::MapEntryImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 156 · function

```
google::protobuf::internal::MapEntryImpl::MapEntryImpl(Arena * arena)
```

AST · строки 156–160

```
157 Инициализирует — : Base(arena), key_(KeyTypeHandler::Constinit()), value_(ValueTypeHandler::Constinit()), _has_bits_{}
160 Пустое тело функции.
```

<a id="sym-297831"></a>

## google::protobuf::internal::MapEntryImpl::~MapEntryImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 162 · function

```
google::protobuf::internal::MapEntryImpl::~MapEntryImpl()
```

AST · строки 162–166

```
163 Если (Base::GetArenaForAllocation() != nullptr)
163   Завершает вызов без значения
164 Вызывает KeyTypeHandler::DeleteNoArena(key_)
165 Вызывает ValueTypeHandler::DeleteNoArena(value_)
```

<a id="sym-297832"></a>

## google::protobuf::internal::MapEntryImpl::key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 170 · function

```
const KeyMapEntryAccessorType & google::protobuf::internal::MapEntryImpl::key() const
```

Возвращает результат KeyTypeHandler::GetExternalReference с аргументами key_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–172

```
171 Возвращает KeyTypeHandler::GetExternalReference(key_)
```

<a id="sym-297833"></a>

## google::protobuf::internal::MapEntryImpl::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 173 · function

```
const ValueMapEntryAccessorType & google::protobuf::internal::MapEntryImpl::value() const
```

Возвращает результат ValueTypeHandler::DefaultIfNotInitialized с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–175

```
174 Возвращает ValueTypeHandler::DefaultIfNotInitialized(value_)
```

<a id="sym-297834"></a>

## google::protobuf::internal::MapEntryImpl::mutable_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 176 · function

```
KeyMapEntryAccessorType * google::protobuf::internal::MapEntryImpl::mutable_key()
```

AST · строки 176–179

```
177 Вызывает set_has_key()
178 Возвращает KeyTypeHandler::EnsureMutable(&key_, Base::GetArenaForAllocation())
```

<a id="sym-297835"></a>

## google::protobuf::internal::MapEntryImpl::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 180 · function

```
ValueMapEntryAccessorType * google::protobuf::internal::MapEntryImpl::mutable_value()
```

AST · строки 180–184

```
181 Вызывает set_has_value()
182 Возвращает ValueTypeHandler::EnsureMutable(&value_, Base::GetArenaForAllocation())
```

<a id="sym-297836"></a>

## google::protobuf::internal::MapEntryImpl::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 190 · function

```
std::string google::protobuf::internal::MapEntryImpl::GetTypeName() const
```

AST · строки 190–190

```
190 Возвращает ""
```

<a id="sym-297837"></a>

## google::protobuf::internal::MapEntryImpl::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 192 · function

```
void google::protobuf::internal::MapEntryImpl::CheckTypeAndMergeFrom(const MessageLite & other)
```

AST · строки 192–194

```
193 Вызывает MergeFromInternal(*::google::protobuf::internal::DownCast<const Derived*>(&other))
```

<a id="sym-297838"></a>

## google::protobuf::internal::MapEntryImpl::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 196 · function

```
const char * google::protobuf::internal::MapEntryImpl::_InternalParse(const char * ptr,ParseContext * ctx)
```

AST · строки 196–223

```
197 Цикл с условием — while (!ctx->Done(&ptr))
198   Объявляет — uint32_t tag;
199   Записывает в ptr значение ReadTag(ptr, &tag)
200   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
201   Если (tag == kKeyTag)
202     Вызывает set_has_key()
203     Объявляет — KeyMapEntryAccessorType* key = mutable_key();
204     Записывает в ptr значение KeyTypeHandler::Read(ptr, ctx, key)
205     Если (!Derived::ValidateKey(key))
205       Возвращает nullptr
206   Иначе
206     Если (tag == kValueTag)
207       Вызывает set_has_value()
208       Объявляет — ValueMapEntryAccessorType* value = mutable_value();
209       Записывает в ptr значение ValueTypeHandler::Read(ptr, ctx, value)
210       Если (!Derived::ValidateValue(value))
210         Возвращает nullptr
211     Иначе
212       Если (tag == 0 || WireFormatLite::GetTagWireType(tag) == WireFormatLite::WIRETYPE_END_GROUP)
214         Вызывает ctx->SetLastTag(tag)
215         Возвращает ptr
217       Записывает в ptr значение UnknownFieldParse(tag, static_cast<std::string*>(nullptr), ptr, ctx)
220   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
222 Возвращает ptr
```

<a id="sym-297839"></a>

## google::protobuf::internal::MapEntryImpl::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 225 · function

```
size_t google::protobuf::internal::MapEntryImpl::ByteSizeLong() const
```

AST · строки 225–230

```
226 Объявляет — size_t size = 0;
227 Обновляет size операцией += с kTagSize + static_cast<size_t>(KeyTypeHandler::ByteSize(key()))
228 Обновляет size операцией += с kTagSize + static_cast<size_t>(ValueTypeHandler::ByteSize(value()))
229 Возвращает size
```

<a id="sym-297840"></a>

## google::protobuf::internal::MapEntryImpl::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 232 · function

```
::uint8_t * google::protobuf::internal::MapEntryImpl::_InternalSerialize(::uint8_t * ptr,io::EpsCopyOutputStream * stream) const
```

AST · строки 232–236

```
234 Записывает в ptr значение KeyTypeHandler::Write(kKeyFieldNumber, key(), ptr, stream)
235 Возвращает ValueTypeHandler::Write(kValueFieldNumber, value(), ptr, stream)
```

<a id="sym-297841"></a>

## google::protobuf::internal::MapEntryImpl::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 240 · function

```
int google::protobuf::internal::MapEntryImpl::GetCachedSize() const
```

AST · строки 240–249

```
241 Объявляет — int size = 0;
242 Обновляет size операцией += с has_key() ? static_cast<int>(kTagSize) + KeyTypeHandler::GetCachedSize(key()) : 0
245 Обновляет size операцией += с has_value() ? static_cast<int>(kTagSize) + ValueTypeHandler::GetCachedSize(value()) : 0
248 Возвращает size
```

<a id="sym-297842"></a>

## google::protobuf::internal::MapEntryImpl::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 251 · function

```
bool google::protobuf::internal::MapEntryImpl::IsInitialized() const
```

Возвращает результат ValueTypeHandler::IsInitialized с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–253

```
252 Возвращает ValueTypeHandler::IsInitialized(value_)
```

<a id="sym-297843"></a>

## google::protobuf::internal::MapEntryImpl::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 255 · function

```
Base * google::protobuf::internal::MapEntryImpl::New(Arena * arena) const
```

AST · строки 255–258

```
256 Объявляет — Derived* entry = Arena::CreateMessage<Derived>(arena);
257 Возвращает entry
```

<a id="sym-297844"></a>

## google::protobuf::internal::MapEntryImpl::MergeFromInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 263 · function

```
void google::protobuf::internal::MapEntryImpl::MergeFromInternal(const MapEntryImpl & from)
```

AST · строки 263–277

```
264 Если (from._has_bits_[0])
265   Если (from.has_key())
266     Вызывает KeyTypeHandler::EnsureMutable(&key_, Base::GetArenaForAllocation())
267     Вызывает KeyTypeHandler::Merge(from.key(), &key_, Base::GetArenaForAllocation())
268     Вызывает set_has_key()
270   Если (from.has_value())
271     Вызывает ValueTypeHandler::EnsureMutable(&value_, Base::GetArenaForAllocation())
272     Вызывает ValueTypeHandler::Merge(from.value(), &value_, Base::GetArenaForAllocation())
274     Вызывает set_has_value()
```

<a id="sym-297845"></a>

## google::protobuf::internal::MapEntryImpl::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 280 · function

```
void google::protobuf::internal::MapEntryImpl::Clear()
```

AST · строки 280–285

```
281 Вызывает KeyTypeHandler::Clear(&key_, Base::GetArenaForAllocation())
282 Вызывает ValueTypeHandler::Clear(&value_, Base::GetArenaForAllocation())
283 Вызывает clear_has_key()
284 Вызывает clear_has_value()
```

<a id="sym-297846"></a>

## google::protobuf::internal::MapEntryImpl::Parser::Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 292 · function

```
google::protobuf::internal::MapEntryImpl::Parser::Parser(MapField * mf)
```

AST · строки 292–292

```
292 Инициализирует — : mf_(mf), map_(mf->MutableMap())
292 Пустое тело функции.
```

<a id="sym-297847"></a>

## google::protobuf::internal::MapEntryImpl::Parser::~Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 293 · function

```
google::protobuf::internal::MapEntryImpl::Parser::~Parser()
```

AST · строки 293–296

```
294 Если (entry_ != nullptr && entry_->GetArenaForAllocation() == nullptr)
295   Операция — delete entry_
```

<a id="sym-297848"></a>

## google::protobuf::internal::MapEntryImpl::Parser::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 298 · function

```
const char * google::protobuf::internal::MapEntryImpl::Parser::_InternalParse(const char * ptr,ParseContext * ctx)
```

AST · строки 298–337

```
299 Если (PROTOBUF_PREDICT_TRUE(!ctx->Done(&ptr) && *ptr == kKeyTag))
300   Записывает в ptr значение KeyTypeHandler::Read(ptr + 1, ctx, &key_)
301   Если (PROTOBUF_PREDICT_FALSE(!ptr || !Derived::ValidateKey(&key_)))
302     Возвращает nullptr
304   Если (PROTOBUF_PREDICT_TRUE(!ctx->Done(&ptr) && *ptr == kValueTag))
305     Объявляет — typename Map::size_type map_size = map_->size();
306     Записывает в value_ptr_ значение &(*map_)[key_]
307     Если (PROTOBUF_PREDICT_TRUE(map_size != map_->size()))
308       Операция — using T = typename MapIf<ValueTypeHandler::kIsEnum, int*, Value*>::type;
310       Записывает в ptr значение ValueTypeHandler::Read(ptr + 1, ctx, reinterpret_cast<T>(value_ptr_))
312       Если (PROTOBUF_PREDICT_FALSE(!ptr || !Derived::ValidateValue(value_ptr_)))
314         Вызывает map_->erase(key_)
315         Возвращает nullptr
317       Если (PROTOBUF_PREDICT_TRUE(ctx->Done(&ptr)))
317         Возвращает ptr
318       Если (!ptr)
318         Возвращает nullptr
319       Вызывает NewEntry()
320       Вызывает ValueMover::Move(value_ptr_, entry_->mutable_value())
321       Вызывает map_->erase(key_)
322       Переходит к метке — goto move_key;
324   Иначе
325     Если (!ptr)
325       Возвращает nullptr
327   Вызывает NewEntry()
328   Операция — move_key: KeyMover::Move(&key_, entry_->mutable_key());
330 Иначе
331   Если (!ptr)
331     Возвращает nullptr
332   Вызывает NewEntry()
334 Записывает в ptr значение entry_->_InternalParse(ptr, ctx)
335 Если (ptr)
335   Вызывает UseKeyAndValueFromEntry()
336 Возвращает ptr
```

<a id="sym-297849"></a>

## google::protobuf::internal::MapEntryImpl::Parser::ParseWithEnumValidation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 340 · function

```
const char * google::protobuf::internal::MapEntryImpl::Parser::ParseWithEnumValidation(const char * ptr,ParseContext * ctx,bool (* is_valid)(int),uint32_t field_num,InternalMetadata * metadata)
```

AST · строки 340–354

```
344 Объявляет — auto entry = NewEntry();
345 Записывает в ptr значение entry->_InternalParse(ptr, ctx)
346 Если (!ptr)
346   Возвращает nullptr
347 Если (is_valid(entry->value()))
348   Вызывает UseKeyAndValueFromEntry()
349 Иначе
350   Вызывает WriteLengthDelimited(field_num, entry->SerializeAsString(), metadata->mutable_unknown_fields<UnknownType>())
353 Возвращает ptr
```

<a id="sym-297850"></a>

## google::protobuf::internal::MapEntryImpl::Parser::NewEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 356 · function

```
MapEntryImpl * google::protobuf::internal::MapEntryImpl::Parser::NewEntry()
```

AST · строки 356–356

```
356 Возвращает entry_ = mf_->NewEntry()
```

<a id="sym-297851"></a>

## google::protobuf::internal::MapEntryImpl::Parser::key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 358 · function

```
const Key & google::protobuf::internal::MapEntryImpl::Parser::key() const
```

Границы Ctags · строки 358–358

```
358 Возвращает key_
```

<a id="sym-297852"></a>

## google::protobuf::internal::MapEntryImpl::Parser::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 359 · function

```
const Value & google::protobuf::internal::MapEntryImpl::Parser::value() const
```

Границы Ctags · строки 359–359

```
359 Возвращает *value_ptr_
```

<a id="sym-297853"></a>

## google::protobuf::internal::MapEntryImpl::Parser::entry_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 361 · function

```
const Key & google::protobuf::internal::MapEntryImpl::Parser::entry_key() const
```

Возвращает результат entry_->key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 361–361

```
361 Возвращает entry_->key()
```

<a id="sym-297854"></a>

## google::protobuf::internal::MapEntryImpl::Parser::entry_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 362 · function

```
const Value & google::protobuf::internal::MapEntryImpl::Parser::entry_value() const
```

Возвращает результат entry_->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 362–362

```
362 Возвращает entry_->value()
```

<a id="sym-297855"></a>

## google::protobuf::internal::MapEntryImpl::Parser::UseKeyAndValueFromEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 365 · function

```
void google::protobuf::internal::MapEntryImpl::Parser::UseKeyAndValueFromEntry()
```

AST · строки 365–373

```
370 Записывает в key_ значение entry_->key()
371 Записывает в value_ptr_ значение &(*map_)[key_]
372 Вызывает ValueMover::Move(entry_->mutable_value(), value_ptr_)
```

<a id="sym-297856"></a>

## google::protobuf::internal::MapEntryImpl::Parser::ReadBeyondKeyValuePair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 378 · function

```
bool google::protobuf::internal::MapEntryImpl::Parser::ReadBeyondKeyValuePair(io::CodedInputStream * input)
```

AST · строки 378–386

```
379 Вызывает NewEntry()
380 Вызывает ValueMover::Move(value_ptr_, entry_->mutable_value())
381 Вызывает map_->erase(key_)
382 Вызывает KeyMover::Move(&key_, entry_->mutable_key())
383 Объявляет — const bool result = entry_->MergePartialFromCodedStream(input);
384 Если (result)
384   Вызывает UseKeyAndValueFromEntry()
385 Возвращает result
```

<a id="sym-297857"></a>

## google::protobuf::internal::MapEntryImpl::set_has_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 407 · function

```
void google::protobuf::internal::MapEntryImpl::set_has_key()
```

AST · строки 407–407

```
407 Обновляет _has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-297858"></a>

## google::protobuf::internal::MapEntryImpl::has_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 408 · function

```
bool google::protobuf::internal::MapEntryImpl::has_key() const
```

AST · строки 408–408

```
408 Возвращает (_has_bits_[0] & 0x00000001u) != 0
```

<a id="sym-297859"></a>

## google::protobuf::internal::MapEntryImpl::clear_has_key

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 409 · function

```
void google::protobuf::internal::MapEntryImpl::clear_has_key()
```

AST · строки 409–409

```
409 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-297860"></a>

## google::protobuf::internal::MapEntryImpl::set_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 410 · function

```
void google::protobuf::internal::MapEntryImpl::set_has_value()
```

AST · строки 410–410

```
410 Обновляет _has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-297861"></a>

## google::protobuf::internal::MapEntryImpl::has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 411 · function

```
bool google::protobuf::internal::MapEntryImpl::has_value() const
```

AST · строки 411–411

```
411 Возвращает (_has_bits_[0] & 0x00000002u) != 0
```

<a id="sym-297862"></a>

## google::protobuf::internal::MapEntryImpl::clear_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 412 · function

```
void google::protobuf::internal::MapEntryImpl::clear_has_value()
```

AST · строки 412–412

```
412 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-297863"></a>

## google::protobuf::internal::MapEntryImpl::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 415 · function

```
Arena * google::protobuf::internal::MapEntryImpl::GetArena() const
```

Возвращает результат Base::GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает Base::GetArena()
```

<a id="sym-297864"></a>

## google::protobuf::internal::MapEntryImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 433 · prototype

```
google::protobuf::internal::MapEntryImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapEntryImpl)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297865"></a>

## google::protobuf::internal::MapEntryLite::MapEntryLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 445 · function

```
google::protobuf::internal::MapEntryLite::MapEntryLite()
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-297866"></a>

## google::protobuf::internal::MapEntryLite::MapEntryLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 446 · function

```
google::protobuf::internal::MapEntryLite::MapEntryLite(Arena * arena)
```

AST · строки 446–446

```
446 Инициализирует — : SuperType(arena)
446 Пустое тело функции.
```

<a id="sym-297867"></a>

## google::protobuf::internal::MapEntryLite::~MapEntryLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 447 · function

```
google::protobuf::internal::MapEntryLite::~MapEntryLite()
```

AST · строки 447–449

```
448 Вызывает MessageLite::_internal_metadata_.template Delete<std::string>()
```

<a id="sym-297868"></a>

## google::protobuf::internal::MapEntryLite::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 450 · function

```
void google::protobuf::internal::MapEntryLite::MergeFrom(const MapEntryLite & other)
```

Передаёт управление MergeFromInternal с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 450–450

```
450 Вызывает MergeFromInternal(other)
```

<a id="sym-297869"></a>

## google::protobuf::internal::MapEntryLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 453 · prototype

```
google::protobuf::internal::MapEntryLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapEntryLite)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297870"></a>

## google::protobuf::internal::MapSorterIt::MapSorterIt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 462 · function

```
google::protobuf::internal::MapSorterIt::MapSorterIt(storage_type * ptr)
```

AST · строки 462–462

```
462 Инициализирует — : ptr(ptr)
462 Пустое тело функции.
```

<a id="sym-297871"></a>

## google::protobuf::internal::MapSorterIt::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 463 · function

```
bool google::protobuf::internal::MapSorterIt::operator ==(const MapSorterIt & other) const
```

Результат определяет оператор == для левого операнда ptr и правого операнда other.ptr.

AST · строки 463–463

```
463 Возвращает ptr == other.ptr
```

<a id="sym-297872"></a>

## google::protobuf::internal::MapSorterIt::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 464 · function

```
bool google::protobuf::internal::MapSorterIt::operator !=(const MapSorterIt & other) const
```

AST · строки 464–464

```
464 Возвращает !(*this == other)
```

<a id="sym-297873"></a>

## google::protobuf::internal::MapSorterIt::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 465 · function

```
MapSorterIt & google::protobuf::internal::MapSorterIt::operator ++()
```

Границы Ctags · строки 465–465

```
465 Операция — ++ptr
465 Возвращает *this
```

<a id="sym-297874"></a>

## google::protobuf::internal::MapSorterIt::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 466 · function

```
MapSorterIt google::protobuf::internal::MapSorterIt::operator ++(int)
```

AST · строки 466–466

```
466 Объявляет — auto other = *this;
466 Операция — ++ptr
466 Возвращает other
```

<a id="sym-297875"></a>

## google::protobuf::internal::MapSorterIt::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 467 · function

```
MapSorterIt google::protobuf::internal::MapSorterIt::operator +(int v)
```

AST · строки 467–467

```
467 Возвращает MapSorterIt{ptr + v}
```

<a id="sym-297876"></a>

## google::protobuf::internal::MapSorterFlat::const_iterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 489 · function

```
pointer google::protobuf::internal::MapSorterFlat::const_iterator::operator ->() const
```

AST · строки 489–489

```
489 Возвращает this->ptr->second
```

<a id="sym-297877"></a>

## google::protobuf::internal::MapSorterFlat::const_iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 490 · function

```
reference google::protobuf::internal::MapSorterFlat::const_iterator::operator *() const
```

AST с фрагментами · строки 490–490

```
490 Возвращает *this->operator->()
```

<a id="sym-297878"></a>

## google::protobuf::internal::MapSorterFlat::MapSorterFlat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 493 · function

```
google::protobuf::internal::MapSorterFlat::MapSorterFlat(const MapT & m)
```

AST · строки 493–504

```
494 Инициализирует — : size_(m.size()), items_(size_ ? new storage_type[size_] : nullptr)
495 Если (!size_)
495   Завершает вызов без значения
496 Объявляет — storage_type* it = &items_[0];
497 Перебор — for (const auto& entry : m)
498   Записывает в *it++ значение {entry.first, &entry}
500 Вызывает std::sort(&items_[0], &items_[size_], [](const storage_type& a, const storage_type& b) { return a.first < b.first; })
```

<a id="sym-297879"></a>

## google::protobuf::internal::MapSorterFlat::MapSorterFlat::__anon00e2d9b60102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 501 · function

```
google::protobuf::internal::MapSorterFlat::MapSorterFlat::__anon00e2d9b60102(const storage_type& a, const storage_type& b)
```

Лямбда AST · строки 501–503

```
501 Захват лямбды — []
502 Возвращает a.first < b.first
```

<a id="sym-297880"></a>

## google::protobuf::internal::MapSorterFlat::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 505 · function

```
size_t google::protobuf::internal::MapSorterFlat::size() const
```

AST · строки 505–505

```
505 Возвращает size_
```

<a id="sym-297881"></a>

## google::protobuf::internal::MapSorterFlat::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 506 · function

```
const_iterator google::protobuf::internal::MapSorterFlat::begin() const
```

AST · строки 506–506

```
506 Возвращает {items_.get()}
```

<a id="sym-297882"></a>

## google::protobuf::internal::MapSorterFlat::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 507 · function

```
const_iterator google::protobuf::internal::MapSorterFlat::end() const
```

AST · строки 507–507

```
507 Возвращает {items_.get() + size_}
```

<a id="sym-297883"></a>

## google::protobuf::internal::MapSorterPtr::const_iterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 532 · function

```
pointer google::protobuf::internal::MapSorterPtr::const_iterator::operator ->() const
```

AST · строки 532–532

```
532 Возвращает *this->ptr
```

<a id="sym-297884"></a>

## google::protobuf::internal::MapSorterPtr::const_iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 533 · function

```
reference google::protobuf::internal::MapSorterPtr::const_iterator::operator *() const
```

AST с фрагментами · строки 533–533

```
533 Возвращает *this->operator->()
```

<a id="sym-297885"></a>

## google::protobuf::internal::MapSorterPtr::MapSorterPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 536 · function

```
google::protobuf::internal::MapSorterPtr::MapSorterPtr(const MapT & m)
```

AST · строки 536–547

```
537 Инициализирует — : size_(m.size()), items_(size_ ? new storage_type[size_] : nullptr)
538 Если (!size_)
538   Завершает вызов без значения
539 Объявляет — storage_type* it = &items_[0];
540 Перебор — for (const auto& entry : m)
541   Записывает в *it++ значение &entry
543 Вызывает std::sort(&items_[0], &items_[size_], [](const storage_type& a, const storage_type& b) { return a->first < b->first; })
```

<a id="sym-297886"></a>

## google::protobuf::internal::MapSorterPtr::MapSorterPtr::__anon00e2d9b60202

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 544 · function

```
google::protobuf::internal::MapSorterPtr::MapSorterPtr::__anon00e2d9b60202(const storage_type& a, const storage_type& b)
```

Лямбда AST · строки 544–546

```
544 Захват лямбды — []
545 Возвращает a->first < b->first
```

<a id="sym-297887"></a>

## google::protobuf::internal::MapSorterPtr::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 548 · function

```
size_t google::protobuf::internal::MapSorterPtr::size() const
```

AST · строки 548–548

```
548 Возвращает size_
```

<a id="sym-297888"></a>

## google::protobuf::internal::MapSorterPtr::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 549 · function

```
const_iterator google::protobuf::internal::MapSorterPtr::begin() const
```

AST · строки 549–549

```
549 Возвращает {items_.get()}
```

<a id="sym-297889"></a>

## google::protobuf::internal::MapSorterPtr::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_entry_lite.h, строка 550 · function

```
const_iterator google::protobuf::internal::MapSorterPtr::end() const
```

AST · строки 550–550

```
550 Возвращает {items_.get() + size_}
```

<a id="sym-297890"></a>

## google::protobuf::MapKey::MapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 83 · function

```
google::protobuf::MapKey::MapKey()
```

AST · строки 83–83

```
83 Инициализирует — : type_()
83 Пустое тело функции.
```

<a id="sym-297891"></a>

## google::protobuf::MapKey::MapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 84 · function

```
google::protobuf::MapKey::MapKey(const MapKey & other)
```

AST · строки 84–84

```
84 Инициализирует — : type_()
84 Вызывает CopyFrom(other)
```

<a id="sym-297892"></a>

## google::protobuf::MapKey::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 86 · function

```
MapKey & google::protobuf::MapKey::operator =(const MapKey & other)
```

Границы Ctags · строки 86–89

```
87 Вызывает CopyFrom(other)
88 Возвращает *this
```

<a id="sym-297893"></a>

## google::protobuf::MapKey::~MapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 91 · function

```
google::protobuf::MapKey::~MapKey()
```

AST · строки 91–95

```
92 Если (type_ == FieldDescriptor::CPPTYPE_STRING)
93   Вызывает val_.string_value_.Destruct()
```

<a id="sym-297894"></a>

## google::protobuf::MapKey::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 97 · function

```
FieldDescriptor::CppType google::protobuf::MapKey::type() const
```

AST · строки 97–104

```
98 Если (type_ == FieldDescriptor::CppType())
99   Операция — GOOGLE_LOG(FATAL) << "Protocol Buffer map usage error:\n" << "MapKey::type MapKey is not initialized. " << "Call set methods to initialize MapKey."
103 Возвращает type_
```

<a id="sym-297895"></a>

## google::protobuf::MapKey::SetInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 106 · function

```
void google::protobuf::MapKey::SetInt64Value(int64_t value)
```

AST · строки 106–109

```
107 Вызывает SetType(FieldDescriptor::CPPTYPE_INT64)
108 Записывает в val_.int64_value_ значение value
```

<a id="sym-297896"></a>

## google::protobuf::MapKey::SetUInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 110 · function

```
void google::protobuf::MapKey::SetUInt64Value(uint64_t value)
```

AST · строки 110–113

```
111 Вызывает SetType(FieldDescriptor::CPPTYPE_UINT64)
112 Записывает в val_.uint64_value_ значение value
```

<a id="sym-297897"></a>

## google::protobuf::MapKey::SetInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 114 · function

```
void google::protobuf::MapKey::SetInt32Value(int32_t value)
```

AST · строки 114–117

```
115 Вызывает SetType(FieldDescriptor::CPPTYPE_INT32)
116 Записывает в val_.int32_value_ значение value
```

<a id="sym-297898"></a>

## google::protobuf::MapKey::SetUInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 118 · function

```
void google::protobuf::MapKey::SetUInt32Value(uint32_t value)
```

AST · строки 118–121

```
119 Вызывает SetType(FieldDescriptor::CPPTYPE_UINT32)
120 Записывает в val_.uint32_value_ значение value
```

<a id="sym-297899"></a>

## google::protobuf::MapKey::SetBoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 122 · function

```
void google::protobuf::MapKey::SetBoolValue(bool value)
```

AST · строки 122–125

```
123 Вызывает SetType(FieldDescriptor::CPPTYPE_BOOL)
124 Записывает в val_.bool_value_ значение value
```

<a id="sym-297900"></a>

## google::protobuf::MapKey::SetStringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 126 · function

```
void google::protobuf::MapKey::SetStringValue(std::string val)
```

AST · строки 126–129

```
127 Вызывает SetType(FieldDescriptor::CPPTYPE_STRING)
128 Записывает в *val_.string_value_.get_mutable() значение std::move(val)
```

<a id="sym-297901"></a>

## google::protobuf::MapKey::GetInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 131 · function

```
int64_t google::protobuf::MapKey::GetInt64Value() const
```

AST · строки 131–134

```
132 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapKey::GetInt64Value")
133 Возвращает val_.int64_value_
```

<a id="sym-297902"></a>

## google::protobuf::MapKey::GetUInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 135 · function

```
uint64_t google::protobuf::MapKey::GetUInt64Value() const
```

AST · строки 135–138

```
136 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapKey::GetUInt64Value")
137 Возвращает val_.uint64_value_
```

<a id="sym-297903"></a>

## google::protobuf::MapKey::GetInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 139 · function

```
int32_t google::protobuf::MapKey::GetInt32Value() const
```

AST · строки 139–142

```
140 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapKey::GetInt32Value")
141 Возвращает val_.int32_value_
```

<a id="sym-297904"></a>

## google::protobuf::MapKey::GetUInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 143 · function

```
uint32_t google::protobuf::MapKey::GetUInt32Value() const
```

AST · строки 143–146

```
144 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapKey::GetUInt32Value")
145 Возвращает val_.uint32_value_
```

<a id="sym-297905"></a>

## google::protobuf::MapKey::GetBoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 147 · function

```
bool google::protobuf::MapKey::GetBoolValue() const
```

AST · строки 147–150

```
148 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapKey::GetBoolValue")
149 Возвращает val_.bool_value_
```

<a id="sym-297906"></a>

## google::protobuf::MapKey::GetStringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 151 · function

```
const std::string & google::protobuf::MapKey::GetStringValue() const
```

Границы Ctags · строки 151–154

```
152 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapKey::GetStringValue")
153 Возвращает val_.string_value_.get()
```

<a id="sym-297907"></a>

## google::protobuf::MapKey::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 156 · function

```
bool google::protobuf::MapKey::operator <(const MapKey & other) const
```

AST · строки 156–183

```
157 Если (type_ != other.type_)
160   Операция — GOOGLE_LOG(FATAL) << "Unsupported: type mismatch"
162 Выбор ветви — switch (type())
163   Ветка FieldDescriptor::CPPTYPE_DOUBLE
164   Ветка FieldDescriptor::CPPTYPE_FLOAT
165   Ветка FieldDescriptor::CPPTYPE_ENUM
166   Ветка FieldDescriptor::CPPTYPE_MESSAGE
167     Операция — GOOGLE_LOG(FATAL) << "Unsupported"
168     Возвращает false
169   Ветка FieldDescriptor::CPPTYPE_STRING
170     Возвращает val_.string_value_.get() < other.val_.string_value_.get()
171   Ветка FieldDescriptor::CPPTYPE_INT64
172     Возвращает val_.int64_value_ < other.val_.int64_value_
173   Ветка FieldDescriptor::CPPTYPE_INT32
174     Возвращает val_.int32_value_ < other.val_.int32_value_
175   Ветка FieldDescriptor::CPPTYPE_UINT64
176     Возвращает val_.uint64_value_ < other.val_.uint64_value_
177   Ветка FieldDescriptor::CPPTYPE_UINT32
178     Возвращает val_.uint32_value_ < other.val_.uint32_value_
179   Ветка FieldDescriptor::CPPTYPE_BOOL
180     Возвращает val_.bool_value_ < other.val_.bool_value_
182 Возвращает false
```

<a id="sym-297908"></a>

## google::protobuf::MapKey::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 185 · function

```
bool google::protobuf::MapKey::operator ==(const MapKey & other) const
```

AST · строки 185–212

```
186 Если (type_ != other.type_)
188   Операция — GOOGLE_LOG(FATAL) << "Unsupported: type mismatch"
190 Выбор ветви — switch (type())
191   Ветка FieldDescriptor::CPPTYPE_DOUBLE
192   Ветка FieldDescriptor::CPPTYPE_FLOAT
193   Ветка FieldDescriptor::CPPTYPE_ENUM
194   Ветка FieldDescriptor::CPPTYPE_MESSAGE
195     Операция — GOOGLE_LOG(FATAL) << "Unsupported"
196     Выходит из ближайшего цикла или switch — break;
197   Ветка FieldDescriptor::CPPTYPE_STRING
198     Возвращает val_.string_value_.get() == other.val_.string_value_.get()
199   Ветка FieldDescriptor::CPPTYPE_INT64
200     Возвращает val_.int64_value_ == other.val_.int64_value_
201   Ветка FieldDescriptor::CPPTYPE_INT32
202     Возвращает val_.int32_value_ == other.val_.int32_value_
203   Ветка FieldDescriptor::CPPTYPE_UINT64
204     Возвращает val_.uint64_value_ == other.val_.uint64_value_
205   Ветка FieldDescriptor::CPPTYPE_UINT32
206     Возвращает val_.uint32_value_ == other.val_.uint32_value_
207   Ветка FieldDescriptor::CPPTYPE_BOOL
208     Возвращает val_.bool_value_ == other.val_.bool_value_
210 Операция — GOOGLE_LOG(FATAL) << "Can't get here."
211 Возвращает false
```

<a id="sym-297909"></a>

## google::protobuf::MapKey::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 214 · function

```
void google::protobuf::MapKey::CopyFrom(const MapKey & other)
```

AST · строки 214–242

```
215 Вызывает SetType(other.type())
216 Выбор ветви — switch (type_)
217   Ветка FieldDescriptor::CPPTYPE_DOUBLE
218   Ветка FieldDescriptor::CPPTYPE_FLOAT
219   Ветка FieldDescriptor::CPPTYPE_ENUM
220   Ветка FieldDescriptor::CPPTYPE_MESSAGE
221     Операция — GOOGLE_LOG(FATAL) << "Unsupported"
222     Выходит из ближайшего цикла или switch — break;
223   Ветка FieldDescriptor::CPPTYPE_STRING
224     Записывает в *val_.string_value_.get_mutable() значение other.val_.string_value_.get()
225     Выходит из ближайшего цикла или switch — break;
226   Ветка FieldDescriptor::CPPTYPE_INT64
227     Записывает в val_.int64_value_ значение other.val_.int64_value_
228     Выходит из ближайшего цикла или switch — break;
229   Ветка FieldDescriptor::CPPTYPE_INT32
230     Записывает в val_.int32_value_ значение other.val_.int32_value_
231     Выходит из ближайшего цикла или switch — break;
232   Ветка FieldDescriptor::CPPTYPE_UINT64
233     Записывает в val_.uint64_value_ значение other.val_.uint64_value_
234     Выходит из ближайшего цикла или switch — break;
235   Ветка FieldDescriptor::CPPTYPE_UINT32
236     Записывает в val_.uint32_value_ значение other.val_.uint32_value_
237     Выходит из ближайшего цикла или switch — break;
238   Ветка FieldDescriptor::CPPTYPE_BOOL
239     Записывает в val_.bool_value_ значение other.val_.bool_value_
240     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-297910"></a>

## google::protobuf::MapKey::KeyValue::KeyValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 251 · function

```
google::protobuf::MapKey::KeyValue::KeyValue()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-297911"></a>

## google::protobuf::MapKey::SetType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 260 · function

```
void google::protobuf::MapKey::SetType(FieldDescriptor::CppType type)
```

AST · строки 260–269

```
261 Если (type_ == type)
261   Завершает вызов без значения
262 Если (type_ == FieldDescriptor::CPPTYPE_STRING)
263   Вызывает val_.string_value_.Destruct()
265 Записывает в type_ значение type
266 Если (type_ == FieldDescriptor::CPPTYPE_STRING)
267   Вызывает val_.string_value_.DefaultConstruct()
```

<a id="sym-297912"></a>

## std::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 281 · function

```
size_t std::hash::operator ()(const::PROTOBUF_NAMESPACE_ID::MapKey & map_key) const
```

AST · строки 281–313

```
282 Выбор ветви — switch (map_key.type())
283   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_DOUBLE
284   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_FLOAT
285   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_ENUM
286   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_MESSAGE
287     Операция — GOOGLE_LOG(FATAL) << "Unsupported"
288     Выходит из ближайшего цикла или switch — break;
289   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_STRING
290     Возвращает hash<std::string>()(map_key.GetStringValue())
291   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_INT64
292     Объявляет — auto value = map_key.GetInt64Value();
293     Возвращает hash<decltype(value)>()(value)
295   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_INT32
296     Объявляет — auto value = map_key.GetInt32Value();
297     Возвращает hash<decltype(value)>()(map_key.GetInt32Value())
299   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_UINT64
300     Объявляет — auto value = map_key.GetUInt64Value();
301     Возвращает hash<decltype(value)>()(map_key.GetUInt64Value())
303   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_UINT32
304     Объявляет — auto value = map_key.GetUInt32Value();
305     Возвращает hash<decltype(value)>()(map_key.GetUInt32Value())
307   Ветка ::PROTOBUF_NAMESPACE_ID::FieldDescriptor::CPPTYPE_BOOL
308     Возвращает hash<bool>()(map_key.GetBoolValue())
311 Операция — GOOGLE_LOG(FATAL) << "Can't get here."
312 Возвращает 0
```

<a id="sym-297913"></a>

## std::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 314 · function

```
bool std::hash::operator ()(const::PROTOBUF_NAMESPACE_ID::MapKey & map_key1,const::PROTOBUF_NAMESPACE_ID::MapKey & map_key2) const
```

Результат определяет оператор < для левого операнда map_key1 и правого операнда map_key2.

AST · строки 314–317

```
316 Возвращает map_key1 < map_key2
```

<a id="sym-297914"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 334 · function

```
google::protobuf::internal::MapFieldBase::MapFieldBase()
```

AST · строки 334–335

```
335 Инициализирует — : arena_(nullptr), repeated_field_(nullptr), state_(STATE_MODIFIED_MAP)
335 Пустое тело функции.
```

<a id="sym-297915"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 342 · function

```
google::protobuf::internal::MapFieldBase::MapFieldBase(ConstantInitialized)
```

AST · строки 342–346

```
343 Инициализирует — : arena_(nullptr), repeated_field_(nullptr), mutex_(GOOGLE_PROTOBUF_LINKER_INITIALIZED), state_(STATE_MODIFIED_MAP)
346 Пустое тело функции.
```

<a id="sym-297916"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 347 · function

```
google::protobuf::internal::MapFieldBase::MapFieldBase(Arena * arena)
```

AST · строки 347–348

```
348 Инициализирует — : arena_(arena), repeated_field_(nullptr), state_(STATE_MODIFIED_MAP)
348 Пустое тело функции.
```

<a id="sym-297917"></a>

## google::protobuf::internal::MapFieldBase::~MapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 351 · function

```
google::protobuf::internal::MapFieldBase::~MapFieldBase()
```

Передаёт управление GOOGLE_DCHECK с аргументами repeated_field_ == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 351–353

```
352 Вызывает GOOGLE_DCHECK(repeated_field_ == nullptr)
```

<a id="sym-297918"></a>

## google::protobuf::internal::MapFieldBase::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 354 · prototype

```
void google::protobuf::internal::MapFieldBase::Destruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-297919"></a>

## google::protobuf::internal::MapFieldBase::GetRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 360 · prototype

```
const RepeatedPtrFieldBase & google::protobuf::internal::MapFieldBase::GetRepeatedField() const
```

Комментарий исходника

```
Returns reference to internal repeated field. Data written using
Map's api prior to calling this function is guarantted to be
included in repeated field.
```

<a id="sym-297920"></a>

## google::protobuf::internal::MapFieldBase::MutableRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 363 · prototype

```
RepeatedPtrFieldBase * google::protobuf::internal::MapFieldBase::MutableRepeatedField()
```

Комментарий исходника

```
Like above. Returns mutable pointer to the internal repeated field.
```

<a id="sym-297921"></a>

## google::protobuf::internal::MapFieldBase::ContainsMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 366 · prototype

```
bool google::protobuf::internal::MapFieldBase::ContainsMapKey(const MapKey & map_key) const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297922"></a>

## google::protobuf::internal::MapFieldBase::InsertOrLookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 367 · prototype

```
bool google::protobuf::internal::MapFieldBase::InsertOrLookupMapValue(const MapKey & map_key,MapValueRef * val)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297923"></a>

## google::protobuf::internal::MapFieldBase::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 369 · prototype

```
bool google::protobuf::internal::MapFieldBase::LookupMapValue(const MapKey & map_key,MapValueConstRef * val) const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297924"></a>

## google::protobuf::internal::MapFieldBase::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 371 · prototype

```
bool google::protobuf::internal::MapFieldBase::LookupMapValue(const MapKey &,MapValueRef *) const
```

Явное объявление · строки 371–371

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-297925"></a>

## google::protobuf::internal::MapFieldBase::IsRepeatedFieldValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 374 · prototype

```
bool google::protobuf::internal::MapFieldBase::IsRepeatedFieldValid() const
```

Комментарий исходника

```
Returns whether changes to the map are reflected in the repeated field.
```

<a id="sym-297926"></a>

## google::protobuf::internal::MapFieldBase::IsMapValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 376 · prototype

```
bool google::protobuf::internal::MapFieldBase::IsMapValid() const
```

Комментарий исходника

```
Insures operations after won't get executed before calling this.
```

<a id="sym-297927"></a>

## google::protobuf::internal::MapFieldBase::DeleteMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 377 · prototype

```
bool google::protobuf::internal::MapFieldBase::DeleteMapValue(const MapKey & map_key)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297928"></a>

## google::protobuf::internal::MapFieldBase::EqualIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 378 · prototype

```
bool google::protobuf::internal::MapFieldBase::EqualIterator(const MapIterator & a,const MapIterator & b) const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297929"></a>

## google::protobuf::internal::MapFieldBase::MapBegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 380 · prototype

```
void google::protobuf::internal::MapFieldBase::MapBegin(MapIterator * map_iter) const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297930"></a>

## google::protobuf::internal::MapFieldBase::MapEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 381 · prototype

```
void google::protobuf::internal::MapFieldBase::MapEnd(MapIterator * map_iter) const
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297931"></a>

## google::protobuf::internal::MapFieldBase::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 382 · prototype

```
void google::protobuf::internal::MapFieldBase::MergeFrom(const MapFieldBase & other)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297932"></a>

## google::protobuf::internal::MapFieldBase::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 383 · prototype

```
void google::protobuf::internal::MapFieldBase::Swap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-297933"></a>

## google::protobuf::internal::MapFieldBase::UnsafeShallowSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 384 · prototype

```
void google::protobuf::internal::MapFieldBase::UnsafeShallowSwap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-297934"></a>

## google::protobuf::internal::MapFieldBase::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 386 · prototype

```
int google::protobuf::internal::MapFieldBase::size() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297935"></a>

## google::protobuf::internal::MapFieldBase::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 387 · prototype

```
void google::protobuf::internal::MapFieldBase::Clear()
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297936"></a>

## google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 391 · prototype

```
size_t google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Returns the number of bytes used by the repeated field, excluding
sizeof(*this)
```

<a id="sym-297937"></a>

## google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 393 · function

```
int google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelf() const
```

AST · строки 393–395

```
394 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-297938"></a>

## google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 399 · prototype

```
size_t google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfNoLock() const
```

Комментарий исходника

```
Gets the size of space used by map field.
```

<a id="sym-297939"></a>

## google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 403 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMap() const
```

Комментарий исходника

```
Synchronizes the content in Map to RepeatedPtrField if there is any change
to Map after last synchronization.
```

<a id="sym-297940"></a>

## google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMapNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 404 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMapNoLock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-297941"></a>

## google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 408 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedField() const
```

Комментарий исходника

```
Synchronizes the content in RepeatedPtrField to Map if there is any change
to RepeatedPtrField after last synchronization.
```

<a id="sym-297942"></a>

## google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedFieldNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 409 · function

```
void google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedFieldNoLock() const
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-297943"></a>

## google::protobuf::internal::MapFieldBase::SetMapDirty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 412 · prototype

```
void google::protobuf::internal::MapFieldBase::SetMapDirty()
```

Комментарий исходника

```
Tells MapFieldBase that there is new change to Map.
```

<a id="sym-297944"></a>

## google::protobuf::internal::MapFieldBase::SetRepeatedDirty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 415 · prototype

```
void google::protobuf::internal::MapFieldBase::SetRepeatedDirty()
```

Комментарий исходника

```
Tells MapFieldBase that there is new change to RepeatedPtrField.
```

<a id="sym-297945"></a>

## google::protobuf::internal::MapFieldBase::MutableRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 418 · prototype

```
void * google::protobuf::internal::MapFieldBase::MutableRepeatedPtrField() const
```

Комментарий исходника

```
Provides derived class the access to repeated field.
```

<a id="sym-297946"></a>

## google::protobuf::internal::MapFieldBase::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 420 · prototype

```
void google::protobuf::internal::MapFieldBase::InternalSwap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-297947"></a>

## google::protobuf::internal::MapFieldBase::ConstAccess

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 428 · function

```
void google::protobuf::internal::MapFieldBase::ConstAccess() const
```

Передаёт управление GOOGLE_CHECK_EQ с аргументами seq1_, seq2_. Сам вызов записан как отдельная инструкция.

AST · строки 428–428

```
428 Вызывает GOOGLE_CHECK_EQ(seq1_, seq2_)
```

<a id="sym-297948"></a>

## google::protobuf::internal::MapFieldBase::MutableAccess

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 429 · function

```
void google::protobuf::internal::MapFieldBase::MutableAccess()
```

AST · строки 429–435

```
430 Если (seq1_ & 1)
431   Записывает в seq2_ значение ++seq1_
432 Иначе
433   Записывает в seq1_ значение ++seq2_
```

<a id="sym-297949"></a>

## google::protobuf::internal::MapFieldBase::ConstAccess

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 438 · function

```
void google::protobuf::internal::MapFieldBase::ConstAccess() const
```

AST · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-297950"></a>

## google::protobuf::internal::MapFieldBase::MutableAccess

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 439 · function

```
void google::protobuf::internal::MapFieldBase::MutableAccess()
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-297951"></a>

## google::protobuf::internal::MapFieldBase::InitializeIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 470 · prototype

```
void google::protobuf::internal::MapFieldBase::InitializeIterator(MapIterator * map_iter) const
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297952"></a>

## google::protobuf::internal::MapFieldBase::DeleteIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 474 · prototype

```
void google::protobuf::internal::MapFieldBase::DeleteIterator(MapIterator * map_iter) const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297953"></a>

## google::protobuf::internal::MapFieldBase::CopyIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 478 · prototype

```
void google::protobuf::internal::MapFieldBase::CopyIterator(MapIterator * this_iterator,const MapIterator & other_iterator) const
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297954"></a>

## google::protobuf::internal::MapFieldBase::IncreaseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 483 · prototype

```
void google::protobuf::internal::MapFieldBase::IncreaseIterator(MapIterator * map_iter) const
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297955"></a>

## google::protobuf::internal::MapFieldBase::SwapState

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 486 · prototype

```
void google::protobuf::internal::MapFieldBase::SwapState(MapFieldBase * other)
```

Комментарий исходника

```
Swaps state_ with another MapFieldBase
```

<a id="sym-297956"></a>

## google::protobuf::internal::MapFieldBase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 488 · prototype

```
google::protobuf::internal::MapFieldBase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapFieldBase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297957"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 496 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase()
```

AST · строки 496–496

```
496 Пустое тело функции.
```

<a id="sym-297958"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 502 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(ConstantInitialized tag)
```

AST · строки 502–503

```
503 Инициализирует — : MapFieldBase(tag)
503 Пустое тело функции.
```

<a id="sym-297959"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 504 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(Arena * arena)
```

AST · строки 504–504

```
504 Инициализирует — : MapFieldBase(arena)
504 Пустое тело функции.
```

<a id="sym-297960"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 505 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(ArenaInitialized,Arena * arena)
```

AST · строки 505–506

```
506 Инициализирует — : TypeDefinedMapFieldBase(arena)
506 Пустое тело функции.
```

<a id="sym-297961"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::~TypeDefinedMapFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 509 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::~TypeDefinedMapFieldBase()
```

AST · строки 509–509

```
509 Пустое тело функции.
```

<a id="sym-297962"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MapBegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 513 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::MapBegin(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298076)

<a id="sym-297963"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MapEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 514 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::MapEnd(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298077)

<a id="sym-297964"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::EqualIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 515 · prototype

```
bool google::protobuf::internal::TypeDefinedMapFieldBase::EqualIterator(const MapIterator & a,const MapIterator & b) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298078)

<a id="sym-297965"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::GetMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 517 · prototype

```
const Map<Key,T> & google::protobuf::internal::TypeDefinedMapFieldBase::GetMap() const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297966"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MutableMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 518 · prototype

```
Map<Key,T> * google::protobuf::internal::TypeDefinedMapFieldBase::MutableMap()
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297967"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 521 · prototype

```
Map<Key,T>::const_iterator & google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetIterator(const MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298075)

<a id="sym-297968"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::InitializeIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 525 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::InitializeIterator(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298080)

<a id="sym-297969"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::DeleteIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 526 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::DeleteIterator(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298081)

<a id="sym-297970"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::CopyIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 527 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::CopyIterator(MapIterator * this_iteratorm,const MapIterator & that_iterator) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298082)

<a id="sym-297971"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::IncreaseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 529 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::IncreaseIterator(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298079)

<a id="sym-297972"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::SetMapIteratorValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 531 · prototype

```
void google::protobuf::internal::TypeDefinedMapFieldBase::SetMapIteratorValue(MapIterator * map_iter) const
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-297973"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 532 · prototype

```
google::protobuf::internal::TypeDefinedMapFieldBase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(TypeDefinedMapFieldBase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-297974"></a>

## google::protobuf::internal::MapField::MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 564 · function

```
google::protobuf::internal::MapField::MapField()
```

AST · строки 564–564

```
564 Инициализирует — : impl_()
564 Пустое тело функции.
```

<a id="sym-297975"></a>

## google::protobuf::internal::MapField::~MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 565 · function

```
google::protobuf::internal::MapField::~MapField()
```

AST · строки 565–565

```
565 Пустое тело функции.
```

<a id="sym-297976"></a>

## google::protobuf::internal::MapField::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 566 · function

```
void google::protobuf::internal::MapField::Destruct()
```

AST · строки 566–569

```
567 Вызывает impl_.Destruct()
568 Вызывает TypeDefinedMapFieldBase<Key, T>::Destruct()
```

<a id="sym-297977"></a>

## google::protobuf::internal::MapField::MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 575 · function

```
google::protobuf::internal::MapField::MapField(ConstantInitialized tag)
```

AST · строки 575–576

```
576 Инициализирует — : TypeDefinedMapFieldBase<Key, T>(tag), impl_()
576 Пустое тело функции.
```

<a id="sym-297978"></a>

## google::protobuf::internal::MapField::MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 577 · function

```
google::protobuf::internal::MapField::MapField(Arena * arena)
```

AST · строки 577–578

```
578 Инициализирует — : TypeDefinedMapFieldBase<Key, T>(arena), impl_(arena)
578 Пустое тело функции.
```

<a id="sym-297979"></a>

## google::protobuf::internal::MapField::MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 579 · function

```
google::protobuf::internal::MapField::MapField(ArenaInitialized,Arena * arena)
```

AST · строки 579–579

```
579 Инициализирует — : MapField(arena)
579 Пустое тело функции.
```

<a id="sym-297980"></a>

## google::protobuf::internal::MapField::ContainsMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 582 · prototype

```
bool google::protobuf::internal::MapField::ContainsMapKey(const MapKey & map_key) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298086)

Комментарий исходника

```
Implement MapFieldBase
```

<a id="sym-297981"></a>

## google::protobuf::internal::MapField::InsertOrLookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 583 · prototype

```
bool google::protobuf::internal::MapField::InsertOrLookupMapValue(const MapKey & map_key,MapValueRef * val)
```

[Разбор связанной реализации](symbols-0299.md#sym-298087)

<a id="sym-297982"></a>

## google::protobuf::internal::MapField::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 584 · prototype

```
bool google::protobuf::internal::MapField::LookupMapValue(const MapKey & map_key,MapValueConstRef * val) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298088)

<a id="sym-297983"></a>

## google::protobuf::internal::MapField::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 586 · prototype

```
bool google::protobuf::internal::MapField::LookupMapValue(const MapKey &,MapValueRef *) const
```

Явное объявление · строки 586–586

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-297984"></a>

## google::protobuf::internal::MapField::DeleteMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 587 · prototype

```
bool google::protobuf::internal::MapField::DeleteMapValue(const MapKey & map_key)
```

[Разбор связанной реализации](symbols-0299.md#sym-298089)

<a id="sym-297985"></a>

## google::protobuf::internal::MapField::GetMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 589 · function

```
const Map<Key,T> & google::protobuf::internal::MapField::GetMap() const
```

Границы Ctags · строки 589–592

```
590 Вызывает MapFieldBase::SyncMapWithRepeatedField()
591 Возвращает impl_.GetMap()
```

<a id="sym-297986"></a>

## google::protobuf::internal::MapField::MutableMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 594 · function

```
Map<Key,T> * google::protobuf::internal::MapField::MutableMap()
```

AST · строки 594–599

```
595 Вызывает MapFieldBase::SyncMapWithRepeatedField()
596 Объявляет — Map<Key, T>* result = impl_.MutableMap();
597 Вызывает MapFieldBase::SetMapDirty()
598 Возвращает result
```

<a id="sym-297987"></a>

## google::protobuf::internal::MapField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 601 · prototype

```
int google::protobuf::internal::MapField::size() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298083)

<a id="sym-297988"></a>

## google::protobuf::internal::MapField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 602 · prototype

```
void google::protobuf::internal::MapField::Clear()
```

[Разбор связанной реализации](symbols-0299.md#sym-298084)

<a id="sym-297989"></a>

## google::protobuf::internal::MapField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 603 · prototype

```
void google::protobuf::internal::MapField::MergeFrom(const MapFieldBase & other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298090)

<a id="sym-297990"></a>

## google::protobuf::internal::MapField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 604 · prototype

```
void google::protobuf::internal::MapField::Swap(MapFieldBase * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298091)

<a id="sym-297991"></a>

## google::protobuf::internal::MapField::UnsafeShallowSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 605 · prototype

```
void google::protobuf::internal::MapField::UnsafeShallowSwap(MapFieldBase * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298092)

<a id="sym-297992"></a>

## google::protobuf::internal::MapField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 606 · prototype

```
void google::protobuf::internal::MapField::InternalSwap(MapField * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298093)

<a id="sym-297993"></a>

## google::protobuf::internal::MapField::NewEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 610 · function

```
EntryType * google::protobuf::internal::MapField::NewEntry() const
```

Возвращает результат impl_.NewEntry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–610

```
610 Возвращает impl_.NewEntry()
```

<a id="sym-297994"></a>

## google::protobuf::internal::MapField::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 612 · function

```
const char * google::protobuf::internal::MapField::_InternalParse(const char * ptr,ParseContext * ctx)
```

Возвращает результат impl_._InternalParse с аргументами ptr, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–614

```
613 Возвращает impl_._InternalParse(ptr, ctx)
```

<a id="sym-297995"></a>

## google::protobuf::internal::MapField::ParseWithEnumValidation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 616 · function

```
const char * google::protobuf::internal::MapField::ParseWithEnumValidation(const char * ptr,ParseContext * ctx,bool (* is_valid)(int),uint32_t field_num,InternalMetadata * metadata)
```

AST · строки 616–621

```
619 Возвращает impl_.template ParseWithEnumValidation<UnknownType>( ptr, ctx, is_valid, field_num, metadata)
```

<a id="sym-297996"></a>

## google::protobuf::internal::MapField::SyncRepeatedFieldWithMapNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 630 · prototype

```
void google::protobuf::internal::MapField::SyncRepeatedFieldWithMapNoLock() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298094)

Комментарий исходника

```
Implements MapFieldBase
```

<a id="sym-297997"></a>

## google::protobuf::internal::MapField::SyncMapWithRepeatedFieldNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 631 · prototype

```
void google::protobuf::internal::MapField::SyncMapWithRepeatedFieldNoLock() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298095)

<a id="sym-297998"></a>

## google::protobuf::internal::MapField::SpaceUsedExcludingSelfNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 632 · prototype

```
size_t google::protobuf::internal::MapField::SpaceUsedExcludingSelfNoLock() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298096)

<a id="sym-297999"></a>

## google::protobuf::internal::MapField::SetMapIteratorValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 634 · prototype

```
void google::protobuf::internal::MapField::SetMapIteratorValue(MapIterator * map_iter) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298085)

<a id="sym-298000"></a>

## google::protobuf::internal::MapField::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 638 · prototype

```
google::protobuf::internal::MapField::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapField)
```

[Одноимённые определения макроса](macros.md#macro-596)

