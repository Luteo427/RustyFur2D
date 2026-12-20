# Записи 1255001–1256000

[По модулям](README.md) · [Предыдущий том](symbols-1255.md) · [Следующий том](symbols-1257.md)

<a id="sym-1255001"></a>

## UDynamicDelegateTestObject::FuncStruct

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 597 · function

```
void UDynamicDelegateTestObject::FuncStruct(FTestPayloadStruct Struct)
```

AST · строки 597–602

```
599 Вызывает CHECK(GCalledFunctionName.IsEmpty())
600 Записывает в GCalledFunctionName значение "FuncStruct"
601 Вызывает CHECK(Struct == GStructArg)
```

<a id="sym-1255002"></a>

## UDynamicDelegateTestObject::FuncVector

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 604 · function

```
void UDynamicDelegateTestObject::FuncVector(FVector Vector)
```

AST · строки 604–609

```
606 Вызывает CHECK(GCalledFunctionName.IsEmpty())
607 Записывает в GCalledFunctionName значение "FuncVector"
608 Вызывает CHECK(Vector == GVectorArg)
```

<a id="sym-1255003"></a>

## UDynamicDelegateTestObject::FuncIntArray

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 611 · function

```
void UDynamicDelegateTestObject::FuncIntArray(TArray<int32> IntArray)
```

AST · строки 611–616

```
613 Вызывает CHECK(GCalledFunctionName.IsEmpty())
614 Записывает в GCalledFunctionName значение "FuncIntArray"
615 Вызывает CHECK(IntArray == GIntArrayArg)
```

<a id="sym-1255004"></a>

## UDynamicDelegateTestObject::FuncScopedEnum

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 618 · function

```
void UDynamicDelegateTestObject::FuncScopedEnum(ETestScopedEnum Enum)
```

AST · строки 618–623

```
620 Вызывает CHECK(GCalledFunctionName.IsEmpty())
621 Записывает в GCalledFunctionName значение "FuncScopedEnum"
622 Вызывает CHECK(Enum == GScopedEnumArg)
```

<a id="sym-1255005"></a>

## UDynamicDelegateTestObject::FuncIntSet

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 625 · function

```
void UDynamicDelegateTestObject::FuncIntSet(TSet<int32> IntSet)
```

AST · строки 625–634

```
627 Вызывает CHECK(GCalledFunctionName.IsEmpty())
628 Записывает в GCalledFunctionName значение "FuncIntSet"
629 Вызывает CHECK(IntSet.Num() == GIntSetArg.Num())
630 Перебор — for (int32 Val : GIntSetArg)
632   Вызывает CHECK(IntSet.Contains(Val))
```

<a id="sym-1255006"></a>

## UDynamicDelegateTestObject::FuncOptionalInt

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 636 · function

```
void UDynamicDelegateTestObject::FuncOptionalInt(TOptional<int32> OptionalInt)
```

AST · строки 636–645

```
638 Вызывает CHECK(GCalledFunctionName.IsEmpty())
639 Записывает в GCalledFunctionName значение "FuncOptionalInt"
640 Вызывает CHECK(OptionalInt.IsSet() == GOptionalIntArg.IsSet())
641 Если (OptionalInt.IsSet())
643   Вызывает CHECK(OptionalInt.GetValue() == GOptionalIntArg.GetValue())
```

<a id="sym-1255007"></a>

## UDynamicDelegateTestObject::FuncOutFloat

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 647 · function

```
void UDynamicDelegateTestObject::FuncOutFloat(float & Float)
```

AST · строки 647–653

```
649 Вызывает CHECK(GCalledFunctionName.IsEmpty())
650 Записывает в GCalledFunctionName значение "FuncOutFloat"
651 Вызывает CHECK(Float == GFloatArg)
652 Записывает в Float значение GFloatOut
```

<a id="sym-1255008"></a>

## UDynamicDelegateTestObject::FuncOutDouble

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 655 · function

```
void UDynamicDelegateTestObject::FuncOutDouble(double & Double)
```

AST · строки 655–661

```
657 Вызывает CHECK(GCalledFunctionName.IsEmpty())
658 Записывает в GCalledFunctionName значение "FuncOutDouble"
659 Вызывает CHECK(Double == GDoubleArg)
660 Записывает в Double значение GDoubleOut
```

<a id="sym-1255009"></a>

## UDynamicDelegateTestObject::FuncOutByte

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 663 · function

```
void UDynamicDelegateTestObject::FuncOutByte(uint8 & Byte)
```

AST · строки 663–669

```
665 Вызывает CHECK(GCalledFunctionName.IsEmpty())
666 Записывает в GCalledFunctionName значение "FuncOutByte"
667 Вызывает CHECK(Byte == GByteArg)
668 Записывает в Byte значение GByteOut
```

<a id="sym-1255010"></a>

## UDynamicDelegateTestObject::FuncOutInt64

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 671 · function

```
void UDynamicDelegateTestObject::FuncOutInt64(int64 & Int64)
```

AST · строки 671–677

```
673 Вызывает CHECK(GCalledFunctionName.IsEmpty())
674 Записывает в GCalledFunctionName значение "FuncOutInt64"
675 Вызывает CHECK(Int64 == GInt64Arg)
676 Записывает в Int64 значение GInt64Out
```

<a id="sym-1255011"></a>

## UDynamicDelegateTestObject::FuncOutText

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 679 · function

```
void UDynamicDelegateTestObject::FuncOutText(FText & Text)
```

AST · строки 679–685

```
681 Вызывает CHECK(GCalledFunctionName.IsEmpty())
682 Записывает в GCalledFunctionName значение "FuncOutText"
683 Вызывает CHECK(Text.EqualTo(GTextArg))
684 Записывает в Text значение GTextOut
```

<a id="sym-1255012"></a>

## UDynamicDelegateTestObject::FuncOutStruct

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 687 · function

```
void UDynamicDelegateTestObject::FuncOutStruct(FTestPayloadStruct & Struct)
```

AST · строки 687–693

```
689 Вызывает CHECK(GCalledFunctionName.IsEmpty())
690 Записывает в GCalledFunctionName значение "FuncOutStruct"
691 Вызывает CHECK(Struct == GStructArg)
692 Записывает в Struct значение GStructOut
```

<a id="sym-1255013"></a>

## UDynamicDelegateTestObject::FuncOutVector

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 695 · function

```
void UDynamicDelegateTestObject::FuncOutVector(FVector & Vector)
```

AST · строки 695–701

```
697 Вызывает CHECK(GCalledFunctionName.IsEmpty())
698 Записывает в GCalledFunctionName значение "FuncOutVector"
699 Вызывает CHECK(Vector == GVectorArg)
700 Записывает в Vector значение GVectorOut
```

<a id="sym-1255014"></a>

## UDynamicDelegateTestObject::FuncOutScopedEnum

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 703 · function

```
void UDynamicDelegateTestObject::FuncOutScopedEnum(ETestScopedEnum & Enum)
```

AST · строки 703–709

```
705 Вызывает CHECK(GCalledFunctionName.IsEmpty())
706 Записывает в GCalledFunctionName значение "FuncOutScopedEnum"
707 Вызывает CHECK(Enum == GScopedEnumArg)
708 Записывает в Enum значение GScopedEnumOut
```

<a id="sym-1255015"></a>

## UDynamicDelegateTestObject::FuncOutIntArray

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 711 · function

```
void UDynamicDelegateTestObject::FuncOutIntArray(TArray<int32> & IntArray)
```

AST · строки 711–717

```
713 Вызывает CHECK(GCalledFunctionName.IsEmpty())
714 Записывает в GCalledFunctionName значение "FuncOutIntArray"
715 Вызывает CHECK(IntArray == GIntArrayArg)
716 Записывает в IntArray значение GIntArrayOut
```

<a id="sym-1255016"></a>

## UDynamicDelegateTestObject::FuncOutIntSet

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 719 · function

```
void UDynamicDelegateTestObject::FuncOutIntSet(TSet<int32> & IntSet)
```

AST · строки 719–729

```
721 Вызывает CHECK(GCalledFunctionName.IsEmpty())
722 Записывает в GCalledFunctionName значение "FuncOutIntSet"
723 Вызывает CHECK(IntSet.Num() == GIntSetArg.Num())
724 Перебор — for (int32 Val : GIntSetArg)
726   Вызывает CHECK(IntSet.Contains(Val))
728 Записывает в IntSet значение GIntSetOut
```

<a id="sym-1255017"></a>

## UDynamicDelegateTestObject::FuncOutOptionalInt

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 731 · function

```
void UDynamicDelegateTestObject::FuncOutOptionalInt(TOptional<int32> & OptionalInt)
```

AST · строки 731–741

```
733 Вызывает CHECK(GCalledFunctionName.IsEmpty())
734 Записывает в GCalledFunctionName значение "FuncOutOptionalInt"
735 Вызывает CHECK(OptionalInt.IsSet() == GOptionalIntArg.IsSet())
736 Если (OptionalInt.IsSet())
738   Вызывает CHECK(OptionalInt.GetValue() == GOptionalIntArg.GetValue())
740 Записывает в OptionalInt значение GOptionalIntOut
```

<a id="sym-1255018"></a>

## TestValuesEqual

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 745 · function

```
bool TestValuesEqual(const LhsType & Lhs,const RhsType & Rhs)
```

AST · строки 745–774

```
747 Если (!std::is_same_v<LhsType, RhsType>)
749   Возвращает Lhs == Rhs
751 Иначе
751   Если (std::is_same_v<LhsType, FText>)
753     Возвращает Lhs.EqualTo(Rhs)
755   Иначе
755     Если (TIsTSet_V<LhsType>)
757       Если (Lhs.Num() != Rhs.Num())
759         Возвращает false
761       Перебор — for (const typename LhsType::ElementType& Val : Lhs)
763         Если (!Rhs.Contains(Val))
765           Возвращает false
768       Возвращает true
770     Иначе
772       Возвращает Lhs == Rhs
```

<a id="sym-1255019"></a>

## MoveToOutArg

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 778 · function

```
UE_REWRITE decltype(auto) MoveToOutArg(T && Ref)
```

AST · строки 778–790

```
780 Операция — using DecayedT = std::decay_t<T>;
782 Если (UE::CUnscopedEnum<DecayedT>)
784   Возвращает TEnumAsByte<DecayedT>(Ref)
786 Иначе
788   Возвращает Ref
```

<a id="sym-1255020"></a>

## UDynamicDelegateTestObject::RunTests

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 853 · function

```
void UDynamicDelegateTestObject::RunTests()
```

AST с фрагментами · строки 853–1518

```
855 Объявляет — UDynamicDelegateTestObject* TestOut = NewObject<UDynamicDelegateTestObject>();
858 Объявляет — TGuardValue<const UDynamicDelegateTestObject*> PtrArgGuard(GPtrArg, this);
859 Объявляет — TGuardValue<TWeakObjectPtr<UDynamicDelegateTestObject>> WeakPtrArgGuard(GWeakObjPtrArg, this);
860 Объявляет — TGuardValue<const UDynamicDelegateTestObject*> OutPtrArgGuard(GPtrOut, TestOut);
861 Объявляет — TGuardValue<TWeakObjectPtr<UDynamicDelegateTestObject>> WeakPtrOutGuard(GWeakObjPtrOut, TestOut);
866 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func0, ())
867 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func0, ())
868 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func0, ())
869 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc0, ())
870 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc0, ())
871 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc0, ())
873 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt0, ())
874 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt0, ())
875 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr0, ())
876 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr0, ())
882 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func1, (GInt16Arg))
883 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func1, (GInt16Arg))
884 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func1, (GInt16Arg))
885 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc1, (GInt16Arg))
886 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc1, (GInt16Arg))
887 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc1, (GInt16Arg))
889 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt1, (GInt16Arg))
890 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt1, (GInt16Arg))
891 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr1, (GInt16Arg))
892 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr1, (GInt16Arg))
894 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
896   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func1, (), GInt16Arg)
897   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func1, (), GInt16Arg)
898   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func1, (), GInt16Arg)
899   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc1, (), GInt16Arg)
900   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc1, (), GInt16Arg)
901   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc1, (), GInt16Arg)
902   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
903     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt1, (), GInt16Arg)
904     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt1, (), GInt16Arg)
905     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr1, (), GInt16Arg)
906     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr1, (), GInt16Arg)
914 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func2, (GInt16Arg, GUnscopedEnumArg))
915 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func2, (GInt16Arg, GUnscopedEnumArg))
916 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func2, (GInt16Arg, GUnscopedEnumArg))
917 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg, GUnscopedEnumArg))
918 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg, GUnscopedEnumArg))
919 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg, GUnscopedEnumArg))
921 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt2, (GInt16Arg, GUnscopedEnumArg))
922 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt2, (GInt16Arg, GUnscopedEnumArg))
923 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr2, (GInt16Arg, GUnscopedEnumArg))
924 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr2, (GInt16Arg, GUnscopedEnumArg))
926 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
928   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func2, (GInt16Arg), GUnscopedEnumArg)
929   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func2, (GInt16Arg), GUnscopedEnumArg)
930   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func2, (GInt16Arg), GUnscopedEnumArg)
931   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg), GUnscopedEnumArg)
932   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg), GUnscopedEnumArg)
933   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc2, (GInt16Arg), GUnscopedEnumArg)
934   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
935     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt2, (GInt16Arg), GUnscopedEnumArg)
936     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt2, (GInt16Arg), GUnscopedEnumArg)
937     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr2, (GInt16Arg), GUnscopedEnumArg)
938     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr2, (GInt16Arg), GUnscopedEnumArg)
942   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func2, (), GInt16Arg, GUnscopedEnumArg)
943   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func2, (), GInt16Arg, GUnscopedEnumArg)
944   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func2, (), GInt16Arg, GUnscopedEnumArg)
945   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc2, (), GInt16Arg, GUnscopedEnumArg)
946   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc2, (), GInt16Arg, GUnscopedEnumArg)
947   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc2, (), GInt16Arg, GUnscopedEnumArg)
948   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
949     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt2, (), GInt16Arg, GUnscopedEnumArg)
950     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt2, (), GInt16Arg, GUnscopedEnumArg)
951     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr2, (), GInt16Arg, GUnscopedEnumArg)
952     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr2, (), GInt16Arg, GUnscopedEnumArg)
960 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
961 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
962 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
963 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
964 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
965 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
967 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::FuncRetInt3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
968 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::ConstFuncRetInt3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
969 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::FuncRetStr3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
970 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::ConstFuncRetStr3, (GInt16Arg, GUnscopedEnumArg, GStrArg))
972 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
974   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
975   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
976   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
977   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
978   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
979   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
980   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
981     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
982     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
983     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
984     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr3, (GInt16Arg, GUnscopedEnumArg), GStrArg)
988   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
989   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
990   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
991   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
992   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
993   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
994   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
995     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
996     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
997     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
998     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr3, (GInt16Arg), GUnscopedEnumArg, GStrArg)
1002   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1003   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1004   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1005   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1006   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1007   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1008   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1009     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1010     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1011     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1012     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr3, (), GInt16Arg, GUnscopedEnumArg, GStrArg)
1020 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1021 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1022 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1023 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1024 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1025 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1027 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::FuncRetInt4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1028 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::ConstFuncRetInt4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1029 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::FuncRetStr4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1030 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::ConstFuncRetStr4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg))
1032 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1034   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1035   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1036   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1037   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1038   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1039   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1040   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1041     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::FuncRetInt4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1042     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::ConstFuncRetInt4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1043     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::FuncRetStr4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1044     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::ConstFuncRetStr4, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg)
1048   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1049   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1050   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1051   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1052   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1053   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1054   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1055     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1056     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1057     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1058     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr4, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg)
1062   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1063   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1064   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1065   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1066   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1067   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1068   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1069     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1070     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1071     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1072     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr4, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg)
1076   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1077   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1078   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1079   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1080   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1081   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1082   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1083     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1084     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1085     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1086     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr4, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg)
1094 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1095 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1096 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1097 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1098 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1099 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1101 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::FuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1102 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1103 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::FuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1104 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg))
1106 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1108   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1109   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1110   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1111   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1112   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1113   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1114   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1115     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::FuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1116     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1117     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::FuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1118     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg)
1122   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1123   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1124   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1125   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1126   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1127   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1128   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1129     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::FuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1130     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1131     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::FuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1132     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg)
1136   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1137   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1138   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1139   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1140   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1141   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1142   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1143     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1144     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1145     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1146     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg)
1150   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1151   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1152   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1153   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1154   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1155   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1156   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1157     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1158     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1159     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1160     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1164   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1165   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1166   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1167   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1168   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1169   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1170   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1171     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1172     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1173     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1174     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr5, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg)
1182 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1183 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate6, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1184 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1185 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1186 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate6, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1187 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1189 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt6, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1190 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt6, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1191 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr6, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1192 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr6, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg))
1194 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1196   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1197   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1198   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1199   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1200   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1201   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1202   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1203     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1204     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1205     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1206     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg)
1210   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1211   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1212   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1213   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1214   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1215   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1216   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1217     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1218     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1219     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1220     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg)
1224   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1225   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1226   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1227   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1228   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1229   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1230   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1231     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1232     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1233     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1234     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg)
1238   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1239   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1240   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1241   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1242   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1243   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1244   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1245     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1246     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1247     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1248     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg)
1252   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1253   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1254   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1255   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1256   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1257   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1258   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1259     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1260     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1261     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1262     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1266   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1267   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1268   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1269   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1270   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1271   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1272   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1273     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1274     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1275     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1276     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr6, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg)
1284 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate7::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1285 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate7, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1286 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate7, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1287 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate7::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1288 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate7, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1289 Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate7, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1291 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt7, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1292 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt7, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1293 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr7, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1294 Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr7, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg))
1296 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1298   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1299   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate6, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1300   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1301   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1302   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate6, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1303   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate6, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1304   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1305     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt6, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1306     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt6, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1307     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr6, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1308     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr6, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg), GWeakObjPtrArg)
1312   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1313   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1314   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1315   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1316   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate5, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1317   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate5, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1318   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1319     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1320     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt5, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1321     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1322     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr5, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg), bGBoolArg, GWeakObjPtrArg)
1326   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1327   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1328   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1329   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1330   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate4, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1331   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate4, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1332   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1333     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1334     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt4, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1335     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1336     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr4, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg), GNameArg, bGBoolArg, GWeakObjPtrArg)
1340   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1341   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1342   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1343   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1344   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate3, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1345   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate3, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1346   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1347     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1348     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt3, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1349     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1350     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr3, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg, GStrArg), GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1354   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1355   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1356   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1357   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1358   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate2, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1359   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate2, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1360   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1361     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1362     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt2, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1363     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1364     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr2, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg, GUnscopedEnumArg), GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1368   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1369   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::Func7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1370   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::Func7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1371   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1372   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate1, 0, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1373   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate1, 1, &UDynamicDelegateTestObject::ConstFunc7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1374   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1375     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::FuncRetInt7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1376     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt1, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1377     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::FuncRetStr7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1378     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr1, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (GInt16Arg), GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1382   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::Func7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1383   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::Func7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1384   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::Func7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1385   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0::FDelegate, 0, &UDynamicDelegateTestObject::ConstFunc7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1386   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::ConstFunc7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1387   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::ConstFunc7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1388   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS_RETVAL
1389     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::FuncRetInt7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1390     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GIntRet, FTestDynamicDelegateRetInt0, 0, &UDynamicDelegateTestObject::ConstFuncRetInt7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1391     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::FuncRetStr7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1392     Вызывает BIND_CALL_CHECK_DELEGATE_RETVAL(GStrRet, FTestDynamicDelegateRetStr0, 0, &UDynamicDelegateTestObject::ConstFuncRetStr7, (), GInt16Arg, GUnscopedEnumArg, GStrArg, GPtrArg, GNameArg, bGBoolArg, GWeakObjPtrArg)
1399 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut1::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut1, (GInt16Arg), (GInt16Out))
1400 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut1, 0, &UDynamicDelegateTestObject::FuncOut1, (GInt16Arg), (GInt16Out))
1401 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut1, 1, &UDynamicDelegateTestObject::FuncOut1, (GInt16Arg), (GInt16Out))
1402 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut1::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut1, (GInt16Arg), (GInt16Out))
1403 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut1, 0, &UDynamicDelegateTestObject::ConstFuncOut1, (GInt16Arg), (GInt16Out))
1404 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut1, 1, &UDynamicDelegateTestObject::ConstFuncOut1, (GInt16Arg), (GInt16Out))
1409 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut2::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1410 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut2, 0, &UDynamicDelegateTestObject::FuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1411 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut2, 1, &UDynamicDelegateTestObject::FuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1412 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut2::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1413 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut2, 0, &UDynamicDelegateTestObject::ConstFuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1414 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut2, 1, &UDynamicDelegateTestObject::ConstFuncOut2, (GInt16Arg, GUnscopedEnumArg), (GInt16Out, GUnscopedEnumOut))
1419 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut3::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1420 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut3, 0, &UDynamicDelegateTestObject::FuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1421 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut3, 1, &UDynamicDelegateTestObject::FuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1422 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut3::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1423 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut3, 0, &UDynamicDelegateTestObject::ConstFuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1424 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut3, 1, &UDynamicDelegateTestObject::ConstFuncOut3, (GInt16Arg, GUnscopedEnumArg, GStrArg), (GInt16Out, GUnscopedEnumOut, GStrOut))
1429 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut4::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1430 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut4, 0, &UDynamicDelegateTestObject::FuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1431 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut4, 1, &UDynamicDelegateTestObject::FuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1432 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut4::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1433 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut4, 0, &UDynamicDelegateTestObject::ConstFuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1434 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut4, 1, &UDynamicDelegateTestObject::ConstFuncOut4, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut))
1439 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut5::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1440 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut5, 0, &UDynamicDelegateTestObject::FuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1441 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut5, 1, &UDynamicDelegateTestObject::FuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1442 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut5::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1443 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut5, 0, &UDynamicDelegateTestObject::ConstFuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1444 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut5, 1, &UDynamicDelegateTestObject::ConstFuncOut5, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut))
1449 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut6::FDelegate, 0, &UDynamicDelegateTestObject::FuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1450 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut6, 0, &UDynamicDelegateTestObject::FuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1451 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut6, 1, &UDynamicDelegateTestObject::FuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1452 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut6::FDelegate, 0, &UDynamicDelegateTestObject::ConstFuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1453 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOut6, 0, &UDynamicDelegateTestObject::ConstFuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1454 Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOut6, 1, &UDynamicDelegateTestObject::ConstFuncOut6, (GInt16Arg, GUnscopedEnumArg, GStrArg, GNameArg, bGBoolArg, GWeakObjPtrArg), (GInt16Out, GUnscopedEnumOut, GStrOut, GNameOut, bGBoolOut, GWeakObjPtrOut))
1457 Ветка препроцессора — #if defined(UE_USE_DYNAMIC_DELEGATE_PAYLOADS) && UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1460   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncFloat, (), GFloatArg)
1461   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncDouble, (), GDoubleArg)
1462   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncByte, (), GByteArg)
1463   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncInt64, (), GInt64Arg)
1464   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncText, (), GTextArg)
1465   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncStruct, (), GStructArg)
1466   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncVector, (), GVectorArg)
1467   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncIntArray, (), GIntArrayArg)
1468   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncScopedEnum, (), GScopedEnumArg)
1469   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncIntSet, (), GIntSetArg)
1470   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicDelegate0, 0, &UDynamicDelegateTestObject::FuncOptionalInt, (), GOptionalIntArg)
1475   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncFloat, (), GFloatArg)
1476   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncDouble, (), GDoubleArg)
1477   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncByte, (), GByteArg)
1478   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncInt64, (), GInt64Arg)
1479   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncText, (), GTextArg)
1480   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncStruct, (), GStructArg)
1481   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncVector, (), GVectorArg)
1482   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncIntArray, (), GIntArrayArg)
1483   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncScopedEnum, (), GScopedEnumArg)
1484   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncIntSet, (), GIntSetArg)
1485   Вызывает BIND_CALL_CHECK_DELEGATE(FTestDynamicMulticastDelegate0, 1, &UDynamicDelegateTestObject::FuncOptionalInt, (), GOptionalIntArg)
1490   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutFloat, 0, &UDynamicDelegateTestObject::FuncOutFloat, (GFloatArg), (GFloatOut))
1491   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutDouble, 0, &UDynamicDelegateTestObject::FuncOutDouble, (GDoubleArg), (GDoubleOut))
1492   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutByte, 0, &UDynamicDelegateTestObject::FuncOutByte, (GByteArg), (GByteOut))
1493   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutInt64, 0, &UDynamicDelegateTestObject::FuncOutInt64, (GInt64Arg), (GInt64Out))
1494   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutText, 0, &UDynamicDelegateTestObject::FuncOutText, (GTextArg), (GTextOut))
1495   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutStruct, 0, &UDynamicDelegateTestObject::FuncOutStruct, (GStructArg), (GStructOut))
1496   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutVector, 0, &UDynamicDelegateTestObject::FuncOutVector, (GVectorArg), (GVectorOut))
1497   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutScopedEnum, 0, &UDynamicDelegateTestObject::FuncOutScopedEnum, (GScopedEnumArg), (GScopedEnumOut))
1498   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutIntArray, 0, &UDynamicDelegateTestObject::FuncOutIntArray, (GIntArrayArg), (GIntArrayOut))
1499   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutIntSet, 0, &UDynamicDelegateTestObject::FuncOutIntSet, (GIntSetArg), (GIntSetOut))
1500   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicDelegateOutOptionalInt, 0, &UDynamicDelegateTestObject::FuncOutOptionalInt, (GOptionalIntArg), (GOptionalIntOut))
1505   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutFloat, 1, &UDynamicDelegateTestObject::FuncOutFloat, (GFloatArg), (GFloatOut))
1506   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutDouble, 1, &UDynamicDelegateTestObject::FuncOutDouble, (GDoubleArg), (GDoubleOut))
1507   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutByte, 1, &UDynamicDelegateTestObject::FuncOutByte, (GByteArg), (GByteOut))
1508   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutInt64, 1, &UDynamicDelegateTestObject::FuncOutInt64, (GInt64Arg), (GInt64Out))
1509   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutText, 1, &UDynamicDelegateTestObject::FuncOutText, (GTextArg), (GTextOut))
1510   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutStruct, 1, &UDynamicDelegateTestObject::FuncOutStruct, (GStructArg), (GStructOut))
1511   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutVector, 1, &UDynamicDelegateTestObject::FuncOutVector, (GVectorArg), (GVectorOut))
1512   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutScopedEnum, 1, &UDynamicDelegateTestObject::FuncOutScopedEnum, (GScopedEnumArg), (GScopedEnumOut))
1513   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutIntArray, 1, &UDynamicDelegateTestObject::FuncOutIntArray, (GIntArrayArg), (GIntArrayOut))
1514   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutIntSet, 1, &UDynamicDelegateTestObject::FuncOutIntSet, (GIntSetArg), (GIntSetOut))
1515   Вызывает BIND_CALL_CHECK_DELEGATE_OUT(FTestDynamicMulticastDelegateOutOptionalInt, 1, &UDynamicDelegateTestObject::FuncOutOptionalInt, (GOptionalIntArg), (GOptionalIntOut))
```

<a id="sym-1255021"></a>

## FTestPayloadStruct::operator ==

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 26 · prototype

```
bool FTestPayloadStruct::operator ==(const FTestPayloadStruct &) const
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1255022"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 46 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FTestDynamicDelegate0)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate0). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1255023"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 47 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegate1,int16,Int)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate1,int16,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255024"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 48 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FTestDynamicDelegate2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255025"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 49 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FTestDynamicDelegate3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255026"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 50 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FTestDynamicDelegate4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255027"></a>

## DECLARE_DYNAMIC_DELEGATE_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 51 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FiveParams(FTestDynamicDelegate5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:88  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255028"></a>

## DECLARE_DYNAMIC_DELEGATE_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 52 · prototype

```
DECLARE_DYNAMIC_DELEGATE_SixParams(FTestDynamicDelegate6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:97  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255029"></a>

## DECLARE_DYNAMIC_DELEGATE_SevenParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 53 · prototype

```
DECLARE_DYNAMIC_DELEGATE_SevenParams(FTestDynamicDelegate7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegate7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:106  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1255030"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 55 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FTestDynamicMulticastDelegate0)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate0). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1255031"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 56 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegate1,int16,Int)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate1,int16,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255032"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 57 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FTestDynamicMulticastDelegate2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255033"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 58 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FTestDynamicMulticastDelegate3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255034"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 59 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FTestDynamicMulticastDelegate4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255035"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 60 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FTestDynamicMulticastDelegate5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255036"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 61 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams(FTestDynamicMulticastDelegate6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:98  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255037"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 62 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams(FTestDynamicMulticastDelegate7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegate7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:107  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1255038"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 64 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(int,FTestDynamicDelegateRetInt0)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt0). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1255039"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 65 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(int,FTestDynamicDelegateRetInt1,int16,Int)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt1,int16,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1255040"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 66 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(int,FTestDynamicDelegateRetInt2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255041"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 67 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams(int,FTestDynamicDelegateRetInt3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:73  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255042"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 68 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_FourParams(int,FTestDynamicDelegateRetInt4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:82  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255043"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 69 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_FiveParams(int,FTestDynamicDelegateRetInt5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:91  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255044"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 70 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_SixParams(int,FTestDynamicDelegateRetInt6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:100  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255045"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_SevenParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 71 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_SevenParams(int,FTestDynamicDelegateRetInt7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (int,FTestDynamicDelegateRetInt7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:109  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1255046"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 73 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(FString,FTestDynamicDelegateRetStr0)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr0). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1255047"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 74 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(FString,FTestDynamicDelegateRetStr1,int16,Int)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr1,int16,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1255048"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 75 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(FString,FTestDynamicDelegateRetStr2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr2,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255049"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 76 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams(FString,FTestDynamicDelegateRetStr3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr3,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:73  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255050"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 77 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_FourParams(FString,FTestDynamicDelegateRetStr4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr4,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:82  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255051"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 78 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_FiveParams(FString,FTestDynamicDelegateRetStr5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr5,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:91  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255052"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 79 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_SixParams(FString,FTestDynamicDelegateRetStr6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr6,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:100  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255053"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_SevenParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 80 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_SevenParams(FString,FTestDynamicDelegateRetStr7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FTestDynamicDelegateRetStr7,int16,Int,ETestUnscopedEnum::Type,UnscopedEnum,FString,Str,const UDynamicDelegateTestObject *,Ptr,FName,Name,bool,bBool,TWeakObjectPtr<UDynamicDelegateTestObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:109  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1255054"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 82 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOut1,int16 &,Int)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut1,int16 &,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255055"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 83 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FTestDynamicDelegateOut2,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut2,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255056"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 84 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FTestDynamicDelegateOut3,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut3,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255057"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 85 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FTestDynamicDelegateOut4,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut4,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255058"></a>

## DECLARE_DYNAMIC_DELEGATE_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 86 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FiveParams(FTestDynamicDelegateOut5,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut5,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:88  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255059"></a>

## DECLARE_DYNAMIC_DELEGATE_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 87 · prototype

```
DECLARE_DYNAMIC_DELEGATE_SixParams(FTestDynamicDelegateOut6,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool,TWeakObjectPtr<UDynamicDelegateTestObject> &,WeakPtr)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOut6,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool,TWeakObjectPtr<UDynamicDelegateTestObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:97  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255060"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 90 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOut1,int16 &,Int)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut1,int16 &,Int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255061"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 91 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FTestDynamicMulticastDelegateOut2,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut2,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1255062"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 92 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FTestDynamicMulticastDelegateOut3,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut3,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1255063"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 93 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FTestDynamicMulticastDelegateOut4,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut4,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1255064"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 94 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FTestDynamicMulticastDelegateOut5,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut5,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1255065"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 95 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SixParams(FTestDynamicMulticastDelegateOut6,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool,TWeakObjectPtr<UDynamicDelegateTestObject> &,WeakPtr)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOut6,int16 &,Int,TEnumAsByte<ETestUnscopedEnum::Type> &,UnscopedEnum,FString &,Str,FName &,Name,bool &,bBool,TWeakObjectPtr<UDynamicDelegateTestObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:98  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name))
```

<a id="sym-1255066"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 101 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateFloat,float,Float)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateFloat,float,Float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255067"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 102 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateDouble,double,Double)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateDouble,double,Double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255068"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 103 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateByte,uint8,Byte)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateByte,uint8,Byte). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255069"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 104 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateInt64,int64,Int64)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateInt64,int64,Int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255070"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 105 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateText,FText,Text)
```

Явное объявление · строки 105–105

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateText,FText,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255071"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 106 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateStruct,FTestPayloadStruct,Struct)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateStruct,FTestPayloadStruct,Struct). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255072"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 107 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateVector,FVector,Vector)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateVector,FVector,Vector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255073"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 108 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateIntArray,TArray<int32>,IntArray)
```

Явное объявление · строки 108–108

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateIntArray,TArray<int32>,IntArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255074"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 109 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateScopedEnum,ETestScopedEnum,Enum)
```

Явное объявление · строки 109–109

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateScopedEnum,ETestScopedEnum,Enum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255075"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 110 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateIntSet,TSet<int32>,IntSet)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateIntSet,TSet<int32>,IntSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255076"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 111 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOptionalInt,TOptional<int32>,OptionalInt)
```

Явное объявление · строки 111–111

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOptionalInt,TOptional<int32>,OptionalInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255077"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 113 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateFloat,float,Float)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateFloat,float,Float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255078"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 114 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateDouble,double,Double)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateDouble,double,Double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255079"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 115 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateByte,uint8,Byte)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateByte,uint8,Byte). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255080"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 116 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateInt64,int64,Int64)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateInt64,int64,Int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255081"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 117 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateText,FText,Text)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateText,FText,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255082"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 118 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateStruct,FTestPayloadStruct,Struct)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateStruct,FTestPayloadStruct,Struct). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255083"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 119 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateVector,FVector,Vector)
```

Явное объявление · строки 119–119

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateVector,FVector,Vector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255084"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 120 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateIntArray,TArray<int32>,IntArray)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateIntArray,TArray<int32>,IntArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255085"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 121 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateScopedEnum,ETestScopedEnum,Enum)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateScopedEnum,ETestScopedEnum,Enum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255086"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 122 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateIntSet,TSet<int32>,IntSet)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateIntSet,TSet<int32>,IntSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255087"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 123 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOptionalInt,TOptional<int32>,OptionalInt)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOptionalInt,TOptional<int32>,OptionalInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255088"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 126 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutFloat,float &,Float)
```

Явное объявление · строки 126–126

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutFloat,float &,Float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255089"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 127 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutDouble,double &,Double)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutDouble,double &,Double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255090"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 128 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutByte,uint8 &,Byte)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutByte,uint8 &,Byte). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255091"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 129 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutInt64,int64 &,Int64)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutInt64,int64 &,Int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255092"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 130 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutText,FText &,Text)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutText,FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255093"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 131 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutStruct,FTestPayloadStruct &,Struct)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutStruct,FTestPayloadStruct &,Struct). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255094"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 132 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutVector,FVector &,Vector)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutVector,FVector &,Vector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255095"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 133 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutScopedEnum,ETestScopedEnum &,Enum)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutScopedEnum,ETestScopedEnum &,Enum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255096"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 134 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutIntArray,TArray<int32> &,IntArray)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutIntArray,TArray<int32> &,IntArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255097"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 135 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutIntSet,TSet<int32> &,IntSet)
```

Явное объявление · строки 135–135

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutIntSet,TSet<int32> &,IntSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255098"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 136 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTestDynamicDelegateOutOptionalInt,TOptional<int32> &,OptionalInt)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (FTestDynamicDelegateOutOptionalInt,TOptional<int32> &,OptionalInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255099"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 138 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutFloat,float &,Float)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutFloat,float &,Float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255100"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 139 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutDouble,double &,Double)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutDouble,double &,Double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255101"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 140 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutByte,uint8 &,Byte)
```

Явное объявление · строки 140–140

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutByte,uint8 &,Byte). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255102"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 141 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutInt64,int64 &,Int64)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutInt64,int64 &,Int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255103"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 142 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutText,FText &,Text)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutText,FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255104"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 143 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutStruct,FTestPayloadStruct &,Struct)
```

Явное объявление · строки 143–143

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutStruct,FTestPayloadStruct &,Struct). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255105"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 144 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutVector,FVector &,Vector)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutVector,FVector &,Vector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255106"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 145 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutScopedEnum,ETestScopedEnum &,Enum)
```

Явное объявление · строки 145–145

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutScopedEnum,ETestScopedEnum &,Enum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255107"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 146 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutIntArray,TArray<int32> &,IntArray)
```

Явное объявление · строки 146–146

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutIntArray,TArray<int32> &,IntArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255108"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 147 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutIntSet,TSet<int32> &,IntSet)
```

Явное объявление · строки 147–147

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutIntSet,TSet<int32> &,IntSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255109"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 148 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTestDynamicMulticastDelegateOutOptionalInt,TOptional<int32> &,OptionalInt)
```

Явное объявление · строки 148–148

```
Объявляет многоадресный делегат. Аргументы объявления — (FTestDynamicMulticastDelegateOutOptionalInt,TOptional<int32> &,OptionalInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1255110"></a>

## UDynamicDelegateTestObject::UDynamicDelegateTestObject

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 156 · prototype

```
UDynamicDelegateTestObject::UDynamicDelegateTestObject()
```

[Разбор связанной реализации](symbols-1255.md#sym-1254935)

<a id="sym-1255111"></a>

## UDynamicDelegateTestObject::Func0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 158 · prototype

```
void UDynamicDelegateTestObject::Func0()
```

[Разбор связанной реализации](symbols-1255.md#sym-1254936)

<a id="sym-1255112"></a>

## UDynamicDelegateTestObject::Func1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 159 · prototype

```
void UDynamicDelegateTestObject::Func1(int16 Int)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254937)

<a id="sym-1255113"></a>

## UDynamicDelegateTestObject::Func2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 160 · prototype

```
void UDynamicDelegateTestObject::Func2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254938)

<a id="sym-1255114"></a>

## UDynamicDelegateTestObject::Func3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 161 · prototype

```
void UDynamicDelegateTestObject::Func3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254939)

<a id="sym-1255115"></a>

## UDynamicDelegateTestObject::Func4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 162 · prototype

```
void UDynamicDelegateTestObject::Func4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254940)

<a id="sym-1255116"></a>

## UDynamicDelegateTestObject::Func5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 163 · prototype

```
void UDynamicDelegateTestObject::Func5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254941)

<a id="sym-1255117"></a>

## UDynamicDelegateTestObject::Func6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 164 · prototype

```
void UDynamicDelegateTestObject::Func6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254942)

<a id="sym-1255118"></a>

## UDynamicDelegateTestObject::Func7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 165 · prototype

```
void UDynamicDelegateTestObject::Func7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254943)

<a id="sym-1255119"></a>

## UDynamicDelegateTestObject::ConstFunc0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 167 · prototype

```
void UDynamicDelegateTestObject::ConstFunc0() const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254944)

<a id="sym-1255120"></a>

## UDynamicDelegateTestObject::ConstFunc1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 168 · prototype

```
void UDynamicDelegateTestObject::ConstFunc1(int16 Int) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254945)

<a id="sym-1255121"></a>

## UDynamicDelegateTestObject::ConstFunc2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 169 · prototype

```
void UDynamicDelegateTestObject::ConstFunc2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254946)

<a id="sym-1255122"></a>

## UDynamicDelegateTestObject::ConstFunc3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 170 · prototype

```
void UDynamicDelegateTestObject::ConstFunc3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254947)

<a id="sym-1255123"></a>

## UDynamicDelegateTestObject::ConstFunc4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 171 · prototype

```
void UDynamicDelegateTestObject::ConstFunc4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254948)

<a id="sym-1255124"></a>

## UDynamicDelegateTestObject::ConstFunc5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 172 · prototype

```
void UDynamicDelegateTestObject::ConstFunc5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254949)

<a id="sym-1255125"></a>

## UDynamicDelegateTestObject::ConstFunc6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 173 · prototype

```
void UDynamicDelegateTestObject::ConstFunc6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254950)

<a id="sym-1255126"></a>

## UDynamicDelegateTestObject::ConstFunc7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 174 · prototype

```
void UDynamicDelegateTestObject::ConstFunc7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254951)

<a id="sym-1255127"></a>

## UDynamicDelegateTestObject::FuncRetInt0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 176 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt0()
```

[Разбор связанной реализации](symbols-1255.md#sym-1254952)

<a id="sym-1255128"></a>

## UDynamicDelegateTestObject::FuncRetInt1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 177 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt1(int16 Int)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254953)

<a id="sym-1255129"></a>

## UDynamicDelegateTestObject::FuncRetInt2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 178 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254954)

<a id="sym-1255130"></a>

## UDynamicDelegateTestObject::FuncRetInt3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 179 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254955)

<a id="sym-1255131"></a>

## UDynamicDelegateTestObject::FuncRetInt4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 180 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254956)

<a id="sym-1255132"></a>

## UDynamicDelegateTestObject::FuncRetInt5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 181 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254957)

<a id="sym-1255133"></a>

## UDynamicDelegateTestObject::FuncRetInt6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 182 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254958)

<a id="sym-1255134"></a>

## UDynamicDelegateTestObject::FuncRetInt7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 183 · prototype

```
int UDynamicDelegateTestObject::FuncRetInt7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254959)

<a id="sym-1255135"></a>

## UDynamicDelegateTestObject::FuncRetStr0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 185 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr0()
```

[Разбор связанной реализации](symbols-1255.md#sym-1254960)

<a id="sym-1255136"></a>

## UDynamicDelegateTestObject::FuncRetStr1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 186 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr1(int16 Int)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254961)

<a id="sym-1255137"></a>

## UDynamicDelegateTestObject::FuncRetStr2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 187 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254962)

<a id="sym-1255138"></a>

## UDynamicDelegateTestObject::FuncRetStr3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 188 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254963)

<a id="sym-1255139"></a>

## UDynamicDelegateTestObject::FuncRetStr4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 189 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254964)

<a id="sym-1255140"></a>

## UDynamicDelegateTestObject::FuncRetStr5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 190 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254965)

<a id="sym-1255141"></a>

## UDynamicDelegateTestObject::FuncRetStr6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 191 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254966)

<a id="sym-1255142"></a>

## UDynamicDelegateTestObject::FuncRetStr7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 192 · prototype

```
FString UDynamicDelegateTestObject::FuncRetStr7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254967)

<a id="sym-1255143"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 194 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt0() const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254968)

<a id="sym-1255144"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 195 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt1(int16 Int) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254969)

<a id="sym-1255145"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 196 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254970)

<a id="sym-1255146"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 197 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254971)

<a id="sym-1255147"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 198 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254972)

<a id="sym-1255148"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 199 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254973)

<a id="sym-1255149"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 200 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254974)

<a id="sym-1255150"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 201 · prototype

```
int UDynamicDelegateTestObject::ConstFuncRetInt7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254975)

<a id="sym-1255151"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 203 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr0() const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254976)

<a id="sym-1255152"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 204 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr1(int16 Int) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254977)

<a id="sym-1255153"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 205 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254978)

<a id="sym-1255154"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 206 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254979)

<a id="sym-1255155"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 207 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254980)

<a id="sym-1255156"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 208 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254981)

<a id="sym-1255157"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 209 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254982)

<a id="sym-1255158"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 210 · prototype

```
FString UDynamicDelegateTestObject::ConstFuncRetStr7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakPtr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254983)

<a id="sym-1255159"></a>

## UDynamicDelegateTestObject::FuncOut1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 213 · prototype

```
void UDynamicDelegateTestObject::FuncOut1(int16 & Int)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254984)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255160"></a>

## UDynamicDelegateTestObject::FuncOut2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 214 · prototype

```
void UDynamicDelegateTestObject::FuncOut2(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254985)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255161"></a>

## UDynamicDelegateTestObject::FuncOut3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 215 · prototype

```
void UDynamicDelegateTestObject::FuncOut3(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254986)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255162"></a>

## UDynamicDelegateTestObject::FuncOut4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 216 · prototype

```
void UDynamicDelegateTestObject::FuncOut4(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254987)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255163"></a>

## UDynamicDelegateTestObject::FuncOut5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 217 · prototype

```
void UDynamicDelegateTestObject::FuncOut5(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254988)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255164"></a>

## UDynamicDelegateTestObject::FuncOut6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 218 · prototype

```
void UDynamicDelegateTestObject::FuncOut6(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool,TWeakObjectPtr<UDynamicDelegateTestObject> & WeakPtr)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254989)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255165"></a>

## UDynamicDelegateTestObject::ConstFuncOut1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 221 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut1(int16 & Int) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254990)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255166"></a>

## UDynamicDelegateTestObject::ConstFuncOut2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 222 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut2(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254991)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255167"></a>

## UDynamicDelegateTestObject::ConstFuncOut3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 223 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut3(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254992)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255168"></a>

## UDynamicDelegateTestObject::ConstFuncOut4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 224 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut4(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254993)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255169"></a>

## UDynamicDelegateTestObject::ConstFuncOut5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 225 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut5(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254994)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255170"></a>

## UDynamicDelegateTestObject::ConstFuncOut6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 226 · prototype

```
void UDynamicDelegateTestObject::ConstFuncOut6(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool,TWeakObjectPtr<UDynamicDelegateTestObject> & WeakPtr) const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254995)

Комментарий исходника

```
Pointer out params aren't currently supported
```

<a id="sym-1255171"></a>

## UDynamicDelegateTestObject::FuncFloat

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 229 · prototype

```
void UDynamicDelegateTestObject::FuncFloat(float Float)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254996)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255172"></a>

## UDynamicDelegateTestObject::FuncDouble

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 230 · prototype

```
void UDynamicDelegateTestObject::FuncDouble(double Double)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254997)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255173"></a>

## UDynamicDelegateTestObject::FuncByte

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 231 · prototype

```
void UDynamicDelegateTestObject::FuncByte(uint8 Byte)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254998)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255174"></a>

## UDynamicDelegateTestObject::FuncInt64

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 232 · prototype

```
void UDynamicDelegateTestObject::FuncInt64(int64 Int64)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254999)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255175"></a>

## UDynamicDelegateTestObject::FuncText

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 233 · prototype

```
void UDynamicDelegateTestObject::FuncText(FText Text)
```

[Разбор связанной реализации](symbols-1255.md#sym-1255000)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255176"></a>

## UDynamicDelegateTestObject::FuncStruct

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 234 · prototype

```
void UDynamicDelegateTestObject::FuncStruct(FTestPayloadStruct Struct)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255001)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255177"></a>

## UDynamicDelegateTestObject::FuncVector

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 235 · prototype

```
void UDynamicDelegateTestObject::FuncVector(FVector Vector)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255002)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255178"></a>

## UDynamicDelegateTestObject::FuncIntArray

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 236 · prototype

```
void UDynamicDelegateTestObject::FuncIntArray(TArray<int32> IntArray)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255003)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255179"></a>

## UDynamicDelegateTestObject::FuncScopedEnum

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 237 · prototype

```
void UDynamicDelegateTestObject::FuncScopedEnum(ETestScopedEnum Enum)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255004)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255180"></a>

## UDynamicDelegateTestObject::FuncIntSet

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 238 · prototype

```
void UDynamicDelegateTestObject::FuncIntSet(TSet<int32> IntSet)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255005)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255181"></a>

## UDynamicDelegateTestObject::FuncOptionalInt

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 239 · prototype

```
void UDynamicDelegateTestObject::FuncOptionalInt(TOptional<int32> OptionalInt)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255006)

Комментарий исходника

```
Functions for testing additional property types in payload serialization
```

<a id="sym-1255182"></a>

## UDynamicDelegateTestObject::FuncOutFloat

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 242 · prototype

```
void UDynamicDelegateTestObject::FuncOutFloat(float & Float)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255007)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255183"></a>

## UDynamicDelegateTestObject::FuncOutDouble

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 243 · prototype

```
void UDynamicDelegateTestObject::FuncOutDouble(double & Double)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255008)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255184"></a>

## UDynamicDelegateTestObject::FuncOutByte

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 244 · prototype

```
void UDynamicDelegateTestObject::FuncOutByte(uint8 & Byte)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255009)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255185"></a>

## UDynamicDelegateTestObject::FuncOutInt64

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 245 · prototype

```
void UDynamicDelegateTestObject::FuncOutInt64(int64 & Int64)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255010)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255186"></a>

## UDynamicDelegateTestObject::FuncOutText

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 246 · prototype

```
void UDynamicDelegateTestObject::FuncOutText(FText & Text)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255011)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255187"></a>

## UDynamicDelegateTestObject::FuncOutStruct

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 247 · prototype

```
void UDynamicDelegateTestObject::FuncOutStruct(FTestPayloadStruct & Struct)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255012)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255188"></a>

## UDynamicDelegateTestObject::FuncOutVector

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 248 · prototype

```
void UDynamicDelegateTestObject::FuncOutVector(FVector & Vector)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255013)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255189"></a>

## UDynamicDelegateTestObject::FuncOutScopedEnum

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 249 · prototype

```
void UDynamicDelegateTestObject::FuncOutScopedEnum(ETestScopedEnum & Enum)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255014)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255190"></a>

## UDynamicDelegateTestObject::FuncOutIntArray

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 250 · prototype

```
void UDynamicDelegateTestObject::FuncOutIntArray(TArray<int32> & IntArray)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255015)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255191"></a>

## UDynamicDelegateTestObject::FuncOutIntSet

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 251 · prototype

```
void UDynamicDelegateTestObject::FuncOutIntSet(TSet<int32> & IntSet)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255016)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255192"></a>

## UDynamicDelegateTestObject::FuncOutOptionalInt

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 252 · prototype

```
void UDynamicDelegateTestObject::FuncOutOptionalInt(TOptional<int32> & OptionalInt)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255017)

Комментарий исходника

```
Out-parameter functions for additional property types
```

<a id="sym-1255193"></a>

## UDynamicDelegateTestObject::RunTests

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.h, строка 254 · prototype

```
void UDynamicDelegateTestObject::RunTests()
```

[Разбор связанной реализации](symbols-1256.md#sym-1255020)

<a id="sym-1255194"></a>

## UE::FDynamicallyTypedValueType::FDynamicallyTypedValueType

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 38 · function

```
UE::FDynamicallyTypedValueType::FDynamicallyTypedValueType(SIZE_T InNumBytes,uint8 InMinAlignmentLogTwo,EContainsReferences InContainsReferences)
```

AST · строки 38–43

```
39 Инициализирует — : NumBytes(InNumBytes) , MinAlignmentLogTwo(InMinAlignmentLogTwo) , ContainsReferences(InContainsReferences)
42 Пустое тело функции.
```

<a id="sym-1255195"></a>

## UE::FDynamicallyTypedValueType::MarkReachable

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 46 · prototype

```
void UE::FDynamicallyTypedValueType::MarkReachable(FReferenceCollector & Collector)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255196"></a>

## UE::FDynamicallyTypedValueType::MarkValueReachable

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 49 · prototype

```
void UE::FDynamicallyTypedValueType::MarkValueReachable(void * Data,FReferenceCollector & Collector) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255197"></a>

## UE::FDynamicallyTypedValueType::InitializeValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 51 · prototype

```
void UE::FDynamicallyTypedValueType::InitializeValue(void * Data) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255198"></a>

## UE::FDynamicallyTypedValueType::InitializeValueFrom

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 52 · prototype

```
void UE::FDynamicallyTypedValueType::InitializeValueFrom(void * DestData,const void * SourceData,const Verse::FRuntimeType & SourceType) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255199"></a>

## UE::FDynamicallyTypedValueType::InitializeValueFromCopy

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 53 · prototype

```
void UE::FDynamicallyTypedValueType::InitializeValueFromCopy(void * DestData,const void * SourceData) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255200"></a>

## UE::FDynamicallyTypedValueType::DestroyValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 54 · prototype

```
void UE::FDynamicallyTypedValueType::DestroyValue(void * Data) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255201"></a>

## UE::FDynamicallyTypedValueType::ToVValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 57 · prototype

```
::Verse::VValue UE::FDynamicallyTypedValueType::ToVValue(::Verse::FAllocationContext Context,const void * Data) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255202"></a>

## UE::FDynamicallyTypedValueType::SerializeValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 60 · prototype

```
void UE::FDynamicallyTypedValueType::SerializeValue(FStructuredArchive::FSlot Slot,void * Data,const void * DefaultData) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255203"></a>

## UE::FDynamicallyTypedValueType::GetValueHash

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 62 · prototype

```
uint32 UE::FDynamicallyTypedValueType::GetValueHash(const void * Data) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255204"></a>

## UE::FDynamicallyTypedValueType::AreIdentical

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 63 · prototype

```
bool UE::FDynamicallyTypedValueType::AreIdentical(const void * DataA,const void * DataB) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255205"></a>

## UE::FDynamicallyTypedValueType::GetNumBytes

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 65 · function

```
SIZE_T UE::FDynamicallyTypedValueType::GetNumBytes() const
```

AST · строки 65–65

```
65 Возвращает NumBytes
```

<a id="sym-1255206"></a>

## UE::FDynamicallyTypedValueType::GetMinAlignmentLogTwo

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 66 · function

```
uint8 UE::FDynamicallyTypedValueType::GetMinAlignmentLogTwo() const
```

AST · строки 66–66

```
66 Возвращает MinAlignmentLogTwo
```

<a id="sym-1255207"></a>

## UE::FDynamicallyTypedValueType::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 67 · function

```
uint32 UE::FDynamicallyTypedValueType::GetMinAlignment() const
```

AST · строки 67–67

```
67 Возвращает 1u << MinAlignmentLogTwo
```

<a id="sym-1255208"></a>

## UE::FDynamicallyTypedValueType::GetContainsReferences

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 68 · function

```
EContainsReferences UE::FDynamicallyTypedValueType::GetContainsReferences() const
```

AST · строки 68–68

```
68 Возвращает ContainsReferences
```

<a id="sym-1255209"></a>

## UE::FDynamicallyTypedValueType::ForEachSubobject

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 70 · prototype

```
void UE::FDynamicallyTypedValueType::ForEachSubobject(const void * Data,TFunctionRef<void (const UObject *)> ObjectFunc) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255210"></a>

## UE::FDynamicallyTypedValue::NullType

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 81 · prototype

```
FDynamicallyTypedValueType & UE::FDynamicallyTypedValue::NullType()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242898)

<a id="sym-1255211"></a>

## UE::FDynamicallyTypedValue::FDynamicallyTypedValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 83 · function

```
UE::FDynamicallyTypedValue::FDynamicallyTypedValue()
```

AST с фрагментами · строки 83–92

```
91 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { InitializeToNull(); }
```

<a id="sym-1255212"></a>

## UE::FDynamicallyTypedValue::FDynamicallyTypedValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 95 · function

```
UE::FDynamicallyTypedValue::FDynamicallyTypedValue(const FDynamicallyTypedValue & Copyee)
```

AST · строки 95–95

```
95 Инициализирует — : FDynamicallyTypedValue()
95 Вызывает InitializeFromCopy(Copyee)
```

<a id="sym-1255213"></a>

## UE::FDynamicallyTypedValue::FDynamicallyTypedValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 98 · function

```
UE::FDynamicallyTypedValue::FDynamicallyTypedValue(FDynamicallyTypedValue && Movee)
```

AST · строки 98–98

```
98 Инициализирует — : FDynamicallyTypedValue()
98 Вызывает InitializeFromMove(MoveTemp(Movee))
```

<a id="sym-1255214"></a>

## UE::FDynamicallyTypedValue::~FDynamicallyTypedValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 100 · function

```
UE::FDynamicallyTypedValue::~FDynamicallyTypedValue()
```

Передаёт управление Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает Deinit()
```

<a id="sym-1255215"></a>

## UE::FDynamicallyTypedValue::operator =

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 102 · function

```
FDynamicallyTypedValue & UE::FDynamicallyTypedValue::operator =(const FDynamicallyTypedValue & Copyee)
```

Границы Ctags · строки 102–110

```
104 Если (this != &Copyee)
106   Вызывает Deinit()
107   Вызывает InitializeFromCopy(Copyee)
109 Возвращает *this
```

<a id="sym-1255216"></a>

## UE::FDynamicallyTypedValue::operator =

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 111 · function

```
FDynamicallyTypedValue & UE::FDynamicallyTypedValue::operator =(FDynamicallyTypedValue && Movee)
```

Границы Ctags · строки 111–119

```
113 Если (this != &Movee)
115   Вызывает Deinit()
116   Вызывает InitializeFromMove(MoveTemp(Movee))
118 Возвращает *this
```

<a id="sym-1255217"></a>

## UE::FDynamicallyTypedValue::GetDataPointer

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 122 · function

```
const void * UE::FDynamicallyTypedValue::GetDataPointer() const
```

AST · строки 122–122

```
122 Возвращает IsInline() ? &InlineData : HeapData
```

<a id="sym-1255218"></a>

## UE::FDynamicallyTypedValue::GetDataPointer

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 123 · function

```
void * UE::FDynamicallyTypedValue::GetDataPointer()
```

AST · строки 123–123

```
123 Возвращает IsInline() ? &InlineData : HeapData
```

<a id="sym-1255219"></a>

## UE::FDynamicallyTypedValue::GetType

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 126 · function

```
FDynamicallyTypedValueType & UE::FDynamicallyTypedValue::GetType() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Type ? *Type : NullType()
```

<a id="sym-1255220"></a>

## UE::FDynamicallyTypedValue::SetToNull

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 132 · function

```
void UE::FDynamicallyTypedValue::SetToNull()
```

AST · строки 132–136

```
134 Вызывает Deinit()
135 Вызывает InitializeToNull()
```

<a id="sym-1255221"></a>

## UE::FDynamicallyTypedValue::InitializeAsType

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 139 · function

```
void UE::FDynamicallyTypedValue::InitializeAsType(FDynamicallyTypedValueType & NewType)
```

AST · строки 139–147

```
141 Вызывает check(&NewType != nullptr)
142 Вызывает Deinit()
143 Записывает в Type значение &NewType
144 Вызывает AllocateData()
145 Вызывает Type->InitializeValue(GetDataPointer())
146 Вызывает MarkTypeReachableIfIncrementalReachabilityPending()
```

<a id="sym-1255222"></a>

## UE::FDynamicallyTypedValue::ToVValue

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 150 · function

```
::Verse::VValue UE::FDynamicallyTypedValue::ToVValue(::Verse::FAllocationContext Context) const
```

AST · строки 150–153

```
152 Возвращает Type->ToVValue(Context, GetDataPointer())
```

<a id="sym-1255223"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 157 · function

```
uint32 UE::GetTypeHash(const FDynamicallyTypedValue & DynamicallyTypedValue)
```

AST · строки 157–160

```
159 Возвращает DynamicallyTypedValue.GetType().GetValueHash(DynamicallyTypedValue.GetDataPointer())
```

<a id="sym-1255224"></a>

## UE::FDynamicallyTypedValue::ForEachSubobject

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 163 · function

```
void UE::FDynamicallyTypedValue::ForEachSubobject(TFunctionRef<void (const UObject *)> ObjectFunc) const
```

AST · строки 163–166

```
165 Вызывает Type->ForEachSubobject(GetDataPointer(), ObjectFunc)
```

<a id="sym-1255225"></a>

## UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 169 · function

```
void UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending()
```

AST · строки 169–191

```
171 Операция — struct FTypeReferenceCollector final : public FReferenceCollector { bool IsIgnoringArchetypeRef() const override { return false; } bool IsIgnoringTransient() const override { return false; } void HandleObjectReference(UObject*& InObject, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { if (InObject) { UE::GC::MarkAsReachable(InObject); } } }
184 Если (UE::GC::GIsIncrementalReachabilityPending && Type)
188   Объявляет — FTypeReferenceCollector Collector;
189   Вызывает Type->MarkReachable(Collector)
```

<a id="sym-1255226"></a>

## UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 173 · function

```
bool UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1255227"></a>

## UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 174 · function

```
bool UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–174

```
174 Возвращает false
```

<a id="sym-1255228"></a>

## UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 175 · function

```
void UE::FDynamicallyTypedValue::MarkTypeReachableIfIncrementalReachabilityPending::FTypeReferenceCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 175–181

```
177 Если (InObject)
179   Вызывает UE::GC::MarkAsReachable(InObject)
```

<a id="sym-1255229"></a>

## UE::FDynamicallyTypedValue::InitializeToNull

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 203 · function

```
void UE::FDynamicallyTypedValue::InitializeToNull()
```

AST · строки 203–208

```
205 Записывает в Type значение &NullType()
206 Записывает в HeapData значение nullptr
207 Вызывает MarkTypeReachableIfIncrementalReachabilityPending()
```

<a id="sym-1255230"></a>

## UE::FDynamicallyTypedValue::Deinit

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 210 · function

```
void UE::FDynamicallyTypedValue::Deinit()
```

AST · строки 210–219

```
212 Если (!Type)
214   Завершает вызов без значения
216 Вызывает Type->DestroyValue(GetDataPointer())
217 Вызывает FreeData()
218 Записывает в Type значение nullptr
```

<a id="sym-1255231"></a>

## UE::FDynamicallyTypedValue::InitializeFromCopy

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 221 · function

```
void UE::FDynamicallyTypedValue::InitializeFromCopy(const FDynamicallyTypedValue & Copyee)
```

AST · строки 221–227

```
223 Записывает в Type значение Copyee.Type
224 Вызывает AllocateData()
225 Вызывает Type->InitializeValueFromCopy(GetDataPointer(), Copyee.GetDataPointer())
226 Вызывает MarkTypeReachableIfIncrementalReachabilityPending()
```

<a id="sym-1255232"></a>

## UE::FDynamicallyTypedValue::InitializeFromMove

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 230 · function

```
void UE::FDynamicallyTypedValue::InitializeFromMove(FDynamicallyTypedValue && Movee)
```

AST · строки 230–240

```
234 Записывает в Type значение Movee.Type
235 Записывает в InlineData значение Movee.InlineData
236 Вызывает MarkTypeReachableIfIncrementalReachabilityPending()
239 Вызывает Movee.InitializeToNull()
```

<a id="sym-1255233"></a>

## UE::FDynamicallyTypedValue::IsInline

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 243 · function

```
bool UE::FDynamicallyTypedValue::IsInline() const
```

AST · строки 243–247

```
245 Возвращает Type->GetNumBytes() <= sizeof(UPTRINT) && Type->GetMinAlignmentLogTwo() <= UE_FORCE_CONSTEVAL(FMath::ConstExprCeilLogTwo(alignof(UPTRINT)))
```

<a id="sym-1255234"></a>

## UE::FDynamicallyTypedValue::AllocateData

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 250 · function

```
void UE::FDynamicallyTypedValue::AllocateData()
```

AST · строки 250–262

```
252 Если (IsInline())
256   Записывает в InlineData значение 0
258 Иначе
260   Записывает в HeapData значение FMemory::Malloc(Type->GetNumBytes(), Type->GetMinAlignment())
```

<a id="sym-1255235"></a>

## UE::FDynamicallyTypedValue::FreeData

Source/Runtime/CoreUObject/Public/UObject/DynamicallyTypedValue.h, строка 265 · function

```
void UE::FDynamicallyTypedValue::FreeData()
```

AST · строки 265–284

```
267 Если (!IsInline())
269   Вызывает FMemory::Free(HeapData)
270   Записывает в HeapData значение nullptr
272 Иначе
272   Если (::AutoRTFM::IsClosed())
282     Записывает в InlineData значение 0
```

<a id="sym-1255236"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 34 · prototype

```
FEnumProperty::FEnumProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1255237"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 36 · function

```
FEnumProperty::FEnumProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 36–36

```
36 Инициализирует — : FEnumProperty(InOwner, InName)
36 Пустое тело функции.
```

<a id="sym-1255238"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 43 · prototype

```
FEnumProperty::FEnumProperty(FFieldVariant InOwner,const UECodeGen_Private::FEnumPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242996)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param Prop Pointer to the compiled in structure describing the property
```

<a id="sym-1255239"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 46 · function

```
FEnumProperty::FEnumProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FNumericProperty * InUnderlyingProperty,int32 InUnderlyingSize,UE::CodeGen::ConstInit::TObjectRefParam<UEnum> InEnum)
```

AST · строки 46–56

```
52 Инициализирует — : Super(InBaseParams.SetElementSize(InUnderlyingSize)) , UnderlyingProp(InUnderlyingProperty) , Enum(InEnum)
55 Пустое тело функции.
```

<a id="sym-1255240"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 61 · prototype

```
FEnumProperty::FEnumProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242997)

<a id="sym-1255241"></a>

## FEnumProperty::~FEnumProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 63 · prototype

```
FEnumProperty::~FEnumProperty()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242998)

<a id="sym-1255242"></a>

## FEnumProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 66 · prototype

```
void FEnumProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243003)

Комментарий исходника

```
UObject interface
```

<a id="sym-1255243"></a>

## FEnumProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 67 · prototype

```
void FEnumProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243004)

<a id="sym-1255244"></a>

## FEnumProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 68 · prototype

```
void FEnumProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243009)

<a id="sym-1255245"></a>

## FEnumProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 70 · prototype

```
void FEnumProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242606)

<a id="sym-1255246"></a>

## FEnumProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 75 · prototype

```
void FEnumProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242999)

Комментарий исходника

```
Field interface
```

<a id="sym-1255247"></a>

## FEnumProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 76 · prototype

```
FField * FEnumProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243017)

<a id="sym-1255248"></a>

## FEnumProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 77 · prototype

```
void FEnumProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243018)

<a id="sym-1255249"></a>

## FEnumProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 80 · prototype

```
void FEnumProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1243.md#sym-1243000)

Комментарий исходника

```
UField interface
```

<a id="sym-1255250"></a>

## FEnumProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 84 · prototype

```
FString FEnumProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243008)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1255251"></a>

## FEnumProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 85 · prototype

```
FString FEnumProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243005)

<a id="sym-1255252"></a>

## FEnumProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 86 · prototype

```
void FEnumProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243010)

<a id="sym-1255253"></a>

## FEnumProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 87 · prototype

```
bool FEnumProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243011)

<a id="sym-1255254"></a>

## FEnumProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 88 · prototype

```
void FEnumProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243001)

<a id="sym-1255255"></a>

## FEnumProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 89 · prototype

```
bool FEnumProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243002)

<a id="sym-1255256"></a>

## FEnumProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 90 · prototype

```
void FEnumProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243006)

<a id="sym-1255257"></a>

## FEnumProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 91 · prototype

```
const TCHAR * FEnumProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243007)

<a id="sym-1255258"></a>

## FEnumProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 92 · prototype

```
int32 FEnumProperty::GetMinAlignment() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243012)

<a id="sym-1255259"></a>

## FEnumProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 93 · prototype

```
bool FEnumProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243013)

<a id="sym-1255260"></a>

## FEnumProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 94 · prototype

```
EConvertFromTypeResult FEnumProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243014)

<a id="sym-1255261"></a>

## FEnumProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 96 · prototype

```
void FEnumProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243015)

<a id="sym-1255262"></a>

## FEnumProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 98 · prototype

```
bool FEnumProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243020)

<a id="sym-1255263"></a>

## FEnumProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 99 · prototype

```
void FEnumProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243021)

<a id="sym-1255264"></a>

## FEnumProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 100 · prototype

```
bool FEnumProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243022)

<a id="sym-1255265"></a>

## FEnumProperty::SetEnum

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 107 · function

```
void FEnumProperty::SetEnum(UEnum * InEnum)
```

AST · строки 107–111

```
109 Вызывает checkf(!Enum, TEXT("FEnumProperty enum may only be set once"))
110 Записывает в Enum значение InEnum
```

<a id="sym-1255266"></a>

## FEnumProperty::SetEnumForImpersonation

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 117 · function

```
UE_INTERNAL UE_FORCEINLINE_HINT void FEnumProperty::SetEnumForImpersonation(UEnum * InEnum)
```

Выполняет присваивание Enum из InEnum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Enum значение InEnum
```

<a id="sym-1255267"></a>

## FEnumProperty::GetEnum

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 125 · function

```
UE_FORCEINLINE_HINT UEnum * FEnumProperty::GetEnum() const
```

AST · строки 125–128

```
127 Возвращает Enum
```

<a id="sym-1255268"></a>

## FEnumProperty::GetUnderlyingProperty

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 133 · function

```
UE_FORCEINLINE_HINT FNumericProperty * FEnumProperty::GetUnderlyingProperty() const
```

AST · строки 133–136

```
135 Возвращает UnderlyingProp
```

<a id="sym-1255269"></a>

## FEnumProperty::GetMaxNetSerializeBits

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 139 · prototype

```
uint64 FEnumProperty::GetMaxNetSerializeBits() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243019)

Комментарий исходника

```
Returns the number of bits required by NetSerializeItem to encode this enum, based on the maximum value
```

<a id="sym-1255270"></a>

## FEnumProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 141 · function

```
bool FEnumProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–144

```
143 Возвращает false
```

<a id="sym-1255271"></a>

## FEnumProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/EnumProperty.h, строка 147 · prototype

```
uint32 FEnumProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243016)

<a id="sym-1255272"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 52 · prototype

```
ENUM_CLASS_FLAGS(EGCOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1255273"></a>

## IsParallel

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 54 · function

```
bool IsParallel(EGCOptions Options)
```

AST · строки 54–54

```
54 Возвращает !!(Options & EGCOptions::Parallel)
```

<a id="sym-1255274"></a>

## IsEliminatingGarbage

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 56 · function

```
bool IsEliminatingGarbage(EGCOptions Options)
```

AST · строки 56–56

```
56 Возвращает !!(Options & EGCOptions::EliminateGarbage)
```

<a id="sym-1255275"></a>

## FGCInternals::GetResolvedOwner

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 61 · function

```
FUObjectItem * FGCInternals::GetResolvedOwner(FFieldPath & Path)
```

Возвращает результат Path.GetResolvedOwnerItemInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает Path.GetResolvedOwnerItemInternal()
```

<a id="sym-1255276"></a>

## FGCInternals::ClearCachedField

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 62 · function

```
void FGCInternals::ClearCachedField(FFieldPath & Path)
```

Передаёт управление Path.ClearCachedFieldInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает Path.ClearCachedFieldInternal()
```

<a id="sym-1255277"></a>

## FGarbageCollectionTracer::~FGarbageCollectionTracer

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 69 · prototype

```
FGarbageCollectionTracer::~FGarbageCollectionTracer()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255278"></a>

## FGarbageCollectionTracer::PerformReachabilityAnalysisOnObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 70 · prototype

```
void FGarbageCollectionTracer::PerformReachabilityAnalysisOnObjects(UE::GC::FWorkerContext * Context,EGCOptions Options)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255279"></a>

## UE::GC::FPrefetchingObjectIterator::FPrefetchingObjectIterator

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 94 · function

```
UE::GC::FPrefetchingObjectIterator::FPrefetchingObjectIterator(TConstArrayView<UObject * > Objects)
```

AST · строки 94–98

```
95 Инициализирует — : It(Objects.begin()) , End(Objects.end()) , PrefetchedSchema(Objects.Num() ? &It[1]->GetClass()->ReferenceSchema.Get() : nullptr)
98 Пустое тело функции.
```

<a id="sym-1255280"></a>

## UE::GC::FPrefetchingObjectIterator::Advance

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 100 · function

```
void UE::GC::FPrefetchingObjectIterator::Advance()
```

AST · строки 100–110

```
102 Вызывает FPlatformMisc::Prefetch(PrefetchedSchema->GetWords())
103 Записывает в PrefetchedSchema значение &It[2]->GetClass()->ReferenceSchema.Get()
105 Вызывает UObjectBase::PrefetchOuter(It[6])
106 Вызывает FPlatformMisc::Prefetch(It[6]->GetClass(), offsetof(UClass, ReferenceSchema))
107 Вызывает UObjectBase::PrefetchClass(It[ObjectLookahead])
109 Операция — ++It
```

<a id="sym-1255281"></a>

## UE::GC::FPrefetchingObjectIterator::HasMore

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 112 · function

```
bool UE::GC::FPrefetchingObjectIterator::HasMore() const
```

Результат определяет оператор != для левого операнда It и правого операнда End.

AST · строки 112–112

```
112 Возвращает It != End
```

<a id="sym-1255282"></a>

## UE::GC::FPrefetchingObjectIterator::GetCurrentObject

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 113 · function

```
UObject * UE::GC::FPrefetchingObjectIterator::GetCurrentObject()
```

AST · строки 113–113

```
113 Возвращает *It
```

<a id="sym-1255283"></a>

## UE::GC::PadObjectArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 122 · prototype

```
void UE::GC::PadObjectArray(TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243357)

Комментарий исходника

```
Pad object array for FPrefetchingObjectIterator use
```

<a id="sym-1255284"></a>

## UE::GC::FWorkBlock::GetObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 134 · function

```
TArrayView<UObject * > UE::GC::FWorkBlock::GetObjects()
```

Возвращает результат MakeArrayView с аргументами Objects, ObjectCapacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает MakeArrayView(Objects, ObjectCapacity)
```

<a id="sym-1255285"></a>

## UE::GC::FWorkBlock::GetPadding

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 135 · function

```
TArrayView<UObject * > UE::GC::FWorkBlock::GetPadding()
```

Возвращает результат MakeArrayView с аргументами Objects + ObjectCapacity, ObjectLookahead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает MakeArrayView(Objects + ObjectCapacity, ObjectLookahead)
```

<a id="sym-1255286"></a>

## UE::GC::FWorkBlockifier::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 144 · prototype

```
UE::GC::FWorkBlockifier::UE_NONCOPYABLE(FWorkBlockifier)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255287"></a>

## UE::GC::FWorkBlockifier::FWorkBlockifier

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 145 · prototype

```
UE::GC::FWorkBlockifier::FWorkBlockifier()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255288"></a>

## UE::GC::FWorkBlockifier::~FWorkBlockifier

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 146 · prototype

```
UE::GC::FWorkBlockifier::~FWorkBlockifier()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243377)

<a id="sym-1255289"></a>

## UE::GC::FWorkBlockifier::Init

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 148 · function

```
void UE::GC::FWorkBlockifier::Init()
```

Передаёт управление AllocateWipBlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает AllocateWipBlock()
```

<a id="sym-1255290"></a>

## UE::GC::FWorkBlockifier::SetAsyncQueue

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 149 · function

```
void UE::GC::FWorkBlockifier::SetAsyncQueue(FWorkstealingQueue & Queue)
```

AST · строки 149–149

```
149 Записывает в AsyncQueue значение &Queue
```

<a id="sym-1255291"></a>

## UE::GC::FWorkBlockifier::ResetAsyncQueue

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 150 · prototype

```
void UE::GC::FWorkBlockifier::ResetAsyncQueue()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243378)

<a id="sym-1255292"></a>

## UE::GC::FWorkBlockifier::Add

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 153 · function

```
void UE::GC::FWorkBlockifier::Add(UObject * Object)
```

AST · строки 153–167

```
155 Записывает в *WipIt значение Object
156 Если (++WipIt == Wip->GetPadding().GetData())
158   Если (IsParallel(Options))
160     Вызывает PushFullBlockAsync()
162   Иначе
164     Вызывает PushFullBlockSync()
```

<a id="sym-1255293"></a>

## UE::GC::FWorkBlockifier::PopPartialBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 169 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::PopPartialBlock(int32 & OutNum)
```

AST · строки 169–178

```
171 Если (int32 Num = PartialNum())
173   Записывает в OutNum значение Num
174   Возвращает PopWipBlock()
177 Возвращает nullptr
```

<a id="sym-1255294"></a>

## UE::GC::FWorkBlockifier::PopFullBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 181 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::PopFullBlock()
```

AST · строки 181–184

```
183 Возвращает IsParallel(Options) ? PopFullBlockAsync() : PopFullBlockSync()
```

<a id="sym-1255295"></a>

## UE::GC::FWorkBlockifier::StealFullBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 186 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::StealFullBlock() const
```

Возвращает результат StealAsyncBlock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает StealAsyncBlock()
```

<a id="sym-1255296"></a>

## UE::GC::FWorkBlockifier::FreeOwningBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 191 · prototype

```
void UE::GC::FWorkBlockifier::FreeOwningBlock(UObject * const * BlockObjects)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243376)

<a id="sym-1255297"></a>

## UE::GC::FWorkBlockifier::IsUnused

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 193 · function

```
bool UE::GC::FWorkBlockifier::IsUnused() const
```

AST · строки 193–196

```
195 Возвращает PartialNum() == 0 && SyncQueue == nullptr
```

<a id="sym-1255298"></a>

## UE::GC::FWorkBlockifier::SetWorkerIndex

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 198 · function

```
void UE::GC::FWorkBlockifier::SetWorkerIndex(int32 Idx)
```

Выполняет присваивание WorkerIndex из Idx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в WorkerIndex значение Idx
```

<a id="sym-1255299"></a>

## UE::GC::FWorkBlockifier::GetWorkerIndex

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 199 · function

```
int32 UE::GC::FWorkBlockifier::GetWorkerIndex() const
```

AST · строки 199–199

```
199 Возвращает WorkerIndex
```

<a id="sym-1255300"></a>

## UE::GC::FWorkBlockifier::HasWork

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 201 · function

```
bool UE::GC::FWorkBlockifier::HasWork() const
```

AST · строки 201–204

```
203 Возвращает PartialNum() != 0
```

<a id="sym-1255301"></a>

## UE::GC::FWorkBlockifier::AllocateWipBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 216 · prototype

```
void UE::GC::FWorkBlockifier::AllocateWipBlock()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243375)

<a id="sym-1255302"></a>

## UE::GC::FWorkBlockifier::PushFullBlockSync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 217 · prototype

```
void UE::GC::FWorkBlockifier::PushFullBlockSync()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243379)

<a id="sym-1255303"></a>

## UE::GC::FWorkBlockifier::PushFullBlockAsync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 218 · prototype

```
void UE::GC::FWorkBlockifier::PushFullBlockAsync()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243380)

<a id="sym-1255304"></a>

## UE::GC::FWorkBlockifier::PopFullBlockSync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 219 · prototype

```
FWorkBlock * UE::GC::FWorkBlockifier::PopFullBlockSync()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243381)

<a id="sym-1255305"></a>

## UE::GC::FWorkBlockifier::PopFullBlockAsync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 220 · prototype

```
FWorkBlock * UE::GC::FWorkBlockifier::PopFullBlockAsync()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243382)

<a id="sym-1255306"></a>

## UE::GC::FWorkBlockifier::PopWipBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 221 · prototype

```
FWorkBlock * UE::GC::FWorkBlockifier::PopWipBlock()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243383)

<a id="sym-1255307"></a>

## UE::GC::FWorkBlockifier::StealAsyncBlock

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 222 · prototype

```
FWorkBlock * UE::GC::FWorkBlockifier::StealAsyncBlock() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243384)

<a id="sym-1255308"></a>

## UE::GC::FWorkBlockifier::PartialNum

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 224 · function

```
int32 UE::GC::FWorkBlockifier::PartialNum() const
```

AST · строки 224–227

```
226 Возвращает static_cast<int32>(WipIt - Wip->Objects)
```

<a id="sym-1255309"></a>

## UE::GC::FSlowARO::CallSync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 234 · prototype

```
void UE::GC::FSlowARO::CallSync(uint32 SlowAROIndex,UObject * Object,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243422)

<a id="sym-1255310"></a>

## UE::GC::FSlowARO::TryQueueCall

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 235 · prototype

```
bool UE::GC::FSlowARO::TryQueueCall(uint32 SlowAROIndex,UObject * Object,FWorkerContext & Context)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243423)

<a id="sym-1255311"></a>

## UE::GC::FSlowARO::ProcessUnbalancedCalls

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 236 · prototype

```
void UE::GC::FSlowARO::ProcessUnbalancedCalls(FWorkerContext & Context,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243424)

<a id="sym-1255312"></a>

## UE::GC::FSlowARO::ProcessAllCalls

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 238 · prototype

```
bool UE::GC::FSlowARO::ProcessAllCalls(FWorkerContext & Context,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243425)

Комментарий исходника

```
@return if any calls were made
```

<a id="sym-1255313"></a>

## UE::GC::FProcessorStats::AddObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 250 · function

```
void UE::GC::FProcessorStats::AddObjects(uint32)
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-1255314"></a>

## UE::GC::FProcessorStats::AddReferences

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 251 · function

```
void UE::GC::FProcessorStats::AddReferences(uint32)
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-1255315"></a>

## UE::GC::FProcessorStats::AddVerseCells

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 252 · function

```
void UE::GC::FProcessorStats::AddVerseCells(uint32)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1255316"></a>

## UE::GC::FProcessorStats::TrackPotentialGarbageReference

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 253 · function

```
void UE::GC::FProcessorStats::TrackPotentialGarbageReference(bool)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1255317"></a>

## UE::GC::FProcessorStats::AddStats

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 265 · function

```
void UE::GC::FProcessorStats::AddStats(FProcessorStats Stats)
```

AST · строки 265–271

```
267 Вызывает AddObjects(Stats.NumObjects)
268 Вызывает AddReferences(Stats.NumReferences)
269 Вызывает AddVerseCells(Stats.NumVerseCells)
270 Вызывает TrackPotentialGarbageReference(Stats.bFoundGarbageRef)
```

<a id="sym-1255318"></a>

## UE::GC::FSuspendedStructBatch::ContainsBatchData

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 287 · function

```
bool UE::GC::FSuspendedStructBatch::ContainsBatchData() const
```

AST · строки 287–290

```
289 Возвращает !!Wip
```

<a id="sym-1255319"></a>

## UE::GC::FDebugSchemaStackNode::FDebugSchemaStackNode

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 308 · function

```
UE::GC::FDebugSchemaStackNode::FDebugSchemaStackNode()
```

AST · строки 308–312

```
309 Инициализирует — : Member(0) , Prev(nullptr)
311 Пустое тело функции.
```

<a id="sym-1255320"></a>

## UE::GC::FDebugSchemaStackNode::FDebugSchemaStackNode

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 313 · function

```
UE::GC::FDebugSchemaStackNode::FDebugSchemaStackNode(FSchemaView InSchema,FDebugSchemaStackNode * PrevNode)
```

AST · строки 313–318

```
314 Инициализирует — : Member(0) , Schema(InSchema) , Prev(PrevNode)
317 Пустое тело функции.
```

<a id="sym-1255321"></a>

## UE::GC::FDebugSchemaStackNode::SetMemberId

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 321 · function

```
void UE::GC::FDebugSchemaStackNode::SetMemberId(FMemberId MemberId)
```

AST · строки 321–326

```
323 Ветка препроцессора — #if !UE_BUILD_SHIPPING
324   Записывает в Member значение MemberId
```

<a id="sym-1255322"></a>

## UE::GC::FDebugSchemaStackNode::ToString

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 328 · prototype

```
FString UE::GC::FDebugSchemaStackNode::ToString() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243525)

<a id="sym-1255323"></a>

## UE::GC::FWorkerContext::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 346 · prototype

```
UE::GC::FWorkerContext::UE_NONCOPYABLE(FWorkerContext)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255324"></a>

## UE::GC::FWorkerContext::FWorkerContext

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 347 · prototype

```
UE::GC::FWorkerContext::FWorkerContext()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243361)

<a id="sym-1255325"></a>

## UE::GC::FWorkerContext::~FWorkerContext

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 348 · prototype

```
UE::GC::FWorkerContext::~FWorkerContext()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243362)

<a id="sym-1255326"></a>

## UE::GC::FWorkerContext::GetReferencingObject

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 369 · function

```
UObject * UE::GC::FWorkerContext::GetReferencingObject()
```

AST · строки 369–369

```
369 Возвращает ReferencingObject
```

<a id="sym-1255327"></a>

## UE::GC::FWorkerContext::GetInitialObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 371 · function

```
TConstArrayView<UObject * > UE::GC::FWorkerContext::GetInitialObjects()
```

AST · строки 371–371

```
371 Возвращает InitialObjects
```

<a id="sym-1255328"></a>

## UE::GC::FWorkerContext::ResetInitialObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 372 · function

```
void UE::GC::FWorkerContext::ResetInitialObjects()
```

AST · строки 372–372

```
372 Записывает в InitialObjects значение {}
```

<a id="sym-1255329"></a>

## UE::GC::FWorkerContext::SetInitialObjectsUnpadded

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 375 · function

```
void UE::GC::FWorkerContext::SetInitialObjectsUnpadded(TArray<UObject * > & Objects)
```

AST · строки 375–379

```
377 Вызывает PadObjectArray(Objects)
378 Вызывает SetInitialObjectsPrepadded(Objects)
```

<a id="sym-1255330"></a>

## UE::GC::FWorkerContext::SetInitialObjectsPrepadded

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 382 · function

```
void UE::GC::FWorkerContext::SetInitialObjectsPrepadded(TConstArrayView<UObject * > PaddedObjects)
```

AST · строки 382–386

```
384 Вызывает check(PaddedObjects.IsEmpty() || PaddedObjects.GetData()[PaddedObjects.Num() + ObjectLookahead - 1]->IsValidLowLevel() )
385 Записывает в InitialObjects значение PaddedObjects
```

<a id="sym-1255331"></a>

## UE::GC::FWorkerContext::GetInitialNativeStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 389 · function

```
TConstArrayView<Verse::VNativeStruct * > UE::GC::FWorkerContext::GetInitialNativeStructs()
```

AST · строки 389–389

```
389 Возвращает InitialNativeStructs
```

<a id="sym-1255332"></a>

## UE::GC::FWorkerContext::ResetInitialNativeStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 391 · function

```
void UE::GC::FWorkerContext::ResetInitialNativeStructs()
```

AST · строки 391–391

```
391 Записывает в InitialNativeStructs значение {}
```

<a id="sym-1255333"></a>

## UE::GC::FWorkerContext::SetInitialNativeStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 393 · function

```
void UE::GC::FWorkerContext::SetInitialNativeStructs(TConstArrayView<Verse::VNativeStruct * > NativeStructs)
```

Выполняет присваивание InitialNativeStructs из NativeStructs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в InitialNativeStructs значение NativeStructs
```

<a id="sym-1255334"></a>

## UE::GC::FWorkerContext::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 400 · function

```
int64 UE::GC::FWorkerContext::GetAllocatedSize() const
```

AST · строки 400–403

```
402 Возвращает WeakReferences.GetAllocatedSize() + sizeof(FWorkBlock)
```

<a id="sym-1255335"></a>

## UE::GC::FWorkerContext::GetWorkerIndex

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 405 · function

```
int32 UE::GC::FWorkerContext::GetWorkerIndex() const
```

Возвращает результат ObjectsToSerialize.GetWorkerIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает ObjectsToSerialize.GetWorkerIndex()
```

<a id="sym-1255336"></a>

## UE::GC::FWorkerContext::AllocateWorkerIndex

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 406 · prototype

```
void UE::GC::FWorkerContext::AllocateWorkerIndex()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243363)

<a id="sym-1255337"></a>

## UE::GC::FWorkerContext::FreeWorkerIndex

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 407 · prototype

```
void UE::GC::FWorkerContext::FreeWorkerIndex()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243364)

<a id="sym-1255338"></a>

## UE::GC::FDebugSchemaStackScope::FDebugSchemaStackScope

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 419 · function

```
UE::GC::FDebugSchemaStackScope::FDebugSchemaStackScope(FWorkerContext & InContext,FSchemaView Schema)
```

Границы Ctags · строки 419–428

```
425 Ветка препроцессора — #if !UE_BUILD_SHIPPING
426   Записывает в InContext.SchemaStack значение &Node
```

<a id="sym-1255339"></a>

## UE::GC::FDebugSchemaStackScope::~FDebugSchemaStackScope

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 429 · function

```
UE::GC::FDebugSchemaStackScope::~FDebugSchemaStackScope()
```

AST · строки 429–434

```
431 Ветка препроцессора — #if !UE_BUILD_SHIPPING
432   Записывает в Context.SchemaStack значение Node.Prev
```

<a id="sym-1255340"></a>

## UE::GC::FDebugSchemaStackNoOpScope::FDebugSchemaStackNoOpScope

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 439 · function

```
UE::GC::FDebugSchemaStackNoOpScope::FDebugSchemaStackNoOpScope(FWorkerContext & InContext,FSchemaView Schema)
```

AST · строки 439–441

```
440 Пустое тело функции.
```

<a id="sym-1255341"></a>

## UE::GC::Private::FMemberUnpacked::FMemberUnpacked

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 450 · function

```
UE::GC::Private::FMemberUnpacked::FMemberUnpacked(FMemberPacked In)
```

AST · строки 450–455

```
451 Инициализирует — : Type(static_cast<EMemberType>(In.Type)) , WordOffset(In.WordOffset)
454 Вызывает check(Type < EMemberType::Count)
```

<a id="sym-1255342"></a>

## UE::GC::Private::FMemberWordUnpacked::FMemberWordUnpacked

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 462 · function

```
UE::GC::Private::FMemberWordUnpacked::FMemberWordUnpacked(const FMemberPacked In[4])
```

AST · строки 462–462

```
462 Инициализирует — : Members{In[0], In[1], In[2], In[3]}
462 Пустое тело функции.
```

<a id="sym-1255343"></a>

## UE::GC::Private::FStridedReferenceIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 484 · function

```
UObject * & UE::GC::Private::FStridedReferenceIterator::operator *()
```

Границы Ctags · строки 484–484

```
484 Возвращает *It
```

<a id="sym-1255344"></a>

## UE::GC::Private::FStridedReferenceIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 485 · function

```
FStridedReferenceIterator & UE::GC::Private::FStridedReferenceIterator::operator ++()
```

Границы Ctags · строки 485–485

```
485 Обновляет It операцией += с Stride
485 Возвращает *this
```

<a id="sym-1255345"></a>

## UE::GC::Private::FStridedReferenceIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 486 · function

```
bool UE::GC::Private::FStridedReferenceIterator::operator !=(FStridedReferenceIterator Rhs) const
```

Результат определяет оператор != для левого операнда It и правого операнда Rhs.It.

AST · строки 486–486

```
486 Возвращает It != Rhs.It
```

<a id="sym-1255346"></a>

## UE::GC::Private::begin

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 489 · function

```
FStridedReferenceIterator UE::GC::Private::begin(FStridedReferenceView View)
```

AST · строки 489–489

```
489 Возвращает { View.Data, View.Stride }
```

<a id="sym-1255347"></a>

## UE::GC::Private::end

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 490 · function

```
FStridedReferenceIterator UE::GC::Private::end(FStridedReferenceView View)
```

AST · строки 490–490

```
490 Возвращает { View.Data + View.Stride * View.Num, View.Stride }
```

<a id="sym-1255348"></a>

## UE::GC::Private::GetNum

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 491 · function

```
int32 UE::GC::Private::GetNum(FStridedReferenceView View)
```

AST · строки 491–491

```
491 Возвращает View.Num
```

<a id="sym-1255349"></a>

## UE::GC::Private::ToView

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 492 · function

```
FStridedReferenceView UE::GC::Private::ToView(FStridedReferenceArray In)
```

AST · строки 492–495

```
494 Возвращает { reinterpret_cast<UObject**>(In.Array->GetData()) + In.Layout.WordOffset, In.Array->Num(), In.Layout.WordStride }
```

<a id="sym-1255350"></a>

## UE::GC::Private::GetSetData

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 497 · function

```
uint8 * UE::GC::Private::GetSetData(FScriptSet & Set)
```

AST · строки 497–500

```
499 Возвращает reinterpret_cast<uint8*>(Set.GetData(0, FScriptSetLayout{}))
```

<a id="sym-1255351"></a>

## UE::GC::Private::GetSetData

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 502 · function

```
const uint8 * UE::GC::Private::GetSetData(const FScriptSet & Set)
```

AST · строки 502–505

```
504 Возвращает reinterpret_cast<const uint8*>(Set.GetData(0, FScriptSetLayout{}))
```

<a id="sym-1255352"></a>

## UE::GC::Private::VisitNestedStructMembers

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 508 · prototype

```
FORCENOINLINE void UE::GC::Private::VisitNestedStructMembers(DispatcherType & Dispatcher,FSchemaView Schema,uint8 * Instance)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1256.md#sym-1255353) · [строка 552](symbols-1256.md#sym-1255355)

<a id="sym-1255353"></a>

## UE::GC::Private::VisitStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 511 · function

```
void UE::GC::Private::VisitStructs(DispatcherType & Dispatcher,FSchemaView StructSchema,uint8 * It,const int32 Num)
```

AST · строки 511–526

```
513 Вызывает check(!StructSchema.IsEmpty())
514 Если (DispatcherType::bBatching)
516   Вызывает Dispatcher.QueueStructArray(StructSchema, It, Num)
518 Иначе
520   Объявляет — uint32 Stride = StructSchema.GetStructStride();
521   Цикл — for (uint8* End = It + Num*Stride; It != End; It += Stride)
523     Вызывает VisitNestedStructMembers(Dispatcher, StructSchema, It)
```

<a id="sym-1255354"></a>

## UE::GC::Private::VisitStructArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 529 · function

```
void UE::GC::Private::VisitStructArray(DispatcherType & Dispatcher,FSchemaView StructSchema,ArrayType & Array)
```

AST · строки 529–533

```
531 Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, StructSchema);
532 Вызывает VisitStructs(Dispatcher, StructSchema, (uint8*)Array.GetData(), Array.Num())
```

<a id="sym-1255355"></a>

## UE::GC::Private::VisitStructSet

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 536 · function

```
void UE::GC::Private::VisitStructSet(DispatcherType & Dispatcher,FSchemaView StructSchema,FScriptSet & Set)
```

AST · строки 536–556

```
538 Вызывает check(!StructSchema.IsEmpty())
539 Если (DispatcherType::bBatching)
541   Вызывает Dispatcher.QueueSparseStructArray(StructSchema, Set)
543 Иначе
543   Если (int32 Num = Set.Num())
545     Объявляет — uint8* It = GetSetData(Set);
546     Объявляет — const uint32 Stride = StructSchema.GetStructStride();
547     Цикл — for (int32 Idx = 0, MaxIdx = Set.GetMaxIndex(); Idx < MaxIdx; ++Idx, It += Stride)
549       Если (Set.IsValidIndex(Idx))
551         Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, StructSchema);
552         Вызывает VisitNestedStructMembers(Dispatcher, StructSchema, It)
```

<a id="sym-1255356"></a>

## UE::GC::Private::VisitFieldPath

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 559 · function

```
void UE::GC::Private::VisitFieldPath(DispatcherType & Dispatcher,FFieldPath & FieldPath,EOrigin Origin,uint32 MemberIdx)
```

AST · строки 559–573

```
561 Если (FUObjectItem* FieldOwnerItem = FGCInternals::GetResolvedOwner(FieldPath))
563   Объявляет — UObject* OwnerObject = static_cast<UObject*>(FieldOwnerItem->GetObject());
564   Объявляет — UObject* PreviousOwner = OwnerObject;
565   Вызывает Dispatcher.HandleReferenceDirectly(Dispatcher.Context.GetReferencingObject(), OwnerObject, FMemberId(MemberIdx), Origin, true)
568   Если (PreviousOwner && !OwnerObject)
570     Вызывает FGCInternals::ClearCachedField(FieldPath)
```

<a id="sym-1255357"></a>

## UE::GC::Private::VisitFieldPathArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 575 · function

```
void UE::GC::Private::VisitFieldPathArray(DispatcherType & Dispatcher,TArray<FFieldPath> & FieldPaths,EOrigin Origin,uint32 MemberIdx)
```

AST · строки 575–581

```
577 Перебор — for (FFieldPath& FieldPath : FieldPaths)
579   Вызывает VisitFieldPath(Dispatcher, FieldPath, Origin, MemberIdx)
```

<a id="sym-1255358"></a>

## UE::GC::Private::VisitOptional

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 584 · function

```
void UE::GC::Private::VisitOptional(DispatcherType & Dispatcher,FSchemaView StructSchema,uint8 * Instance)
```

AST · строки 584–591

```
586 Вызывает check(!StructSchema.IsEmpty())
587 Объявляет — uint32 ValueSize = StructSchema.GetStructStride();
588 Объявляет — bool bIsSet = *(bool*)(Instance + ValueSize);
589 Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, StructSchema);
590 Вызывает VisitStructs(Dispatcher, StructSchema, Instance, bIsSet)
```

<a id="sym-1255359"></a>

## UE::GC::Private::VisitDynamicallyTypedValue

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 594 · function

```
void UE::GC::Private::VisitDynamicallyTypedValue(DispatcherType & Dispatcher,UE::FDynamicallyTypedValue & Value)
```

AST · строки 594–601

```
596 Вызывает Value.GetType().MarkReachable(Dispatcher.Collector)
597 Если (Value.GetType().GetContainsReferences() != UE::FDynamicallyTypedValueType::EContainsReferences::DoesNot)
599   Вызывает Value.GetType().MarkValueReachable(Value.GetDataPointer(), Dispatcher.Collector)
```

<a id="sym-1255360"></a>

## UE::GC::Private::CalledSuperARO

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 604 · prototype

```
bool & UE::GC::Private::CalledSuperARO()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243617)

<a id="sym-1255361"></a>

## UE::GC::Private::CallARO

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 608 · function

```
void UE::GC::Private::CallARO(DispatcherType & Dispatcher,UObject * Instance,FMemberWord Word)
```

AST · строки 608–628

```
610 Если (Instance->HasAnyInternalFlags(EInternalObjectFlags::AutoRTFMConstructionAborted))
614   Завершает вызов без значения
617 Ветка препроцессора — #if WITH_EDITORONLY_DATA
618   Объявляет — bool& bCalledSuperARO = CalledSuperARO();
619   Объявляет — TGuardValue<bool> CalledSuperAROScope(bCalledSuperARO, false);
620   Вызывает Word.ObjectARO(Instance, Dispatcher.Collector)
621   Если (!bCalledSuperARO)
623     Вызывает UE_LOGF(LogGarbage, Warning, "Class %ls or a super class did not call Super::AddReferencedObjects", *Instance->GetClass()->GetName())
625   Ветка препроцессора — #else
626     Вызывает Word.ObjectARO(Instance, Dispatcher.Collector)
```

<a id="sym-1255362"></a>

## UE::GC::Private::CallARO

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 631 · function

```
void UE::GC::Private::CallARO(DispatcherType & Dispatcher,uint8 * Instance,FMemberWord Word)
```

Передаёт управление Word.StructARO с аргументами Instance, Dispatcher.Collector. Сам вызов записан как отдельная инструкция.

AST · строки 631–634

```
633 Вызывает Word.StructARO(Instance, Dispatcher.Collector)
```

<a id="sym-1255363"></a>

## UE::GC::Private::CallSlowARO

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 637 · function

```
void UE::GC::Private::CallSlowARO(DispatcherType & Dispatcher,uint32 SlowAROIdx,UObject * Instance,uint32 MemberIdx)
```

AST · строки 637–650

```
639 Если (DispatcherType::bBatching && DispatcherType::bParallel)
641   Если (!FSlowARO::TryQueueCall(SlowAROIdx, Instance, Dispatcher.Context))
643     Вызывает FSlowARO::CallSync(SlowAROIdx, Instance, Dispatcher.Collector)
646 Иначе
648   Вызывает FSlowARO::CallSync(SlowAROIdx, Instance, Dispatcher.Collector)
```

<a id="sym-1255364"></a>

## UE::GC::Private::LogIllegalTypeFatal

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 652 · function

```
FORCENOINLINE void UE::GC::Private::LogIllegalTypeFatal(EMemberType Type,uint32 Idx,UObject * Instance)
```

AST · строки 652–655

```
654 Вызывает UE_LOGF(LogGarbage, Fatal, "Illegal GC object member type %d at %d, class:%ls object:%ls", int(Type), Idx, Instance ? *GetNameSafe(Instance->GetClass()) : TEXT("Unknown"), *GetPathNameSafe(Instance))
```

<a id="sym-1255365"></a>

## UE::GC::Private::LogIllegalTypeFatal

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 657 · function

```
FORCENOINLINE void UE::GC::Private::LogIllegalTypeFatal(EMemberType Type,uint32 Idx,uint8 *)
```

AST · строки 657–660

```
659 Вызывает UE_LOGF(LogGarbage, Fatal, "Illegal GC struct member type %d at %d", int(Type), Idx)
```

<a id="sym-1255366"></a>

## UE::GC::Private::CallSlowARO

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 663 · function

```
void UE::GC::Private::CallSlowARO(DispatcherType &,uint32 SlowAROIdx,uint8 * Instance,uint32 MemberIdx)
```

Передаёт управление LogIllegalTypeFatal с аргументами EMemberType::SlowARO, MemberIdx, Instance. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает LogIllegalTypeFatal(EMemberType::SlowARO, MemberIdx, Instance)
```

<a id="sym-1255367"></a>

## UE::GC::Private::GetSchemaOrigin

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 669 · function

```
EOrigin UE::GC::Private::GetSchemaOrigin(FSchemaView Schema,ObjectType * Instance)
```

Возвращает результат Schema.GetOrigin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Schema.GetOrigin()
```

<a id="sym-1255368"></a>

## UE::GC::Private::GetSchemaOrigin

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 675 · function

```
EOrigin UE::GC::Private::GetSchemaOrigin(FSchemaView Schema,UObject * Instance)
```

AST · строки 675–680

```
677 Объявляет — FUObjectItem* Item = GUObjectArray.ObjectToObjectItem(Instance);
679 Возвращает !Item->HasAnyFlags(EInternalObjectFlags::Borrowed) ? Schema.GetOrigin() : EOrigin::Other
```

<a id="sym-1255369"></a>

## UE::GC::Private::VisitMembers

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 684 · function

```
AUTORTFM_INFER void UE::GC::Private::VisitMembers(DispatcherType & Dispatcher,FSchemaView Schema,ObjectType * Instance,int32 OffsetToPropertiesStart)
```

AST · строки 684–748

```
686 Вызывает check(!Schema.IsEmpty())
688 Объявляет — const EOrigin Origin = GetSchemaOrigin(Schema, Instance);
689 Объявляет — uint8* InstanceBegin = (uint8*)Instance + OffsetToPropertiesStart;
690 Объявляет — uint64* InstanceCursor = (uint64*)InstanceBegin;
691 Объявляет — uint32 DebugIdx = 0;
692 Цикл — for (const FMemberWord* WordIt = Schema.GetWords(); true; ++WordIt)
694   Объявляет — const FMemberWordUnpacked Quad(WordIt->Members);
695   Перебор — for (FMemberUnpacked Member : Quad.Members)
697     Объявляет — uint8* MemberPtr = (uint8*)(InstanceCursor + Member.WordOffset);
698     Вызывает Dispatcher.SetDebugSchemaStackMemberId(FMemberId(DebugIdx))
700     Выбор ветви — switch (Member.Type)
702       Ветка EMemberType::Reference
702         Вызывает Dispatcher.HandleKillableReference(*(UObject**)MemberPtr, FMemberId(DebugIdx), Origin)
703         Выходит из ближайшего цикла или switch — break;
704       Ветка EMemberType::ReferenceArray
704         Вызывает Dispatcher.HandleKillableArray(*(TArray<UObject*>*)MemberPtr, FMemberId(DebugIdx), Origin)
705         Выходит из ближайшего цикла или switch — break;
706       Ветка EMemberType::StridedArray
706         Вызывает Dispatcher.HandleKillableArray(FStridedReferenceArray{(FScriptArray*)MemberPtr, (++WordIt)->StridedLayout}, FMemberId(DebugIdx), Origin)
707         Выходит из ближайшего цикла или switch — break;
708       Ветка EMemberType::FreezableReferenceArray
708         Вызывает Dispatcher.HandleKillableReferences(*(TArray<UObject*, FMemoryImageAllocator>*)MemberPtr, FMemberId(DebugIdx), Origin)
709         Выходит из ближайшего цикла или switch — break;
710       Ветка EMemberType::StructArray
710         Вызывает VisitStructArray( Dispatcher, FSchemaView((++WordIt)->InnerSchema, Origin), *(FScriptArray*)MemberPtr)
711         Выходит из ближайшего цикла или switch — break;
712       Ветка EMemberType::StructSet
712         Вызывает VisitStructSet( Dispatcher, FSchemaView((++WordIt)->InnerSchema, Origin), *(FScriptSet*)MemberPtr)
713         Выходит из ближайшего цикла или switch — break;
714       Ветка EMemberType::FreezableStructArray
714         Вызывает VisitStructArray( Dispatcher, FSchemaView((++WordIt)->InnerSchema, Origin), *(FFreezableScriptArray*)MemberPtr)
715         Выходит из ближайшего цикла или switch — break;
716       Ветка EMemberType::Optional
716         Вызывает VisitOptional( Dispatcher, FSchemaView((++WordIt)->InnerSchema, Origin), MemberPtr)
717         Выходит из ближайшего цикла или switch — break;
718       Ветка EMemberType::FieldPath
718         Вызывает VisitFieldPath( Dispatcher, *(FFieldPath*)MemberPtr, Origin, DebugIdx)
719         Выходит из ближайшего цикла или switch — break;
720       Ветка EMemberType::FieldPathArray
720         Вызывает VisitFieldPathArray( Dispatcher, *(TArray<FFieldPath>*)MemberPtr, Origin, DebugIdx)
721         Выходит из ближайшего цикла или switch — break;
722       Ветка EMemberType::DynamicallyTypedValue
722         Вызывает VisitDynamicallyTypedValue( Dispatcher, *(UE::FDynamicallyTypedValue*)MemberPtr)
723         Выходит из ближайшего цикла или switch — break;
724       Ветка EMemberType::Jump
724         Обновляет InstanceCursor операцией += с (Member.WordOffset + 1) * FMemberPacked::OffsetRange
725         Выходит из ближайшего цикла или switch — break;
726       Ветка EMemberType::MemberARO
726         Вызывает CallARO(Dispatcher, MemberPtr, *++WordIt)
727         Выходит из ближайшего цикла или switch — break;
728       Ветка EMemberType::ARO
728         Вызывает CallARO(Dispatcher, Instance, *++WordIt)
729         Завершает вызов без значения
730       Ветка EMemberType::SlowARO
730         Вызывает CallSlowARO(Dispatcher, /* slow ARO index */ Member.WordOffset, Instance, DebugIdx)
731         Завершает вызов без значения
732       Ветка EMemberType::Stop
733         Завершает вызов без значения
734       Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
735         Ветка EMemberType::VerseValue
735           Вызывает Dispatcher.HandleVerseValue(*(Verse::VValue*)MemberPtr, FMemberId(DebugIdx), Origin)
736           Выходит из ближайшего цикла или switch — break;
737         Ветка EMemberType::VerseValueArray
737           Вызывает Dispatcher.HandleVerseValueArray(*(TArray<Verse::VValue>*)MemberPtr, FMemberId(DebugIdx), Origin)
738           Выходит из ближайшего цикла или switch — break;
740       Ветка EMemberType::Count
741       Ветка default
741         Вызывает LogIllegalTypeFatal(Member.Type, DebugIdx, Instance)
742         Завершает вызов без значения
745     Обновляет DebugIdx операцией += с UE_GC_DEBUGNAMES
```

<a id="sym-1255370"></a>

## UE::GC::Private::VisitNestedStructMembers

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 751 · function

```
void UE::GC::Private::VisitNestedStructMembers(DispatcherType & Dispatcher,FSchemaView Schema,uint8 * Instance)
```

AST · строки 751–755

```
753 Операция — static_assert(!DispatcherType::bBatching);
754 Вызывает VisitMembers(Dispatcher, Schema, Instance, 0)
```

<a id="sym-1255371"></a>

## UE::GC::TDirectDispatcher::HandleReferenceDirectly

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 785 · function

```
void UE::GC::TDirectDispatcher::HandleReferenceDirectly(UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination) const
```

AST · строки 785–792

```
787 Если (IsObjectHandleResolved_ForGC(*reinterpret_cast<FObjectHandle*>(&Object)))
789   Вызывает Processor.HandleTokenStreamObjectReference(Context, ReferencingObject, Object, MemberId, Origin, bAllowReferenceElimination)
791 Вызывает Context.Stats.AddReferences(1)
```

<a id="sym-1255372"></a>

## UE::GC::TDirectDispatcher::HandleKillableReference

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 794 · function

```
void UE::GC::TDirectDispatcher::HandleKillableReference(UObject * & Object,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 794–797

```
796 Вызывает HandleReferenceDirectly(Context.GetReferencingObject(), Object, MemberId, Origin, true)
```

<a id="sym-1255373"></a>

## UE::GC::TDirectDispatcher::HandleImmutableReference

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 799 · function

```
void UE::GC::TDirectDispatcher::HandleImmutableReference(UObject * Object,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 799–802

```
801 Вызывает HandleReferenceDirectly(Context.GetReferencingObject(), Object, MemberId, Origin, false)
```

<a id="sym-1255374"></a>

## UE::GC::TDirectDispatcher::HandleKillableReferences

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 805 · function

```
void UE::GC::TDirectDispatcher::HandleKillableReferences(ArrayType && Objects,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 805–811

```
807 Перебор — for (UObject*& Object : Objects)
809   Вызывает HandleReferenceDirectly(Context.GetReferencingObject(), Object, MemberId, Origin, true)
```

<a id="sym-1255375"></a>

## UE::GC::TDirectDispatcher::HandleKillableArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 813 · function

```
void UE::GC::TDirectDispatcher::HandleKillableArray(TArray<UObject * > & Array,FMemberId MemberId,EOrigin Origin) const
```

Передаёт управление HandleKillableReferences с аргументами Array, MemberId, Origin. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает HandleKillableReferences(Array, MemberId, Origin)
```

<a id="sym-1255376"></a>

## UE::GC::TDirectDispatcher::HandleKillableArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 818 · function

```
void UE::GC::TDirectDispatcher::HandleKillableArray(Private::FStridedReferenceArray Array,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 818–821

```
820 Вызывает HandleKillableReferences(ToView(Array), MemberId, Origin)
```

<a id="sym-1255377"></a>

## UE::GC::TDirectDispatcher::HandleVerseCellDirectly

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 824 · function

```
void UE::GC::TDirectDispatcher::HandleVerseCellDirectly(UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 824–831

```
826 Если (HasHandleTokenStreamVerseCellReference<ProcessorType>::value)
828   Вызывает Processor.HandleTokenStreamVerseCellReference(Context, ReferencingObject, Cell, MemberId, Origin)
830 Вызывает Context.Stats.AddVerseCells(1)
```

<a id="sym-1255378"></a>

## UE::GC::TDirectDispatcher::HandleVerseValueDirectly

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 833 · function

```
void UE::GC::TDirectDispatcher::HandleVerseValueDirectly(UObject * ReferencingObject,Verse::VValue Value,FMemberId MemberId,EOrigin Origin) const
```

AST · строки 833–843

```
835 Если (Verse::VCell* Cell = Value.ExtractCell())
837   Вызывает HandleVerseCellDirectly(ReferencingObject, Cell, MemberId, Origin)
839 Иначе
839   Если (UObject* Object = Value.ExtractUObject())
841     Вызывает HandleImmutableReference(Object, MemberId, Origin)
```

<a id="sym-1255379"></a>

## UE::GC::TDirectDispatcher::HandleVerseValue

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 845 · function

```
void UE::GC::TDirectDispatcher::HandleVerseValue(Verse::VValue Value,FMemberId MemberId,EOrigin Origin)
```

AST · строки 845–848

```
847 Вызывает HandleVerseValueDirectly(Context.GetReferencingObject(), Value, MemberId, Origin)
```

<a id="sym-1255380"></a>

## UE::GC::TDirectDispatcher::HandleVerseValueArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 850 · function

```
void UE::GC::TDirectDispatcher::HandleVerseValueArray(TArrayView<Verse::VValue> Values,FMemberId MemberId,EOrigin Origin)
```

AST · строки 850–856

```
852 Перебор — for (Verse::VValue Value : Values)
854   Вызывает HandleVerseValueDirectly(Context.GetReferencingObject(), Value, MemberId, Origin)
```

<a id="sym-1255381"></a>

## UE::GC::TDirectDispatcher::Suspend

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 859 · function

```
void UE::GC::TDirectDispatcher::Suspend()
```

AST · строки 859–861

```
860 Пустое тело функции.
```

<a id="sym-1255382"></a>

## UE::GC::TDirectDispatcher::SetDebugSchemaStackMemberId

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 863 · function

```
void UE::GC::TDirectDispatcher::SetDebugSchemaStackMemberId(FMemberId Member)
```

Передаёт управление Context.SchemaStack->SetMemberId с аргументами Member. Сам вызов записан как отдельная инструкция.

AST · строки 863–866

```
865 Вызывает Context.SchemaStack->SetMemberId(Member)
```

<a id="sym-1255383"></a>

## UE::GC::GetDispatcher

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 871 · function

```
TDirectDispatcher<ProcessorType> UE::GC::GetDispatcher(CollectorType & Collector,ProcessorType & Processor,FWorkerContext & Context)
```

AST · строки 871–874

```
873 Возвращает { Processor, Context, Collector }
```

<a id="sym-1255384"></a>

## UE::GC::StealWork

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 886 · prototype

```
AUTORTFM_DISABLE ELoot UE::GC::StealWork(FWorkerContext & Context,FReferenceCollector & Collector,FWorkBlock * & OutBlock,EGCOptions Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1255385"></a>

## UE::GC::SuspendWork

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 888 · prototype

```
void UE::GC::SuspendWork(FWorkerContext & Context)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243663)

<a id="sym-1255386"></a>

## UE::GC::ProcessAsync

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 891 · prototype

```
AUTORTFM_DISABLE void UE::GC::ProcessAsync(void (* ProcessSync)(void *,FWorkerContext &),void * Processor,FWorkerContext & InitialContext)
```

Комментарий исходника

```
Allocates contexts and coordinator, kicks worker tasks that also call ProcessSync. Processor is type-erased to void* to avoid templated code.
```

<a id="sym-1255387"></a>

## UE::GC::TFastReferenceCollector::TFastReferenceCollector

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 908 · function

```
UE::GC::TFastReferenceCollector::TFastReferenceCollector(ProcessorType & InProcessor)
```

AST · строки 908–908

```
908 Инициализирует — : Processor(InProcessor)
908 Пустое тело функции.
```

<a id="sym-1255388"></a>

## UE::GC::TFastReferenceCollector::ProcessObjectArray

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 910 · function

```
void UE::GC::TFastReferenceCollector::ProcessObjectArray(FWorkerContext & Context)
```

AST · строки 910–990

```
912 Записывает в Context.bDidWork значение true
913 Записывает в Context.bIsSuspended значение false
914 Операция — static_assert(!EnumHasAllFlags(Options, EGCOptions::Parallel | EGCOptions::AutogenerateSchemas), "Can't assemble token streams in parallel");
916 Объявляет — CollectorType Collector(Processor, Context);
919 Объявляет — decltype(GetDispatcher(Collector, Processor, Context)) Dispatcher = GetDispatcher(Collector, Processor, Context);
921 Операция — StoleContext: // Process initial references first Context.ReferencingObject = FGCObject::GGCObjectReferencer;
924 Перебор — for (UObject** InitialReference : Context.InitialNativeReferences)
926   Вызывает Dispatcher.HandleKillableReference(*InitialReference, EMemberlessId::InitialReference, EOrigin::Other)
929 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
931   Вызывает ProcessNativeStructs(Dispatcher, Context.InitialNativeStructs)
934 Объявляет — TConstArrayView<UObject*> CurrentObjects = Context.InitialObjects;
935 Цикл с условием — while (true)
937   Вызывает Context.Stats.AddObjects(CurrentObjects.Num())
938   Вызывает ProcessObjects(Dispatcher, CurrentObjects)
941   Если (CurrentObjects.GetData() != Context.InitialObjects.GetData())
943     Вызывает Context.ObjectsToSerialize.FreeOwningBlock(CurrentObjects.GetData())
946   Если (Processor.IsTimeLimitExceeded())
948     Вызывает FlushWork(Dispatcher)
949     Вызывает Dispatcher.Suspend()
950     Вызывает SuspendWork(Context)
951     Завершает вызов без значения
954   Объявляет — int32 BlockSize = FWorkBlock::ObjectCapacity;
955   Объявляет — FWorkBlockifier& RemainingObjects = Context.ObjectsToSerialize;
956   Объявляет — FWorkBlock* Block = RemainingObjects.PopFullBlock<Options>();
957   Если (!Block)
959     Если (bIsParallel)
961       Вызывает FSlowARO::ProcessUnbalancedCalls(Context, Collector)
964     Операция — StoleARO: FlushWork(Dispatcher);
967     Если ( Block = RemainingObjects.PopFullBlock<Options>(); Block)
967       Операция — ;
968     Иначе
968       Если (Block = RemainingObjects.PopPartialBlock(/* out if successful */ BlockSize); Block)
968         Операция — ;
969       Иначе
969         Если (bIsParallel)
971           Выбор ветви — switch (StealWork(/* in-out */ Context, Collector, /* out */ Block, Options))
973             Ветка ELoot::Nothing
973               Выходит из ближайшего цикла или switch — break;
974             Ветка ELoot::Block
974               Выходит из ближайшего цикла или switch — break;
975             Ветка ELoot::ARO
975               Переходит к метке — goto StoleARO;
976             Ветка ELoot::Context
976               Переходит к метке — goto StoleContext;
980     Если (!Block)
982       Выходит из ближайшего цикла или switch — break;
986   Записывает в CurrentObjects значение MakeArrayView(Block->Objects, BlockSize)
989 Вызывает Processor.LogDetailedStatsSummary()
```

<a id="sym-1255389"></a>

## UE::GC::TFastReferenceCollector::ProcessObjects

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 999 · function

```
void UE::GC::TFastReferenceCollector::ProcessObjects(DispatcherType & Dispatcher,TConstArrayView<UObject * > CurrentObjects)
```

AST · строки 999–1034

```
1001 Цикл — for (FPrefetchingObjectIterator It(CurrentObjects); It.HasMore(); It.Advance())
1003   Объявляет — UObject* CurrentObject = It.GetCurrentObject();
1004   Объявляет — UClass* Class = CurrentObject->GetClass();
1005   Объявляет — UObject* Outer = CurrentObject->GetOuter();
1007   Если (!!(Options & EGCOptions::AutogenerateSchemas) && !Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
1009     Вызывает Class->AssembleReferenceTokenStream()
1012   Вызывает checkSlow(Class->HasAllClassFlags(CLASS_TokenStreamAssembled))
1014   Объявляет — FSchemaView Schema = Class->ReferenceSchema.Get();
1015   Записывает в Dispatcher.Context.ReferencingObject значение CurrentObject
1018   Вызывает Dispatcher.HandleImmutableReference(Class, EMemberlessId::Class, EOrigin::Other)
1019   Вызывает Dispatcher.HandleImmutableReference(Outer, EMemberlessId::Outer, EOrigin::Other)
1021   Объявляет — UObject* Package = CurrentObject->GetExternalPackageInternal();
1022   Записывает в Package значение Package != CurrentObject ? Package : nullptr
1023   Вызывает Dispatcher.HandleImmutableReference(Package, EMemberlessId::ExternalPackage, EOrigin::Other)
1025   Если (!Schema.IsEmpty())
1027     Объявляет — int32 OffsetToProperty = Class->GetPropertiesStartOffset();
1028     Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, Schema);
1029     Вызывает Processor.BeginTimingObject(CurrentObject)
1030     Вызывает Private::VisitMembers(Dispatcher, Schema, CurrentObject, OffsetToProperty)
1031     Вызывает Processor.UpdateDetailedStats(CurrentObject)
```

<a id="sym-1255390"></a>

## UE::GC::TFastReferenceCollector::ProcessNativeStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1037 · function

```
void UE::GC::TFastReferenceCollector::ProcessNativeStructs(DispatcherType & Dispatcher,TConstArrayView<Verse::VNativeStruct * > CurrentNativeStructs)
```

AST · строки 1037–1049

```
1040 Перебор — for (Verse::VNativeStruct* NativeStruct : CurrentNativeStructs)
1042   Объявляет — Verse::VEmergentType* EmergentType = NativeStruct->GetEmergentType();
1043   Объявляет — UVerseStruct* VerseStruct = CastChecked<UVerseStruct>(Verse::VNativeStruct::GetUScriptStruct(*EmergentType));
1044   Объявляет — FSchemaView Schema = VerseStruct->ReferenceSchema.Get();
1045   Вызывает check(!Schema.IsEmpty())
1046   Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, Schema);
1047   Вызывает Private::VisitMembers(Dispatcher, Schema, (uint8*)NativeStruct->GetStruct(), 0)
```

<a id="sym-1255391"></a>

## UE::GC::TFastReferenceCollector::FlushWork

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1059 · function

```
void UE::GC::TFastReferenceCollector::FlushWork(DispatcherType & Dispatcher)
```

AST · строки 1059–1075

```
1061 Если (DispatcherType::bBatching)
1063   Если (Dispatcher.FlushToStructBlocks())
1065     Вызывает ProcessStructs(Dispatcher)
1068   Вызывает Dispatcher.FlushQueuedReferences()
1071 Если (HasFlushWork<DispatcherType>::value)
1073   Вызывает Dispatcher.FlushWork()
```

<a id="sym-1255392"></a>

## UE::GC::TFastReferenceCollector::ProcessStructs

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1077 · prototype

```
FORCENOINLINE void UE::GC::TFastReferenceCollector::ProcessStructs(DispatcherType & Dispatcher)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1065](symbols-1256.md#sym-1255391)

<a id="sym-1255393"></a>

## UE::GC::TDefaultCollector::TDefaultCollector

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1091 · function

```
UE::GC::TDefaultCollector::TDefaultCollector(ProcessorType & InProcessor,UE::GC::FWorkerContext & InContext)
```

AST · строки 1091–1094

```
1092 Инициализирует — : Processor(InProcessor) , Context(InContext)
1094 Пустое тело функции.
```

<a id="sym-1255394"></a>

## UE::GC::TDefaultCollector::HandleObjectReference

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1096 · function

```
void UE::GC::TDefaultCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 1096–1103

```
1098 Если (!ReferencingObject)
1100   Записывает в ReferencingObject значение Context.GetReferencingObject()
1102 Вызывает Processor.HandleTokenStreamObjectReference(Context, const_cast<UObject*>(ReferencingObject), Object, EMemberlessId::Collector, EOrigin::Other, false)
```

<a id="sym-1255395"></a>

## UE::GC::TDefaultCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1104 · function

```
void UE::GC::TDefaultCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * ReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 1104–1115

```
1106 Если (!ReferencingObject)
1108   Записывает в ReferencingObject значение Context.GetReferencingObject()
1110 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
1112   Объявляет — UObject*& Object = InObjects[ObjectIndex];
1113   Вызывает Processor.HandleTokenStreamObjectReference(Context, const_cast<UObject*>(ReferencingObject), Object, EMemberlessId::Collector, EOrigin::Other, false)
```

<a id="sym-1255396"></a>

## UE::GC::TDefaultCollector::HandleVCellReference

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1118 · function

```
void UE::GC::TDefaultCollector::HandleVCellReference(Verse::VCell * Cell,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 1118–1128

```
1120 Если (!ReferencingObject)
1122   Записывает в ReferencingObject значение Context.GetReferencingObject()
1124 Если (HasHandleTokenStreamVerseCellReference<ProcessorType>::value)
1126   Вызывает Processor.HandleTokenStreamVerseCellReference(Context, const_cast<UObject*>(ReferencingObject), Cell, EMemberlessId::Collector, EOrigin::Other)
```

<a id="sym-1255397"></a>

## UE::GC::TDefaultCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1131 · function

```
bool UE::GC::TDefaultCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1131–1131

```
1131 Возвращает false
```

<a id="sym-1255398"></a>

## UE::GC::TDefaultCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1132 · function

```
bool UE::GC::TDefaultCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1132–1132

```
1132 Возвращает false
```

<a id="sym-1255399"></a>

## FSimpleReferenceProcessorBase::BeginTimingObject

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1152 · function

```
void FSimpleReferenceProcessorBase::BeginTimingObject(UObject * CurrentObject)
```

AST · строки 1152–1152

```
1152 Пустое тело функции.
```

<a id="sym-1255400"></a>

## FSimpleReferenceProcessorBase::UpdateDetailedStats

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1153 · function

```
void FSimpleReferenceProcessorBase::UpdateDetailedStats(UObject * CurrentObject)
```

AST · строки 1153–1153

```
1153 Пустое тело функции.
```

<a id="sym-1255401"></a>

## FSimpleReferenceProcessorBase::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1154 · function

```
void FSimpleReferenceProcessorBase::LogDetailedStatsSummary()
```

AST · строки 1154–1154

```
1154 Пустое тело функции.
```

<a id="sym-1255402"></a>

## FSimpleReferenceProcessorBase::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1156 · function

```
bool FSimpleReferenceProcessorBase::IsTimeLimitExceeded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1156–1159

```
1158 Возвращает false
```

<a id="sym-1255403"></a>

## CollectReferences

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1170 · function

```
AUTORTFM_INFER void CollectReferences(ProcessorType & Processor,UE::GC::FWorkerContext & Context)
```

AST · строки 1170–1183

```
1172 Объявляет — using namespace UE::GC;
1173 Операция — using FastReferenceCollector = TFastReferenceCollector<ProcessorType, CollectorType>;
1175 Если (IsParallel(ProcessorType::Options) && !UE::GC::GIsIncrementalReachabilityPending)
1177   Вызывает ProcessAsync([](void* P, FWorkerContext& C) { FastReferenceCollector(*reinterpret_cast<ProcessorType*>(P)).ProcessObjectArray(C); }, &Processor, Context)
1179 Иначе
1181   Вызывает FastReferenceCollector(Processor).ProcessObjectArray(Context)
```

<a id="sym-1255404"></a>

## CollectReferences::__anonc713f3bf0202

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1177 · function

```
CollectReferences::__anonc713f3bf0202(void* P, FWorkerContext& C)
```

Лямбда AST · строки 1177–1177

```
1177 Захват лямбды — []
1177 Вызывает FastReferenceCollector(*reinterpret_cast<ProcessorType*>(P)).ProcessObjectArray(C)
```

<a id="sym-1255405"></a>

## CollectReferences

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1186 · function

```
AUTORTFM_INFER void CollectReferences(ProcessorType & Processor,UE::GC::FWorkerContext & Context)
```

AST · строки 1186–1189

```
1188 Вызывает CollectReferences<UE::GC::TDefaultCollector<ProcessorType>, ProcessorType>(Processor, Context)
```

<a id="sym-1255406"></a>

## GetNumCollectReferenceWorkers

Source/Runtime/CoreUObject/Public/UObject/FastReferenceCollector.h, строка 1192 · prototype

```
int32 GetNumCollectReferenceWorkers()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243669)

Комментарий исходника

```
Get number of workers to use when calling CollectReferences in parallel
```

<a id="sym-1255407"></a>

## FFieldClass::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 71 · prototype

```
FFieldClass::UE_NONCOPYABLE(FFieldClass)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255408"></a>

## FFieldClass::ConstructDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 91 · prototype

```
FField * FFieldClass::ConstructDefaultObject()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243034)

Комментарий исходника

```
Creates a default object instance of this class
```

<a id="sym-1255409"></a>

## FFieldClass::GetAllFieldClasses

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 96 · prototype

```
TArray<FFieldClass * > & FFieldClass::GetAllFieldClasses()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243032)

Комментарий исходника

```
Gets the list of all field classes in existance
```

<a id="sym-1255410"></a>

## FFieldClass::GetNameToFieldClassMap

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 98 · prototype

```
TMap<FName,FFieldClass * > & FFieldClass::GetNameToFieldClassMap()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243033)

Комментарий исходника

```
Gets a mapping of all field class names to the actuall class objects
```

<a id="sym-1255411"></a>

## FFieldClass::FFieldClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 100 · prototype

```
FFieldClass::FFieldClass(const TCHAR * InCPPName,uint64 InId,EClassCastFlags InCastFlags,FFieldClass * InSuperClass,FConstructFunction * InConstructFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1255412"></a>

## FFieldClass::~FFieldClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 101 · prototype

```
FFieldClass::~FFieldClass()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243031)

<a id="sym-1255413"></a>

## FFieldClass::FFieldClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 104 · function

```
FFieldClass::FFieldClass(EConstEval,uint64 InId,EClassCastFlags InCastFlags,FFieldClass * InSuperClass,FConstructFunction * InConstructFn)
```

AST · строки 104–119

```
111 Инициализирует — : Name() , ClassFlags() , Id(InId) , CastFlags(InCastFlags) , SuperClass(InSuperClass) , DefaultObject() , ConstructFn(InConstructFn)
118 Пустое тело функции.
```

<a id="sym-1255414"></a>

## FFieldClass::IsFullyConstructed

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 123 · function

```
bool FFieldClass::IsFullyConstructed() const
```

AST · строки 123–126

```
125 Возвращает Name != FName()
```

<a id="sym-1255415"></a>

## FFieldClass::GetName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 129 · function

```
FString FFieldClass::GetName() const
```

AST · строки 129–135

```
131 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
132   Вызывает checkSlow(IsFullyConstructed())
134 Возвращает Name.ToString()
```

<a id="sym-1255416"></a>

## FFieldClass::GetFName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 136 · function

```
FName FFieldClass::GetFName() const
```

AST · строки 136–142

```
138 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
139   Вызывает checkSlow(IsFullyConstructed())
141 Возвращает Name
```

<a id="sym-1255417"></a>

## FFieldClass::GetId

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 143 · function

```
uint64 FFieldClass::GetId() const
```

AST · строки 143–146

```
145 Возвращает Id
```

<a id="sym-1255418"></a>

## FFieldClass::GetCastFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 147 · function

```
uint64 FFieldClass::GetCastFlags() const
```

AST · строки 147–150

```
149 Возвращает CastFlags
```

<a id="sym-1255419"></a>

## FFieldClass::HasAnyCastFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 151 · function

```
bool FFieldClass::HasAnyCastFlags(const uint64 InCastFlags) const
```

AST · строки 151–154

```
153 Возвращает !!(CastFlags & InCastFlags)
```

<a id="sym-1255420"></a>

## FFieldClass::HasAllCastFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 155 · function

```
bool FFieldClass::HasAllCastFlags(const uint64 InCastFlags) const
```

AST · строки 155–158

```
157 Возвращает (CastFlags & InCastFlags) == InCastFlags
```

<a id="sym-1255421"></a>

## FFieldClass::IsChildOf

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 159 · function

```
bool FFieldClass::IsChildOf(const FFieldClass * InClass) const
```

AST · строки 159–163

```
161 Объявляет — const uint64 OtherClassId = InClass->GetId();
162 Возвращает OtherClassId ? !!(CastFlags & OtherClassId) : IsChildOf_Walk(InClass)
```

<a id="sym-1255422"></a>

## FFieldClass::GetDescription

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 164 · prototype

```
FString FFieldClass::GetDescription() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243035)

<a id="sym-1255423"></a>

## FFieldClass::GetDisplayNameText

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 165 · prototype

```
FText FFieldClass::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243036)

<a id="sym-1255424"></a>

## FFieldClass::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 166 · function

```
FField * FFieldClass::Construct(const FFieldVariant & InOwner,const FName & InName) const
```

Возвращает результат ConstructFn с аргументами InOwner, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ConstructFn(InOwner, InName)
```

<a id="sym-1255425"></a>

## FFieldClass::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 171 · function

```
FField * FFieldClass::Construct(const FFieldVariant & InOwner,const FName & InName,EObjectFlags InFlags) const
```

Возвращает результат Construct с аргументами InOwner, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Construct(InOwner, InName)
```

<a id="sym-1255426"></a>

## FFieldClass::GetSuperClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 173 · function

```
FFieldClass * FFieldClass::GetSuperClass() const
```

AST · строки 173–176

```
175 Возвращает SuperClass
```

<a id="sym-1255427"></a>

## FFieldClass::GetDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 178 · function

```
FField * FFieldClass::GetDefaultObject()
```

AST · строки 178–186

```
180 Если (!DefaultObject)
182   Записывает в DefaultObject значение ConstructDefaultObject()
183   Вызывает check(DefaultObject)
185 Возвращает DefaultObject
```

<a id="sym-1255428"></a>

## FFieldClass::HasAnyClassFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 188 · function

```
bool FFieldClass::HasAnyClassFlags(EClassFlags FlagsToCheck) const
```

AST · строки 188–191

```
190 Возвращает EnumHasAnyFlags(ClassFlags, FlagsToCheck) != 0
```

<a id="sym-1255429"></a>

## FFieldClass::GetNextUniqueNameIndex

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 193 · function

```
int32 FFieldClass::GetNextUniqueNameIndex()
```

AST · строки 193–196

```
195 Возвращает ++UniqueNameIndexCounter
```

<a id="sym-1255430"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 198 · function

```
FArchive & operator <<(FArchive & Ar,FFieldClass & InField)
```

Границы Ctags · строки 198–202

```
200 Вызывает check(false)
201 Возвращает Ar
```

<a id="sym-1255431"></a>

## FFieldClass::GetSuperStaticClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 207 · prototype

```
FFieldClass * FFieldClass::GetSuperStaticClass()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255432"></a>

## FFieldClass::IsChildOf_Walk

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 211 · function

```
bool FFieldClass::IsChildOf_Walk(const FFieldClass * InBaseClass) const
```

AST · строки 211–221

```
213 Цикл — for (const FFieldClass* TempField = this; TempField; TempField = TempField->GetSuperClass())
215   Если (TempField == InBaseClass)
217     Возвращает true
220 Возвращает false
```

<a id="sym-1255433"></a>

## TFieldClass::TFieldClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 238 · function

```
TFieldClass::TFieldClass()
```

AST · строки 238–253

```
239 Инициализирует — : FFieldClass(ConstEval, FieldType::StaticClassCastFlagsPrivate(), FieldType::StaticClassCastFlags(), #if IS_MONOLITHIC // FField::Super is FField, in that case put null for the super for termination condition std::is_same_v<FieldType, typename FieldType::Super> ? nullptr : &FieldType::Super::ConstInitClass, #else nullptr, #endif // IS_MONOLITHIC &FieldType::Construct )
252 Операция — static_assert(std::is_same_v<FieldType, FField> || !std::is_same_v<FieldType, typename FieldType::Super>);
```

<a id="sym-1255434"></a>

## TFieldClass::GetSuperStaticClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 256 · function

```
FFieldClass * TFieldClass::GetSuperStaticClass()
```

AST · строки 256–266

```
258 Если (std::is_same_v<typename FieldType::Super, typename FieldType::ThisClass>)
260   Возвращает nullptr
262 Иначе
264   Возвращает &FieldType::Super::ConstInitClass
```

<a id="sym-1255435"></a>

## FRegisterFieldClass::FRegisterFieldClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 273 · prototype

```
FRegisterFieldClass::FRegisterFieldClass(FFieldClass * InFieldClass,const TCHAR * InCppName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243029)

<a id="sym-1255436"></a>

## FFieldVariant::ConditionallyMarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 410 · function

```
void FFieldVariant::ConditionallyMarkAsReachable()
```

Текст тела в диапазоне Ctags · строки 410–419

```
412 Строка реализации — UE_IF_NOT_CONSTEVAL
414 Условие в исходнике — if (IsUObject() && ToUObjectUnsafe() && UE::GC::GIsIncrementalReachabilityPending)
416 Строка реализации — UE::GC::MarkAsReachable(ToUObjectUnsafe());
```

<a id="sym-1255437"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 423 · function

```
FFieldVariant::FFieldVariant()
```

Выполняет присваивание Container.Field из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в Container.Field значение nullptr
```

<a id="sym-1255438"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 428 · function

```
FFieldVariant::FFieldVariant(const FField * InField)
```

AST · строки 428–432

```
430 Записывает в Container.Field значение const_cast<FField*>(InField)
431 Вызывает check(!IsUObject())
```

<a id="sym-1255439"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 435 · function

```
FFieldVariant::FFieldVariant(EConstEval,UObject * InObject)
```

Выполняет присваивание Container.Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 435–439

```
438 Записывает в Container.Object значение InObject
```

<a id="sym-1255440"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 441 · function

```
FFieldVariant::FFieldVariant(EConstEval,const FField * InField)
```

AST · строки 441–444

```
443 Записывает в Container.Field значение const_cast<FField*>(InField)
```

<a id="sym-1255441"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 451 · function

```
FFieldVariant::FFieldVariant(T && InObject)
```

AST · строки 451–456

```
453 Записывает в Container.Object значение const_cast<UObject*>(ImplicitConv<const UObject*>(InObject))
454 Записывает в Container.Object значение (UObject*)((uintptr_t)Container.Object | UObjectMask)
455 Вызывает ConditionallyMarkAsReachable()
```

<a id="sym-1255442"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 458 · function

```
FFieldVariant::FFieldVariant(TYPE_OF_NULLPTR)
```

AST · строки 458–461

```
459 Инициализирует — : FFieldVariant()
460 Пустое тело функции.
```

<a id="sym-1255443"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 463 · function

```
FFieldVariant::FFieldVariant(const FFieldVariant & Other)
```

AST · строки 463–467

```
464 Инициализирует — : Container(Other.Container)
466 Вызывает ConditionallyMarkAsReachable()
```

<a id="sym-1255444"></a>

## FFieldVariant::operator =

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 469 · function

```
FFieldVariant & FFieldVariant::operator =(const FFieldVariant & Other)
```

Границы Ctags · строки 469–474

```
471 Записывает в Container значение Other.Container
472 Вызывает ConditionallyMarkAsReachable()
473 Возвращает *this
```

<a id="sym-1255445"></a>

## FFieldVariant::FFieldVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 476 · function

```
FFieldVariant::FFieldVariant(FFieldVariant && Other)
```

AST · строки 476–480

```
477 Инициализирует — : Container(Other.Container)
479 Вызывает ConditionallyMarkAsReachable()
```

<a id="sym-1255446"></a>

## FFieldVariant::operator =

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 482 · function

```
FFieldVariant & FFieldVariant::operator =(FFieldVariant && Other)
```

Границы Ctags · строки 482–487

```
484 Записывает в Container значение Other.Container
485 Вызывает ConditionallyMarkAsReachable()
486 Возвращает *this
```

<a id="sym-1255447"></a>

## FFieldVariant::IsUObject

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 489 · function

```
bool FFieldVariant::IsUObject() const
```

AST · строки 489–492

```
491 Возвращает (uintptr_t)Container.Object & UObjectMask
```

<a id="sym-1255448"></a>

## FFieldVariant::IsValid

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 493 · function

```
bool FFieldVariant::IsValid() const
```

AST · строки 493–496

```
495 Возвращает !!ToUObjectUnsafe()
```

<a id="sym-1255449"></a>

## FFieldVariant::IsValidLowLevel

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 497 · prototype

```
bool FFieldVariant::IsValidLowLevel() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243049)

<a id="sym-1255450"></a>

## FFieldVariant::operator bool

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 498 · function

```
FFieldVariant::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 498–501

```
500 Возвращает IsValid()
```

<a id="sym-1255451"></a>

## FFieldVariant::IsA

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 502 · prototype

```
bool FFieldVariant::IsA(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243039)

<a id="sym-1255452"></a>

## FFieldVariant::IsA

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 503 · prototype

```
bool FFieldVariant::IsA(const FFieldClass * InClass) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243040)

<a id="sym-1255453"></a>

## FFieldVariant::IsA

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 505 · function

```
bool FFieldVariant::IsA() const
```

AST · строки 505–509

```
507 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
508 Возвращает IsA(T::StaticClass())
```

<a id="sym-1255454"></a>

## FFieldVariant::Get

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 512 · function

```
T * FFieldVariant::Get() const
```

AST · строки 512–527

```
514 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
515 Если (IsA(T::StaticClass()))
517   Если (std::is_base_of_v<UObject, T>)
519     Возвращает static_cast<T*>(ToUObjectUnsafe())
521   Иначе
523     Возвращает static_cast<T*>(ToFieldUnsafe())
526 Возвращает nullptr
```

<a id="sym-1255455"></a>

## FFieldVariant::ToUObject

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 529 · function

```
UObject * FFieldVariant::ToUObject() const
```

AST · строки 529–539

```
531 Если (IsUObject())
533   Возвращает ToUObjectUnsafe()
535 Иначе
537   Возвращает nullptr
```

<a id="sym-1255456"></a>

## FFieldVariant::ToField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 540 · function

```
FField * FFieldVariant::ToField() const
```

AST · строки 540–550

```
542 Если (!IsUObject())
544   Возвращает ToFieldUnsafe()
546 Иначе
548   Возвращает nullptr
```

<a id="sym-1255457"></a>

## FFieldVariant::ToFieldUnsafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 552 · function

```
UE_FORCEINLINE_HINT FField * FFieldVariant::ToFieldUnsafe() const
```

AST · строки 552–555

```
554 Возвращает Container.Field
```

<a id="sym-1255458"></a>

## FFieldVariant::ToUObjectUnsafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 557 · function

```
UE_FORCEINLINE_HINT UObject * FFieldVariant::ToUObjectUnsafe() const
```

AST · строки 557–560

```
559 Возвращает (UObject*)((uintptr_t)Container.Object & ~UObjectMask)
```

<a id="sym-1255459"></a>

## FFieldVariant::GetRawPointer

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 563 · function

```
void * FFieldVariant::GetRawPointer() const
```

AST · строки 563–566

```
565 Возвращает (void*)Container.Unknown
```

<a id="sym-1255460"></a>

## FFieldVariant::GetOwnerVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 567 · prototype

```
FFieldVariant FFieldVariant::GetOwnerVariant() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243038)

<a id="sym-1255461"></a>

## FFieldVariant::GetOwnerClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 568 · prototype

```
UClass * FFieldVariant::GetOwnerClass() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243041)

<a id="sym-1255462"></a>

## FFieldVariant::GetFullName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 569 · prototype

```
FString FFieldVariant::GetFullName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243042)

<a id="sym-1255463"></a>

## FFieldVariant::GetPathName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 570 · prototype

```
FString FFieldVariant::GetPathName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243043)

<a id="sym-1255464"></a>

## FFieldVariant::GetName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 571 · prototype

```
FString FFieldVariant::GetName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243044)

<a id="sym-1255465"></a>

## FFieldVariant::GetClassName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 572 · prototype

```
FString FFieldVariant::GetClassName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243046)

<a id="sym-1255466"></a>

## FFieldVariant::GetFName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 573 · prototype

```
FName FFieldVariant::GetFName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243045)

<a id="sym-1255467"></a>

## FFieldVariant::IsNative

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 574 · prototype

```
bool FFieldVariant::IsNative() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243047)

<a id="sym-1255468"></a>

## FFieldVariant::GetOutermost

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 575 · prototype

```
UPackage * FFieldVariant::GetOutermost() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243048)

<a id="sym-1255469"></a>

## FFieldVariant::operator ==

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 577 · function

```
bool FFieldVariant::operator ==(const FFieldVariant & Other) const
```

Результат определяет оператор == для левого операнда Container.Field и правого операнда Other.Container.Field.

AST · строки 577–580

```
579 Возвращает Container.Field == Other.Container.Field
```

<a id="sym-1255470"></a>

## FFieldVariant::operator !=

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 581 · function

```
bool FFieldVariant::operator !=(const FFieldVariant & Other) const
```

Результат определяет оператор != для левого операнда Container.Field и правого операнда Other.Container.Field.

AST · строки 581–584

```
583 Возвращает Container.Field != Other.Container.Field
```

<a id="sym-1255471"></a>

## FFieldVariant::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 587 · prototype

```
bool FFieldVariant::HasMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243050)

<a id="sym-1255472"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 591 · function

```
uint32 GetTypeHash(const FFieldVariant & InFieldVariant)
```

AST · строки 591–594

```
593 Возвращает GetTypeHash(InFieldVariant.GetRawPointer())
```

<a id="sym-1255473"></a>

## FField::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 604 · prototype

```
FField::UE_NONCOPYABLE(FField)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255474"></a>

## FField::StaticClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 627 · prototype

```
FFieldClass * FField::StaticClass()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243052)

<a id="sym-1255475"></a>

## FField::GetFieldSize

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 632 · function

```
SIZE_T FField::GetFieldSize() const
```

Возвращает результат sizeof с аргументами FField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает sizeof(FField)
```

<a id="sym-1255476"></a>

## FField::StaticClassCastFlagsPrivate

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 637 · function

```
EClassCastFlags FField::StaticClassCastFlagsPrivate()
```

AST · строки 637–640

```
639 Возвращает CASTCLASS_UField
```

<a id="sym-1255477"></a>

## FField::StaticClassCastFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 641 · function

```
EClassCastFlags FField::StaticClassCastFlags()
```

AST · строки 641–644

```
643 Возвращает CASTCLASS_UField
```

<a id="sym-1255478"></a>

## FField::FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 662 · prototype

```
FField::FField(EInternal InInernal,FFieldClass * InClass)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243053)

Комментарий исходника

```
Constructors.
```

<a id="sym-1255479"></a>

## FField::FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 663 · prototype

```
FField::FField(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243054)

<a id="sym-1255480"></a>

## FField::FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 665 · function

```
FField::FField(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 665–665

```
665 Инициализирует — : FField(InOwner, InName)
665 Пустое тело функции.
```

<a id="sym-1255481"></a>

## FField::FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 667 · prototype

```
FField::FField(UField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243056)

<a id="sym-1255482"></a>

## FField::~FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 669 · prototype

```
FField::~FField()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243055)

<a id="sym-1255483"></a>

## FField::FField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 672 · function

```
FField::FField(EConstEval,UE::CodeGen::ConstInit::FFieldOwnerParam InOwner,FField * InNext,const UTF8CHAR * InNameUTF8)
```

AST · строки 672–681

```
673 Инициализирует — : NameTempUTF8(InNameUTF8) , Owner(InOwner.bIsObject ? FFieldVariant(ConstEval, InOwner.Value.Object) : FFieldVariant(ConstEval, InOwner.Value.Field)) , Next(InNext) , NamePrivate() #if WITH_METADATA , MetaDataMap(nullptr)
680 Пустое тело функции.
```

<a id="sym-1255484"></a>

## FField::Serialize

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 685 · prototype

```
void FField::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243061)

Комментарий исходника

```
Begin UObject interface: the following functions mimic UObject interface for easier transition from UProperties to FProperties
```

<a id="sym-1255485"></a>

## FField::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 688 · function

```
void FField::PostLoad()
```

Границы Ctags · строки 688–688

```
688 Пустое тело функции.
```

<a id="sym-1255486"></a>

## FField::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 690 · function

```
void FField::BeginDestroy()
```

Границы Ctags · строки 690–690

```
690 Пустое тело функции.
```

<a id="sym-1255487"></a>

## FField::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 692 · prototype

```
void FField::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243062)

<a id="sym-1255488"></a>

## FField::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 693 · prototype

```
void FField::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243063)

<a id="sym-1255489"></a>

## FField::IsRooted

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 694 · prototype

```
bool FField::IsRooted() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243064)

<a id="sym-1255490"></a>

## FField::IsNative

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 695 · prototype

```
bool FField::IsNative() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243065)

<a id="sym-1255491"></a>

## FField::IsValidLowLevel

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 696 · prototype

```
bool FField::IsValidLowLevel() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243066)

<a id="sym-1255492"></a>

## FField::IsIn

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 697 · prototype

```
bool FField::IsIn(const UObject * InOwner) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243067)

<a id="sym-1255493"></a>

## FField::IsIn

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 698 · prototype

```
bool FField::IsIn(const FField * InOwner) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243068)

<a id="sym-1255494"></a>

## FField::GetLinker

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 699 · prototype

```
FLinkerLoad * FField::GetLinker() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243069)

<a id="sym-1255495"></a>

## FField::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 701 · prototype

```
void FField::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242597)

<a id="sym-1255496"></a>

## FField::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 706 · prototype

```
void FField::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243070)

Комментарий исходника

```
Begin UField interface.
```

<a id="sym-1255497"></a>

## FField::Bind

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 709 · function

```
void FField::Bind()
```

Границы Ctags · строки 709–709

```
709 Пустое тело функции.
```

<a id="sym-1255498"></a>

## FField::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 714 · prototype

```
FField * FField::Construct(const FFieldVariant & InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243051)

Комментарий исходника

```
Constructs a new field given its class
```

<a id="sym-1255499"></a>

## FField::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 716 · function

```
FField * FField::Construct(const FFieldVariant & InOwner,const FName & InName,EObjectFlags InFlags)
```

Возвращает результат Construct с аргументами InOwner, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–716

```
716 Возвращает Construct(InOwner, InName)
```

<a id="sym-1255500"></a>

## FField::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 718 · prototype

```
FField * FField::Construct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243097)

Комментарий исходника

```
Constructs a new field given the name of its class
```

<a id="sym-1255501"></a>

## FField::Construct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 720 · function

```
FField * FField::Construct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName,EObjectFlags InFlags)
```

Возвращает результат Construct с аргументами FieldTypeName, InOwner, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–720

```
720 Возвращает Construct(FieldTypeName, InOwner, InName)
```

<a id="sym-1255502"></a>

## FField::TryConstruct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 722 · prototype

```
FField * FField::TryConstruct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243098)

Комментарий исходника

```
Tries to construct a new field given the name of its class. Returns null if the type does not exist.
```

<a id="sym-1255503"></a>

## FField::TryConstruct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 724 · function

```
FField * FField::TryConstruct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName,EObjectFlags InFlags)
```

Возвращает результат TryConstruct с аргументами FieldTypeName, InOwner, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает TryConstruct(FieldTypeName, InOwner, InName)
```

<a id="sym-1255504"></a>

## FField::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 727 · prototype

```
void FField::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243095)

Комментарий исходника

```
Fixups after duplicating a Field
```

<a id="sym-1255505"></a>

## FField::InitializeConstInitField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 731 · prototype

```
void FField::InitializeConstInitField(FField * InOwner)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242586)

Комментарий исходника

```
For a const-initialized property, initialize the FName from a cached string and tag the owner pointer
```

<a id="sym-1255506"></a>

## FField::InitializeConstInitField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 732 · prototype

```
void FField::InitializeConstInitField(UObject * InOwner)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242587)

<a id="sym-1255507"></a>

## FField::SetFlagsTo

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 737 · function

```
void FField::SetFlagsTo(EObjectFlags NewFlags)
```

AST · строки 737–737

```
737 Пустое тело функции.
```

<a id="sym-1255508"></a>

## FField::GetFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 740 · function

```
EObjectFlags FField::GetFlags() const
```

AST · строки 740–740

```
740 Возвращает RF_NoFlags
```

<a id="sym-1255509"></a>

## FField::SetFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 742 · function

```
void FField::SetFlags(EObjectFlags NewFlags)
```

AST · строки 742–742

```
742 Пустое тело функции.
```

<a id="sym-1255510"></a>

## FField::ClearFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 744 · function

```
void FField::ClearFlags(EObjectFlags NewFlags)
```

AST · строки 744–744

```
744 Пустое тело функции.
```

<a id="sym-1255511"></a>

## FField::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 746 · function

```
bool FField::HasAnyFlags(EObjectFlags FlagsToCheck) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 746–746

```
746 Возвращает false
```

<a id="sym-1255512"></a>

## FField::HasAllFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 748 · function

```
bool FField::HasAllFlags(EObjectFlags FlagsToCheck) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 748–748

```
748 Возвращает false
```

<a id="sym-1255513"></a>

## FField::GetClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 750 · function

```
FFieldClass * FField::GetClass() const
```

AST · строки 750–753

```
752 Возвращает ClassPrivate
```

<a id="sym-1255514"></a>

## FField::GetCastFlags

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 754 · function

```
uint64 FField::GetCastFlags() const
```

AST · строки 754–757

```
756 Возвращает GetClass()->GetCastFlags()
```

<a id="sym-1255515"></a>

## FField::IsA

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 759 · function

```
bool FField::IsA(const FFieldClass * FieldType) const
```

AST · строки 759–763

```
761 Вызывает check(FieldType)
762 Возвращает GetClass()->IsChildOf(FieldType)
```

<a id="sym-1255516"></a>

## FField::IsA

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 766 · function

```
bool FField::IsA() const
```

AST · строки 766–776

```
768 Если (!!(T::StaticClassCastFlagsPrivate()))
770   Возвращает !!(GetCastFlags() & T::StaticClassCastFlagsPrivate())
772 Иначе
774   Возвращает GetClass()->IsChildOf(T::StaticClass())
```

<a id="sym-1255517"></a>

## FField::AppendName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 778 · function

```
void FField::AppendName(FString & ResultString) const
```

AST · строки 778–781

```
780 Вызывает GetFName().AppendString(ResultString)
```

<a id="sym-1255518"></a>

## FField::GetOwnerVariant

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 784 · function

```
FFieldVariant FField::GetOwnerVariant() const
```

AST · строки 784–787

```
786 Возвращает Owner
```

<a id="sym-1255519"></a>

## FField::GetOwnerUObject

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 790 · function

```
UObject * FField::GetOwnerUObject() const
```

AST · строки 790–799

```
792 Объявляет — FFieldVariant TempOuter = Owner;
793 Цикл с условием — while (!TempOuter.IsUObject() && TempOuter.IsValid())
796   Записывает в TempOuter значение TempOuter.ToFieldUnsafe()->Owner
798 Возвращает TempOuter.ToUObject()
```

<a id="sym-1255520"></a>

## FField::InternalGetOwnerAsUObjectUnsafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 802 · function

```
UE_FORCEINLINE_HINT UObject * FField::InternalGetOwnerAsUObjectUnsafe() const
```

Возвращает результат Owner.ToUObjectUnsafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает Owner.ToUObjectUnsafe()
```

<a id="sym-1255521"></a>

## FField::GetOwnerClass

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 808 · prototype

```
UClass * FField::GetOwnerClass() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243057)

Комментарий исходника

```
Goes up the outer chain to look for a UClass
```

<a id="sym-1255522"></a>

## FField::GetOwnerStruct

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 811 · prototype

```
UStruct * FField::GetOwnerStruct() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243058)

Комментарий исходника

```
Goes up the outer chain to look for a UStruct
```

<a id="sym-1255523"></a>

## FField::GetOwnerUField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 814 · prototype

```
UField * FField::GetOwnerUField() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243059)

Комментарий исходника

```
Goes up the outer chain to look for a UField
```

<a id="sym-1255524"></a>

## FField::GetOutermost

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 817 · prototype

```
UPackage * FField::GetOutermost() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243060)

Комментарий исходника

```
Goes up the outer chain to look for the outermost package
```

<a id="sym-1255525"></a>

## FField::GetTypedOwner

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 820 · prototype

```
UObject * FField::GetTypedOwner(UClass * Target) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243074)

Комментарий исходника

```
Goes up the outer chain to look for the outer of the specified type
```

<a id="sym-1255526"></a>

## FField::GetTypedOwner

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 823 · prototype

```
FField * FField::GetTypedOwner(FFieldClass * Target) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243077)

Комментарий исходника

```
Goes up the outer chain to look for the outer of the specified type
```

<a id="sym-1255527"></a>

## FField::GetOwner

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 826 · function

```
T * FField::GetOwner() const
```

AST · строки 826–830

```
828 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
829 Возвращает Owner.Get<T>()
```

<a id="sym-1255528"></a>

## FField::GetOwnerChecked

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 834 · function

```
FUNCTION_NON_NULL_RETURN_START T * FField::GetOwnerChecked() const
```

Границы Ctags · строки 834–841

```
837 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
838 Объявляет — T* Result = Owner.Get<T>();
839 Вызывает check(Result)
840 Возвращает Result
```

<a id="sym-1255529"></a>

## FField::GetTypedOwner

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 844 · function

```
T * FField::GetTypedOwner() const
```

AST · строки 844–848

```
846 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
847 Возвращает static_cast<T*>(GetTypedOwner(T::StaticClass()))
```

<a id="sym-1255530"></a>

## FField::GetFName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 850 · function

```
FName FField::GetFName() const
```

AST с фрагментами · строки 850–862

```
852 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
858 Операция — else { return NAME_None; }
```

<a id="sym-1255531"></a>

## FField::GetName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 864 · function

```
FString FField::GetName() const
```

AST с фрагментами · строки 864–876

```
866 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
872 Операция — else { return TEXT("None"); }
```

<a id="sym-1255532"></a>

## FField::GetName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 878 · function

```
void FField::GetName(FString & OutName) const
```

AST с фрагментами · строки 878–890

```
880 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
886 Операция — else { OutName = TEXT("None"); }
```

<a id="sym-1255533"></a>

## FField::Rename

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 892 · prototype

```
void FField::Rename(const FName & NewName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243076)

<a id="sym-1255534"></a>

## FField::GetPathName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 894 · prototype

```
FString FField::GetPathName(const UObject * StopOuter=nullptr) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243071)

<a id="sym-1255535"></a>

## FField::GetPathName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 895 · prototype

```
void FField::GetPathName(const UObject * StopOuter,FStringBuilderBase & ResultString) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243072)

<a id="sym-1255536"></a>

## FField::GetFullName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 896 · prototype

```
FString FField::GetFullName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243073)

<a id="sym-1255537"></a>

## FField::GetAuthoredName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 903 · prototype

```
FString FField::GetAuthoredName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243075)

Комментарий исходника

```
Returns a human readable string that was assigned to this field at creation.
By default this is the same as GetName() but it can be overridden if that is an internal-only name.
This name is consistent in editor/cooked builds, is not localized, and is useful for data import/export.
```

<a id="sym-1255538"></a>

## FField::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 906 · function

```
FField * FField::GetInnerFieldByName(const FName & InName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 906–909

```
908 Возвращает nullptr
```

<a id="sym-1255539"></a>

## FField::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 912 · function

```
void FField::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 912–914

```
913 Пустое тело функции.
```

<a id="sym-1255540"></a>

## FField::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 928 · function

```
bool FField::HasMetaData(const TCHAR * Key) const
```

AST · строки 928–928

```
928 Возвращает FindMetaData(Key) != nullptr
```

<a id="sym-1255541"></a>

## FField::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 929 · function

```
bool FField::HasMetaData(const FName & Key) const
```

AST · строки 929–929

```
929 Возвращает FindMetaData(Key) != nullptr
```

<a id="sym-1255542"></a>

## FField::FindMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 937 · prototype

```
const FString * FField::FindMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243078)

Комментарий исходника

```
Find the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key if it exists, null otherwise
```

<a id="sym-1255543"></a>

## FField::FindMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 938 · prototype

```
const FString * FField::FindMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243079)

<a id="sym-1255544"></a>

## FField::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 946 · prototype

```
const FString & FField::GetMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243080)

Комментарий исходника

```
Find the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key
```

<a id="sym-1255545"></a>

## FField::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 947 · prototype

```
const FString & FField::GetMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243081)

<a id="sym-1255546"></a>

## FField::GetMetaDataText

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 957 · prototype

```
const FText FField::GetMetaDataText(const TCHAR * MetaDataKey,const FTextKey LocalizationNamespace=FTextKey (),const FTextKey LocalizationKey=FTextKey ()) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243082)

Комментарий исходника

```
Find the metadata value associated with the key and localization namespace and key

@param Key						The key to lookup in the metadata
@param LocalizationNamespace		Namespace to lookup in the localization manager
@param LocalizationKey			Key to lookup in the localization manager
@return							Localized metadata if available, defaults to whatever is provided via GetMetaData
```

<a id="sym-1255547"></a>

## FField::GetMetaDataText

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 958 · prototype

```
const FText FField::GetMetaDataText(const FName & MetaDataKey,const FTextKey LocalizationNamespace=FTextKey (),const FTextKey LocalizationKey=FTextKey ()) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243083)

<a id="sym-1255548"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 966 · prototype

```
void FField::SetMetaData(const TCHAR * Key,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243084)

Комментарий исходника

```
Sets the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key
```

<a id="sym-1255549"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 967 · prototype

```
void FField::SetMetaData(const FName & Key,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243086)

<a id="sym-1255550"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 969 · prototype

```
void FField::SetMetaData(const TCHAR * Key,FString && InValue)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243085)

<a id="sym-1255551"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 970 · prototype

```
void FField::SetMetaData(const FName & Key,FString && InValue)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243087)

<a id="sym-1255552"></a>

## FField::GetBoolMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 978 · function

```
bool FField::GetBoolMetaData(const TCHAR * Key) const
```

AST · строки 978–983

```
980 Объявляет — const FString& BoolString = GetMetaData(Key);
982 Возвращает (BoolString == "true")
```

<a id="sym-1255553"></a>

## FField::GetBoolMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 984 · function

```
bool FField::GetBoolMetaData(const FName & Key) const
```

AST · строки 984–989

```
986 Объявляет — const FString& BoolString = GetMetaData(Key);
988 Возвращает (BoolString == "true")
```

<a id="sym-1255554"></a>

## FField::GetIntMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 997 · function

```
int32 FField::GetIntMetaData(const TCHAR * Key) const
```

AST · строки 997–1002

```
999 Объявляет — const FString& INTString = GetMetaData(Key);
1000 Объявляет — int32 Value = FCString::Atoi(*INTString);
1001 Возвращает Value
```

<a id="sym-1255555"></a>

## FField::GetIntMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1003 · function

```
int32 FField::GetIntMetaData(const FName & Key) const
```

AST · строки 1003–1008

```
1005 Объявляет — const FString& INTString = GetMetaData(Key);
1006 Объявляет — int32 Value = FCString::Atoi(*INTString);
1007 Возвращает Value
```

<a id="sym-1255556"></a>

## FField::GetFloatMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1016 · function

```
float FField::GetFloatMetaData(const TCHAR * Key) const
```

AST · строки 1016–1022

```
1018 Объявляет — const FString& FLOATString = GetMetaData(Key);
1020 Объявляет — float Value = FCString::Atof(*FLOATString);
1021 Возвращает Value
```

<a id="sym-1255557"></a>

## FField::GetFloatMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1023 · function

```
float FField::GetFloatMetaData(const FName & Key) const
```

AST · строки 1023–1029

```
1025 Объявляет — const FString& FLOATString = GetMetaData(Key);
1027 Объявляет — float Value = FCString::Atof(*FLOATString);
1028 Возвращает Value
```

<a id="sym-1255558"></a>

## FField::GetDoubleMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1037 · function

```
double FField::GetDoubleMetaData(const TCHAR * Key) const
```

AST · строки 1037–1043

```
1039 Объявляет — const FString& DOUBLEString = GetMetaData(Key);
1041 Объявляет — double Value = FCString::Atod(*DOUBLEString);
1042 Возвращает Value
```

<a id="sym-1255559"></a>

## FField::GetDoubleMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1044 · function

```
double FField::GetDoubleMetaData(const FName & Key) const
```

AST · строки 1044–1050

```
1046 Объявляет — const FString& DOUBLEString = GetMetaData(Key);
1048 Объявляет — double Value = FCString::Atod(*DOUBLEString);
1049 Возвращает Value
```

<a id="sym-1255560"></a>

## FField::GetClassMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1058 · prototype

```
UClass * FField::GetClassMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243088)

Комментарий исходника

```
Find the metadata value associated with the key
and return Class
@param Key The key to lookup in the metadata
@return the class value stored in the metadata.
```

<a id="sym-1255561"></a>

## FField::GetClassMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1059 · prototype

```
UClass * FField::GetClassMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243089)

<a id="sym-1255562"></a>

## FField::RemoveMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1062 · prototype

```
void FField::RemoveMetaData(const TCHAR * Key)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243090)

Комментарий исходника

```
Clear any metadata associated with the key
```

<a id="sym-1255563"></a>

## FField::RemoveMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1063 · prototype

```
void FField::RemoveMetaData(const FName & Key)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243091)

<a id="sym-1255564"></a>

## FField::GetMetaDataMap

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1066 · prototype

```
const TMap<FName,FString> * FField::GetMetaDataMap() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243092)

Комментарий исходника

```
Gets all metadata associated with this field
```

<a id="sym-1255565"></a>

## FField::AppendMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1069 · prototype

```
void FField::AppendMetaData(const TMap<FName,FString> & MetaDataMapToAppend)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243093)

Комментарий исходника

```
Append the given metadata to this field
```

<a id="sym-1255566"></a>

## FField::CopyMetaData

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1072 · prototype

```
void FField::CopyMetaData(const FField * InSourceField,FField * InDestField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243094)

Комментарий исходника

```
Copies all metadata from Source Field to Dest Field
```

<a id="sym-1255567"></a>

## FField::GetFullGroupName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1083 · prototype

```
FString FField::GetFullGroupName(bool bStartWithOuter) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243100)

Комментарий исходника

```
Walks up the chain of packages until it reaches the top level, which it ignores.

@param	bStartWithOuter		whether to include this object's name in the returned string
@return	string containing the path name for this object, minus the outermost-package's name
```

<a id="sym-1255568"></a>

## FField::GetDisplayNameText

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1090 · prototype

```
FText FField::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243102)

Комментарий исходника

```
Finds the localized display name or native display name as a fallback.

@return The display name for this object.
```

<a id="sym-1255569"></a>

## FField::GetToolTipText

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1099 · prototype

```
FText FField::GetToolTipText(bool bShortTooltip=false) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243103)

Комментарий исходника

```
Finds the localized tooltip or native tooltip as a fallback.

@param bShortTooltip Look for a shorter version of the tooltip (falls back to the long tooltip if none was specified)

@return The tooltip for this object.
```

<a id="sym-1255570"></a>

## FField::CreateFromUField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1102 · prototype

```
FField * FField::CreateFromUField(UField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243105)

Комментарий исходника

```
Creates a new FField from existing UField
```

<a id="sym-1255571"></a>

## FField::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1104 · prototype

```
FField::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConvertCustomUFieldToFField,FFieldClass *,UField *,FField * &)
```

Явное объявление · строки 1104–1104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConvertCustomUFieldToFField,FFieldClass *,UField *,FField * &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1255572"></a>

## FField::GetConvertCustomUFieldToFFieldDelegate

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1106 · prototype

```
FOnConvertCustomUFieldToFField & FField::GetConvertCustomUFieldToFFieldDelegate()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243104)

Комментарий исходника

```
Gets a delegate to convert custom UField types to FFields
```

<a id="sym-1255573"></a>

## FField::Duplicate

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1111 · prototype

```
FField * FField::Duplicate(const FField * InField,FFieldVariant DestOwner,const FName DestName=NAME_None)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243096)

Комментарий исходника

```
Duplicates an FField
```

<a id="sym-1255574"></a>

## FField::Duplicate

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1113 · function

```
FField * FField::Duplicate(const FField * InField,FFieldVariant DestOwner,const FName DestName,EObjectFlags FlagMask,EInternalObjectFlags InternalFlagsMask=EInternalObjectFlags_AllFlags)
```

Возвращает результат Duplicate с аргументами InField, DestOwner, DestName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1116

```
1115 Возвращает Duplicate(InField, DestOwner, DestName)
```

<a id="sym-1255575"></a>

## FField::GenerateFFieldName

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1119 · prototype

```
FName FField::GenerateFFieldName(FFieldVariant InOwner,FFieldClass * InClass)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243099)

Комментарий исходника

```
Generates a name for a Field of a given type. Each generated name is unique in the current runtime
```

<a id="sym-1255576"></a>

## CastField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1127 · function

```
UE_FORCEINLINE_HINT FieldType * CastField(FField * Src)
```

AST · строки 1127–1130

```
1129 Возвращает Src && Src->IsA<FieldType>() ? static_cast<FieldType*>(Src) : nullptr
```

<a id="sym-1255577"></a>

## CastField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1133 · function

```
UE_FORCEINLINE_HINT const FieldType * CastField(const FField * Src)
```

AST · строки 1133–1136

```
1135 Возвращает Src && Src->IsA<FieldType>() ? static_cast<const FieldType*>(Src) : nullptr
```

<a id="sym-1255578"></a>

## ExactCastField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1139 · function

```
UE_FORCEINLINE_HINT FieldType * ExactCastField(FField * Src)
```

AST · строки 1139–1142

```
1141 Возвращает (Src && (Src->GetClass() == FieldType::StaticClass())) ? static_cast<FieldType*>(Src) : nullptr
```

<a id="sym-1255579"></a>

## ExactCastField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1145 · function

```
UE_FORCEINLINE_HINT FieldType * ExactCastField(const FField * Src)
```

AST · строки 1145–1148

```
1147 Возвращает (Src && (Src->GetClass() == FieldType::StaticClass())) ? static_cast<const FieldType*>(Src) : nullptr
```

<a id="sym-1255580"></a>

## CastFieldChecked

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1152 · function

```
FUNCTION_NON_NULL_RETURN_START FieldType * CastFieldChecked(FField * Src)
```

AST · строки 1152–1162

```
1155 Ветка препроцессора — #if !DO_CHECK
1156   Возвращает (FieldType*)Src
1157   Ветка препроцессора — #else
1158     Объявляет — FieldType* CastResult = Src && Src->IsA<FieldType>() ? static_cast<FieldType*>(Src) : nullptr;
1159     Вызывает checkf(CastResult, TEXT("CastFieldChecked failed with 0x%016llx"), (int64)(PTRINT)Src)
1160     Возвращает CastResult
```

<a id="sym-1255581"></a>

## CastFieldChecked

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1166 · function

```
FUNCTION_NON_NULL_RETURN_START const FieldType * CastFieldChecked(const FField * Src)
```

AST · строки 1166–1176

```
1169 Ветка препроцессора — #if !DO_CHECK
1170   Возвращает (const FieldType*)Src
1171   Ветка препроцессора — #else
1172     Объявляет — const FieldType* CastResult = Src && Src->IsA<FieldType>() ? static_cast<const FieldType*>(Src) : nullptr;
1173     Вызывает checkf(CastResult, TEXT("CastFieldChecked failed with 0x%016llx"), (int64)(PTRINT)Src)
1174     Возвращает CastResult
```

<a id="sym-1255582"></a>

## CastFieldCheckedNullAllowed

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1179 · function

```
FieldType * CastFieldCheckedNullAllowed(FField * Src)
```

AST · строки 1179–1188

```
1181 Ветка препроцессора — #if !DO_CHECK
1182   Возвращает (FieldType*)Src
1183   Ветка препроцессора — #else
1184     Объявляет — FieldType* CastResult = Src && Src->IsA<FieldType>() ? static_cast<FieldType*>(Src) : nullptr;
1185     Вызывает checkf(CastResult || !Src, TEXT("CastFieldCheckedNullAllowed failed with 0x%016llx"), (int64)(PTRINT)Src)
1186     Возвращает CastResult
```

<a id="sym-1255583"></a>

## CastFieldCheckedNullAllowed

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1191 · function

```
const FieldType * CastFieldCheckedNullAllowed(const FField * Src)
```

AST · строки 1191–1200

```
1193 Ветка препроцессора — #if !DO_CHECK
1194   Возвращает (const FieldType*)Src
1195   Ветка препроцессора — #else
1196     Объявляет — const FieldType* CastResult = Src && Src->IsA<FieldType>() ? static_cast<const FieldType*>(Src) : nullptr;
1197     Вызывает checkf(CastResult || !Src, TEXT("CastFieldCheckedNullAllowed failed with 0x%016llx"), (int64)(PTRINT)Src)
1198     Возвращает CastResult
```

<a id="sym-1255584"></a>

## SerializeSingleField

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1206 · function

```
void SerializeSingleField(FArchive & Ar,FieldType * & Field,FFieldVariant Owner)
```

AST · строки 1206–1232

```
1208 Если (Ar.IsLoading())
1210   Объявляет — FName PropertyTypeName;
1211   Операция — Ar << PropertyTypeName
1212   Если (PropertyTypeName != NAME_None)
1214     Записывает в Field значение CastField<FieldType>(FField::Construct(PropertyTypeName, Owner, NAME_None))
1215     Вызывает check(Field)
1216     Вызывает Field->Serialize(Ar)
1218   Иначе
1220     Записывает в Field значение nullptr
1223 Иначе
1225   Объявляет — FName PropertyTypeName = Field ? Field->GetClass()->GetFName() : NAME_None;
1226   Операция — Ar << PropertyTypeName
1227   Если (Field)
1229     Вызывает Field->Serialize(Ar)
```

<a id="sym-1255585"></a>

## GetFNameSafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1237 · function

```
FName GetFNameSafe(const FField * InField)
```

AST · строки 1237–1247

```
1239 Если (InField)
1241   Возвращает InField->GetFName()
1243 Иначе
1245   Возвращает NAME_None
```

<a id="sym-1255586"></a>

## GetNameSafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1251 · function

```
FString GetNameSafe(const FField * InField)
```

AST · строки 1251–1261

```
1253 Если (InField)
1255   Возвращает InField->GetName()
1257 Иначе
1259   Возвращает TEXT("none")
```

<a id="sym-1255587"></a>

## GetFullNameSafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1265 · prototype

```
FString GetFullNameSafe(const FField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243106)

Комментарий исходника

```
Gets the full name of the provided field. If the field pointer is null, the result is "none"
```

<a id="sym-1255588"></a>

## GetPathNameSafe

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1269 · prototype

```
FString GetPathNameSafe(const FField * InField,const UObject * StopOuter=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243107)

Комментарий исходника

```
Gets the path name of the provided field. If the field pointer is null, the result is "none"
```

<a id="sym-1255589"></a>

## FindFPropertyByPath

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1273 · prototype

```
FField * FindFPropertyByPath(const TCHAR * InFieldPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243108)

Комментарий исходника

```
Finds a field given a path to the field (Package.Class[:Subobject:...]:FieldName)
```

<a id="sym-1255590"></a>

## FindFProperty

Source/Runtime/CoreUObject/Public/UObject/Field.h, строка 1278 · function

```
FieldType * FindFProperty(const TCHAR * InFieldPath)
```

AST · строки 1278–1282

```
1280 Объявляет — FField* FoundField = FindFPropertyByPath(InFieldPath);
1281 Возвращает CastField<FieldType>(FoundField)
```

<a id="sym-1255591"></a>

## GetInnerFieldsFromField

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 18 · function

```
void GetInnerFieldsFromField(FieldType * Owner,TArray<FieldType * > & OutFields)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает check(false)
```

<a id="sym-1255592"></a>

## GetInnerFieldsFromField

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 24 · function

```
void GetInnerFieldsFromField(FField * Owner,TArray<FField * > & OutFields)
```

Передаёт управление Owner->GetInnerFields с аргументами OutFields. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Owner->GetInnerFields(OutFields)
```

<a id="sym-1255593"></a>

## GetInnerFieldsFromField

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 30 · function

```
void GetInnerFieldsFromField(UField * Owner,TArray<UField * > & OutFields)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1255594"></a>

## TAllFieldsIterator::TAllFieldsIterator

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 55 · function

```
TAllFieldsIterator::TAllFieldsIterator(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,EInternalObjectFlags InternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 55–64

```
56 Инициализирует — : StructIterator(AdditionalExclusionFlags, /*bIncludeDerivedClasses =*/ true, InternalExclusionFlags) , FieldIterator(nullptr)
62 Вызывает CurrentFields.Reserve(4)
63 Вызывает InitFieldIterator()
```

<a id="sym-1255595"></a>

## TAllFieldsIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 67 · function

```
UE_FORCEINLINE_HINT TAllFieldsIterator::operator bool() const
```

Границы Ctags · строки 67–70

```
69 Возвращает (bool)FieldIterator || (bool)StructIterator
```

<a id="sym-1255596"></a>

## TAllFieldsIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 72 · function

```
UE_FORCEINLINE_HINT bool TAllFieldsIterator::operator !() const
```

AST · строки 72–75

```
74 Возвращает !(bool)*this
```

<a id="sym-1255597"></a>

## TAllFieldsIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 77 · function

```
bool TAllFieldsIterator::operator ==(const TAllFieldsIterator<T> & Rhs) const
```

AST · строки 77–80

```
79 Возвращает *FieldIterator == *Rhs.FieldIterator && CurrentFieldIndex == Rhs.CurrentFieldIndex
```

<a id="sym-1255598"></a>

## TAllFieldsIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 81 · function

```
bool TAllFieldsIterator::operator !=(const TAllFieldsIterator<T> & Rhs) const
```

AST · строки 81–84

```
83 Возвращает *FieldIterator != *Rhs.FieldIterator || CurrentFieldIndex != Rhs.CurrentFieldIndex
```

<a id="sym-1255599"></a>

## TAllFieldsIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 86 · function

```
void TAllFieldsIterator::operator ++()
```

AST · строки 86–90

```
88 Вызывает IterateToNextField()
89 Вызывает ConditionallyIterateToNextStruct()
```

<a id="sym-1255600"></a>

## TAllFieldsIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 91 · function

```
T * TAllFieldsIterator::operator *()
```

AST · строки 91–98

```
93 Если (CurrentFieldIndex >= 0)
95   Возвращает CastFieldChecked<T>(CurrentFields[CurrentFieldIndex])
97 Возвращает nullptr
```

<a id="sym-1255601"></a>

## TAllFieldsIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 99 · function

```
T * TAllFieldsIterator::operator ->()
```

AST · строки 99–106

```
101 Если (CurrentFieldIndex >= 0)
103   Возвращает CastFieldChecked<T>(CurrentFields[CurrentFieldIndex])
105 Возвращает nullptr
```

<a id="sym-1255602"></a>

## TAllFieldsIterator::InitCurrentFields

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 110 · function

```
void TAllFieldsIterator::InitCurrentFields()
```

AST · строки 110–117

```
112 Записывает в CurrentFieldIndex значение -1
113 Вызывает CurrentFields.Reset()
114 Объявляет — typename T::BaseFieldClass* CurrentField = *FieldIterator;
115 Вызывает CurrentFields.Add(CurrentField)
116 Вызывает GetInnerFieldsFromField<typename T::BaseFieldClass>(CurrentField, CurrentFields)
```

<a id="sym-1255603"></a>

## TAllFieldsIterator::IterateToNextField

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 120 · function

```
void TAllFieldsIterator::IterateToNextField()
```

AST · строки 120–149

```
122 Цикл с условием — while (FieldIterator)
124   Цикл — for (++CurrentFieldIndex; CurrentFieldIndex < CurrentFields.Num(); ++CurrentFieldIndex)
126     Если (CurrentFields[CurrentFieldIndex]->template IsA<T>())
128       Выходит из ближайшего цикла или switch — break;
132   Если (CurrentFieldIndex == CurrentFields.Num())
134     Операция — ++FieldIterator
135     Если (FieldIterator)
137       Вызывает InitCurrentFields()
139     Иначе
141       Записывает в CurrentFieldIndex значение -1
144   Иначе
146     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1255604"></a>

## TAllFieldsIterator::InitFieldIterator

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 152 · function

```
void TAllFieldsIterator::InitFieldIterator()
```

AST с фрагментами · строки 152–180

```
154 Цикл с условием — while (StructIterator)
156   Операция — FieldIterator.~TFieldIterator<typename T::BaseFieldClass>()
157   Операция — new (&FieldIterator) TFieldIterator<typename T::BaseFieldClass>(*StructIterator, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::IncludeDeprecated, EFieldIteratorFlags::IncludeInterfaces)
158   Если (!FieldIterator)
161     Операция — ++StructIterator
162     Записывает в CurrentFieldIndex значение -1
164   Иначе
166     Вызывает InitCurrentFields()
167     Вызывает IterateToNextField()
169     Если (!FieldIterator)
172       Операция — ++StructIterator
174     Иначе
176       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1255605"></a>

## TAllFieldsIterator::ConditionallyIterateToNextStruct

Source/Runtime/CoreUObject/Public/UObject/FieldIterator.h, строка 181 · function

```
void TAllFieldsIterator::ConditionallyIterateToNextStruct()
```

AST · строки 181–189

```
183 Если (!FieldIterator)
186   Операция — ++StructIterator
187   Вызывает InitFieldIterator()
```

<a id="sym-1255606"></a>

## FFieldPath::NeedsResolving

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 71 · function

```
bool FFieldPath::NeedsResolving() const
```

AST · строки 71–89

```
73 Если (ResolvedField)
75   Ветка препроцессора — #if WITH_EDITORONLY_DATA
76     Объявляет — UStruct* Owner = ResolvedOwner.Get();
79     Если (Owner && IsFieldPathSerialNumberIdentical(Owner))
81       Возвращает false
83     Ветка препроцессора — #else
85       Возвращает !ResolvedOwner.IsValid()
88 Возвращает true
```

<a id="sym-1255607"></a>

## FFieldPath::ClearCachedField

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 92 · function

```
void FFieldPath::ClearCachedField() const
```

AST · строки 92–99

```
94 Записывает в ResolvedField значение nullptr
95 Ветка препроцессора — #if WITH_EDITORONLY_DATA
96   Записывает в InitialFieldClass значение nullptr
97   Записывает в FieldPathSerialNumber значение 0
```

<a id="sym-1255608"></a>

## FFieldPath::IsFieldPathSerialNumberIdentical

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 105 · prototype

```
bool FFieldPath::IsFieldPathSerialNumberIdentical(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243122)

Комментарий исходника

```
Used to check if the serial number on the provided struct is identical to the one stored in this FFieldPath
```

<a id="sym-1255609"></a>

## FFieldPath::GetFieldPathSerialNumber

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 107 · prototype

```
int32 FFieldPath::GetFieldPathSerialNumber(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243123)

Комментарий исходника

```
Gets the serial number stored on the provided struct
```

<a id="sym-1255610"></a>

## FFieldPath::GetResolvedOwnerItemInternal

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 111 · function

```
UE_FORCEINLINE_HINT FUObjectItem * FFieldPath::GetResolvedOwnerItemInternal()
```

Возвращает результат ResolvedOwner.Internal_GetObjectItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает ResolvedOwner.Internal_GetObjectItem()
```

<a id="sym-1255611"></a>

## FFieldPath::ClearCachedFieldInternal

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 115 · function

```
void FFieldPath::ClearCachedFieldInternal()
```

AST · строки 115–119

```
117 Записывает в ResolvedField значение nullptr
118 Вызывает ResolvedOwner.Reset()
```

<a id="sym-1255612"></a>

## FFieldPath::TryToResolveOwnerFromStruct

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 127 · prototype

```
UStruct * FFieldPath::TryToResolveOwnerFromStruct(UStruct * InCurrentStruct=nullptr,EPathResolveType InResolveType=FFieldPath::UseStructIfOuterNotFound) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243117)

Комментарий исходника

```
Tries to resolve the field owner
@param InCurrentStruct Struct that's trying to resolve this field path
@param InResolveType Type of the resolve operation
@return Resolved owner struct
```

<a id="sym-1255613"></a>

## FFieldPath::TryToResolveOwnerFromLinker

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 135 · prototype

```
UStruct * FFieldPath::TryToResolveOwnerFromLinker(FLinkerLoad * InLinker) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243116)

Комментарий исходника

```
Tries to resolve the field owner
@param InLinker the current linker load serializing this field path
@return Resolved owner struct
```

<a id="sym-1255614"></a>

## FFieldPath::ConvertFromFullPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 143 · prototype

```
UStruct * FFieldPath::ConvertFromFullPath(FLinkerLoad * InLinker)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243114)

Комментарий исходника

```
Tries to convert the full path stored in this FFieldPath to the new format (Owner reference + path to the field)
@param InLinker the current linker load serializing this field path
@return Resulved owner struct
```

<a id="sym-1255615"></a>

## FFieldPath::FFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 147 · prototype

```
FFieldPath::FFieldPath()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255616"></a>

## FFieldPath::FFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 149 · function

```
FFieldPath::FFieldPath(FField * InField)
```

Передаёт управление Generate с аргументами InField. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Generate(InField)
```

<a id="sym-1255617"></a>

## FFieldPath::FFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 155 · prototype

```
FFieldPath::FFieldPath(UField * InField,const FName & InPropertyTypeName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243111)

<a id="sym-1255618"></a>

## FFieldPath::Generate

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 159 · prototype

```
void FFieldPath::Generate(FField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243112)

Комментарий исходника

```
Generates path from the passed in field pointer
```

<a id="sym-1255619"></a>

## FFieldPath::Generate

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 162 · prototype

```
void FFieldPath::Generate(const TCHAR * InFieldPathString)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243113)

Комментарий исходника

```
Generates path from the passed in field pointer
```

<a id="sym-1255620"></a>

## FFieldPath::GenerateFromUField

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 165 · prototype

```
void FFieldPath::GenerateFromUField(UField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243121)

<a id="sym-1255621"></a>

## FFieldPath::TryToResolvePath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 174 · prototype

```
FField * FFieldPath::TryToResolvePath(UStruct * InCurrentStruct,EPathResolveType InResolveType=FFieldPath::UseStructIfOuterNotFound) const
```

Комментарий исходника

```
Tries to resolve the path without caching the resolved pointer 
@param InCurrentStruct Struct that's trying to resolve this field path
@param OutOwnerIndex ObjectIndex of the Owner UObject
@return Resolved field or null
```

<a id="sym-1255622"></a>

## FFieldPath::ResolveField

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 181 · function

```
void FFieldPath::ResolveField(FFieldClass * ExpectedClass=FField::StaticClass (),UStruct * InCurrentStruct=nullptr,EPathResolveType InResolveType=FFieldPath::UseStructIfOuterNotFound) const
```

AST с фрагментами · строки 181–208

```
183 Объявляет — FField* FoundField = TryToResolvePath(InCurrentStruct, InResolveType);
184 Если (FoundField && FoundField->IsA(ExpectedClass) #if WITH_EDITORONLY_DATA && (!InitialFieldClass || FoundField->IsA(InitialFieldClass)) #endif // WITH_EDITORONLY_DATA )
190   Записывает в ResolvedField значение FoundField
191   Ветка препроцессора — #if WITH_EDITORONLY_DATA
192     Если (!InitialFieldClass)
194       Записывает в InitialFieldClass значение FoundField->GetClass()
196     Объявляет — UStruct* Owner = ResolvedOwner.Get();
197     Вызывает check(Owner)
198     Записывает в FieldPathSerialNumber значение GetFieldPathSerialNumber(Owner)
201 Иначе
201   Если (ResolvedField)
205     Вызывает ResolvedOwner.Reset()
206     Записывает в ResolvedField значение nullptr
```

<a id="sym-1255623"></a>

## FFieldPath::GetTyped

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 216 · function

```
FField * FFieldPath::GetTyped(FFieldClass * ExpectedType,UStruct * InCurrentStruct=nullptr) const
```

AST · строки 216–223

```
218 Если (NeedsResolving() && Path.Num())
220   Вызывает ResolveField(ExpectedType, InCurrentStruct, FFieldPath::UseStructIfOuterNotFound)
222 Возвращает ResolvedField
```

<a id="sym-1255624"></a>

## FFieldPath::IsPathToFieldEmpty

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 229 · function

```
bool FFieldPath::IsPathToFieldEmpty() const
```

AST · строки 229–232

```
231 Возвращает !Path.Num()
```

<a id="sym-1255625"></a>

## FFieldPath::IsStale

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 238 · function

```
bool FFieldPath::IsStale() const
```

AST с фрагментами · строки 238–245

```
240 Возвращает ResolvedField && (!ResolvedOwner.IsValid() #if WITH_EDITORONLY_DATA || !IsFieldPathSerialNumberIdentical(ResolvedOwner.Get()) #endif // WITH_EDITORONLY_DATA )
```

<a id="sym-1255626"></a>

## FFieldPath::Reset

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 250 · function

```
void FFieldPath::Reset()
```

AST · строки 250–255

```
252 Вызывает ClearCachedField()
253 Вызывает ResolvedOwner.Reset()
254 Вызывает Path.Empty()
```

<a id="sym-1255627"></a>

## FFieldPath::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 257 · function

```
UE_FORCEINLINE_HINT bool FFieldPath::UEOpEquals(const FFieldPath & InOther) const
```

AST · строки 257–260

```
259 Возвращает ResolvedOwner == InOther.ResolvedOwner && Path == InOther.Path
```

<a id="sym-1255628"></a>

## FFieldPath::ToString

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 262 · prototype

```
FString FFieldPath::ToString() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243119)

<a id="sym-1255629"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 267 · function

```
uint32 GetTypeHash(const FFieldPath & InPropertyPath)
```

AST · строки 267–275

```
269 Объявляет — uint32 HashValue = 0;
270 Перебор — for (const FName& PathSegment : InPropertyPath.Path)
272   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(PathSegment))
274 Возвращает HashValue
```

<a id="sym-1255630"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 287 · function

```
TFieldPath::TFieldPath()
```

AST · строки 287–288

```
288 Пустое тело функции.
```

<a id="sym-1255631"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 289 · function

```
TFieldPath::TFieldPath(const TFieldPath & Other)
```

AST · строки 289–295

```
292 Вызывает Other.Get()
294 Вызывает FFieldPath::operator=(Other)
```

<a id="sym-1255632"></a>

## TFieldPath::operator =

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 296 · function

```
TFieldPath & TFieldPath::operator =(const TFieldPath & Other)
```

Границы Ctags · строки 296–303

```
299 Вызывает Other.Get()
301 Вызывает FFieldPath::operator=(Other)
302 Возвращает *this
```

<a id="sym-1255633"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 308 · function

```
UE_FORCEINLINE_HINT TFieldPath::TFieldPath(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 308–311

```
310 Пустое тело функции.
```

<a id="sym-1255634"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 316 · function

```
TFieldPath::TFieldPath(const TCHAR * InPath)
```

AST · строки 316–320

```
317 Инициализирует — : FFieldPath()
319 Вызывает Generate(InPath)
```

<a id="sym-1255635"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 323 · function

```
TFieldPath::TFieldPath(UField * InField)
```

AST · строки 323–329

```
324 Инициализирует — : FFieldPath(InField, PropertyType::StaticClass()->GetFName())
328 Операция — static_assert(std::is_convertible_v<PropertyType*, const volatile FField*>, "TFieldPath can only be constructed with FField types");
```

<a id="sym-1255636"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 340 · function

```
TFieldPath::TFieldPath(OtherPropertyType * InProperty,EDummy1=Dummy1)
```

AST · строки 340–346

```
341 Инициализирует — : FFieldPath((FField*)CastField<PropertyType>(InProperty))
345 Операция — static_assert(std::is_convertible_v<PropertyType*, const volatile FField*>, "TFieldPath can only be constructed with FField types");
```

<a id="sym-1255637"></a>

## TFieldPath::TFieldPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 356 · function

```
TFieldPath::TFieldPath(const TFieldPath<OtherPropertyType> & Other)
```

AST · строки 356–362

```
357 Инициализирует — : FFieldPath(Other)
361 Операция — static_assert(std::is_convertible_v<PropertyType*, const volatile FField*>, "TFieldPath can only be constructed with FField types");
```

<a id="sym-1255638"></a>

## TFieldPath::operator =

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 372 · function

```
void TFieldPath::operator =(OtherPropertyType * InProperty)
```

AST · строки 372–378

```
376 Записывает в ResolvedField значение (FField*)InProperty
377 Вызывает Generate(ResolvedField)
```

<a id="sym-1255639"></a>

## TFieldPath::operator =

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 388 · function

```
void TFieldPath::operator =(const TFieldPath<OtherPropertyType> & Other)
```

AST · строки 388–395

```
392 Вызывает Other.Get()
394 Вызывает FFieldPath::operator=(Other)
```

<a id="sym-1255640"></a>

## TFieldPath::Get

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 402 · function

```
UE_FORCEINLINE_HINT PropertyType * TFieldPath::Get(UStruct * InCurrentStruct=nullptr) const
```

AST · строки 402–405

```
404 Возвращает (PropertyType*)GetTyped(PropertyType::StaticClass(), InCurrentStruct)
```

<a id="sym-1255641"></a>

## TFieldPath::ResolveWithRenamedStructPackage

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 407 · function

```
PropertyType * TFieldPath::ResolveWithRenamedStructPackage(UStruct * InCurrentStruct)
```

AST · строки 407–412

```
409 Вызывает ClearCachedField()
410 Вызывает ResolveField(PropertyType::StaticClass(), InCurrentStruct, FFieldPath::UseStructAlways)
411 Возвращает static_cast<PropertyType*>(ResolvedField)
```

<a id="sym-1255642"></a>

## TFieldPath::operator *

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 417 · function

```
UE_FORCEINLINE_HINT PropertyType * TFieldPath::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает Get()
```

<a id="sym-1255643"></a>

## TFieldPath::operator ->

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 425 · function

```
UE_FORCEINLINE_HINT PropertyType * TFieldPath::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает Get()
```

<a id="sym-1255644"></a>

## TFieldPath::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 431 · function

```
bool TFieldPath::UEOpEquals(const TFieldPath<OtherPropertyType> & Other) const
```

Возвращает результат FFieldPath::UEOpEquals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает FFieldPath::UEOpEquals(Other)
```

<a id="sym-1255645"></a>

## TFieldPath::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 437 · function

```
bool TFieldPath::UEOpEquals(const T * Other) const
```

AST · строки 437–440

```
439 Возвращает Get() == Other
```

<a id="sym-1255646"></a>

## TFieldPath::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 442 · function

```
bool TFieldPath::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 442–445

```
444 Возвращает !Get()
```

<a id="sym-1255647"></a>

## MakePropertyPath

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 450 · function

```
UE_FORCEINLINE_HINT TFieldPath<PropertyType> MakePropertyPath(PropertyType * Ptr)
```

AST · строки 450–453

```
452 Возвращает TFieldPath<PropertyType>(Ptr)
```

<a id="sym-1255648"></a>

## TPropertyPathMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 469 · function

```
UE_FORCEINLINE_HINT bool TPropertyPathMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 469–472

```
471 Возвращает A == B
```

<a id="sym-1255649"></a>

## TPropertyPathMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/UObject/FieldPath.h, строка 474 · function

```
UE_FORCEINLINE_HINT uint32 TPropertyPathMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает GetTypeHash(Key)
```

<a id="sym-1255650"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 33 · prototype

```
FFieldPathProperty::FFieldPathProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1255651"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 35 · function

```
FFieldPathProperty::FFieldPathProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 35–35

```
35 Инициализирует — : FFieldPathProperty(InOwner, InName)
35 Пустое тело функции.
```

<a id="sym-1255652"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 42 · prototype

```
FFieldPathProperty::FFieldPathProperty(FFieldVariant InOwner,const UECodeGen_Private::FFieldPathPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243125)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1255653"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 45 · function

```
FFieldPathProperty::FFieldPathProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FFieldClass * InPropertyClass)
```

AST · строки 45–49

```
46 Инициализирует — : Super(InBaseParams) , PropertyClass(InPropertyClass)
48 Пустое тело функции.
```

<a id="sym-1255654"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 51 · function

```
FFieldPathProperty::FFieldPathProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,const UTF8CHAR * InPropertyClass)
```

AST · строки 51–55

```
52 Инициализирует — : Super(InBaseParams) , PropertyClassName(InPropertyClass)
54 Пустое тело функции.
```

<a id="sym-1255655"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 60 · prototype

```
FFieldPathProperty::FFieldPathProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243126)

<a id="sym-1255656"></a>

## FFieldPathProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 75 · prototype

```
void FFieldPathProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242610)

<a id="sym-1255657"></a>

## FFieldPathProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 79 · prototype

```
FString FFieldPathProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243134)

Комментарий исходника

```
UHT interface
```

<a id="sym-1255658"></a>

## FFieldPathProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 80 · prototype

```
FString FFieldPathProperty::GetCPPType(FString * ExtendedTypeText=nullptr,uint32 CPPExportFlags=0) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243135)

<a id="sym-1255659"></a>

## FFieldPathProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 84 · prototype

```
EConvertFromTypeResult FFieldPathProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243127)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1255660"></a>

## FFieldPathProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 85 · prototype

```
bool FFieldPathProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243128)

<a id="sym-1255661"></a>

## FFieldPathProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 86 · prototype

```
uint32 FFieldPathProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243129)

<a id="sym-1255662"></a>

## FFieldPathProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 87 · prototype

```
void FFieldPathProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243130)

<a id="sym-1255663"></a>

## FFieldPathProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 88 · prototype

```
void FFieldPathProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243131)

<a id="sym-1255664"></a>

## FFieldPathProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 89 · prototype

```
const TCHAR * FFieldPathProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243132)

<a id="sym-1255665"></a>

## FFieldPathProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 90 · prototype

```
void FFieldPathProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243133)

<a id="sym-1255666"></a>

## FFieldPathProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 91 · prototype

```
bool FFieldPathProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243632)

<a id="sym-1255667"></a>

## FFieldPathProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 92 · prototype

```
void FFieldPathProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243648)

<a id="sym-1255668"></a>

## FFieldPathProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 93 · prototype

```
bool FFieldPathProperty::SupportsNetSharedSerialization() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243136)

<a id="sym-1255669"></a>

## FFieldPathProperty::RedirectFieldPathName

Source/Runtime/CoreUObject/Public/UObject/FieldPathProperty.h, строка 96 · prototype

```
FString FFieldPathProperty::RedirectFieldPathName(const FString & InPathName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243137)

<a id="sym-1255670"></a>

## UGCObjectReferencer::UGCObjectReferencer

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 41 · prototype

```
UGCObjectReferencer::UGCObjectReferencer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239222)

<a id="sym-1255671"></a>

## UGCObjectReferencer::UGCObjectReferencer

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 42 · prototype

```
UGCObjectReferencer::UGCObjectReferencer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239223)

<a id="sym-1255672"></a>

## UGCObjectReferencer::~UGCObjectReferencer

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 43 · prototype

```
UGCObjectReferencer::~UGCObjectReferencer()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239224)

<a id="sym-1255673"></a>

## UGCObjectReferencer::AddObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 50 · prototype

```
void UGCObjectReferencer::AddObject(FGCObject * Object)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239228)

Комментарий исходника

```
Adds an object to the referencer list

@param Object The object to add to the list
```

<a id="sym-1255674"></a>

## UGCObjectReferencer::RemoveObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 57 · prototype

```
void UGCObjectReferencer::RemoveObject(FGCObject * Object)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239229)

Комментарий исходника

```
Removes an object from the referencer list

@param Object The object to remove from the list
```

<a id="sym-1255675"></a>

## UGCObjectReferencer::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 67 · prototype

```
bool UGCObjectReferencer::GetReferencerName(UObject * Object,FString & OutName,bool bOnlyIfAddingReferenced=false) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239230)

Комментарий исходника

```
Get the name of the first FGCObject that owns this object.

@param Object The object that we're looking for.
@param OutName the name of the FGCObject that reports this object.
@param bOnlyIfAddingReferenced Only try to find the name if we are currently inside AddReferencedObjects
@return true if the object was found.
```

<a id="sym-1255676"></a>

## UGCObjectReferencer::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 76 · prototype

```
void UGCObjectReferencer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239225)

Комментарий исходника

```
Forwards this call to all registered objects so they can reference
any UObjects they depend upon

@param InThis This UGCObjectReferencer object.
@param Collector The collector of referenced objects.
```

<a id="sym-1255677"></a>

## UGCObjectReferencer::AddInitialReferences

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 78 · prototype

```
void UGCObjectReferencer::AddInitialReferences(TArray<UObject ** > & Out)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239244)

<a id="sym-1255678"></a>

## UGCObjectReferencer::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 83 · prototype

```
void UGCObjectReferencer::FinishDestroy()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239231)

Комментарий исходника

```
Destroy function that gets called before the object is freed. This might
be as late as from the destructor.
```

<a id="sym-1255679"></a>

## UGCObjectReferencer::GetCurrentlySerializingObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 88 · function

```
FGCObject * UGCObjectReferencer::GetCurrentlySerializingObject() const
```

AST · строки 88–91

```
90 Возвращает CurrentlySerializingObject
```

<a id="sym-1255680"></a>

## UGCObjectReferencer::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 95 · prototype

```
UGCObjectReferencer::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FGCObjectAddedDelegate,FGCObject *)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Called when a new FGCObject is added to this referencer
```

<a id="sym-1255681"></a>

## UGCObjectReferencer::GetGCObjectAddedDelegate

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 105 · function

```
FGCObjectAddedDelegate & UGCObjectReferencer::GetGCObjectAddedDelegate()
```

Границы Ctags · строки 105–108

```
107 Возвращает OnGCObjectAdded
```

<a id="sym-1255682"></a>

## FGCObject::StaticInit

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 137 · prototype

```
void FGCObject::StaticInit()
```

Комментарий исходника

```
Initializes the global object referencer and adds it to the root set.
```

<a id="sym-1255683"></a>

## FGCObject::FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 143 · function

```
FGCObject::FGCObject()
```

Передаёт управление RegisterGCObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает RegisterGCObject()
```

<a id="sym-1255684"></a>

## FGCObject::FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 148 · function

```
FGCObject::FGCObject(const FGCObject & Other)
```

Передаёт управление RegisterGCObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает RegisterGCObject()
```

<a id="sym-1255685"></a>

## FGCObject::FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 153 · function

```
FGCObject::FGCObject(FGCObject && Other)
```

Передаёт управление RegisterGCObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает RegisterGCObject()
```

<a id="sym-1255686"></a>

## FGCObject::FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 173 · prototype

```
FGCObject::FGCObject(EFlags Flags)
```

[Разбор связанной реализации](symbols-1256.md#sym-1255696)

<a id="sym-1255687"></a>

## FGCObject::~FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 175 · function

```
FGCObject::~FGCObject()
```

Передаёт управление UnregisterGCObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UnregisterGCObject()
```

<a id="sym-1255688"></a>

## FGCObject::operator =

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 180 · function

```
FGCObject & FGCObject::operator =(const FGCObject &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 180–180

```
180 Возвращает *this
```

<a id="sym-1255689"></a>

## FGCObject::operator =

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 181 · function

```
FGCObject & FGCObject::operator =(FGCObject &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 181–181

```
181 Возвращает *this
```

<a id="sym-1255690"></a>

## FGCObject::RegisterGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 184 · prototype

```
void FGCObject::RegisterGCObject()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239246)

Комментарий исходника

```
Register with GC, only needed if constructed with EFlags::RegisterLater or after unregistering
```

<a id="sym-1255691"></a>

## FGCObject::UnregisterGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 187 · prototype

```
void FGCObject::UnregisterGCObject()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239247)

Комментарий исходника

```
Unregister ahead of destruction. Safe to call multiple times.
```

<a id="sym-1255692"></a>

## FGCObject::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 195 · prototype

```
void FGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255693"></a>

## FGCObject::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 198 · prototype

```
FString FGCObject::GetReferencerName() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255694"></a>

## FGCObject::GetReferencerPropertyName

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 201 · function

```
bool FGCObject::GetReferencerPropertyName(UObject * Object,FString & OutPropertyName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–204

```
203 Возвращает false
```

<a id="sym-1255695"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 214 · prototype

```
ENUM_CLASS_FLAGS(FGCObject::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1255696"></a>

## FGCObject::FGCObject

Source/Runtime/CoreUObject/Public/UObject/GCObject.h, строка 216 · function

```
FGCObject::FGCObject(EFlags Flags)
```

AST · строки 216–223

```
217 Инициализирует — : bCanMakeInitialReferences(EnumHasAllFlags(Flags, EFlags::AddStableNativeReferencesOnly))
219 Если (!EnumHasAnyFlags(Flags, EFlags::RegisterLater))
221   Вызывает RegisterGCObject()
```

<a id="sym-1255697"></a>

## FGCObjectInfo::FGCObjectInfo

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 31 · prototype

```
FGCObjectInfo::FGCObjectInfo()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255698"></a>

## FGCObjectInfo::FGCObjectInfo

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 32 · function

```
FGCObjectInfo::FGCObjectInfo(const UObject * Obj)
```

AST · строки 32–41

```
33 Инициализирует — : Name(Obj->GetFName()) , Flags(Obj->GetFlags()) , InternalFlags(Obj->GetInternalFlags()) , ClusterRootIndex(GUObjectArray.ObjectToObjectItem(Obj)->GetOwnerIndex()) , bDisregardForGC(GUObjectArray.IsDisregardForGC(Obj)) , RefCount(GUObjectArray.ObjectToObjectItem(Obj)->GetRefCount())
39 Пустое тело функции.
```

<a id="sym-1255699"></a>

## FGCObjectInfo::TryResolveObject

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 68 · prototype

```
UObject * FGCObjectInfo::TryResolveObject()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243149)

Комментарий исходника

```
Tries to find an existing object matching the stored Path.
@returns Pointer to an object this info struct represents if the object is still alive, nullptr otherwise
```

<a id="sym-1255700"></a>

## FGCObjectInfo::GetName

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 70 · function

```
FName FGCObjectInfo::GetName() const
```

AST · строки 70–73

```
72 Возвращает Name
```

<a id="sym-1255701"></a>

## FGCObjectInfo::GetClass

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 75 · function

```
FGCObjectInfo * FGCObjectInfo::GetClass() const
```

AST · строки 75–78

```
77 Возвращает Class
```

<a id="sym-1255702"></a>

## FGCObjectInfo::GetOuter

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 80 · function

```
FGCObjectInfo * FGCObjectInfo::GetOuter() const
```

AST · строки 80–83

```
82 Возвращает Outer
```

<a id="sym-1255703"></a>

## FGCObjectInfo::IsIn

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 85 · function

```
bool FGCObjectInfo::IsIn(const FGCObjectInfo * MaybeOuter) const
```

AST · строки 85–95

```
87 Цикл — for (const FGCObjectInfo* Obj = this; Obj; Obj = Obj->Outer)
89   Если (Obj == MaybeOuter)
91     Возвращает true
94 Возвращает false
```

<a id="sym-1255704"></a>

## FGCObjectInfo::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 97 · function

```
bool FGCObjectInfo::HasAnyFlags(EObjectFlags InFlags) const
```

AST · строки 97–100

```
99 Возвращает !!(Flags & InFlags)
```

<a id="sym-1255705"></a>

## FGCObjectInfo::HasAnyInternalFlags

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 102 · function

```
bool FGCObjectInfo::HasAnyInternalFlags(EInternalObjectFlags InFlags) const
```

AST · строки 102–105

```
104 Возвращает !!(InternalFlags & InFlags)
```

<a id="sym-1255706"></a>

## FGCObjectInfo::IsRooted

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 107 · function

```
bool FGCObjectInfo::IsRooted() const
```

Возвращает результат HasAnyInternalFlags с аргументами EInternalObjectFlags::RootSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает HasAnyInternalFlags(EInternalObjectFlags::RootSet)
```

<a id="sym-1255707"></a>

## FGCObjectInfo::IsNative

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 112 · function

```
bool FGCObjectInfo::IsNative() const
```

Возвращает результат HasAnyInternalFlags с аргументами EInternalObjectFlags::Native. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает HasAnyInternalFlags(EInternalObjectFlags::Native)
```

<a id="sym-1255708"></a>

## FGCObjectInfo::IsGarbage

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 117 · function

```
bool FGCObjectInfo::IsGarbage() const
```

Возвращает результат HasAnyInternalFlags с аргументами EInternalObjectFlags::Garbage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает HasAnyInternalFlags(EInternalObjectFlags::Garbage)
```

<a id="sym-1255709"></a>

## FGCObjectInfo::GetOwnerIndex

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 122 · function

```
int32 FGCObjectInfo::GetOwnerIndex() const
```

AST · строки 122–125

```
124 Возвращает ClusterRootIndex
```

<a id="sym-1255710"></a>

## FGCObjectInfo::GetClassName

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 127 · function

```
FString FGCObjectInfo::GetClassName() const
```

AST · строки 127–131

```
129 Вызывает check(Class)
130 Возвращает Class->Name.ToString()
```

<a id="sym-1255711"></a>

## FGCObjectInfo::GetRefCount

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 133 · function

```
int32 FGCObjectInfo::GetRefCount() const
```

AST · строки 133–136

```
135 Возвращает RefCount
```

<a id="sym-1255712"></a>

## FGCObjectInfo::IsValid

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 138 · function

```
bool FGCObjectInfo::IsValid() const
```

AST · строки 138–141

```
140 Возвращает !HasAnyInternalFlags(EInternalObjectFlags::Garbage)
```

<a id="sym-1255713"></a>

## FGCObjectInfo::IsDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 143 · function

```
bool FGCObjectInfo::IsDisregardForGC() const
```

AST · строки 143–146

```
145 Возвращает bDisregardForGC
```

<a id="sym-1255714"></a>

## FGCObjectInfo::GetPathName

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 148 · prototype

```
void FGCObjectInfo::GetPathName(FStringBuilderBase & ResultString) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243150)

<a id="sym-1255715"></a>

## FGCObjectInfo::GetPathName

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 149 · prototype

```
FString FGCObjectInfo::GetPathName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243151)

<a id="sym-1255716"></a>

## FGCObjectInfo::GetFullName

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 150 · prototype

```
FString FGCObjectInfo::GetFullName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243152)

<a id="sym-1255717"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 152 · function

```
uint32 GetTypeHash(const FGCObjectInfo & Info)
```

AST · строки 152–155

```
154 Возвращает HashCombine(GetTypeHash(Info.Outer), GetTypeHash(Info.Name))
```

<a id="sym-1255718"></a>

## FGCObjectInfo::FindOrAddInfoHelper

Source/Runtime/CoreUObject/Public/UObject/GCObjectInfo.h, строка 158 · prototype

```
FGCObjectInfo * FGCObjectInfo::FindOrAddInfoHelper(const UObject * InObject,TMap<const UObject *,FGCObjectInfo * > & InOutObjectToInfoMap)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243153)

Комментарий исходника

```
Helper function for adding info about an UObject into UObject to FGCObjectInfo map
```

<a id="sym-1255719"></a>

## TGCObjectScopeGuard::TGCObjectScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 17 · function

```
TGCObjectScopeGuard::TGCObjectScopeGuard(ObjectType * InObject)
```

AST · строки 17–20

```
18 Инициализирует — : Object(InObject)
19 Пустое тело функции.
```

<a id="sym-1255720"></a>

## TGCObjectScopeGuard::~TGCObjectScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 22 · prototype

```
TGCObjectScopeGuard::~TGCObjectScopeGuard()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255721"></a>

## TGCObjectScopeGuard::TGCObjectScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 25 · prototype

```
TGCObjectScopeGuard::TGCObjectScopeGuard(const TGCObjectScopeGuard &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1255722"></a>

## TGCObjectScopeGuard::operator =

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 26 · prototype

```
TGCObjectScopeGuard & TGCObjectScopeGuard::operator =(const TGCObjectScopeGuard &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1255723"></a>

## TGCObjectScopeGuard::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 29 · function

```
void TGCObjectScopeGuard::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-1255724"></a>

## TGCObjectScopeGuard::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 34 · function

```
FString TGCObjectScopeGuard::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TGCObjectScopeGuard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("TGCObjectScopeGuard")
```

<a id="sym-1255725"></a>

## TGCObjectScopeGuard::Get

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 39 · function

```
UE_FORCEINLINE_HINT ObjectType * TGCObjectScopeGuard::Get() const
```

AST · строки 39–42

```
41 Возвращает Object
```

<a id="sym-1255726"></a>

## TGCObjectsScopeGuard::TGCObjectsScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 59 · function

```
TGCObjectsScopeGuard::TGCObjectsScopeGuard(const TArray<ObjectType * > & InObjects)
```

AST · строки 59–62

```
60 Инициализирует — : Objects(InObjects)
61 Пустое тело функции.
```

<a id="sym-1255727"></a>

## TGCObjectsScopeGuard::~TGCObjectsScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 64 · prototype

```
TGCObjectsScopeGuard::~TGCObjectsScopeGuard()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255728"></a>

## TGCObjectsScopeGuard::TGCObjectsScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 67 · prototype

```
TGCObjectsScopeGuard::TGCObjectsScopeGuard(const TGCObjectsScopeGuard &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1255729"></a>

## TGCObjectsScopeGuard::operator =

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 68 · prototype

```
TGCObjectsScopeGuard & TGCObjectsScopeGuard::operator =(const TGCObjectsScopeGuard &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1255730"></a>

## TGCObjectsScopeGuard::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 71 · function

```
void TGCObjectsScopeGuard::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Objects. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Collector.AddReferencedObjects(Objects)
```

<a id="sym-1255731"></a>

## TGCObjectsScopeGuard::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 76 · function

```
FString TGCObjectsScopeGuard::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TGCObjectsScopeGuard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает TEXT("TGCObjectsScopeGuard")
```

<a id="sym-1255732"></a>

## TGCObjectsScopeGuard::Get

Source/Runtime/CoreUObject/Public/UObject/GCObjectScopeGuard.h, строка 81 · function

```
UE_FORCEINLINE_HINT const TArray<ObjectType * > & TGCObjectsScopeGuard::Get() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Objects
```

<a id="sym-1255733"></a>

## FGCVerseCellInfo::FGCVerseCellInfo

Source/Runtime/CoreUObject/Public/UObject/GCVerseCellInfo.h, строка 25 · prototype

```
FGCVerseCellInfo::FGCVerseCellInfo()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255734"></a>

## FGCVerseCellInfo::FGCVerseCellInfo

Source/Runtime/CoreUObject/Public/UObject/GCVerseCellInfo.h, строка 26 · function

```
FGCVerseCellInfo::FGCVerseCellInfo(const Verse::VCell * Cell)
```

AST · строки 26–29

```
27 Инициализирует — : DebugName(Cell->DebugName())
28 Пустое тело функции.
```

<a id="sym-1255735"></a>

## FGCVerseCellInfo::GetDebugName

Source/Runtime/CoreUObject/Public/UObject/GCVerseCellInfo.h, строка 38 · function

```
FName FGCVerseCellInfo::GetDebugName() const
```

AST · строки 38–41

```
40 Возвращает DebugName
```

<a id="sym-1255736"></a>

## FGCVerseCellInfo::FindOrAddInfoHelper

Source/Runtime/CoreUObject/Public/UObject/GCVerseCellInfo.h, строка 44 · prototype

```
FGCVerseCellInfo * FGCVerseCellInfo::FindOrAddInfoHelper(const Verse::VCell * InCell,TMap<const Verse::VCell *,FGCVerseCellInfo * > & InOutVerseCellToInfoMap)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243170)

Комментарий исходника

```
Helper function for adding info about an VCell into VCell to FGCVerseCellInfo map
```

<a id="sym-1255737"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 37 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGarbage,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1255738"></a>

## UE::GC::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 56 · prototype

```
UE::GC::ENUM_CLASS_FLAGS(EAROFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1255739"></a>

## UE::GC::RegisterSlowImplementation

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 59 · prototype

```
void UE::GC::RegisterSlowImplementation(void (* AddReferencedObjects)(UObject *,FReferenceCollector &),EAROFlags Flags=EAROFlags::None)
```

Комментарий исходника

```
Reference collection batches up slow AddReferencedObjects calls
```

<a id="sym-1255740"></a>

## UE::GC::FSchemaOwner::FSchemaOwner

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 67 · prototype

```
UE::GC::FSchemaOwner::FSchemaOwner()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255741"></a>

## UE::GC::FSchemaOwner::FSchemaOwner

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 68 · prototype

```
UE::GC::FSchemaOwner::FSchemaOwner(const FSchemaOwner &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1255742"></a>

## UE::GC::FSchemaOwner::FSchemaOwner

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 69 · function

```
UE::GC::FSchemaOwner::FSchemaOwner(FSchemaOwner && In)
```

AST · строки 69–69

```
69 Инициализирует — : SchemaView(In.SchemaView)
69 Записывает в In.SchemaView значение 0
```

<a id="sym-1255743"></a>

## UE::GC::FSchemaOwner::FSchemaOwner

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 70 · prototype

```
UE::GC::FSchemaOwner::FSchemaOwner(FSchemaView In)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243719)

<a id="sym-1255744"></a>

## UE::GC::FSchemaOwner::~FSchemaOwner

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 71 · function

```
UE::GC::FSchemaOwner::~FSchemaOwner()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает Reset()
```

<a id="sym-1255745"></a>

## UE::GC::FSchemaOwner::operator =

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 72 · prototype

```
FSchemaOwner & UE::GC::FSchemaOwner::operator =(const FSchemaOwner &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1255746"></a>

## UE::GC::FSchemaOwner::operator =

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 73 · function

```
FSchemaOwner & UE::GC::FSchemaOwner::operator =(FSchemaOwner && In)
```

Границы Ctags · строки 73–78

```
75 Вызывает Reset()
76 Вызывает Swap(In.SchemaView, SchemaView)
77 Возвращает *this
```

<a id="sym-1255747"></a>

## UE::GC::FSchemaOwner::Set

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 80 · prototype

```
void UE::GC::FSchemaOwner::Set(FSchemaView In)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243720)

<a id="sym-1255748"></a>

## UE::GC::FSchemaOwner::Get

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 81 · function

```
const FSchemaView & UE::GC::FSchemaOwner::Get() const
```

Границы Ctags · строки 81–81

```
81 Возвращает reinterpret_cast<const FSchemaView&>(SchemaView)
```

<a id="sym-1255749"></a>

## UE::GC::FSchemaOwner::Reset

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 82 · prototype

```
void UE::GC::FSchemaOwner::Reset()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243721)

<a id="sym-1255750"></a>

## UE::GC::IsFrankenGCEnabled

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 91 · prototype

```
bool UE::GC::IsFrankenGCEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243539)

Комментарий исходника

```
Returns true if the "FrankenGC" is enabled.
```

<a id="sym-1255751"></a>

## UE::GC::EnableFrankenGCMode

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 98 · prototype

```
AUTORTFM_DISABLE void UE::GC::EnableFrankenGCMode(bool bEnable)
```

Комментарий исходника

```
Enable/Disable merger of UE and Verse GC

@parm bEnable If true, enable franken GC
```

<a id="sym-1255752"></a>

## UE::GC::ShouldFrankenGCRun

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 103 · prototype

```
AUTORTFM_DISABLE bool UE::GC::ShouldFrankenGCRun()
```

Комментарий исходника

```
Test to see if franken GC needs to run
```

<a id="sym-1255753"></a>

## UE::GC::MarkNativeStructAsReachable

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 111 · prototype

```
void UE::GC::MarkNativeStructAsReachable(::Verse::VNativeStruct * NativeStruct)
```

Комментарий исходника

```
Report a Verse native struct that needs to be examined further
```

<a id="sym-1255754"></a>

## FGCScopeGuard::FGCScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 120 · prototype

```
FGCScopeGuard::FGCScopeGuard()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243183)

<a id="sym-1255755"></a>

## FGCScopeGuard::~FGCScopeGuard

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 121 · prototype

```
FGCScopeGuard::~FGCScopeGuard()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243184)

<a id="sym-1255756"></a>

## FGCScopeTryGuard::FGCScopeTryGuard

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 127 · prototype

```
FGCScopeTryGuard::FGCScopeTryGuard()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243185)

<a id="sym-1255757"></a>

## FGCScopeTryGuard::~FGCScopeTryGuard

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 128 · prototype

```
FGCScopeTryGuard::~FGCScopeTryGuard()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243186)

<a id="sym-1255758"></a>

## FGCScopeTryGuard::LockSucceeded

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 130 · function

```
bool FGCScopeTryGuard::LockSucceeded() const
```

AST · строки 130–130

```
130 Возвращает bLockSuccessful
```

<a id="sym-1255759"></a>

## FGarbageReferenceInfo::FGarbageReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 156 · function

```
FGarbageReferenceInfo::FGarbageReferenceInfo(const UObject * InReferencingObject,UObject * InGarbageObject,FName InPropertyName)
```

AST · строки 156–162

```
157 Инициализирует — : GarbageObject(InGarbageObject) , bReferencerUObject(true) , PropertyName(InPropertyName)
161 Записывает в Referencer.Object значение InReferencingObject
```

<a id="sym-1255760"></a>

## FGarbageReferenceInfo::FGarbageReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 163 · function

```
FGarbageReferenceInfo::FGarbageReferenceInfo(FGCObject * InReferencingObject,UObject * InGarbageObject)
```

AST · строки 163–168

```
164 Инициализирует — : GarbageObject(InGarbageObject) , bReferencerUObject(false)
167 Записывает в Referencer.GCObject значение InReferencingObject
```

<a id="sym-1255761"></a>

## FGarbageReferenceInfo::GetReferencingObjectInfo

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 171 · prototype

```
FString FGarbageReferenceInfo::GetReferencingObjectInfo() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243609)

Комментарий исходника

```
Returns a formatted string with referencing object info
```

<a id="sym-1255762"></a>

## FGCDirectReference::FGCDirectReference

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 176 · function

```
FGCDirectReference::FGCDirectReference(FReferenceToken InReference,FName Name=NAME_None)
```

AST · строки 176–176

```
176 Инициализирует — : ReferencerName(Name), Reference(InReference)
176 Пустое тело функции.
```

<a id="sym-1255763"></a>

## FGCDirectReference::FGCDirectReference

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 177 · function

```
FGCDirectReference::FGCDirectReference(const UObject * Obj,FName Name=NAME_None)
```

AST · строки 177–177

```
177 Инициализирует — : ReferencerName(Name), Reference(Obj)
177 Пустое тело функции.
```

<a id="sym-1255764"></a>

## FGCDirectReference::FGCDirectReference

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 178 · function

```
FGCDirectReference::FGCDirectReference(const Verse::VCell * Cell,FName Name=NAME_None)
```

AST · строки 178–178

```
178 Инициализирует — : ReferencerName(Name), Reference(Cell)
178 Пустое тело функции.
```

<a id="sym-1255765"></a>

## GetLastGCTime

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 192 · prototype

```
double GetLastGCTime()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243610)

Комментарий исходника

```
Gets the last time that the GC was run.

@return	Returns the FPlatformTime::Seconds() for the last garbage collection, 0 if GC has never run.
```

<a id="sym-1255766"></a>

## GetLastGCDuration

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 199 · prototype

```
double GetLastGCDuration()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243611)

Комментарий исходника

```
Gets the duration of the last GC run.

@return	Returns the last GC duration, -1 if GC has never run.
```

<a id="sym-1255767"></a>

## IsGarbageCollecting

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 204 · function

```
UE_FORCEINLINE_HINT bool IsGarbageCollecting()
```

AST · строки 204–207

```
206 Возвращает GIsGarbageCollecting
```

<a id="sym-1255768"></a>

## IsGarbageCollectingAndLockingUObjectHashTables

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 212 · prototype

```
bool IsGarbageCollectingAndLockingUObjectHashTables()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243577)

Комментарий исходника

```
Whether garbage collection is locking the global uobject hash tables
```

<a id="sym-1255769"></a>

## UE::GC::Private::SetSkipDestroy

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 216 · prototype

```
void UE::GC::Private::SetSkipDestroy(bool bSkip)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243214)

<a id="sym-1255770"></a>

## UE::GC::Private::RemoveFromRootForUnload

Source/Runtime/CoreUObject/Public/UObject/GarbageCollection.h, строка 217 · prototype

```
void UE::GC::Private::RemoveFromRootForUnload(TSet<const UObject * > ObjectsToRemove)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243215)

<a id="sym-1255771"></a>

## FGCSnapshot::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 38 · prototype

```
int64 FGCSnapshot::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243682)

Комментарий исходника

```
Returns the number of bytes allocated by a single snapshot
```

<a id="sym-1255772"></a>

## FGCHistory::~FGCHistory

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 53 · prototype

```
FGCHistory::~FGCHistory()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243672)

<a id="sym-1255773"></a>

## FGCHistory::Cleanup

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 55 · prototype

```
void FGCHistory::Cleanup(FGCSnapshot & InShapshot)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243674)

<a id="sym-1255774"></a>

## FGCHistory::MergeArrayStructHistory

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 56 · prototype

```
void FGCHistory::MergeArrayStructHistory(TMap<FReferenceToken,TArray<FGCDirectReference> * > & History,FGCSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243677)

<a id="sym-1255775"></a>

## FGCHistory::GetInfoReferenceToken

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 57 · prototype

```
FReferenceToken FGCHistory::GetInfoReferenceToken(FReferenceToken InToken,FGCSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243678)

<a id="sym-1255776"></a>

## FGCHistory::Get

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 62 · prototype

```
FGCHistory & FGCHistory::Get()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243673)

Комментарий исходника

```
Gets the FGCHistory singleton.
```

<a id="sym-1255777"></a>

## FGCHistory::Update

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 65 · prototype

```
void FGCHistory::Update(TConstArrayView<TUniquePtr<UE::GC::FWorkerContext>> Contexts)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243679)

Комментарий исходника

```
Copies information generated by Garbage Collector into the next snapshot struct.
```

<a id="sym-1255778"></a>

## FGCHistory::Cleanup

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 68 · prototype

```
void FGCHistory::Cleanup()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243675)

Комментарий исходника

```
Frees memory allocated by GC history.
```

<a id="sym-1255779"></a>

## FGCHistory::SetHistorySize

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 74 · prototype

```
void FGCHistory::SetHistorySize(int32 HistorySize)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243676)

Комментарий исходника

```
Sets how many GC runs the history can record. 
@param HistorySize The number of GC runs the history can record. If 0 GC history will be disabled.
```

<a id="sym-1255780"></a>

## FGCHistory::GetHistorySize

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 76 · function

```
UE_FORCEINLINE_HINT int32 FGCHistory::GetHistorySize() const
```

Возвращает результат Snapshots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Snapshots.Num()
```

<a id="sym-1255781"></a>

## FGCHistory::IsActive

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 81 · function

```
UE_FORCEINLINE_HINT bool FGCHistory::IsActive() const
```

AST · строки 81–84

```
83 Возвращает GetHistorySize() > 0
```

<a id="sym-1255782"></a>

## FGCHistory::GetSnapshot

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 91 · prototype

```
FGCSnapshot * FGCHistory::GetSnapshot(int32 HistoryLevel)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243680)

Комментарий исходника

```
Gets a snapshot of a previous GC run.
@param HistoryLevel Index of a previous run: 0 - the last one, 1 - the one before and up to (GetHistorySize() - 1). Negative values are also accepted.
@returns Pointer to a prevous GC run snapshot or null if there's not been that many recorded GC runs yet
```

<a id="sym-1255783"></a>

## FGCHistory::GetLastSnapshot

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 96 · function

```
FGCSnapshot * FGCHistory::GetLastSnapshot()
```

Возвращает результат GetSnapshot с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает GetSnapshot(0)
```

<a id="sym-1255784"></a>

## FGCHistory::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 102 · prototype

```
int64 FGCHistory::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243681)

Комментарий исходника

```
Returns the number of bytes allocated by GC history
```

<a id="sym-1255785"></a>

## FGCHistory::GetBarrierObject

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionHistory.h, строка 105 · function

```
UE_FORCEINLINE_HINT UObject * FGCHistory::GetBarrierObject() const
```

AST · строки 105–108

```
107 Возвращает GCBarrier
```

<a id="sym-1255786"></a>

## UE::GC::ToName

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 49 · prototype

```
FName UE::GC::ToName(EMemberType Type)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243705)

<a id="sym-1255787"></a>

## UE::GC::FPropertyStack::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 64 · prototype

```
UE::GC::FPropertyStack::UE_NONCOPYABLE(FPropertyStack)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255788"></a>

## UE::GC::FPropertyStack::FPropertyStack

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 65 · prototype

```
UE::GC::FPropertyStack::FPropertyStack()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255789"></a>

## UE::GC::FPropertyStack::~FPropertyStack

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 66 · function

```
UE::GC::FPropertyStack::~FPropertyStack()
```

AST · строки 66–66

```
66 Вызывает check(Props.IsEmpty())
```

<a id="sym-1255790"></a>

## UE::GC::FPropertyStack::GetPropertyPath

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 69 · prototype

```
FString UE::GC::FPropertyStack::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243743)

Комментарий исходника

```
Get string representing property stack, e.g. "Member.StructMember.InnerStructMember"
```

<a id="sym-1255791"></a>

## UE::GC::FPropertyStack::ConvertPathToProperties

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 78 · prototype

```
bool UE::GC::FPropertyStack::ConvertPathToProperties(UClass * ObjectClass,FName InPropertyPath,TArray<FProperty * > & OutProperties)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243744)

Комментарий исходника

```
Converts a property path constructed with GetPropertyPath() to an array of properties (from the outermost to the innermost) *
@param ObjectClass Class that defines the outermost property
@param InPropertyPath Property path
@param OutProperties resulting array
@returns true if the conversion was successful, false otherwise
```

<a id="sym-1255792"></a>

## UE::GC::FPropertyStack::ConvertPathToProperties

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 79 · prototype

```
bool UE::GC::FPropertyStack::ConvertPathToProperties(UClass * ObjectClass,FStringView InPropertyPath,TArray<FProperty * > & OutProperties)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243745)

<a id="sym-1255793"></a>

## UE::GC::FPropertyStackScope::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 89 · prototype

```
UE::GC::FPropertyStackScope::UE_NONCOPYABLE(FPropertyStackScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1255794"></a>

## UE::GC::FPropertyStackScope::FPropertyStackScope

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 90 · function

```
UE::GC::FPropertyStackScope::FPropertyStackScope(FPropertyStack & InStack,FProperty * Property)
```

AST · строки 90–95

```
91 Инициализирует — : Stack(InStack)
93 Вызывает check(Property)
94 Вызывает Stack.Props.Push(Property)
```

<a id="sym-1255795"></a>

## UE::GC::FPropertyStackScope::~FPropertyStackScope

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 97 · function

```
UE::GC::FPropertyStackScope::~FPropertyStackScope()
```

Передаёт управление Stack.Props.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Stack.Props.Pop()
```

<a id="sym-1255796"></a>

## UE::GC::FSchemaView::FSchemaView

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 120 · function

```
UE::GC::FSchemaView::FSchemaView()
```

AST · строки 120–120

```
120 Инициализирует — : Handle(0)
120 Пустое тело функции.
```

<a id="sym-1255797"></a>

## UE::GC::FSchemaView::FSchemaView

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 121 · function

```
UE::GC::FSchemaView::FSchemaView(ENoInit)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1255798"></a>

## UE::GC::FSchemaView::FSchemaView

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 122 · function

```
UE::GC::FSchemaView::FSchemaView(FSchemaView View,EOrigin Origin)
```

AST · строки 122–122

```
122 Инициализирует — : FSchemaView(View.GetWords(), Origin)
122 Пустое тело функции.
```

<a id="sym-1255799"></a>

## UE::GC::FSchemaView::FSchemaView

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 123 · function

```
UE::GC::FSchemaView::FSchemaView(const FMemberWord * Data,EOrigin Origin=EOrigin::Other)
```

AST · строки 123–127

```
124 Инициализирует — : Handle(reinterpret_cast<uint64>(Data) | static_cast<uint64>(Origin))
126 Операция — static_assert(sizeof(Handle) >= sizeof(Data));
```

<a id="sym-1255800"></a>

## UE::GC::FSchemaView::GetWords

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 130 · function

```
const FMemberWord * UE::GC::FSchemaView::GetWords() const
```

AST · строки 130–130

```
130 Возвращает reinterpret_cast<FMemberWord*>(Handle & ~OriginBit)
```

<a id="sym-1255801"></a>

## UE::GC::FSchemaView::GetOrigin

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 131 · function

```
EOrigin UE::GC::FSchemaView::GetOrigin() const
```

AST · строки 131–131

```
131 Возвращает static_cast<EOrigin>(Handle & OriginBit)
```

<a id="sym-1255802"></a>

## UE::GC::FSchemaView::IsEmpty

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 132 · function

```
bool UE::GC::FSchemaView::IsEmpty() const
```

AST · строки 132–132

```
132 Возвращает GetWords() == nullptr
```

<a id="sym-1255803"></a>

## UE::GC::FSchemaView::SetOrigin

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 133 · function

```
void UE::GC::FSchemaView::SetOrigin(EOrigin Origin)
```

AST · строки 133–133

```
133 Записывает в Handle значение (Handle & ~OriginBit) | static_cast<uint64>(Origin)
```

<a id="sym-1255804"></a>

## UE::GC::FSchemaView::GetStructStride

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 136 · function

```
uint32 UE::GC::FSchemaView::GetStructStride() const
```

AST · строки 136–136

```
136 Возвращает reinterpret_cast<const FSchemaHeader*>(GetWords())[-1].StructStride
```

<a id="sym-1255805"></a>

## UE::GC::FSchemaView::GetHeader

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 137 · prototype

```
FSchemaHeader & UE::GC::FSchemaView::GetHeader()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243709)

<a id="sym-1255806"></a>

## UE::GC::FSchemaView::TryGetHeader

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 138 · prototype

```
FSchemaHeader * UE::GC::FSchemaView::TryGetHeader()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243710)

<a id="sym-1255807"></a>

## UE::GC::FMemberId::FMemberId

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 159 · function

```
UE_FORCEINLINE_HINT UE::GC::FMemberId::FMemberId(EMemberlessId Memberless)
```

Границы Ctags · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1255808"></a>

## UE::GC::FMemberId::FMemberId

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 160 · function

```
UE_FORCEINLINE_HINT UE::GC::FMemberId::FMemberId(uint32 Idx)
```

Границы Ctags · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1255809"></a>

## UE::GC::FMemberId::IsMemberless

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 162 · function

```
bool UE::GC::FMemberId::IsMemberless() const
```

Результат определяет оператор != для левого операнда MemberlessId и правого операнда 0.

AST · строки 162–162

```
162 Возвращает MemberlessId != 0
```

<a id="sym-1255810"></a>

## UE::GC::FMemberId::GetIndex

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 163 · function

```
uint32 UE::GC::FMemberId::GetIndex() const
```

AST · строки 163–163

```
163 Вызывает check(!IsMemberless())
163 Возвращает Index
```

<a id="sym-1255811"></a>

## UE::GC::FMemberId::AsPrintableIndex

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 164 · function

```
int32 UE::GC::FMemberId::AsPrintableIndex() const
```

AST · строки 164–164

```
164 Возвращает IsMemberless() ? -int32(MemberlessId) : Index
```

<a id="sym-1255812"></a>

## UE::GC::FMemberId::AsMemberless

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 165 · function

```
EMemberlessId UE::GC::FMemberId::AsMemberless() const
```

AST · строки 165–165

```
165 Вызывает check(IsMemberless())
165 Возвращает (EMemberlessId)MemberlessId
```

<a id="sym-1255813"></a>

## UE::GC::operator ==

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 167 · function

```
bool UE::GC::operator ==(FMemberId A,FMemberId B)
```

AST · строки 167–167

```
167 Возвращает reinterpret_cast<uint32&>(A) == reinterpret_cast<uint32&>(B)
```

<a id="sym-1255814"></a>

## UE::GC::operator !=

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 168 · function

```
bool UE::GC::operator !=(FMemberId A,FMemberId B)
```

AST · строки 168–168

```
168 Возвращает reinterpret_cast<uint32&>(A) != reinterpret_cast<uint32&>(B)
```

<a id="sym-1255815"></a>

## UE::GC::FMemberId::StaticAssert

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 177 · prototype

```
void UE::GC::FMemberId::StaticAssert()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243723)

<a id="sym-1255816"></a>

## UE::GC::GetMemberDebugInfo

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 186 · prototype

```
FMemberInfo UE::GC::GetMemberDebugInfo(FSchemaView Schema,FMemberId Id)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243724)

<a id="sym-1255817"></a>

## UE::GC::CountSchemas

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 189 · prototype

```
uint32 UE::GC::CountSchemas(uint32 & OutNumWords)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243764)

<a id="sym-1255818"></a>

## UE::GC::ToWord

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 222 · function

```
FMemberWord UE::GC::ToWord(FSchemaView In)
```

AST · строки 222–227

```
224 Объявляет — FMemberWord Out;
225 Записывает в Out.InnerSchema значение In
226 Возвращает Out
```

<a id="sym-1255819"></a>

## UE::GC::ToWord

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 229 · function

```
FMemberWord UE::GC::ToWord(StructAROFn In)
```

AST · строки 229–234

```
231 Объявляет — FMemberWord Out;
232 Записывает в Out.StructARO значение In
233 Возвращает Out
```

<a id="sym-1255820"></a>

## UE::GC::ToName

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 246 · function

```
FName UE::GC::ToName(const char * Name)
```

Возвращает результат FName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает FName(Name)
```

<a id="sym-1255821"></a>

## UE::GC::ToName

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 247 · function

```
FName UE::GC::ToName(FPropertyStack & Stack)
```

AST · строки 247–247

```
247 Возвращает FName(Stack.GetPropertyPath())
```

<a id="sym-1255822"></a>

## UE::GC::DeclareMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 251 · function

```
FMemberDeclaration UE::GC::DeclareMember(NameType && Name,uint32 Offset,EMemberType Type)
```

AST · строки 251–255

```
253 Объявляет — FName DebugName = UE_GC_DEBUGNAMES ? ToName(Forward<NameType>(Name)) : ToName(Type);
254 Возвращает { DebugName, Offset, Type }
```

<a id="sym-1255823"></a>

## UE::GC::DeclareMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 258 · function

```
FMemberDeclaration UE::GC::DeclareMember(NameType && Name,uint32 Offset,EMemberType Type,ExtraWordType Extra)
```

AST · строки 258–262

```
260 Объявляет — FName DebugName = UE_GC_DEBUGNAMES ? ToName(Forward<NameType>(Name)) : ToName(Type);
261 Возвращает { DebugName, Offset, Type, ToWord(Extra) }
```

<a id="sym-1255824"></a>

## UE::GC::FSchemaBuilder::FSchemaBuilder

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 267 · prototype

```
UE::GC::FSchemaBuilder::FSchemaBuilder(uint32 InStride,std::initializer_list<FMemberDeclaration> InMembers={})
```

[Разбор связанной реализации](symbols-1244.md#sym-1243725)

<a id="sym-1255825"></a>

## UE::GC::FSchemaBuilder::~FSchemaBuilder

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 268 · prototype

```
UE::GC::FSchemaBuilder::~FSchemaBuilder()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243726)

<a id="sym-1255826"></a>

## UE::GC::FSchemaBuilder::Add

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 270 · prototype

```
void UE::GC::FSchemaBuilder::Add(FMemberDeclaration Member)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243727)

<a id="sym-1255827"></a>

## UE::GC::FSchemaBuilder::Append

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 273 · prototype

```
void UE::GC::FSchemaBuilder::Append(FSchemaView SuperSchema,int32 OffsetForProperties=0)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243729)

Комментарий исходника

```
Append all but the last Stop/ARO member
```

<a id="sym-1255828"></a>

## UE::GC::FSchemaBuilder::Build

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 276 · prototype

```
FSchemaView UE::GC::FSchemaBuilder::Build(ObjectAROFn ARO=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243739)

Комментарий исходника

```
Emit Stop or ARO and build a view that builder holds reference to. Returns same view if called multiple times.
```

<a id="sym-1255829"></a>

## UE::GC::FSchemaBuilder::NumMembers

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 278 · function

```
int32 UE::GC::FSchemaBuilder::NumMembers() const
```

Возвращает результат Members.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает Members.Num()
```

<a id="sym-1255830"></a>

## UE::GC::TMemberDeclaration::TMemberDeclaration

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 293 · function

```
UE::GC::TMemberDeclaration::TMemberDeclaration(Ts &&...Args)
```

AST · строки 293–293

```
293 Инициализирует — : FMemberDeclaration(DeclareMember(Forward<Ts>(Args)...))
293 Пустое тело функции.
```

<a id="sym-1255831"></a>

## UE::GC::TSchemaBuilder::TSchemaBuilder

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 301 · function

```
UE::GC::TSchemaBuilder::TSchemaBuilder(std::initializer_list<TMemberDeclaration<T>> InMembers={})
```

Границы Ctags · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1255832"></a>

## UE::GC::TSchemaBuilder::Add

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 302 · function

```
void UE::GC::TSchemaBuilder::Add(TMemberDeclaration<T> Member)
```

Передаёт управление FSchemaBuilder::Add с аргументами Member. Сам вызов записан как отдельная инструкция.

AST · строки 302–302

```
302 Вызывает FSchemaBuilder::Add(Member)
```

<a id="sym-1255833"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 310 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,R T::*)
```

AST · строки 310–314

```
312 Операция — static_assert(std::is_convertible_v<R, UObject*>);
313 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::Reference)
```

<a id="sym-1255834"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 317 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,TArray<R> T::*)
```

AST · строки 317–321

```
319 Операция — static_assert(std::is_convertible_v<R, UObject*>);
320 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::ReferenceArray)
```

<a id="sym-1255835"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 324 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,TObjectPtr<O> T::*)
```

AST · строки 324–327

```
326 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::Reference)
```

<a id="sym-1255836"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 330 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,TArray<TObjectPtr<O>> T::*)
```

AST · строки 330–333

```
332 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::ReferenceArray)
```

<a id="sym-1255837"></a>

## UE::GC::Private::MakeNestedMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 336 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeNestedMember(const char * Name,uint32 Offset,TArray<S> T::*,TSchemaBuilder<S> & InnerSchema)
```

AST · строки 336–339

```
338 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::StructArray, InnerSchema.Build())
```

<a id="sym-1255838"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 353 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,::Verse::VRestValue T::*)
```

AST · строки 353–356

```
355 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::VerseValue)
```

<a id="sym-1255839"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 359 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,TArray<::Verse::VRestValue> T::*)
```

AST · строки 359–362

```
361 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::VerseValueArray)
```

<a id="sym-1255840"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 365 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,::Verse::TWriteBarrier<U> T::*)
```

AST · строки 365–368

```
367 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::VerseValue)
```

<a id="sym-1255841"></a>

## UE::GC::Private::MakeMember

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 371 · function

```
TMemberDeclaration<T> UE::GC::Private::MakeMember(const char * Name,uint32 Offset,TArray<::Verse::TWriteBarrier<U>> T::*)
```

AST · строки 371–374

```
373 Возвращает TMemberDeclaration<T>(Name, Offset, EMemberType::VerseValueArray)
```

<a id="sym-1255842"></a>

## UE::GC::DeclareIntrinsicSchema

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 389 · prototype

```
void UE::GC::DeclareIntrinsicSchema(UClass * Class,FSchemaView IntrinsicSchema)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243741)

<a id="sym-1255843"></a>

## UE::GC::DeclareIntrinsicMembers

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 392 · function

```
void UE::GC::DeclareIntrinsicMembers(UClass * Class,std::initializer_list<TMemberDeclaration<T>> Members)
```

AST · строки 392–395

```
394 Вызывает DeclareIntrinsicSchema(Class, TSchemaBuilder<T>(Members).Build())
```

<a id="sym-1255844"></a>

## UE::GC::GetIntrinsicSchema

Source/Runtime/CoreUObject/Public/UObject/GarbageCollectionSchema.h, строка 397 · prototype

```
FSchemaView UE::GC::GetIntrinsicSchema(UClass * Class)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243742)

<a id="sym-1255845"></a>

## UE::Cook::LexToString

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 120 · prototype

```
const TCHAR * UE::Cook::LexToString(EInstigator Value)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243811)

<a id="sym-1255846"></a>

## UE::Cook::FInstigator::FInstigator

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 128 · function

```
UE::Cook::FInstigator::FInstigator()
```

AST · строки 128–130

```
128 Инициализирует — : Category(EInstigator::InvalidCategory)
129 Пустое тело функции.
```

<a id="sym-1255847"></a>

## UE::Cook::FInstigator::FInstigator

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 131 · function

```
UE::Cook::FInstigator::FInstigator(EInstigator InCategory,FName InReferencer=NAME_None)
```

AST · строки 131–133

```
131 Инициализирует — : Referencer(InReferencer), Category(InCategory)
132 Пустое тело функции.
```

<a id="sym-1255848"></a>

## UE::Cook::FInstigator::ToString

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 135 · prototype

```
FString UE::Cook::FInstigator::ToString() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243812)

<a id="sym-1255849"></a>

## UE::Cook::ICookInfo::GetInstigator

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 206 · prototype

```
FInstigator UE::Cook::ICookInfo::GetInstigator(FName PackageName) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255850"></a>

## UE::Cook::ICookInfo::GetInstigatorChain

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 211 · prototype

```
TArray<FInstigator> UE::Cook::ICookInfo::GetInstigatorChain(FName PackageName) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255851"></a>

## UE::Cook::ICookInfo::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 214 · prototype

```
UE::Cook::ECookType UE::Cook::ICookInfo::GetCookType() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255852"></a>

## UE::Cook::ICookInfo::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 216 · prototype

```
UE::Cook::ECookingDLC UE::Cook::ICookInfo::GetCookingDLC() const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255853"></a>

## UE::Cook::ICookInfo::GetDLCName

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 218 · prototype

```
FString UE::Cook::ICookInfo::GetDLCName() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255854"></a>

## UE::Cook::ICookInfo::GetBasedOnReleaseVersion

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 223 · prototype

```
FString UE::Cook::ICookInfo::GetBasedOnReleaseVersion() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255855"></a>

## UE::Cook::ICookInfo::GetCreateReleaseVersion

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 225 · prototype

```
FString UE::Cook::ICookInfo::GetCreateReleaseVersion() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255856"></a>

## UE::Cook::ICookInfo::GetProcessType

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 228 · prototype

```
UE::Cook::EProcessType UE::Cook::ICookInfo::GetProcessType() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255857"></a>

## UE::Cook::ICookInfo::GetCookValidationOptions

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 230 · prototype

```
UE::Cook::ECookValidationOptions UE::Cook::ICookInfo::GetCookValidationOptions() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255858"></a>

## UE::Cook::ICookInfo::IsIncremental

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 239 · prototype

```
bool UE::Cook::ICookInfo::IsIncremental() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255859"></a>

## UE::Cook::ICookInfo::GetSessionPlatforms

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 246 · prototype

```
TArray<const ITargetPlatform * > UE::Cook::ICookInfo::GetSessionPlatforms() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255860"></a>

## UE::Cook::ICookInfo::GetCookOutputFolder

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 252 · prototype

```
FString UE::Cook::ICookInfo::GetCookOutputFolder(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255861"></a>

## UE::Cook::ICookInfo::GetCookMetadataOutputFolder

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 258 · prototype

```
FString UE::Cook::ICookInfo::GetCookMetadataOutputFolder(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255862"></a>

## UE::Cook::ICookInfo::GetEnabledPlugins

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 267 · prototype

```
const TSet<IPlugin * > * UE::Cook::ICookInfo::GetEnabledPlugins(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255863"></a>

## UE::Cook::ICookInfo::RegisterCollector

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 279 · prototype

```
void UE::Cook::ICookInfo::RegisterCollector(IMPCollector * Collector,UE::Cook::EProcessType ProcessType=UE::Cook::EProcessType::AllMPCook)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255864"></a>

## UE::Cook::ICookInfo::UnregisterCollector

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 286 · prototype

```
void UE::Cook::ICookInfo::UnregisterCollector(IMPCollector * Collector)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255865"></a>

## UE::Cook::ICookInfo::RegisterArtifact

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 294 · prototype

```
void UE::Cook::ICookInfo::RegisterArtifact(ICookArtifact * Artifact)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255866"></a>

## UE::Cook::ICookInfo::UnregisterArtifact

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 300 · prototype

```
void UE::Cook::ICookInfo::UnregisterArtifact(ICookArtifact * Artifact)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255867"></a>

## UE::Cook::ICookInfo::GetCulturesToCook

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 305 · prototype

```
void UE::Cook::ICookInfo::GetCulturesToCook(TArray<FString> & OutCulturesToCook) const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1255868"></a>

## UE::Cook::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 308 · prototype

```
UE::Cook::DECLARE_MULTICAST_DELEGATE_OneParam(FCookInfoEvent,ICookInfo &)
```

Явное объявление · строки 308–308

```
Объявляет многоадресный делегат. Аргументы объявления — (FCookInfoEvent,ICookInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1255869"></a>

## UE::Cook::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 309 · prototype

```
UE::Cook::DECLARE_DELEGATE_RetVal_TwoParams(EDataValidationResult,FValidateSourcePackage,UPackage *,FDataValidationContext &)
```

Явное объявление · строки 309–309

```
Объявляет одноадресный делегат. Аргументы объявления — (EDataValidationResult,FValidateSourcePackage,UPackage *,FDataValidationContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1255870"></a>

## UE::Cook::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 311 · prototype

```
UE::Cook::DECLARE_MULTICAST_DELEGATE_TwoParams(FPackageBlockedEvent,const UObject *,FStringBuilderBase & OutDebugInfo)
```

Явное объявление · строки 311–311

```
Объявляет многоадресный делегат. Аргументы объявления — (FPackageBlockedEvent,const UObject *,FStringBuilderBase & OutDebugInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1255871"></a>

## UE::Cook::GetReferencedSetFilename

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 356 · prototype

```
const TCHAR * UE::Cook::GetReferencedSetFilename()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243813)

Комментарий исходника

```
Return the relative path under the cook output MetaData folder to the ReferencedSet file.
The ReferencedSet file is a text file list of package names, one per line, that were referenced from the cook
session.
It does not include previously cooked files in an incremental cook that are no longer referenced.
It does not include packages from the base game for a DLC cook.
```

<a id="sym-1255872"></a>

## UE::Cook::GetReferencedSetOpName

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 358 · prototype

```
const TCHAR * UE::Cook::GetReferencedSetOpName()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243814)

Комментарий исходника

```
Return the name of the op used to store the ReferencedSet in the zenserver oplog.
```

<a id="sym-1255873"></a>

## UE::Cook::InitializeCookGlobals

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 364 · prototype

```
void UE::Cook::InitializeCookGlobals()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243820)

Комментарий исходника

```
Initialize some globals that are used to track engine activity relevant to the cook before the cooker
is created. This should only be called when setting IsRunningCookCommandlet=true.
```

<a id="sym-1255874"></a>

## FCookLoadScope::FCookLoadScope

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 371 · prototype

```
FCookLoadScope::FCookLoadScope(ECookLoadType ScopeType)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243821)

<a id="sym-1255875"></a>

## FCookLoadScope::~FCookLoadScope

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 372 · prototype

```
FCookLoadScope::~FCookLoadScope()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243822)

<a id="sym-1255876"></a>

## FCookLoadScope::GetCurrentValue

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 374 · prototype

```
ECookLoadType FCookLoadScope::GetCurrentValue()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243823)

<a id="sym-1255877"></a>

## FCookLoadScope::GetCookerStartupPackages

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 375 · prototype

```
void FCookLoadScope::GetCookerStartupPackages(TMap<FName,UE::Cook::FInstigator> & OutStartupPackages)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243825)

<a id="sym-1255878"></a>

## FCookLoadScope::SetCookerStartupComplete

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 378 · prototype

```
void FCookLoadScope::SetCookerStartupComplete(TArray<TPair<FName,ECookLoadType>> & OutStartupPackageLoadTypes)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243824)

<a id="sym-1255879"></a>

## FCookLoadScope::FCookLoadScope

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 387 · function

```
UE_FORCEINLINE_HINT FCookLoadScope::FCookLoadScope(ECookLoadType ScopeType)
```

AST · строки 387–389

```
388 Пустое тело функции.
```

<a id="sym-1255880"></a>

## FCookLoadScope::~FCookLoadScope

Source/Runtime/CoreUObject/Public/UObject/ICookInfo.h, строка 391 · prototype

```
UE_FORCEINLINE_HINT FCookLoadScope::~FCookLoadScope()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255881"></a>

## UE::Private::GetConstInitClass

Source/Runtime/CoreUObject/Public/UObject/IntrinsicClassBaseChain.h, строка 16 · function

```
UClass * UE::Private::GetConstInitClass()
```

AST · строки 16–20

```
18 Операция — static_assert(DeferFalse<IntrinsicClass>, "UE::Private::GetConstInitClass must be specialized for intrinsic classes");
19 Возвращает nullptr
```

<a id="sym-1255882"></a>

## UE::Private::TIntrinsicClassBaseChainImpl::ToArrayView

Source/Runtime/CoreUObject/Public/UObject/IntrinsicClassBaseChain.h, строка 29 · function

```
TArrayView<BaseChainPtr> UE::Private::TIntrinsicClassBaseChainImpl::ToArrayView()
```

Возвращает результат MakeArrayView с аргументами Bases, Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeArrayView(Bases, Num)
```

<a id="sym-1255883"></a>

## UE::Private::DetermineIntrinsicClassBaseChain

Source/Runtime/CoreUObject/Public/UObject/IntrinsicClassBaseChain.h, строка 36 · function

```
auto UE::Private::DetermineIntrinsicClassBaseChain()
```

AST · строки 36–46

```
38 Если (std::is_same_v<ClassType, typename ClassType::Super>)
40   Возвращает TIntrinsicClassBaseChainImpl<ClassType, Ts...>{}
42 Иначе
44   Возвращает DetermineIntrinsicClassBaseChain<typename ClassType::Super, ClassType, Ts...>()
```

<a id="sym-1255884"></a>

## FUniqueObjectGuid::FUniqueObjectGuid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 40 · function

```
FUniqueObjectGuid::FUniqueObjectGuid()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-1255885"></a>

## FUniqueObjectGuid::FUniqueObjectGuid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 43 · function

```
FUniqueObjectGuid::FUniqueObjectGuid(const FGuid & InGuid)
```

AST · строки 43–45

```
44 Инициализирует — : Guid(InGuid)
45 Пустое тело функции.
```

<a id="sym-1255886"></a>

## FUniqueObjectGuid::Reset

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 48 · function

```
UE_FORCEINLINE_HINT void FUniqueObjectGuid::Reset()
```

Передаёт управление Guid.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Guid.Invalidate()
```

<a id="sym-1255887"></a>

## FUniqueObjectGuid::FUniqueObjectGuid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 54 · prototype

```
FUniqueObjectGuid::FUniqueObjectGuid(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243956)

Комментарий исходника

```
Construct from an existing object
```

<a id="sym-1255888"></a>

## FUniqueObjectGuid::ToString

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 57 · prototype

```
FString FUniqueObjectGuid::ToString() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243959)

Комментарий исходника

```
Converts into a string
```

<a id="sym-1255889"></a>

## FUniqueObjectGuid::FromString

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 60 · prototype

```
void FUniqueObjectGuid::FromString(const FString & From)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243960)

Комментарий исходника

```
Converts from a string
```

<a id="sym-1255890"></a>

## FUniqueObjectGuid::FixupForPIE

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 63 · prototype

```
FUniqueObjectGuid FUniqueObjectGuid::FixupForPIE(int32 PlayInEditorID=UE::GetPlayInEditorID ()) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243957)

Комментарий исходника

```
Fixes up this UniqueObjectID to add or remove the PIE prefix depending on what is currently active
```

<a id="sym-1255891"></a>

## FUniqueObjectGuid::ResolveObject

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 70 · prototype

```
UObject * FUniqueObjectGuid::ResolveObject() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243958)

Комментарий исходника

```
Attempts to find a currently loaded object that matches this object ID

@return Found UObject, or nullptr if not currently loaded
```

<a id="sym-1255892"></a>

## FUniqueObjectGuid::IsValid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 73 · function

```
UE_FORCEINLINE_HINT bool FUniqueObjectGuid::IsValid() const
```

Возвращает результат Guid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Guid.IsValid()
```

<a id="sym-1255893"></a>

## FUniqueObjectGuid::operator ==

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FUniqueObjectGuid::operator ==(const FUniqueObjectGuid & Other) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда Other.Guid.

AST · строки 78–81

```
80 Возвращает Guid == Other.Guid
```

<a id="sym-1255894"></a>

## FUniqueObjectGuid::operator !=

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 83 · function

```
UE_FORCEINLINE_HINT bool FUniqueObjectGuid::operator !=(const FUniqueObjectGuid & Other) const
```

Результат определяет оператор != для левого операнда Guid и правого операнда Other.Guid.

AST · строки 83–86

```
85 Возвращает Guid != Other.Guid
```

<a id="sym-1255895"></a>

## FUniqueObjectGuid::IsDefault

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 89 · function

```
UE_FORCEINLINE_HINT bool FUniqueObjectGuid::IsDefault() const
```

AST · строки 89–93

```
92 Возвращает !IsValid()
```

<a id="sym-1255896"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 95 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FUniqueObjectGuid & ObjectGuid)
```

Возвращает результат GetTypeHash с аргументами ObjectGuid.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetTypeHash(ObjectGuid.Guid)
```

<a id="sym-1255897"></a>

## FUniqueObjectGuid::GetGuid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 100 · function

```
UE_FORCEINLINE_HINT const FGuid & FUniqueObjectGuid::GetGuid() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Guid
```

<a id="sym-1255898"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 105 · function

```
FArchive & operator <<(FArchive & Ar,FUniqueObjectGuid & ObjectGuid)
```

Границы Ctags · строки 105–109

```
107 Операция — Ar << ObjectGuid.Guid
108 Возвращает Ar
```

<a id="sym-1255899"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 111 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FUniqueObjectGuid & ObjectGuid)
```

AST · строки 111–114

```
113 Операция — Slot << ObjectGuid.Guid
```

<a id="sym-1255900"></a>

## FUniqueObjectGuid::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 116 · prototype

```
FUniqueObjectGuid FUniqueObjectGuid::GetOrCreateIDForObject(FObjectPtr Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243961)

<a id="sym-1255901"></a>

## FUniqueObjectGuid::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 117 · function

```
UE_FORCEINLINE_HINT FUniqueObjectGuid FUniqueObjectGuid::GetOrCreateIDForObject(const UObject * Object)
```

AST · строки 117–120

```
119 Возвращает GetOrCreateIDForObject(FObjectPtr(const_cast<UObject*>(Object)))
```

<a id="sym-1255902"></a>

## FUniqueObjectGuid::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 122 · function

```
UE_FORCEINLINE_HINT FUniqueObjectGuid FUniqueObjectGuid::GetOrCreateIDForObject(TObjectPtr<T> Object)
```

AST · строки 122–125

```
124 Возвращает GetOrCreateIDForObject(FObjectPtr(Object))
```

<a id="sym-1255903"></a>

## FLazyObjectPtr::FLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 151 · function

```
UE_FORCEINLINE_HINT FLazyObjectPtr::FLazyObjectPtr()
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-1255904"></a>

## FLazyObjectPtr::FLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 156 · function

```
UE_FORCEINLINE_HINT FLazyObjectPtr::FLazyObjectPtr(FObjectPtr Object)
```

AST · строки 156–159

```
158 Записывает в (*this) значение Object
```

<a id="sym-1255905"></a>

## FLazyObjectPtr::FLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 160 · function

```
UE_FORCEINLINE_HINT FLazyObjectPtr::FLazyObjectPtr(const UObject * Object)
```

AST · строки 160–163

```
161 Инициализирует — : FLazyObjectPtr(FObjectPtr(const_cast<UObject*>(Object)))
162 Пустое тело функции.
```

<a id="sym-1255906"></a>

## FLazyObjectPtr::FLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 165 · function

```
UE_FORCEINLINE_HINT FLazyObjectPtr::FLazyObjectPtr(TObjectPtr<T> Object)
```

AST · строки 165–173

```
166 Инициализирует — : FLazyObjectPtr(FObjectPtr(Object))
167 Пустое тело функции.
```

<a id="sym-1255907"></a>

## FLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 176 · function

```
UE_FORCEINLINE_HINT void FLazyObjectPtr::operator =(FObjectPtr Object)
```

AST · строки 176–179

```
178 Вызывает Super::operator=(Object)
```

<a id="sym-1255908"></a>

## FLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 180 · function

```
UE_FORCEINLINE_HINT void FLazyObjectPtr::operator =(const UObject * Object)
```

AST · строки 180–183

```
182 Записывает в *this значение FObjectPtr(const_cast<UObject*>(Object))
```

<a id="sym-1255909"></a>

## FLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 185 · function

```
UE_FORCEINLINE_HINT void FLazyObjectPtr::operator =(TObjectPtr<T> Object)
```

AST · строки 185–194

```
193 Записывает в *this значение FObjectPtr(Object)
```

<a id="sym-1255910"></a>

## FLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 197 · function

```
UE_FORCEINLINE_HINT void FLazyObjectPtr::operator =(const FUniqueObjectGuid & InObjectID)
```

AST · строки 197–200

```
199 Вызывает Super::operator=(InObjectID)
```

<a id="sym-1255911"></a>

## FLazyObjectPtr::FixupForPIE

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 203 · function

```
UE_FORCEINLINE_HINT void FLazyObjectPtr::FixupForPIE(int32 PIEInstance)
```

AST · строки 203–206

```
205 Записывает в *this значение GetUniqueID().FixupForPIE(PIEInstance)
```

<a id="sym-1255912"></a>

## FLazyObjectPtr::PossiblySerializeObjectGuid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 209 · prototype

```
void FLazyObjectPtr::PossiblySerializeObjectGuid(UObject * Object,FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243962)

Комментарий исходника

```
Called by UObject::Serialize so that we can save / load the Guid possibly associated with an object
```

<a id="sym-1255913"></a>

## FLazyObjectPtr::ResetPIEFixups

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 212 · prototype

```
void FLazyObjectPtr::ResetPIEFixups()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243963)

Комментарий исходника

```
Called when entering PIE to prepare it for PIE-specific fixups
```

<a id="sym-1255914"></a>

## TLazyObjectPtr::TLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 228 · prototype

```
TLazyObjectPtr::TLazyObjectPtr()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255915"></a>

## TLazyObjectPtr::TLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 230 · prototype

```
TLazyObjectPtr::TLazyObjectPtr(TLazyObjectPtr<T> &&)
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255916"></a>

## TLazyObjectPtr::TLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 231 · prototype

```
TLazyObjectPtr::TLazyObjectPtr(const TLazyObjectPtr<T> &)
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1255917"></a>

## TLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 232 · prototype

```
TLazyObjectPtr<T> & TLazyObjectPtr::operator =(TLazyObjectPtr<T> &&)
```

Явное объявление · строки 232–232

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1255918"></a>

## TLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 233 · prototype

```
TLazyObjectPtr<T> & TLazyObjectPtr::operator =(const TLazyObjectPtr<T> &)
```

Явное объявление · строки 233–233

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1255919"></a>

## TLazyObjectPtr::TLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 240 · function

```
UE_FORCEINLINE_HINT TLazyObjectPtr::TLazyObjectPtr(const TLazyObjectPtr<U> & Other)
```

Границы Ctags · строки 240–243

```
242 Пустое тело функции.
```

<a id="sym-1255920"></a>

## TLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 250 · function

```
UE_FORCEINLINE_HINT TLazyObjectPtr<T> & TLazyObjectPtr::operator =(const TLazyObjectPtr<U> & Other)
```

Границы Ctags · строки 250–254

```
252 Вызывает FLazyObjectPtr::operator=((const FLazyObjectPtr&)Other)
253 Возвращает *this
```

<a id="sym-1255921"></a>

## TLazyObjectPtr::TLazyObjectPtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 257 · function

```
UE_FORCEINLINE_HINT TLazyObjectPtr::TLazyObjectPtr(T * Object)
```

AST · строки 257–260

```
259 Вызывает FLazyObjectPtr::operator=(Object)
```

<a id="sym-1255922"></a>

## TLazyObjectPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 263 · function

```
UE_FORCEINLINE_HINT void TLazyObjectPtr::Reset()
```

Передаёт управление FLazyObjectPtr::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает FLazyObjectPtr::Reset()
```

<a id="sym-1255923"></a>

## TLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 269 · function

```
UE_FORCEINLINE_HINT void TLazyObjectPtr::operator =(T * Object)
```

AST · строки 269–272

```
271 Вызывает FLazyObjectPtr::operator=(Object)
```

<a id="sym-1255924"></a>

## TLazyObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 281 · function

```
UE_FORCEINLINE_HINT void TLazyObjectPtr::operator =(const FUniqueObjectGuid & InObjectID)
```

AST · строки 281–284

```
283 Вызывает FLazyObjectPtr::operator=(InObjectID)
```

<a id="sym-1255925"></a>

## TLazyObjectPtr::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 291 · function

```
UE_FORCEINLINE_HINT const FUniqueObjectGuid & TLazyObjectPtr::GetUniqueID() const
```

Возвращает результат FLazyObjectPtr::GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 291–294

```
293 Возвращает FLazyObjectPtr::GetUniqueID()
```

<a id="sym-1255926"></a>

## TLazyObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 301 · function

```
UE_FORCEINLINE_HINT T * TLazyObjectPtr::Get() const
```

AST · строки 301–307

```
306 Возвращает dynamic_cast<T*>(FLazyObjectPtr::Get())
```

<a id="sym-1255927"></a>

## TLazyObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 310 · function

```
UE_FORCEINLINE_HINT T & TLazyObjectPtr::operator *() const
```

Границы Ctags · строки 310–313

```
312 Возвращает *Get()
```

<a id="sym-1255928"></a>

## TLazyObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 316 · function

```
UE_FORCEINLINE_HINT T * TLazyObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает Get()
```

<a id="sym-1255929"></a>

## TLazyObjectPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 322 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::IsValid() const
```

Возвращает результат FLazyObjectPtr::IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает FLazyObjectPtr::IsValid()
```

<a id="sym-1255930"></a>

## TLazyObjectPtr::IsStale

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 332 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::IsStale() const
```

Возвращает результат FLazyObjectPtr::IsStale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает FLazyObjectPtr::IsStale()
```

<a id="sym-1255931"></a>

## TLazyObjectPtr::IsPending

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 342 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::IsPending() const
```

Возвращает результат FLazyObjectPtr::IsPending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает FLazyObjectPtr::IsPending()
```

<a id="sym-1255932"></a>

## TLazyObjectPtr::IsNull

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 352 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::IsNull() const
```

Возвращает результат FLazyObjectPtr::IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает FLazyObjectPtr::IsNull()
```

<a id="sym-1255933"></a>

## TLazyObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 358 · function

```
UE_FORCEINLINE_HINT TLazyObjectPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 358–361

```
360 Возвращает IsValid()
```

<a id="sym-1255934"></a>

## TLazyObjectPtr::GetLazyObjecPtrTypeHash

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 364 · function

```
UE_FORCEINLINE_HINT uint32 TLazyObjectPtr::GetLazyObjecPtrTypeHash() const
```

AST · строки 364–367

```
366 Возвращает GetTypeHash(static_cast<const FLazyObjectPtr&>(*this))
```

<a id="sym-1255935"></a>

## TLazyObjectPtr::SerializePtr

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 369 · function

```
UE_FORCEINLINE_HINT void TLazyObjectPtr::SerializePtr(FArchive & Ar)
```

AST · строки 369–372

```
371 Операция — Ar << static_cast<FLazyObjectPtr&>(*this)
```

<a id="sym-1255936"></a>

## TLazyObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 375 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::UEOpEquals(const TLazyObjectPtr<U> & Rhs) const
```

AST · строки 375–378

```
377 Возвращает (const FLazyObjectPtr&)*this == (const FLazyObjectPtr&)Rhs
```

<a id="sym-1255937"></a>

## TLazyObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 380 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::UEOpEquals(const U * Rhs) const
```

AST · строки 380–383

```
382 Возвращает Get() == Rhs
```

<a id="sym-1255938"></a>

## TLazyObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 384 · function

```
UE_FORCEINLINE_HINT bool TLazyObjectPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 384–387

```
386 Возвращает !IsValid()
```

<a id="sym-1255939"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 392 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TLazyObjectPtr<T> & LazyObjectPtr)
```

Возвращает результат LazyObjectPtr.GetLazyObjecPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает LazyObjectPtr.GetLazyObjecPtrTypeHash()
```

<a id="sym-1255940"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/LazyObjectPtr.h, строка 398 · function

```
FArchive & operator <<(FArchive & Ar,TLazyObjectPtr<T> & LazyObjectPtr)
```

Границы Ctags · строки 398–402

```
400 Вызывает LazyObjectPtr.SerializePtr(Ar)
401 Возвращает Ar
```

<a id="sym-1255941"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 39 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLinker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1255942"></a>

## FCompressedChunk::FCompressedChunk

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 47 · prototype

```
FCompressedChunk::FCompressedChunk()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243967)

Комментарий исходника

```
Default constructor, zero initializing all members.
```

<a id="sym-1255943"></a>

## FLinkerTables::ImpExp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 87 · function

```
FObjectResource & FLinkerTables::ImpExp(FPackageIndex Index)
```

Границы Ctags · строки 87–98

```
89 Вызывает check(!Index.IsNull())
90 Если (Index.IsImport())
92   Возвращает Imp(Index)
94 Иначе
96   Возвращает Exp(Index)
```

<a id="sym-1255944"></a>

## FLinkerTables::ImpExp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 104 · function

```
FObjectResource const & FLinkerTables::ImpExp(FPackageIndex Index) const
```

Границы Ctags · строки 104–115

```
106 Вызывает check(!Index.IsNull())
107 Если (Index.IsImport())
109   Возвращает Imp(Index)
111 Иначе
113   Возвращает Exp(Index)
```

<a id="sym-1255945"></a>

## FLinkerTables::ImpExpPtr

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 121 · function

```
FObjectResource * FLinkerTables::ImpExpPtr(FPackageIndex Index)
```

AST · строки 121–131

```
123 Если (Index.IsImport())
125   Возвращает ImpPtr(Index)
127 Иначе
129   Возвращает ExpPtr(Index)
```

<a id="sym-1255946"></a>

## FLinkerTables::Imp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 138 · function

```
FObjectImport & FLinkerTables::Imp(FPackageIndex Index)
```

Границы Ctags · строки 138–142

```
140 Вызывает check(Index.IsImport() && ImportMap.IsValidIndex(Index.ToImport()))
141 Возвращает ImportMap[Index.ToImport()]
```

<a id="sym-1255947"></a>

## FLinkerTables::Imp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 143 · function

```
FObjectImport const & FLinkerTables::Imp(FPackageIndex Index) const
```

Границы Ctags · строки 143–147

```
145 Вызывает check(Index.IsImport() && ImportMap.IsValidIndex(Index.ToImport()))
146 Возвращает ImportMap[Index.ToImport()]
```

<a id="sym-1255948"></a>

## FLinkerTables::ImpPtr

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 153 · function

```
FObjectImport * FLinkerTables::ImpPtr(FPackageIndex Index)
```

AST · строки 153–161

```
155 Если (Index.IsImport())
157   Вызывает check(ImportMap.IsValidIndex(Index.ToImport()))
158   Возвращает &ImportMap[Index.ToImport()]
160 Возвращает nullptr
```

<a id="sym-1255949"></a>

## FLinkerTables::Exp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 168 · function

```
FObjectExport & FLinkerTables::Exp(FPackageIndex Index)
```

Границы Ctags · строки 168–172

```
170 Вызывает check(Index.IsExport() && ExportMap.IsValidIndex(Index.ToExport()))
171 Возвращает ExportMap[Index.ToExport()]
```

<a id="sym-1255950"></a>

## FLinkerTables::Exp

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 173 · function

```
FObjectExport const & FLinkerTables::Exp(FPackageIndex Index) const
```

Границы Ctags · строки 173–177

```
175 Вызывает check(Index.IsExport() && ExportMap.IsValidIndex(Index.ToExport()))
176 Возвращает ExportMap[Index.ToExport()]
```

<a id="sym-1255951"></a>

## FLinkerTables::ExpPtr

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 183 · function

```
FObjectExport * FLinkerTables::ExpPtr(FPackageIndex Index)
```

AST · строки 183–191

```
185 Если (Index.IsExport())
187   Вызывает check(ExportMap.IsValidIndex(Index.ToExport()))
188   Возвращает &ExportMap[Index.ToExport()]
190 Возвращает nullptr
```

<a id="sym-1255952"></a>

## FLinkerTables::SerializeSearchableNamesMap

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 194 · prototype

```
void FLinkerTables::SerializeSearchableNamesMap(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243973)

Комментарий исходника

```
Serializes the searchable name map
```

<a id="sym-1255953"></a>

## FLinkerTables::SerializeSearchableNamesMap

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 195 · prototype

```
void FLinkerTables::SerializeSearchableNamesMap(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243974)

<a id="sym-1255954"></a>

## FLinkerTables::GetImportPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 205 · prototype

```
FString FLinkerTables::GetImportPathName(int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243980)

Комментарий исходника

```
Return the path name of the UObject represented by the specified import.
(can be used with StaticFindObject)

@param	ImportIndex	index into the ImportMap for the resource to get the name for

@return	the path name of the UObject represented by the resource at ImportIndex
```

<a id="sym-1255955"></a>

## FLinkerTables::GetImportPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 214 · function

```
FString FLinkerTables::GetImportPathName(FPackageIndex PackageIndex)
```

AST · строки 214–221

```
216 Если (PackageIndex.IsImport())
218   Возвращает GetImportPathName(PackageIndex.ToImport())
220 Возвращает FString()
```

<a id="sym-1255956"></a>

## FLinkerTables::GetExportPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 233 · prototype

```
FString FLinkerTables::GetExportPathName(const FString & RootPackagePath,int32 ExportIndex,bool bResolveForcedExports=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243981)

Комментарий исходника

```
Return the path name of the UObject represented by the specified export.
(can be used with StaticFindObject)

@param	RootPackagePath			Name of the root package for this export
@param	ExportIndex				index into the ExportMap for the resource to get the name for	 
@param	bResolveForcedExports	if true, the package name part of the return value will be the export's original package,
								not the name of the package it's currently contained within.

@return	the path name of the UObject represented by the resource at ExportIndex
```

<a id="sym-1255957"></a>

## FLinkerTables::GetImportFullName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 243 · prototype

```
FString FLinkerTables::GetImportFullName(int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243982)

<a id="sym-1255958"></a>

## FLinkerTables::GetImportFullName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 251 · function

```
FString FLinkerTables::GetImportFullName(FPackageIndex PackageIndex)
```

AST · строки 251–258

```
253 Если (PackageIndex.IsImport())
255   Возвращает GetImportFullName(PackageIndex.ToImport())
257 Возвращает FString()
```

<a id="sym-1255959"></a>

## FLinkerTables::GetExportFullName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 270 · prototype

```
FString FLinkerTables::GetExportFullName(const FString & RootPackagePath,int32 ExportIndex,bool bResolveForcedExports=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243983)

Комментарий исходника

```
Return the full name of the UObject represented by the specified export.

@param	RootPackagePath			Name of the root package for this export
@param	ExportIndex				index into the ExportMap for the resource to get the name for
@param	bResolveForcedExports	if true, the package name part of the return value will be the export's original package,
								not the name of the package it's currently contained within.

@return	the full name of the UObject represented by the resource at ExportIndex
```

<a id="sym-1255960"></a>

## FLinkerTables::ResourceGetOutermost

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 277 · prototype

```
FPackageIndex FLinkerTables::ResourceGetOutermost(FPackageIndex LinkerIndex) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243984)

Комментарий исходника

```
Return the outermost resource package index of the resource pointed by LinkerIndex
@param LinkerIndex the resource to find the outermost of
@return the package index of the outermost
```

<a id="sym-1255961"></a>

## FLinkerTables::ResourceIsIn

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 285 · prototype

```
bool FLinkerTables::ResourceIsIn(FPackageIndex LinkerIndex,FPackageIndex OuterIndex) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243985)

Комментарий исходника

```
Return if a resource has the specified other resource in its outer chain
@param LinkerIndex the package index of the resource to verify
@param OuterIndex the package index of the possible outer for the resource
@return true if the resource pointed by LinkerIndex is in the resource pointed by OuterIndex
```

<a id="sym-1255962"></a>

## FLinkerTables::DoResourcesShareOutermost

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 293 · prototype

```
bool FLinkerTables::DoResourcesShareOutermost(FPackageIndex LinkerIndexLHS,FPackageIndex LinkerIndexRHS) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243986)

Комментарий исходника

```
Return if two resources share the same outermost
@param LinkerIndexLHS the package index of the first resource
@param LinkerIndexRHS the package index of the second resource
@return true if they share an outer
```

<a id="sym-1255963"></a>

## FLinkerTables::ImportIsInAnyExport

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 300 · prototype

```
bool FLinkerTables::ImportIsInAnyExport(int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243987)

Комментарий исходника

```
Return if the import is in any export
@param ImportIndex the import to verify
@return true if an export is in the import outer chain
```

<a id="sym-1255964"></a>

## FLinkerTables::AnyExportIsInImport

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 307 · prototype

```
bool FLinkerTables::AnyExportIsInImport(int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243988)

Комментарий исходника

```
Return if any export is in the import
@param ImportIndex the import to verify
@return true if the import is in any export outer chain
```

<a id="sym-1255965"></a>

## FLinkerTables::AnyExportShareOuterWithImport

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 314 · prototype

```
bool FLinkerTables::AnyExportShareOuterWithImport(int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243989)

Комментарий исходника

```
Return if any export share an outer with the import
@param ImportIndex the import to verify
@reutrn true if any export share the same outer has the import
```

<a id="sym-1255966"></a>

## FLinkerTables::GetExportClassName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 321 · prototype

```
FName FLinkerTables::GetExportClassName(int32 ExportIdx) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243975)

Комментарий исходника

```
Gets the class name for the specified index in the export map.
@param ExportIdx			Export index
@return Class name of the export at specified index
```

<a id="sym-1255967"></a>

## FLinkerTables::GetExportClassName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 327 · function

```
FName FLinkerTables::GetExportClassName(FPackageIndex PackageIndex)
```

AST · строки 327–334

```
329 Если (PackageIndex.IsExport())
331   Возвращает GetExportClassName(PackageIndex.ToExport())
333 Возвращает FName()
```

<a id="sym-1255968"></a>

## FLinkerTables::GetImportClassName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 340 · function

```
FName FLinkerTables::GetImportClassName(int32 ImportIdx)
```

AST · строки 340–343

```
342 Возвращает ImportMap[ImportIdx].ClassName
```

<a id="sym-1255969"></a>

## FLinkerTables::GetImportClassName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 349 · function

```
FName FLinkerTables::GetImportClassName(FPackageIndex PackageIndex)
```

AST · строки 349–356

```
351 Если (PackageIndex.IsImport())
353   Возвращает GetImportClassName(PackageIndex.ToImport())
355 Возвращает FName()
```

<a id="sym-1255970"></a>

## FLinkerTables::GetClassName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 363 · function

```
FName FLinkerTables::GetClassName(FPackageIndex PackageIndex)
```

AST · строки 363–374

```
365 Если (PackageIndex.IsImport())
367   Возвращает GetImportClassName(PackageIndex)
369 Иначе
369   Если (PackageIndex.IsExport())
371     Возвращает GetExportClassName(PackageIndex)
373 Возвращает FName()
```

<a id="sym-1255971"></a>

## FLinkerTables::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 377 · prototype

```
SIZE_T FLinkerTables::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243976)

Комментарий исходника

```
Returns the amount of memory allocated by this container, not including sizeof(*this).
```

<a id="sym-1255972"></a>

## FLinker::FLinker

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 436 · prototype

```
FLinker::FLinker(ELinkerType::Type InType,UPackage * InRoot)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243977)

Комментарий исходника

```
Constructor.
```

<a id="sym-1255973"></a>

## FLinker::~FLinker

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 438 · prototype

```
FLinker::~FLinker()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243995)

<a id="sym-1255974"></a>

## FLinker::GetType

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 440 · function

```
UE_FORCEINLINE_HINT ELinkerType::Type FLinker::GetType() const
```

Границы Ctags · строки 440–443

```
442 Возвращает LinkerType
```

<a id="sym-1255975"></a>

## FLinker::GetDebugName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 446 · prototype

```
FString FLinker::GetDebugName() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243978)

Комментарий исходника

```
Returns a descriptor of the PackagePath this Linker is reading from or writing to, usable for an identifier in warning and log messages
```

<a id="sym-1255976"></a>

## FLinker::Serialize

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 453 · prototype

```
void FLinker::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243979)

Комментарий исходника

```
I/O function

@param	Ar	the archive to read/write into
```

<a id="sym-1255977"></a>

## FLinker::GetExportPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 466 · prototype

```
FString FLinker::GetExportPathName(int32 ExportIndex,const TCHAR * FakeRoot=nullptr,bool bResolveForcedExports=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243990)

Комментарий исходника

```
Return the path name of the UObject represented by the specified export.
(can be used with StaticFindObject)

@param	ExportIndex				index into the ExportMap for the resource to get the name for
@param	FakeRoot				Optional name to replace use as the root package of this object instead of the linker
@param	bResolveForcedExports	if true, the package name part of the return value will be the export's original package,
								not the name of the package it's currently contained within.

@return	the path name of the UObject represented by the resource at ExportIndex
```

<a id="sym-1255978"></a>

## FLinker::GetExportPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 479 · function

```
FString FLinker::GetExportPathName(FPackageIndex PackageIndex,const TCHAR * FakeRoot=nullptr,bool bResolveForcedExports=false)
```

AST · строки 479–486

```
481 Если (PackageIndex.IsExport())
483   Возвращает GetExportPathName(PackageIndex.ToExport(), FakeRoot, bResolveForcedExports)
485 Возвращает FString()
```

<a id="sym-1255979"></a>

## FLinker::GetPathName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 496 · function

```
FString FLinker::GetPathName(FPackageIndex PackageIndex)
```

AST · строки 496–507

```
498 Если (PackageIndex.IsImport())
500   Возвращает GetImportPathName(PackageIndex)
502 Иначе
502   Если (PackageIndex.IsExport())
504     Возвращает GetExportPathName(PackageIndex)
506 Возвращает FString()
```

<a id="sym-1255980"></a>

## FLinker::GetExportFullName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 519 · prototype

```
FString FLinker::GetExportFullName(int32 ExportIndex,const TCHAR * FakeRoot=nullptr,bool bResolveForcedExports=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243991)

Комментарий исходника

```
Return the full name of the UObject represented by the specified export.

@param	ExportIndex				index into the ExportMap for the resource to get the name for
@param	FakeRoot				Optional name to replace use as the root package of this object instead of the linker
@param	bResolveForcedExports	if true, the package name part of the return value will be the export's original package,
								not the name of the package it's currently contained within.

@return	the full name of the UObject represented by the resource at ExportIndex
```

<a id="sym-1255981"></a>

## FLinker::GetExportFullName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 531 · function

```
FString FLinker::GetExportFullName(FPackageIndex PackageIndex,const TCHAR * FakeRoot=nullptr,bool bResolveForcedExports=false)
```

AST · строки 531–538

```
533 Если (PackageIndex.IsExport())
535   Возвращает GetExportFullName(PackageIndex.ToExport(), FakeRoot, bResolveForcedExports)
537 Возвращает FString()
```

<a id="sym-1255982"></a>

## FLinker::GetFullImpExpName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 547 · function

```
FString FLinker::GetFullImpExpName(FPackageIndex PackageIndex)
```

AST · строки 547–558

```
549 Если (PackageIndex.IsImport())
551   Возвращает GetImportFullName(PackageIndex)
553 Иначе
553   Если (PackageIndex.IsExport())
555     Возвращает GetExportFullName(PackageIndex)
557 Возвращает FString()
```

<a id="sym-1255983"></a>

## FLinker::StartScriptSHAGeneration

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 561 · prototype

```
void FLinker::StartScriptSHAGeneration()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243992)

<a id="sym-1255984"></a>

## FLinker::UpdateScriptSHAKey

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 563 · prototype

```
void FLinker::UpdateScriptSHAKey(const TArray<uint8> & ScriptCode)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243993)

<a id="sym-1255985"></a>

## FLinker::GetScriptSHAKey

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 565 · prototype

```
void FLinker::GetScriptSHAKey(uint8 * OutKey)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243994)

<a id="sym-1255986"></a>

## FLinker::FilterExport

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 572 · function

```
bool FLinker::FilterExport(const FObjectExport & Export)
```

AST · строки 572–597

```
574 Если (Export.bExportLoadFailed || Export.bWasFiltered)
576   Возвращает true
578 Ветка препроцессора — #if WITH_EDITOR
579   Если (!Export.bNotAlwaysLoadedForEditorGame)
581     Возвращает false
584 Если (FilterClientButNotServer && Export.bNotForServer)
586   Возвращает true
588 Если (FilterServerButNotClient && Export.bNotForClient)
590   Возвращает true
592 Если (Export.ThisIndex.IsNull())
594   Возвращает true
596 Возвращает false
```

<a id="sym-1255987"></a>

## Cast

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 604 · function

```
UE_FORCEINLINE_HINT T * Cast(FLinker * Src)
```

AST · строки 604–607

```
606 Возвращает Src && T::StaticType() == Src->GetType() ? (T*)Src : nullptr
```

<a id="sym-1255988"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 610 · function

```
T * CastChecked(FLinker * Src)
```

AST · строки 610–615

```
612 Объявляет — T* LinkerCastResult = Src && T::StaticType() == Src->GetType() ? (T*)Src : nullptr;
613 Вызывает check(LinkerCastResult)
614 Возвращает LinkerCastResult
```

<a id="sym-1255989"></a>

## GetPackageLinker

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 662 · prototype

```
FLinkerLoad * GetPackageLinker(UPackage * InOuter,const FPackagePath & PackagePath,uint32 LoadFlags,UPackageMap * Sandbox,FArchive * InReaderOverride=nullptr,FUObjectSerializeContext ** InOutLoadContext=nullptr,FLinkerLoad * ImportLinker=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1244000)

Комментарий исходника

```
Gets a linker for a package and returns it without loading any objects.
@param InOuter Package if known, can be null
@param PackagePath Package resource to load, must not be empty
@param LoadFlags Flags to pass to the new linker
@param Sandbox Additional sandbox for loading
@param CompatibleGuid Net GUID
@param InReaderOverride Optional archive to use for reading package data
@param InOutLoadContext Optional load context. If the package linker is already associated with a context that's currently loading objects that context will be returned in this param
@param ImportLinker Optional import linker that triggered the linker creation. it will pass in its instancing context if a linker is created, take precedence over the optional InstancingContext
@param InstancingContext Optional instancing context to pass in if a linker is created
@return Pointer to the loaded linker or null if the file didn't exist
```

<a id="sym-1255990"></a>

## GetPrestreamPackageLinkerName

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 664 · prototype

```
FString GetPrestreamPackageLinkerName(const TCHAR * InLongPackageName,bool bSkipIfExists=true)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243998)

<a id="sym-1255991"></a>

## ResetLinkerExports

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 670 · prototype

```
void ResetLinkerExports(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244001)

Комментарий исходника

```
Reset the linker exports associated with the package
@note, this might flush async loading if the linker is owned by the loading thread
```

<a id="sym-1255992"></a>

## ResetLoaders

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 677 · prototype

```
void ResetLoaders(UObject * InOuter)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244003)

Комментарий исходника

```
Remove references to the linker for the given package and delete the linker.
Can be called after the package has finished loading.
Flushes async loading.
```

<a id="sym-1255993"></a>

## ResetLoaders

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 678 · prototype

```
void ResetLoaders(TConstArrayView<UObject * > InOuters)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244004)

<a id="sym-1255994"></a>

## ConditionalFlushAsyncLoadingForSave

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 686 · prototype

```
void ConditionalFlushAsyncLoadingForSave(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244005)

Комментарий исходника

```
Conditionally flush async loading for a specific package if there's any pending async requests

@param InPackage		The package to flush for
```

<a id="sym-1255995"></a>

## ResetLoadersForSave

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 695 · prototype

```
void ResetLoadersForSave(UPackage * Package,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244006)

Комментарий исходника

```
Reset the loader for the given package if it is using the given filename, so we can write to the file

@param	Package			The package we are saving
@param	Filename		The filename we are saving too
```

<a id="sym-1255996"></a>

## ResetLoadersForSave

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 703 · prototype

```
void ResetLoadersForSave(TConstArrayView<FPackageSaveInfo> InPackages)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244007)

Комментарий исходника

```
Reset the loaders for the given packages if they are using the given filenames, so we can write to the files

@param	InPackage			The package we are saving along with their filename
```

<a id="sym-1255997"></a>

## DeleteLoaders

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 706 · prototype

```
void DeleteLoaders()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244010)

Комментарий исходника

```
Deletes all linkers that have finished loading
```

<a id="sym-1255998"></a>

## DeleteLoader

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 709 · prototype

```
void DeleteLoader(FLinkerLoad * Loader)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244011)

Комментарий исходника

```
Queues linker for deletion
```

<a id="sym-1255999"></a>

## EnsureLoadingComplete

Source/Runtime/CoreUObject/Public/UObject/Linker.h, строка 716 · prototype

```
void EnsureLoadingComplete(UPackage * Package)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244012)

Комментарий исходника

```
Ensure all data that can be loaded from the linker (thumbnails, bulk data) is loaded, in preparation for saving out the given package

@param Package	The the package for which the linker should be fully loaded
```

<a id="sym-1256000"></a>

## FLinkerDiff::CompareLinkers

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 21 · prototype

```
FLinkerDiff FLinkerDiff::CompareLinkers(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244013)

