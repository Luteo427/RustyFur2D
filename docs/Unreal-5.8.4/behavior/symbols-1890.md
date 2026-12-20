# Записи 1889001–1890000

[По модулям](README.md) · [Предыдущий том](symbols-1889.md) · [Следующий том](symbols-1891.md)

<a id="sym-1889001"></a>

## google::protobuf::internal::TcParser::FastMtR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 696 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMtR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889002"></a>

## google::protobuf::internal::TcParser::FastMtR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 698 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMtR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889003"></a>

## google::protobuf::internal::TcParser::FastGtR1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 700 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGtR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889004"></a>

## google::protobuf::internal::TcParser::FastGtR2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 702 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastGtR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889005"></a>

## google::protobuf::internal::TcParser::FastMlS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 705 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMlS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889006"></a>

## google::protobuf::internal::TcParser::FastMlS2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 707 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastMlS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889007"></a>

## google::protobuf::internal::TcParser::RefAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 714 · function

```
T & google::protobuf::internal::TcParser::RefAt(void * x,size_t offset)
```

Границы Ctags · строки 714–728

```
715 Объявляет — T* target = reinterpret_cast<T*>(static_cast<char*>(x) + offset);
716 Ветка препроцессора — #if !defined(NDEBUG) && !(defined(_MSC_VER) && defined(_M_IX86))
719   Если (ABSL_PREDICT_FALSE(reinterpret_cast<uintptr_t>(target) % alignof(T) != 0))
721     Вызывает AlignFail(std::integral_constant<size_t, alignof(T)>(), reinterpret_cast<uintptr_t>(target))
724     Вызывает abort()
727 Возвращает *target
```

<a id="sym-1889008"></a>

## google::protobuf::internal::TcParser::RefAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 731 · function

```
const T & google::protobuf::internal::TcParser::RefAt(const void * x,size_t offset)
```

Границы Ctags · строки 731–746

```
732 Объявляет — const T* target = reinterpret_cast<const T*>(static_cast<const char*>(x) + offset);
734 Ветка препроцессора — #if !defined(NDEBUG) && !(defined(_MSC_VER) && defined(_M_IX86))
737   Если (ABSL_PREDICT_FALSE(reinterpret_cast<uintptr_t>(target) % alignof(T) != 0))
739     Вызывает AlignFail(std::integral_constant<size_t, alignof(T)>(), reinterpret_cast<uintptr_t>(target))
742     Вызывает abort()
745 Возвращает *target
```

<a id="sym-1889009"></a>

## google::protobuf::internal::TcParser::GetTableFromAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 748 · prototype

```
const TcParseTableBase * google::protobuf::internal::TcParser::GetTableFromAux(uint16_t type_card,TcParseTableBase::FieldAux aux)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889010"></a>

## google::protobuf::internal::TcParser::NewMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 750 · prototype

```
MessageLite * google::protobuf::internal::TcParser::NewMessage(const TcParseTableBase * table,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889011"></a>

## google::protobuf::internal::TcParser::AddMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 751 · prototype

```
MessageLite * google::protobuf::internal::TcParser::AddMessage(const TcParseTableBase * table,RepeatedPtrFieldBase & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889012"></a>

## google::protobuf::internal::TcParser::MaybeCreateRepeatedRefAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 755 · function

```
T & google::protobuf::internal::TcParser::MaybeCreateRepeatedRefAt(void * x,size_t offset,MessageLite * msg)
```

Границы Ctags · строки 755–763

```
757 Если (!is_split)
757   Возвращает RefAt<T>(x, offset)
758 Объявляет — void*& ptr = RefAt<void*>(x, offset);
759 Если (ptr == DefaultRawPtr())
760   Записывает в ptr значение Arena::Create<T>(msg->GetArena())
762 Возвращает *static_cast<T*>(ptr)
```

<a id="sym-1889013"></a>

## google::protobuf::internal::TcParser::MaybeCreateRepeatedFieldRefAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 766 · function

```
RepeatedField<T> & google::protobuf::internal::TcParser::MaybeCreateRepeatedFieldRefAt(void * x,size_t offset,MessageLite * msg)
```

Границы Ctags · строки 766–769

```
768 Возвращает MaybeCreateRepeatedRefAt<RepeatedField<T>, is_split>(x, offset, msg)
```

<a id="sym-1889014"></a>

## google::protobuf::internal::TcParser::MaybeCreateRepeatedPtrFieldRefAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 772 · function

```
RepeatedPtrField<T> & google::protobuf::internal::TcParser::MaybeCreateRepeatedPtrFieldRefAt(void * x,size_t offset,MessageLite * msg)
```

Границы Ctags · строки 772–776

```
774 Возвращает MaybeCreateRepeatedRefAt<RepeatedPtrField<T>, is_split>(x, offset, msg)
```

<a id="sym-1889015"></a>

## google::protobuf::internal::TcParser::ReadAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 779 · function

```
T google::protobuf::internal::TcParser::ReadAt(const void * x,size_t offset)
```

AST · строки 779–783

```
780 Объявляет — T out;
781 Вызывает memcpy(&out, static_cast<const char*>(x) + offset, sizeof(T))
782 Возвращает out
```

<a id="sym-1889016"></a>

## google::protobuf::internal::TcParser::MiniParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 794 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MiniParse(PROTOBUF_TC_PARAM_NO_DATA_DECL)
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

<a id="sym-1889017"></a>

## google::protobuf::internal::TcParser::FastEndG1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 797 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEndG1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889018"></a>

## google::protobuf::internal::TcParser::FastEndG2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 799 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEndG2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889019"></a>

## google::protobuf::internal::TcParser::GetMapAuxInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 803 · function

```
MapAuxInfo google::protobuf::internal::TcParser::GetMapAuxInfo(bool fail_on_utf8_failure,bool log_debug_utf8_failure,bool validated_enum_value,int key_type,int value_type,bool is_lite)
```

AST · строки 803–817

```
808 Возвращает { MakeMapTypeCard(1, static_cast<WireFormatLite::FieldType>(key_type)), MakeMapTypeCard(2, static_cast<WireFormatLite::FieldType>(value_type)), true, is_lite, fail_on_utf8_failure, log_debug_utf8_failure, validated_enum_value, }
```

<a id="sym-1889020"></a>

## google::protobuf::internal::TcParser::VerifyHasBitConsistency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 819 · prototype

```
void google::protobuf::internal::TcParser::VerifyHasBitConsistency(const MessageLite * msg,const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1148](symbols-1890.md#sym-1889086)

<a id="sym-1889021"></a>

## google::protobuf::internal::TcParser::FastVarintS1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 825 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastVarintS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Optimized small tag varint parser for int32/int64
```

<a id="sym-1889022"></a>

## google::protobuf::internal::TcParser::MaybeGetSplitBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 828 · prototype

```
void * google::protobuf::internal::TcParser::MaybeGetSplitBase(MessageLite * msg,bool is_split,const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889023"></a>

## google::protobuf::internal::TcParser::TestMiniParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 840 · prototype

```
PROTOBUF_NOINLINE TestMiniParseResult google::protobuf::internal::TcParser::TestMiniParse(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889024"></a>

## google::protobuf::internal::TcParser::MiniParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 842 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MiniParse(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889025"></a>

## google::protobuf::internal::TcParser::SingularParseMessageAuxImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 845 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularParseMessageAuxImpl(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889026"></a>

## google::protobuf::internal::TcParser::RepeatedParseMessageAuxImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 848 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedParseMessageAuxImpl(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889027"></a>

## google::protobuf::internal::TcParser::LazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 851 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::LazyMessage(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889028"></a>

## google::protobuf::internal::TcParser::FastEndGroupImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 854 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastEndGroupImpl(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889029"></a>

## google::protobuf::internal::TcParser::SyncHasbits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 856 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TcParser::SyncHasbits(MessageLite * msg,uint64_t hasbits,const TcParseTableBase * table)
```

AST · строки 856–864

```
858 Объявляет — const uint32_t has_bits_offset = table->has_bits_offset;
859 Если (has_bits_offset)
862   Обновляет RefAt<uint32_t>(msg, has_bits_offset) операцией |= с static_cast<uint32_t>(hasbits)
```

<a id="sym-1889030"></a>

## google::protobuf::internal::TcParser::TagDispatch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 866 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::TagDispatch(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889031"></a>

## google::protobuf::internal::TcParser::ToTagDispatch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 867 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::ToTagDispatch(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889032"></a>

## google::protobuf::internal::TcParser::ToParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 868 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::ToParseLoop(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889033"></a>

## google::protobuf::internal::TcParser::Error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 870 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::Error(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889034"></a>

## google::protobuf::internal::TcParser::FastUnknownEnumFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 872 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::FastUnknownEnumFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889035"></a>

## google::protobuf::internal::TcParser::MpUnknownEnumFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 875 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpUnknownEnumFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889036"></a>

## google::protobuf::internal::TcParser::GetUnknownFieldOps

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 885 · prototype

```
const UnknownFieldOps & google::protobuf::internal::TcParser::GetUnknownFieldOps(const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889037"></a>

## google::protobuf::internal::TcParser::WriteVarintToUnknown

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 889 · function

```
void google::protobuf::internal::TcParser::WriteVarintToUnknown(MessageLite * msg,int number,int value)
```

AST · строки 889–893

```
890 Вызывает internal::WriteVarint( number, value, msg->_internal_metadata_.mutable_unknown_fields<UnknownFieldsT>())
```

<a id="sym-1889038"></a>

## google::protobuf::internal::TcParser::WriteLengthDelimitedToUnknown

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 895 · function

```
void google::protobuf::internal::TcParser::WriteLengthDelimitedToUnknown(MessageLite * msg,int number,absl::string_view value)
```

AST · строки 895–900

```
897 Вызывает internal::WriteLengthDelimited( number, value, msg->_internal_metadata_.mutable_unknown_fields<UnknownFieldsT>())
```

<a id="sym-1889039"></a>

## google::protobuf::internal::TcParser::GenericFallbackImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 903 · function

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::GenericFallbackImpl(PROTOBUF_TC_PARAM_DECL)
```

AST · строки 903–935

```
904 Если (ABSL_PREDICT_FALSE(ptr == nullptr))
906   Объявляет — static constexpr UnknownFieldOps kOps = { WriteVarintToUnknown<UnknownFieldsT>, WriteLengthDelimitedToUnknown<UnknownFieldsT>};
909   Возвращает reinterpret_cast<const char*>(&kOps)
912 Вызывает SyncHasbits(msg, hasbits, table)
913 Объявляет — uint32_t tag = data.tag();
914 Если ((tag & 7) == WireFormatLite::WIRETYPE_END_GROUP || tag == 0)
915   Вызывает ctx->SetLastTag(tag)
916   Возвращает ptr
919 Если (table->extension_offset != 0)
923   Возвращает RefAt<ExtensionSet>(msg, table->extension_offset) .ParseField( tag, ptr, static_cast<const MessageBaseT*>(table->default_instance()), &msg->_internal_metadata_, ctx)
928 Иначе
930   Возвращает UnknownFieldParse( tag, msg->_internal_metadata_.mutable_unknown_fields<UnknownFieldsT>(), ptr, ctx)
```

<a id="sym-1889040"></a>

## google::protobuf::internal::TcParser::MessageSetWireFormatParseLoopImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 938 · function

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MessageSetWireFormatParseLoopImpl(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

AST · строки 938–944

```
940 Возвращает RefAt<ExtensionSet>(msg, table->extension_offset) .ParseMessageSet( ptr, static_cast<const MessageBaseT*>(table->default_instance()), &msg->_internal_metadata_, ctx)
```

<a id="sym-1889041"></a>

## google::protobuf::internal::TcParser::SingularFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 951 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularFixed(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast fixed field parsing functions:
```

<a id="sym-1889042"></a>

## google::protobuf::internal::TcParser::RepeatedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 953 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889043"></a>

## google::protobuf::internal::TcParser::PackedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 955 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::PackedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889044"></a>

## google::protobuf::internal::TcParser::SingularVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 959 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularVarint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast varint field parsing functions:
```

<a id="sym-1889045"></a>

## google::protobuf::internal::TcParser::RepeatedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 961 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889046"></a>

## google::protobuf::internal::TcParser::PackedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 963 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::PackedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889047"></a>

## google::protobuf::internal::TcParser::SingularVarBigint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 967 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularVarBigint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Helper for ints > 127:
```

<a id="sym-1889048"></a>

## google::protobuf::internal::TcParser::SingularEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 972 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularEnum(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Implementations for fast enum field parsing functions:
```

<a id="sym-1889049"></a>

## google::protobuf::internal::TcParser::SingularEnumSmallRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 974 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularEnumSmallRange(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889050"></a>

## google::protobuf::internal::TcParser::RepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 977 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedEnum(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889051"></a>

## google::protobuf::internal::TcParser::PackedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 979 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::PackedEnum(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889052"></a>

## google::protobuf::internal::TcParser::RepeatedEnumSmallRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 981 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedEnumSmallRange(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889053"></a>

## google::protobuf::internal::TcParser::PackedEnumSmallRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 984 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::PackedEnumSmallRange(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889054"></a>

## google::protobuf::internal::TcParser::SingularString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 990 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::SingularString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889055"></a>

## google::protobuf::internal::TcParser::RepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 992 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::RepeatedString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889056"></a>

## google::protobuf::internal::TcParser::ParseRepeatedStringOnce

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 994 · prototype

```
const char * google::protobuf::internal::TcParser::ParseRepeatedStringOnce(const char * ptr,SerialArena * serial_arena,ParseContext * ctx,RepeatedPtrField<std::string> & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889057"></a>

## google::protobuf::internal::TcParser::AddUnknownEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 999 · prototype

```
PROTOBUF_NOINLINE void google::protobuf::internal::TcParser::AddUnknownEnum(MessageLite * msg,const TcParseTableBase * table,uint32_t tag,int32_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889058"></a>

## google::protobuf::internal::TcParser::WriteMapEntryAsUnknown

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1002 · prototype

```
void google::protobuf::internal::TcParser::WriteMapEntryAsUnknown(MessageLite * msg,const TcParseTableBase * table,UntypedMapBase & map,uint32_t tag,NodeBase * node,MapAuxInfo map_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889059"></a>

## google::protobuf::internal::TcParser::ParseOneMapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1007 · prototype

```
const char * google::protobuf::internal::TcParser::ParseOneMapEntry(NodeBase * node,const char * ptr,ParseContext * ctx,const TcParseTableBase::FieldAux * aux,const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,UntypedMapBase & map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889060"></a>

## google::protobuf::internal::TcParser::FindFieldEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1015 · prototype

```
const TcParseTableBase::FieldEntry * google::protobuf::internal::TcParser::FindFieldEntry(const TcParseTableBase * table,uint32_t field_num)
```

Комментарий исходника

```
Mini field lookup:
```

<a id="sym-1889061"></a>

## google::protobuf::internal::TcParser::MessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1017 · prototype

```
absl::string_view google::protobuf::internal::TcParser::MessageName(const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889062"></a>

## google::protobuf::internal::TcParser::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1018 · prototype

```
absl::string_view google::protobuf::internal::TcParser::FieldName(const TcParseTableBase * table,const TcParseTableBase::FieldEntry *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889063"></a>

## google::protobuf::internal::TcParser::FieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1020 · prototype

```
int google::protobuf::internal::TcParser::FieldNumber(const TcParseTableBase * table,const TcParseTableBase::FieldEntry *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889064"></a>

## google::protobuf::internal::TcParser::ChangeOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1022 · prototype

```
bool google::protobuf::internal::TcParser::ChangeOneof(const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,uint32_t field_num,ParseContext * ctx,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889065"></a>

## google::protobuf::internal::TcParser::ReportFastUtf8Error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1028 · prototype

```
void google::protobuf::internal::TcParser::ReportFastUtf8Error(uint32_t decoded_tag,const TcParseTableBase * table)
```

Комментарий исходника

```
UTF-8 validation:
```

<a id="sym-1889066"></a>

## google::protobuf::internal::TcParser::MpVerifyUtf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1030 · prototype

```
bool google::protobuf::internal::TcParser::MpVerifyUtf8(absl::string_view wire_bytes,const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,uint16_t xform_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889067"></a>

## google::protobuf::internal::TcParser::MpVerifyUtf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1034 · prototype

```
bool google::protobuf::internal::TcParser::MpVerifyUtf8(const absl::Cord & wire_bytes,const TcParseTableBase * table,const TcParseTableBase::FieldEntry & entry,uint16_t xform_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889068"></a>

## google::protobuf::internal::TcParser::MpVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1047 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpVarint(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Mini parsing:
```

<a id="sym-1889069"></a>

## google::protobuf::internal::TcParser::MpRepeatedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1050 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpRepeatedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889070"></a>

## google::protobuf::internal::TcParser::MpRepeatedVarintT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1053 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpRepeatedVarintT(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889071"></a>

## google::protobuf::internal::TcParser::MpPackedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1055 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpPackedVarint(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889072"></a>

## google::protobuf::internal::TcParser::MpPackedVarintT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1058 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpPackedVarintT(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889073"></a>

## google::protobuf::internal::TcParser::MpFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1060 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889074"></a>

## google::protobuf::internal::TcParser::MpRepeatedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1063 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpRepeatedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889075"></a>

## google::protobuf::internal::TcParser::MpPackedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1066 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpPackedFixed(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889076"></a>

## google::protobuf::internal::TcParser::MpString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1069 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889077"></a>

## google::protobuf::internal::TcParser::MpRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1072 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpRepeatedString(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889078"></a>

## google::protobuf::internal::TcParser::MpMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1075 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpMessage(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889079"></a>

## google::protobuf::internal::TcParser::MpRepeatedMessageOrGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1078 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpRepeatedMessageOrGroup(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889080"></a>

## google::protobuf::internal::TcParser::MpLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1080 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpLazyMessage(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889081"></a>

## google::protobuf::internal::TcParser::MpFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1082 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889082"></a>

## google::protobuf::internal::TcParser::MpMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1084 · prototype

```
PROTOBUF_NOINLINE PROTOBUF_CC const char * google::protobuf::internal::TcParser::MpMap(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889083"></a>

## google::protobuf::internal::TcParser::TagDispatch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1089 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::TagDispatch(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

AST с фрагментами · строки 1089–1098

```
1091 Объявляет — const auto coded_tag = UnalignedLoad<uint16_t>(ptr);
1092 Объявляет — const size_t idx = coded_tag & table->fast_idx_mask;
1093 Вызывает PROTOBUF_ASSUME((idx & 7) == 0)
1094 Объявляет — auto* fast_entry = table->fast_entry(idx >> 3);
1095 Объявляет — TcFieldData data = fast_entry->bits;
1096 Обновляет data.data операцией ^= с coded_tag
1097 Объявляет — PROTOBUF_MUSTTAIL return fast_entry->target()(PROTOBUF_TC_PARAM_PASS);
```

<a id="sym-1889084"></a>

## google::protobuf::internal::TcParser::ToTagDispatch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1105 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::ToTagDispatch(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

AST с фрагментами · строки 1105–1112

```
1107 Объявляет — constexpr bool always_return = !PROTOBUF_TAILCALL;
1108 Если (always_return || !ctx->DataAvailable(ptr))
1109   Объявляет — PROTOBUF_MUSTTAIL return ToParseLoop(PROTOBUF_TC_PARAM_NO_DATA_PASS);
1111 Объявляет — PROTOBUF_MUSTTAIL return TagDispatch(PROTOBUF_TC_PARAM_NO_DATA_PASS);
```

<a id="sym-1889085"></a>

## google::protobuf::internal::TcParser::ToParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1114 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::ToParseLoop(PROTOBUF_TC_PARAM_NO_DATA_DECL)
```

AST · строки 1114–1119

```
1116 Операция — (void)ctx
1117 Вызывает SyncHasbits(msg, hasbits, table)
1118 Возвращает ptr
```

<a id="sym-1889086"></a>

## google::protobuf::internal::TcParser::ParseLoop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1121 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::TcParser::ParseLoop(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * table)
```

AST · строки 1121–1151

```
1130 Обновляет table операцией += с 1
1131 Цикл с условием — while (!ctx->Done(&ptr))
1132   Ветка препроцессора — #if defined(__GNUC__)
1137     Операция — asm("" : "+r"(table))
1139   Записывает в ptr значение TagDispatch(msg, ptr, ctx, TcFieldData::DefaultInit(), table - 1, 0)
1140   Если (ptr == nullptr)
1140     Выходит из ближайшего цикла или switch — break;
1141   Если (ctx->LastTag() != 1)
1141     Выходит из ближайшего цикла или switch — break;
1143 Обновляет table операцией -= с 1
1144 Если (ABSL_PREDICT_FALSE(table->has_post_loop_handler))
1145   Возвращает table->post_loop_handler(msg, ptr, ctx)
1147 Если (ABSL_PREDICT_FALSE(PerformDebugChecks() && ptr == nullptr))
1148   Вызывает VerifyHasBitConsistency(msg, table)
1150 Возвращает ptr
```

<a id="sym-1889087"></a>

## google::protobuf::internal::TypeCardToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_tctable_impl.h, строка 1155 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::internal::TypeCardToString(uint16_t type_card)
```

Комментарий исходника

```
Prints the type card as or of labels, using known higher level labels.
Used for code generation, but also useful for debugging.
```

<a id="sym-1889088"></a>

## google::protobuf::internal::InitProtobufDefaultsSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 71 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InitProtobufDefaultsSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-1890.md#sym-1889089)

<a id="sym-1889089"></a>

## google::protobuf::internal::InitProtobufDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 72 · function

```
PROTOBUF_EXPORT void google::protobuf::internal::InitProtobufDefaults()
```

AST · строки 72–77

```
73 Если (ABSL_PREDICT_FALSE( !init_protobuf_defaults_state.load(std::memory_order_acquire)))
75   Вызывает InitProtobufDefaultsSlow()
```

<a id="sym-1889090"></a>

## google::protobuf::internal::GetEmptyString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 80 · function

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::GetEmptyString()
```

Границы Ctags · строки 80–83

```
81 Вызывает InitProtobufDefaults()
82 Возвращает GetEmptyStringAlreadyInited()
```

<a id="sym-1889091"></a>

## google::protobuf::internal::EmptyCord::EmptyCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 88 · function

```
google::protobuf::internal::EmptyCord::EmptyCord()
```

AST · строки 88–88

```
88 Инициализирует — : value()
88 Пустое тело функции.
```

<a id="sym-1889092"></a>

## google::protobuf::internal::EmptyCord::~EmptyCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 89 · function

```
google::protobuf::internal::EmptyCord::~EmptyCord()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1889093"></a>

## google::protobuf::internal::GetEmptyCordAlreadyInited

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 94 · function

```
const::absl::Cord & google::protobuf::internal::GetEmptyCordAlreadyInited()
```

Границы Ctags · строки 94–96

```
95 Возвращает empty_cord_.value
```

<a id="sym-1889094"></a>

## google::protobuf::internal::AllAreInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 104 · function

```
bool google::protobuf::internal::AllAreInitialized(const RepeatedPtrField<Msg> & t)
```

AST · строки 104–109

```
105 Цикл — for (int i = t.size(); --i >= 0;)
106   Если (!t.Get(i).IsInitialized())
106     Возвращает false
108 Возвращает true
```

<a id="sym-1889095"></a>

## google::protobuf::internal::AllAreInitializedWeak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 115 · function

```
bool google::protobuf::internal::AllAreInitializedWeak(const RepeatedPtrField<T> & t)
```

AST · строки 115–124

```
116 Цикл — for (int i = t.size(); --i >= 0;)
117   Если (!reinterpret_cast<const RepeatedPtrFieldBase&>(t) .Get<ImplicitWeakTypeHandler<T> >(i) .IsInitialized())
120     Возвращает false
123 Возвращает true
```

<a id="sym-1889096"></a>

## google::protobuf::internal::IsPresent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 126 · function

```
bool google::protobuf::internal::IsPresent(const void * base,uint32_t hasbit)
```

AST · строки 126–129

```
127 Объявляет — const uint32_t* has_bits_array = static_cast<const uint32_t*>(base);
128 Возвращает (has_bits_array[hasbit / 32] & (1u << (hasbit & 31))) != 0
```

<a id="sym-1889097"></a>

## google::protobuf::internal::IsOneofPresent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 131 · function

```
bool google::protobuf::internal::IsOneofPresent(const void * base,uint32_t offset,uint32_t tag)
```

AST · строки 131–135

```
132 Объявляет — const uint32_t* oneof = reinterpret_cast<const uint32_t*>( static_cast<const uint8_t*>(base) + offset);
134 Возвращает *oneof == tag >> 3
```

<a id="sym-1889098"></a>

## google::protobuf::internal::ExtensionSerializer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 141 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::ExtensionSerializer(const MessageLite * extendee,const uint8_t * ptr,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889099"></a>

## google::protobuf::internal::UnknownFieldSerializerLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 145 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::UnknownFieldSerializerLite(const uint8_t * base,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889100"></a>

## google::protobuf::internal::DuplicateIfNonNullInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 150 · prototype

```
PROTOBUF_EXPORT MessageLite * google::protobuf::internal::DuplicateIfNonNullInternal(MessageLite * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889101"></a>

## google::protobuf::internal::GetOwnedMessageInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 151 · prototype

```
PROTOBUF_EXPORT MessageLite * google::protobuf::internal::GetOwnedMessageInternal(Arena * message_arena,MessageLite * submessage,Arena * submessage_arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889102"></a>

## google::protobuf::internal::GenericSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 154 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::GenericSwap(MessageLite * m1,MessageLite * m2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889103"></a>

## google::protobuf::internal::GenericSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 156 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::GenericSwap(Message * m1,Message * m2)
```

Комментарий исходника

```
We specialize GenericSwap for non-lite messages to benefit from reflection.
```

<a id="sym-1889104"></a>

## google::protobuf::internal::DuplicateIfNonNull

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 159 · function

```
T * google::protobuf::internal::DuplicateIfNonNull(T * message)
```

AST · строки 159–164

```
162 Возвращает reinterpret_cast<T*>( DuplicateIfNonNullInternal(reinterpret_cast<MessageLite*>(message)))
```

<a id="sym-1889105"></a>

## google::protobuf::internal::GetOwnedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 167 · function

```
T * google::protobuf::internal::GetOwnedMessage(Arena * message_arena,T * submessage,Arena * submessage_arena)
```

AST · строки 167–174

```
171 Возвращает reinterpret_cast<T*>(GetOwnedMessageInternal( message_arena, reinterpret_cast<MessageLite*>(submessage), submessage_arena))
```

<a id="sym-1889106"></a>

## google::protobuf::internal::DestroyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 176 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::DestroyMessage(const void * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889107"></a>

## google::protobuf::internal::DestroyString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 177 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::DestroyString(const void * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889108"></a>

## google::protobuf::internal::OnShutdownDestroyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 179 · function

```
void google::protobuf::internal::OnShutdownDestroyMessage(const void * ptr)
```

Передаёт управление OnShutdownRun с аргументами DestroyMessage, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 179–181

```
180 Вызывает OnShutdownRun(DestroyMessage, ptr)
```

<a id="sym-1889109"></a>

## google::protobuf::internal::OnShutdownDestroyString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 183 · function

```
void google::protobuf::internal::OnShutdownDestroyString(const std::string * ptr)
```

Передаёт управление OnShutdownRun с аргументами DestroyString, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 183–185

```
184 Вызывает OnShutdownRun(DestroyString, ptr)
```

<a id="sym-1889110"></a>

## google::protobuf::internal::MapSorterIt::MapSorterIt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 193 · function

```
google::protobuf::internal::MapSorterIt::MapSorterIt(storage_type * ptr)
```

AST · строки 193–193

```
193 Инициализирует — : ptr(ptr)
193 Пустое тело функции.
```

<a id="sym-1889111"></a>

## google::protobuf::internal::MapSorterIt::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 194 · function

```
bool google::protobuf::internal::MapSorterIt::operator ==(const MapSorterIt & other) const
```

Результат определяет оператор == для левого операнда ptr и правого операнда other.ptr.

AST · строки 194–194

```
194 Возвращает ptr == other.ptr
```

<a id="sym-1889112"></a>

## google::protobuf::internal::MapSorterIt::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 195 · function

```
bool google::protobuf::internal::MapSorterIt::operator !=(const MapSorterIt & other) const
```

AST · строки 195–195

```
195 Возвращает !(*this == other)
```

<a id="sym-1889113"></a>

## google::protobuf::internal::MapSorterIt::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 196 · function

```
MapSorterIt & google::protobuf::internal::MapSorterIt::operator ++()
```

Границы Ctags · строки 196–199

```
197 Операция — ++ptr
198 Возвращает *this
```

<a id="sym-1889114"></a>

## google::protobuf::internal::MapSorterIt::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 200 · function

```
MapSorterIt google::protobuf::internal::MapSorterIt::operator ++(int)
```

AST · строки 200–204

```
201 Объявляет — auto other = *this;
202 Операция — ++ptr
203 Возвращает other
```

<a id="sym-1889115"></a>

## google::protobuf::internal::MapSorterIt::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 205 · function

```
MapSorterIt google::protobuf::internal::MapSorterIt::operator +(int v)
```

AST · строки 205–205

```
205 Возвращает MapSorterIt{ptr + v}
```

<a id="sym-1889116"></a>

## google::protobuf::internal::MapSorterLessThan::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 212 · function

```
bool google::protobuf::internal::MapSorterLessThan::operator ()(const storage_type & a,const storage_type & b) const
```

Результат определяет оператор < для левого операнда a.first и правого операнда b.first.

AST · строки 212–214

```
213 Возвращает a.first < b.first
```

<a id="sym-1889117"></a>

## google::protobuf::internal::MapSorterFlat::const_iterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 239 · function

```
pointer google::protobuf::internal::MapSorterFlat::const_iterator::operator ->() const
```

AST · строки 239–241

```
240 Возвращает static_cast<const value_type*>(this->ptr->second)
```

<a id="sym-1889118"></a>

## google::protobuf::internal::MapSorterFlat::const_iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 242 · function

```
reference google::protobuf::internal::MapSorterFlat::const_iterator::operator *() const
```

AST с фрагментами · строки 242–242

```
242 Возвращает *this->operator->()
```

<a id="sym-1889119"></a>

## google::protobuf::internal::MapSorterFlat::MapSorterFlat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 245 · function

```
google::protobuf::internal::MapSorterFlat::MapSorterFlat(const MapT & m)
```

AST · строки 245–254

```
246 Инициализирует — : size_(m.size()), items_(size_ ? new storage_type[size_] : nullptr)
247 Если (!size_)
247   Завершает вызов без значения
248 Объявляет — storage_type* it = &items_[0];
249 Перебор — for (const auto& entry : m)
250   Записывает в *it++ значение {entry.first, &entry}
252 Вызывает std::sort(&items_[0], &items_[size_], MapSorterLessThan<typename MapT::key_type>{})
```

<a id="sym-1889120"></a>

## google::protobuf::internal::MapSorterFlat::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 255 · function

```
size_t google::protobuf::internal::MapSorterFlat::size() const
```

AST · строки 255–255

```
255 Возвращает size_
```

<a id="sym-1889121"></a>

## google::protobuf::internal::MapSorterFlat::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 256 · function

```
const_iterator google::protobuf::internal::MapSorterFlat::begin() const
```

AST · строки 256–256

```
256 Возвращает {items_.get()}
```

<a id="sym-1889122"></a>

## google::protobuf::internal::MapSorterFlat::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 257 · function

```
const_iterator google::protobuf::internal::MapSorterFlat::end() const
```

AST · строки 257–257

```
257 Возвращает {items_.get() + size_}
```

<a id="sym-1889123"></a>

## google::protobuf::internal::MapSorterPtrLessThan::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 267 · function

```
bool google::protobuf::internal::MapSorterPtrLessThan::operator ()(const void * a,const void * b) const
```

AST · строки 267–272

```
270 Возвращает *reinterpret_cast<const KeyT*>(a) < *reinterpret_cast<const KeyT*>(b)
```

<a id="sym-1889124"></a>

## google::protobuf::internal::MapSorterPtr::const_iterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 296 · function

```
pointer google::protobuf::internal::MapSorterPtr::const_iterator::operator ->() const
```

AST · строки 296–298

```
297 Возвращает static_cast<const value_type*>(*this->ptr)
```

<a id="sym-1889125"></a>

## google::protobuf::internal::MapSorterPtr::const_iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 299 · function

```
reference google::protobuf::internal::MapSorterPtr::const_iterator::operator *() const
```

AST с фрагментами · строки 299–299

```
299 Возвращает *this->operator->()
```

<a id="sym-1889126"></a>

## google::protobuf::internal::MapSorterPtr::MapSorterPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 302 · function

```
google::protobuf::internal::MapSorterPtr::MapSorterPtr(const MapT & m)
```

AST с фрагментами · строки 302–313

```
303 Инициализирует — : size_(m.size()), items_(size_ ? new storage_type[size_] : nullptr)
304 Если (!size_)
304   Завершает вызов без значения
305 Объявляет — storage_type* it = &items_[0];
306 Перебор — for (const auto& entry : m)
307   Записывает в *it++ значение &entry
309 Операция — static_assert(PROTOBUF_FIELD_OFFSET(typename MapT::value_type, first) == 0, "Must hold for MapSorterPtrLessThan to work.");
311 Вызывает std::sort(&items_[0], &items_[size_], MapSorterPtrLessThan<typename MapT::key_type>{})
```

<a id="sym-1889127"></a>

## google::protobuf::internal::MapSorterPtr::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 314 · function

```
size_t google::protobuf::internal::MapSorterPtr::size() const
```

AST · строки 314–314

```
314 Возвращает size_
```

<a id="sym-1889128"></a>

## google::protobuf::internal::MapSorterPtr::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 315 · function

```
const_iterator google::protobuf::internal::MapSorterPtr::begin() const
```

AST · строки 315–315

```
315 Возвращает {items_.get()}
```

<a id="sym-1889129"></a>

## google::protobuf::internal::MapSorterPtr::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 316 · function

```
const_iterator google::protobuf::internal::MapSorterPtr::end() const
```

AST · строки 316–316

```
316 Возвращает {items_.get() + size_}
```

<a id="sym-1889130"></a>

## google::protobuf::internal::BytesTag::BytesTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 336 · prototype

```
google::protobuf::internal::BytesTag::BytesTag()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889131"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 342 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,const std::string & value,BytesTag tag=BytesTag{})
```

Передаёт управление dest.assign с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает dest.assign(value)
```

<a id="sym-1889132"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 346 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,std::string && value,BytesTag tag=BytesTag{})
```

AST · строки 346–349

```
348 Вызывает dest.assign(std::move(value))
```

<a id="sym-1889133"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 350 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,const char * value,BytesTag tag=BytesTag{})
```

Передаёт управление dest.assign с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает dest.assign(value)
```

<a id="sym-1889134"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 354 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,const char * value,std::size_t size)
```

Передаёт управление dest.assign с аргументами value, size. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает dest.assign(value, size)
```

<a id="sym-1889135"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 358 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,const void * value,std::size_t size,BytesTag tag)
```

AST · строки 358–361

```
360 Вызывает dest.assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-1889136"></a>

## google::protobuf::internal::AssignToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 362 · function

```
void google::protobuf::internal::AssignToString(std::string & dest,absl::string_view value,BytesTag tag=BytesTag{})
```

AST · строки 362–365

```
364 Вызывает dest.assign(value.data(), value.size())
```

<a id="sym-1889137"></a>

## google::protobuf::internal::AddToRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 371 · function

```
void google::protobuf::internal::AddToRepeatedPtrField(google::protobuf::RepeatedPtrField<std::string> & dest,Arg && value,Args...args)
```

AST · строки 371–374

```
373 Вызывает AssignToString(*dest.Add(), std::forward<Arg>(value), args...)
```

<a id="sym-1889138"></a>

## google::protobuf::internal::AddToRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 375 · function

```
void google::protobuf::internal::AddToRepeatedPtrField(google::protobuf::RepeatedPtrField<std::string> & dest,std::string && value,BytesTag tag=BytesTag{})
```

AST · строки 375–379

```
378 Вызывает dest.Add(std::move(value))
```

<a id="sym-1889139"></a>

## google::protobuf::internal::EncodePlacementArenaOffsets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/generated_message_util.h, строка 381 · function

```
absl::optional<uintptr_t> google::protobuf::internal::EncodePlacementArenaOffsets(std::initializer_list<size_t> offsets)
```

AST · строки 381–392

```
383 Объявляет — uintptr_t arena_bits = 0;
384 Перебор — for (size_t offset : offsets)
385   Обновляет offset операцией /= с sizeof(Arena*)
386   Если (offset >= sizeof(arena_bits) * 8)
387     Возвращает absl::nullopt
389   Обновляет arena_bits операцией |= с uintptr_t{1} << offset
391 Возвращает arena_bits
```

<a id="sym-1889140"></a>

## google::protobuf::internal::HasBits::HasBits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 31 · function

```
PROTOBUF_NDEBUG_INLINE  google::protobuf::internal::HasBits::HasBits()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1889141"></a>

## google::protobuf::internal::HasBits::HasBits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 33 · function

```
google::protobuf::internal::HasBits::HasBits(std::initializer_list<uint32_t> has_bits)
```

AST · строки 33–35

```
33 Инициализирует — : has_bits_{}
34 Вызывает Copy(has_bits_, &*has_bits.begin(), has_bits.size())
```

<a id="sym-1889142"></a>

## google::protobuf::internal::HasBits::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 37 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::HasBits::Clear()
```

AST · строки 37–39

```
38 Вызывает memset(has_bits_, 0, sizeof(has_bits_))
```

<a id="sym-1889143"></a>

## google::protobuf::internal::HasBits::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 41 · function

```
PROTOBUF_NDEBUG_INLINE uint32_t & google::protobuf::internal::HasBits::operator [](int index)
```

Возвращает результат индексирования has_bits_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа has_bits_.

Границы Ctags · строки 41–43

```
42 Возвращает has_bits_[index]
```

<a id="sym-1889144"></a>

## google::protobuf::internal::HasBits::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 45 · function

```
PROTOBUF_NDEBUG_INLINE const uint32_t & google::protobuf::internal::HasBits::operator [](int index) const
```

Возвращает результат индексирования has_bits_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа has_bits_.

Границы Ctags · строки 45–47

```
46 Возвращает has_bits_[index]
```

<a id="sym-1889145"></a>

## google::protobuf::internal::HasBits::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 49 · function

```
bool google::protobuf::internal::HasBits::operator ==(const HasBits<doublewords> & rhs) const
```

AST · строки 49–51

```
50 Возвращает memcmp(has_bits_, rhs.has_bits_, sizeof(has_bits_)) == 0
```

<a id="sym-1889146"></a>

## google::protobuf::internal::HasBits::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 53 · function

```
bool google::protobuf::internal::HasBits::operator !=(const HasBits<doublewords> & rhs) const
```

AST · строки 53–55

```
54 Возвращает !(*this == rhs)
```

<a id="sym-1889147"></a>

## google::protobuf::internal::HasBits::Or

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 57 · function

```
void google::protobuf::internal::HasBits::Or(const HasBits<doublewords> & rhs)
```

AST · строки 57–64

```
58 Цикл — for (int i = 0; (i + 1) < doublewords; i += 2)
59   Вызывает Write64B(Read64B(i) | rhs.Read64B(i), i)
61 Если ((doublewords % 2) != 0)
62   Обновляет has_bits_[doublewords - 1] операцией |= с rhs.has_bits_[doublewords - 1]
```

<a id="sym-1889148"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 66 · prototype

```
bool google::protobuf::internal::HasBits::empty() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1890.md#sym-1889152) · [вариант 2](symbols-1890.md#sym-1889153) · [вариант 3](symbols-1890.md#sym-1889154) · [вариант 4](symbols-1890.md#sym-1889155) · [вариант 5](symbols-1890.md#sym-1889156)

<a id="sym-1889149"></a>

## google::protobuf::internal::HasBits::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 73 · function

```
void google::protobuf::internal::HasBits::Copy(uint32_t * dst,const uint32_t * src,size_t n)
```

AST · строки 73–82

```
75 Вызывает assert(n <= doublewords)
76 Цикл — for (size_t ix = 0; ix < n; ++ix)
77   Записывает в dst[ix] значение src[ix]
79 Цикл — for (size_t ix = n; ix < doublewords; ++ix)
80   Записывает в dst[ix] значение 0
```

<a id="sym-1889150"></a>

## google::protobuf::internal::HasBits::Read64B

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 84 · function

```
uint64_t google::protobuf::internal::HasBits::Read64B(int index) const
```

AST · строки 84–88

```
85 Объявляет — uint64_t v;
86 Вызывает memcpy(&v, has_bits_ + index, sizeof(v))
87 Возвращает v
```

<a id="sym-1889151"></a>

## google::protobuf::internal::HasBits::Write64B

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 90 · function

```
void google::protobuf::internal::HasBits::Write64B(uint64_t v,int index)
```

AST · строки 90–92

```
91 Вызывает memcpy(has_bits_ + index, &v, sizeof(v))
```

<a id="sym-1889152"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 98 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 98–100

```
99 Возвращает !has_bits_[0]
```

<a id="sym-1889153"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 103 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 103–105

```
104 Возвращает !(has_bits_[0] | has_bits_[1])
```

<a id="sym-1889154"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 108 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 108–110

```
109 Возвращает !(has_bits_[0] | has_bits_[1] | has_bits_[2])
```

<a id="sym-1889155"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 113 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 113–115

```
114 Возвращает !(has_bits_[0] | has_bits_[1] | has_bits_[2] | has_bits_[3])
```

<a id="sym-1889156"></a>

## google::protobuf::internal::HasBits::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/has_bits.h, строка 118 · function

```
bool google::protobuf::internal::HasBits::empty() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_HAS_BITS_H__
```

AST · строки 118–123

```
119 Перебор — for (uint32_t bits : has_bits_)
120   Если (bits)
120     Возвращает false
122 Возвращает true
```

<a id="sym-1889157"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 39 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage()
```

AST · строки 39–39

```
39 Инициализирует — : ImplicitWeakMessage(nullptr)
39 Пустое тело функции.
```

<a id="sym-1889158"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 40 · prototype

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889159"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 41 · prototype

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(const ImplicitWeakMessage &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889160"></a>

## google::protobuf::internal::ImplicitWeakMessage::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 42 · prototype

```
ImplicitWeakMessage & google::protobuf::internal::ImplicitWeakMessage::operator =(const ImplicitWeakMessage &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889161"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 45 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(internal::InternalVisibility,Arena * arena)
```

AST · строки 45–46

```
46 Инициализирует — : ImplicitWeakMessage(arena)
46 Пустое тело функции.
```

<a id="sym-1889162"></a>

## google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 49 · function

```
google::protobuf::internal::ImplicitWeakMessage::ImplicitWeakMessage(Arena * arena)
```

AST · строки 49–51

```
50 Инициализирует — : MessageLite(arena, class_data_.base()), data_(Arena::Create<std::string>(arena))
51 Пустое тело функции.
```

<a id="sym-1889163"></a>

## google::protobuf::internal::ImplicitWeakMessage::~ImplicitWeakMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 53 · function

```
google::protobuf::internal::ImplicitWeakMessage::~ImplicitWeakMessage()
```

AST · строки 53–53

```
53 Операция — delete data_
```

<a id="sym-1889164"></a>

## google::protobuf::internal::ImplicitWeakMessage::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 55 · prototype

```
const ImplicitWeakMessage & google::protobuf::internal::ImplicitWeakMessage::default_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889165"></a>

## google::protobuf::internal::ImplicitWeakMessage::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 57 · prototype

```
const ClassData * google::protobuf::internal::ImplicitWeakMessage::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889166"></a>

## google::protobuf::internal::ImplicitWeakMessage::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 59 · function

```
void google::protobuf::internal::ImplicitWeakMessage::Clear()
```

Передаёт управление data_->clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 59–59

```
59 Вызывает data_->clear()
```

<a id="sym-1889167"></a>

## google::protobuf::internal::ImplicitWeakMessage::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 61 · function

```
size_t google::protobuf::internal::ImplicitWeakMessage::ByteSizeLong() const
```

AST · строки 61–65

```
62 Объявляет — size_t size = data_ == nullptr ? 0 : data_->size();
63 Вызывает cached_size_.Set(internal::ToCachedSize(size))
64 Возвращает size
```

<a id="sym-1889168"></a>

## google::protobuf::internal::ImplicitWeakMessage::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 67 · function

```
uint8_t * google::protobuf::internal::ImplicitWeakMessage::_InternalSerialize(uint8_t * target,io::EpsCopyOutputStream * stream) const
```

AST · строки 67–74

```
69 Если (data_ == nullptr)
70   Возвращает target
72 Возвращает stream->WriteRaw(data_->data(), static_cast<int>(data_->size()), target)
```

<a id="sym-1889169"></a>

## google::protobuf::internal::ImplicitWeakMessage::ParseImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 79 · prototype

```
PROTOBUF_CC const char * google::protobuf::internal::ImplicitWeakMessage::ParseImpl(ImplicitWeakMessage * msg,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889170"></a>

## google::protobuf::internal::ImplicitWeakMessage::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 86 · prototype

```
void google::protobuf::internal::ImplicitWeakMessage::MergeImpl(MessageLite &,const MessageLite &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889171"></a>

## google::protobuf::internal::ImplicitWeakMessage::DestroyImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 88 · function

```
void google::protobuf::internal::ImplicitWeakMessage::DestroyImpl(MessageLite & msg)
```

AST · строки 88–90

```
89 Вызывает static_cast<ImplicitWeakMessage&>(msg).~ImplicitWeakMessage()
```

<a id="sym-1889172"></a>

## google::protobuf::internal::ImplicitWeakMessage::ByteSizeLongImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 91 · function

```
size_t google::protobuf::internal::ImplicitWeakMessage::ByteSizeLongImpl(const MessageLite & msg)
```

AST · строки 91–93

```
92 Возвращает static_cast<const ImplicitWeakMessage&>(msg).ByteSizeLong()
```

<a id="sym-1889173"></a>

## google::protobuf::internal::ImplicitWeakMessage::_InternalSerializeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 95 · function

```
uint8_t * google::protobuf::internal::ImplicitWeakMessage::_InternalSerializeImpl(const MessageLite & msg,uint8_t * target,io::EpsCopyOutputStream * stream)
```

AST · строки 95–100

```
98 Возвращает static_cast<const ImplicitWeakMessage&>(msg)._InternalSerialize( target, stream)
```

<a id="sym-1889174"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::NewFromPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 119 · function

```
MessageLite * google::protobuf::internal::ImplicitWeakTypeHandler::NewFromPrototype(const MessageLite * prototype,Arena * arena=nullptr)
```

Возвращает результат prototype->New с аргументами arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает prototype->New(arena)
```

<a id="sym-1889175"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 124 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Delete(MessageLite * value,Arena * arena)
```

AST · строки 124–128

```
125 Если (arena == nullptr)
126   Операция — delete value
```

<a id="sym-1889176"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 129 · function

```
Arena * google::protobuf::internal::ImplicitWeakTypeHandler::GetArena(MessageLite * value)
```

Возвращает результат value->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает value->GetArena()
```

<a id="sym-1889177"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 132 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Clear(MessageLite * value)
```

Передаёт управление value->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает value->Clear()
```

<a id="sym-1889178"></a>

## google::protobuf::internal::ImplicitWeakTypeHandler::Merge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 133 · function

```
void google::protobuf::internal::ImplicitWeakTypeHandler::Merge(const MessageLite & from,MessageLite * to)
```

Передаёт управление to->CheckTypeAndMergeFrom с аргументами from. Сам вызов записан как отдельная инструкция.

AST · строки 133–135

```
134 Вызывает to->CheckTypeAndMergeFrom(from)
```

<a id="sym-1889179"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 147 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField()
```

AST · строки 147–147

```
147 Инициализирует — : weak()
147 Пустое тело функции.
```

<a id="sym-1889180"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 148 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(const WeakRepeatedPtrField & rhs)
```

AST · строки 148–149

```
149 Инициализирует — : WeakRepeatedPtrField(nullptr, rhs)
149 Пустое тело функции.
```

<a id="sym-1889181"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 152 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(internal::InternalVisibility,Arena * arena)
```

AST · строки 152–153

```
153 Инициализирует — : WeakRepeatedPtrField(arena)
153 Пустое тело функции.
```

<a id="sym-1889182"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 154 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(internal::InternalVisibility,Arena * arena,const WeakRepeatedPtrField & rhs)
```

AST · строки 154–156

```
156 Инициализирует — : WeakRepeatedPtrField(arena, rhs)
156 Пустое тело функции.
```

<a id="sym-1889183"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 159 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(Arena * arena)
```

AST · строки 159–159

```
159 Инициализирует — : weak(arena)
159 Пустое тело функции.
```

<a id="sym-1889184"></a>

## google::protobuf::WeakRepeatedPtrField::~WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 161 · function

```
google::protobuf::WeakRepeatedPtrField::~WeakRepeatedPtrField()
```

AST · строки 161–165

```
162 Если (weak.NeedsDestroy())
163   Вызывает weak.DestroyProtos()
```

<a id="sym-1889185"></a>

## google::protobuf::WeakRepeatedPtrField::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 175 · function

```
bool google::protobuf::WeakRepeatedPtrField::empty() const
```

AST · строки 175–175

```
175 Возвращает base().empty()
```

<a id="sym-1889186"></a>

## google::protobuf::WeakRepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 176 · function

```
iterator google::protobuf::WeakRepeatedPtrField::begin()
```

AST · строки 176–176

```
176 Возвращает iterator(base().raw_data())
```

<a id="sym-1889187"></a>

## google::protobuf::WeakRepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 177 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::begin() const
```

AST · строки 177–177

```
177 Возвращает iterator(base().raw_data())
```

<a id="sym-1889188"></a>

## google::protobuf::WeakRepeatedPtrField::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 178 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает begin()
```

<a id="sym-1889189"></a>

## google::protobuf::WeakRepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 179 · function

```
iterator google::protobuf::WeakRepeatedPtrField::end()
```

AST · строки 179–179

```
179 Возвращает begin() + base().size()
```

<a id="sym-1889190"></a>

## google::protobuf::WeakRepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 180 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::end() const
```

AST · строки 180–180

```
180 Возвращает begin() + base().size()
```

<a id="sym-1889191"></a>

## google::protobuf::WeakRepeatedPtrField::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 181 · function

```
const_iterator google::protobuf::WeakRepeatedPtrField::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает end()
```

<a id="sym-1889192"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 182 · function

```
pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_begin()
```

AST · строки 182–184

```
183 Возвращает pointer_iterator(base().raw_mutable_data())
```

<a id="sym-1889193"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 185 · function

```
const_pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_begin() const
```

AST · строки 185–187

```
186 Возвращает const_pointer_iterator(base().raw_data())
```

<a id="sym-1889194"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 188 · function

```
pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_end()
```

AST · строки 188–190

```
189 Возвращает pointer_iterator(base().raw_mutable_data() + base().size())
```

<a id="sym-1889195"></a>

## google::protobuf::WeakRepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 191 · function

```
const_pointer_iterator google::protobuf::WeakRepeatedPtrField::pointer_end() const
```

AST · строки 191–193

```
192 Возвращает const_pointer_iterator(base().raw_data() + base().size())
```

<a id="sym-1889196"></a>

## google::protobuf::WeakRepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 195 · function

```
T * google::protobuf::WeakRepeatedPtrField::Add()
```

Возвращает результат weak.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает weak.Add()
```

<a id="sym-1889197"></a>

## google::protobuf::WeakRepeatedPtrField::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 196 · function

```
void google::protobuf::WeakRepeatedPtrField::Clear()
```

AST · строки 196–196

```
196 Вызывает base().template Clear<TypeHandler>()
```

<a id="sym-1889198"></a>

## google::protobuf::WeakRepeatedPtrField::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 197 · function

```
void google::protobuf::WeakRepeatedPtrField::MergeFrom(const WeakRepeatedPtrField & other)
```

AST · строки 197–200

```
198 Если (other.empty())
198   Завершает вызов без значения
199 Вызывает base().template MergeFrom<MessageLite>(other.base())
```

<a id="sym-1889199"></a>

## google::protobuf::WeakRepeatedPtrField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 201 · function

```
void google::protobuf::WeakRepeatedPtrField::InternalSwap(WeakRepeatedPtrField * PROTOBUF_RESTRICT other)
```

Границы Ctags · строки 201–203

```
202 Вызывает base().InternalSwap(&other->base())
```

<a id="sym-1889200"></a>

## google::protobuf::WeakRepeatedPtrField::base

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 205 · function

```
const internal::RepeatedPtrFieldBase & google::protobuf::WeakRepeatedPtrField::base() const
```

Границы Ctags · строки 205–205

```
205 Возвращает weak
```

<a id="sym-1889201"></a>

## google::protobuf::WeakRepeatedPtrField::base

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 206 · function

```
internal::RepeatedPtrFieldBase & google::protobuf::WeakRepeatedPtrField::base()
```

Границы Ctags · строки 206–206

```
206 Возвращает weak
```

<a id="sym-1889202"></a>

## google::protobuf::WeakRepeatedPtrField::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 214 · function

```
size_t google::protobuf::WeakRepeatedPtrField::InternalGetArenaOffset(internal::InternalVisibility visibility)
```

AST · строки 214–217

```
216 Возвращает decltype(weak)::InternalGetArenaOffset(visibility)
```

<a id="sym-1889203"></a>

## google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/implicit_weak_message.h, строка 220 · function

```
google::protobuf::WeakRepeatedPtrField::WeakRepeatedPtrField(Arena * arena,const WeakRepeatedPtrField & rhs)
```

AST · строки 220–223

```
221 Инициализирует — : WeakRepeatedPtrField(arena)
222 Вызывает MergeFrom(rhs)
```

<a id="sym-1889204"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 88 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField()
```

AST · строки 88–88

```
88 Инициализирует — : str_()
88 Пустое тело функции.
```

<a id="sym-1889205"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 89 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const InlinedStringField &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889206"></a>

## google::protobuf::internal::InlinedStringField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 90 · prototype

```
InlinedStringField & google::protobuf::internal::InlinedStringField::operator =(const InlinedStringField &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889207"></a>

## google::protobuf::internal::InlinedStringField::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 93 · function

```
void google::protobuf::internal::InlinedStringField::Init()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1889208"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 96 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const ExplicitlyConstructed<std::string> *,bool)
```

AST · строки 96–99

```
99 Инициализирует — : str_{}
99 Пустое тело функции.
```

<a id="sym-1889209"></a>

## google::protobuf::internal::InlinedStringField::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 101 · function

```
void google::protobuf::internal::InlinedStringField::Init()
```

AST · строки 101–101

```
101 Операция — ::new (static_cast<void*>(&str_)) std::string()
```

<a id="sym-1889210"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 104 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const ExplicitlyConstructed<std::string> *,bool)
```

AST · строки 104–107

```
107 Инициализирует — : dummy_{}
107 Пустое тело функции.
```

<a id="sym-1889211"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 110 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const std::string & default_value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889269)

<a id="sym-1889212"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 111 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena * arena)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889274)

<a id="sym-1889213"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 112 · prototype

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena * arena,const InlinedStringField & rhs)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889275)

<a id="sym-1889214"></a>

## google::protobuf::internal::InlinedStringField::~InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 113 · function

```
google::protobuf::internal::InlinedStringField::~InlinedStringField()
```

Передаёт управление Destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает Destruct()
```

<a id="sym-1889215"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 125 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(absl::string_view value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889282)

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

<a id="sym-1889216"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 130 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Комментарий исходника

```
Rvalue Set. If this field is donated, this method will undonate this field
by mutating the `donating_states` according to `mask`.
```

<a id="sym-1889217"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 133 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889283)

<a id="sym-1889218"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 136 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889284)

<a id="sym-1889219"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 140 · prototype

```
void google::protobuf::internal::InlinedStringField::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889289)

<a id="sym-1889220"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 144 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(absl::string_view value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889285)

<a id="sym-1889221"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 147 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889286)

<a id="sym-1889222"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 150 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889287)

<a id="sym-1889223"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 153 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889288)

<a id="sym-1889224"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 158 · prototype

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889290)

<a id="sym-1889225"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 162 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::SetNoArena(absl::string_view value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 466](symbols-1890.md#sym-1889282)

<a id="sym-1889226"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 163 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::SetNoArena(std::string && value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 466](symbols-1890.md#sym-1889282)

<a id="sym-1889227"></a>

## google::protobuf::internal::InlinedStringField::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 166 · function

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::InlinedStringField::Get() const
```

Возвращает результат GetNoArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–166

```
166 Возвращает GetNoArena()
```

<a id="sym-1889228"></a>

## google::protobuf::internal::InlinedStringField::GetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 167 · prototype

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::InlinedStringField::GetNoArena() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 166](symbols-1890.md#sym-1889227)

<a id="sym-1889229"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 173 · prototype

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

<a id="sym-1889230"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 175 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(const LazyString & default_value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889231"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 182 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(std::nullptr_t)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889292)

Комментарий исходника

```
Mutable(nullptr_t) is an overload to explicitly support Mutable(nullptr)
calls used by the internal parser logic. This provides API equivalence with
ArenaStringPtr, while still protecting against calls with arena pointers.
```

<a id="sym-1889232"></a>

## google::protobuf::internal::InlinedStringField::MutableNoCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 183 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::MutableNoCopy(std::nullptr_t)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889293)

<a id="sym-1889233"></a>

## google::protobuf::internal::InlinedStringField::SetAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 191 · prototype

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

<a id="sym-1889234"></a>

## google::protobuf::internal::InlinedStringField::SetAllocatedNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 195 · prototype

```
void google::protobuf::internal::InlinedStringField::SetAllocatedNoArena(const std::string * default_value,std::string * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889277)

<a id="sym-1889235"></a>

## google::protobuf::internal::InlinedStringField::Release

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 202 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Release(Arena * arena,bool donated)
```

Комментарий исходника

```
Release returns a std::string* instance that is heap-allocated and is not
Own()'d by any arena. If the field is not set, this returns nullptr. The
caller retains ownership. Clears this field back to nullptr state. Used to
implement release_<field>() methods on generated classes.
```

<a id="sym-1889236"></a>

## google::protobuf::internal::InlinedStringField::Release

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 203 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::Release()
```

Комментарий исходника

```
Release returns a std::string* instance that is heap-allocated and is not
Own()'d by any arena. If the field is not set, this returns nullptr. The
caller retains ownership. Clears this field back to nullptr state. Used to
implement release_<field>() methods on generated classes.
```

<a id="sym-1889237"></a>

## google::protobuf::internal::InlinedStringField::Release

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 209 · function

```
std::string * google::protobuf::internal::InlinedStringField::Release(const std::string *,Arena * arena,bool donated)
```

Возвращает результат Release с аргументами arena, donated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Release(arena, donated)
```

<a id="sym-1889238"></a>

## google::protobuf::internal::InlinedStringField::ReleaseNonDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 214 · function

```
std::string * google::protobuf::internal::InlinedStringField::ReleaseNonDefault(const std::string *,Arena * arena)
```

Возвращает результат Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает Release()
```

<a id="sym-1889239"></a>

## google::protobuf::internal::InlinedStringField::ReleaseNonDefaultNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 219 · function

```
std::string * google::protobuf::internal::InlinedStringField::ReleaseNonDefaultNoArena(const std::string * default_value)
```

Возвращает результат Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–221

```
220 Возвращает Release()
```

<a id="sym-1889240"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 223 · function

```
void google::protobuf::internal::InlinedStringField::Set(const std::string *,absl::string_view value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 223–227

```
226 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889241"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 229 · function

```
void google::protobuf::internal::InlinedStringField::Set(const std::string *,std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 229–232

```
231 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889242"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 236 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam,const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает Set(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889243"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 242 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam p1,const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, size, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 242–246

```
245 Вызывает Set(str, size, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889244"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 249 · function

```
void google::protobuf::internal::InlinedStringField::Set(FirstParam p1,std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами const_string_ref, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 249–254

```
253 Вызывает Set(const_string_ref, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889245"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 256 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const std::string *,absl::string_view value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 256–260

```
259 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889246"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 263 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const std::string *,std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 263–267

```
266 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889247"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 270 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление SetBytes с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 270–274

```
273 Вызывает SetBytes(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889248"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 277 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление SetBytes с аргументами p, size, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 277–281

```
280 Вызывает SetBytes(p, size, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889249"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 284 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(FirstParam p1,std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 284–290

```
288 Вызывает SetBytes(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889250"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 292 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(const std::string *,absl::string_view value)
```

Передаёт управление SetNoArena с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 292–294

```
293 Вызывает SetNoArena(value)
```

<a id="sym-1889251"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 295 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(const std::string *,std::string && value)
```

AST · строки 295–297

```
296 Вызывает SetNoArena(std::move(value))
```

<a id="sym-1889252"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 299 · function

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(ArenaStringPtr::EmptyDefault,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Возвращает результат Mutable с аргументами arena, donated, donating_states, mask, msg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–303

```
302 Возвращает Mutable(arena, donated, donating_states, mask, msg)
```

<a id="sym-1889253"></a>

## google::protobuf::internal::InlinedStringField::MutableNoArenaNoDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 305 · function

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::MutableNoArenaNoDefault(const std::string *)
```

Возвращает результат MutableNoCopy с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–308

```
307 Возвращает MutableNoCopy(nullptr)
```

<a id="sym-1889254"></a>

## google::protobuf::internal::InlinedStringField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 315 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::InternalSwap(InlinedStringField * lhs,bool lhs_arena_dtor_registered,MessageLite * lhs_msg,InlinedStringField * rhs,bool rhs_arena_dtor_registered,MessageLite * rhs_msg,Arena * arena)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889281)

Комментарий исходника

```
Arena-safety semantics: this is guarded by the logic in
Swap()/UnsafeArenaSwap() at the message level, so this method is
'unsafe' if called directly.
```

<a id="sym-1889255"></a>

## google::protobuf::internal::InlinedStringField::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 322 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::Destroy(const std::string * default_value,Arena * arena)
```

AST · строки 322–327

```
324 Если (arena == nullptr)
325   Вызывает DestroyNoArena(default_value)
```

<a id="sym-1889256"></a>

## google::protobuf::internal::InlinedStringField::DestroyNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 328 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::DestroyNoArena(const std::string * default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 325](symbols-1890.md#sym-1889255)

<a id="sym-1889257"></a>

## google::protobuf::internal::InlinedStringField::ClearToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 333 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::ClearToEmpty()
```

Передаёт управление ClearNonDefaultToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 333–333

```
333 Вызывает ClearNonDefaultToEmpty()
```

<a id="sym-1889258"></a>

## google::protobuf::internal::InlinedStringField::ClearNonDefaultToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 334 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::ClearNonDefaultToEmpty()
```

AST · строки 334–336

```
335 Вызывает get_mutable()->clear()
```

<a id="sym-1889259"></a>

## google::protobuf::internal::InlinedStringField::ClearToDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 341 · prototype

```
void google::protobuf::internal::InlinedStringField::ClearToDefault(const LazyString & default_value,Arena * arena,bool donated)
```

Комментарий исходника

```
Clears content, but keeps allocated std::string if arena != nullptr, to
avoid the overhead of heap operations. After this returns, the content (as
seen by the user) will always be equal to |default_value|.
```

<a id="sym-1889260"></a>

## google::protobuf::internal::InlinedStringField::UnsafeMutablePointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 345 · prototype

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::UnsafeMutablePointer()
```

Комментарий исходника

```
Generated code / reflection only! Returns a mutable pointer to the string.
```

<a id="sym-1889261"></a>

## google::protobuf::internal::InlinedStringField::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 349 · function

```
bool google::protobuf::internal::InlinedStringField::IsDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 349–349

```
349 Возвращает false
```

<a id="sym-1889262"></a>

## google::protobuf::internal::InlinedStringField::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 350 · function

```
bool google::protobuf::internal::InlinedStringField::IsDefault(const std::string *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–350

```
350 Возвращает false
```

<a id="sym-1889263"></a>

## google::protobuf::internal::InlinedStringField::Destruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 356 · function

```
void google::protobuf::internal::InlinedStringField::Destruct()
```

AST · строки 356–356

```
356 Вызывает get_mutable()->~basic_string()
```

<a id="sym-1889264"></a>

## google::protobuf::internal::InlinedStringField::get_mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 358 · prototype

```
PROTOBUF_NDEBUG_INLINE std::string * google::protobuf::internal::InlinedStringField::get_mutable()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 335](symbols-1890.md#sym-1889258) · [строка 356](symbols-1890.md#sym-1889263) · [строка 418](symbols-1890.md#sym-1889277) · [строка 432](symbols-1890.md#sym-1889279)

<a id="sym-1889265"></a>

## google::protobuf::internal::InlinedStringField::get_const

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 359 · prototype

```
PROTOBUF_NDEBUG_INLINE const std::string * google::protobuf::internal::InlinedStringField::get_const() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889266"></a>

## google::protobuf::internal::InlinedStringField::MutableSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 366 · prototype

```
std::string * google::protobuf::internal::InlinedStringField::MutableSlow(::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889267"></a>

## google::protobuf::internal::InlinedStringField::get_mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 377 · function

```
std::string * google::protobuf::internal::InlinedStringField::get_mutable()
```

Применяет унарный оператор & к str_ и возвращает результат.

AST · строки 377–377

```
377 Возвращает &str_
```

<a id="sym-1889268"></a>

## google::protobuf::internal::InlinedStringField::get_const

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 379 · function

```
const std::string * google::protobuf::internal::InlinedStringField::get_const() const
```

Применяет унарный оператор & к str_ и возвращает результат.

AST · строки 379–381

```
380 Возвращает &str_
```

<a id="sym-1889269"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 383 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(const std::string & default_value)
```

AST · строки 383–386

```
385 Операция — new (get_mutable()) std::string(default_value)
```

<a id="sym-1889270"></a>

## google::protobuf::internal::InitDonatingStates

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 390 · function

```
uint32_t google::protobuf::internal::InitDonatingStates()
```

AST · строки 390–390

```
390 Возвращает ~0u
```

<a id="sym-1889271"></a>

## google::protobuf::internal::InternalRegisterArenaDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 391 · function

```
void google::protobuf::internal::InternalRegisterArenaDtor(Arena *,void *,void (*)(void *))
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-1889272"></a>

## google::protobuf::internal::InitDonatingStates

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 393 · function

```
uint32_t google::protobuf::internal::InitDonatingStates()
```

AST · строки 393–393

```
393 Возвращает 0u
```

<a id="sym-1889273"></a>

## google::protobuf::internal::InternalRegisterArenaDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 394 · function

```
void google::protobuf::internal::InternalRegisterArenaDtor(Arena * arena,void * object,void (* destruct)(void *))
```

AST · строки 394–399

```
396 Если (arena != nullptr)
397   Вызывает arena->OwnCustomDestructor(object, destruct)
```

<a id="sym-1889274"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 402 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena *)
```

AST · строки 402–402

```
402 Инициализирует — : str_()
402 Пустое тело функции.
```

<a id="sym-1889275"></a>

## google::protobuf::internal::InlinedStringField::InlinedStringField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 404 · function

```
google::protobuf::internal::InlinedStringField::InlinedStringField(Arena * arena,const InlinedStringField & rhs)
```

AST · строки 404–408

```
406 Объявляет — const std::string& src = *rhs.get_const();
407 Операция — ::new (static_cast<void*>(&str_)) std::string(src)
```

<a id="sym-1889276"></a>

## google::protobuf::internal::InlinedStringField::GetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 410 · function

```
const std::string & google::protobuf::internal::InlinedStringField::GetNoArena() const
```

Границы Ctags · строки 410–412

```
411 Возвращает *get_const()
```

<a id="sym-1889277"></a>

## google::protobuf::internal::InlinedStringField::SetAllocatedNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 414 · function

```
void google::protobuf::internal::InlinedStringField::SetAllocatedNoArena(const std::string *,std::string * value)
```

AST · строки 414–423

```
416 Если (value == nullptr)
418   Вызывает get_mutable()->clear()
419 Иначе
420   Вызывает get_mutable()->assign(std::move(*value))
421   Операция — delete value
```

<a id="sym-1889278"></a>

## google::protobuf::internal::InlinedStringField::DestroyNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 425 · function

```
void google::protobuf::internal::InlinedStringField::DestroyNoArena(const std::string *)
```

AST · строки 425–429

```
428 Вызывает this->~InlinedStringField()
```

<a id="sym-1889279"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 431 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(absl::string_view value)
```

AST · строки 431–433

```
432 Вызывает get_mutable()->assign(value.data(), value.length())
```

<a id="sym-1889280"></a>

## google::protobuf::internal::InlinedStringField::SetNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 435 · function

```
void google::protobuf::internal::InlinedStringField::SetNoArena(std::string && value)
```

AST · строки 435–437

```
436 Вызывает get_mutable()->assign(std::move(value))
```

<a id="sym-1889281"></a>

## google::protobuf::internal::InlinedStringField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 439 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InlinedStringField::InternalSwap(InlinedStringField * lhs,bool lhs_arena_dtor_registered,MessageLite * lhs_msg,InlinedStringField * rhs,bool rhs_arena_dtor_registered,MessageLite * rhs_msg,Arena * arena)
```

AST · строки 439–459

```
444 Ветка препроцессора — #ifdef GOOGLE_PROTOBUF_INTERNAL_DONATE_STEAL_INLINE
445   Вызывает lhs->get_mutable()->swap(*rhs->get_mutable())
446   Если (!lhs_arena_dtor_registered && rhs_arena_dtor_registered)
447     Вызывает lhs_msg->OnDemandRegisterArenaDtor(arena)
448   Иначе
448     Если (lhs_arena_dtor_registered && !rhs_arena_dtor_registered)
449       Вызывает rhs_msg->OnDemandRegisterArenaDtor(arena)
451   Ветка препроцессора — #else
452     Операция — (void)arena
453     Операция — (void)lhs_arena_dtor_registered
454     Операция — (void)rhs_arena_dtor_registered
455     Операция — (void)lhs_msg
456     Операция — (void)rhs_msg
457     Вызывает lhs->get_mutable()->swap(*rhs->get_mutable())
```

<a id="sym-1889282"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 461 · function

```
void google::protobuf::internal::InlinedStringField::Set(absl::string_view value,Arena * arena,bool donated,uint32_t *,uint32_t,MessageLite *)
```

AST · строки 461–467

```
464 Операция — (void)arena
465 Операция — (void)donated
466 Вызывает SetNoArena(value)
```

<a id="sym-1889283"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 469 · function

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 469–473

```
472 Вызывает Set(absl::string_view(str), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889284"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 475 · function

```
void google::protobuf::internal::InlinedStringField::Set(const char * str,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами absl::string_view{str, size}, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 475–480

```
479 Вызывает Set(absl::string_view{str, size}, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889285"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 482 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(absl::string_view value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами value, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 482–487

```
486 Вызывает Set(value, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889286"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 489 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::string && value,Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 489–494

```
493 Вызывает Set(std::move(value), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889287"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 496 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const char * str,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

Передаёт управление Set с аргументами str, arena, donated, donating_states, mask, msg. Сам вызов записан как отдельная инструкция.

AST · строки 496–501

```
500 Вызывает Set(str, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889288"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 503 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(const void * p,size_t size,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 503–509

```
507 Вызывает Set(static_cast<const char*>(p), size, arena, donated, donating_states, mask, msg)
```

<a id="sym-1889289"></a>

## google::protobuf::internal::InlinedStringField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 512 · function

```
void google::protobuf::internal::InlinedStringField::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 512–517

```
516 Вызывает Set(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889290"></a>

## google::protobuf::internal::InlinedStringField::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 520 · function

```
void google::protobuf::internal::InlinedStringField::SetBytes(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena,bool donated,uint32_t * donating_states,uint32_t mask,MessageLite * msg)
```

AST · строки 520–525

```
524 Вызывает Set(const_string_ref.get(), arena, donated, donating_states, mask, msg)
```

<a id="sym-1889291"></a>

## google::protobuf::internal::InlinedStringField::UnsafeMutablePointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 527 · function

```
std::string * google::protobuf::internal::InlinedStringField::UnsafeMutablePointer()
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–529

```
528 Возвращает get_mutable()
```

<a id="sym-1889292"></a>

## google::protobuf::internal::InlinedStringField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 531 · function

```
std::string * google::protobuf::internal::InlinedStringField::Mutable(std::nullptr_t)
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–533

```
532 Возвращает get_mutable()
```

<a id="sym-1889293"></a>

## google::protobuf::internal::InlinedStringField::MutableNoCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/inlined_string_field.h, строка 535 · function

```
std::string * google::protobuf::internal::InlinedStringField::MutableNoCopy(std::nullptr_t)
```

Возвращает результат get_mutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–537

```
536 Возвращает get_mutable()
```

<a id="sym-1889294"></a>

## google::protobuf::internal::InternalVisibility::InternalVisibility

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/internal_visibility.h, строка 28 · prototype

```
google::protobuf::internal::InternalVisibility::InternalVisibility()
```

Комментарий исходника

```
Note: we don't use `InternalVisibility() = default` here, but default the
ctor outside of the class to force a private ctor instance.
```

<a id="sym-1889295"></a>

## google::protobuf::internal::InternalVisibility::InternalVisibility

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/internal_visibility.h, строка 38 · prototype

```
google::protobuf::internal::InternalVisibility::InternalVisibility()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889296"></a>

## google::protobuf::internal::MapTestForceDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 126 · prototype

```
void google::protobuf::internal::MapTestForceDeterministic()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889297"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 152 · prototype

```
google::protobuf::io::CodedInputStream::CodedInputStream(ZeroCopyInputStream * input)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889501)

Комментарий исходника

```
Create a CodedInputStream that reads from the given ZeroCopyInputStream.
```

<a id="sym-1889298"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 157 · prototype

```
google::protobuf::io::CodedInputStream::CodedInputStream(const uint8_t * buffer,int size)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889502)

Комментарий исходника

```
Create a CodedInputStream that reads from the given flat array.  This is
faster than using an ArrayInputStream.  PushLimit(size) is implied by
this constructor.
```

<a id="sym-1889299"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 158 · prototype

```
google::protobuf::io::CodedInputStream::CodedInputStream(const CodedInputStream &)
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889300"></a>

## google::protobuf::io::CodedInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 159 · prototype

```
CodedInputStream & google::protobuf::io::CodedInputStream::operator =(const CodedInputStream &)
```

Явное объявление · строки 159–159

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889301"></a>

## google::protobuf::io::CodedInputStream::~CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 166 · prototype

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

<a id="sym-1889302"></a>

## google::protobuf::io::CodedInputStream::IsFlat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 170 · prototype

```
bool google::protobuf::io::CodedInputStream::IsFlat() const
```

[Разбор связанной реализации](symbols-1890.md#sym-1889503)

Комментарий исходника

```
Return true if this CodedInputStream reads from a flat array instead of
a ZeroCopyInputStream.
```

<a id="sym-1889303"></a>

## google::protobuf::io::CodedInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 174 · prototype

```
bool google::protobuf::io::CodedInputStream::Skip(int count)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889504)

Комментарий исходника

```
Skips a number of bytes.  Returns false if an underlying read error
occurs.
```

<a id="sym-1889304"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 183 · prototype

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

<a id="sym-1889305"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 188 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline(const void ** data,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889306"></a>

## google::protobuf::io::CodedInputStream::ReadRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 191 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadRaw(void * buffer,int size)
```

Комментарий исходника

```
Read raw bytes, copying them into the given buffer.
```

<a id="sym-1889307"></a>

## google::protobuf::io::CodedInputStream::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 194 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadString(std::string * buffer,int size)
```

Комментарий исходника

```
Like ReadRaw, but reads into a string.
```

<a id="sym-1889308"></a>

## google::protobuf::io::CodedInputStream::ReadCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 197 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadCord(absl::Cord * output,int size)
```

Комментарий исходника

```
Like ReadString(), but reads to a Cord.
```

<a id="sym-1889309"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 201 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian16(uint16_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889480)

Комментарий исходника

```
Read a 16-bit little-endian integer.
```

<a id="sym-1889310"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 203 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32(uint32_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889481)

Комментарий исходника

```
Read a 32-bit little-endian integer.
```

<a id="sym-1889311"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 205 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64(uint64_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889482)

Комментарий исходника

```
Read a 64-bit little-endian integer.
```

<a id="sym-1889312"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian16FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 210 · prototype

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian16FromArray(const uint8_t * buffer,uint16_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889477)

Комментарий исходника

```
These methods read from an externally provided buffer. The caller is
responsible for ensuring that the buffer has sufficient space.
Read a 16-bit little-endian integer.
```

<a id="sym-1889313"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 213 · prototype

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray(const uint8_t * buffer,uint32_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889478)

Комментарий исходника

```
Read a 32-bit little-endian integer.
```

<a id="sym-1889314"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 216 · prototype

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray(const uint8_t * buffer,uint64_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889479)

Комментарий исходника

```
Read a 64-bit little-endian integer.
```

<a id="sym-1889315"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 222 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint32(uint32_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889474)

Комментарий исходника

```
Read an unsigned integer with Varint encoding, truncating to 32 bits.
Reading a 32-bit value is equivalent to reading a 64-bit one and casting
it to uint32_t, but may be more efficient.
```

<a id="sym-1889316"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 224 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint64(uint64_t * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889475)

Комментарий исходника

```
Read an unsigned integer with Varint encoding.
```

<a id="sym-1889317"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 235 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt(int * value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889476)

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

<a id="sym-1889318"></a>

## google::protobuf::io::CodedInputStream::ReadTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 245 · function

```
PROTOBUF_ALWAYS_INLINE uint32_t google::protobuf::io::CodedInputStream::ReadTag()
```

AST · строки 245–247

```
246 Возвращает last_tag_ = ReadTagNoLastTag()
```

<a id="sym-1889319"></a>

## google::protobuf::io::CodedInputStream::ReadTagNoLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 249 · prototype

```
PROTOBUF_ALWAYS_INLINE uint32_t google::protobuf::io::CodedInputStream::ReadTagNoLastTag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889320"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoff

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 260 · function

```
PROTOBUF_ALWAYS_INLINE std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoff(uint32_t cutoff)
```

AST · строки 260–264

```
261 Объявляет — std::pair<uint32_t, bool> result = ReadTagWithCutoffNoLastTag(cutoff);
262 Записывает в last_tag_ значение result.first
263 Возвращает result
```

<a id="sym-1889321"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 267 · prototype

```
PROTOBUF_ALWAYS_INLINE std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag(uint32_t cutoff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889322"></a>

## google::protobuf::io::CodedInputStream::ExpectTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 276 · prototype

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

<a id="sym-1889323"></a>

## google::protobuf::io::CodedInputStream::ExpectTagFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 286 · prototype

```
PROTOBUF_ALWAYS_INLINE const uint8_t * google::protobuf::io::CodedInputStream::ExpectTagFromArray(const uint8_t * buffer,uint32_t expected)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889324"></a>

## google::protobuf::io::CodedInputStream::ExpectAtEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 293 · prototype

```
bool google::protobuf::io::CodedInputStream::ExpectAtEnd()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889490)

Комментарий исходника

```
Usually returns true if no more bytes can be read.  Always returns false
if more bytes can be read.  If ExpectAtEnd() returns true, a subsequent
call to LastTagWas() will act as if ReadTag() had been called and returned
zero, and ConsumedEntireMessage() will return true.
```

<a id="sym-1889325"></a>

## google::protobuf::io::CodedInputStream::LastTagWas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 306 · prototype

```
bool google::protobuf::io::CodedInputStream::LastTagWas(uint32_t expected)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889485)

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

<a id="sym-1889326"></a>

## google::protobuf::io::CodedInputStream::SetLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 307 · function

```
void google::protobuf::io::CodedInputStream::SetLastTag(uint32_t tag)
```

Выполняет присваивание last_tag_ из tag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–307

```
307 Записывает в last_tag_ значение tag
```

<a id="sym-1889327"></a>

## google::protobuf::io::CodedInputStream::ConsumedEntireMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 315 · prototype

```
bool google::protobuf::io::CodedInputStream::ConsumedEntireMessage()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889486)

Комментарий исходника

```
When parsing message (but NOT a group), this method must be called
immediately after MergeFromCodedStream() returns (if it returns true)
to further verify that the message ended in a legitimate way.  For
example, this verifies that parsing did not end on an end-group tag.
It also checks for some cases where, due to optimizations,
MergeFromCodedStream() can incorrectly return true.
```

<a id="sym-1889328"></a>

## google::protobuf::io::CodedInputStream::SetConsumed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 316 · function

```
void google::protobuf::io::CodedInputStream::SetConsumed()
```

Выполняет присваивание legitimate_message_end_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–316

```
316 Записывает в legitimate_message_end_ значение true
```

<a id="sym-1889329"></a>

## google::protobuf::io::CodedInputStream::PushLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 341 · prototype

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

<a id="sym-1889330"></a>

## google::protobuf::io::CodedInputStream::PopLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 345 · prototype

```
void google::protobuf::io::CodedInputStream::PopLimit(Limit limit)
```

Комментарий исходника

```
Pops the last limit pushed by PushLimit().  The input must be the value
returned by that call to PushLimit().
```

<a id="sym-1889331"></a>

## google::protobuf::io::CodedInputStream::BytesUntilLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 349 · prototype

```
int google::protobuf::io::CodedInputStream::BytesUntilLimit() const
```

Комментарий исходника

```
Returns the number of bytes left until the nearest limit on the
stack is hit, or -1 if no limits are in place.
```

<a id="sym-1889332"></a>

## google::protobuf::io::CodedInputStream::CurrentPosition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 352 · prototype

```
int google::protobuf::io::CodedInputStream::CurrentPosition() const
```

[Разбор связанной реализации](symbols-1890.md#sym-1889491)

Комментарий исходника

```
Returns current position relative to the beginning of the input stream.
```

<a id="sym-1889333"></a>

## google::protobuf::io::CodedInputStream::SetTotalBytesLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 371 · prototype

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

<a id="sym-1889334"></a>

## google::protobuf::io::CodedInputStream::BytesUntilTotalBytesLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 375 · prototype

```
int google::protobuf::io::CodedInputStream::BytesUntilTotalBytesLimit() const
```

Комментарий исходника

```
The Total Bytes Limit minus the Current Position, or -1 if the total bytes
limit is INT_MAX.
```

<a id="sym-1889335"></a>

## google::protobuf::io::CodedInputStream::SetRecursionLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 384 · prototype

```
void google::protobuf::io::CodedInputStream::SetRecursionLimit(int limit)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889493)

Комментарий исходника

```
Sets the maximum recursion depth.  The default is 100.
```

<a id="sym-1889336"></a>

## google::protobuf::io::CodedInputStream::RecursionBudget

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 385 · function

```
int google::protobuf::io::CodedInputStream::RecursionBudget()
```

AST · строки 385–385

```
385 Возвращает recursion_budget_
```

<a id="sym-1889337"></a>

## google::protobuf::io::CodedInputStream::GetDefaultRecursionLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 387 · function

```
int google::protobuf::io::CodedInputStream::GetDefaultRecursionLimit()
```

AST · строки 387–387

```
387 Возвращает default_recursion_limit_
```

<a id="sym-1889338"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 391 · prototype

```
bool google::protobuf::io::CodedInputStream::IncrementRecursionDepth()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889494)

Комментарий исходника

```
Increments the current recursion depth.  Returns true if the depth is
under the limit, false if it has gone over.
```

<a id="sym-1889339"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 394 · prototype

```
void google::protobuf::io::CodedInputStream::DecrementRecursionDepth()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889495)

Комментарий исходника

```
Decrements the recursion depth if possible.
```

<a id="sym-1889340"></a>

## google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 399 · prototype

```
void google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889496)

Комментарий исходника

```
Decrements the recursion depth blindly.  This is faster than
DecrementRecursionDepth().  It should be used only if all previous
increments to recursion depth were successful.
```

<a id="sym-1889341"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepthAndPushLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 406 · prototype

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

<a id="sym-1889342"></a>

## google::protobuf::io::CodedInputStream::ReadLengthAndPushLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 410 · prototype

```
Limit google::protobuf::io::CodedInputStream::ReadLengthAndPushLimit()
```

Комментарий исходника

```
Shorthand for PushLimit(ReadVarint32(&length) ? length : 0).
```

<a id="sym-1889343"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepthAndPopLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 419 · prototype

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

<a id="sym-1889344"></a>

## google::protobuf::io::CodedInputStream::CheckEntireMessageConsumedAndPopLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 426 · prototype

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

<a id="sym-1889345"></a>

## google::protobuf::io::CodedInputStream::SetExtensionRegistry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 496 · prototype

```
void google::protobuf::io::CodedInputStream::SetExtensionRegistry(const DescriptorPool * pool,MessageFactory * factory)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889497)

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

<a id="sym-1889346"></a>

## google::protobuf::io::CodedInputStream::GetExtensionPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 501 · prototype

```
const DescriptorPool * google::protobuf::io::CodedInputStream::GetExtensionPool()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889498)

Комментарий исходника

```
Get the DescriptorPool set via SetExtensionRegistry(), or NULL if no pool
has been provided.
```

<a id="sym-1889347"></a>

## google::protobuf::io::CodedInputStream::GetExtensionFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 505 · prototype

```
MessageFactory * google::protobuf::io::CodedInputStream::GetExtensionFactory()
```

[Разбор связанной реализации](symbols-1890.md#sym-1889499)

Комментарий исходника

```
Get the MessageFactory set via SetExtensionRegistry(), or NULL if no
factory has been provided.
```

<a id="sym-1889348"></a>

## google::protobuf::io::CodedInputStream::SkipFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 562 · prototype

```
bool google::protobuf::io::CodedInputStream::SkipFallback(int count,int original_buffer_size)
```

Комментарий исходника

```
Fallback when Skip() goes past the end of the current buffer.
```

<a id="sym-1889349"></a>

## google::protobuf::io::CodedInputStream::Advance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 565 · prototype

```
void google::protobuf::io::CodedInputStream::Advance(int amount)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889492)

Комментарий исходника

```
Advance the buffer by a given number of bytes.
```

<a id="sym-1889350"></a>

## google::protobuf::io::CodedInputStream::BackUpInputToCurrentPosition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 568 · prototype

```
void google::protobuf::io::CodedInputStream::BackUpInputToCurrentPosition()
```

Комментарий исходника

```
Back up input_ to the current buffer position.
```

<a id="sym-1889351"></a>

## google::protobuf::io::CodedInputStream::RecomputeBufferLimits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 572 · prototype

```
void google::protobuf::io::CodedInputStream::RecomputeBufferLimits()
```

Комментарий исходника

```
Recomputes the value of buffer_size_after_limit_.  Must be called after
current_limit_ or total_bytes_limit_ changes.
```

<a id="sym-1889352"></a>

## google::protobuf::io::CodedInputStream::PrintTotalBytesLimitError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 575 · prototype

```
void google::protobuf::io::CodedInputStream::PrintTotalBytesLimitError()
```

Комментарий исходника

```
Writes an error message saying that we hit total_bytes_limit_.
```

<a id="sym-1889353"></a>

## google::protobuf::io::CodedInputStream::Refresh

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 579 · prototype

```
bool google::protobuf::io::CodedInputStream::Refresh()
```

Комментарий исходника

```
Called when the buffer runs out to request more data.  Implies an
Advance(BufferSize()).
```

<a id="sym-1889354"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32Fallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 592 · prototype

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

<a id="sym-1889355"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 593 · prototype

```
int google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntFallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889356"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64Fallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 594 · prototype

```
std::pair<uint64_t,bool> google::protobuf::io::CodedInputStream::ReadVarint64Fallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889357"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32Slow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 595 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint32Slow(uint32_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889358"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64Slow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 596 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadVarint64Slow(uint64_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889359"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 597 · prototype

```
int google::protobuf::io::CodedInputStream::ReadVarintSizeAsIntSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889360"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian16Fallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 598 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian16Fallback(uint16_t * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1361](symbols-1890.md#sym-1889480)

<a id="sym-1889361"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32Fallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 599 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32Fallback(uint32_t * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1372](symbols-1890.md#sym-1889481)

<a id="sym-1889362"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64Fallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 600 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64Fallback(uint64_t * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1386](symbols-1890.md#sym-1889482)

<a id="sym-1889363"></a>

## google::protobuf::io::CodedInputStream::ReadTagFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 605 · prototype

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagFallback(uint32_t first_byte_or_zero)
```

Комментарий исходника

```
Fallback/slow methods for reading tags. These do not update last_tag_,
but will set legitimate_message_end_ if we are at the end of the input
stream.
```

<a id="sym-1889364"></a>

## google::protobuf::io::CodedInputStream::ReadTagSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 606 · prototype

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889365"></a>

## google::protobuf::io::CodedInputStream::ReadStringFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 607 · prototype

```
bool google::protobuf::io::CodedInputStream::ReadStringFallback(std::string * buffer,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889366"></a>

## google::protobuf::io::CodedInputStream::BufferSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 610 · prototype

```
int google::protobuf::io::CodedInputStream::BufferSize() const
```

[Разбор связанной реализации](symbols-1890.md#sym-1889500)

Комментарий исходника

```
Return the size of the buffer.
```

<a id="sym-1889367"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 631 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(ZeroCopyOutputStream * stream,bool deterministic,uint8_t ** pp)
```

AST · строки 631–637

```
633 Инициализирует — : end_(buffer_), stream_(stream), is_serialization_deterministic_(deterministic)
636 Записывает в *pp значение buffer_
```

<a id="sym-1889368"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 642 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(void * data,int size,bool deterministic)
```

AST · строки 642–646

```
643 Инициализирует — : end_(static_cast<uint8_t*>(data) + size), buffer_end_(nullptr), stream_(nullptr), is_serialization_deterministic_(deterministic)
646 Пустое тело функции.
```

<a id="sym-1889369"></a>

## google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 649 · function

```
google::protobuf::io::EpsCopyOutputStream::EpsCopyOutputStream(void * data,int size,ZeroCopyOutputStream * stream,bool deterministic,uint8_t ** pp)
```

AST · строки 649–653

```
651 Инициализирует — : stream_(stream), is_serialization_deterministic_(deterministic)
652 Записывает в *pp значение SetInitialBuffer(data, size)
```

<a id="sym-1889370"></a>

## google::protobuf::io::EpsCopyOutputStream::Trim

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 657 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Trim(uint8_t * ptr)
```

Комментарий исходника

```
Flush everything that's written into the underlying ZeroCopyOutputStream
and trims the underlying stream to the location of ptr.
```

<a id="sym-1889371"></a>

## google::protobuf::io::EpsCopyOutputStream::EnsureSpace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 662 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::EnsureSpace(uint8_t * ptr)
```

AST · строки 662–667

```
663 Если (ABSL_PREDICT_FALSE(ptr >= end_))
664   Возвращает EnsureSpaceFallback(ptr)
666 Возвращает ptr
```

<a id="sym-1889372"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 669 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRaw(const void * data,int size,uint8_t * ptr)
```

AST · строки 669–675

```
670 Если (ABSL_PREDICT_FALSE(end_ - ptr < size))
671   Возвращает WriteRawFallback(data, size, ptr)
673 Вызывает std::memcpy(ptr, data, static_cast<unsigned int>(size))
674 Возвращает ptr + size
```

<a id="sym-1889373"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 683 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawMaybeAliased(const void * data,int size,uint8_t * ptr)
```

AST · строки 683–689

```
684 Если (aliasing_enabled_)
685   Возвращает WriteAliasedRaw(data, size, ptr)
686 Иначе
687   Возвращает WriteRaw(data, size, ptr)
```

<a id="sym-1889374"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 691 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteCord(const absl::Cord & cord,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889375"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 696 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliased(uint32_t num,absl::string_view s,uint8_t * ptr)
```

AST · строки 696–707

```
698 Объявляет — std::ptrdiff_t size = s.size();
699 Если (ABSL_PREDICT_FALSE(size >= 128 || end_ - ptr + 16 - TagSize(num << 3) - 1 < size))
701   Возвращает WriteStringMaybeAliasedOutline(num, s, ptr)
703 Записывает в ptr значение UnsafeVarint((num << 3) | 2, ptr)
704 Записывает в *ptr++ значение static_cast<uint8_t>(size)
705 Вызывает std::memcpy(ptr, s.data(), size)
706 Возвращает ptr + size
```

<a id="sym-1889376"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteBytesMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 708 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteBytesMaybeAliased(uint32_t num,absl::string_view s,uint8_t * ptr)
```

Возвращает результат WriteStringMaybeAliased с аргументами num, s, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает WriteStringMaybeAliased(num, s, ptr)
```

<a id="sym-1889377"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 714 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteString(uint32_t num,const T & s,uint8_t * ptr)
```

AST · строки 714–725

```
716 Объявляет — std::ptrdiff_t size = s.size();
717 Если (ABSL_PREDICT_FALSE(size >= 128 || end_ - ptr + 16 - TagSize(num << 3) - 1 < size))
719   Возвращает WriteStringOutline(num, s, ptr)
721 Записывает в ptr значение UnsafeVarint((num << 3) | 2, ptr)
722 Записывает в *ptr++ значение static_cast<uint8_t>(size)
723 Вызывает std::memcpy(ptr, s.data(), size)
724 Возвращает ptr + size
```

<a id="sym-1889378"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 727 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteString(uint32_t num,const absl::Cord & s,uint8_t * ptr)
```

AST · строки 727–731

```
728 Записывает в ptr значение EnsureSpace(ptr)
729 Записывает в ptr значение WriteTag(num, 2, ptr)
730 Возвращает WriteCordOutline(s, ptr)
```

<a id="sym-1889379"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 737 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteBytes(uint32_t num,const T & s,uint8_t * ptr)
```

Возвращает результат WriteString с аргументами num, s, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–739

```
738 Возвращает WriteString(num, s, ptr)
```

<a id="sym-1889380"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteInt32Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 742 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-1889381"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteUInt32Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 747 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteUInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает WriteVarintPacked(num, r, size, ptr, Encode32)
```

<a id="sym-1889382"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteSInt32Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 752 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteSInt32Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, ZigZagEncode32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает WriteVarintPacked(num, r, size, ptr, ZigZagEncode32)
```

<a id="sym-1889383"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteInt64Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 757 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-1889384"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteUInt64Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 762 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteUInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–765

```
764 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-1889385"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteSInt64Packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 767 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteSInt64Packed(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, ZigZagEncode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает WriteVarintPacked(num, r, size, ptr, ZigZagEncode64)
```

<a id="sym-1889386"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteEnumPacked

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 772 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteEnumPacked(int num,const T & r,int size,uint8_t * ptr)
```

Возвращает результат WriteVarintPacked с аргументами num, r, size, ptr, Encode64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает WriteVarintPacked(num, r, size, ptr, Encode64)
```

<a id="sym-1889387"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteFixedPacked

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 778 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteFixedPacked(int num,const T & r,uint8_t * ptr)
```

AST · строки 778–786

```
780 Записывает в ptr значение EnsureSpace(ptr)
781 Объявляет — constexpr auto element_size = sizeof(typename T::value_type);
782 Объявляет — auto size = r.size() * element_size;
783 Записывает в ptr значение WriteLengthDelim(num, size, ptr)
784 Возвращает WriteRawLittleEndian<element_size>(r.data(), static_cast<int>(size), ptr)
```

<a id="sym-1889388"></a>

## google::protobuf::io::EpsCopyOutputStream::HadError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 790 · function

```
bool google::protobuf::io::EpsCopyOutputStream::HadError() const
```

AST · строки 790–790

```
790 Возвращает had_error_
```

<a id="sym-1889389"></a>

## google::protobuf::io::EpsCopyOutputStream::EnableAliasing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 801 · prototype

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

<a id="sym-1889390"></a>

## google::protobuf::io::EpsCopyOutputStream::SetSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 804 · function

```
void google::protobuf::io::EpsCopyOutputStream::SetSerializationDeterministic(bool value)
```

Выполняет присваивание is_serialization_deterministic_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 804–806

```
805 Записывает в is_serialization_deterministic_ значение value
```

<a id="sym-1889391"></a>

## google::protobuf::io::EpsCopyOutputStream::IsSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 809 · function

```
bool google::protobuf::io::EpsCopyOutputStream::IsSerializationDeterministic() const
```

AST · строки 809–811

```
810 Возвращает is_serialization_deterministic_
```

<a id="sym-1889392"></a>

## google::protobuf::io::EpsCopyOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 815 · prototype

```
int64_t google::protobuf::io::EpsCopyOutputStream::ByteCount(uint8_t * ptr) const
```

Комментарий исходника

```
The number of bytes written to the stream at position ptr, relative to the
stream's overall position.
```

<a id="sym-1889393"></a>

## google::protobuf::io::EpsCopyOutputStream::EnsureSpaceFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 828 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::EnsureSpaceFallback(uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 664](symbols-1890.md#sym-1889371)

<a id="sym-1889394"></a>

## google::protobuf::io::EpsCopyOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 829 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889395"></a>

## google::protobuf::io::EpsCopyOutputStream::Flush

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 830 · prototype

```
int google::protobuf::io::EpsCopyOutputStream::Flush(uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889396"></a>

## google::protobuf::io::EpsCopyOutputStream::GetSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 831 · function

```
std::ptrdiff_t google::protobuf::io::EpsCopyOutputStream::GetSize(uint8_t * ptr) const
```

AST · строки 831–834

```
832 Вызывает ABSL_DCHECK(ptr <= end_ + kSlopBytes)
833 Возвращает end_ + kSlopBytes - ptr
```

<a id="sym-1889397"></a>

## google::protobuf::io::EpsCopyOutputStream::Error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 836 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::Error()
```

AST · строки 836–841

```
837 Записывает в had_error_ значение true
839 Записывает в end_ значение buffer_ + kSlopBytes
840 Возвращает buffer_
```

<a id="sym-1889398"></a>

## google::protobuf::io::EpsCopyOutputStream::TagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 843 · function

```
int google::protobuf::io::EpsCopyOutputStream::TagSize(uint32_t tag)
```

AST · строки 843–849

```
844 Возвращает (tag < (1 << 7)) ? 1 : (tag < (1 << 14)) ? 2 : (tag < (1 << 21)) ? 3 : (tag < (1 << 28)) ? 4 : 5
```

<a id="sym-1889399"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 851 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteTag(uint32_t num,uint32_t wt,uint8_t * ptr)
```

AST · строки 851–855

```
853 Вызывает ABSL_DCHECK(ptr < end_)
854 Возвращает UnsafeVarint((num << 3) | wt, ptr)
```

<a id="sym-1889400"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteLengthDelim

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 857 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteLengthDelim(int num,uint32_t size,uint8_t * ptr)
```

AST · строки 857–861

```
859 Записывает в ptr значение WriteTag(num, 2, ptr)
860 Возвращает UnsafeWriteSize(size, ptr)
```

<a id="sym-1889401"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 863 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawFallback(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 671](symbols-1890.md#sym-1889372)

<a id="sym-1889402"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteAliasedRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 865 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteAliasedRaw(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 685](symbols-1890.md#sym-1889373)

<a id="sym-1889403"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliasedOutline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 867 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringMaybeAliasedOutline(uint32_t num,absl::string_view s,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 701](symbols-1890.md#sym-1889375)

<a id="sym-1889404"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteStringOutline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 869 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteStringOutline(uint32_t num,absl::string_view s,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 719](symbols-1890.md#sym-1889377)

<a id="sym-1889405"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteCordOutline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 870 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteCordOutline(const absl::Cord & c,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 730](symbols-1890.md#sym-1889378)

<a id="sym-1889406"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteVarintPacked

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 873 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteVarintPacked(int num,const T & r,int size,uint8_t * ptr,const E & encode)
```

AST · строки 873–885

```
876 Записывает в ptr значение EnsureSpace(ptr)
877 Записывает в ptr значение WriteLengthDelim(num, size, ptr)
878 Объявляет — auto it = r.data();
879 Объявляет — auto end = it + r.size();
880 Тело цикла — do
881   Записывает в ptr значение EnsureSpace(ptr)
882   Записывает в ptr значение UnsafeVarint(encode(*it++), ptr)
880 Условие продолжения — (it < end)
884 Возвращает ptr
```

<a id="sym-1889407"></a>

## google::protobuf::io::EpsCopyOutputStream::Encode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 887 · function

```
uint32_t google::protobuf::io::EpsCopyOutputStream::Encode32(uint32_t v)
```

AST · строки 887–887

```
887 Возвращает v
```

<a id="sym-1889408"></a>

## google::protobuf::io::EpsCopyOutputStream::Encode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 888 · function

```
uint64_t google::protobuf::io::EpsCopyOutputStream::Encode64(uint64_t v)
```

AST · строки 888–888

```
888 Возвращает v
```

<a id="sym-1889409"></a>

## google::protobuf::io::EpsCopyOutputStream::ZigZagEncode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 889 · function

```
uint32_t google::protobuf::io::EpsCopyOutputStream::ZigZagEncode32(int32_t v)
```

AST · строки 889–891

```
890 Возвращает (static_cast<uint32_t>(v) << 1) ^ static_cast<uint32_t>(v >> 31)
```

<a id="sym-1889410"></a>

## google::protobuf::io::EpsCopyOutputStream::ZigZagEncode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 892 · function

```
uint64_t google::protobuf::io::EpsCopyOutputStream::ZigZagEncode64(int64_t v)
```

AST · строки 892–894

```
893 Возвращает (static_cast<uint64_t>(v) << 1) ^ static_cast<uint64_t>(v >> 63)
```

<a id="sym-1889411"></a>

## google::protobuf::io::EpsCopyOutputStream::UnsafeVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 897 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::UnsafeVarint(T value,uint8_t * ptr)
```

AST · строки 897–907

```
898 Операция — static_assert(std::is_unsigned<T>::value, "Varint serialization must be unsigned");
900 Цикл с условием — while (ABSL_PREDICT_FALSE(value >= 0x80))
901   Записывает в *ptr значение static_cast<uint8_t>(value | 0x80)
902   Обновляет value операцией >>= с 7
903   Операция — ++ptr
905 Записывает в *ptr++ значение static_cast<uint8_t>(value)
906 Возвращает ptr
```

<a id="sym-1889412"></a>

## google::protobuf::io::EpsCopyOutputStream::UnsafeWriteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 909 · function

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::EpsCopyOutputStream::UnsafeWriteSize(uint32_t value,uint8_t * ptr)
```

AST · строки 909–918

```
911 Цикл с условием — while (ABSL_PREDICT_FALSE(value >= 0x80))
912   Записывает в *ptr значение static_cast<uint8_t>(value | 0x80)
913   Обновляет value операцией >>= с 7
914   Операция — ++ptr
916 Записывает в *ptr++ значение static_cast<uint8_t>(value)
917 Возвращает ptr
```

<a id="sym-1889413"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 921 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1890.md#sym-1889421) · [вариант 2](symbols-1890.md#sym-1889422) · [вариант 3](symbols-1890.md#sym-1889423)

<a id="sym-1889414"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 924 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian32(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 974](symbols-1890.md#sym-1889422)

<a id="sym-1889415"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 925 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian64(const void * data,int size,uint8_t * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 985](symbols-1890.md#sym-1889423)

<a id="sym-1889416"></a>

## google::protobuf::io::EpsCopyOutputStream::SetInitialBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 932 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::SetInitialBuffer(void * data,int size)
```

AST · строки 932–943

```
933 Объявляет — auto ptr = static_cast<uint8_t*>(data);
934 Если (size > kSlopBytes)
935   Записывает в end_ значение ptr + size - kSlopBytes
936   Записывает в buffer_end_ значение nullptr
937   Возвращает ptr
938 Иначе
939   Записывает в end_ значение buffer_ + size
940   Записывает в buffer_end_ значение ptr
941   Возвращает buffer_
```

<a id="sym-1889417"></a>

## google::protobuf::io::EpsCopyOutputStream::FlushAndResetBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 948 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::FlushAndResetBuffer(uint8_t *)
```

Комментарий исходника

```
Needed by CodedOutputStream HadError. HadError needs to flush the patch
buffers to ensure there is no error as of yet.
```

<a id="sym-1889418"></a>

## google::protobuf::io::EpsCopyOutputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 953 · prototype

```
bool google::protobuf::io::EpsCopyOutputStream::Skip(int count,uint8_t ** pp)
```

Комментарий исходника

```
The following functions mimic the old CodedOutputStream behavior as close
as possible. They flush the current state to the stream, behave as
the old CodedOutputStream and then return to normal operation.
```

<a id="sym-1889419"></a>

## google::protobuf::io::EpsCopyOutputStream::GetDirectBufferPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 954 · prototype

```
bool google::protobuf::io::EpsCopyOutputStream::GetDirectBufferPointer(void ** data,int * size,uint8_t ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889420"></a>

## google::protobuf::io::EpsCopyOutputStream::GetDirectBufferForNBytesAndAdvance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 955 · prototype

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::GetDirectBufferForNBytesAndAdvance(int size,uint8_t ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889421"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 961 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Возвращает результат WriteRaw с аргументами data, size, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 961–965

```
964 Возвращает WriteRaw(data, size, ptr)
```

<a id="sym-1889422"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 967 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Границы Ctags · строки 967–976

```
970 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
972   Возвращает WriteRaw(data, size, ptr)
973   Ветка препроцессора — #else
974     Возвращает WriteRawLittleEndian32(data, size, ptr)
```

<a id="sym-1889423"></a>

## google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 978 · function

```
uint8_t * google::protobuf::io::EpsCopyOutputStream::WriteRawLittleEndian(const void * data,int size,uint8_t * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_IO_CODED_STREAM_H__
```

Границы Ctags · строки 978–987

```
981 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
983   Возвращает WriteRaw(data, size, ptr)
984   Ветка препроцессора — #else
985     Возвращает WriteRawLittleEndian64(data, size, ptr)
```

<a id="sym-1889424"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1041 · prototype

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889505)

<a id="sym-1889425"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1048 · prototype

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream,bool eager_init)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889506)

<a id="sym-1889426"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1049 · prototype

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(const CodedOutputStream &)
```

Явное объявление · строки 1049–1049

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889427"></a>

## google::protobuf::io::CodedOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1050 · prototype

```
CodedOutputStream & google::protobuf::io::CodedOutputStream::operator =(const CodedOutputStream &)
```

Явное объявление · строки 1050–1050

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889428"></a>

## google::protobuf::io::CodedOutputStream::~CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1054 · prototype

```
google::protobuf::io::CodedOutputStream::~CodedOutputStream()
```

Комментарий исходника

```
Destroy the CodedOutputStream and position the underlying
ZeroCopyOutputStream immediately after the last byte written.
```

<a id="sym-1889429"></a>

## google::protobuf::io::CodedOutputStream::HadError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1059 · function

```
bool google::protobuf::io::CodedOutputStream::HadError()
```

AST · строки 1059–1063

```
1060 Записывает в cur_ значение impl_.FlushAndResetBuffer(cur_)
1061 Вызывает ABSL_DCHECK(cur_)
1062 Возвращает impl_.HadError()
```

<a id="sym-1889430"></a>

## google::protobuf::io::CodedOutputStream::Trim

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1070 · function

```
void google::protobuf::io::CodedOutputStream::Trim()
```

AST · строки 1070–1070

```
1070 Записывает в cur_ значение impl_.Trim(cur_)
```

<a id="sym-1889431"></a>

## google::protobuf::io::CodedOutputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1078 · function

```
bool google::protobuf::io::CodedOutputStream::Skip(int count)
```

Возвращает результат impl_.Skip с аргументами count, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1078

```
1078 Возвращает impl_.Skip(count, &cur_)
```

<a id="sym-1889432"></a>

## google::protobuf::io::CodedOutputStream::GetDirectBufferPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1088 · function

```
bool google::protobuf::io::CodedOutputStream::GetDirectBufferPointer(void ** data,int * size)
```

Возвращает результат impl_.GetDirectBufferPointer с аргументами data, size, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1090

```
1089 Возвращает impl_.GetDirectBufferPointer(data, size, &cur_)
```

<a id="sym-1889433"></a>

## google::protobuf::io::CodedOutputStream::GetDirectBufferForNBytesAndAdvance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1099 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::GetDirectBufferForNBytesAndAdvance(int size)
```

Возвращает результат impl_.GetDirectBufferForNBytesAndAdvance с аргументами size, &cur_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1101

```
1100 Возвращает impl_.GetDirectBufferForNBytesAndAdvance(size, &cur_)
```

<a id="sym-1889434"></a>

## google::protobuf::io::CodedOutputStream::WriteRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1104 · function

```
void google::protobuf::io::CodedOutputStream::WriteRaw(const void * buffer,int size)
```

AST · строки 1104–1106

```
1105 Записывает в cur_ значение impl_.WriteRaw(buffer, size, cur_)
```

<a id="sym-1889435"></a>

## google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1109 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased(const void * data,int size)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889526)

Комментарий исходника

```
Like WriteRaw()  but will try to write aliased data if aliasing is
turned on.
```

<a id="sym-1889436"></a>

## google::protobuf::io::CodedOutputStream::WriteRawToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1115 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteRawToArray(const void * buffer,int size,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889527)

Комментарий исходника

```
Like WriteRaw()  but writing directly to the target array.
This is _not_ inlined, as the compiler often optimizes memcpy into inline
copy loops. Since this gets called by every field with string or bytes
type, inlining may lead to a significant amount of code bloat, with only a
minor performance gain.
```

<a id="sym-1889437"></a>

## google::protobuf::io::CodedOutputStream::WriteString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1119 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteString(absl::string_view str)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889525)

Комментарий исходника

```
Equivalent to WriteRaw(str.data(), str.size()).
```

<a id="sym-1889438"></a>

## google::protobuf::io::CodedOutputStream::WriteStringToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1121 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringToArray(absl::string_view str,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889528)

Комментарий исходника

```
Like WriteString()  but writing directly to the target array.
```

<a id="sym-1889439"></a>

## google::protobuf::io::CodedOutputStream::WriteStringWithSizeToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1123 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringWithSizeToArray(absl::string_view str,uint8_t * target)
```

Комментарий исходника

```
Write the varint-encoded size of str followed by str.
```

<a id="sym-1889440"></a>

## google::protobuf::io::CodedOutputStream::WriteCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1127 · function

```
void google::protobuf::io::CodedOutputStream::WriteCord(const absl::Cord & cord)
```

AST · строки 1127–1127

```
1127 Записывает в cur_ значение impl_.WriteCord(cord, cur_)
```

<a id="sym-1889441"></a>

## google::protobuf::io::CodedOutputStream::WriteCordToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1130 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteCordToArray(const absl::Cord & cord,uint8_t * target)
```

Комментарий исходника

```
Like WriteCord() but writing directly to the target array.
```

<a id="sym-1889442"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1134 · function

```
void google::protobuf::io::CodedOutputStream::WriteLittleEndian16(uint16_t value)
```

AST · строки 1134–1137

```
1135 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1136 Вызывает SetCur(WriteLittleEndian16ToArray(value, Cur()))
```

<a id="sym-1889443"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian16ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1139 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian16ToArray(uint16_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889512)

Комментарий исходника

```
Like WriteLittleEndian16() but writing directly to the target array.
```

<a id="sym-1889444"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1141 · function

```
void google::protobuf::io::CodedOutputStream::WriteLittleEndian32(uint32_t value)
```

AST · строки 1141–1144

```
1142 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1143 Вызывает SetCur(WriteLittleEndian32ToArray(value, Cur()))
```

<a id="sym-1889445"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1146 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray(uint32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889513)

Комментарий исходника

```
Like WriteLittleEndian32() but writing directly to the target array.
```

<a id="sym-1889446"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1148 · function

```
void google::protobuf::io::CodedOutputStream::WriteLittleEndian64(uint64_t value)
```

AST · строки 1148–1151

```
1149 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1150 Вызывает SetCur(WriteLittleEndian64ToArray(value, Cur()))
```

<a id="sym-1889447"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1153 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray(uint64_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889514)

Комментарий исходника

```
Like WriteLittleEndian64() but writing directly to the target array.
```

<a id="sym-1889448"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1158 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint32(uint32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889515)

Комментарий исходника

```
Write an unsigned integer with Varint encoding.  Writing a 32-bit value
is equivalent to casting it to uint64_t and writing it as a 64-bit value,
but may be more efficient.
```

<a id="sym-1889449"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1160 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArray(uint32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889508)

Комментарий исходника

```
Like WriteVarint32()  but writing directly to the target array.
```

<a id="sym-1889450"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1163 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArrayOutOfLine(uint32_t value,uint8_t * target)
```

Возвращает результат WriteVarint32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1165

```
1164 Возвращает WriteVarint32ToArray(value, target)
```

<a id="sym-1889451"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1167 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint64(uint64_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889516)

Комментарий исходника

```
Write an unsigned integer with Varint encoding.
```

<a id="sym-1889452"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1169 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint64ToArray(uint64_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889509)

Комментарий исходника

```
Like WriteVarint64()  but writing directly to the target array.
```

<a id="sym-1889453"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1173 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended(int32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889510)

Комментарий исходника

```
Equivalent to WriteVarint32() except when the value is negative,
in which case it must be sign-extended to a full 10 bytes.
```

<a id="sym-1889454"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1175 · prototype

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray(int32_t value,uint8_t * target)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889511)

Комментарий исходника

```
Like WriteVarint32SignExtended()  but writing directly to the target array.
```

<a id="sym-1889455"></a>

## google::protobuf::io::CodedOutputStream::WriteTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1183 · prototype

```
void google::protobuf::io::CodedOutputStream::WriteTag(uint32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889517)

Комментарий исходника

```
This is identical to WriteVarint32(), but optimized for writing tags.
In particular, if the input is a compile-time constant, this method
compiles down to a couple instructions.
Always inline because otherwise the aforementioned optimization can't work,
but GCC by default doesn't want to inline this.
```

<a id="sym-1889456"></a>

## google::protobuf::io::CodedOutputStream::WriteTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1186 · prototype

```
PROTOBUF_ALWAYS_INLINE uint8_t * google::protobuf::io::CodedOutputStream::WriteTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889457"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1189 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32(uint32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889519)

Комментарий исходника

```
Returns the number of bytes needed to encode the given value as a varint.
```

<a id="sym-1889458"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1191 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64(uint64_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889521)

Комментарий исходника

```
Returns the number of bytes needed to encode the given value as a varint.
```

<a id="sym-1889459"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtended

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1194 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtended(int32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889523)

Комментарий исходника

```
If negative, 10 bytes.  Otherwise, same as VarintSize32().
```

<a id="sym-1889460"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32PlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1197 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32PlusOne(uint32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889520)

Комментарий исходника

```
Same as above, plus one.  The additional one comes at no compute cost.
```

<a id="sym-1889461"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64PlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1198 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64PlusOne(uint64_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889522)

<a id="sym-1889462"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1199 · prototype

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889524)

<a id="sym-1889463"></a>

## google::protobuf::io::CodedOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1212 · function

```
int google::protobuf::io::CodedOutputStream::ByteCount() const
```

AST · строки 1212–1214

```
1213 Возвращает static_cast<int>(impl_.ByteCount(cur_) - start_count_)
```

<a id="sym-1889464"></a>

## google::protobuf::io::CodedOutputStream::EnableAliasing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1225 · function

```
void google::protobuf::io::CodedOutputStream::EnableAliasing(bool enabled)
```

Передаёт управление impl_.EnableAliasing с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 1225–1225

```
1225 Вызывает impl_.EnableAliasing(enabled)
```

<a id="sym-1889465"></a>

## google::protobuf::io::CodedOutputStream::SetSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1248 · function

```
void google::protobuf::io::CodedOutputStream::SetSerializationDeterministic(bool value)
```

Передаёт управление impl_.SetSerializationDeterministic с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1248–1250

```
1249 Вызывает impl_.SetSerializationDeterministic(value)
```

<a id="sym-1889466"></a>

## google::protobuf::io::CodedOutputStream::IsSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1253 · function

```
bool google::protobuf::io::CodedOutputStream::IsSerializationDeterministic() const
```

Возвращает результат impl_.IsSerializationDeterministic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1255

```
1254 Возвращает impl_.IsSerializationDeterministic()
```

<a id="sym-1889467"></a>

## google::protobuf::io::CodedOutputStream::IsDefaultSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1257 · function

```
bool google::protobuf::io::CodedOutputStream::IsDefaultSerializationDeterministic()
```

AST · строки 1257–1260

```
1258 Возвращает default_serialization_deterministic_.load( std::memory_order_relaxed) != 0
```

<a id="sym-1889468"></a>

## google::protobuf::io::CodedOutputStream::Serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1263 · prototype

```
void google::protobuf::io::CodedOutputStream::Serialize(const Func & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889469"></a>

## google::protobuf::io::CodedOutputStream::Cur

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1265 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::Cur() const
```

AST · строки 1265–1265

```
1265 Возвращает cur_
```

<a id="sym-1889470"></a>

## google::protobuf::io::CodedOutputStream::SetCur

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1266 · function

```
void google::protobuf::io::CodedOutputStream::SetCur(uint8_t * ptr)
```

Выполняет присваивание cur_ из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1266–1266

```
1266 Записывает в cur_ значение ptr
```

<a id="sym-1889471"></a>

## google::protobuf::io::CodedOutputStream::EpsCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1267 · function

```
EpsCopyOutputStream * google::protobuf::io::CodedOutputStream::EpsCopy()
```

Применяет унарный оператор & к impl_ и возвращает результат.

AST · строки 1267–1267

```
1267 Возвращает &impl_
```

<a id="sym-1889472"></a>

## google::protobuf::io::CodedOutputStream::InitEagerly

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1271 · prototype

```
void google::protobuf::io::CodedOutputStream::InitEagerly(Stream * stream)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889507)

<a id="sym-1889473"></a>

## google::protobuf::io::CodedOutputStream::SetDefaultSerializationDeterministic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1286 · function

```
void google::protobuf::io::CodedOutputStream::SetDefaultSerializationDeterministic()
```

Передаёт управление default_serialization_deterministic_.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1286–1288

```
1287 Вызывает default_serialization_deterministic_.store(true, std::memory_order_relaxed)
```

<a id="sym-1889474"></a>

## google::protobuf::io::CodedInputStream::ReadVarint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1295 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarint32(uint32_t * value)
```

AST · строки 1295–1308

```
1296 Объявляет — uint32_t v = 0;
1297 Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_))
1298   Записывает в v значение *buffer_
1299   Если (v < 0x80)
1300     Записывает в *value значение v
1301     Вызывает Advance(1)
1302     Возвращает true
1305 Объявляет — int64_t result = ReadVarint32Fallback(v);
1306 Записывает в *value значение static_cast<uint32_t>(result)
1307 Возвращает result >= 0
```

<a id="sym-1889475"></a>

## google::protobuf::io::CodedInputStream::ReadVarint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1310 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarint64(uint64_t * value)
```

AST · строки 1310–1319

```
1311 Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_) && *buffer_ < 0x80)
1312   Записывает в *value значение *buffer_
1313   Вызывает Advance(1)
1314   Возвращает true
1316 Объявляет — std::pair<uint64_t, bool> p = ReadVarint64Fallback();
1317 Записывает в *value значение p.first
1318 Возвращает p.second
```

<a id="sym-1889476"></a>

## google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1321 · function

```
bool google::protobuf::io::CodedInputStream::ReadVarintSizeAsInt(int * value)
```

AST · строки 1321–1332

```
1322 Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_))
1323   Объявляет — int v = *buffer_;
1324   Если (v < 0x80)
1325     Записывает в *value значение v
1326     Вызывает Advance(1)
1327     Возвращает true
1330 Записывает в *value значение ReadVarintSizeAsIntFallback()
1331 Возвращает *value >= 0
```

<a id="sym-1889477"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian16FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1335 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian16FromArray(const uint8_t * buffer,uint16_t * value)
```

AST · строки 1335–1340

```
1337 Вызывает memcpy(value, buffer, sizeof(*value))
1338 Записывает в *value значение google::protobuf::internal::little_endian::ToHost(*value)
1339 Возвращает buffer + sizeof(*value)
```

<a id="sym-1889478"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1342 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian32FromArray(const uint8_t * buffer,uint32_t * value)
```

AST · строки 1342–1347

```
1344 Вызывает memcpy(value, buffer, sizeof(*value))
1345 Записывает в *value значение google::protobuf::internal::little_endian::ToHost(*value)
1346 Возвращает buffer + sizeof(*value)
```

<a id="sym-1889479"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1349 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ReadLittleEndian64FromArray(const uint8_t * buffer,uint64_t * value)
```

AST · строки 1349–1354

```
1351 Вызывает memcpy(value, buffer, sizeof(*value))
1352 Записывает в *value значение google::protobuf::internal::little_endian::ToHost(*value)
1353 Возвращает buffer + sizeof(*value)
```

<a id="sym-1889480"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1356 · function

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian16(uint16_t * value)
```

AST · строки 1356–1363

```
1357 Если (ABSL_PREDICT_TRUE(BufferSize() >= static_cast<int>(sizeof(*value))))
1358   Записывает в buffer_ значение ReadLittleEndian16FromArray(buffer_, value)
1359   Возвращает true
1360 Иначе
1361   Возвращает ReadLittleEndian16Fallback(value)
```

<a id="sym-1889481"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1365 · function

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian32(uint32_t * value)
```

AST · строки 1365–1377

```
1366 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
1368   Если (ABSL_PREDICT_TRUE(BufferSize() >= static_cast<int>(sizeof(*value))))
1369     Записывает в buffer_ значение ReadLittleEndian32FromArray(buffer_, value)
1370     Возвращает true
1371   Иначе
1372     Возвращает ReadLittleEndian32Fallback(value)
1374   Ветка препроцессора — #else
1375     Возвращает ReadLittleEndian32Fallback(value)
```

<a id="sym-1889482"></a>

## google::protobuf::io::CodedInputStream::ReadLittleEndian64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1379 · function

```
bool google::protobuf::io::CodedInputStream::ReadLittleEndian64(uint64_t * value)
```

AST · строки 1379–1391

```
1380 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
1382   Если (ABSL_PREDICT_TRUE(BufferSize() >= static_cast<int>(sizeof(*value))))
1383     Записывает в buffer_ значение ReadLittleEndian64FromArray(buffer_, value)
1384     Возвращает true
1385   Иначе
1386     Возвращает ReadLittleEndian64Fallback(value)
1388   Ветка препроцессора — #else
1389     Возвращает ReadLittleEndian64Fallback(value)
```

<a id="sym-1889483"></a>

## google::protobuf::io::CodedInputStream::ReadTagNoLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1393 · function

```
uint32_t google::protobuf::io::CodedInputStream::ReadTagNoLastTag()
```

AST · строки 1393–1404

```
1394 Объявляет — uint32_t v = 0;
1395 Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_))
1396   Записывает в v значение *buffer_
1397   Если (v < 0x80)
1398     Вызывает Advance(1)
1399     Возвращает v
1402 Записывает в v значение ReadTagFallback(v)
1403 Возвращает v
```

<a id="sym-1889484"></a>

## google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1406 · function

```
std::pair<uint32_t,bool> google::protobuf::io::CodedInputStream::ReadTagWithCutoffNoLastTag(uint32_t cutoff)
```

AST · строки 1406–1444

```
1411 Объявляет — uint32_t first_byte_or_zero = 0;
1412 Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_))
1416   Записывает в first_byte_or_zero значение buffer_[0]
1417   Если (static_cast<int8_t>(buffer_[0]) > 0)
1418     Объявляет — const uint32_t kMax1ByteVarint = 0x7f;
1419     Объявляет — uint32_t tag = buffer_[0];
1420     Вызывает Advance(1)
1421     Возвращает std::make_pair(tag, cutoff >= kMax1ByteVarint || tag <= cutoff)
1426   Если (cutoff >= 0x80 && ABSL_PREDICT_TRUE(buffer_ + 1 < buffer_end_) && ABSL_PREDICT_TRUE((buffer_[0] & ~buffer_[1]) >= 0x80))
1428     Объявляет — const uint32_t kMax2ByteVarint = (0x7f << 7) + 0x7f;
1429     Объявляет — uint32_t tag = (1u << 7) * buffer_[1] + (buffer_[0] - 0x80);
1430     Вызывает Advance(2)
1437     Объявляет — bool at_or_below_cutoff = cutoff >= kMax2ByteVarint || tag <= cutoff;
1438     Возвращает std::make_pair(tag, at_or_below_cutoff)
1442 Объявляет — const uint32_t tag = ReadTagFallback(first_byte_or_zero);
1443 Возвращает std::make_pair(tag, static_cast<uint32_t>(tag - 1) < cutoff)
```

<a id="sym-1889485"></a>

## google::protobuf::io::CodedInputStream::LastTagWas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1446 · function

```
bool google::protobuf::io::CodedInputStream::LastTagWas(uint32_t expected)
```

Результат определяет оператор == для левого операнда last_tag_ и правого операнда expected.

AST · строки 1446–1448

```
1447 Возвращает last_tag_ == expected
```

<a id="sym-1889486"></a>

## google::protobuf::io::CodedInputStream::ConsumedEntireMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1450 · function

```
bool google::protobuf::io::CodedInputStream::ConsumedEntireMessage()
```

AST · строки 1450–1452

```
1451 Возвращает legitimate_message_end_
```

<a id="sym-1889487"></a>

## google::protobuf::io::CodedInputStream::ExpectTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1454 · function

```
bool google::protobuf::io::CodedInputStream::ExpectTag(uint32_t expected)
```

AST · строки 1454–1475

```
1455 Если (expected < (1 << 7))
1456   Если (ABSL_PREDICT_TRUE(buffer_ < buffer_end_) && buffer_[0] == expected)
1457     Вызывает Advance(1)
1458     Возвращает true
1459   Иначе
1460     Возвращает false
1462 Иначе
1462   Если (expected < (1 << 14))
1463     Если (ABSL_PREDICT_TRUE(BufferSize() >= 2) && buffer_[0] == static_cast<uint8_t>(expected | 0x80) && buffer_[1] == static_cast<uint8_t>(expected >> 7))
1466       Вызывает Advance(2)
1467       Возвращает true
1468     Иначе
1469       Возвращает false
1471   Иначе
1473     Возвращает false
```

<a id="sym-1889488"></a>

## google::protobuf::io::CodedInputStream::ExpectTagFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1477 · function

```
const uint8_t * google::protobuf::io::CodedInputStream::ExpectTagFromArray(const uint8_t * buffer,uint32_t expected)
```

AST · строки 1477–1490

```
1479 Если (expected < (1 << 7))
1480   Если (buffer[0] == expected)
1481     Возвращает buffer + 1
1483 Иначе
1483   Если (expected < (1 << 14))
1484     Если (buffer[0] == static_cast<uint8_t>(expected | 0x80) && buffer[1] == static_cast<uint8_t>(expected >> 7))
1486       Возвращает buffer + 2
1489 Возвращает nullptr
```

<a id="sym-1889489"></a>

## google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1492 · function

```
void google::protobuf::io::CodedInputStream::GetDirectBufferPointerInline(const void ** data,int * size)
```

AST · строки 1492–1496

```
1494 Записывает в *data значение buffer_
1495 Записывает в *size значение static_cast<int>(buffer_end_ - buffer_)
```

<a id="sym-1889490"></a>

## google::protobuf::io::CodedInputStream::ExpectAtEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1498 · function

```
bool google::protobuf::io::CodedInputStream::ExpectAtEnd()
```

AST · строки 1498–1510

```
1502 Если (buffer_ == buffer_end_ && ((buffer_size_after_limit_ != 0) || (total_bytes_read_ == current_limit_)))
1504   Записывает в last_tag_ значение 0
1505   Записывает в legitimate_message_end_ значение true
1506   Возвращает true
1507 Иначе
1508   Возвращает false
```

<a id="sym-1889491"></a>

## google::protobuf::io::CodedInputStream::CurrentPosition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1512 · function

```
int google::protobuf::io::CodedInputStream::CurrentPosition() const
```

AST · строки 1512–1514

```
1513 Возвращает total_bytes_read_ - (BufferSize() + buffer_size_after_limit_)
```

<a id="sym-1889492"></a>

## google::protobuf::io::CodedInputStream::Advance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1516 · function

```
void google::protobuf::io::CodedInputStream::Advance(int amount)
```

AST · строки 1516–1516

```
1516 Обновляет buffer_ операцией += с amount
```

<a id="sym-1889493"></a>

## google::protobuf::io::CodedInputStream::SetRecursionLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1518 · function

```
void google::protobuf::io::CodedInputStream::SetRecursionLimit(int limit)
```

AST · строки 1518–1521

```
1519 Обновляет recursion_budget_ операцией += с limit - recursion_limit_
1520 Записывает в recursion_limit_ значение limit
```

<a id="sym-1889494"></a>

## google::protobuf::io::CodedInputStream::IncrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1523 · function

```
bool google::protobuf::io::CodedInputStream::IncrementRecursionDepth()
```

AST · строки 1523–1526

```
1524 Операция — --recursion_budget_
1525 Возвращает recursion_budget_ >= 0
```

<a id="sym-1889495"></a>

## google::protobuf::io::CodedInputStream::DecrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1528 · function

```
void google::protobuf::io::CodedInputStream::DecrementRecursionDepth()
```

AST · строки 1528–1530

```
1529 Если (recursion_budget_ < recursion_limit_)
1529   Операция — ++recursion_budget_
```

<a id="sym-1889496"></a>

## google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1532 · function

```
void google::protobuf::io::CodedInputStream::UnsafeDecrementRecursionDepth()
```

AST · строки 1532–1535

```
1533 Вызывает assert(recursion_budget_ < recursion_limit_)
1534 Операция — ++recursion_budget_
```

<a id="sym-1889497"></a>

## google::protobuf::io::CodedInputStream::SetExtensionRegistry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1537 · function

```
void google::protobuf::io::CodedInputStream::SetExtensionRegistry(const DescriptorPool * pool,MessageFactory * factory)
```

AST · строки 1537–1541

```
1539 Записывает в extension_pool_ значение pool
1540 Записывает в extension_factory_ значение factory
```

<a id="sym-1889498"></a>

## google::protobuf::io::CodedInputStream::GetExtensionPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1543 · function

```
const DescriptorPool * google::protobuf::io::CodedInputStream::GetExtensionPool()
```

AST · строки 1543–1545

```
1544 Возвращает extension_pool_
```

<a id="sym-1889499"></a>

## google::protobuf::io::CodedInputStream::GetExtensionFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1547 · function

```
MessageFactory * google::protobuf::io::CodedInputStream::GetExtensionFactory()
```

AST · строки 1547–1549

```
1548 Возвращает extension_factory_
```

<a id="sym-1889500"></a>

## google::protobuf::io::CodedInputStream::BufferSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1551 · function

```
int google::protobuf::io::CodedInputStream::BufferSize() const
```

AST · строки 1551–1553

```
1552 Возвращает static_cast<int>(buffer_end_ - buffer_)
```

<a id="sym-1889501"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1555 · function

```
google::protobuf::io::CodedInputStream::CodedInputStream(ZeroCopyInputStream * input)
```

AST · строки 1555–1574

```
1556 Инициализирует — : buffer_(nullptr), buffer_end_(nullptr), input_(input), total_bytes_read_(0), overflow_bytes_(0), last_tag_(0), legitimate_message_end_(false), aliasing_enabled_(false), force_eager_parsing_(false), current_limit_(std::numeric_limits<int32_t>::max()), buffer_size_after_limit_(0), total_bytes_limit_(kDefaultTotalBytesLimit), recursion_budget_(default_recursion_limit_), recursion_limit_(default_recursion_limit_), extension_pool_(nullptr), extension_factory_(nullptr)
1573 Вызывает Refresh()
```

<a id="sym-1889502"></a>

## google::protobuf::io::CodedInputStream::CodedInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1576 · function

```
google::protobuf::io::CodedInputStream::CodedInputStream(const uint8_t * buffer,int size)
```

AST · строки 1576–1595

```
1577 Инициализирует — : buffer_(buffer), buffer_end_(buffer + size), input_(nullptr), total_bytes_read_(size), overflow_bytes_(0), last_tag_(0), legitimate_message_end_(false), aliasing_enabled_(false), force_eager_parsing_(false), current_limit_(size), buffer_size_after_limit_(0), total_bytes_limit_(kDefaultTotalBytesLimit), recursion_budget_(default_recursion_limit_), recursion_limit_(default_recursion_limit_), extension_pool_(nullptr), extension_factory_(nullptr)
1592 Пустое тело функции.
```

<a id="sym-1889503"></a>

## google::protobuf::io::CodedInputStream::IsFlat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1597 · function

```
bool google::protobuf::io::CodedInputStream::IsFlat() const
```

Результат определяет оператор == для левого операнда input_ и правого операнда nullptr.

AST · строки 1597–1597

```
1597 Возвращает input_ == nullptr
```

<a id="sym-1889504"></a>

## google::protobuf::io::CodedInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1599 · function

```
bool google::protobuf::io::CodedInputStream::Skip(int count)
```

AST · строки 1599–1611

```
1600 Если (count < 0)
1600   Возвращает false
1602 Объявляет — const int original_buffer_size = BufferSize();
1604 Если (count <= original_buffer_size)
1606   Вызывает Advance(count)
1607   Возвращает true
1610 Возвращает SkipFallback(count, original_buffer_size)
```

<a id="sym-1889505"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1614 · function

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream)
```

AST · строки 1614–1618

```
1615 Инициализирует — : impl_(stream, IsDefaultSerializationDeterministic(), &cur_), start_count_(stream->ByteCount())
1617 Вызывает InitEagerly(stream)
```

<a id="sym-1889506"></a>

## google::protobuf::io::CodedOutputStream::CodedOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1621 · function

```
google::protobuf::io::CodedOutputStream::CodedOutputStream(Stream * stream,bool eager_init)
```

AST · строки 1621–1627

```
1622 Инициализирует — : impl_(stream, IsDefaultSerializationDeterministic(), &cur_), start_count_(stream->ByteCount())
1624 Если (eager_init)
1625   Вызывает InitEagerly(stream)
```

<a id="sym-1889507"></a>

## google::protobuf::io::CodedOutputStream::InitEagerly

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1630 · function

```
void google::protobuf::io::CodedOutputStream::InitEagerly(Stream * stream)
```

AST · строки 1630–1636

```
1631 Объявляет — void* data;
1632 Объявляет — int size;
1633 Если (ABSL_PREDICT_TRUE(stream->Next(&data, &size) && size > 0))
1634   Записывает в cur_ значение impl_.SetInitialBuffer(data, size)
```

<a id="sym-1889508"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1638 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32ToArray(uint32_t value,uint8_t * target)
```

Возвращает результат EpsCopyOutputStream::UnsafeVarint с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1638–1641

```
1640 Возвращает EpsCopyOutputStream::UnsafeVarint(value, target)
```

<a id="sym-1889509"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1643 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint64ToArray(uint64_t value,uint8_t * target)
```

Возвращает результат EpsCopyOutputStream::UnsafeVarint с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1646

```
1645 Возвращает EpsCopyOutputStream::UnsafeVarint(value, target)
```

<a id="sym-1889510"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1648 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint32SignExtended(int32_t value)
```

AST · строки 1648–1650

```
1649 Вызывает WriteVarint64(static_cast<uint64_t>(value))
```

<a id="sym-1889511"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1652 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteVarint32SignExtendedToArray(int32_t value,uint8_t * target)
```

AST · строки 1652–1655

```
1654 Возвращает WriteVarint64ToArray(static_cast<uint64_t>(value), target)
```

<a id="sym-1889512"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian16ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1657 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian16ToArray(uint16_t value,uint8_t * target)
```

AST · строки 1657–1662

```
1659 Объявляет — uint16_t little_endian_value = google::protobuf::internal::little_endian::ToHost(value);
1660 Вызывает memcpy(target, &little_endian_value, sizeof(value))
1661 Возвращает target + sizeof(value)
```

<a id="sym-1889513"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1664 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian32ToArray(uint32_t value,uint8_t * target)
```

AST · строки 1664–1676

```
1666 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
1668   Вызывает memcpy(target, &value, sizeof(value))
1669   Ветка препроцессора — #else
1670     Записывает в target[0] значение static_cast<uint8_t>(value)
1671     Записывает в target[1] значение static_cast<uint8_t>(value >> 8)
1672     Записывает в target[2] значение static_cast<uint8_t>(value >> 16)
1673     Записывает в target[3] значение static_cast<uint8_t>(value >> 24)
1675 Возвращает target + sizeof(value)
```

<a id="sym-1889514"></a>

## google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1678 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteLittleEndian64ToArray(uint64_t value,uint8_t * target)
```

AST · строки 1678–1697

```
1680 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN) && \
1682   Вызывает memcpy(target, &value, sizeof(value))
1683   Ветка препроцессора — #else
1684     Объявляет — uint32_t part0 = static_cast<uint32_t>(value);
1685     Объявляет — uint32_t part1 = static_cast<uint32_t>(value >> 32);
1687     Записывает в target[0] значение static_cast<uint8_t>(part0)
1688     Записывает в target[1] значение static_cast<uint8_t>(part0 >> 8)
1689     Записывает в target[2] значение static_cast<uint8_t>(part0 >> 16)
1690     Записывает в target[3] значение static_cast<uint8_t>(part0 >> 24)
1691     Записывает в target[4] значение static_cast<uint8_t>(part1)
1692     Записывает в target[5] значение static_cast<uint8_t>(part1 >> 8)
1693     Записывает в target[6] значение static_cast<uint8_t>(part1 >> 16)
1694     Записывает в target[7] значение static_cast<uint8_t>(part1 >> 24)
1696 Возвращает target + sizeof(value)
```

<a id="sym-1889515"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1699 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint32(uint32_t value)
```

AST · строки 1699–1702

```
1700 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1701 Вызывает SetCur(WriteVarint32ToArray(value, Cur()))
```

<a id="sym-1889516"></a>

## google::protobuf::io::CodedOutputStream::WriteVarint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1704 · function

```
void google::protobuf::io::CodedOutputStream::WriteVarint64(uint64_t value)
```

AST · строки 1704–1707

```
1705 Записывает в cur_ значение impl_.EnsureSpace(cur_)
1706 Вызывает SetCur(WriteVarint64ToArray(value, Cur()))
```

<a id="sym-1889517"></a>

## google::protobuf::io::CodedOutputStream::WriteTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1709 · function

```
void google::protobuf::io::CodedOutputStream::WriteTag(uint32_t value)
```

Передаёт управление WriteVarint32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1709–1711

```
1710 Вызывает WriteVarint32(value)
```

<a id="sym-1889518"></a>

## google::protobuf::io::CodedOutputStream::WriteTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1713 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат WriteVarint32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1713–1716

```
1715 Возвращает WriteVarint32ToArray(value, target)
```

<a id="sym-1889519"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1728 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32(uint32_t value)
```

AST · строки 1728–1740

```
1729 Ветка препроцессора — #if PROTOBUF_CODED_STREAM_H_PREFER_BSR
1732   Объявляет — uint32_t log2value = (std::numeric_limits<uint32_t>::digits - 1) - absl::countl_zero(value | 0x1);
1734   Возвращает static_cast<size_t>((log2value * 9 + (64 + 9)) / 64)
1735   Ветка препроцессора — #else
1736     Объявляет — uint32_t clz = absl::countl_zero(value);
1737     Возвращает static_cast<size_t>( ((std::numeric_limits<uint32_t>::digits * 9 + 64) - (clz * 9)) / 64)
```

<a id="sym-1889520"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32PlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1742 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32PlusOne(uint32_t value)
```

AST · строки 1742–1753

```
1744 Ветка препроцессора — #if PROTOBUF_CODED_STREAM_H_PREFER_BSR
1745   Объявляет — uint32_t log2value = (std::numeric_limits<uint32_t>::digits - 1) - absl::countl_zero(value | 0x1);
1747   Возвращает static_cast<size_t>((log2value * 9 + (64 + 9) + 64) / 64)
1748   Ветка препроцессора — #else
1749     Объявляет — uint32_t clz = absl::countl_zero(value);
1750     Возвращает static_cast<size_t>( ((std::numeric_limits<uint32_t>::digits * 9 + 64 + 64) - (clz * 9)) / 64)
```

<a id="sym-1889521"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1755 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64(uint64_t value)
```

AST · строки 1755–1767

```
1756 Ветка препроцессора — #if PROTOBUF_CODED_STREAM_H_PREFER_BSR
1759   Объявляет — uint32_t log2value = (std::numeric_limits<uint64_t>::digits - 1) - absl::countl_zero(value | 0x1);
1761   Возвращает static_cast<size_t>((log2value * 9 + (64 + 9)) / 64)
1762   Ветка препроцессора — #else
1763     Объявляет — uint32_t clz = absl::countl_zero(value);
1764     Возвращает static_cast<size_t>( ((std::numeric_limits<uint64_t>::digits * 9 + 64) - (clz * 9)) / 64)
```

<a id="sym-1889522"></a>

## google::protobuf::io::CodedOutputStream::VarintSize64PlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1769 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize64PlusOne(uint64_t value)
```

AST · строки 1769–1780

```
1771 Ветка препроцессора — #if PROTOBUF_CODED_STREAM_H_PREFER_BSR
1772   Объявляет — uint32_t log2value = (std::numeric_limits<uint64_t>::digits - 1) - absl::countl_zero(value | 0x1);
1774   Возвращает static_cast<size_t>((log2value * 9 + (64 + 9) + 64) / 64)
1775   Ветка препроцессора — #else
1776     Объявляет — uint32_t clz = absl::countl_zero(value);
1777     Возвращает static_cast<size_t>( ((std::numeric_limits<uint64_t>::digits * 9 + 64 + 64) - (clz * 9)) / 64)
```

<a id="sym-1889523"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtended

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1782 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtended(int32_t value)
```

AST · строки 1782–1784

```
1783 Возвращает VarintSize64(static_cast<uint64_t>(int64_t{value}))
```

<a id="sym-1889524"></a>

## google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1786 · function

```
size_t google::protobuf::io::CodedOutputStream::VarintSize32SignExtendedPlusOne(int32_t value)
```

AST · строки 1786–1789

```
1788 Возвращает VarintSize64PlusOne(static_cast<uint64_t>(int64_t{value}))
```

<a id="sym-1889525"></a>

## google::protobuf::io::CodedOutputStream::WriteString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1792 · function

```
void google::protobuf::io::CodedOutputStream::WriteString(absl::string_view str)
```

AST · строки 1792–1794

```
1793 Вызывает WriteRaw(str.data(), static_cast<int>(str.size()))
```

<a id="sym-1889526"></a>

## google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1796 · function

```
void google::protobuf::io::CodedOutputStream::WriteRawMaybeAliased(const void * data,int size)
```

AST · строки 1796–1799

```
1798 Записывает в cur_ значение impl_.WriteRawMaybeAliased(data, size, cur_)
```

<a id="sym-1889527"></a>

## google::protobuf::io::CodedOutputStream::WriteRawToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1801 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteRawToArray(const void * data,int size,uint8_t * target)
```

AST · строки 1801–1805

```
1803 Вызывает memcpy(target, data, static_cast<unsigned int>(size))
1804 Возвращает target + size
```

<a id="sym-1889528"></a>

## google::protobuf::io::CodedOutputStream::WriteStringToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/coded_stream.h, строка 1807 · function

```
uint8_t * google::protobuf::io::CodedOutputStream::WriteStringToArray(absl::string_view str,uint8_t * target)
```

AST · строки 1807–1810

```
1809 Возвращает WriteRawToArray(str.data(), static_cast<int>(str.size()), target)
```

<a id="sym-1889529"></a>

## google::protobuf::io::GzipInputStream::GzipInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 51 · prototype

```
google::protobuf::io::GzipInputStream::GzipInputStream(ZeroCopyInputStream * sub_stream,Format format=AUTO,int buffer_size=-1)
```

Комментарий исходника

```
buffer_size and format may be -1 for default of 64kB and GZIP format
```

<a id="sym-1889530"></a>

## google::protobuf::io::GzipInputStream::GzipInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 53 · prototype

```
google::protobuf::io::GzipInputStream::GzipInputStream(const GzipInputStream &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889531"></a>

## google::protobuf::io::GzipInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 54 · prototype

```
GzipInputStream & google::protobuf::io::GzipInputStream::operator =(const GzipInputStream &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889532"></a>

## google::protobuf::io::GzipInputStream::ZlibErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 58 · function

```
const char * google::protobuf::io::GzipInputStream::ZlibErrorMessage() const
```

AST · строки 58–58

```
58 Возвращает zcontext_.msg
```

<a id="sym-1889533"></a>

## google::protobuf::io::GzipInputStream::ZlibErrorCode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 59 · function

```
int google::protobuf::io::GzipInputStream::ZlibErrorCode() const
```

AST · строки 59–59

```
59 Возвращает zerror_
```

<a id="sym-1889534"></a>

## google::protobuf::io::GzipInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 62 · prototype

```
bool google::protobuf::io::GzipInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889535"></a>

## google::protobuf::io::GzipInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 63 · prototype

```
void google::protobuf::io::GzipInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889536"></a>

## google::protobuf::io::GzipInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 64 · prototype

```
bool google::protobuf::io::GzipInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889537"></a>

## google::protobuf::io::GzipInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 65 · prototype

```
int64_t google::protobuf::io::GzipInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889538"></a>

## google::protobuf::io::GzipInputStream::Inflate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 80 · prototype

```
int google::protobuf::io::GzipInputStream::Inflate(int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889539"></a>

## google::protobuf::io::GzipInputStream::DoNextOutput

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 81 · prototype

```
void google::protobuf::io::GzipInputStream::DoNextOutput(const void ** data,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889540"></a>

## google::protobuf::io::GzipOutputStream::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 111 · prototype

```
google::protobuf::io::GzipOutputStream::Options::Options()
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается Options(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889541"></a>

## google::protobuf::io::GzipOutputStream::GzipOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 115 · prototype

```
google::protobuf::io::GzipOutputStream::GzipOutputStream(ZeroCopyOutputStream * sub_stream)
```

Комментарий исходника

```
Create a GzipOutputStream with default options.
```

<a id="sym-1889542"></a>

## google::protobuf::io::GzipOutputStream::GzipOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 118 · prototype

```
google::protobuf::io::GzipOutputStream::GzipOutputStream(ZeroCopyOutputStream * sub_stream,const Options & options)
```

Комментарий исходника

```
Create a GzipOutputStream with the given options.
```

<a id="sym-1889543"></a>

## google::protobuf::io::GzipOutputStream::GzipOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 119 · prototype

```
google::protobuf::io::GzipOutputStream::GzipOutputStream(const GzipOutputStream &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889544"></a>

## google::protobuf::io::GzipOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 120 · prototype

```
GzipOutputStream & google::protobuf::io::GzipOutputStream::operator =(const GzipOutputStream &)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889545"></a>

## google::protobuf::io::GzipOutputStream::ZlibErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 125 · function

```
const char * google::protobuf::io::GzipOutputStream::ZlibErrorMessage() const
```

AST · строки 125–125

```
125 Возвращает zcontext_.msg
```

<a id="sym-1889546"></a>

## google::protobuf::io::GzipOutputStream::ZlibErrorCode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 126 · function

```
int google::protobuf::io::GzipOutputStream::ZlibErrorCode() const
```

AST · строки 126–126

```
126 Возвращает zerror_
```

<a id="sym-1889547"></a>

## google::protobuf::io::GzipOutputStream::Flush

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 140 · prototype

```
bool google::protobuf::io::GzipOutputStream::Flush()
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

<a id="sym-1889548"></a>

## google::protobuf::io::GzipOutputStream::Close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 146 · prototype

```
bool google::protobuf::io::GzipOutputStream::Close()
```

Комментарий исходника

```
Writes out all data and closes the gzip stream.
It is the caller's responsibility to close the underlying stream if
necessary.
Returns true if no error.
```

<a id="sym-1889549"></a>

## google::protobuf::io::GzipOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 149 · prototype

```
bool google::protobuf::io::GzipOutputStream::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-1889550"></a>

## google::protobuf::io::GzipOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 150 · prototype

```
void google::protobuf::io::GzipOutputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889551"></a>

## google::protobuf::io::GzipOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 151 · prototype

```
int64_t google::protobuf::io::GzipOutputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889552"></a>

## google::protobuf::io::GzipOutputStream::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 165 · prototype

```
void google::protobuf::io::GzipOutputStream::Init(ZeroCopyOutputStream * sub_stream,const Options & options)
```

Комментарий исходника

```
Shared constructor code.
```

<a id="sym-1889553"></a>

## google::protobuf::io::GzipOutputStream::Deflate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/gzip_stream.h, строка 170 · prototype

```
int google::protobuf::io::GzipOutputStream::Deflate(int flush)
```

Комментарий исходника

```
Do some compression.
Takes zlib flush mode.
Returns zlib error code.
```

<a id="sym-1889554"></a>

## google::protobuf::io::win32::fopen

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 44 · prototype

```
PROTOBUF_EXPORT FILE * google::protobuf::io::win32::fopen(const char * path,const char * mode)
```

[Одноимённые определения макроса](macros.md#macro-2289)

<a id="sym-1889555"></a>

## google::protobuf::io::win32::access

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 45 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::access(const char * path,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889556"></a>

## google::protobuf::io::win32::chdir

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 46 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::chdir(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889557"></a>

## google::protobuf::io::win32::close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 47 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::close(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889558"></a>

## google::protobuf::io::win32::dup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 48 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::dup(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889559"></a>

## google::protobuf::io::win32::dup2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 49 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::dup2(int fd1,int fd2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889560"></a>

## google::protobuf::io::win32::mkdir

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 50 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::mkdir(const char * path,int _mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889561"></a>

## google::protobuf::io::win32::open

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 51 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::open(const char * path,int flags,int mode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889562"></a>

## google::protobuf::io::win32::read

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 52 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::read(int fd,void * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889563"></a>

## google::protobuf::io::win32::setmode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 53 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::setmode(int fd,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889564"></a>

## google::protobuf::io::win32::stat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 54 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::stat(const char * path,struct _stat * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889565"></a>

## google::protobuf::io::win32::write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 55 · prototype

```
PROTOBUF_EXPORT int google::protobuf::io::win32::write(int fd,const void * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889566"></a>

## google::protobuf::io::win32::testonly_utf8_to_winpath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 56 · prototype

```
PROTOBUF_EXPORT std::wstring google::protobuf::io::win32::testonly_utf8_to_winpath(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889567"></a>

## google::protobuf::io::win32::ExpandWildcards

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 73 · prototype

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

<a id="sym-1889568"></a>

## google::protobuf::io::win32::strings::wcs_to_mbs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 79 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::wcs_to_mbs(const wchar_t * s,std::string * out,bool outUtf8)
```

Комментарий исходника

```
Convert from UTF-16 to Active-Code-Page-encoded or to UTF-8-encoded text.
```

<a id="sym-1889569"></a>

## google::protobuf::io::win32::strings::mbs_to_wcs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 83 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::mbs_to_wcs(const char * s,std::wstring * out,bool inUtf8)
```

Комментарий исходника

```
Convert from Active-Code-Page-encoded or UTF-8-encoded text to UTF-16.
```

<a id="sym-1889570"></a>

## google::protobuf::io::win32::strings::utf8_to_wcs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 86 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::utf8_to_wcs(const char * input,std::wstring * out)
```

Комментарий исходника

```
Convert from UTF-8-encoded text to UTF-16.
```

<a id="sym-1889571"></a>

## google::protobuf::io::win32::strings::wcs_to_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/io_win32.h, строка 89 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::io::win32::strings::wcs_to_utf8(const wchar_t * input,std::string * out)
```

Комментарий исходника

```
Convert from UTF-16-encoded text to UTF-8.
```

<a id="sym-1889572"></a>

## google::protobuf::io::AnnotationCollector::~AnnotationCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 64 · prototype

```
google::protobuf::io::AnnotationCollector::~AnnotationCollector()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889573"></a>

## google::protobuf::io::AnnotationCollector::AddAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 68 · prototype

```
void google::protobuf::io::AnnotationCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889574"></a>

## google::protobuf::io::AnnotationCollector::AddAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 72 · function

```
void google::protobuf::io::AnnotationCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path,absl::optional<Semantic> semantic)
```

Передаёт управление AddAnnotation с аргументами begin_offset, end_offset, file_path, path. Сам вызов записан как отдельная инструкция.

AST · строки 72–77

```
76 Вызывает AddAnnotation(begin_offset, end_offset, file_path, path)
```

<a id="sym-1889575"></a>

## google::protobuf::io::AnnotationCollector::AddAnnotationNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 81 · function

```
void google::protobuf::io::AnnotationCollector::AddAnnotationNew(Annotation &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1889576"></a>

## google::protobuf::io::AnnotationProtoCollector::SetSemantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 106 · function

```
decltype(p->set_semantic (static_cast<typename Proto::Semantic> (semantic))) google::protobuf::io::AnnotationProtoCollector::SetSemantic(Proto * p,int semantic,Rank1)
```

AST · строки 106–110

```
109 Возвращает p->set_semantic(static_cast<typename Proto::Semantic>(semantic))
```

<a id="sym-1889577"></a>

## google::protobuf::io::AnnotationProtoCollector::SetSemantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 113 · function

```
void google::protobuf::io::AnnotationProtoCollector::SetSemantic(Proto *,int,Rank0)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1889578"></a>

## google::protobuf::io::AnnotationProtoCollector::AnnotationProtoCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 116 · function

```
google::protobuf::io::AnnotationProtoCollector::AnnotationProtoCollector(AnnotationProto * annotation_proto)
```

AST · строки 116–117

```
117 Инициализирует — : annotation_proto_(annotation_proto)
117 Пустое тело функции.
```

<a id="sym-1889579"></a>

## google::protobuf::io::AnnotationProtoCollector::AddAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 119 · function

```
void google::protobuf::io::AnnotationProtoCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path)
```

Передаёт управление AddAnnotation с аргументами begin_offset, end_offset, file_path, path, absl::nullopt. Сам вызов записан как отдельная инструкция.

AST · строки 119–123

```
122 Вызывает AddAnnotation(begin_offset, end_offset, file_path, path, absl::nullopt)
```

<a id="sym-1889580"></a>

## google::protobuf::io::AnnotationProtoCollector::AddAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 125 · function

```
void google::protobuf::io::AnnotationProtoCollector::AddAnnotation(size_t begin_offset,size_t end_offset,const std::string & file_path,const std::vector<int> & path,absl::optional<Semantic> semantic)
```

AST · строки 125–139

```
128 Объявляет — auto* annotation = annotation_proto_->add_annotation();
129 Перебор — for (const int segment : path)
130   Вызывает annotation->add_path(segment)
132 Вызывает annotation->set_source_file(file_path)
133 Вызывает annotation->set_begin(begin_offset)
134 Вызывает annotation->set_end(end_offset)
136 Если (semantic.has_value())
137   Вызывает SetSemantic(annotation, *semantic, Rank1{})
```

<a id="sym-1889581"></a>

## google::protobuf::io::AnnotationProtoCollector::AddAnnotationNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 141 · function

```
void google::protobuf::io::AnnotationProtoCollector::AddAnnotationNew(Annotation & a)
```

AST · строки 141–146

```
142 Объявляет — auto* annotation = annotation_proto_->add_annotation();
143 Вызывает annotation->ParseFromString(a.second)
144 Вызывает annotation->set_begin(a.first.first)
145 Вызывает annotation->set_end(a.first.second)
```

<a id="sym-1889582"></a>

## google::protobuf::io::Printer::SourceLocation::current

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 466 · function

```
SourceLocation google::protobuf::io::Printer::SourceLocation::current()
```

AST · строки 466–466

```
466 Возвращает {}
```

<a id="sym-1889583"></a>

## google::protobuf::io::Printer::SourceLocation::file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 467 · function

```
absl::string_view google::protobuf::io::Printer::SourceLocation::file_name() const
```

AST · строки 467–467

```
467 Возвращает "<unknown>"
```

<a id="sym-1889584"></a>

## google::protobuf::io::Printer::SourceLocation::line

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 468 · function

```
int google::protobuf::io::Printer::SourceLocation::line() const
```

AST · строки 468–468

```
468 Возвращает 0
```

<a id="sym-1889585"></a>

## google::protobuf::io::Printer::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 480 · prototype

```
google::protobuf::io::Printer::Options::Options()
```

Явное объявление · строки 480–480

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889586"></a>

## google::protobuf::io::Printer::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 481 · prototype

```
google::protobuf::io::Printer::Options::Options(const Options &)
```

Явное объявление · строки 481–481

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889587"></a>

## google::protobuf::io::Printer::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 482 · prototype

```
google::protobuf::io::Printer::Options::Options(Options &&)
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889588"></a>

## google::protobuf::io::Printer::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 483 · function

```
google::protobuf::io::Printer::Options::Options(char variable_delimiter,AnnotationCollector * annotation_collector)
```

AST · строки 483–485

```
484 Инициализирует — : variable_delimiter(variable_delimiter), annotation_collector(annotation_collector)
485 Пустое тело функции.
```

<a id="sym-1889589"></a>

## google::protobuf::io::Printer::Printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 513 · prototype

```
google::protobuf::io::Printer::Printer(ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Constructs a new Printer with the default options to output to
`output`.
```

<a id="sym-1889590"></a>

## google::protobuf::io::Printer::Printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 517 · prototype

```
google::protobuf::io::Printer::Printer(ZeroCopyOutputStream * output,Options options)
```

Комментарий исходника

```
Constructs a new printer with the given set of options to output to
`output`.
```

<a id="sym-1889591"></a>

## google::protobuf::io::Printer::Printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 522 · prototype

```
google::protobuf::io::Printer::Printer(ZeroCopyOutputStream * output,char variable_delimiter,AnnotationCollector * annotation_collector=nullptr)
```

Комментарий исходника

```
Old-style constructor. Avoid in preference to the two constructors above.

Will eventually be marked as deprecated.
```

<a id="sym-1889592"></a>

## google::protobuf::io::Printer::Printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 525 · prototype

```
google::protobuf::io::Printer::Printer(const Printer &)
```

Явное объявление · строки 525–525

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889593"></a>

## google::protobuf::io::Printer::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 526 · prototype

```
Printer & google::protobuf::io::Printer::operator =(const Printer &)
```

Явное объявление · строки 526–526

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889594"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 532 · prototype

```
auto google::protobuf::io::Printer::WithVars(const Map * vars)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889650)

Комментарий исходника

```
Pushes a new variable lookup frame that stores `vars` by reference.

Returns an RAII object that pops the lookup frame.
```

<a id="sym-1889595"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 544 · prototype

```
auto google::protobuf::io::Printer::WithVars(Map && vars)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889653)

<a id="sym-1889596"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 549 · prototype

```
auto google::protobuf::io::Printer::WithVars(absl::Span<const Sub> vars)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889671)

Комментарий исходника

```
Pushes a new variable lookup frame that stores `vars` by value.

Returns an RAII object that pops the lookup frame.
```

<a id="sym-1889597"></a>

## google::protobuf::io::Printer::LookupVar

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 556 · prototype

```
absl::string_view google::protobuf::io::Printer::LookupVar(absl::string_view var)
```

Комментарий исходника

```
Looks up a variable set with WithVars().

Will crash if:
- `var` is not present in the lookup frame table.
- `var` is a callback, rather than a string.
```

<a id="sym-1889598"></a>

## google::protobuf::io::Printer::WithAnnotations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 562 · prototype

```
auto google::protobuf::io::Printer::WithAnnotations(const Map * vars)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889656)

Комментарий исходника

```
Pushes a new annotation lookup frame that stores `vars` by reference.

Returns an RAII object that pops the lookup frame.
```

<a id="sym-1889599"></a>

## google::protobuf::io::Printer::WithAnnotations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 571 · prototype

```
auto google::protobuf::io::Printer::WithAnnotations(Map && vars)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889659)

Комментарий исходника

```
Pushes a new variable lookup frame that stores `vars` by value.

When writing `WithAnnotations({...})`, this is the overload that will be
called, and it will synthesize an `absl::flat_hash_map`.

Returns an RAII object that pops the lookup frame.
```

<a id="sym-1889600"></a>

## google::protobuf::io::Printer::WithIndent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 577 · function

```
auto google::protobuf::io::Printer::WithIndent(absl::optional<size_t> indent=absl::nullopt)
```

AST · строки 577–581

```
578 Объявляет — size_t delta = indent.value_or(options_.spaces_per_indent);
579 Обновляет indent_ операцией += с delta
580 Возвращает absl::MakeCleanup([this, delta] { indent_ -= delta; })
```

<a id="sym-1889601"></a>

## google::protobuf::io::Printer::WithIndent::__anon277f24af0102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 580 · function

```
google::protobuf::io::Printer::WithIndent::__anon277f24af0102
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [this, delta]
580 Обновляет indent_ операцией -= с delta
```

<a id="sym-1889602"></a>

## google::protobuf::io::Printer::Emit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 587 · prototype

```
void google::protobuf::io::Printer::Emit(absl::string_view format,SourceLocation loc=SourceLocation::current ())
```

[Разбор связанной реализации](symbols-1890.md#sym-1889662)

Комментарий исходника

```
Emits formatted source code to the underlying output. See the class
documentation for more details.

`format` MUST be a string constant.
```

<a id="sym-1889603"></a>

## google::protobuf::io::Printer::Emit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 595 · prototype

```
void google::protobuf::io::Printer::Emit(absl::Span<const Sub> vars,absl::string_view format,SourceLocation loc=SourceLocation::current ())
```

Комментарий исходника

```
Emits formatted source code to the underlying output, injecting
additional variables as a lookup frame for just this call. See the class
documentation for more details.

`format` MUST be a string constant.
```

<a id="sym-1889604"></a>

## google::protobuf::io::Printer::PrintRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 600 · function

```
void google::protobuf::io::Printer::PrintRaw(absl::string_view data)
```

AST · строки 600–600

```
600 Вызывает WriteRaw(data.data(), data.size())
```

<a id="sym-1889605"></a>

## google::protobuf::io::Printer::WriteRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 604 · prototype

```
void google::protobuf::io::Printer::WriteRaw(const char * data,size_t size)
```

Комментарий исходника

```
Write a string directly to the underlying output, performing no formatting
of any sort.
```

<a id="sym-1889606"></a>

## google::protobuf::io::Printer::failed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 609 · function

```
bool google::protobuf::io::Printer::failed() const
```

AST · строки 609–609

```
609 Возвращает failed_
```

<a id="sym-1889607"></a>

## google::protobuf::io::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 616 · prototype

```
void google::protobuf::io::Printer::Print(const Map & vars,absl::string_view text)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889663)

<a id="sym-1889608"></a>

## google::protobuf::io::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 619 · prototype

```
void google::protobuf::io::Printer::Print(absl::string_view text,const Args &...args)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889664)

<a id="sym-1889609"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 624 · function

```
void google::protobuf::io::Printer::Annotate(absl::string_view varname,const SomeDescriptor * descriptor,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

Передаёт управление Annotate с аргументами varname, varname, descriptor, semantic. Сам вызов записан как отдельная инструкция.

AST · строки 624–628

```
627 Вызывает Annotate(varname, varname, descriptor, semantic)
```

<a id="sym-1889610"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 635 · prototype

```
void google::protobuf::io::Printer::Annotate(absl::string_view begin_varname,absl::string_view end_varname,const Desc * descriptor,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889665)

Комментарий исходника

```
Link the output range defined by the substitution variables as emitted by
the last call to Print to the object described by descriptor. The range
begins at begin_varname's value and ends after the last character of the
value substituted for end_varname.
```

<a id="sym-1889611"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 642 · function

```
void google::protobuf::io::Printer::Annotate(absl::string_view varname,absl::string_view file_name,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

Передаёт управление Annotate с аргументами varname, varname, file_name, semantic. Сам вызов записан как отдельная инструкция.

AST · строки 642–646

```
645 Вызывает Annotate(varname, varname, file_name, semantic)
```

<a id="sym-1889612"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 652 · function

```
void google::protobuf::io::Printer::Annotate(absl::string_view begin_varname,absl::string_view end_varname,absl::string_view file_name,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

AST · строки 652–661

```
656 Если (options_.annotation_collector == nullptr)
657   Завершает вызов без значения
660 Вызывает Annotate(begin_varname, end_varname, file_name, {}, semantic)
```

<a id="sym-1889613"></a>

## google::protobuf::io::Printer::Indent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 664 · function

```
void google::protobuf::io::Printer::Indent()
```

AST · строки 664–664

```
664 Обновляет indent_ операцией += с options_.spaces_per_indent
```

<a id="sym-1889614"></a>

## google::protobuf::io::Printer::Outdent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 667 · prototype

```
void google::protobuf::io::Printer::Outdent()
```

Комментарий исходника

```
Undoes a call to Indent().
```

<a id="sym-1889615"></a>

## google::protobuf::io::Printer::FormatInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 672 · prototype

```
void google::protobuf::io::Printer::FormatInternal(absl::Span<const std::string> args,const Map & vars,absl::string_view format)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889666)

Комментарий исходника

```
FormatInternal is a helper function not meant to use directly, use
compiler::cpp::Formatter instead.
```

<a id="sym-1889616"></a>

## google::protobuf::io::Printer::WithSubstitutionListener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 680 · function

```
auto google::protobuf::io::Printer::WithSubstitutionListener(absl::AnyInvocable<void (absl::string_view,SourceLocation)> listener)
```

AST · строки 680–685

```
682 Вызывает ABSL_CHECK(substitution_listener_ == nullptr)
683 Записывает в substitution_listener_ значение std::move(listener)
684 Возвращает absl::MakeCleanup([this] { substitution_listener_ = nullptr; })
```

<a id="sym-1889617"></a>

## google::protobuf::io::Printer::WithSubstitutionListener::__anon277f24af0202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 684 · function

```
google::protobuf::io::Printer::WithSubstitutionListener::__anon277f24af0202
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — [this]
684 Записывает в substitution_listener_ значение nullptr
```

<a id="sym-1889618"></a>

## google::protobuf::io::Printer::ToStringKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 711 · function

```
absl::string_view google::protobuf::io::Printer::ToStringKey(absl::string_view x)
```

AST · строки 711–713

```
712 Возвращает x
```

<a id="sym-1889619"></a>

## google::protobuf::io::Printer::ToStringKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 717 · function

```
std::string google::protobuf::io::Printer::ToStringKey(absl::string_view x)
```

Возвращает результат std::string с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–719

```
718 Возвращает std::string(x)
```

<a id="sym-1889620"></a>

## google::protobuf::io::Printer::TokenizeFormat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 721 · prototype

```
Format google::protobuf::io::Printer::TokenizeFormat(absl::string_view format_string,const PrintOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889621"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 732 · prototype

```
void google::protobuf::io::Printer::Annotate(absl::string_view begin_varname,absl::string_view end_varname,absl::string_view file_path,const std::vector<int> & path,absl::optional<AnnotationCollector::Semantic> semantic)
```

Комментарий исходника

```
Emit an annotation for the range defined by the given substitution
variables, as set by the most recent call to PrintImpl() that set
`use_substitution_map` to true.

The range begins at the start of `begin_varname`'s value and ends after the
last byte of `end_varname`'s value.

`begin_varname` and `end_varname may` refer to the same variable.
```

<a id="sym-1889622"></a>

## google::protobuf::io::Printer::PrintImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 739 · prototype

```
void google::protobuf::io::Printer::PrintImpl(absl::string_view format,absl::Span<const std::string> args,PrintOptions opts)
```

Комментарий исходника

```
The core printing implementation. There are three public entry points,
which enable different slices of functionality that are controlled by the
`opts` argument.
```

<a id="sym-1889623"></a>

## google::protobuf::io::Printer::Validate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 743 · prototype

```
bool google::protobuf::io::Printer::Validate(bool cond,PrintOptions opts,absl::FunctionRef<std::string ()> message)
```

Комментарий исходника

```
This is a private function only so that it can see PrintOptions.
```

<a id="sym-1889624"></a>

## google::protobuf::io::Printer::Validate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 745 · prototype

```
bool google::protobuf::io::Printer::Validate(bool cond,PrintOptions opts,absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889625"></a>

## google::protobuf::io::Printer::ValidateIndexLookupInBounds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 750 · prototype

```
bool google::protobuf::io::Printer::ValidateIndexLookupInBounds(size_t index,size_t current_arg_index,size_t args_len,PrintOptions opts)
```

Комментарий исходника

```
Performs calls to `Validate()` to check that `index < current_arg_index`
and `index < args_len`, producing appropriate log lines if the checks fail,
and crashing if necessary.
```

<a id="sym-1889626"></a>

## google::protobuf::io::Printer::IndentIfAtStart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 754 · prototype

```
void google::protobuf::io::Printer::IndentIfAtStart()
```

Комментарий исходника

```
Prints indentation if `at_start_of_line_` is true.
```

<a id="sym-1889627"></a>

## google::protobuf::io::Printer::PrintCodegenTrace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 757 · prototype

```
void google::protobuf::io::Printer::PrintCodegenTrace(absl::optional<SourceLocation> loc)
```

Комментарий исходника

```
Prints a codegen trace, for the given location in the compiler's source.
```

<a id="sym-1889628"></a>

## google::protobuf::io::Printer::WithDefs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 760 · prototype

```
auto google::protobuf::io::Printer::WithDefs(absl::Span<const Sub> vars,bool allow_callbacks)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889667)

Комментарий исходника

```
The core implementation for "fully-elaborated" variable definitions.
```

<a id="sym-1889629"></a>

## google::protobuf::io::Printer::GetSubstitutionRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 766 · prototype

```
absl::optional<std::pair<size_t,size_t>> google::protobuf::io::Printer::GetSubstitutionRange(absl::string_view varname,PrintOptions opts)
```

Комментарий исходника

```
Returns the start and end of the value that was substituted in place of
the variable `varname` in the last call to PrintImpl() (with
`use_substitution_map` set), if such a variable was substituted exactly
once.
```

<a id="sym-1889630"></a>

## google::protobuf::io::Printer::ValueImpl::ValueImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 849 · prototype

```
google::protobuf::io::Printer::ValueImpl::ValueImpl()
```

Явное объявление · строки 849–849

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889631"></a>

## google::protobuf::io::Printer::ValueImpl::ValueImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 855 · function

```
google::protobuf::io::Printer::ValueImpl::ValueImpl(Value && value)
```

AST · строки 855–860

```
856 Инициализирует — : value(ToStringOrCallback(std::forward<Value>(value), Rank2{}))
857 Если (absl::holds_alternative<Callback>(this->value))
858   Записывает в consume_after значение ";,"
```

<a id="sym-1889632"></a>

## google::protobuf::io::Printer::ValueImpl::ValueImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 864 · function

```
google::protobuf::io::Printer::ValueImpl::ValueImpl(const ValueImpl<that_owned> & that)
```

AST · строки 864–866

```
865 Записывает в *this значение that
```

<a id="sym-1889633"></a>

## google::protobuf::io::Printer::ValueImpl::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 869 · prototype

```
ValueImpl & google::protobuf::io::Printer::ValueImpl::operator =(const ValueImpl<that_owned> & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889634"></a>

## google::protobuf::io::Printer::ValueImpl::AsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 871 · function

```
const StringType * google::protobuf::io::Printer::ValueImpl::AsString() const
```

AST · строки 871–873

```
872 Возвращает absl::get_if<StringType>(&value)
```

<a id="sym-1889635"></a>

## google::protobuf::io::Printer::ValueImpl::AsCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 875 · function

```
const Callback * google::protobuf::io::Printer::ValueImpl::AsCallback() const
```

AST · строки 875–875

```
875 Возвращает absl::get_if<Callback>(&value)
```

<a id="sym-1889636"></a>

## google::protobuf::io::Printer::ValueImpl::ToStringOrCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 894 · prototype

```
StringOrCallback google::protobuf::io::Printer::ValueImpl::ToStringOrCallback(Cb && cb,Rank2)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889640)

Комментарий исходника

```
Dummy template for delayed instantiation, which is required for the
static assert below to kick in only when this function is called when it
shouldn't.

This is done to produce a better error message than the "candidate does
not match" SFINAE errors.
```

<a id="sym-1889637"></a>

## google::protobuf::io::Printer::ValueImpl::ToStringOrCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 898 · function

```
StringOrCallback google::protobuf::io::Printer::ValueImpl::ToStringOrCallback(StringType s,Rank1)
```

AST · строки 898–898

```
898 Возвращает s
```

<a id="sym-1889638"></a>

## google::protobuf::io::Printer::ValueImpl::ToStringOrCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 900 · function

```
StringOrCallback google::protobuf::io::Printer::ValueImpl::ToStringOrCallback(const absl::AlphaNum & s,Rank0)
```

AST · строки 900–902

```
901 Возвращает StringType(s.Piece())
```

<a id="sym-1889639"></a>

## google::protobuf::io::Printer::ValueImpl::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 907 · function

```
Printer::ValueImpl<owned> & google::protobuf::io::Printer::ValueImpl::operator =(const ValueImpl<that_owned> & that)
```

Границы Ctags · строки 907–926

```
911 Если (static_cast<const void*>(this) == static_cast<const void*>(&that))
912   Возвращает *this
915 Операция — using ThatStringType = typename ValueImpl<that_owned>::StringType;
917 Если (auto* str = absl::get_if<ThatStringType>(&that.value))
918   Записывает в value значение StringType(*str)
919 Иначе
920   Записывает в value значение absl::get<Callback>(that.value)
923 Записывает в consume_after значение that.consume_after
924 Записывает в consume_parens_if_empty значение that.consume_parens_if_empty
925 Возвращает *this
```

<a id="sym-1889640"></a>

## google::protobuf::io::Printer::ValueImpl::ToStringOrCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 930 · function

```
StringOrCallback google::protobuf::io::Printer::ValueImpl::ToStringOrCallback(Cb && cb,Rank2)
```

Границы Ctags · строки 930–943

```
932 Возвращает Callback( [cb = std::forward<Cb>(cb), is_called = false]() mutable -> bool { if (is_called) { // Catch whether or not this function is being called recursively. return false; } is_called = true; cb(); is_called = false; return true; })
```

<a id="sym-1889641"></a>

## google::protobuf::io::Printer::ValueImpl::ToStringOrCallback::__anon277f24af0302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 933 · function

```
google::protobuf::io::Printer::ValueImpl::ToStringOrCallback::__anon277f24af0302()
```

Лямбда AST · строки 933–942

```
933 Захват лямбды — [cb = std::forward<Cb>(cb), is_called = false]
934 Если (is_called)
936   Возвращает false
938 Записывает в is_called значение true
939 Вызывает cb()
940 Записывает в is_called значение false
941 Возвращает true
```

<a id="sym-1889642"></a>

## google::protobuf::io::Printer::AnnotationRecord::AnnotationRecord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 960 · function

```
google::protobuf::io::Printer::AnnotationRecord::AnnotationRecord(const String & file_path,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

AST · строки 960–963

```
963 Инициализирует — : file_path(file_path), semantic(semantic)
963 Пустое тело функции.
```

<a id="sym-1889643"></a>

## google::protobuf::io::Printer::AnnotationRecord::AnnotationRecord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 969 · function

```
google::protobuf::io::Printer::AnnotationRecord::AnnotationRecord(const Desc * desc,absl::optional<AnnotationCollector::Semantic> semantic=absl::nullopt)
```

AST · строки 969–974

```
972 Инициализирует — : file_path(desc->file()->name()), semantic(semantic)
973 Вызывает desc->GetLocationPath(&path)
```

<a id="sym-1889644"></a>

## google::protobuf::io::Printer::Sub::Sub

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 980 · function

```
google::protobuf::io::Printer::Sub::Sub(std::string key,Value && value)
```

AST · строки 980–983

```
981 Инициализирует — : key_(std::move(key)), value_(std::forward<Value>(value)), annotation_(absl::nullopt)
983 Пустое тело функции.
```

<a id="sym-1889645"></a>

## google::protobuf::io::Printer::Sub::AnnotatedAs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 985 · function

```
Sub google::protobuf::io::Printer::Sub::AnnotatedAs(AnnotationRecord annotation)
```

AST · строки 985–988

```
986 Записывает в annotation_ значение std::move(annotation)
987 Возвращает std::move(*this)
```

<a id="sym-1889646"></a>

## google::protobuf::io::Printer::Sub::WithSuffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 990 · function

```
Sub google::protobuf::io::Printer::Sub::WithSuffix(std::string sub_suffix)
```

AST · строки 990–993

```
991 Записывает в value_.consume_after значение std::move(sub_suffix)
992 Возвращает std::move(*this)
```

<a id="sym-1889647"></a>

## google::protobuf::io::Printer::Sub::ConditionalFunctionCall

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 995 · function

```
Sub google::protobuf::io::Printer::Sub::ConditionalFunctionCall()
```

AST · строки 995–998

```
996 Записывает в value_.consume_parens_if_empty значение true
997 Возвращает std::move(*this)
```

<a id="sym-1889648"></a>

## google::protobuf::io::Printer::Sub::key

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1000 · function

```
absl::string_view google::protobuf::io::Printer::Sub::key() const
```

AST · строки 1000–1000

```
1000 Возвращает key_
```

<a id="sym-1889649"></a>

## google::protobuf::io::Printer::Sub::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1002 · function

```
absl::string_view google::protobuf::io::Printer::Sub::value() const
```

AST · строки 1002–1007

```
1003 Объявляет — const auto* str = value_.AsString();
1004 Операция — ABSL_CHECK(str != nullptr) << "could not find " << key() << "; found callback instead"
1006 Возвращает *str
```

<a id="sym-1889650"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1018 · function

```
auto google::protobuf::io::Printer::WithVars(const Map * vars)
```

AST · строки 1018–1028

```
1019 Вызывает var_lookups_.emplace_back( [vars](absl::string_view var) -> absl::optional<ValueView> { auto it = vars->find(ToStringKey<Map>(var)); if (it == vars->end()) { return absl::nullopt; } return ValueView(it->second); })
1027 Возвращает absl::MakeCleanup([this] { var_lookups_.pop_back(); })
```

<a id="sym-1889651"></a>

## google::protobuf::io::Printer::WithVars::__anon277f24af0402

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1020 · function

```
absl::optional<ValueView> google::protobuf::io::Printer::WithVars::__anon277f24af0402(absl::string_view var)
```

Лямбда AST · строки 1020–1026

```
1020 Захват лямбды — [vars]
1021 Объявляет — auto it = vars->find(ToStringKey<Map>(var));
1022 Если (it == vars->end())
1023   Возвращает absl::nullopt
1025 Возвращает ValueView(it->second)
```

<a id="sym-1889652"></a>

## google::protobuf::io::Printer::WithVars::__anon277f24af0502

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1027 · function

```
google::protobuf::io::Printer::WithVars::__anon277f24af0502
```

Лямбда AST · строки 1027–1027

```
1027 Захват лямбды — [this]
1027 Вызывает var_lookups_.pop_back()
```

<a id="sym-1889653"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1031 · function

```
auto google::protobuf::io::Printer::WithVars(Map && vars)
```

AST · строки 1031–1042

```
1032 Вызывает var_lookups_.emplace_back( [vars = std::forward<Map>(vars)]( absl::string_view var) -> absl::optional<ValueView> { auto it = vars.find(ToStringKey<Map>(var)); if (it == vars.end()) { return absl::nullopt; } return ValueView(it->second); })
1041 Возвращает absl::MakeCleanup([this] { var_lookups_.pop_back(); })
```

<a id="sym-1889654"></a>

## google::protobuf::io::Printer::WithVars::__anon277f24af0602

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1034 · function

```
absl::optional<ValueView> google::protobuf::io::Printer::WithVars::__anon277f24af0602( absl::string_view var)
```

Лямбда AST · строки 1034–1040

```
1033 Захват лямбды — [vars = std::forward<Map>(vars)]
1035 Объявляет — auto it = vars.find(ToStringKey<Map>(var));
1036 Если (it == vars.end())
1037   Возвращает absl::nullopt
1039 Возвращает ValueView(it->second)
```

<a id="sym-1889655"></a>

## google::protobuf::io::Printer::WithVars::__anon277f24af0702

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1041 · function

```
google::protobuf::io::Printer::WithVars::__anon277f24af0702
```

Лямбда AST · строки 1041–1041

```
1041 Захват лямбды — [this]
1041 Вызывает var_lookups_.pop_back()
```

<a id="sym-1889656"></a>

## google::protobuf::io::Printer::WithAnnotations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1045 · function

```
auto google::protobuf::io::Printer::WithAnnotations(const Map * vars)
```

AST · строки 1045–1055

```
1046 Вызывает annotation_lookups_.emplace_back( [vars](absl::string_view var) -> absl::optional<AnnotationRecord> { auto it = vars->find(ToStringKey<Map>(var)); if (it == vars->end()) { return absl::nullopt; } return AnnotationRecord(it->second); })
1054 Возвращает absl::MakeCleanup([this] { annotation_lookups_.pop_back(); })
```

<a id="sym-1889657"></a>

## google::protobuf::io::Printer::WithAnnotations::__anon277f24af0802

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1047 · function

```
absl::optional<AnnotationRecord> google::protobuf::io::Printer::WithAnnotations::__anon277f24af0802(absl::string_view var)
```

Лямбда AST · строки 1047–1053

```
1047 Захват лямбды — [vars]
1048 Объявляет — auto it = vars->find(ToStringKey<Map>(var));
1049 Если (it == vars->end())
1050   Возвращает absl::nullopt
1052 Возвращает AnnotationRecord(it->second)
```

<a id="sym-1889658"></a>

## google::protobuf::io::Printer::WithAnnotations::__anon277f24af0902

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1054 · function

```
google::protobuf::io::Printer::WithAnnotations::__anon277f24af0902
```

Лямбда AST · строки 1054–1054

```
1054 Захват лямбды — [this]
1054 Вызывает annotation_lookups_.pop_back()
```

<a id="sym-1889659"></a>

## google::protobuf::io::Printer::WithAnnotations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1058 · function

```
auto google::protobuf::io::Printer::WithAnnotations(Map && vars)
```

AST · строки 1058–1069

```
1059 Вызывает annotation_lookups_.emplace_back( [vars = std::forward<Map>(vars)]( absl::string_view var) -> absl::optional<AnnotationRecord> { auto it = vars.find(ToStringKey<Map>(var)); if (it == vars.end()) { return absl::nullopt; } return AnnotationRecord(it->second); })
1068 Возвращает absl::MakeCleanup([this] { annotation_lookups_.pop_back(); })
```

<a id="sym-1889660"></a>

## google::protobuf::io::Printer::WithAnnotations::__anon277f24af0a02

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1061 · function

```
absl::optional<AnnotationRecord> google::protobuf::io::Printer::WithAnnotations::__anon277f24af0a02( absl::string_view var)
```

Лямбда AST · строки 1061–1067

```
1060 Захват лямбды — [vars = std::forward<Map>(vars)]
1062 Объявляет — auto it = vars.find(ToStringKey<Map>(var));
1063 Если (it == vars.end())
1064   Возвращает absl::nullopt
1066 Возвращает AnnotationRecord(it->second)
```

<a id="sym-1889661"></a>

## google::protobuf::io::Printer::WithAnnotations::__anon277f24af0b02

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1068 · function

```
google::protobuf::io::Printer::WithAnnotations::__anon277f24af0b02
```

Лямбда AST · строки 1068–1068

```
1068 Захват лямбды — [this]
1068 Вызывает annotation_lookups_.pop_back()
```

<a id="sym-1889662"></a>

## google::protobuf::io::Printer::Emit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1071 · function

```
void google::protobuf::io::Printer::Emit(absl::string_view format,SourceLocation loc)
```

Передаёт управление Emit с аргументами {}, format, loc. Сам вызов записан как отдельная инструкция.

AST · строки 1071–1073

```
1072 Вызывает Emit({}, format, loc)
```

<a id="sym-1889663"></a>

## google::protobuf::io::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1076 · function

```
void google::protobuf::io::Printer::Print(const Map & vars,absl::string_view text)
```

AST · строки 1076–1084

```
1077 Объявляет — PrintOptions opts;
1078 Записывает в opts.checks_are_debug_only значение true
1079 Записывает в opts.use_substitution_map значение true
1080 Записывает в opts.allow_digit_substitutions значение false
1082 Объявляет — auto pop = WithVars(&vars);
1083 Вызывает PrintImpl(text, {}, opts)
```

<a id="sym-1889664"></a>

## google::protobuf::io::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1087 · function

```
void google::protobuf::io::Printer::Print(absl::string_view text,const Args &...args)
```

AST · строки 1087–1100

```
1088 Операция — static_assert(sizeof...(args) % 2 == 0, "");
1092 Объявляет — absl::string_view vars[] = {args..., ""};
1093 Объявляет — absl::flat_hash_map<absl::string_view, absl::string_view> map;
1094 Вызывает map.reserve(sizeof...(args) / 2)
1095 Цикл — for (size_t i = 0; i < sizeof...(args); i += 2)
1096   Вызывает map.emplace(vars[i], vars[i + 1])
1099 Вызывает Print(map, text)
```

<a id="sym-1889665"></a>

## google::protobuf::io::Printer::Annotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1103 · function

```
void google::protobuf::io::Printer::Annotate(absl::string_view begin_varname,absl::string_view end_varname,const Desc * descriptor,absl::optional<AnnotationCollector::Semantic> semantic)
```

AST · строки 1103–1114

```
1106 Если (options_.annotation_collector == nullptr)
1107   Завершает вызов без значения
1110 Объявляет — std::vector<int> path;
1111 Вызывает descriptor->GetLocationPath(&path)
1112 Вызывает Annotate(begin_varname, end_varname, descriptor->file()->name(), path, semantic)
```

<a id="sym-1889666"></a>

## google::protobuf::io::Printer::FormatInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1117 · function

```
void google::protobuf::io::Printer::FormatInternal(absl::Span<const std::string> args,const Map & vars,absl::string_view format)
```

AST · строки 1117–1125

```
1119 Объявляет — PrintOptions opts;
1120 Записывает в opts.use_curly_brace_substitutions значение true
1121 Записывает в opts.strip_spaces_around_vars значение true
1123 Объявляет — auto pop = WithVars(&vars);
1124 Вызывает PrintImpl(format, args, opts)
```

<a id="sym-1889667"></a>

## google::protobuf::io::Printer::WithDefs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1127 · function

```
auto google::protobuf::io::Printer::WithDefs(absl::Span<const Sub> vars,bool allow_callbacks)
```

AST · строки 1127–1174

```
1129 Объявляет — absl::flat_hash_map<std::string, Value> var_map;
1130 Вызывает var_map.reserve(vars.size())
1132 Объявляет — absl::flat_hash_map<std::string, AnnotationRecord> annotation_map;
1134 Перебор — for (const auto& var : vars)
1135   Операция — ABSL_CHECK(allow_callbacks || var.value_.AsCallback() == nullptr) << "callback arguments are not permitted in this position"
1137   Объявляет — auto result = var_map.insert({var.key_, var.value_});
1138   Операция — ABSL_CHECK(result.second) << "repeated variable in Emit() or WithVars() call: \"" << var.key_ << "\""
1141   Если (var.annotation_.has_value())
1142     Вызывает annotation_map.insert({var.key_, *var.annotation_})
1146 Вызывает var_lookups_.emplace_back([map = std::move(var_map)](absl::string_view var) -> absl::optional<ValueView> { auto it = map.find(var); if (it == map.end()) { return absl::nullopt; } return ValueView(it->second); })
1155 Объявляет — bool has_annotations = !annotation_map.empty();
1156 Если (has_annotations)
1157   Вызывает annotation_lookups_.emplace_back( [map = std::move(annotation_map)]( absl::string_view var) -> absl::optional<AnnotationRecord> { auto it = map.find(var); if (it == map.end()) { return absl::nullopt; } return it->second; })
1168 Возвращает absl::MakeCleanup([this, has_annotations] { var_lookups_.pop_back(); if (has_annotations) { annotation_lookups_.pop_back(); } })
```

<a id="sym-1889668"></a>

## google::protobuf::io::Printer::WithDefs::__anon277f24af0c02

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1147 · function

```
absl::optional<ValueView> google::protobuf::io::Printer::WithDefs::__anon277f24af0c02(absl::string_view var)
```

Лямбда AST · строки 1147–1153

```
1146 Захват лямбды — [map = std::move(var_map)]
1148 Объявляет — auto it = map.find(var);
1149 Если (it == map.end())
1150   Возвращает absl::nullopt
1152 Возвращает ValueView(it->second)
```

<a id="sym-1889669"></a>

## google::protobuf::io::Printer::WithDefs::__anon277f24af0d02

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1159 · function

```
absl::optional<AnnotationRecord> google::protobuf::io::Printer::WithDefs::__anon277f24af0d02( absl::string_view var)
```

Лямбда AST · строки 1159–1165

```
1158 Захват лямбды — [map = std::move(annotation_map)]
1160 Объявляет — auto it = map.find(var);
1161 Если (it == map.end())
1162   Возвращает absl::nullopt
1164 Возвращает it->second
```

<a id="sym-1889670"></a>

## google::protobuf::io::Printer::WithDefs::__anon277f24af0e02

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1168 · function

```
google::protobuf::io::Printer::WithDefs::__anon277f24af0e02
```

Лямбда AST · строки 1168–1173

```
1168 Захват лямбды — [this, has_annotations]
1169 Вызывает var_lookups_.pop_back()
1170 Если (has_annotations)
1171   Вызывает annotation_lookups_.pop_back()
```

<a id="sym-1889671"></a>

## google::protobuf::io::Printer::WithVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/printer.h, строка 1176 · function

```
auto google::protobuf::io::Printer::WithVars(absl::Span<const Sub> vars)
```

Возвращает результат WithDefs с аргументами vars, /*allow_callbacks=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1178

```
1177 Возвращает WithDefs(vars, /*allow_callbacks=*/false)
```

<a id="sym-1889672"></a>

## google::protobuf::io::SimpleDtoa

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/strtod.h, строка 35 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::io::SimpleDtoa(double value)
```

Комментарий исходника

```
----------------------------------------------------------------------
SimpleDtoa()
SimpleFtoa()
Description: converts a double or float to a string which, if
passed to NoLocaleStrtod(), will produce the exact same original double
(except in case of NaN; all NaNs are considered the same value).
We try to keep the string short but it's not guaranteed to be as
short as possible.

Return value: string
----------------------------------------------------------------------
```

<a id="sym-1889673"></a>

## google::protobuf::io::SimpleFtoa

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/strtod.h, строка 36 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::io::SimpleFtoa(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889674"></a>

## google::protobuf::io::NoLocaleStrtod

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/strtod.h, строка 40 · prototype

```
PROTOBUF_EXPORT double google::protobuf::io::NoLocaleStrtod(const char * str,char ** endptr)
```

Комментарий исходника

```
A locale-independent version of the standard strtod(), which always
uses a dot as the decimal separator.
```

<a id="sym-1889675"></a>

## google::protobuf::io::SafeDoubleToFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/strtod.h, строка 45 · prototype

```
PROTOBUF_EXPORT float google::protobuf::io::SafeDoubleToFloat(double value)
```

Комментарий исходника

```
Casts a double value to a float value. If the value is outside of the
representable range of float, it will be converted to positive or negative
infinity.
```

<a id="sym-1889676"></a>

## google::protobuf::io::ErrorCollector::ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 49 · function

```
google::protobuf::io::ErrorCollector::ErrorCollector()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1889677"></a>

## google::protobuf::io::ErrorCollector::ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 50 · prototype

```
google::protobuf::io::ErrorCollector::ErrorCollector(const ErrorCollector &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889678"></a>

## google::protobuf::io::ErrorCollector::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 51 · prototype

```
ErrorCollector & google::protobuf::io::ErrorCollector::operator =(const ErrorCollector &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889679"></a>

## google::protobuf::io::ErrorCollector::~ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 52 · prototype

```
google::protobuf::io::ErrorCollector::~ErrorCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889680"></a>

## google::protobuf::io::ErrorCollector::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 57 · prototype

```
void google::protobuf::io::ErrorCollector::RecordError(int line,ColumnNumber column,absl::string_view message)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889681"></a>

## google::protobuf::io::ErrorCollector::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 64 · function

```
void google::protobuf::io::ErrorCollector::RecordWarning(int line,ColumnNumber column,absl::string_view message)
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1889682"></a>

## google::protobuf::io::Tokenizer::Tokenizer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 81 · prototype

```
google::protobuf::io::Tokenizer::Tokenizer(ZeroCopyInputStream * input,ErrorCollector * error_collector)
```

Комментарий исходника

```
Construct a Tokenizer that reads and tokenizes text from the given
input stream and writes errors to the given error_collector.
The caller keeps ownership of input and error_collector.
```

<a id="sym-1889683"></a>

## google::protobuf::io::Tokenizer::Tokenizer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 82 · prototype

```
google::protobuf::io::Tokenizer::Tokenizer(const Tokenizer &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889684"></a>

## google::protobuf::io::Tokenizer::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 83 · prototype

```
Tokenizer & google::protobuf::io::Tokenizer::operator =(const Tokenizer &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889685"></a>

## google::protobuf::io::Tokenizer::~Tokenizer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 84 · prototype

```
google::protobuf::io::Tokenizer::~Tokenizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889686"></a>

## google::protobuf::io::Tokenizer::current

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 134 · prototype

```
const Token & google::protobuf::io::Tokenizer::current() const
```

Комментарий исходника

```
Get the current token.  This is updated when Next() is called.  Before
the first call to Next(), current() has type TYPE_START and no contents.
```

<a id="sym-1889687"></a>

## google::protobuf::io::Tokenizer::previous

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 138 · prototype

```
const Token & google::protobuf::io::Tokenizer::previous() const
```

Комментарий исходника

```
Return the previous token -- i.e. what current() returned before the
previous call to Next().
```

<a id="sym-1889688"></a>

## google::protobuf::io::Tokenizer::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 142 · prototype

```
bool google::protobuf::io::Tokenizer::Next()
```

Комментарий исходника

```
Advance to the next token.  Returns false if the end of the input is
reached.
```

<a id="sym-1889689"></a>

## google::protobuf::io::Tokenizer::NextWithComments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 187 · prototype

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

<a id="sym-1889690"></a>

## google::protobuf::io::Tokenizer::ParseFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 196 · prototype

```
double google::protobuf::io::Tokenizer::ParseFloat(const std::string & text)
```

Комментарий исходника

```
Parses a TYPE_FLOAT token.  This never fails, so long as the text actually
comes from a TYPE_FLOAT token parsed by Tokenizer.  If it doesn't, the
result is undefined (possibly an assert failure).
```

<a id="sym-1889691"></a>

## google::protobuf::io::Tokenizer::TryParseFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 200 · prototype

```
bool google::protobuf::io::Tokenizer::TryParseFloat(const std::string & text,double * result)
```

Комментарий исходника

```
Parses given text as if it were a TYPE_FLOAT token.  Returns false if the
given text is not actually a valid float literal.
```

<a id="sym-1889692"></a>

## google::protobuf::io::Tokenizer::ParseString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 205 · prototype

```
void google::protobuf::io::Tokenizer::ParseString(const std::string & text,std::string * output)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889725)

Комментарий исходника

```
Parses a TYPE_STRING token.  This never fails, so long as the text actually
comes from a TYPE_STRING token parsed by Tokenizer.  If it doesn't, the
result is undefined (possibly an assert failure).
```

<a id="sym-1889693"></a>

## google::protobuf::io::Tokenizer::ParseStringAppend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 208 · prototype

```
void google::protobuf::io::Tokenizer::ParseStringAppend(const std::string & text,std::string * output)
```

Комментарий исходника

```
Identical to ParseString, but appends to output.
```

<a id="sym-1889694"></a>

## google::protobuf::io::Tokenizer::ParseInteger

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 215 · prototype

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

<a id="sym-1889695"></a>

## google::protobuf::io::Tokenizer::set_allow_f_after_float

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 224 · function

```
void google::protobuf::io::Tokenizer::set_allow_f_after_float(bool value)
```

Выполняет присваивание allow_f_after_float_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в allow_f_after_float_ значение value
```

<a id="sym-1889696"></a>

## google::protobuf::io::Tokenizer::set_comment_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 236 · function

```
void google::protobuf::io::Tokenizer::set_comment_style(CommentStyle style)
```

Выполняет присваивание comment_style_ из style. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–236

```
236 Записывает в comment_style_ значение style
```

<a id="sym-1889697"></a>

## google::protobuf::io::Tokenizer::set_require_space_after_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 240 · function

```
void google::protobuf::io::Tokenizer::set_require_space_after_number(bool require)
```

Выполняет присваивание require_space_after_number_ из require. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–242

```
241 Записывает в require_space_after_number_ значение require
```

<a id="sym-1889698"></a>

## google::protobuf::io::Tokenizer::set_allow_multiline_strings

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 246 · function

```
void google::protobuf::io::Tokenizer::set_allow_multiline_strings(bool allow)
```

Выполняет присваивание allow_multiline_strings_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–248

```
247 Записывает в allow_multiline_strings_ значение allow
```

<a id="sym-1889699"></a>

## google::protobuf::io::Tokenizer::report_whitespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 252 · prototype

```
bool google::protobuf::io::Tokenizer::report_whitespace() const
```

Комментарий исходника

```
If true, whitespace tokens are reported by Next().
Note: `set_report_whitespace(false)` implies `set_report_newlines(false)`.
```

<a id="sym-1889700"></a>

## google::protobuf::io::Tokenizer::set_report_whitespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 253 · prototype

```
void google::protobuf::io::Tokenizer::set_report_whitespace(bool report)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889701"></a>

## google::protobuf::io::Tokenizer::report_newlines

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 257 · prototype

```
bool google::protobuf::io::Tokenizer::report_newlines() const
```

Комментарий исходника

```
If true, newline tokens are reported by Next().
Note: `set_report_newlines(true)` implies `set_report_whitespace(true)`.
```

<a id="sym-1889702"></a>

## google::protobuf::io::Tokenizer::set_report_newlines

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 258 · prototype

```
void google::protobuf::io::Tokenizer::set_report_newlines(bool report)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889703"></a>

## google::protobuf::io::Tokenizer::IsIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 261 · prototype

```
bool google::protobuf::io::Tokenizer::IsIdentifier(const std::string & text)
```

Комментарий исходника

```
External helper: validate an identifier.
```

<a id="sym-1889704"></a>

## google::protobuf::io::Tokenizer::NextChar

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 305 · prototype

```
void google::protobuf::io::Tokenizer::NextChar()
```

Комментарий исходника

```
Consume this character and advance to the next one.
```

<a id="sym-1889705"></a>

## google::protobuf::io::Tokenizer::Refresh

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 308 · prototype

```
void google::protobuf::io::Tokenizer::Refresh()
```

Комментарий исходника

```
Read a new buffer from the input.
```

<a id="sym-1889706"></a>

## google::protobuf::io::Tokenizer::RecordTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 310 · prototype

```
void google::protobuf::io::Tokenizer::RecordTo(std::string * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889707"></a>

## google::protobuf::io::Tokenizer::StopRecording

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 311 · prototype

```
void google::protobuf::io::Tokenizer::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889708"></a>

## google::protobuf::io::Tokenizer::StartToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 315 · prototype

```
void google::protobuf::io::Tokenizer::StartToken()
```

Комментарий исходника

```
Called when the current character is the first character of a new
token (not including whitespace or comments).
```

<a id="sym-1889709"></a>

## google::protobuf::io::Tokenizer::EndToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 319 · prototype

```
void google::protobuf::io::Tokenizer::EndToken()
```

Комментарий исходника

```
Called when the current character is the first character after the
end of the last token.  After this returns, current_.text will
contain all text consumed since StartToken() was called.
```

<a id="sym-1889710"></a>

## google::protobuf::io::Tokenizer::AddError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 322 · function

```
void google::protobuf::io::Tokenizer::AddError(const std::string & message)
```

Передаёт управление error_collector_->RecordError с аргументами line_, column_, message. Сам вызов записан как отдельная инструкция.

AST · строки 322–324

```
323 Вызывает error_collector_->RecordError(line_, column_, message)
```

<a id="sym-1889711"></a>

## google::protobuf::io::Tokenizer::ConsumeString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 334 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeString(char delimiter)
```

Комментарий исходника

```
Read and consume a string, ending when the given delimiter is
consumed.
```

<a id="sym-1889712"></a>

## google::protobuf::io::Tokenizer::ConsumeNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 342 · prototype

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

<a id="sym-1889713"></a>

## google::protobuf::io::Tokenizer::ConsumeLineComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 345 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeLineComment(std::string * content)
```

Комментарий исходника

```
Consume the rest of a line.
```

<a id="sym-1889714"></a>

## google::protobuf::io::Tokenizer::ConsumeBlockComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 347 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeBlockComment(std::string * content)
```

Комментарий исходника

```
Consume until "*/".
```

<a id="sym-1889715"></a>

## google::protobuf::io::Tokenizer::TryConsumeCommentStart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 366 · prototype

```
NextCommentStatus google::protobuf::io::Tokenizer::TryConsumeCommentStart()
```

Комментарий исходника

```
If we're at the start of a new comment, consume it and return what kind
of comment it is.
```

<a id="sym-1889716"></a>

## google::protobuf::io::Tokenizer::TryConsumeWhitespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 370 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeWhitespace()
```

Комментарий исходника

```
If we're looking at a TYPE_WHITESPACE token and `report_whitespace_` is
true, consume it and return true.
```

<a id="sym-1889717"></a>

## google::protobuf::io::Tokenizer::TryConsumeNewline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 374 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeNewline()
```

Комментарий исходника

```
If we're looking at a TYPE_NEWLINE token and `report_newlines_` is true,
consume it and return true.
```

<a id="sym-1889718"></a>

## google::protobuf::io::Tokenizer::LookingAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 387 · prototype

```
bool google::protobuf::io::Tokenizer::LookingAt()
```

Комментарий исходника

```
Returns true if the current character is of the given character
class, but does not consume anything.
```

<a id="sym-1889719"></a>

## google::protobuf::io::Tokenizer::TryConsumeOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 393 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsumeOne()
```

Комментарий исходника

```
If the current character is in the given class, consume it and return
true.  Otherwise return false.
e.g. TryConsumeOne<Letter>()
```

<a id="sym-1889720"></a>

## google::protobuf::io::Tokenizer::TryConsume

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 396 · prototype

```
bool google::protobuf::io::Tokenizer::TryConsume(char c)
```

Комментарий исходника

```
Like above, but try to consume the specific character indicated.
```

<a id="sym-1889721"></a>

## google::protobuf::io::Tokenizer::ConsumeZeroOrMore

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 400 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeZeroOrMore()
```

Комментарий исходника

```
Consume zero or more of the given character class.
```

<a id="sym-1889722"></a>

## google::protobuf::io::Tokenizer::ConsumeOneOrMore

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 406 · prototype

```
void google::protobuf::io::Tokenizer::ConsumeOneOrMore(const char * error)
```

Комментарий исходника

```
Consume one or more of the given character class or log the given
error message.
e.g. ConsumeOneOrMore<Digit>("Expected digits.");
```

<a id="sym-1889723"></a>

## google::protobuf::io::Tokenizer::current

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 410 · function

```
const Tokenizer::Token & google::protobuf::io::Tokenizer::current() const
```

Границы Ctags · строки 410–410

```
410 Возвращает current_
```

<a id="sym-1889724"></a>

## google::protobuf::io::Tokenizer::previous

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 412 · function

```
const Tokenizer::Token & google::protobuf::io::Tokenizer::previous() const
```

Границы Ctags · строки 412–412

```
412 Возвращает previous_
```

<a id="sym-1889725"></a>

## google::protobuf::io::Tokenizer::ParseString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/tokenizer.h, строка 414 · function

```
void google::protobuf::io::Tokenizer::ParseString(const std::string & text,std::string * output)
```

AST · строки 414–418

```
416 Вызывает output->clear()
417 Вызывает ParseStringAppend(text, output)
```

<a id="sym-1889726"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 27 · function

```
google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink(io::ZeroCopyOutputStream * stream)
```

AST · строки 27–28

```
28 Инициализирует — : stream_(stream)
28 Пустое тело функции.
```

<a id="sym-1889727"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 29 · prototype

```
google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink(const ZeroCopyStreamByteSink &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889728"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 30 · prototype

```
ZeroCopyStreamByteSink & google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::operator =(const ZeroCopyStreamByteSink &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889729"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::~ZeroCopyStreamByteSink

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 32 · function

```
google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::~ZeroCopyStreamByteSink()
```

AST · строки 32–36

```
33 Если (buffer_size_ > 0)
34   Вызывает stream_->BackUp(buffer_size_)
```

<a id="sym-1889730"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::Append

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 38 · prototype

```
void google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::Append(const char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-1890.md#sym-1889731)

<a id="sym-1889731"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 39 · function

```
void google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::Write(absl::string_view str)
```

AST · строки 39–39

```
39 Вызывает Append(str.data(), str.size())
```

<a id="sym-1889732"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::bytes_written

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 41 · function

```
size_t google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::bytes_written()
```

AST · строки 41–41

```
41 Возвращает bytes_written_
```

<a id="sym-1889733"></a>

## google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::failed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_sink.h, строка 42 · function

```
bool google::protobuf::io::zc_sink_internal::ZeroCopyStreamByteSink::failed()
```

AST · строки 42–42

```
42 Возвращает failed_
```

<a id="sym-1889734"></a>

## google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 103 · prototype

```
google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889735"></a>

## google::protobuf::io::ZeroCopyInputStream::~ZeroCopyInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 104 · prototype

```
google::protobuf::io::ZeroCopyInputStream::~ZeroCopyInputStream()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889736"></a>

## google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 106 · prototype

```
google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream(const ZeroCopyInputStream &)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889737"></a>

## google::protobuf::io::ZeroCopyInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 107 · prototype

```
ZeroCopyInputStream & google::protobuf::io::ZeroCopyInputStream::operator =(const ZeroCopyInputStream &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889738"></a>

## google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 108 · prototype

```
google::protobuf::io::ZeroCopyInputStream::ZeroCopyInputStream(ZeroCopyInputStream &&)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889739"></a>

## google::protobuf::io::ZeroCopyInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 109 · prototype

```
ZeroCopyInputStream & google::protobuf::io::ZeroCopyInputStream::operator =(ZeroCopyInputStream &&)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889740"></a>

## google::protobuf::io::ZeroCopyInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 127 · prototype

```
bool google::protobuf::io::ZeroCopyInputStream::Next(const void ** data,int * size)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889741"></a>

## google::protobuf::io::ZeroCopyInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 145 · prototype

```
void google::protobuf::io::ZeroCopyInputStream::BackUp(int count)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889742"></a>

## google::protobuf::io::ZeroCopyInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 155 · prototype

```
bool google::protobuf::io::ZeroCopyInputStream::Skip(int count)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889743"></a>

## google::protobuf::io::ZeroCopyInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 158 · prototype

```
int64_t google::protobuf::io::ZeroCopyInputStream::ByteCount() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889744"></a>

## google::protobuf::io::ZeroCopyInputStream::ReadCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 170 · prototype

```
bool google::protobuf::io::ZeroCopyInputStream::ReadCord(absl::Cord * cord,int count)
```

Комментарий исходника

```
Read the next `count` bytes and append it to the given Cord.

In the case of a read error, the method reads as much data as possible into
the cord before returning false. The default implementation iterates over
the buffers and appends up to `count` bytes of data into `cord` using the
`absl::CordBuffer` API.

Some streams may implement this in a way that avoids copying by sharing or
reference counting existing data managed by the stream implementation.
```

<a id="sym-1889745"></a>

## google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 178 · function

```
google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1889746"></a>

## google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 179 · prototype

```
google::protobuf::io::ZeroCopyOutputStream::ZeroCopyOutputStream(const ZeroCopyOutputStream &)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889747"></a>

## google::protobuf::io::ZeroCopyOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 180 · prototype

```
ZeroCopyOutputStream & google::protobuf::io::ZeroCopyOutputStream::operator =(const ZeroCopyOutputStream &)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889748"></a>

## google::protobuf::io::ZeroCopyOutputStream::~ZeroCopyOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 181 · function

```
google::protobuf::io::ZeroCopyOutputStream::~ZeroCopyOutputStream()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1889749"></a>

## google::protobuf::io::ZeroCopyOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 203 · prototype

```
bool google::protobuf::io::ZeroCopyOutputStream::Next(void ** data,int * size)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889750"></a>

## google::protobuf::io::ZeroCopyOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 228 · prototype

```
void google::protobuf::io::ZeroCopyOutputStream::BackUp(int count)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889751"></a>

## google::protobuf::io::ZeroCopyOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 231 · prototype

```
int64_t google::protobuf::io::ZeroCopyOutputStream::ByteCount() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889752"></a>

## google::protobuf::io::ZeroCopyOutputStream::WriteAliasedRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 240 · prototype

```
bool google::protobuf::io::ZeroCopyOutputStream::WriteAliasedRaw(const void * data,int size)
```

Комментарий исходника

```
Write a given chunk of data to the output.  Some output streams may
implement this in a way that avoids copying. Check AllowsAliasing() before
calling WriteAliasedRaw(). It will ABSL_CHECK fail if WriteAliasedRaw() is
called on a stream that does not allow aliasing.

NOTE: It is caller's responsibility to ensure that the chunk of memory
remains live until all of the data has been consumed from the stream.
```

<a id="sym-1889753"></a>

## google::protobuf::io::ZeroCopyOutputStream::AllowsAliasing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 241 · function

```
bool google::protobuf::io::ZeroCopyOutputStream::AllowsAliasing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–241

```
241 Возвращает false
```

<a id="sym-1889754"></a>

## google::protobuf::io::ZeroCopyOutputStream::WriteCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream.h, строка 250 · prototype

```
bool google::protobuf::io::ZeroCopyOutputStream::WriteCord(const absl::Cord & cord)
```

Комментарий исходника

```
Writes the given Cord to the output.

The default implementation iterates over all Cord chunks copying all cord
data into the buffer(s) returned by the stream's `Next()` method.

Some streams may implement this in a way that avoids copying the cord
data by copying and managing a copy of the provided cord instead.
```

<a id="sym-1889755"></a>

## google::protobuf::io::FileInputStream::FileInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 48 · prototype

```
google::protobuf::io::FileInputStream::FileInputStream(int file_descriptor,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that reads from the given Unix file descriptor.
If a block_size is given, it specifies the number of bytes that
should be read and returned with each call to Next().  Otherwise,
a reasonable default is used.
```

<a id="sym-1889756"></a>

## google::protobuf::io::FileInputStream::FileInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 49 · prototype

```
google::protobuf::io::FileInputStream::FileInputStream(const FileInputStream &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889757"></a>

## google::protobuf::io::FileInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 50 · prototype

```
FileInputStream & google::protobuf::io::FileInputStream::operator =(const FileInputStream &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889758"></a>

## google::protobuf::io::FileInputStream::Close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 55 · prototype

```
bool google::protobuf::io::FileInputStream::Close()
```

Комментарий исходника

```
Flushes any buffers and closes the underlying file.  Returns false if
an error occurs during the process; use GetErrno() to examine the error.
Even if an error occurs, the file descriptor is closed when this returns.
```

<a id="sym-1889759"></a>

## google::protobuf::io::FileInputStream::SetCloseOnDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 62 · function

```
void google::protobuf::io::FileInputStream::SetCloseOnDelete(bool value)
```

Передаёт управление copying_input_.SetCloseOnDelete с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает copying_input_.SetCloseOnDelete(value)
```

<a id="sym-1889760"></a>

## google::protobuf::io::FileInputStream::GetErrno

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 68 · function

```
int google::protobuf::io::FileInputStream::GetErrno() const
```

Возвращает результат copying_input_.GetErrno без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает copying_input_.GetErrno()
```

<a id="sym-1889761"></a>

## google::protobuf::io::FileInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 71 · prototype

```
bool google::protobuf::io::FileInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889762"></a>

## google::protobuf::io::FileInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 72 · prototype

```
void google::protobuf::io::FileInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889763"></a>

## google::protobuf::io::FileInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 73 · prototype

```
bool google::protobuf::io::FileInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889764"></a>

## google::protobuf::io::FileInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 74 · prototype

```
int64_t google::protobuf::io::FileInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889765"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::CopyingFileInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 80 · prototype

```
google::protobuf::io::FileInputStream::CopyingFileInputStream::CopyingFileInputStream(int file_descriptor)
```

Вхождение вызова · строки 80–80

```
80 В теле другой функции вызывается CopyingFileInputStream(int file_descriptor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889766"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::CopyingFileInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 81 · prototype

```
google::protobuf::io::FileInputStream::CopyingFileInputStream::CopyingFileInputStream(const CopyingFileInputStream &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889767"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 82 · prototype

```
CopyingFileInputStream & google::protobuf::io::FileInputStream::CopyingFileInputStream::operator =(const CopyingFileInputStream &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889768"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::Close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 85 · prototype

```
bool google::protobuf::io::FileInputStream::CopyingFileInputStream::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889769"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::SetCloseOnDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 86 · function

```
void google::protobuf::io::FileInputStream::CopyingFileInputStream::SetCloseOnDelete(bool value)
```

Выполняет присваивание close_on_delete_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в close_on_delete_ значение value
```

<a id="sym-1889770"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::GetErrno

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 87 · function

```
int google::protobuf::io::FileInputStream::CopyingFileInputStream::GetErrno() const
```

AST · строки 87–87

```
87 Возвращает errno_
```

<a id="sym-1889771"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::Read

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 90 · prototype

```
int google::protobuf::io::FileInputStream::CopyingFileInputStream::Read(void * buffer,int size)
```

Комментарий исходника

```
implements CopyingInputStream ---------------------------------
```

<a id="sym-1889772"></a>

## google::protobuf::io::FileInputStream::CopyingFileInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 91 · prototype

```
int google::protobuf::io::FileInputStream::CopyingFileInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889773"></a>

## google::protobuf::io::FileOutputStream::FileOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 127 · prototype

```
google::protobuf::io::FileOutputStream::FileOutputStream(int file_descriptor,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that writes to the given Unix file descriptor.
If a block_size is given, it specifies the size of the buffers
that should be returned by Next().  Otherwise, a reasonable default
is used.
```

<a id="sym-1889774"></a>

## google::protobuf::io::FileOutputStream::FileOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 128 · prototype

```
google::protobuf::io::FileOutputStream::FileOutputStream(const FileOutputStream &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889775"></a>

## google::protobuf::io::FileOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 129 · prototype

```
FileOutputStream & google::protobuf::io::FileOutputStream::operator =(const FileOutputStream &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889776"></a>

## google::protobuf::io::FileOutputStream::Close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 136 · prototype

```
bool google::protobuf::io::FileOutputStream::Close()
```

Комментарий исходника

```
Flushes any buffers and closes the underlying file.  Returns false if
an error occurs during the process; use GetErrno() to examine the error.
Even if an error occurs, the file descriptor is closed when this returns.
```

<a id="sym-1889777"></a>

## google::protobuf::io::FileOutputStream::SetCloseOnDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 143 · function

```
void google::protobuf::io::FileOutputStream::SetCloseOnDelete(bool value)
```

Передаёт управление copying_output_.SetCloseOnDelete с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает copying_output_.SetCloseOnDelete(value)
```

<a id="sym-1889778"></a>

## google::protobuf::io::FileOutputStream::GetErrno

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 149 · function

```
int google::protobuf::io::FileOutputStream::GetErrno() const
```

Возвращает результат copying_output_.GetErrno без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает copying_output_.GetErrno()
```

<a id="sym-1889779"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::CopyingFileOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 155 · prototype

```
google::protobuf::io::FileOutputStream::CopyingFileOutputStream::CopyingFileOutputStream(int file_descriptor)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается CopyingFileOutputStream(int file_descriptor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889780"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::CopyingFileOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 156 · prototype

```
google::protobuf::io::FileOutputStream::CopyingFileOutputStream::CopyingFileOutputStream(const CopyingFileOutputStream &)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889781"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 157 · prototype

```
CopyingFileOutputStream & google::protobuf::io::FileOutputStream::CopyingFileOutputStream::operator =(const CopyingFileOutputStream &)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889782"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::Close

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 160 · prototype

```
bool google::protobuf::io::FileOutputStream::CopyingFileOutputStream::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1889783"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::SetCloseOnDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 161 · function

```
void google::protobuf::io::FileOutputStream::CopyingFileOutputStream::SetCloseOnDelete(bool value)
```

Выполняет присваивание close_on_delete_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в close_on_delete_ значение value
```

<a id="sym-1889784"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::GetErrno

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 162 · function

```
int google::protobuf::io::FileOutputStream::CopyingFileOutputStream::GetErrno() const
```

AST · строки 162–162

```
162 Возвращает errno_
```

<a id="sym-1889785"></a>

## google::protobuf::io::FileOutputStream::CopyingFileOutputStream::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 165 · prototype

```
bool google::protobuf::io::FileOutputStream::CopyingFileOutputStream::Write(const void * buffer,int size)
```

Комментарий исходника

```
implements CopyingOutputStream --------------------------------
```

<a id="sym-1889786"></a>

## google::protobuf::io::IstreamInputStream::IstreamInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 192 · prototype

```
google::protobuf::io::IstreamInputStream::IstreamInputStream(std::istream * stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that reads from the given C++ istream.
If a block_size is given, it specifies the number of bytes that
should be read and returned with each call to Next().  Otherwise,
a reasonable default is used.
```

<a id="sym-1889787"></a>

## google::protobuf::io::IstreamInputStream::IstreamInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 193 · prototype

```
google::protobuf::io::IstreamInputStream::IstreamInputStream(const IstreamInputStream &)
```

Явное объявление · строки 193–193

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889788"></a>

## google::protobuf::io::IstreamInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 194 · prototype

```
IstreamInputStream & google::protobuf::io::IstreamInputStream::operator =(const IstreamInputStream &)
```

Явное объявление · строки 194–194

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889789"></a>

## google::protobuf::io::IstreamInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 197 · prototype

```
bool google::protobuf::io::IstreamInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889790"></a>

## google::protobuf::io::IstreamInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 198 · prototype

```
void google::protobuf::io::IstreamInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889791"></a>

## google::protobuf::io::IstreamInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 199 · prototype

```
bool google::protobuf::io::IstreamInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889792"></a>

## google::protobuf::io::IstreamInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 200 · prototype

```
int64_t google::protobuf::io::IstreamInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889793"></a>

## google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::CopyingIstreamInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 206 · prototype

```
google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::CopyingIstreamInputStream(std::istream * input)
```

Вхождение вызова · строки 206–206

```
206 В теле другой функции вызывается CopyingIstreamInputStream(std::istream* input). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889794"></a>

## google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::CopyingIstreamInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 207 · prototype

```
google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::CopyingIstreamInputStream(const CopyingIstreamInputStream &)
```

Явное объявление · строки 207–207

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889795"></a>

## google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 208 · prototype

```
CopyingIstreamInputStream & google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::operator =(const CopyingIstreamInputStream &)
```

Явное объявление · строки 208–208

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889796"></a>

## google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::Read

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 213 · prototype

```
int google::protobuf::io::IstreamInputStream::CopyingIstreamInputStream::Read(void * buffer,int size)
```

Комментарий исходника

```
implements CopyingInputStream ---------------------------------
```

<a id="sym-1889797"></a>

## google::protobuf::io::OstreamOutputStream::OstreamOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 237 · prototype

```
google::protobuf::io::OstreamOutputStream::OstreamOutputStream(std::ostream * stream,int block_size=-1)
```

Комментарий исходника

```
Creates a stream that writes to the given C++ ostream.
If a block_size is given, it specifies the size of the buffers
that should be returned by Next().  Otherwise, a reasonable default
is used.
```

<a id="sym-1889798"></a>

## google::protobuf::io::OstreamOutputStream::OstreamOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 238 · prototype

```
google::protobuf::io::OstreamOutputStream::OstreamOutputStream(const OstreamOutputStream &)
```

Явное объявление · строки 238–238

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889799"></a>

## google::protobuf::io::OstreamOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 239 · prototype

```
OstreamOutputStream & google::protobuf::io::OstreamOutputStream::operator =(const OstreamOutputStream &)
```

Явное объявление · строки 239–239

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889800"></a>

## google::protobuf::io::OstreamOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 243 · prototype

```
bool google::protobuf::io::OstreamOutputStream::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-1889801"></a>

## google::protobuf::io::OstreamOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 244 · prototype

```
void google::protobuf::io::OstreamOutputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889802"></a>

## google::protobuf::io::OstreamOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 245 · prototype

```
int64_t google::protobuf::io::OstreamOutputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889803"></a>

## google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::CopyingOstreamOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 251 · prototype

```
google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::CopyingOstreamOutputStream(std::ostream * output)
```

Вхождение вызова · строки 251–251

```
251 В теле другой функции вызывается CopyingOstreamOutputStream(std::ostream* output). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889804"></a>

## google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::CopyingOstreamOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 252 · prototype

```
google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::CopyingOstreamOutputStream(const CopyingOstreamOutputStream &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889805"></a>

## google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 253 · prototype

```
CopyingOstreamOutputStream & google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::operator =(const CopyingOstreamOutputStream &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889806"></a>

## google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 258 · prototype

```
bool google::protobuf::io::OstreamOutputStream::CopyingOstreamOutputStream::Write(const void * buffer,int size)
```

Комментарий исходника

```
implements CopyingOutputStream --------------------------------
```

<a id="sym-1889807"></a>

## google::protobuf::io::ConcatenatingInputStream::ConcatenatingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 283 · prototype

```
google::protobuf::io::ConcatenatingInputStream::ConcatenatingInputStream(ZeroCopyInputStream * const streams[],int count)
```

Комментарий исходника

```
All streams passed in as well as the array itself must remain valid
until the ConcatenatingInputStream is destroyed.
```

<a id="sym-1889808"></a>

## google::protobuf::io::ConcatenatingInputStream::ConcatenatingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 284 · prototype

```
google::protobuf::io::ConcatenatingInputStream::ConcatenatingInputStream(const ConcatenatingInputStream &)
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889809"></a>

## google::protobuf::io::ConcatenatingInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 285 · prototype

```
ConcatenatingInputStream & google::protobuf::io::ConcatenatingInputStream::operator =(const ConcatenatingInputStream &)
```

Явное объявление · строки 285–285

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889810"></a>

## google::protobuf::io::ConcatenatingInputStream::~ConcatenatingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 286 · prototype

```
google::protobuf::io::ConcatenatingInputStream::~ConcatenatingInputStream()
```

Явное объявление · строки 286–286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889811"></a>

## google::protobuf::io::ConcatenatingInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 289 · prototype

```
bool google::protobuf::io::ConcatenatingInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889812"></a>

## google::protobuf::io::ConcatenatingInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 290 · prototype

```
void google::protobuf::io::ConcatenatingInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889813"></a>

## google::protobuf::io::ConcatenatingInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 291 · prototype

```
bool google::protobuf::io::ConcatenatingInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889814"></a>

## google::protobuf::io::ConcatenatingInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl.h, строка 292 · prototype

```
int64_t google::protobuf::io::ConcatenatingInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889815"></a>

## google::protobuf::io::ArrayInputStream::ArrayInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 58 · prototype

```
google::protobuf::io::ArrayInputStream::ArrayInputStream(const void * data,int size,int block_size=-1)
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

<a id="sym-1889816"></a>

## google::protobuf::io::ArrayInputStream::~ArrayInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 59 · prototype

```
google::protobuf::io::ArrayInputStream::~ArrayInputStream()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889817"></a>

## google::protobuf::io::ArrayInputStream::ArrayInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 62 · prototype

```
google::protobuf::io::ArrayInputStream::ArrayInputStream(const ArrayInputStream &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889818"></a>

## google::protobuf::io::ArrayInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 63 · prototype

```
ArrayInputStream & google::protobuf::io::ArrayInputStream::operator =(const ArrayInputStream &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889819"></a>

## google::protobuf::io::ArrayInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 66 · prototype

```
bool google::protobuf::io::ArrayInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889820"></a>

## google::protobuf::io::ArrayInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 67 · prototype

```
void google::protobuf::io::ArrayInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889821"></a>

## google::protobuf::io::ArrayInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 68 · prototype

```
bool google::protobuf::io::ArrayInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889822"></a>

## google::protobuf::io::ArrayInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 69 · prototype

```
int64_t google::protobuf::io::ArrayInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889823"></a>

## google::protobuf::io::ArrayOutputStream::ArrayOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 94 · prototype

```
google::protobuf::io::ArrayOutputStream::ArrayOutputStream(void * data,int size,int block_size=-1)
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

<a id="sym-1889824"></a>

## google::protobuf::io::ArrayOutputStream::~ArrayOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 95 · prototype

```
google::protobuf::io::ArrayOutputStream::~ArrayOutputStream()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889825"></a>

## google::protobuf::io::ArrayOutputStream::ArrayOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 98 · prototype

```
google::protobuf::io::ArrayOutputStream::ArrayOutputStream(const ArrayOutputStream &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889826"></a>

## google::protobuf::io::ArrayOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 99 · prototype

```
ArrayOutputStream & google::protobuf::io::ArrayOutputStream::operator =(const ArrayOutputStream &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889827"></a>

## google::protobuf::io::ArrayOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 102 · prototype

```
bool google::protobuf::io::ArrayOutputStream::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-1889828"></a>

## google::protobuf::io::ArrayOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 103 · prototype

```
void google::protobuf::io::ArrayOutputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889829"></a>

## google::protobuf::io::ArrayOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 104 · prototype

```
int64_t google::protobuf::io::ArrayOutputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889830"></a>

## google::protobuf::io::StringOutputStream::StringOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 130 · prototype

```
google::protobuf::io::StringOutputStream::StringOutputStream(std::string * target)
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

<a id="sym-1889831"></a>

## google::protobuf::io::StringOutputStream::~StringOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 131 · prototype

```
google::protobuf::io::StringOutputStream::~StringOutputStream()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1889832"></a>

## google::protobuf::io::StringOutputStream::StringOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 134 · prototype

```
google::protobuf::io::StringOutputStream::StringOutputStream(const StringOutputStream &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889833"></a>

## google::protobuf::io::StringOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 135 · prototype

```
StringOutputStream & google::protobuf::io::StringOutputStream::operator =(const StringOutputStream &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889834"></a>

## google::protobuf::io::StringOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 138 · prototype

```
bool google::protobuf::io::StringOutputStream::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-1889835"></a>

## google::protobuf::io::StringOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 139 · prototype

```
void google::protobuf::io::StringOutputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889836"></a>

## google::protobuf::io::StringOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 140 · prototype

```
int64_t google::protobuf::io::StringOutputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889837"></a>

## google::protobuf::io::CopyingInputStream::~CopyingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 167 · function

```
google::protobuf::io::CopyingInputStream::~CopyingInputStream()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1889838"></a>

## google::protobuf::io::CopyingInputStream::Read

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 173 · prototype

```
int google::protobuf::io::CopyingInputStream::Read(void * buffer,int size)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889839"></a>

## google::protobuf::io::CopyingInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 181 · prototype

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

<a id="sym-1889840"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::CopyingInputStreamAdaptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 198 · prototype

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

<a id="sym-1889841"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::CopyingInputStreamAdaptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 203 · prototype

```
google::protobuf::io::CopyingInputStreamAdaptor::CopyingInputStreamAdaptor(const CopyingInputStreamAdaptor &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889842"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 204 · prototype

```
CopyingInputStreamAdaptor & google::protobuf::io::CopyingInputStreamAdaptor::operator =(const CopyingInputStreamAdaptor &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889843"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::SetOwnsCopyingStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 208 · function

```
void google::protobuf::io::CopyingInputStreamAdaptor::SetOwnsCopyingStream(bool value)
```

Выполняет присваивание owns_copying_stream_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в owns_copying_stream_ значение value
```

<a id="sym-1889844"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 211 · prototype

```
bool google::protobuf::io::CopyingInputStreamAdaptor::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889845"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 212 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889846"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 213 · prototype

```
bool google::protobuf::io::CopyingInputStreamAdaptor::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889847"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 214 · prototype

```
int64_t google::protobuf::io::CopyingInputStreamAdaptor::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889848"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::AllocateBufferIfNeeded

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 218 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::AllocateBufferIfNeeded()
```

Комментарий исходника

```
Insures that buffer_ is not NULL.
```

<a id="sym-1889849"></a>

## google::protobuf::io::CopyingInputStreamAdaptor::FreeBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 220 · prototype

```
void google::protobuf::io::CopyingInputStreamAdaptor::FreeBuffer()
```

Комментарий исходника

```
Frees the buffer and resets buffer_used_.
```

<a id="sym-1889850"></a>

## google::protobuf::io::CopyingOutputStream::~CopyingOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 263 · function

```
google::protobuf::io::CopyingOutputStream::~CopyingOutputStream()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1889851"></a>

## google::protobuf::io::CopyingOutputStream::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 267 · prototype

```
bool google::protobuf::io::CopyingOutputStream::Write(const void * buffer,int size)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1889852"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::CopyingOutputStreamAdaptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 283 · prototype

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

<a id="sym-1889853"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::CopyingOutputStreamAdaptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 288 · prototype

```
google::protobuf::io::CopyingOutputStreamAdaptor::CopyingOutputStreamAdaptor(const CopyingOutputStreamAdaptor &)
```

Явное объявление · строки 288–288

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889854"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 289 · prototype

```
CopyingOutputStreamAdaptor & google::protobuf::io::CopyingOutputStreamAdaptor::operator =(const CopyingOutputStreamAdaptor &)
```

Явное объявление · строки 289–289

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889855"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::Flush

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 294 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::Flush()
```

Комментарий исходника

```
Writes all pending data to the underlying stream.  Returns false if a
write error occurred on the underlying stream.  (The underlying
stream itself is not necessarily flushed.)
```

<a id="sym-1889856"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::SetOwnsCopyingStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 298 · function

```
void google::protobuf::io::CopyingOutputStreamAdaptor::SetOwnsCopyingStream(bool value)
```

Выполняет присваивание owns_copying_stream_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–298

```
298 Записывает в owns_copying_stream_ значение value
```

<a id="sym-1889857"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 301 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::Next(void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyOutputStream ---------------------------------
```

<a id="sym-1889858"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 302 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889859"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 303 · prototype

```
int64_t google::protobuf::io::CopyingOutputStreamAdaptor::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889860"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::WriteAliasedRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 304 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::WriteAliasedRaw(const void * data,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889861"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::AllowsAliasing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 305 · function

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::AllowsAliasing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-1889862"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::WriteCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 306 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::WriteCord(const absl::Cord & cord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889863"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::WriteBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 310 · prototype

```
bool google::protobuf::io::CopyingOutputStreamAdaptor::WriteBuffer()
```

Комментарий исходника

```
Write the current buffer, if it is present.
```

<a id="sym-1889864"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::AllocateBufferIfNeeded

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 312 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::AllocateBufferIfNeeded()
```

Комментарий исходника

```
Insures that buffer_ is not NULL.
```

<a id="sym-1889865"></a>

## google::protobuf::io::CopyingOutputStreamAdaptor::FreeBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 314 · prototype

```
void google::protobuf::io::CopyingOutputStreamAdaptor::FreeBuffer()
```

Комментарий исходника

```
Frees the buffer.
```

<a id="sym-1889866"></a>

## google::protobuf::io::LimitingInputStream::LimitingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 344 · prototype

```
google::protobuf::io::LimitingInputStream::LimitingInputStream(ZeroCopyInputStream * input,int64_t limit)
```

Вхождение вызова · строки 344–344

```
344 В теле другой функции вызывается LimitingInputStream(ZeroCopyInputStream* input, int64_t limit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1889867"></a>

## google::protobuf::io::LimitingInputStream::LimitingInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 348 · prototype

```
google::protobuf::io::LimitingInputStream::LimitingInputStream(const LimitingInputStream &)
```

Явное объявление · строки 348–348

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889868"></a>

## google::protobuf::io::LimitingInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 349 · prototype

```
LimitingInputStream & google::protobuf::io::LimitingInputStream::operator =(const LimitingInputStream &)
```

Явное объявление · строки 349–349

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889869"></a>

## google::protobuf::io::LimitingInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 352 · prototype

```
bool google::protobuf::io::LimitingInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889870"></a>

## google::protobuf::io::LimitingInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 353 · prototype

```
void google::protobuf::io::LimitingInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889871"></a>

## google::protobuf::io::LimitingInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 354 · prototype

```
bool google::protobuf::io::LimitingInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889872"></a>

## google::protobuf::io::LimitingInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 355 · prototype

```
int64_t google::protobuf::io::LimitingInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889873"></a>

## google::protobuf::io::LimitingInputStream::ReadCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 356 · prototype

```
bool google::protobuf::io::LimitingInputStream::ReadCord(absl::Cord * cord,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889874"></a>

## google::protobuf::io::CordInputStream::CordInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 377 · prototype

```
google::protobuf::io::CordInputStream::CordInputStream(const absl::Cord * cord ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Комментарий исходника

```
Creates an InputStream that reads from the given Cord. `cord` must
not be null and must outlive this CordInputStream instance. `cord` must
not be modified while this instance is actively being used: any change
to `cord` will lead to undefined behavior on any subsequent call into
this instance.
```

<a id="sym-1889875"></a>

## google::protobuf::io::CordInputStream::CordInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 382 · prototype

```
google::protobuf::io::CordInputStream::CordInputStream(const CordInputStream &)
```

Явное объявление · строки 382–382

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889876"></a>

## google::protobuf::io::CordInputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 383 · prototype

```
CordInputStream & google::protobuf::io::CordInputStream::operator =(const CordInputStream &)
```

Явное объявление · строки 383–383

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889877"></a>

## google::protobuf::io::CordInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 386 · prototype

```
bool google::protobuf::io::CordInputStream::Next(const void ** data,int * size)
```

Комментарий исходника

```
implements ZeroCopyInputStream ----------------------------------
```

<a id="sym-1889878"></a>

## google::protobuf::io::CordInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 387 · prototype

```
void google::protobuf::io::CordInputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889879"></a>

## google::protobuf::io::CordInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 388 · prototype

```
bool google::protobuf::io::CordInputStream::Skip(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889880"></a>

## google::protobuf::io::CordInputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 389 · prototype

```
int64_t google::protobuf::io::CordInputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889881"></a>

## google::protobuf::io::CordInputStream::ReadCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 390 · prototype

```
bool google::protobuf::io::CordInputStream::ReadCord(absl::Cord * cord,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889882"></a>

## google::protobuf::io::CordInputStream::NextChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 396 · prototype

```
bool google::protobuf::io::CordInputStream::NextChunk(size_t skip)
```

Комментарий исходника

```
Moves `it_` to the next available chunk skipping `skip` extra bytes
and updates the chunk data pointers.
```

<a id="sym-1889883"></a>

## google::protobuf::io::CordInputStream::LoadChunkData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 401 · prototype

```
bool google::protobuf::io::CordInputStream::LoadChunkData()
```

Комментарий исходника

```
Updates the current chunk data context `data_`, `size_` and `available_`.
If `bytes_remaining_` is zero, sets `size_` and `available_` to zero.
Returns true if more data is available, false otherwise.
```

<a id="sym-1889884"></a>

## google::protobuf::io::CordOutputStream::CordOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 422 · prototype

```
google::protobuf::io::CordOutputStream::CordOutputStream(size_t size_hint=0)
```

Комментарий исходника

```
Creates an OutputStream streaming serialized data into a Cord. `size_hint`,
if given, is the expected total size of the resulting Cord. This is a hint
only, used for optimization. Callers can obtain the generated Cord value by
invoking `Consume()`.
```

<a id="sym-1889885"></a>

## google::protobuf::io::CordOutputStream::CordOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 441 · prototype

```
google::protobuf::io::CordOutputStream::CordOutputStream(absl::Cord cord,size_t size_hint=0)
```

Комментарий исходника

```
Creates an OutputStream with an initial Cord value. This constructor can be
used by applications wanting to directly append serialization data to a
given cord. In such cases, donating the existing value as in:

CordOutputStream stream(std::move(cord));
message.SerializeToZeroCopyStream(&stream);
cord = std::move(stream.Consume());

is more efficient then appending the serialized cord in application code:

CordOutputStream stream;
message.SerializeToZeroCopyStream(&stream);
cord.Append(stream.Consume());

The former allows `CordOutputStream` to utilize pre-existing privately
owned Cord buffers from the donated cord where the latter does not, which
may lead to more memory usage when serialuzing data into existing cords.
```

<a id="sym-1889886"></a>

## google::protobuf::io::CordOutputStream::CordOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 450 · prototype

```
google::protobuf::io::CordOutputStream::CordOutputStream(absl::Cord cord,absl::CordBuffer buffer,size_t size_hint=0)
```

Комментарий исходника

```
Creates an OutputStream with an initial Cord value and initial buffer.
This donates both the preexisting cord in `cord`, as well as any
pre-existing data and additional capacity in `buffer`.
This function is mainly intended to be used in internal serialization logic
using eager buffer initialization in EpsCopyOutputStream.
The donated buffer can be empty, partially empty or full: the outputstream
will DTRT in all cases and preserve any pre-existing data.
```

<a id="sym-1889887"></a>

## google::protobuf::io::CordOutputStream::CordOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 456 · prototype

```
google::protobuf::io::CordOutputStream::CordOutputStream(absl::CordBuffer buffer,size_t size_hint=0)
```

Комментарий исходника

```
Creates an OutputStream with an initial buffer.
This method is logically identical to, but more efficient than:
`CordOutputStream(absl::Cord(), std::move(buffer), size_hint)`
```

<a id="sym-1889888"></a>

## google::protobuf::io::CordOutputStream::CordOutputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 459 · prototype

```
google::protobuf::io::CordOutputStream::CordOutputStream(const CordOutputStream &)
```

Явное объявление · строки 459–459

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1889889"></a>

## google::protobuf::io::CordOutputStream::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 460 · prototype

```
CordOutputStream & google::protobuf::io::CordOutputStream::operator =(const CordOutputStream &)
```

Явное объявление · строки 460–460

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1889890"></a>

## google::protobuf::io::CordOutputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 463 · prototype

```
bool google::protobuf::io::CordOutputStream::Next(void ** data,int * size)
```

Комментарий исходника

```
implements `ZeroCopyOutputStream` ---------------------------------
```

<a id="sym-1889891"></a>

## google::protobuf::io::CordOutputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 464 · prototype

```
void google::protobuf::io::CordOutputStream::BackUp(int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889892"></a>

## google::protobuf::io::CordOutputStream::ByteCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 465 · prototype

```
int64_t google::protobuf::io::CordOutputStream::ByteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1889893"></a>

## google::protobuf::io::CordOutputStream::WriteCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 466 · prototype

```
bool google::protobuf::io::CordOutputStream::WriteCord(const absl::Cord & cord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1889894"></a>

## google::protobuf::io::CordOutputStream::Consume

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 478 · prototype

```
absl::Cord google::protobuf::io::CordOutputStream::Consume()
```

Комментарий исходника

```
Consumes the serialized data as a cord value. `Consume()` internally
flushes any pending state 'as if' BackUp(0) was called. While a final call
to BackUp() is generally required by the `ZeroCopyOutputStream` contract,
applications using `CordOutputStream` directly can call `Consume()` without
a preceding call to `BackUp()`.

While it will rarely be useful in practice (and especially in the presence
of size hints) an instance is safe to be used after a call to `Consume()`.
The only logical change in state is that all serialized data is extracted,
and any new serialization calls will serialize into new cord data.
```

<a id="sym-1889895"></a>

## google::protobuf::io::mutable_string_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 499 · function

```
char * google::protobuf::io::mutable_string_data(std::string * s)
```

AST · строки 499–501

```
500 Возвращает &(*s)[0]
```

<a id="sym-1889896"></a>

## google::protobuf::io::as_string_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/io/zero_copy_stream_impl_lite.h, строка 507 · function

```
std::pair<char *,bool> google::protobuf::io::as_string_data(std::string * s)
```

AST · строки 507–510

```
508 Объявляет — char* p = mutable_string_data(s);
509 Возвращает std::make_pair(p, true)
```

<a id="sym-1889897"></a>

## google::protobuf::json_internal::ClassifyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 58 · function

```
MessageType google::protobuf::json_internal::ClassifyMessage(absl::string_view name)
```

AST · строки 58–120

```
59 Объявляет — constexpr absl::string_view kWellKnownPkg = "google.protobuf.";
60 Если (!absl::StartsWith(name, kWellKnownPkg))
61   Возвращает MessageType::kNotWellKnown
63 Записывает в name значение name.substr(kWellKnownPkg.size())
65 Выбор ветви — switch (name.size())
66   Ветка 3
67     Если (name == "Any")
68       Возвращает MessageType::kAny
70     Выходит из ближайшего цикла или switch — break;
71   Ветка 5
72     Если (name == "Value")
73       Возвращает MessageType::kValue
75     Выходит из ближайшего цикла или switch — break;
76   Ветка 6
77     Если (name == "Struct")
78       Возвращает MessageType::kStruct
80     Выходит из ближайшего цикла или switch — break;
81   Ветка 8
82     Если (name == "Duration")
83       Возвращает MessageType::kDuration
85     Выходит из ближайшего цикла или switch — break;
86   Ветка 9
87     Если (name == "BoolValue")
88       Возвращает MessageType::kWrapper
90     Если (name == "NullValue")
91       Возвращает MessageType::kNull
93     Если (name == "ListValue")
94       Возвращает MessageType::kList
96     Если (name == "Timestamp")
97       Возвращает MessageType::kTimestamp
99     Если (name == "FieldMask")
100       Возвращает MessageType::kFieldMask
102     Выходит из ближайшего цикла или switch — break;
103   Ветка 10
104     Если (name == "BytesValue" || name == "FloatValue" || name == "Int32Value" || name == "Int64Value")
106       Возвращает MessageType::kWrapper
108     Выходит из ближайшего цикла или switch — break;
109   Ветка 11
110     Если (name == "DoubleValue" || name == "StringValue" || name == "UInt32Value" || name == "UInt64Value")
112       Возвращает MessageType::kWrapper
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Выходит из ближайшего цикла или switch — break;
119 Возвращает MessageType::kNotWellKnown
```

<a id="sym-1889898"></a>

## google::protobuf::json_internal::Proto2Descriptor::TypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 145 · function

```
absl::string_view google::protobuf::json_internal::Proto2Descriptor::TypeName(const Desc & d)
```

Возвращает результат d.full_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает d.full_name()
```

<a id="sym-1889899"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 147 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto2Descriptor::FieldByNumber(const Desc & d,int32_t number)
```

AST · строки 147–152

```
148 Если (const auto* field = d.FindFieldByNumber(number))
149   Возвращает field
151 Возвращает absl::nullopt
```

<a id="sym-1889900"></a>

## google::protobuf::json_internal::Proto2Descriptor::MustHaveField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 154 · function

```
Field google::protobuf::json_internal::Proto2Descriptor::MustHaveField(const Desc & d,int32_t number,JsonLocation::SourceLocation loc=JsonLocation::SourceLocation::current ())
```

AST · строки 154–167

```
157 Объявляет — auto f = FieldByNumber(d, number);
158 Если (!f.has_value())
159   Операция — ABSL_LOG(FATAL) << absl::StrFormat( "%s has, by definition, a field numbered %d, but it could not " "be " "looked up; this is a bug", TypeName(d), number)
166 Возвращает *f
```

<a id="sym-1889901"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 169 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto2Descriptor::FieldByName(const Desc & d,absl::string_view name)
```

AST · строки 169–187

```
171 Если (const auto* field = d.FindFieldByCamelcaseName(name))
172   Возвращает field
175 Если (const auto* field = d.FindFieldByName(name))
176   Возвращает field
179 Цикл — for (int i = 0; i < d.field_count(); ++i)
180   Объявляет — const auto* field = d.field(i);
181   Если (field->has_json_name() && field->json_name() == name)
182     Возвращает field
186 Возвращает absl::nullopt
```

<a id="sym-1889902"></a>

## google::protobuf::json_internal::Proto2Descriptor::KeyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 189 · function

```
Field google::protobuf::json_internal::Proto2Descriptor::KeyField(const Desc & d)
```

Возвращает результат d.map_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает d.map_key()
```

<a id="sym-1889903"></a>

## google::protobuf::json_internal::Proto2Descriptor::ValueField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 191 · function

```
Field google::protobuf::json_internal::Proto2Descriptor::ValueField(const Desc & d)
```

Возвращает результат d.map_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает d.map_value()
```

<a id="sym-1889904"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 193 · function

```
size_t google::protobuf::json_internal::Proto2Descriptor::FieldCount(const Desc & d)
```

Возвращает результат d.field_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает d.field_count()
```

<a id="sym-1889905"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldByIndex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 195 · function

```
Field google::protobuf::json_internal::Proto2Descriptor::FieldByIndex(const Desc & d,size_t idx)
```

Возвращает результат d.field с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает d.field(idx)
```

<a id="sym-1889906"></a>

## google::protobuf::json_internal::Proto2Descriptor::ExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 197 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto2Descriptor::ExtensionByName(const Desc & d,absl::string_view name)
```

AST · строки 197–204

```
199 Объявляет — auto* field = d.file()->pool()->FindExtensionByName(name);
200 Если (field == nullptr)
201   Возвращает absl::nullopt
203 Возвращает field
```

<a id="sym-1889907"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 208 · function

```
absl::string_view google::protobuf::json_internal::Proto2Descriptor::FieldName(Field f)
```

Возвращает результат f->name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает f->name()
```

<a id="sym-1889908"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldJsonName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 209 · function

```
absl::string_view google::protobuf::json_internal::Proto2Descriptor::FieldJsonName(Field f)
```

AST · строки 209–211

```
210 Возвращает f->has_json_name() ? f->json_name() : f->camelcase_name()
```

<a id="sym-1889909"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 212 · function

```
absl::string_view google::protobuf::json_internal::Proto2Descriptor::FieldFullName(Field f)
```

Возвращает результат f->full_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает f->full_name()
```

<a id="sym-1889910"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 214 · function

```
absl::string_view google::protobuf::json_internal::Proto2Descriptor::FieldTypeName(Field f)
```

AST · строки 214–222

```
215 Если (f->type() == FieldDescriptor::TYPE_MESSAGE)
216   Возвращает f->message_type()->full_name()
218 Если (f->type() == FieldDescriptor::TYPE_ENUM)
219   Возвращает f->enum_type()->full_name()
221 Возвращает ""
```

<a id="sym-1889911"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 224 · function

```
FieldDescriptor::Type google::protobuf::json_internal::Proto2Descriptor::FieldType(Field f)
```

Возвращает результат f->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает f->type()
```

<a id="sym-1889912"></a>

## google::protobuf::json_internal::Proto2Descriptor::FieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 226 · function

```
int32_t google::protobuf::json_internal::Proto2Descriptor::FieldNumber(Field f)
```

Возвращает результат f->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает f->number()
```

<a id="sym-1889913"></a>

## google::protobuf::json_internal::Proto2Descriptor::Is32Bit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 228 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::Is32Bit(Field f)
```

AST · строки 228–238

```
229 Выбор ветви — switch (f->cpp_type())
230   Ветка FieldDescriptor::CPPTYPE_UINT32
231   Ветка FieldDescriptor::CPPTYPE_INT32
232   Ветка FieldDescriptor::CPPTYPE_ENUM
233   Ветка FieldDescriptor::CPPTYPE_FLOAT
234     Возвращает true
235   Ветка default
236     Возвращает false
```

<a id="sym-1889914"></a>

## google::protobuf::json_internal::Proto2Descriptor::ContainingType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 240 · function

```
const Desc & google::protobuf::json_internal::Proto2Descriptor::ContainingType(Field f)
```

Границы Ctags · строки 240–240

```
240 Возвращает *f->containing_type()
```

<a id="sym-1889915"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 242 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsMap(Field f)
```

Возвращает результат f->is_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает f->is_map()
```

<a id="sym-1889916"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 244 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsRepeated(Field f)
```

Возвращает результат f->is_repeated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает f->is_repeated()
```

<a id="sym-1889917"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsExplicitPresence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 246 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsExplicitPresence(Field f)
```

Возвращает результат f->has_presence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает f->has_presence()
```

<a id="sym-1889918"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsImplicitPresence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 248 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsImplicitPresence(Field f)
```

AST · строки 248–250

```
249 Возвращает !f->is_repeated() && !f->has_presence()
```

<a id="sym-1889919"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 252 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsExtension(Field f)
```

Возвращает результат f->is_extension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает f->is_extension()
```

<a id="sym-1889920"></a>

## google::protobuf::json_internal::Proto2Descriptor::IsOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 254 · function

```
bool google::protobuf::json_internal::Proto2Descriptor::IsOneof(Field f)
```

AST · строки 254–254

```
254 Возвращает f->containing_oneof() != nullptr
```

<a id="sym-1889921"></a>

## google::protobuf::json_internal::Proto2Descriptor::EnumNumberByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 256 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::Proto2Descriptor::EnumNumberByName(Field f,absl::string_view name,bool case_insensitive)
```

AST · строки 256–276

```
259 Если (case_insensitive)
260   Цикл — for (int i = 0; i < f->enum_type()->value_count(); ++i)
261     Объявляет — const auto* ev = f->enum_type()->value(i);
262     Если (absl::EqualsIgnoreCase(name, ev->name()))
263       Возвращает ev->number()
266   Возвращает absl::InvalidArgumentError( absl::StrFormat("unknown enum value: '%s'", name))
270 Если (const auto* ev = f->enum_type()->FindValueByName(name))
271   Возвращает ev->number()
274 Возвращает absl::InvalidArgumentError( absl::StrFormat("unknown enum value: '%s'", name))
```

<a id="sym-1889922"></a>

## google::protobuf::json_internal::Proto2Descriptor::EnumNameByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 278 · function

```
absl::StatusOr<std::string> google::protobuf::json_internal::Proto2Descriptor::EnumNameByNumber(Field f,int32_t number)
```

AST · строки 278–284

```
279 Если (const auto* ev = f->enum_type()->FindValueByNumber(number))
280   Возвращает std::string(ev->name())
282 Возвращает absl::InvalidArgumentError( absl::StrFormat("unknown enum number: '%d'", number))
```

<a id="sym-1889923"></a>

## google::protobuf::json_internal::Proto2Descriptor::WithFieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 292 · function

```
absl::Status google::protobuf::json_internal::Proto2Descriptor::WithFieldType(Field f,F body)
```

AST · строки 292–294

```
293 Возвращает body(*f->message_type())
```

<a id="sym-1889924"></a>

## google::protobuf::json_internal::Proto2Descriptor::WithDynamicType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 298 · function

```
absl::Status google::protobuf::json_internal::Proto2Descriptor::WithDynamicType(const Desc & desc,const std::string & type_url,F body)
```

AST · строки 298–317

```
300 Объявляет — size_t slash = type_url.rfind('/');
301 Если (slash == absl::string_view::npos || slash == 0)
302   Возвращает absl::InvalidArgumentError(absl::StrCat( "@type must contain at least one / and a nonempty host; got: ", type_url))
306 Объявляет — absl::string_view type_name(type_url);
307 Записывает в type_name значение type_name.substr(slash + 1)
309 Объявляет — const Descriptor* dyn_desc = desc.file()->pool()->FindMessageTypeByName(type_name);
311 Если (dyn_desc == nullptr)
312   Возвращает absl::InvalidArgumentError( absl::StrFormat("could not find @type '%s'", type_url))
316 Возвращает body(*dyn_desc)
```

<a id="sym-1889925"></a>

## google::protobuf::json_internal::Proto3Type::TypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 328 · function

```
absl::string_view google::protobuf::json_internal::Proto3Type::TypeName(const Desc & d)
```

AST · строки 328–328

```
328 Возвращает d.proto().name()
```

<a id="sym-1889926"></a>

## google::protobuf::json_internal::Proto3Type::FieldByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 330 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto3Type::FieldByNumber(const Desc & d,int32_t number)
```

AST · строки 330–333

```
331 Объявляет — const auto* f = d.FindField(number);
332 Возвращает f == nullptr ? absl::nullopt : absl::make_optional(f)
```

<a id="sym-1889927"></a>

## google::protobuf::json_internal::Proto3Type::MustHaveField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 335 · function

```
Field google::protobuf::json_internal::Proto3Type::MustHaveField(const Desc & d,int32_t number,JsonLocation::SourceLocation loc=JsonLocation::SourceLocation::current ())
```

AST · строки 335–348

```
338 Объявляет — auto f = FieldByNumber(d, number);
339 Если (!f.has_value())
340   Операция — ABSL_LOG(FATAL) << absl::StrFormat( "%s has, by definition, a field numbered %d, but it could not " "be " "looked up; this is a bug", TypeName(d), number)
347 Возвращает *f
```

<a id="sym-1889928"></a>

## google::protobuf::json_internal::Proto3Type::FieldByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 350 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto3Type::FieldByName(const Desc & d,absl::string_view name)
```

AST · строки 350–354

```
352 Объявляет — const auto* f = d.FindField(name);
353 Возвращает f == nullptr ? absl::nullopt : absl::make_optional(f)
```

<a id="sym-1889929"></a>

## google::protobuf::json_internal::Proto3Type::KeyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 356 · function

```
Field google::protobuf::json_internal::Proto3Type::KeyField(const Desc & d)
```

AST · строки 356–356

```
356 Возвращает &d.FieldsByIndex()[0]
```

<a id="sym-1889930"></a>

## google::protobuf::json_internal::Proto3Type::ValueField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 358 · function

```
Field google::protobuf::json_internal::Proto3Type::ValueField(const Desc & d)
```

AST · строки 358–358

```
358 Возвращает &d.FieldsByIndex()[1]
```

<a id="sym-1889931"></a>

## google::protobuf::json_internal::Proto3Type::FieldCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 360 · function

```
size_t google::protobuf::json_internal::Proto3Type::FieldCount(const Desc & d)
```

AST · строки 360–360

```
360 Возвращает d.proto().fields_size()
```

<a id="sym-1889932"></a>

## google::protobuf::json_internal::Proto3Type::FieldByIndex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 362 · function

```
Field google::protobuf::json_internal::Proto3Type::FieldByIndex(const Desc & d,size_t idx)
```

AST · строки 362–364

```
363 Возвращает &d.FieldsByIndex()[idx]
```

<a id="sym-1889933"></a>

## google::protobuf::json_internal::Proto3Type::ExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 366 · function

```
absl::optional<Field> google::protobuf::json_internal::Proto3Type::ExtensionByName(const Desc & d,absl::string_view name)
```

AST · строки 366–371

```
370 Возвращает absl::nullopt
```

<a id="sym-1889934"></a>

## google::protobuf::json_internal::Proto3Type::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 375 · function

```
absl::string_view google::protobuf::json_internal::Proto3Type::FieldName(Field f)
```

AST · строки 375–375

```
375 Возвращает f->proto().name()
```

<a id="sym-1889935"></a>

## google::protobuf::json_internal::Proto3Type::FieldJsonName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 376 · function

```
absl::string_view google::protobuf::json_internal::Proto3Type::FieldJsonName(Field f)
```

AST · строки 376–378

```
377 Возвращает f->proto().json_name()
```

<a id="sym-1889936"></a>

## google::protobuf::json_internal::Proto3Type::FieldFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 379 · function

```
absl::string_view google::protobuf::json_internal::Proto3Type::FieldFullName(Field f)
```

AST · строки 379–379

```
379 Возвращает f->proto().name()
```

<a id="sym-1889937"></a>

## google::protobuf::json_internal::Proto3Type::FieldTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 381 · function

```
absl::string_view google::protobuf::json_internal::Proto3Type::FieldTypeName(Field f)
```

AST · строки 381–388

```
382 Объявляет — absl::string_view url = f->proto().type_url();
386 Объявляет — size_t slash = url.rfind('/');
387 Возвращает url.substr(slash + 1)
```

<a id="sym-1889938"></a>

## google::protobuf::json_internal::Proto3Type::FieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 390 · function

```
FieldDescriptor::Type google::protobuf::json_internal::Proto3Type::FieldType(Field f)
```

AST · строки 390–394

```
393 Возвращает static_cast<FieldDescriptor::Type>(f->proto().kind())
```

<a id="sym-1889939"></a>

## google::protobuf::json_internal::Proto3Type::FieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 396 · function

```
int32_t google::protobuf::json_internal::Proto3Type::FieldNumber(Field f)
```

AST · строки 396–396

```
396 Возвращает f->proto().number()
```

<a id="sym-1889940"></a>

## google::protobuf::json_internal::Proto3Type::Is32Bit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 398 · function

```
bool google::protobuf::json_internal::Proto3Type::Is32Bit(Field f)
```

AST · строки 398–410

```
399 Выбор ветви — switch (f->proto().kind())
400   Ветка google::protobuf::Field::TYPE_INT32
401   Ветка google::protobuf::Field::TYPE_SINT32
402   Ветка google::protobuf::Field::TYPE_UINT32
403   Ветка google::protobuf::Field::TYPE_FIXED32
404   Ветка google::protobuf::Field::TYPE_SFIXED32
405   Ветка google::protobuf::Field::TYPE_FLOAT
406     Возвращает true
407   Ветка default
408     Возвращает false
```

<a id="sym-1889941"></a>

## google::protobuf::json_internal::Proto3Type::ContainingType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 412 · function

```
const Desc & google::protobuf::json_internal::Proto3Type::ContainingType(Field f)
```

Возвращает результат f->parent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 412–412

```
412 Возвращает f->parent()
```

<a id="sym-1889942"></a>

## google::protobuf::json_internal::Proto3Type::IsMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 413 · function

```
bool google::protobuf::json_internal::Proto3Type::IsMap(Field f)
```

AST · строки 413–426

```
414 Если (f->proto().kind() != google::protobuf::Field::TYPE_MESSAGE)
415   Возвращает false
418 Объявляет — bool value = false;
419 Операция — (void)WithFieldType(f, [&value](const Desc& desc) { value = absl::c_any_of(desc.proto().options(), [&](auto& option) { return option.name() == "map_entry"; }); return absl::OkStatus(); })
425 Возвращает value
```

<a id="sym-1889943"></a>

## google::protobuf::json_internal::Proto3Type::IsMap::__anon16ac32ae0102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 419 · function

```
google::protobuf::json_internal::Proto3Type::IsMap::__anon16ac32ae0102(const Desc& desc)
```

Лямбда AST · строки 419–424

```
419 Захват лямбды — [&value]
420 Записывает в value значение absl::c_any_of(desc.proto().options(), [&](auto& option) { return option.name() == "map_entry"; })
423 Возвращает absl::OkStatus()
```

<a id="sym-1889944"></a>

## google::protobuf::json_internal::Proto3Type::IsMap::__anon16ac32ae0102::__anon16ac32ae0202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 420 · function

```
google::protobuf::json_internal::Proto3Type::IsMap::__anon16ac32ae0102::__anon16ac32ae0202(auto& option)
```

Лямбда AST · строки 420–422

```
420 Захват лямбды — [&]
421 Возвращает option.name() == "map_entry"
```

<a id="sym-1889945"></a>

## google::protobuf::json_internal::Proto3Type::IsRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 428 · function

```
bool google::protobuf::json_internal::Proto3Type::IsRepeated(Field f)
```

AST · строки 428–431

```
429 Возвращает f->proto().cardinality() == google::protobuf::Field::CARDINALITY_REPEATED
```

<a id="sym-1889946"></a>

## google::protobuf::json_internal::Proto3Type::IsExplicitPresence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 433 · function

```
bool google::protobuf::json_internal::Proto3Type::IsExplicitPresence(Field f)
```

AST · строки 433–449

```
440 Если (f->parent().proto().syntax() == google::protobuf::SYNTAX_PROTO3)
441   Возвращает f->proto().oneof_index() != 0 || (f->proto().kind() == google::protobuf::Field::TYPE_MESSAGE && !IsRepeated(f))
446 Возвращает f->proto().cardinality() == google::protobuf::Field::CARDINALITY_OPTIONAL || google::protobuf::Field::CARDINALITY_REQUIRED
```

<a id="sym-1889947"></a>

## google::protobuf::json_internal::Proto3Type::IsImplicitPresence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 451 · function

```
bool google::protobuf::json_internal::Proto3Type::IsImplicitPresence(Field f)
```

AST · строки 451–453

```
452 Возвращает !IsRepeated(f) && !IsExplicitPresence(f)
```

<a id="sym-1889948"></a>

## google::protobuf::json_internal::Proto3Type::IsExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 455 · function

```
bool google::protobuf::json_internal::Proto3Type::IsExtension(Field f)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 455–455

```
455 Возвращает false
```

<a id="sym-1889949"></a>

## google::protobuf::json_internal::Proto3Type::IsOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 457 · function

```
bool google::protobuf::json_internal::Proto3Type::IsOneof(Field f)
```

AST · строки 457–457

```
457 Возвращает f->proto().oneof_index() != 0
```

<a id="sym-1889950"></a>

## google::protobuf::json_internal::Proto3Type::EnumNumberByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 459 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::Proto3Type::EnumNumberByName(Field f,absl::string_view name,bool case_insensitive)
```

AST · строки 459–477

```
462 Объявляет — auto e = f->EnumType();
463 Вызывает RETURN_IF_ERROR(e.status())
465 Перебор — for (const auto& ev : (**e).proto().enumvalue())
466   Если (case_insensitive)
468     Если (absl::EqualsIgnoreCase(ev.name(), name))
469       Возвращает ev.number()
471   Иначе
471     Если (ev.name() == name)
472       Возвращает ev.number()
475 Возвращает absl::InvalidArgumentError( absl::StrFormat("unknown enum value: '%s'", name))
```

<a id="sym-1889951"></a>

## google::protobuf::json_internal::Proto3Type::EnumNameByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 479 · function

```
absl::StatusOr<std::string> google::protobuf::json_internal::Proto3Type::EnumNameByNumber(Field f,int32_t number)
```

AST · строки 479–490

```
480 Объявляет — auto e = f->EnumType();
481 Вызывает RETURN_IF_ERROR(e.status())
483 Перебор — for (const auto& ev : (**e).proto().enumvalue())
484   Если (ev.number() == number)
485     Возвращает ev.name()
488 Возвращает absl::InvalidArgumentError( absl::StrFormat("unknown enum number: '%d'", number))
```

<a id="sym-1889952"></a>

## google::protobuf::json_internal::Proto3Type::WithFieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 493 · function

```
absl::Status google::protobuf::json_internal::Proto3Type::WithFieldType(Field f,F body)
```

AST · строки 493–497

```
494 Объявляет — auto m = f->MessageType();
495 Вызывает RETURN_IF_ERROR(m.status())
496 Возвращает body(**m)
```

<a id="sym-1889953"></a>

## google::protobuf::json_internal::Proto3Type::WithDynamicType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/descriptor_traits.h, строка 500 · function

```
absl::Status google::protobuf::json_internal::Proto3Type::WithDynamicType(const Desc & desc,const std::string & type_url,F body)
```

AST · строки 500–505

```
502 Объявляет — auto dyn_desc = desc.pool()->FindMessage(type_url);
503 Вызывает RETURN_IF_ERROR(dyn_desc.status())
504 Возвращает body(**dyn_desc)
```

<a id="sym-1889954"></a>

## google::protobuf::json_internal::JsonLocation::SourceLocation::current

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 66 · function

```
SourceLocation google::protobuf::json_internal::JsonLocation::SourceLocation::current()
```

AST · строки 66–66

```
66 Возвращает {}
```

<a id="sym-1889955"></a>

## google::protobuf::json_internal::JsonLocation::Invalid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 76 · prototype

```
absl::Status google::protobuf::json_internal::JsonLocation::Invalid(absl::string_view message,SourceLocation sl=SourceLocation::current ()) const
```

Комментарий исходника

```
Creates an absl::InvalidArgumentError with line/column information.
```

<a id="sym-1889956"></a>

## google::protobuf::json_internal::JsonLexer::JsonLexer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 101 · function

```
google::protobuf::json_internal::JsonLexer::JsonLexer(io::ZeroCopyInputStream * stream,const ParseOptions & options,MessagePath * path=nullptr,JsonLocation start={})
```

AST · строки 101–105

```
103 Инициализирует — : stream_(stream), options_(options), json_loc_(start), path_(path)
104 Записывает в json_loc_.path значение path_
```

<a id="sym-1889957"></a>

## google::protobuf::json_internal::JsonLexer::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 107 · function

```
const ParseOptions & google::protobuf::json_internal::JsonLexer::options() const
```

Границы Ctags · строки 107–107

```
107 Возвращает options_
```

<a id="sym-1889958"></a>

## google::protobuf::json_internal::JsonLexer::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 109 · function

```
const MessagePath & google::protobuf::json_internal::JsonLexer::path() const
```

Границы Ctags · строки 109–109

```
109 Возвращает *path_
```

<a id="sym-1889959"></a>

## google::protobuf::json_internal::JsonLexer::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 110 · function

```
MessagePath & google::protobuf::json_internal::JsonLexer::path()
```

Границы Ctags · строки 110–110

```
110 Возвращает *path_
```

<a id="sym-1889960"></a>

## google::protobuf::json_internal::JsonLexer::Invalid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 113 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::Invalid(absl::string_view message,SourceLocation sl=SourceLocation::current ())
```

Возвращает результат json_loc_.Invalid с аргументами message, sl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает json_loc_.Invalid(message, sl)
```

<a id="sym-1889961"></a>

## google::protobuf::json_internal::JsonLexer::Expect

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 120 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::Expect(absl::string_view literal,SourceLocation sl=SourceLocation::current ())
```

AST · строки 120–134

```
122 Вызывает RETURN_IF_ERROR(SkipToToken())
123 Объявляет — auto buffering = stream_.BufferAtLeast(literal.size());
124 Вызывает RETURN_IF_ERROR(buffering.status())
126 Если (!absl::StartsWith(stream_.Unread(), literal))
127   Возвращает Invalid( absl::StrFormat("unexpected character: '%c'; expected '%s'", stream_.PeekChar(), literal), sl)
133 Возвращает Advance(literal.size())
```

<a id="sym-1889962"></a>

## google::protobuf::json_internal::JsonLexer::Peek

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 138 · function

```
bool google::protobuf::json_internal::JsonLexer::Peek(absl::string_view literal)
```

AST · строки 138–150

```
141 Операция — (void)SkipToToken()
142 Объявляет — auto ignored = stream_.BufferAtLeast(literal.size());
143 Если (!absl::StartsWith(stream_.Unread(), literal))
144   Возвращает false
148 Операция — (void)Advance(literal.size())
149 Возвращает true
```

<a id="sym-1889963"></a>

## google::protobuf::json_internal::JsonLexer::Peek

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 154 · function

```
bool google::protobuf::json_internal::JsonLexer::Peek(Kind needle)
```

AST · строки 154–157

```
155 Объявляет — auto kind = PeekKind();
156 Возвращает kind.ok() && *kind == needle
```

<a id="sym-1889964"></a>

## google::protobuf::json_internal::JsonLexer::SkipToToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 164 · prototype

```
absl::Status google::protobuf::json_internal::JsonLexer::SkipToToken()
```

Комментарий исходника

```
Consumes all whitespace and other ignored characters until the next
token.

This function returns an error on EOF, so PeekChar() can be safely
called if it returns ok.
```

<a id="sym-1889965"></a>

## google::protobuf::json_internal::JsonLexer::PeekKind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 168 · prototype

```
absl::StatusOr<Kind> google::protobuf::json_internal::JsonLexer::PeekKind()
```

Комментарий исходника

```
Returns which kind of value token (i.e., something that can occur after
a `:`) is next up to be parsed.
```

<a id="sym-1889966"></a>

## google::protobuf::json_internal::JsonLexer::ParseNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 171 · prototype

```
absl::StatusOr<LocationWith<double>> google::protobuf::json_internal::JsonLexer::ParseNumber()
```

Комментарий исходника

```
Parses a JSON number.
```

<a id="sym-1889967"></a>

## google::protobuf::json_internal::JsonLexer::ParseRawNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 174 · prototype

```
absl::StatusOr<LocationWith<MaybeOwnedString>> google::protobuf::json_internal::JsonLexer::ParseRawNumber()
```

Комментарий исходника

```
Parses a number as a string, without turning it into an integer.
```

<a id="sym-1889968"></a>

## google::protobuf::json_internal::JsonLexer::ParseUtf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 178 · prototype

```
absl::StatusOr<LocationWith<MaybeOwnedString>> google::protobuf::json_internal::JsonLexer::ParseUtf8()
```

Комментарий исходника

```
Parses a UTF-8 string. If the contents of the string happen to actually be
UTF-8, it will return a zero-copy view; otherwise it will allocate.
```

<a id="sym-1889969"></a>

## google::protobuf::json_internal::JsonLexer::VisitArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 184 · prototype

```
absl::Status google::protobuf::json_internal::JsonLexer::VisitArray(F f)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889982)

Комментарий исходника

```
Walks over an array, calling `f` each time an element is reached.

`f` should have type `() -> absl::Status`.
```

<a id="sym-1889970"></a>

## google::protobuf::json_internal::JsonLexer::VisitObject

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 190 · prototype

```
absl::Status google::protobuf::json_internal::JsonLexer::VisitObject(F f)
```

[Разбор связанной реализации](symbols-1890.md#sym-1889983)

Комментарий исходника

```
Walks over an object, calling `f` just after parsing each `:`.

`f` should have type `(absl::string_view) -> absl::Status`.
```

<a id="sym-1889971"></a>

## google::protobuf::json_internal::JsonLexer::SkipValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 193 · prototype

```
absl::Status google::protobuf::json_internal::JsonLexer::SkipValue()
```

Комментарий исходника

```
Parses a single value and discards it.
```

<a id="sym-1889972"></a>

## google::protobuf::json_internal::JsonLexer::AtEof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 197 · function

```
bool google::protobuf::json_internal::JsonLexer::AtEof()
```

AST · строки 197–202

```
200 Операция — (void)SkipToToken()
201 Возвращает stream_.AtEof()
```

<a id="sym-1889973"></a>

## google::protobuf::json_internal::JsonLexer::Take

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 204 · function

```
absl::StatusOr<LocationWith<MaybeOwnedString>> google::protobuf::json_internal::JsonLexer::Take(size_t len)
```

AST · строки 204–209

```
205 Объявляет — JsonLocation loc = json_loc_;
206 Объявляет — auto taken = stream_.Take(len);
207 Вызывает RETURN_IF_ERROR(taken.status())
208 Возвращает LocationWith<MaybeOwnedString>{*std::move(taken), loc}
```

<a id="sym-1889974"></a>

## google::protobuf::json_internal::JsonLexer::TakeWhile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 212 · function

```
absl::StatusOr<LocationWith<MaybeOwnedString>> google::protobuf::json_internal::JsonLexer::TakeWhile(Pred p)
```

AST · строки 212–217

```
213 Объявляет — JsonLocation loc = json_loc_;
214 Объявляет — auto taken = stream_.TakeWhile(std::move(p));
215 Вызывает RETURN_IF_ERROR(taken.status())
216 Возвращает LocationWith<MaybeOwnedString>{*std::move(taken), loc}
```

<a id="sym-1889975"></a>

## google::protobuf::json_internal::JsonLexer::BeginMark

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 219 · function

```
LocationWith<Mark> google::protobuf::json_internal::JsonLexer::BeginMark()
```

AST · строки 219–219

```
219 Возвращает {stream_.BeginMark(), json_loc_}
```

<a id="sym-1889976"></a>

## google::protobuf::json_internal::JsonLexer::Push

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 226 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::Push()
```

AST · строки 226–232

```
227 Если (options_.recursion_depth == 0)
228   Возвращает Invalid("JSON content was too deeply nested")
230 Операция — --options_.recursion_depth
231 Возвращает absl::OkStatus()
```

<a id="sym-1889977"></a>

## google::protobuf::json_internal::JsonLexer::Pop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 234 · function

```
void google::protobuf::json_internal::JsonLexer::Pop()
```

AST · строки 234–234

```
234 Операция — ++options_.recursion_depth
```

<a id="sym-1889978"></a>

## google::protobuf::json_internal::JsonLexer::ParseU16HexCodepoint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 237 · prototype

```
absl::StatusOr<uint16_t> google::protobuf::json_internal::JsonLexer::ParseU16HexCodepoint()
```

Комментарий исходника

```
Parses the next four bytes as a 16-bit hex numeral.
```

<a id="sym-1889979"></a>

## google::protobuf::json_internal::JsonLexer::ParseUnicodeEscape

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 242 · prototype

```
absl::StatusOr<size_t> google::protobuf::json_internal::JsonLexer::ParseUnicodeEscape(char out_utf8[4])
```

Комментарий исходника

```
Parses a Unicode escape (\uXXXX); this may be a surrogate pair, so it may
consume the character that follows. Both are encoded as utf8 into
`out_utf8`; returns the number of bytes written.
```

<a id="sym-1889980"></a>

## google::protobuf::json_internal::JsonLexer::ParseBareWord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 246 · prototype

```
absl::StatusOr<LocationWith<MaybeOwnedString>> google::protobuf::json_internal::JsonLexer::ParseBareWord()
```

Комментарий исходника

```
Parses an alphanumeric "identifier", for use with the non-standard
"unquoted keys" extension.
```

<a id="sym-1889981"></a>

## google::protobuf::json_internal::JsonLexer::Advance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 248 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::Advance(size_t bytes)
```

AST · строки 248–253

```
249 Вызывает RETURN_IF_ERROR(stream_.Advance(bytes))
250 Обновляет json_loc_.offset операцией += с static_cast<int>(bytes)
251 Обновляет json_loc_.col операцией += с static_cast<int>(bytes)
252 Возвращает absl::OkStatus()
```

<a id="sym-1889982"></a>

## google::protobuf::json_internal::JsonLexer::VisitArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 263 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::VisitArray(F f)
```

AST · строки 263–287

```
264 Вызывает RETURN_IF_ERROR(Expect("["))
265 Вызывает RETURN_IF_ERROR(Push())
267 Если (Peek("]"))
268   Вызывает Pop()
269   Возвращает absl::OkStatus()
272 Объявляет — bool has_comma = true;
273 Тело цикла — do
274   Если (!has_comma)
275     Возвращает Invalid("expected ','")
277   Вызывает RETURN_IF_ERROR(f())
278   Записывает в has_comma значение Peek(",")
273 Условие продолжения — (!Peek("]"))
281 Если (!options_.allow_legacy_syntax && has_comma)
282   Возвращает Invalid("expected ']'")
285 Вызывает Pop()
286 Возвращает absl::OkStatus()
```

<a id="sym-1889983"></a>

## google::protobuf::json_internal::JsonLexer::VisitObject

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/lexer.h, строка 293 · function

```
absl::Status google::protobuf::json_internal::JsonLexer::VisitObject(F f)
```

AST · строки 293–330

```
294 Вызывает RETURN_IF_ERROR(Expect("{"))
295 Вызывает RETURN_IF_ERROR(Push())
297 Если (Peek("}"))
298   Вызывает Pop()
299   Возвращает absl::OkStatus()
302 Объявляет — bool has_comma = true;
303 Тело цикла — do
304   Если (!has_comma)
305     Возвращает Invalid("expected ','")
307   Вызывает RETURN_IF_ERROR(SkipToToken())
309   Объявляет — absl::StatusOr<LocationWith<MaybeOwnedString>> key;
310   Если (stream_.PeekChar() == '"' || stream_.PeekChar() == '\'')
311     Записывает в key значение ParseUtf8()
312   Иначе
312     Если (options_.allow_legacy_syntax)
313       Записывает в key значение ParseBareWord()
314     Иначе
315       Возвращает Invalid("expected '\"'")
318   Вызывает RETURN_IF_ERROR(key.status())
319   Вызывает RETURN_IF_ERROR(Expect(":"))
320   Вызывает RETURN_IF_ERROR(f(*key))
321   Записывает в has_comma значение Peek(",")
303 Условие продолжения — (!Peek("}"))
323 Вызывает Pop()
325 Если (!options_.allow_legacy_syntax && has_comma)
326   Возвращает Invalid("expected '}'")
329 Возвращает absl::OkStatus()
```

<a id="sym-1889984"></a>

## google::protobuf::json_internal::MessagePath::MessagePath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/message_path.h, строка 25 · function

```
google::protobuf::json_internal::MessagePath::MessagePath(absl::string_view message_root)
```

AST · строки 25–27

```
26 Инициализирует — : components_( {Component{FieldDescriptor::TYPE_MESSAGE, message_root, "", -1}})
27 Пустое тело функции.
```

<a id="sym-1889985"></a>

## google::protobuf::json_internal::MessagePath::Push

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/message_path.h, строка 33 · function

```
auto google::protobuf::json_internal::MessagePath::Push(absl::string_view field_name,FieldDescriptor::Type type,absl::string_view type_name="")
```

AST · строки 33–38

```
36 Вызывает components_.push_back(Component{type, type_name, field_name, -1})
37 Возвращает absl::MakeCleanup([this] { components_.pop_back(); })
```

<a id="sym-1889986"></a>

## google::protobuf::json_internal::MessagePath::Push::__anonb24d918a0102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/message_path.h, строка 37 · function

```
google::protobuf::json_internal::MessagePath::Push::__anonb24d918a0102
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Вызывает components_.pop_back()
```

<a id="sym-1889987"></a>

## google::protobuf::json_internal::MessagePath::NextRepeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/message_path.h, строка 44 · function

```
void google::protobuf::json_internal::MessagePath::NextRepeated()
```

AST · строки 44–44

```
44 Операция — ++components_.back().repeated_index
```

<a id="sym-1889988"></a>

## google::protobuf::json_internal::MessagePath::Describe

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/message_path.h, строка 47 · prototype

```
void google::protobuf::json_internal::MessagePath::Describe(std::string & out) const
```

Комментарий исходника

```
Appends a description of the current state of the path to `out`.
```

<a id="sym-1889989"></a>

## google::protobuf::json_internal::JsonStreamToMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser.h, строка 22 · prototype

```
absl::Status google::protobuf::json_internal::JsonStreamToMessage(io::ZeroCopyInputStream * input,Message * message,json_internal::ParseOptions options)
```

Комментарий исходника

```
Internal version of google::protobuf::util::JsonStreamToMessage; see json_util.h for
details.
```

<a id="sym-1889990"></a>

## google::protobuf::json_internal::JsonToBinaryStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser.h, строка 27 · prototype

```
absl::Status google::protobuf::json_internal::JsonToBinaryStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * json_input,io::ZeroCopyOutputStream * binary_output,json_internal::ParseOptions options)
```

Комментарий исходника

```
Internal version of google::protobuf::util::JsonToBinaryStream; see json_util.h for
details.
```

<a id="sym-1889991"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::Msg::Msg

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 57 · function

```
google::protobuf::json_internal::ParseProto2Descriptor::Msg::Msg(Message * msg)
```

AST · строки 57–57

```
57 Инициализирует — : msg_(msg)
57 Пустое тело функции.
```

<a id="sym-1889992"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::HasParsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 68 · function

```
bool google::protobuf::json_internal::ParseProto2Descriptor::HasParsed(Field f,const Msg & msg,bool allow_repeated_non_oneof)
```

AST · строки 68–78

```
70 Если (f->real_containing_oneof())
71   Возвращает msg.parsed_oneofs_indices_.contains( f->real_containing_oneof()->index())
74 Если (allow_repeated_non_oneof)
75   Возвращает false
77 Возвращает msg.parsed_fields_.contains(f->number())
```

<a id="sym-1889993"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::RecordAsSeen

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 88 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::RecordAsSeen(Field f,Msg & msg)
```

AST · строки 88–97

```
89 Объявляет — bool inserted = msg.parsed_fields_.insert(f->number()).second;
90 Если (inserted)
91   Вызывает msg.msg_->GetReflection()->ClearField(msg.msg_, f)
94 Если (f->real_containing_oneof() != nullptr)
95   Вызывает msg.parsed_oneofs_indices_.insert(f->real_containing_oneof()->index())
```

<a id="sym-1889994"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::NewMsg

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 103 · function

```
absl::Status google::protobuf::json_internal::ParseProto2Descriptor::NewMsg(Field f,Msg & msg,F body)
```

AST · строки 103–114

```
104 Вызывает RecordAsSeen(f, msg)
106 Объявляет — Message* new_msg;
107 Если (f->is_repeated())
108   Записывает в new_msg значение msg.msg_->GetReflection()->AddMessage(msg.msg_, f)
109 Иначе
110   Записывает в new_msg значение msg.msg_->GetReflection()->MutableMessage(msg.msg_, f)
112 Объявляет — Msg wrapper(new_msg);
113 Возвращает body(*f->message_type(), wrapper)
```

<a id="sym-1889995"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::NewDynamic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 120 · function

```
absl::Status google::protobuf::json_internal::ParseProto2Descriptor::NewDynamic(Field f,const std::string & type_url,Msg & msg,F body)
```

AST · строки 120–139

```
122 Вызывает RecordAsSeen(f, msg)
123 Возвращает WithDynamicType( *f->containing_type(), type_url, [&](const Desc& desc) -> absl::Status { DynamicMessageFactory factory; std::unique_ptr<Message> dynamic(factory.GetPrototype(&desc)->New()); Msg wrapper(dynamic.get()); RETURN_IF_ERROR(body(desc, wrapper)); if (f->is_repeated()) { msg.msg_->GetReflection()->AddString( msg.msg_, f, dynamic->SerializePartialAsString()); } else { msg.msg_->GetReflection()->SetString( msg.msg_, f, dynamic->SerializePartialAsString()); } return absl::OkStatus(); })
```

<a id="sym-1889996"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::NewDynamic::__anon2b0e1cdc0102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 124 · function

```
absl::Status google::protobuf::json_internal::ParseProto2Descriptor::NewDynamic::__anon2b0e1cdc0102(const Desc& desc)
```

Лямбда AST · строки 124–138

```
124 Захват лямбды — [&]
125 Объявляет — DynamicMessageFactory factory;
126 Объявляет — std::unique_ptr<Message> dynamic(factory.GetPrototype(&desc)->New());
127 Объявляет — Msg wrapper(dynamic.get());
128 Вызывает RETURN_IF_ERROR(body(desc, wrapper))
130 Если (f->is_repeated())
131   Вызывает msg.msg_->GetReflection()->AddString( msg.msg_, f, dynamic->SerializePartialAsString())
133 Иначе
134   Вызывает msg.msg_->GetReflection()->SetString( msg.msg_, f, dynamic->SerializePartialAsString())
137 Возвращает absl::OkStatus()
```

<a id="sym-1889997"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 141 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetFloat(Field f,Msg & msg,float x)
```

AST · строки 141–148

```
142 Вызывает RecordAsSeen(f, msg)
143 Если (f->is_repeated())
144   Вызывает msg.msg_->GetReflection()->AddFloat(msg.msg_, f, x)
145 Иначе
146   Вызывает msg.msg_->GetReflection()->SetFloat(msg.msg_, f, x)
```

<a id="sym-1889998"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 150 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetDouble(Field f,Msg & msg,double x)
```

AST · строки 150–156

```
151 Если (f->is_repeated())
152   Вызывает msg.msg_->GetReflection()->AddDouble(msg.msg_, f, x)
153 Иначе
154   Вызывает msg.msg_->GetReflection()->SetDouble(msg.msg_, f, x)
```

<a id="sym-1889999"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 158 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetInt64(Field f,Msg & msg,int64_t x)
```

AST · строки 158–165

```
159 Вызывает RecordAsSeen(f, msg)
160 Если (f->is_repeated())
161   Вызывает msg.msg_->GetReflection()->AddInt64(msg.msg_, f, x)
162 Иначе
163   Вызывает msg.msg_->GetReflection()->SetInt64(msg.msg_, f, x)
```

<a id="sym-1890000"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 167 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetUInt64(Field f,Msg & msg,uint64_t x)
```

AST · строки 167–174

```
168 Вызывает RecordAsSeen(f, msg)
169 Если (f->is_repeated())
170   Вызывает msg.msg_->GetReflection()->AddUInt64(msg.msg_, f, x)
171 Иначе
172   Вызывает msg.msg_->GetReflection()->SetUInt64(msg.msg_, f, x)
```

