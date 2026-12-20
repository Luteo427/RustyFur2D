# Записи 729001–730000

[По модулям](README.md) · [Предыдущий том](symbols-0729.md) · [Следующий том](symbols-0731.md)

<a id="sym-729001"></a>

## FRigVMDispatch_ArrayInit::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 559 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayInit::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 559–567

```
561 Вызывает check(InArgumentName == ArrayName)
562 Возвращает { {ArrayName, InTypeIndex}, {NumName, RigVMTypeUtils::TypeIndex::Int32}, {ElementName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)} }
```

<a id="sym-729002"></a>

## FRigVMDispatch_ArrayInit::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 569 · function

```
void FRigVMDispatch_ArrayInit::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 569–585

```
571 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
572 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
573 Объявляет — const int32* Num = (const int32*)Handles[1].GetInputData();
574 Объявляет — const FProperty* ValueProperty = Handles[2].GetResolvedProperty();
575 Объявляет — const uint8* ValueData = Handles[2].GetInputData();
577 Если (InContext.IsValidArraySize(*Num))
579   Вызывает ArrayHelper.EmptyAndAddValues(*Num)
580   Цикл — for (int32 Index=0; Index<ArrayHelper.Num(); ++Index)
582     Вызывает URigVMMemoryStorage::CopyProperty(ArrayProperty->Inner, ArrayHelper.GetElementPtr(Index), ValueProperty, ValueData)
```

<a id="sym-729003"></a>

## FRigVMDispatch_ArrayInit::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 589 · function

```
FText FRigVMDispatch_ArrayInit::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayInitToolTip", "Sets the size of the array, initializing all elements to the given value.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает LOCTEXT("ArrayInitToolTip", "Sets the size of the array, initializing all elements to the given value.\nModifies the input array.")
```

<a id="sym-729004"></a>

## FRigVMDispatch_ArrayInit::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 594 · function

```
FText FRigVMDispatch_ArrayInit::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 594–609

```
596 Если (InArgumentName == ArrayName)
598   Возвращает LOCTEXT("ArrayInit_ArrayArgumentToolTip", "The array to initialize.")
600 Если (InArgumentName == NumName)
602   Возвращает LOCTEXT("ArrayInit_NumArgumentToolTip", "The new size of the array.")
604 Если (InArgumentName == ElementName)
606   Возвращает LOCTEXT("ArrayInit_ElementArgumentToolTip", "The value that is set to all elements.")
608 Возвращает FText()
```

<a id="sym-729005"></a>

## FRigVMDispatch_ArrayGetAtIndex::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 615 · function

```
FName FRigVMDispatch_ArrayGetAtIndex::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 615–624

```
617 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, IndexName, ElementName };
622 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
623 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729006"></a>

## FRigVMDispatch_ArrayGetAtIndex::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 626 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayGetAtIndex::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 626–635

```
628 Если (CachedArgumentInfos.IsEmpty())
630   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input) )
631   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(IndexName, ERigVMPinDirection::Input) )
632   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ElementName, ERigVMPinDirection::Output) )
634 Возвращает CachedArgumentInfos
```

<a id="sym-729007"></a>

## FRigVMDispatch_ArrayGetAtIndex::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 637 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayGetAtIndex::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 637–655

```
639 Вызывает check(InArgumentName == ArrayName || InArgumentName == ElementName)
641 Если (InArgumentName == ArrayName)
643   Возвращает { {ArrayName, InTypeIndex}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {ElementName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)} }
650 Возвращает { {ArrayName, InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {ElementName, InTypeIndex} }
```

<a id="sym-729008"></a>

## FRigVMDispatch_ArrayGetAtIndex::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 657 · function

```
void FRigVMDispatch_ArrayGetAtIndex::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 657–670

```
659 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
660 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
661 Объявляет — const int32 Index = *(const int32*)Handles[1].GetInputData();
662 Объявляет — int32 OutIndex = Index;
663 Объявляет — uint8* TargetMemory = Handles[2].GetOutputData();
665 Если (InContext.IsValidArrayIndex(OutIndex, ArrayHelper))
667   Объявляет — const uint8* SourceMemory = ArrayHelper.GetRawPtr(OutIndex);
668   Вызывает URigVMMemoryStorage::CopyProperty(Handles[2].GetProperty(), TargetMemory, ArrayProperty->Inner, SourceMemory)
```

<a id="sym-729009"></a>

## FRigVMDispatch_ArrayGetAtIndex::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 674 · function

```
FText FRigVMDispatch_ArrayGetAtIndex::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayGetAtIndexToolTip", "Returns an element of an array by index.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает LOCTEXT("ArrayGetAtIndexToolTip", "Returns an element of an array by index.")
```

<a id="sym-729010"></a>

## FRigVMDispatch_ArrayGetAtIndex::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 679 · function

```
FText FRigVMDispatch_ArrayGetAtIndex::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 679–694

```
681 Если (InArgumentName == ArrayName)
683   Возвращает LOCTEXT("ArrayGetAtIndex_ArrayArgumentToolTip", "The array to retrieve an element from.")
685 Если (InArgumentName == IndexName)
687   Возвращает LOCTEXT("ArrayGetAtIndex_IndexArgumentToolTip", "The index of the element to retrieve.")
689 Если (InArgumentName == ElementName)
691   Возвращает LOCTEXT("ArrayGetAtIndex_ElementArgumentToolTip", "The element at the given index.")
693 Возвращает FText()
```

<a id="sym-729011"></a>

## FRigVMDispatch_ArraySetAtIndex::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 700 · function

```
FName FRigVMDispatch_ArraySetAtIndex::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 700–709

```
702 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, IndexName, ElementName };
707 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
708 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729012"></a>

## FRigVMDispatch_ArraySetAtIndex::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 711 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArraySetAtIndex::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 711–720

```
713 Если (CachedArgumentInfos.IsEmpty())
715   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO) )
716   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(IndexName, ERigVMPinDirection::Input) )
717   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ElementName, ERigVMPinDirection::Input) )
719 Возвращает CachedArgumentInfos
```

<a id="sym-729013"></a>

## FRigVMDispatch_ArraySetAtIndex::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 722 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArraySetAtIndex::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 722–740

```
724 Вызывает check(InArgumentName == ArrayName || InArgumentName == ElementName)
726 Если (InArgumentName == ArrayName)
728   Возвращает { {ArrayName, InTypeIndex}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {ElementName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)} }
735 Возвращает { {ArrayName, InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {ElementName, InTypeIndex} }
```

<a id="sym-729014"></a>

## FRigVMDispatch_ArraySetAtIndex::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 742 · function

```
void FRigVMDispatch_ArraySetAtIndex::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 742–755

```
744 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
745 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
746 Объявляет — const int32 Index = *(const int32*)Handles[1].GetInputData();
747 Объявляет — int32 OutIndex = Index;
748 Объявляет — const uint8* SourceMemory = Handles[2].GetInputData();
750 Если (InContext.IsValidArrayIndex(OutIndex, ArrayHelper))
752   Объявляет — uint8* TargetMemory = ArrayHelper.GetRawPtr(OutIndex);
753   Вызывает URigVMMemoryStorage::CopyProperty(ArrayProperty->Inner, TargetMemory, Handles[2].GetResolvedProperty(), SourceMemory)
```

<a id="sym-729015"></a>

## FRigVMDispatch_ArraySetAtIndex::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 759 · function

```
FText FRigVMDispatch_ArraySetAtIndex::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArraySetAtIndexToolTip", "Sets an element of an array by index.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает LOCTEXT("ArraySetAtIndexToolTip", "Sets an element of an array by index.\nModifies the input array.")
```

<a id="sym-729016"></a>

## FRigVMDispatch_ArraySetAtIndex::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 764 · function

```
FText FRigVMDispatch_ArraySetAtIndex::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 764–779

```
766 Если (InArgumentName == ArrayName)
768   Возвращает LOCTEXT("ArraySetAtIndex_ArrayArgumentToolTip", "The array to set an element for.")
770 Если (InArgumentName == IndexName)
772   Возвращает LOCTEXT("ArraySetAtIndex_IndexArgumentToolTip", "The index of the element to set.")
774 Если (InArgumentName == ElementName)
776   Возвращает LOCTEXT("ArraySetAtIndex_ElementArgumentToolTip", "The new value for element to set.")
778 Возвращает FText()
```

<a id="sym-729017"></a>

## FRigVMDispatch_ArrayAdd::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 785 · function

```
FName FRigVMDispatch_ArrayAdd::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 785–794

```
787 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, ElementName, IndexName };
792 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
793 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729018"></a>

## FRigVMDispatch_ArrayAdd::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 796 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayAdd::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 796–805

```
798 Если (CachedArgumentInfos.IsEmpty())
800   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO) )
801   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ElementName, ERigVMPinDirection::Input) )
802   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(IndexName, ERigVMPinDirection::Output) )
804 Возвращает CachedArgumentInfos
```

<a id="sym-729019"></a>

## FRigVMDispatch_ArrayAdd::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 807 · function

```
void FRigVMDispatch_ArrayAdd::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 807–824

```
809 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
810 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
811 Объявляет — const uint8* SourceMemory = Handles[1].GetInputData();
812 Объявляет — int32& Index = *(int32*)Handles[2].GetOutputData();
814 Если (InContext.IsValidArraySize(ArrayHelper.Num() + 1))
816   Записывает в Index значение ArrayHelper.AddValue()
817   Объявляет — uint8* TargetMemory = ArrayHelper.GetRawPtr(Index);
818   Вызывает URigVMMemoryStorage::CopyProperty(ArrayProperty->Inner, TargetMemory, Handles[1].GetResolvedProperty(), SourceMemory)
820 Иначе
822   Записывает в Index значение INDEX_NONE
```

<a id="sym-729020"></a>

## FRigVMDispatch_ArrayAdd::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 828 · function

```
FText FRigVMDispatch_ArrayAdd::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayAddToolTip", "Adds an element to an array and returns the new element's index.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает LOCTEXT("ArrayAddToolTip", "Adds an element to an array and returns the new element's index.\nModifies the input array.")
```

<a id="sym-729021"></a>

## FRigVMDispatch_ArrayAdd::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 833 · function

```
FText FRigVMDispatch_ArrayAdd::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 833–848

```
835 Если (InArgumentName == ArrayName)
837   Возвращает LOCTEXT("ArrayAdd_ArrayArgumentToolTip", "The array to add an element to.")
839 Если (InArgumentName == ElementName)
841   Возвращает LOCTEXT("ArrayAdd_ElementArgumentToolTip", "The element to add to the array.")
843 Если (InArgumentName == IndexName)
845   Возвращает LOCTEXT("ArrayAdd_IndexArgumentToolTip", "The index of the newly added element.")
847 Возвращает FText()
```

<a id="sym-729022"></a>

## FRigVMDispatch_ArrayInsert::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 854 · function

```
void FRigVMDispatch_ArrayInsert::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 854–875

```
856 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
857 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
858 Объявляет — int32 Index = *(int32*)Handles[1].GetOutputData();
859 Объявляет — const uint8* SourceMemory = Handles[2].GetInputData();
861 Если (InContext.IsValidArraySize(ArrayHelper.Num() + 1))
864   Если (Index < 0)
866     Записывает в Index значение ArrayHelper.Num() + Index
868   Записывает в Index значение FMath::Clamp<int32>(Index, 0, ArrayHelper.Num())
870   Вызывает ArrayHelper.InsertValues(Index, 1)
872   Объявляет — uint8* TargetMemory = ArrayHelper.GetRawPtr(Index);
873   Вызывает URigVMMemoryStorage::CopyProperty(ArrayProperty->Inner, TargetMemory, Handles[2].GetResolvedProperty(), SourceMemory)
```

<a id="sym-729023"></a>

## FRigVMDispatch_ArrayInsert::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 879 · function

```
FText FRigVMDispatch_ArrayInsert::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayInsertToolTip", "Inserts an element into an array at a given index.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает LOCTEXT("ArrayInsertToolTip", "Inserts an element into an array at a given index.\nModifies the input array.")
```

<a id="sym-729024"></a>

## FRigVMDispatch_ArrayInsert::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 884 · function

```
FText FRigVMDispatch_ArrayInsert::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 884–899

```
886 Если (InArgumentName == ArrayName)
888   Возвращает LOCTEXT("ArrayInsert_ArrayArgumentToolTip", "The array to insert an element into.")
890 Если (InArgumentName == IndexName)
892   Возвращает LOCTEXT("ArrayInsert_IndexArgumentToolTip", "The index at which to insert the element.")
894 Если (InArgumentName == ElementName)
896   Возвращает LOCTEXT("ArrayInsert_ElementArgumentToolTip", "The element to insert into the array.")
898 Возвращает FText()
```

<a id="sym-729025"></a>

## FRigVMDispatch_ArrayRemove::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 905 · function

```
FName FRigVMDispatch_ArrayRemove::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 905–913

```
907 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, IndexName };
911 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
912 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729026"></a>

## FRigVMDispatch_ArrayRemove::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 915 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayRemove::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 915–923

```
917 Если (CachedArgumentInfos.IsEmpty())
919   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO) )
920   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(IndexName, ERigVMPinDirection::Input) )
922 Возвращает CachedArgumentInfos
```

<a id="sym-729027"></a>

## FRigVMDispatch_ArrayRemove::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 925 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayRemove::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 925–933

```
927 Вызывает check(InArgumentName == ArrayName)
929 Возвращает { {ArrayName, InTypeIndex}, {IndexName, RigVMTypeUtils::TypeIndex::Int32} }
```

<a id="sym-729028"></a>

## FRigVMDispatch_ArrayRemove::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 935 · function

```
void FRigVMDispatch_ArrayRemove::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 935–946

```
937 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
938 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
939 Объявляет — const int32 Index = *(const int32*)Handles[1].GetInputData();
940 Объявляет — int32 OutIndex = Index;
942 Если (InContext.IsValidArrayIndex(OutIndex, ArrayHelper))
944   Вызывает ArrayHelper.RemoveValues(OutIndex, 1)
```

<a id="sym-729029"></a>

## FRigVMDispatch_ArrayRemove::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 950 · function

```
FText FRigVMDispatch_ArrayRemove::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayRemoveToolTip", "Removes an element from an array by index.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает LOCTEXT("ArrayRemoveToolTip", "Removes an element from an array by index.\nModifies the input array.")
```

<a id="sym-729030"></a>

## FRigVMDispatch_ArrayRemove::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 955 · function

```
FText FRigVMDispatch_ArrayRemove::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 955–966

```
957 Если (InArgumentName == ArrayName)
959   Возвращает LOCTEXT("ArrayRemove_ArrayArgumentToolTip", "The array to remove an element from.")
961 Если (InArgumentName == IndexName)
963   Возвращает LOCTEXT("ArrayRemove_IndexArgumentToolTip", "The index at which to remove the element.")
965 Возвращает FText()
```

<a id="sym-729031"></a>

## FRigVMDispatch_ArrayReverse::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 972 · function

```
void FRigVMDispatch_ArrayReverse::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 972–980

```
974 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
975 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
976 Цикл — for(int32 A=0, B=ArrayHelper.Num()-1; A<B; A++, B--)
978   Вызывает ArrayHelper.SwapValues(A, B)
```

<a id="sym-729032"></a>

## FRigVMDispatch_ArrayReverse::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 984 · function

```
FText FRigVMDispatch_ArrayReverse::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayReverseToolTip", "Reverses the order of the elements of an array.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–987

```
986 Возвращает LOCTEXT("ArrayReverseToolTip", "Reverses the order of the elements of an array.\nModifies the input array.")
```

<a id="sym-729033"></a>

## FRigVMDispatch_ArrayReverse::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 989 · function

```
FText FRigVMDispatch_ArrayReverse::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 989–996

```
991 Если (InArgumentName == ArrayName)
993   Возвращает LOCTEXT("ArrayReverse_ArrayArgumentToolTip", "The array to reverse.")
995 Возвращает FText()
```

<a id="sym-729034"></a>

## FRigVMDispatch_ArrayFind::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1002 · function

```
FName FRigVMDispatch_ArrayFind::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1002–1012

```
1004 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, ElementName, IndexName, SuccessName };
1010 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
1011 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729035"></a>

## FRigVMDispatch_ArrayFind::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1014 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayFind::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1014–1024

```
1016 Если (CachedArgumentInfos.IsEmpty())
1018   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input))
1019   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ElementName, ERigVMPinDirection::Input))
1020   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(IndexName, ERigVMPinDirection::Output))
1021   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(SuccessName, ERigVMPinDirection::Output))
1023 Возвращает CachedArgumentInfos
```

<a id="sym-729036"></a>

## FRigVMDispatch_ArrayFind::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1026 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayFind::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1026–1046

```
1028 Вызывает check(InArgumentName == ArrayName || InArgumentName == ElementName)
1030 Если (InArgumentName == ArrayName)
1032   Возвращает { {ArrayName, InTypeIndex}, {ElementName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {SuccessName, RigVMTypeUtils::TypeIndex::Bool} }
1040 Возвращает { {ArrayName, InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)}, {ElementName, InTypeIndex}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {SuccessName, RigVMTypeUtils::TypeIndex::Bool} }
```

<a id="sym-729037"></a>

## FRigVMDispatch_ArrayFind::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1048 · function

```
void FRigVMDispatch_ArrayFind::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1048–1081

```
1050 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
1051 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
1052 Объявляет — int32& Index = *(int32*)Handles[2].GetOutputData();
1053 Объявляет — bool& bSuccess = *(bool*)Handles[3].GetOutputData();
1055 Записывает в Index значение INDEX_NONE
1056 Записывает в bSuccess значение false
1058 Объявляет — const FProperty* PropertyA = Handles[1].GetResolvedProperty();
1059 Объявляет — const FProperty* PropertyB = ArrayProperty->Inner;
1061 Если (PropertyA->SameType(PropertyB))
1063   Объявляет — const uint8* MemoryA = Handles[1].GetInputData();
1065   Цикл — for(int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ElementIndex++)
1067     Объявляет — const uint8* MemoryB = ArrayHelper.GetRawPtr(ElementIndex);
1068     Если (PropertyA->Identical(MemoryA, MemoryB))
1070       Записывает в Index значение ElementIndex
1071       Записывает в bSuccess значение true
1072       Выходит из ближайшего цикла или switch — break;
1076 Иначе
1078   Объявляет — static constexpr TCHAR IncompatibleTypes[] = TEXT("Array('%s') doesn't support searching for element('%s').");
1079   Вызывает InContext.GetPublicData<>().Logf(EMessageSeverity::Error, IncompatibleTypes, *PropertyB->GetCPPType(), *PropertyA->GetCPPType())
```

<a id="sym-729038"></a>

## FRigVMDispatch_ArrayFind::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1085 · function

```
FText FRigVMDispatch_ArrayFind::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayFindToolTip", "Searches a potential element in an array and returns its index.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1088

```
1087 Возвращает LOCTEXT("ArrayFindToolTip", "Searches a potential element in an array and returns its index.")
```

<a id="sym-729039"></a>

## FRigVMDispatch_ArrayFind::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1090 · function

```
FText FRigVMDispatch_ArrayFind::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1090–1109

```
1092 Если (InArgumentName == ArrayName)
1094   Возвращает LOCTEXT("ArrayFind_ArrayArgumentToolTip", "The array to search within.")
1096 Если (InArgumentName == ElementName)
1098   Возвращает LOCTEXT("ArrayFind_ElementArgumentToolTip", "The element to look for.")
1100 Если (InArgumentName == IndexName)
1102   Возвращает LOCTEXT("ArrayFind_IndexArgumentToolTip", "The index of the found element (or -1).")
1104 Если (InArgumentName == SuccessName)
1106   Возвращает LOCTEXT("ArrayFind_SuccessArgumentToolTip", "True if the element has been found.")
1108 Возвращает FText()
```

<a id="sym-729040"></a>

## FRigVMDispatch_ArrayAppend::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1115 · function

```
FName FRigVMDispatch_ArrayAppend::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1115–1123

```
1117 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, OtherName };
1121 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
1122 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729041"></a>

## FRigVMDispatch_ArrayAppend::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1125 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayAppend::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1125–1133

```
1127 Если (CachedArgumentInfos.IsEmpty())
1129   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO))
1130   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(OtherName, ERigVMPinDirection::Input))
1132 Возвращает CachedArgumentInfos
```

<a id="sym-729042"></a>

## FRigVMDispatch_ArrayAppend::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1136 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayAppend::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1136–1144

```
1138 Вызывает check(InArgumentName == ArrayName || InArgumentName == OtherName)
1140 Возвращает { {ArrayName, InTypeIndex}, {OtherName, InTypeIndex} }
```

<a id="sym-729043"></a>

## FRigVMDispatch_ArrayAppend::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1146 · function

```
void FRigVMDispatch_ArrayAppend::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1146–1171

```
1148 Объявляет — const FArrayProperty* SourceArrayProperty = CastFieldChecked<FArrayProperty>(Handles[1].GetResolvedProperty());
1149 Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, Handles[1].GetInputData());
1151 Если (SourceArrayHelper.Num() > 0)
1153   Объявляет — const FArrayProperty* TargetArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
1154   Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, Handles[0].GetOutputData());
1156   Если (InContext.IsValidArraySize(TargetArrayHelper.Num() + SourceArrayHelper.Num()))
1158     Объявляет — const FProperty* TargetProperty = TargetArrayProperty->Inner;
1159     Объявляет — const FProperty* SourceProperty = SourceArrayProperty->Inner;
1161     Объявляет — const int32 SourceItemCount = SourceArrayHelper.Num();
1162     Объявляет — int32 TargetIndex = TargetArrayHelper.AddValues(SourceItemCount);
1163     Цикл — for(int32 SourceIndex = 0; SourceIndex < SourceItemCount; SourceIndex++, TargetIndex++)
1165       Объявляет — uint8* TargetMemory = TargetArrayHelper.GetRawPtr(TargetIndex);
1166       Объявляет — const uint8* SourceMemory = SourceArrayHelper.GetRawPtr(SourceIndex);
1167       Вызывает URigVMMemoryStorage::CopyProperty(TargetProperty, TargetMemory, SourceProperty, SourceMemory)
```

<a id="sym-729044"></a>

## FRigVMDispatch_ArrayAppend::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1175 · function

```
FText FRigVMDispatch_ArrayAppend::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayAppendToolTip", "Appends another array to the main one.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1178

```
1177 Возвращает LOCTEXT("ArrayAppendToolTip", "Appends another array to the main one.\nModifies the input array.")
```

<a id="sym-729045"></a>

## FRigVMDispatch_ArrayAppend::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1180 · function

```
FText FRigVMDispatch_ArrayAppend::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1180–1191

```
1182 Если (InArgumentName == ArrayName)
1184   Возвращает LOCTEXT("ArrayAppend_ArrayArgumentToolTip", "The array to append the other array to.")
1186 Если (InArgumentName == OtherName)
1188   Возвращает LOCTEXT("ArrayAppend_OtherArgumentToolTip", "The second array to append to the first one.")
1190 Возвращает FText()
```

<a id="sym-729046"></a>

## FRigVMDispatch_ArrayClone::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1197 · function

```
FName FRigVMDispatch_ArrayClone::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1197–1205

```
1199 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, CloneName };
1203 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
1204 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729047"></a>

## FRigVMDispatch_ArrayClone::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1207 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayClone::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1207–1215

```
1209 Если (CachedArgumentInfos.IsEmpty())
1211   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input))
1212   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(CloneName, ERigVMPinDirection::Output))
1214 Возвращает CachedArgumentInfos
```

<a id="sym-729048"></a>

## FRigVMDispatch_ArrayClone::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1217 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayClone::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1217–1225

```
1219 Вызывает check(InArgumentName == ArrayName || InArgumentName == CloneName)
1221 Возвращает { {ArrayName, InTypeIndex}, {CloneName, InTypeIndex} }
```

<a id="sym-729049"></a>

## FRigVMDispatch_ArrayClone::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1227 · function

```
void FRigVMDispatch_ArrayClone::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1227–1246

```
1229 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
1230 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
1231 Объявляет — const FArrayProperty* CloneProperty = CastFieldChecked<FArrayProperty>(Handles[1].GetProperty());
1232 Объявляет — FScriptArrayHelper CloneHelper(CloneProperty, Handles[1].GetOutputData());
1234 Вызывает CloneHelper.Resize(ArrayHelper.Num())
1235 Если (ArrayHelper.Num() > 0)
1237   Объявляет — const FProperty* TargetProperty = CloneProperty->Inner;
1238   Объявляет — const FProperty* SourceProperty = ArrayProperty->Inner;
1239   Цикл — for(int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ElementIndex++)
1241     Объявляет — uint8* TargetMemory = CloneHelper.GetRawPtr(ElementIndex);
1242     Объявляет — const uint8* SourceMemory = ArrayHelper.GetRawPtr(ElementIndex);
1243     Вызывает URigVMMemoryStorage::CopyProperty(TargetProperty, TargetMemory, SourceProperty, SourceMemory)
```

<a id="sym-729050"></a>

## FRigVMDispatch_ArrayClone::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1250 · function

```
FText FRigVMDispatch_ArrayClone::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayCloneToolTip", "Clones an array and returns a duplicate.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1253

```
1252 Возвращает LOCTEXT("ArrayCloneToolTip", "Clones an array and returns a duplicate.")
```

<a id="sym-729051"></a>

## FRigVMDispatch_ArrayClone::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1255 · function

```
FText FRigVMDispatch_ArrayClone::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1255–1266

```
1257 Если (InArgumentName == ArrayName)
1259   Возвращает LOCTEXT("ArrayClone_ArrayArgumentToolTip", "The array to clone")
1261 Если (InArgumentName == CloneName)
1263   Возвращает LOCTEXT("ArrayClone_CloneArgumentToolTip", "The duplicate of the input array.")
1265 Возвращает FText()
```

<a id="sym-729052"></a>

## FRigVMDispatch_ArrayUnion::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1272 · function

```
void FRigVMDispatch_ArrayUnion::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1272–1355

```
1274 Объявляет — const FArrayProperty* OtherProperty = CastFieldChecked<FArrayProperty>(Handles[1].GetResolvedProperty());
1275 Объявляет — FScriptArrayHelper OtherHelper(OtherProperty, Handles[1].GetInputData());
1277 Если (OtherHelper.Num() > 0)
1279   Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
1280   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
1282   Объявляет — const FProperty* ArrayElementProperty = ArrayProperty->Inner;
1283   Объявляет — const FProperty* OtherElementProperty = OtherProperty->Inner;
1285   Объявляет — const TMap<uint32, int32> HashA = GetArrayHash(ArrayHelper, ArrayProperty);
1286   Объявляет — const TMap<uint32, int32> HashB = GetArrayHash(OtherHelper, OtherProperty);
1288   Объявляет — int32 FinalCount = HashA.Num();
1289   Объявляет — TArray<int32> OtherIndicesToAdd;
1290   Вызывает OtherIndicesToAdd.Reserve(HashB.Num())
1291   Перебор — for(const TPair<uint32, int32>& Pair : HashB)
1293     Если (!HashA.Contains(Pair.Key))
1295       Операция — FinalCount++
1296       Если (!InContext.IsValidArraySize(FinalCount))
1298         Выходит из ближайшего цикла или switch — break;
1300       Вызывает OtherIndicesToAdd.Add(Pair.Value)
1305   Объявляет — const FGuardedInt32 TempStorageSize = FGuardedInt32(ArrayHelper.Num()) * ArrayElementProperty->GetSize();
1307   Если (InContext.IsValidArraySize(FinalCount) && TempStorageSize.IsValid())
1310     Объявляет — TArray<uint8, TAlignedHeapAllocator<16>> TempStorage;
1311     Объявляет — const int32 NumElementsA = ArrayHelper.Num();
1312     Вызывает TempStorage.AddZeroed(TempStorageSize.GetChecked())
1313     Объявляет — uint8* TempMemory = TempStorage.GetData();
1314     Цикл — for(int32 Index = 0; Index < NumElementsA; Index++)
1316       Вызывает ArrayElementProperty->InitializeValue(TempMemory)
1317       Вызывает ArrayElementProperty->CopyCompleteValue(TempMemory, ArrayHelper.GetRawPtr(Index))
1318       Обновляет TempMemory операцией += с ArrayElementProperty->GetSize()
1321     Вызывает ArrayHelper.Resize(0)
1323     Перебор — for(const TPair<uint32, int32>& Pair : HashA)
1325       Объявляет — const int32 AddedIndex = ArrayHelper.AddValue();
1326       Записывает в TempMemory значение TempStorage.GetData() + Pair.Value * ArrayElementProperty->GetSize()
1328       Вызывает URigVMMemoryStorage::CopyProperty( ArrayElementProperty, ArrayHelper.GetRawPtr(AddedIndex), ArrayElementProperty, TempMemory )
1336     Записывает в TempMemory значение TempStorage.GetData()
1337     Цикл — for(int32 Index = 0; Index < NumElementsA; Index++)
1339       Вызывает ArrayElementProperty->DestroyValue(TempMemory)
1340       Обновляет TempMemory операцией += с ArrayElementProperty->GetSize()
1343     Перебор — for (const int32& OtherIndex : OtherIndicesToAdd)
1345       Объявляет — const int32 AddedIndex = ArrayHelper.AddValue();
1346       Вызывает URigVMMemoryStorage::CopyProperty( ArrayElementProperty, ArrayHelper.GetRawPtr(AddedIndex), OtherElementProperty, OtherHelper.GetRawPtr(OtherIndex) )
```

<a id="sym-729053"></a>

## FRigVMDispatch_ArrayUnion::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1359 · function

```
FText FRigVMDispatch_ArrayUnion::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayUnionToolTip", "Merges two arrays while ensuring unique elements.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1359–1362

```
1361 Возвращает LOCTEXT("ArrayUnionToolTip", "Merges two arrays while ensuring unique elements.\nModifies the input array.")
```

<a id="sym-729054"></a>

## FRigVMDispatch_ArrayUnion::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1364 · function

```
FText FRigVMDispatch_ArrayUnion::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1364–1375

```
1366 Если (InArgumentName == ArrayName)
1368   Возвращает LOCTEXT("ArrayUnion_ArrayArgumentToolTip", "The array to merge the other array with.")
1370 Если (InArgumentName == OtherName)
1372   Возвращает LOCTEXT("ArrayUnion_OtherArgumentToolTip", "The second array to merge to the first one.")
1374 Возвращает FText()
```

<a id="sym-729055"></a>

## FRigVMDispatch_ArrayDifference::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1381 · function

```
FName FRigVMDispatch_ArrayDifference::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1381–1390

```
1383 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, OtherName, ResultName };
1388 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
1389 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729056"></a>

## FRigVMDispatch_ArrayDifference::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1392 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayDifference::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1392–1401

```
1394 Если (CachedArgumentInfos.IsEmpty())
1396   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input))
1397   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(OtherName, ERigVMPinDirection::Input))
1398   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ResultName, ERigVMPinDirection::Output))
1400 Возвращает CachedArgumentInfos
```

<a id="sym-729057"></a>

## FRigVMDispatch_ArrayDifference::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1403 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayDifference::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1403–1412

```
1405 Вызывает check(InArgumentName == ArrayName || InArgumentName == OtherName || InArgumentName == ResultName)
1407 Возвращает { {ArrayName, InTypeIndex}, {OtherName, InTypeIndex}, {ResultName, InTypeIndex} }
```

<a id="sym-729058"></a>

## FRigVMDispatch_ArrayDifference::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1414 · function

```
void FRigVMDispatch_ArrayDifference::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1414–1458

```
1416 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
1417 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
1418 Объявляет — const FArrayProperty* OtherProperty = CastFieldChecked<FArrayProperty>(Handles[1].GetResolvedProperty());
1419 Объявляет — FScriptArrayHelper OtherHelper(OtherProperty, Handles[1].GetInputData());
1420 Объявляет — const FArrayProperty* ResultProperty = CastFieldChecked<FArrayProperty>(Handles[2].GetProperty());
1421 Объявляет — FScriptArrayHelper ResultHelper(ResultProperty, Handles[2].GetOutputData());
1423 Объявляет — const FProperty* ArrayElementProperty = ArrayProperty->Inner;
1424 Объявляет — const FProperty* OtherElementProperty = OtherProperty->Inner;
1425 Объявляет — const FProperty* ResultElementProperty = ResultProperty->Inner;
1427 Вызывает ResultHelper.Resize(0)
1429 Объявляет — const TMap<uint32, int32> HashA = GetArrayHash(ArrayHelper, ArrayProperty);
1430 Объявляет — const TMap<uint32, int32> HashB = GetArrayHash(OtherHelper, OtherProperty);
1432 Перебор — for(const TPair<uint32, int32>& Pair : HashA)
1434   Если (!HashB.Contains(Pair.Key))
1436     Объявляет — const int32 AddedIndex = ResultHelper.AddValue();
1437     Вызывает URigVMMemoryStorage::CopyProperty( ResultElementProperty, ResultHelper.GetRawPtr(AddedIndex), ArrayElementProperty, ArrayHelper.GetRawPtr(Pair.Value) )
1445 Перебор — for(const TPair<uint32, int32>& Pair : HashB)
1447   Если (!HashA.Contains(Pair.Key))
1449     Объявляет — const int32 AddedIndex = ResultHelper.AddValue();
1450     Вызывает URigVMMemoryStorage::CopyProperty( ResultElementProperty, ResultHelper.GetRawPtr(AddedIndex), OtherElementProperty, OtherHelper.GetRawPtr(Pair.Value) )
```

<a id="sym-729059"></a>

## FRigVMDispatch_ArrayDifference::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1462 · function

```
FText FRigVMDispatch_ArrayDifference::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayDifferenceToolTip", "Creates a new array containing the difference between the two input arrays.\nDifference here means elements that are only contained in either A or B.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1465

```
1464 Возвращает LOCTEXT("ArrayDifferenceToolTip", "Creates a new array containing the difference between the two input arrays.\nDifference here means elements that are only contained in either A or B.")
```

<a id="sym-729060"></a>

## FRigVMDispatch_ArrayDifference::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1467 · function

```
FText FRigVMDispatch_ArrayDifference::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1467–1482

```
1469 Если (InArgumentName == ArrayName)
1471   Возвращает LOCTEXT("ArrayDifference_ArrayArgumentToolTip", "The first array to compare the other array with.")
1473 Если (InArgumentName == OtherName)
1475   Возвращает LOCTEXT("ArrayDifference_OtherArgumentToolTip", "The second array to compare the other array with.")
1477 Если (InArgumentName == ResultName)
1479   Возвращает LOCTEXT("ArrayDifference_ResultArgumentToolTip", "The resulting difference array.")
1481 Возвращает FText()
```

<a id="sym-729061"></a>

## FRigVMDispatch_ArrayIntersection::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1488 · function

```
void FRigVMDispatch_ArrayIntersection::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1488–1518

```
1490 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
1491 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
1492 Объявляет — const FArrayProperty* OtherProperty = CastFieldChecked<FArrayProperty>(Handles[1].GetResolvedProperty());
1493 Объявляет — FScriptArrayHelper OtherHelper(OtherProperty, Handles[1].GetInputData());
1494 Объявляет — const FArrayProperty* ResultProperty = CastFieldChecked<FArrayProperty>(Handles[2].GetProperty());
1495 Объявляет — FScriptArrayHelper ResultHelper(ResultProperty, Handles[2].GetOutputData());
1497 Объявляет — const FProperty* ArrayElementProperty = ArrayProperty->Inner;
1498 Объявляет — const FProperty* ResultElementProperty = ResultProperty->Inner;
1500 Вызывает ResultHelper.Resize(0)
1502 Объявляет — const TMap<uint32, int32> HashA = GetArrayHash(ArrayHelper, ArrayProperty);
1503 Объявляет — const TMap<uint32, int32> HashB = GetArrayHash(OtherHelper, OtherProperty);
1505 Перебор — for(const TPair<uint32, int32>& Pair : HashA)
1507   Если (HashB.Contains(Pair.Key))
1509     Объявляет — const int32 AddedIndex = ResultHelper.AddValue();
1510     Вызывает URigVMMemoryStorage::CopyProperty( ResultElementProperty, ResultHelper.GetRawPtr(AddedIndex), ArrayElementProperty, ArrayHelper.GetRawPtr(Pair.Value) )
```

<a id="sym-729062"></a>

## FRigVMDispatch_ArrayIntersection::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1522 · function

```
FText FRigVMDispatch_ArrayIntersection::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayIntersectionToolTip", "Creates a new array containing the intersection between the two input arrays.\nIntersection here means elements that are contained in both A and B.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1525

```
1524 Возвращает LOCTEXT("ArrayIntersectionToolTip", "Creates a new array containing the intersection between the two input arrays.\nIntersection here means elements that are contained in both A and B.")
```

<a id="sym-729063"></a>

## FRigVMDispatch_ArrayIntersection::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1527 · function

```
FText FRigVMDispatch_ArrayIntersection::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1527–1542

```
1529 Если (InArgumentName == ArrayName)
1531   Возвращает LOCTEXT("ArrayIntersection_ArrayArgumentToolTip", "The first array to compare the other array with.")
1533 Если (InArgumentName == OtherName)
1535   Возвращает LOCTEXT("ArrayIntersection_OtherArgumentToolTip", "The second array to compare the other array with.")
1537 Если (InArgumentName == ResultName)
1539   Возвращает LOCTEXT("ArrayIntersection_ResultArgumentToolTip", "The resulting intersecting array.")
1541 Возвращает FText()
```

<a id="sym-729064"></a>

## FRigVMDispatch_ArrayIterator::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1548 · function

```
FName FRigVMDispatch_ArrayIterator::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1548–1560

```
1550 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, ElementName, IndexName, CountName, RatioName, FRigVMStruct::ControlFlowBlockToRunName };
1558 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
1559 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729065"></a>

## FRigVMDispatch_ArrayIterator::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1562 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayIterator::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1562–1574

```
1564 Если (CachedArgumentInfos.IsEmpty())
1566   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input))
1567   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ElementName, ERigVMPinDirection::Output))
1568   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(IndexName, ERigVMPinDirection::Output))
1569   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(CountName, ERigVMPinDirection::Output))
1570   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(RatioName, ERigVMPinDirection::Output))
1571   Вызывает CachedArgumentInfos.Emplace(FRigVMStruct::ControlFlowBlockToRunName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::FName)
1573 Возвращает CachedArgumentInfos
```

<a id="sym-729066"></a>

## FRigVMDispatch_ArrayIterator::GetExecuteArguments_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1576 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMDispatch_ArrayIterator::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 1576–1587

```
1579 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(TArray<FRigVMExecuteArgument>, ExecuteArguments)
1581 Если (ExecuteArguments.IsEmpty())
1583   Записывает в ExecuteArguments значение FRigVMDispatch_ArrayBaseMutable::GetExecuteArguments_Impl(InContext)
1584   Вызывает ExecuteArguments.Emplace(FRigVMStruct::ControlFlowCompletedName, ERigVMPinDirection::Output)
1586 Возвращает ExecuteArguments
```

<a id="sym-729067"></a>

## FRigVMDispatch_ArrayIterator::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1590 · function

```
const TArray<FName> & FRigVMDispatch_ArrayIterator::GetControlFlowBlocks_Impl(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

Границы Ctags · строки 1590–1595

```
1593 Объявляет — static const TArray<FName> Blocks = {FRigVMStruct::ExecuteContextName, FRigVMStruct::ControlFlowCompletedName};
1594 Возвращает Blocks
```

<a id="sym-729068"></a>

## FRigVMDispatch_ArrayIterator::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1598 · function

```
const bool FRigVMDispatch_ArrayIterator::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Результат определяет оператор == для левого операнда InBlockName и правого операнда FRigVMStruct::ExecuteContextName.

AST · строки 1598–1601

```
1600 Возвращает InBlockName == FRigVMStruct::ExecuteContextName
```

<a id="sym-729069"></a>

## FRigVMDispatch_ArrayIterator::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1603 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayIterator::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1603–1627

```
1606 Вызывает check(InArgumentName == ArrayName || InArgumentName == ElementName)
1608 Если (InArgumentName == ArrayName)
1610   Возвращает { {ArrayName, InTypeIndex}, {ElementName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {CountName, RigVMTypeUtils::TypeIndex::Int32}, {RatioName, RigVMTypeUtils::TypeIndex::Float}, {FRigVMStruct::ControlFlowBlockToRunName, RigVMTypeUtils::TypeIndex::FName} }
1620 Возвращает { {ArrayName, InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)}, {ElementName, InTypeIndex}, {IndexName, RigVMTypeUtils::TypeIndex::Int32}, {CountName, RigVMTypeUtils::TypeIndex::Int32}, {RatioName, RigVMTypeUtils::TypeIndex::Float}, {FRigVMStruct::ControlFlowBlockToRunName, RigVMTypeUtils::TypeIndex::FName} }
```

<a id="sym-729070"></a>

## FRigVMDispatch_ArrayIterator::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1629 · function

```
void FRigVMDispatch_ArrayIterator::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 1629–1676

```
1631 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
1632 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
1633 Объявляет — int32& Index = *(int32*)Handles[2].GetOutputData();
1634 Объявляет — int32& Count = *(int32*)Handles[3].GetOutputData();
1635 Объявляет — float& Ratio = *(float*)Handles[4].GetOutputData();
1636 Объявляет — FName& Block = *(FName*)Handles[5].GetOutputData();
1638 Если (Block.IsNone())
1640   Записывает в Block значение FRigVMStruct::ExecuteContextName
1641   Записывает в Count значение ArrayHelper.Num()
1642   Записывает в Index значение -1
1642   Операция — ;
1643   Записывает в Ratio значение 0.f
1647 Объявляет — const int32 Num = ArrayHelper.Num();
1648 Если (Num != Count)
1650   Объявляет — static constexpr TCHAR InvalidSizeMessage[] = TEXT("ArrayIterator: The size of the array has changed inside the loop (initially %d, current %d).");
1651   Вызывает InContext.GetPublicData<>().Logf(EMessageSeverity::Warning, InvalidSizeMessage, Count, Num)
1654 Операция — Index++
1655 Если (Num > 1)
1657   Записывает в Ratio значение float(Index) / float(Num - 1)
1659 Иначе
1661   Записывает в Ratio значение 0.f
1664 Если (Index >= Num)
1666   Записывает в Block значение FRigVMStruct::ControlFlowCompletedName
1667   Завершает вызов без значения
1670 Если (ArrayHelper.IsValidIndex(Index))
1672   Объявляет — uint8* TargetMemory = Handles[1].GetOutputData();
1673   Объявляет — const uint8* SourceMemory = ArrayHelper.GetRawPtr(Index);
1674   Вызывает URigVMMemoryStorage::CopyProperty(Handles[1].GetProperty(), TargetMemory, ArrayProperty->Inner, SourceMemory)
```

<a id="sym-729071"></a>

## FRigVMDispatch_ArrayIterator::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1680 · function

```
FText FRigVMDispatch_ArrayIterator::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayIteratorToolTip", "Loops over the elements in an array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает LOCTEXT("ArrayIteratorToolTip", "Loops over the elements in an array.")
```

<a id="sym-729072"></a>

## FRigVMDispatch_ArrayIterator::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 1685 · function

```
FText FRigVMDispatch_ArrayIterator::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1685–1712

```
1687 Если (InArgumentName == ArrayName)
1689   Возвращает LOCTEXT("ArrayIterator_ArrayArgumentToolTip", "The array to iterate over")
1691 Если (InArgumentName == IndexName)
1693   Возвращает LOCTEXT("ArrayIterator_IndexArgumentToolTip", "The index of the current element.")
1695 Если (InArgumentName == CountName)
1697   Возвращает LOCTEXT("ArrayIterator_CountArgumentToolTip", "The count of all elements in the array.")
1699 Если (InArgumentName == ElementName)
1701   Возвращает LOCTEXT("ArrayIterator_ElementArgumentToolTip", "The current element.")
1703 Если (InArgumentName == RatioName)
1705   Возвращает LOCTEXT("ArrayIterator_RatioArgumentToolTip", "A float ratio from 0.0 (first element) to 1.0 (last element).")
1707 Если (InArgumentName == FRigVMStruct::ControlFlowCompletedName)
1709   Возвращает LOCTEXT("ArrayIterator_CompletedArgumentToolTip", "The execute block to run once the loop has completed.")
1711 Возвращает FText()
```

<a id="sym-729073"></a>

## FRigVMDispatch_CastEnumToInt::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 11 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CastEnumToInt::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 11–25

```
13 Если (CachedArgumentInfos.IsEmpty())
15   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ElementCategories = { FRigVMTemplateArgument::ETypeCategory_SingleEnumValue };
20   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Input, ElementCategories)
21   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, RigVMTypeUtils::TypeIndex::Int32)
24 Возвращает CachedArgumentInfos
```

<a id="sym-729074"></a>

## FRigVMDispatch_CastEnumToInt::GetPermutationsFromArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 27 · function

```
bool FRigVMDispatch_CastEnumToInt::GetPermutationsFromArgumentType(const FName & InArgumentName,const TRigVMTypeIndex & InTypeIndex,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & OutPermutations,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 27–38

```
29 Если (InArgumentName == ValueName)
31   Вызывает OutPermutations.Add( { { ValueName, InTypeIndex }, { ResultName, RigVMTypeUtils::TypeIndex::Int32 } })
37 Возвращает !OutPermutations.IsEmpty()
```

<a id="sym-729075"></a>

## FRigVMDispatch_CastEnumToInt::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 42 · function

```
FString FRigVMDispatch_CastEnumToInt::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат TEXT с аргументами "Cast to int". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TEXT("Cast to int")
```

<a id="sym-729076"></a>

## FRigVMDispatch_CastEnumToInt::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 47 · function

```
FText FRigVMDispatch_CastEnumToInt::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "CastEnumToIntToolTip", "Casts from enum to int". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("CastEnumToIntToolTip", "Casts from enum to int")
```

<a id="sym-729077"></a>

## FRigVMDispatch_CastEnumToInt::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 52 · function

```
FText FRigVMDispatch_CastEnumToInt::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 52–63

```
54 Если (InArgumentName == ValueName)
56   Возвращает LOCTEXT("CastEnumToIntValueToolTip", "The enum value to cast to an integer")
58 Если (InArgumentName == ResultName)
60   Возвращает LOCTEXT("CastEnumToIntResultToolTip", "The resulting integer value")
62 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729078"></a>

## FRigVMDispatch_CastEnumToInt::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 67 · function

```
void FRigVMDispatch_CastEnumToInt::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST с фрагментами · строки 67–114

```
69 Объявляет — const FProperty* ValueProperty = CastFieldChecked<FProperty>(Handles[0].GetResolvedProperty());
70 Объявляет — const FProperty* ResultProperty = CastFieldChecked<FProperty>(Handles[1].GetProperty());
71 Если (!ResultProperty || !ValueProperty)
73   Завершает вызов без значения
76 Объявляет — const uint8* ValuePtr = Handles[0].GetInputData();
77 Объявляет — int32* ResultPtr = (int32*)Handles[1].GetOutputData();
78 Если (ValuePtr == nullptr || ResultPtr == nullptr)
80   Завершает вызов без значения
83 Объявляет — const FNumericProperty* NumericProperty = nullptr;
84 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(ValueProperty))
86   Записывает в NumericProperty значение EnumProperty->GetUnderlyingProperty()
88 Иначе
88   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(ValueProperty))
90     Записывает в NumericProperty значение ByteProperty
93 Если (NumericProperty == nullptr)
95   Записывает в *ResultPtr значение 0
96   Вызывает checkNoEntry()
97   Завершает вызов без значения
99 Вызывает check(NumericProperty->IsInteger())
101 Объявляет — const int64 Value = NumericProperty->GetSignedIntPropertyValue(ValuePtr);
102 Записывает в *ResultPtr значение (int32)Value
104 Ветка препроцессора — #if WITH_EDITOR
105   Если (*ResultPtr == INDEX_NONE)
107     Объявляет — const FRigVMExecuteContext& ExecuteContext = InContext.GetPublicData<>();
108     Если (ExecuteContext.GetLog() != nullptr)
110       Вызывает ExecuteContext.Report(EMessageSeverity::Error, InContext.GetPublicData<>().GetFunctionName(), InContext.GetPublicData<>().GetInstructionIndex(), TEXT("Enum value invalid"))
```

<a id="sym-729079"></a>

## FRigVMDispatch_CastIntToEnum::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 118 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CastIntToEnum::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 118–132

```
120 Если (CachedArgumentInfos.IsEmpty())
122   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ElementCategories = { FRigVMTemplateArgument::ETypeCategory_SingleEnumValue };
127   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Int32)
128   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, ElementCategories)
131 Возвращает CachedArgumentInfos
```

<a id="sym-729080"></a>

## FRigVMDispatch_CastIntToEnum::GetPermutationsFromArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 134 · function

```
bool FRigVMDispatch_CastIntToEnum::GetPermutationsFromArgumentType(const FName & InArgumentName,const TRigVMTypeIndex & InTypeIndex,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & OutPermutations,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 134–145

```
136 Если (InArgumentName == ResultName)
138   Вызывает OutPermutations.Add( { { ValueName, RigVMTypeUtils::TypeIndex::Int32 }, { ResultName, InTypeIndex } })
144 Возвращает !OutPermutations.IsEmpty()
```

<a id="sym-729081"></a>

## FRigVMDispatch_CastIntToEnum::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 149 · function

```
FString FRigVMDispatch_CastIntToEnum::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат TEXT с аргументами "Cast to enum". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает TEXT("Cast to enum")
```

<a id="sym-729082"></a>

## FRigVMDispatch_CastIntToEnum::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 154 · function

```
FText FRigVMDispatch_CastIntToEnum::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "CastIntToEnumToolTip", "Casts from int to enum". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает LOCTEXT("CastIntToEnumToolTip", "Casts from int to enum")
```

<a id="sym-729083"></a>

## FRigVMDispatch_CastIntToEnum::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 159 · function

```
FText FRigVMDispatch_CastIntToEnum::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 159–170

```
161 Если (InArgumentName == ValueName)
163   Возвращает LOCTEXT("CastIntToEnumValueToolTip", "The integer value to cast to an enum value")
165 Если (InArgumentName == ResultName)
167   Возвращает LOCTEXT("CastIntToEnumResultToolTip", "The resulting enum value")
169 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729084"></a>

## FRigVMDispatch_CastIntToEnum::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastEnum.cpp, строка 174 · function

```
void FRigVMDispatch_CastIntToEnum::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 174–221

```
176 Объявляет — const FProperty* ValueProperty = CastFieldChecked<FProperty>(Handles[0].GetResolvedProperty());
177 Объявляет — const FProperty* ResultProperty = CastFieldChecked<FProperty>(Handles[1].GetProperty());
178 Если (!ResultProperty || !ValueProperty)
180   Завершает вызов без значения
183 Объявляет — const int32* ValuePtr = (int32*)Handles[0].GetInputData();
184 Объявляет — uint8* ResultPtr = Handles[1].GetOutputData();
185 Если (ValuePtr == nullptr || ResultPtr == nullptr)
187   Завершает вызов без значения
190 Объявляет — const FNumericProperty* NumericProperty = nullptr;
191 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(ResultProperty))
193   Записывает в NumericProperty значение EnumProperty->GetUnderlyingProperty()
195 Иначе
195   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(ResultProperty))
197     Записывает в NumericProperty значение ByteProperty
200 Если (NumericProperty == nullptr)
202   Записывает в *ResultPtr значение 0
203   Вызывает checkNoEntry()
204   Завершает вызов без значения
206 Вызывает check(NumericProperty->IsInteger())
208 Объявляет — const int64 Value = (int32)*ValuePtr;
209 Вызывает NumericProperty->SetIntPropertyValue(ResultPtr, Value)
211 Ветка препроцессора — #if WITH_EDITOR
212   Если (*ResultPtr == INDEX_NONE)
214     Объявляет — const FRigVMExecuteContext& ExecuteContext = InContext.GetPublicData<>();
215     Если (ExecuteContext.GetLog() != nullptr)
217       Вызывает ExecuteContext.Report(EMessageSeverity::Error, InContext.GetPublicData<>().GetFunctionName(), InContext.GetPublicData<>().GetInstructionIndex(), TEXT("Enum value invalid"))
```

<a id="sym-729085"></a>

## FRigVMDispatch_CastObject::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 10 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CastObject::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 10–27

```
12 Если (CachedArgumentInfos.IsEmpty())
14   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ElementCategories = { FRigVMTemplateArgument::ETypeCategory_SingleObjectValue };
19   Объявляет — TArray<FRigVMTemplateArgumentInfo> Infos;
20   Вызывает Infos.Emplace(ValueName, ERigVMPinDirection::Input, ElementCategories)
21   Вызывает Infos.Emplace(ResultName, ERigVMPinDirection::Output, INDEX_NONE)
23   Записывает в CachedArgumentInfos значение BuildArgumentListFromPrimaryArgument(Infos, ValueName, InRegistry)
26 Возвращает CachedArgumentInfos
```

<a id="sym-729086"></a>

## FRigVMDispatch_CastObject::GetPermutationsFromArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 29 · function

```
bool FRigVMDispatch_CastObject::GetPermutationsFromArgumentType(const FName & InArgumentName,const TRigVMTypeIndex & InTypeIndex,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & OutPermutations,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 29–56

```
31 Если (InArgumentName == ValueName)
33   Объявляет — const TArray<TRigVMTypeIndex>& ObjectTypes = InRegistry->GetTypesForCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue);
34   Перебор — for (const TRigVMTypeIndex& Type : ObjectTypes)
36     Вызывает OutPermutations.Add( { { ValueName, InTypeIndex }, { ResultName, Type } })
43 Иначе
43   Если (InArgumentName == ResultName)
45     Объявляет — const TArray<TRigVMTypeIndex>& ObjectTypes = InRegistry->GetTypesForCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue);
46     Перебор — for (const TRigVMTypeIndex& Type : ObjectTypes)
48       Вызывает OutPermutations.Add( { { ValueName, Type }, { ResultName, InTypeIndex } })
55 Возвращает !OutPermutations.IsEmpty()
```

<a id="sym-729087"></a>

## FRigVMDispatch_CastObject::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 60 · function

```
FString FRigVMDispatch_CastObject::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 60–85

```
62 Объявляет — const TRigVMTypeIndex* ValueTypeIndexPtr = InTypes.Find(ValueName);
63 Объявляет — const TRigVMTypeIndex* ResultTypeIndexPtr = InTypes.Find(ResultName);
65 Если (ValueTypeIndexPtr && ResultTypeIndexPtr)
67   Объявляет — const TRigVMTypeIndex& ValueTypeIndex = *ValueTypeIndexPtr;
68   Объявляет — const TRigVMTypeIndex& ResultTypeIndex = *ResultTypeIndexPtr;
69   Если (ValueTypeIndex != INDEX_NONE && ResultTypeIndex != INDEX_NONE)
71     Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
72     Если (!Registry.IsWildCardType(ValueTypeIndex) && !Registry.IsWildCardType(ResultTypeIndex))
74       Объявляет — const FRigVMTemplateArgumentType& ValueType = Registry.GetType(ValueTypeIndex);
75       Объявляет — const FRigVMTemplateArgumentType& ResultType = Registry.GetType(ResultTypeIndex);
76       Объявляет — static const FString Prefix = TEXT("Cast to ");
77       Если (ValueType.CPPTypeObject && ResultType.CPPTypeObject)
79         Возвращает Prefix + ResultType.CPPTypeObject->GetName()
84 Возвращает Super::GetNodeTitle(InTypes)
```

<a id="sym-729088"></a>

## FRigVMDispatch_CastObject::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 87 · function

```
FText FRigVMDispatch_CastObject::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 87–103

```
89 Объявляет — const TRigVMTypeIndex* ValueTypeIndexPtr = InTypes.Find(ValueName);
90 Объявляет — const TRigVMTypeIndex* ResultTypeIndexPtr = InTypes.Find(ResultName);
91 Если (ValueTypeIndexPtr && ResultTypeIndexPtr)
93   Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
94   Объявляет — const FRigVMTemplateArgumentType& ValueType = Registry.GetType(*ValueTypeIndexPtr);
95   Объявляет — const FRigVMTemplateArgumentType& ResultType = Registry.GetType(*ResultTypeIndexPtr);
96   Если (ValueType.CPPTypeObject && ValueType.CPPTypeObject->IsA<UClass>() && ResultType.CPPTypeObject && ResultType.CPPTypeObject->IsA<UClass>())
98     Возвращает FText::Format(LOCTEXT("CastToolTipFormat", "Cast from {0} to {1}"), CastChecked<UClass>(ValueType.CPPTypeObject)->GetDisplayNameText(), CastChecked<UClass>(ResultType.CPPTypeObject)->GetDisplayNameText())
102 Возвращает LOCTEXT("CastToolTip", "Casts between object types")
```

<a id="sym-729089"></a>

## FRigVMDispatch_CastObject::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 105 · function

```
FText FRigVMDispatch_CastObject::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 105–116

```
107 Если (InArgumentName == ValueName)
109   Возвращает LOCTEXT("ValueToolTip", "The object to cast to a new type")
111 Если (InArgumentName == ResultName)
113   Возвращает LOCTEXT("ResultToolTip", "The resulting cast object. This may be potentially nullptr as well if the cast was not successful.")
115 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729090"></a>

## FRigVMDispatch_CastObject::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_CastObject.cpp, строка 120 · function

```
void FRigVMDispatch_CastObject::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 120–137

```
122 Объявляет — UObject** ValueObjectPtr = (UObject**)Handles[0].GetInputData();
123 Объявляет — UObject** ResultObjectPtr = (UObject**)Handles[1].GetOutputData();
124 Объявляет — const FObjectPropertyBase* ValueObjectProperty = CastFieldChecked<FObjectPropertyBase>(Handles[0].GetResolvedProperty());
125 Объявляет — const FObjectPropertyBase* ResultObjectProperty = CastFieldChecked<FObjectPropertyBase>(Handles[1].GetProperty());
126 Если (ValueObjectPtr && ResultObjectPtr && ValueObjectProperty && ResultObjectProperty)
128   Если (*ValueObjectPtr && (*ValueObjectPtr)->GetClass()->IsChildOf(ResultObjectProperty->PropertyClass))
130     Записывает в *ResultObjectPtr значение *ValueObjectPtr
132   Иначе
134     Записывает в *ResultObjectPtr значение nullptr
```

<a id="sym-729091"></a>

## FRigVMDispatch_Constant::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 11 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_Constant::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 11–23

```
13 Если (CachedArgumentInfos.IsEmpty())
15   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> Categories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
20   Вызывает CachedArgumentInfos.Emplace(FRigVMTemplateArgumentInfo(ValueName, ERigVMPinDirection::IO, Categories))
22 Возвращает CachedArgumentInfos
```

<a id="sym-729092"></a>

## FRigVMDispatch_Constant::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 25 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_Constant::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 25–30

```
27 Возвращает { {ValueName, InTypeIndex}, }
```

<a id="sym-729093"></a>

## FRigVMDispatch_Constant::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 34 · function

```
FString FRigVMDispatch_Constant::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 34–56

```
36 Объявляет — const FString SuperNodeTitle = FRigVMDispatch_CoreBase::GetNodeTitle(InTypes);
37 Если (const TRigVMTypeIndex* TypeIndexPtr = InTypes.Find(ValueName))
39   Объявляет — const TRigVMTypeIndex& TypeIndex = *TypeIndexPtr;
40   Если (TypeIndex != INDEX_NONE)
42     Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
43     Если (!Registry.IsWildCardType(TypeIndex))
45       Объявляет — const FRigVMTemplateArgumentType& Type = Registry.GetType(TypeIndex);
46       Объявляет — static constexpr TCHAR Format[] = TEXT("%s %s");
47       Если (Type.CPPTypeObject)
49         Возвращает FString::Printf(Format, *SuperNodeTitle, *Type.CPPTypeObject->GetName())
51       Возвращает FString::Printf(Format, *SuperNodeTitle, *Type.CPPType.ToString())
55 Возвращает SuperNodeTitle
```

<a id="sym-729094"></a>

## FRigVMDispatch_Constant::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 58 · function

```
FText FRigVMDispatch_Constant::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ConstantToolTip", "Provides a constant value to the graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("ConstantToolTip", "Provides a constant value to the graph")
```

<a id="sym-729095"></a>

## FRigVMDispatch_Constant::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 63 · function

```
FText FRigVMDispatch_Constant::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 63–70

```
65 Если (InArgumentName == ValueName)
67   Возвращает LOCTEXT("ConstantValueToolTip", "The constant value defined in this node")
69 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729096"></a>

## FRigVMDispatch_Constant::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 72 · function

```
FString FRigVMDispatch_Constant::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 72–80

```
74 Если (InArgumentName == ValueName && InMetaDataKey == FRigVMStruct::ConstantMetaName)
76   Возвращает TEXT("True")
79 Возвращает FRigVMDispatch_CoreBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729097"></a>

## FRigVMDispatch_Constant::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Constant.cpp, строка 84 · function

```
void FRigVMDispatch_Constant::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 84–87

```
85 Пустое тело функции.
```

<a id="sym-729098"></a>

## FRigVMDispatch_CoreEquals::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 11 · function

```
FName FRigVMDispatch_CoreEquals::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 11–20

```
13 Объявляет — static const FLazyName ArgumentNames[] = { AName, BName, ResultName };
18 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
19 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729099"></a>

## FRigVMDispatch_CoreEquals::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 22 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CoreEquals::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 22–35

```
24 Если (CachedArgumentInfos.IsEmpty())
26   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
30   Вызывает CachedArgumentInfos.Emplace(AName, ERigVMPinDirection::Input, ValueCategories)
31   Вызывает CachedArgumentInfos.Emplace(BName, ERigVMPinDirection::Input, ValueCategories)
32   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, RigVMTypeUtils::TypeIndex::Bool)
34 Возвращает CachedArgumentInfos
```

<a id="sym-729100"></a>

## FRigVMDispatch_CoreEquals::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 37 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_CoreEquals::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 37–45

```
40 Объявляет — FRigVMTemplateTypeMap Types;
41 Вызывает Types.Add(AName, InTypeIndex)
42 Вызывает Types.Add(BName, InTypeIndex)
43 Вызывает Types.Add(ResultName, RigVMTypeUtils::TypeIndex::Bool)
44 Возвращает Types
```

<a id="sym-729101"></a>

## FRigVMDispatch_CoreEquals::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 49 · function

```
FText FRigVMDispatch_CoreEquals::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 49–64

```
51 Если (InArgumentName == AName)
53   Возвращает LOCTEXT("CoreEqualsAToolTip", "The first value to compare")
55 Если (InArgumentName == BName)
57   Возвращает LOCTEXT("CoreEqualsBToolTip", "The second value to compare")
59 Если (InArgumentName == ResultName)
61   Возвращает LOCTEXT("CoreEqualsResultToolTip", "The boolean result of the comparison")
63 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729102"></a>

## FRigVMDispatch_CoreEquals::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 68 · function

```
FRigVMFunctionPtr FRigVMDispatch_CoreEquals::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 68–119

```
70 Объявляет — const TRigVMTypeIndex TypeIndex = InTypes.FindChecked(AName);
71 Вызывает check(TypeIndex == InTypes.FindChecked(BName))
72 Вызывает check(InTypes.FindChecked(ResultName) == RigVMTypeUtils::TypeIndex::Bool)
74 Если (TypeIndex == RigVMTypeUtils::TypeIndex::Float)
76   Возвращает &FRigVMDispatch_CoreEquals::Equals<float>
78 Если (TypeIndex == RigVMTypeUtils::TypeIndex::Double)
80   Возвращает &FRigVMDispatch_CoreEquals::Equals<double>
82 Если (TypeIndex == RigVMTypeUtils::TypeIndex::Int32)
84   Возвращает &FRigVMDispatch_CoreEquals::Equals<int32>
86 Если (TypeIndex == RigVMTypeUtils::TypeIndex::FName)
88   Возвращает &FRigVMDispatch_CoreEquals::NameEquals
90 Если (TypeIndex == RigVMTypeUtils::TypeIndex::FString)
92   Возвращает &FRigVMDispatch_CoreEquals::StringEquals
94 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FVector>())
96   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FVector>
98 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FVector2D>())
100   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FVector2D>
102 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FRotator>())
104   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FRotator>
106 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FQuat>())
108   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FQuat>
110 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FTransform>())
112   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FTransform>
114 Если (TypeIndex == InRegistry->GetTypeIndex_NoLock<FLinearColor>())
116   Возвращает &FRigVMDispatch_CoreEquals::MathTypeEquals<FLinearColor>
118 Возвращает &FRigVMDispatch_CoreEquals::Execute
```

<a id="sym-729103"></a>

## FRigVMDispatch_CoreEquals::AdaptResult

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 121 · function

```
bool FRigVMDispatch_CoreEquals::AdaptResult(bool bResult,const FRigVMExtendedExecuteContext & InContext)
```

AST · строки 121–129

```
124 Если (InContext.Factory->GetScriptStruct() == FRigVMDispatch_CoreNotEquals::StaticStruct())
126   Возвращает !bResult
128 Возвращает bResult
```

<a id="sym-729104"></a>

## FRigVMDispatch_CoreEquals::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 131 · function

```
void FRigVMDispatch_CoreEquals::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 131–145

```
133 Объявляет — const FProperty* PropertyA = Handles[0].GetResolvedProperty();
134 Объявляет — const FProperty* PropertyB = Handles[1].GetResolvedProperty();
135 Вызывает check(PropertyA)
136 Вызывает check(PropertyB)
137 Вызывает check(RigVMTypeUtils::AreCompatible(PropertyA, PropertyB))
138 Вызывает check(Handles[2].IsBool())
140 Объявляет — const uint8* A = Handles[0].GetInputData();
141 Объявляет — const uint8* B = Handles[1].GetInputData();
142 Объявляет — bool& Result = *reinterpret_cast<bool*>(Handles[2].GetOutputData());
143 Записывает в Result значение PropertyA->Identical(A, B)
144 Записывает в Result значение AdaptResult(Result, InContext)
```

<a id="sym-729105"></a>

## FRigVMDispatch_CoreNotEquals::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Core.cpp, строка 149 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CoreNotEquals::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 149–162

```
151 Если (CachedArgumentInfos.IsEmpty())
153   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
157   Вызывает CachedArgumentInfos.Emplace(AName, ERigVMPinDirection::Input, ValueCategories)
158   Вызывает CachedArgumentInfos.Emplace(BName, ERigVMPinDirection::Input, ValueCategories)
159   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, RigVMTypeUtils::TypeIndex::Bool)
161 Возвращает CachedArgumentInfos
```

<a id="sym-729106"></a>

## FRigVMDispatch_If::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 10 · function

```
FName FRigVMDispatch_If::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 10–20

```
12 Объявляет — static const FLazyName ArgumentNames[] = { ConditionName, TrueName, FalseName, ResultName };
18 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
19 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729107"></a>

## FRigVMDispatch_If::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 22 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_If::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 22–37

```
24 Если (CachedArgumentInfos.IsEmpty())
26   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
31   Вызывает CachedArgumentInfos.Emplace(ConditionName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Bool)
32   Вызывает CachedArgumentInfos.Emplace(TrueName, ERigVMPinDirection::Input, ValueCategories)
33   Вызывает CachedArgumentInfos.Emplace(FalseName, ERigVMPinDirection::Input, ValueCategories)
34   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, ValueCategories)
36 Возвращает CachedArgumentInfos
```

<a id="sym-729108"></a>

## FRigVMDispatch_If::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 39 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_If::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 39–48

```
42 Объявляет — FRigVMTemplateTypeMap Types;
43 Вызывает Types.Add(ConditionName, RigVMTypeUtils::TypeIndex::Bool)
44 Вызывает Types.Add(TrueName, InTypeIndex)
45 Вызывает Types.Add(FalseName, InTypeIndex)
46 Вызывает Types.Add(ResultName, InTypeIndex)
47 Возвращает Types
```

<a id="sym-729109"></a>

## FRigVMDispatch_If::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 52 · function

```
FString FRigVMDispatch_If::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 52–62

```
54 Если (InArgumentName == TrueName || InArgumentName == FalseName)
56   Если (InMetaDataKey == FRigVMStruct::ComputeLazilyMetaName)
58     Возвращает TrueString
61 Возвращает FRigVMDispatch_CoreBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729110"></a>

## FRigVMDispatch_If::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 64 · function

```
FText FRigVMDispatch_If::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 64–83

```
66 Если (InArgumentName == ConditionName)
68   Возвращает LOCTEXT("ConditionToolTip", "The condition on which we'll decide between the True and False values")
70 Если (InArgumentName == TrueName)
72   Возвращает LOCTEXT("TrueToolTip", "The value to use if the condition is True")
74 Если (InArgumentName == FalseName)
76   Возвращает LOCTEXT("FalseToolTip", "The value to use if the condition is False")
78 Если (InArgumentName == ResultName)
80   Возвращает LOCTEXT("ResultToolTip", "The resulting value - either True or False based on the condition")
82 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729111"></a>

## FRigVMDispatch_If::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 87 · function

```
FRigVMFunctionPtr FRigVMDispatch_If::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_If::Execute и возвращает результат.

AST · строки 87–90

```
89 Возвращает &FRigVMDispatch_If::Execute
```

<a id="sym-729112"></a>

## FRigVMDispatch_If::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_If.cpp, строка 92 · function

```
void FRigVMDispatch_If::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 92–114

```
94 Объявляет — const FProperty* Property = Handles[1].GetResolvedProperty();
96 Ветка препроцессора — #if WITH_EDITOR
97   Вызывает check(Handles[0].IsBool())
100 Объявляет — const bool& Condition = *(const bool*)Handles[0].GetInputData();
102 Объявляет — FRigVMMemoryHandle& InputHandle = Condition ? Handles[1] : Handles[2];
103 Если (InputHandle.IsLazy())
105   Вызывает InputHandle.ComputeLazyValueIfNecessary(InContext, InContext.GetSliceHash())
108 Объявляет — const uint8* Input = InputHandle.GetInputData();
109 Объявляет — uint8* Result = Handles[3].GetOutputData();
111 Операция — (void)CopyProperty( Handles[3].GetProperty(), Result, InputHandle.GetResolvedProperty(), Input)
```

<a id="sym-729113"></a>

## FRigVMDispatch_MakeStruct::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 11 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_MakeStruct::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 11–23

```
13 Если (CachedArgumentInfos.IsEmpty())
15   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> Categories = { FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue };
19   Вызывает CachedArgumentInfos.Emplace(ElementsName, ERigVMPinDirection::Input, Categories)
20   Вызывает CachedArgumentInfos.Emplace(StructName, ERigVMPinDirection::Output, Categories)
22 Возвращает CachedArgumentInfos
```

<a id="sym-729114"></a>

## FRigVMDispatch_MakeStruct::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 25 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_MakeStruct::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 25–31

```
27 Возвращает { {ElementsName, InTypeIndex}, {StructName, InTypeIndex} }
```

<a id="sym-729115"></a>

## FRigVMDispatch_MakeStruct::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 35 · function

```
FString FRigVMDispatch_MakeStruct::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 35–55

```
37 Объявляет — const FString SuperNodeTitle = FRigVMDispatch_CoreBase::GetNodeTitle(InTypes);
38 Если (const TRigVMTypeIndex* StructTypePtr = InTypes.Find(StructName))
40   Объявляет — const TRigVMTypeIndex& StructType = *StructTypePtr;
41   Если (StructType != INDEX_NONE)
43     Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
44     Если (!Registry.IsWildCardType(StructType))
46       Если (UScriptStruct* Struct = Cast<UScriptStruct>(Registry.GetType(StructType).CPPTypeObject))
48         Объявляет — static constexpr TCHAR Format[] = TEXT("%s %s");
49         Возвращает FString::Printf(Format, *SuperNodeTitle, *Struct->GetName())
54 Возвращает SuperNodeTitle
```

<a id="sym-729116"></a>

## FRigVMDispatch_MakeStruct::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 57 · function

```
FText FRigVMDispatch_MakeStruct::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "MakeStructToolTip", "Composes a struct out of its elements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("MakeStructToolTip", "Composes a struct out of its elements")
```

<a id="sym-729117"></a>

## FRigVMDispatch_MakeStruct::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 62 · function

```
FString FRigVMDispatch_MakeStruct::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 62–73

```
64 Если (InArgumentName == ElementsName && InMetaDataKey == FRigVMStruct::ShowOnlySubPinsMetaName)
66   Возвращает TrueString
68 Если (InArgumentName == StructName && InMetaDataKey == FRigVMStruct::HideSubPinsMetaName)
70   Возвращает TrueString
72 Возвращает FRigVMDispatch_CoreBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729118"></a>

## FRigVMDispatch_MakeStruct::GetKeywords

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 75 · function

```
FString FRigVMDispatch_MakeStruct::GetKeywords() const
```

AST · строки 75–90

```
77 Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
78 Объявляет — FString Keywords = FRigVMDispatch_CoreBase::GetKeywords();
79 Объявляет — const TArray<TRigVMTypeIndex>& StructTypeIndices = Registry.GetTypesForCategory(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue);
80 Перебор — for(const TRigVMTypeIndex& StructTypeIndex : StructTypeIndices)
82   Объявляет — const FRigVMTemplateArgumentType& Type = Registry.GetType(StructTypeIndex);
83   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Type.CPPTypeObject))
85     Объявляет — static constexpr TCHAR Format[] = TEXT(",Make%s");
86     Обновляет Keywords операцией += с FString::Printf(Format, *ScriptStruct->GetName())
89 Возвращает Keywords
```

<a id="sym-729119"></a>

## FRigVMDispatch_MakeStruct::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 92 · function

```
FText FRigVMDispatch_MakeStruct::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 92–103

```
94 Если (InArgumentName == ElementsName)
96   Возвращает LOCTEXT("MakeStructElementsToolTip", "The elements of the structure to make")
98 Если (InArgumentName == StructName)
100   Возвращает LOCTEXT("MakeStructStructToolTip", "The created structure")
102 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729120"></a>

## FRigVMDispatch_MakeStruct::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 107 · function

```
void FRigVMDispatch_MakeStruct::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 107–115

```
109 Объявляет — const FProperty* SourceProperty = Handles[0].GetResolvedProperty();
110 Объявляет — const FProperty* TargetProperty = Handles[1].GetProperty();
111 Вызывает check(SourceProperty->SameType(TargetProperty))
112 Объявляет — const uint8* SourceMemory = Handles[0].GetInputData();
113 Объявляет — uint8* TargetMemory = Handles[1].GetOutputData();
114 Вызывает URigVMMemoryStorage::CopyProperty(TargetProperty, TargetMemory, SourceProperty, SourceMemory)
```

<a id="sym-729121"></a>

## FRigVMDispatch_BreakStruct::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 117 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_BreakStruct::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 117–129

```
119 Если (CachedArgumentInfos.IsEmpty())
121   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> Categories = { FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue };
125   Вызывает CachedArgumentInfos.Emplace(StructName, ERigVMPinDirection::Input, Categories)
126   Вызывает CachedArgumentInfos.Emplace(ElementsName, ERigVMPinDirection::Output, Categories)
128 Возвращает CachedArgumentInfos
```

<a id="sym-729122"></a>

## FRigVMDispatch_BreakStruct::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 133 · function

```
FText FRigVMDispatch_BreakStruct::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "BreakStructToolTip", "Decomposes a struct into its elements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает LOCTEXT("BreakStructToolTip", "Decomposes a struct into its elements")
```

<a id="sym-729123"></a>

## FRigVMDispatch_BreakStruct::GetKeywords

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 138 · function

```
FString FRigVMDispatch_BreakStruct::GetKeywords() const
```

AST · строки 138–153

```
140 Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
141 Объявляет — FString Keywords = FRigVMDispatch_CoreBase::GetKeywords();
142 Объявляет — const TArray<TRigVMTypeIndex>& StructTypeIndices = Registry.GetTypesForCategory(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue);
143 Перебор — for(const TRigVMTypeIndex& StructTypeIndex : StructTypeIndices)
145   Объявляет — const FRigVMTemplateArgumentType& Type = Registry.GetType(StructTypeIndex);
146   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Type.CPPTypeObject))
148     Объявляет — static constexpr TCHAR Format[] = TEXT(",Break%s");
149     Обновляет Keywords операцией += с FString::Printf(Format, *ScriptStruct->GetName())
152 Возвращает Keywords
```

<a id="sym-729124"></a>

## FRigVMDispatch_BreakStruct::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_MakeStruct.cpp, строка 155 · function

```
FText FRigVMDispatch_BreakStruct::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 155–166

```
157 Если (InArgumentName == ElementsName)
159   Возвращает LOCTEXT("BreakStructElementsToolTip", "The elements of the structure")
161 Если (InArgumentName == StructName)
163   Возвращает LOCTEXT("BreakStructStructToolTip", "The structure to break up into its elements")
165 Возвращает FRigVMDispatch_MakeStruct::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729125"></a>

## FRigVMDispatch_Print::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 11 · function

```
FName FRigVMDispatch_Print::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 11–22

```
13 Объявляет — static const FLazyName ArgumentNames[] = { PrefixName, ValueName, EnabledName, ScreenDurationName, ScreenColorName };
20 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
21 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729126"></a>

## FRigVMDispatch_Print::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 24 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_Print::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 24–40

```
26 Если (CachedArgumentInfos.IsEmpty())
28   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
33   Вызывает CachedArgumentInfos.Emplace(PrefixName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FString)
34   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Input, ValueCategories)
35   Вызывает CachedArgumentInfos.Emplace(EnabledName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Bool)
36   Вызывает CachedArgumentInfos.Emplace(ScreenDurationName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Float)
37   Вызывает CachedArgumentInfos.Emplace(ScreenColorName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<FLinearColor>())
39 Возвращает CachedArgumentInfos
```

<a id="sym-729127"></a>

## FRigVMDispatch_Print::GetExecuteArguments_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 42 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMDispatch_Print::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 42–48

```
44 Объявляет — static const TArray<FRigVMExecuteArgument> Arguments = { {TEXT("ExecuteContext"), ERigVMPinDirection::IO} };
47 Возвращает Arguments
```

<a id="sym-729128"></a>

## FRigVMDispatch_Print::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 50 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_Print::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 50–60

```
53 Объявляет — FRigVMTemplateTypeMap Types;
54 Вызывает Types.Add(PrefixName, RigVMTypeUtils::TypeIndex::FString)
55 Вызывает Types.Add(ValueName, InTypeIndex)
56 Вызывает Types.Add(EnabledName, RigVMTypeUtils::TypeIndex::Bool)
57 Вызывает Types.Add(ScreenDurationName, RigVMTypeUtils::TypeIndex::Float)
58 Вызывает Types.Add(ScreenColorName, InRegistry->GetTypeIndex_NoLock<FLinearColor>())
59 Возвращает Types
```

<a id="sym-729129"></a>

## FRigVMDispatch_Print::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 64 · function

```
FString FRigVMDispatch_Print::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 64–75

```
66 Если (InArgumentName == EnabledName)
68   Возвращает TEXT("True")
70 Если (InArgumentName == ScreenDurationName)
72   Возвращает TEXT("0.0")
74 Возвращает FRigVMDispatchFactory::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-729130"></a>

## FRigVMDispatch_Print::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 77 · function

```
FString FRigVMDispatch_Print::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 77–87

```
79 Если (InArgumentName == ScreenColorName)
81   Если (InMetaDataKey == FRigVMStruct::DetailsOnlyMetaName)
83     Возвращает TEXT("True")
86 Возвращает FRigVMDispatchFactory::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729131"></a>

## FRigVMDispatch_Print::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 89 · function

```
FText FRigVMDispatch_Print::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 89–112

```
91 Если (InArgumentName == PrefixName)
93   Возвращает LOCTEXT("PrefixToolTip", "The prefix to place at the start of the printed out message")
95 Если (InArgumentName == ValueName)
97   Возвращает LOCTEXT("ValueToolTip", "The value to print")
99 Если (InArgumentName == EnabledName)
101   Возвращает LOCTEXT("EnabledToolTip", "If False the printing of the message will be skipped")
103 Если (InArgumentName == ScreenDurationName)
105   Возвращает LOCTEXT("ScreenDurationToolTip", "The duration of the printed message to appear on the screen. Zero will show it for a single frame. Negative will not display the message.")
107 Если (InArgumentName == ScreenColorName)
109   Возвращает LOCTEXT("ScreenColorToolTip", "The color of the message on the screen")
111 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729132"></a>

## FRigVMDispatch_Print::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Print.cpp, строка 116 · function

```
void FRigVMDispatch_Print::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 116–156

```
118 Ветка препроцессора — #if WITH_EDITOR
119   Объявляет — const FProperty* ValueProperty = Handles[1].GetResolvedProperty();
120   Вызывает check(ValueProperty)
121   Вызывает check(Handles[0].IsString())
122   Вызывает check(Handles[2].IsBool())
123   Вызывает check(Handles[3].IsFloat())
124   Вызывает check(Handles[4].IsType<FLinearColor>())
126   Объявляет — const FString& Prefix = *(const FString*)Handles[0].GetInputData();
127   Объявляет — const bool bEnabled = *(const bool*)Handles[2].GetInputData();
128   Объявляет — const float& ScreenDuration = *(const float*)Handles[3].GetInputData();
129   Объявляет — const FLinearColor& ScreenColor = *(const FLinearColor*)Handles[4].GetInputData();
130   Объявляет — const uint8* Value = Handles[1].GetInputData();
132   Если (!bEnabled)
134     Завершает вызов без значения
137   Объявляет — FString String;
138   Вызывает ValueProperty->ExportText_Direct(String, Value, Value, nullptr, PPF_None, nullptr)
140   Объявляет — FString ObjectPath;
141   Если (InContext.GetVM())
143     Записывает в ObjectPath значение InContext.GetVM()->GetName()
146   Объявляет — static constexpr TCHAR LogFormat[] = TEXT("%s[%04d] %s%s");
147   Вызывает InContext.GetPublicData<>().Logf({EMessageSeverity::Info, false}, LogFormat, *ObjectPath, InContext.GetPublicData<>().GetInstructionIndex(), *Prefix, *String)
148   Объявляет — const UObject* WorldObject = (const UObject*)InContext.GetVM();
150   Если (ScreenDuration >= 0.0f && WorldObject)
152     Объявляет — static constexpr TCHAR PrintStringFormat[] = TEXT("[%04d] %s%s");
153     Вызывает UKismetSystemLibrary::PrintString(WorldObject, FString::Printf(PrintStringFormat, InContext.GetPublicData<>().GetInstructionIndex(), *Prefix, *String), true, false, ScreenColor, ScreenDuration)
```

<a id="sym-729133"></a>

## FRigVMDispatch_SelectInt32::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 11 · function

```
FName FRigVMDispatch_SelectInt32::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 11–19

```
13 Если (InOperandIndex > 0 && InOperandIndex < InTotalOperands - 1)
15   Возвращает FRigVMBranchInfo::GetFixedArrayLabel(ValuesName, *FString::FromInt(InOperandIndex - 1))
18 Возвращает InOperandIndex == 0 ? IndexName : ResultName
```

<a id="sym-729134"></a>

## FRigVMDispatch_SelectInt32::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 22 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_SelectInt32::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 22–41

```
24 Если (CachedArgumentInfos.IsEmpty())
26   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ArrayCategories = { FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue };
30   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> SingleCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
35   Вызывает CachedArgumentInfos.Emplace(IndexName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Int32)
36   Вызывает CachedArgumentInfos.Emplace(ValuesName, ERigVMPinDirection::Input, ArrayCategories)
37   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, SingleCategories)
40 Возвращает CachedArgumentInfos
```

<a id="sym-729135"></a>

## FRigVMDispatch_SelectInt32::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 43 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_SelectInt32::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 43–59

```
46 Объявляет — FRigVMTemplateTypeMap Types;
47 Вызывает Types.Add(IndexName, RigVMTypeUtils::TypeIndex::Int32)
48 Если (InArgumentName == ValuesName)
50   Вызывает Types.Add(ValuesName, InTypeIndex)
51   Вызывает Types.Add(ResultName, InRegistry->GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex))
53 Иначе
55   Вызывает Types.Add(ValuesName, InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex))
56   Вызывает Types.Add(ResultName, InTypeIndex)
58 Возвращает Types
```

<a id="sym-729136"></a>

## FRigVMDispatch_SelectInt32::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 63 · function

```
FString FRigVMDispatch_SelectInt32::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 63–77

```
65 Если (InArgumentName == ValuesName)
67   Если (InMetaDataKey == FRigVMStruct::ComputeLazilyMetaName)
69     Возвращает TrueString
71   Если (InMetaDataKey == FRigVMStruct::FixedSizeArrayMetaName)
73     Возвращает TrueString
76 Возвращает FRigVMDispatch_CoreBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729137"></a>

## FRigVMDispatch_SelectInt32::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 79 · function

```
FString FRigVMDispatch_SelectInt32::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 79–101

```
82 Если (InArgumentName == IndexName)
84   Объявляет — static const FString ZeroValue = TEXT("0");
85   Возвращает ZeroValue
87 Если (InArgumentName == ValuesName)
89   Объявляет — const TRigVMTypeIndex ElementTypeIndex = FRigVMRegistry::Get().GetBaseTypeFromArrayTypeIndex(InTypeIndex);
90   Объявляет — FString ElementDefaultValue = FRigVMDispatch_CoreBase::GetArgumentDefaultValue(InArgumentName, ElementTypeIndex);
91   Если (ElementDefaultValue.IsEmpty())
93     Объявляет — static const FString EmptyBracesString = TEXT("()");
94     Записывает в ElementDefaultValue значение EmptyBracesString
98   Возвращает RigVMStringUtils::JoinDefaultValue({ElementDefaultValue, ElementDefaultValue})
100 Возвращает FRigVMDispatch_CoreBase::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-729138"></a>

## FRigVMDispatch_SelectInt32::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 103 · function

```
FText FRigVMDispatch_SelectInt32::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 103–118

```
105 Если (InArgumentName == IndexName)
107   Возвращает LOCTEXT("IndexToolTip", "The index of the value to select")
109 Если (InArgumentName == ValuesName)
111   Возвращает LOCTEXT("ValuesToolTip", "The fixed array of values to select from")
113 Если (InArgumentName == ResultName)
115   Возвращает LOCTEXT("ResultToolTip", "The resulting selected value from the values array based on the index")
117 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729139"></a>

## FRigVMDispatch_SelectInt32::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 123 · function

```
FRigVMFunctionPtr FRigVMDispatch_SelectInt32::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_SelectInt32::Execute и возвращает результат.

AST · строки 123–126

```
125 Возвращает &FRigVMDispatch_SelectInt32::Execute
```

<a id="sym-729140"></a>

## FRigVMDispatch_SelectInt32::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Select.cpp, строка 128 · function

```
void FRigVMDispatch_SelectInt32::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 128–165

```
130 Объявляет — const FProperty* Property = Handles.Last().GetResolvedProperty();
131 Объявляет — const int32 NumCases = Handles.Num() - 2;
133 Если (NumCases < 1)
135   Объявляет — static constexpr TCHAR InvalidIndexMessage[] = TEXT("SelectInt32: No cases to select from.");
136   Вызывает InContext.GetPublicData<>().Log(EMessageSeverity::Error, InvalidIndexMessage)
137   Завершает вызов без значения
140 Ветка препроцессора — #if WITH_EDITOR
141   Вызывает check(Handles[0].IsInt32())
144 Объявляет — int32 Index = *(const int32*)Handles[0].GetInputData();
145 Если (!FMath::IsWithin(Index, 0, NumCases))
147   Объявляет — static constexpr TCHAR InvalidIndexMessage[] = TEXT("SelectInt32: Invalid index %d - num cases is %d. Falling back to index 0.");
148   Вызывает InContext.GetPublicData<>().Logf(EMessageSeverity::Warning, InvalidIndexMessage, Index, NumCases)
149   Записывает в Index значение 0
152 Объявляет — FRigVMMemoryHandle& InputHandle = Handles[1 + Index];
153 Если (InputHandle.IsLazy())
155   Вызывает InputHandle.ComputeLazyValueIfNecessary(InContext, InContext.GetSliceHash())
158 Объявляет — const uint8* Input = InputHandle.GetInputData();
159 Объявляет — uint8* Result = Handles.Last().GetOutputData();
162 Операция — (void)CopyProperty( Handles.Last().GetProperty(), Result, InputHandle.GetResolvedProperty(), Input)
```

<a id="sym-729141"></a>

## FRigVMDispatch_SwitchBase::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 12 · function

```
FName FRigVMDispatch_SwitchBase::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 12–21

```
14 Объявляет — static const FLazyName ArgumentNames[] = { IndexName, FRigVMStruct::ControlFlowBlockToRunName };
18 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
19 Вызывает check(InOperandIndex < InTotalOperands)
20 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729142"></a>

## FRigVMDispatch_SwitchInt32::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 23 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_SwitchInt32::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 23–31

```
25 Если (CachedArgumentInfos.IsEmpty())
27   Вызывает CachedArgumentInfos.Emplace(IndexName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::Int32)
28   Вызывает CachedArgumentInfos.Emplace(FRigVMStruct::ControlFlowBlockToRunName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::FName)
30 Возвращает CachedArgumentInfos
```

<a id="sym-729143"></a>

## FRigVMDispatch_SwitchBase::GetExecuteArguments_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 33 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMDispatch_SwitchBase::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 33–42

```
35 Объявляет — static const TArray<FRigVMExecuteArgument> Arguments = { {FRigVMStruct::ExecuteContextName, ERigVMPinDirection::Input}, {CasesName, ERigVMPinDirection::Output, RigVMTypeUtils::TypeIndex::ExecuteArray}, {FRigVMStruct::ControlFlowCompletedName, ERigVMPinDirection::Output} };
41 Возвращает Arguments
```

<a id="sym-729144"></a>

## FRigVMDispatch_SwitchBase::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 46 · function

```
FString FRigVMDispatch_SwitchBase::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 46–56

```
48 Если (InArgumentName == CasesName)
50   Если (InMetaDataKey == FRigVMStruct::FixedSizeArrayMetaName)
52     Возвращает TrueString
55 Возвращает FRigVMDispatch_CoreBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-729145"></a>

## FRigVMDispatch_SwitchBase::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 58 · function

```
FString FRigVMDispatch_SwitchBase::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 58–67

```
61 Если (InArgumentName == CasesName)
63   Объявляет — static const FString TwoCases = TEXT("((),())");
64   Возвращает TwoCases
66 Возвращает FRigVMDispatch_CoreBase::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-729146"></a>

## FRigVMDispatch_SwitchInt32::GetDisplayNameForArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 69 · function

```
FName FRigVMDispatch_SwitchInt32::GetDisplayNameForArgument(const FName & InArgumentName,const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 69–84

```
71 Объявляет — static const FString CasesPrefix = CasesName.ToString() + TEXT(".");
72 Объявляет — const FString ArgumentNameString = InArgumentName.ToString();
73 Если (ArgumentNameString.StartsWith(CasesPrefix))
75   Объявляет — FString Left, Right;
76   Вызывает verify(RigVMStringUtils::SplitPinPathAtEnd(ArgumentNameString, Left, Right))
77   Если (Right.IsNumeric())
79     Объявляет — const int32 CaseIndex = FCString::Atoi(*Right);
80     Возвращает GetCaseDisplayName(CaseIndex)
83 Возвращает FRigVMDispatch_CoreBase::GetDisplayNameForArgument(InArgumentName, InTypes)
```

<a id="sym-729147"></a>

## FRigVMDispatch_SwitchBase::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 86 · function

```
FText FRigVMDispatch_SwitchBase::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 86–97

```
88 Если (InArgumentName == IndexName)
90   Возвращает LOCTEXT("IndexToolTip", "The index of the case to switch to")
92 Если (InArgumentName == CasesName)
94   Возвращает LOCTEXT("CasesToolTip", "The fixed set of cases to switch to")
96 Возвращает FRigVMDispatch_CoreBase::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729148"></a>

## FRigVMDispatch_SwitchInt32::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 102 · function

```
const TArray<FName> & FRigVMDispatch_SwitchInt32::GetControlFlowBlocks_Impl(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

Границы Ctags · строки 102–137

```
104 Объявляет — static const TArray<FName> DefaultBlocks = {FRigVMStruct::ControlFlowCompletedName};
106 Если (!InContext.StringRepresentation.IsEmpty())
108   Объявляет — static const FString CasesPrefix = CasesName.ToString() + TEXT("=");
109   Объявляет — TArray<FString> NameValuePairs = RigVMStringUtils::SplitDefaultValue(InContext.StringRepresentation);
110   Перебор — for(const FString& NameValuePair : NameValuePairs)
112     Если (NameValuePair.StartsWith(CasesPrefix))
114       Объявляет — const FString Values = NameValuePair.Mid(CasesPrefix.Len());
116       Объявляет — static TMap<FString, TArray<FName>> BlockCache;
117       Если (const TArray<FName>* ExistingBlocks = BlockCache.Find(Values))
119         Возвращает *ExistingBlocks
122       Объявляет — TArray<FName>& Blocks = BlockCache.Add(Values);
124       Объявляет — const TArray<FString> CaseNames = RigVMStringUtils::SplitDefaultValue(Values);
125       Цикл — for(int32 CaseIndex = 0; CaseIndex < CaseNames.Num(); CaseIndex++)
127         Вызывает Blocks.Add(GetCaseName(CaseIndex))
130       Вызывает Blocks.Append(DefaultBlocks)
131       Возвращает Blocks
136 Возвращает DefaultBlocks
```

<a id="sym-729149"></a>

## FRigVMDispatch_SwitchInt32::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 140 · function

```
FRigVMFunctionPtr FRigVMDispatch_SwitchInt32::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_SwitchInt32::Execute и возвращает результат.

AST · строки 140–143

```
142 Возвращает &FRigVMDispatch_SwitchInt32::Execute
```

<a id="sym-729150"></a>

## FRigVMDispatch_SwitchInt32::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 145 · function

```
void FRigVMDispatch_SwitchInt32::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 145–163

```
147 Ветка препроцессора — #if WITH_EDITOR
148   Вызывает check(Handles[0].IsInt32())
149   Вызывает check(Handles[1].IsName())
152 Объявляет — const int32 Index = *reinterpret_cast<const int32*>(Handles[0].GetInputData());
153 Объявляет — FName& BlockToRun = *reinterpret_cast<FName*>(Handles[1].GetOutputData());
155 Если (BlockToRun.IsNone())
157   Записывает в BlockToRun значение GetCaseName(Index)
159 Иначе
161   Записывает в BlockToRun значение FRigVMStruct::ControlFlowCompletedName
```

<a id="sym-729151"></a>

## FRigVMDispatch_SwitchBase::GetCaseName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 165 · function

```
FName FRigVMDispatch_SwitchBase::GetCaseName(int32 InIndex)
```

AST · строки 165–178

```
167 Операция — using MapType = TMap<int32, FName>;
168 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(MapType, NamesFromInt)
170 Если (FName* Found = NamesFromInt.Find(InIndex))
172   Возвращает *Found
175 Объявляет — const FName Result = FRigVMBranchInfo::GetFixedArrayLabel(CasesName, *FString::FromInt(InIndex));
176 Вызывает NamesFromInt.Add(InIndex, Result)
177 Возвращает Result
```

<a id="sym-729152"></a>

## FRigVMDispatch_SwitchInt32::GetCaseDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 180 · function

```
FName FRigVMDispatch_SwitchInt32::GetCaseDisplayName(int32 InIndex)
```

AST · строки 180–194

```
182 Операция — using MapType = TMap<int32, FName>;
183 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(MapType, NamesFromInt)
185 Если (FName* Found = NamesFromInt.Find(InIndex))
187   Возвращает *Found
190 Объявляет — static constexpr TCHAR Format[] = TEXT("Case %d");
191 Объявляет — const FName Result = *FString::Printf(Format, InIndex);
192 Вызывает NamesFromInt.Add(InIndex, Result)
193 Возвращает Result
```

<a id="sym-729153"></a>

## FRigVMDispatch_SwitchEnum::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 197 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_SwitchEnum::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 197–209

```
199 Если (CachedArgumentInfos.IsEmpty())
201   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> EnumCategories = { FRigVMTemplateArgument::ETypeCategory_SingleEnumValue };
205   Вызывает CachedArgumentInfos.Emplace(IndexName, ERigVMPinDirection::Input, EnumCategories)
206   Вызывает CachedArgumentInfos.Emplace(FRigVMStruct::ControlFlowBlockToRunName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::FName)
208 Возвращает CachedArgumentInfos
```

<a id="sym-729154"></a>

## FRigVMDispatch_SwitchEnum::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 211 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_SwitchEnum::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 211–217

```
213 Возвращает { {IndexName, InTypeIndex}, {FRigVMStruct::ControlFlowBlockToRunName, RigVMTypeUtils::TypeIndex::FName} }
```

<a id="sym-729155"></a>

## FRigVMDispatch_SwitchEnum::GetDisplayNameForArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 221 · function

```
FName FRigVMDispatch_SwitchEnum::GetDisplayNameForArgument(const FName & InArgumentName,const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 221–245

```
223 Объявляет — static const FString CasesPrefix = CasesName.ToString() + TEXT(".");
224 Объявляет — const FString ArgumentNameString = InArgumentName.ToString();
225 Если (ArgumentNameString.StartsWith(CasesPrefix))
227   Объявляет — FString Left, Right;
228   Вызывает verify(RigVMStringUtils::SplitPinPathAtEnd(ArgumentNameString, Left, Right))
229   Если (Right.IsNumeric())
231     Объявляет — UEnum* Enum = nullptr;
232     Если (const TRigVMTypeIndex* IndexType = InTypes.Find(IndexName))
234       Объявляет — FRigVMTemplateArgumentType Type = FRigVMRegistry::Get().GetType(*IndexType);
235       Если (UEnum* TypeEnum = Cast<UEnum>(Type.CPPTypeObject))
237         Записывает в Enum значение TypeEnum
240     Объявляет — const int32 CaseIndex = FCString::Atoi(*Right);
241     Возвращает GetCaseDisplayName(CaseIndex, Enum)
244 Возвращает FRigVMDispatch_CoreBase::GetDisplayNameForArgument(InArgumentName, InTypes)
```

<a id="sym-729156"></a>

## FRigVMDispatch_SwitchEnum::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 250 · function

```
const TArray<FName> & FRigVMDispatch_SwitchEnum::GetControlFlowBlocks_Impl(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

Границы Ctags · строки 250–288

```
252 Объявляет — static const TArray<FName> DefaultBlocks = {FRigVMStruct::ControlFlowCompletedName};
254 Объявляет — UEnum* Enum = nullptr;
255 Если (const TRigVMTypeIndex* IndexTypeIndex = InTypeMap.Find(IndexName))
257   Объявляет — const FRigVMTemplateArgumentType& IndexType = FRigVMRegistry::Get().GetType(*IndexTypeIndex);
258   Если (UEnum* IndexEnum = Cast<UEnum>(IndexType.CPPTypeObject))
260     Записывает в Enum значение IndexEnum
264 Если (Enum)
266   Объявляет — static TMap<FString, TArray<FName>> BlockCache;
267   Если (const TArray<FName>* ExistingBlocks = BlockCache.Find(Enum->GetName()))
269     Возвращает *ExistingBlocks
271   Объявляет — TArray<FName>& Blocks = BlockCache.Add(Enum->GetName());
273   Объявляет — const int32 NumCases = Enum->NumEnums() - 1;
274   Цикл — for (int32 i=0; i<NumCases; ++i)
276     Если (Enum->HasMetaData(TEXT("Hidden"), i))
278       Переходит к следующей итерации — continue;
281     Вызывает Blocks.Add(GetCaseName(i))
283   Вызывает Blocks.Append(DefaultBlocks)
284   Возвращает Blocks
287 Возвращает DefaultBlocks
```

<a id="sym-729157"></a>

## FRigVMDispatch_SwitchEnum::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 291 · function

```
FRigVMFunctionPtr FRigVMDispatch_SwitchEnum::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_SwitchEnum::Execute и возвращает результат.

AST · строки 291–294

```
293 Возвращает &FRigVMDispatch_SwitchEnum::Execute
```

<a id="sym-729158"></a>

## FRigVMDispatch_SwitchEnum::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 296 · function

```
void FRigVMDispatch_SwitchEnum::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 296–337

```
298 Ветка препроцессора — #if WITH_EDITOR
299   Вызывает check(CastField<FEnumProperty>(Handles[0].GetProperty()) || CastField<FByteProperty>(Handles[0].GetProperty()))
300   Вызывает check(Handles[1].IsName())
303 Объявляет — int32 Index = INDEX_NONE;
305 Объявляет — const FNumericProperty* NumericProperty = nullptr;
306 Объявляет — const FProperty* IndexProperty = Handles[0].GetProperty();
307 Объявляет — UEnum* Enum = nullptr;
308 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(IndexProperty))
310   Записывает в Enum значение EnumProperty->GetEnum()
311   Записывает в NumericProperty значение EnumProperty->GetUnderlyingProperty()
313 Иначе
313   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(IndexProperty))
315     Записывает в Enum значение ByteProperty->GetIntPropertyEnum()
316     Записывает в NumericProperty значение ByteProperty
318 Вызывает check(NumericProperty && NumericProperty->IsInteger())
319 Вызывает check(Enum)
321 Объявляет — const uint8* ValuePtr = Handles[0].GetInputData();
322 Объявляет — const int64 Value = NumericProperty->GetSignedIntPropertyValue(ValuePtr);
324 Записывает в Index значение Enum->GetIndexByValue(Value)
327 Объявляет — FName& BlockToRun = *reinterpret_cast<FName*>(Handles[1].GetOutputData());
329 Если (BlockToRun.IsNone() && Index != INDEX_NONE)
331   Записывает в BlockToRun значение GetCaseName(Index)
333 Иначе
335   Записывает в BlockToRun значение FRigVMStruct::ControlFlowCompletedName
```

<a id="sym-729159"></a>

## FRigVMDispatch_SwitchEnum::GetCaseDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Switch.cpp, строка 340 · function

```
FName FRigVMDispatch_SwitchEnum::GetCaseDisplayName(int32 InIndex,const UEnum * InEnum)
```

AST · строки 340–353

```
342 Операция — using MapType = TMap<int32, FName>;
343 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(MapType, NamesFromInt)
345 Объявляет — FName Result = NAME_None;
346 Если (InEnum)
350   Записывает в Result значение *InEnum->GetDisplayNameTextByIndex(InIndex).ToString()
352 Возвращает Result
```

<a id="sym-729160"></a>

## FRigVMFunction_ControlFlowBranch_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_ControlFlow.cpp, строка 8 · function

```
FRigVMFunction_ControlFlowBranch_Execute()
```

AST · строки 8–27

```
10 Если (BlockToRun.IsNone())
12   Если (Condition)
14     Объявляет — static const FLazyName TrueName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowBranch, True));
15     Записывает в BlockToRun значение TrueName
17   Иначе
19     Объявляет — static const FLazyName FalseName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowBranch, False));
20     Записывает в BlockToRun значение FalseName
23 Иначе
25   Записывает в BlockToRun значение FRigVMStruct::ControlFlowCompletedName
```

<a id="sym-729161"></a>

## FRigVMFunction_ControlFlowRunOnce_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_ControlFlow.cpp, строка 29 · function

```
FRigVMFunction_ControlFlowRunOnce_Execute()
```

AST · строки 29–42

```
31 Если (BlockToRun.IsNone())
33   Если (!HasRun)
35     Объявляет — static const FLazyName OnceName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowRunOnce, Once));
36     Записывает в BlockToRun значение OnceName.Resolve()
37     Записывает в HasRun значение true
38     Завершает вызов без значения
41 Записывает в BlockToRun значение FRigVMStruct::ControlFlowCompletedName
```

<a id="sym-729162"></a>

## FRigVMFunction_ControlFlowTimer_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_ControlFlow.cpp, строка 44 · function

```
FRigVMFunction_ControlFlowTimer_Execute()
```

AST · строки 44–83

```
46 Объявляет — static const FLazyName JustStartedName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowTimer, JustStarted));
47 Объявляет — static const FLazyName IsRunningName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowTimer, IsRunning));
48 Объявляет — static const FLazyName JustFinishedName(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowTimer, JustFinished));
50 Если (BlockToRun.IsNone())
52   Вызывает FRigVMFunction_TimerValue::StaticExecute(ExecuteContext, Reset, Speed, Duration, Repeats, bJustStarted, bIsRunning, bJustFinished, Time, Ratio, AccumulatedValue, bIsInitialized)
54   Если (bJustStarted)
56     Записывает в BlockToRun значение JustStartedName
57     Завершает вызов без значения
59   Если (bIsRunning)
61     Записывает в BlockToRun значение IsRunningName
62     Завершает вызов без значения
64   Если (bJustFinished)
66     Записывает в BlockToRun значение JustFinishedName
67     Завершает вызов без значения
71 Если (BlockToRun == JustStartedName && bIsRunning)
73   Записывает в BlockToRun значение IsRunningName
74   Завершает вызов без значения
76 Если (BlockToRun == IsRunningName && bJustFinished)
78   Записывает в BlockToRun значение JustFinishedName
79   Завершает вызов без значения
82 Записывает в BlockToRun значение FRigVMStruct::ControlFlowCompletedName
```

<a id="sym-729163"></a>

## FRigVMFunction_NameConcat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 11 · function

```
FRigVMFunction_NameConcat_Execute()
```

AST · строки 11–16

```
13 Вызывает check(ExecuteContext.GetNameCache())
15 Записывает в Result значение ExecuteContext.GetNameCache()->Concat(A, B)
```

<a id="sym-729164"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 20 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_NameConcat)
```

AST · строки 20–41

```
22 Объявляет — const FName Control(TEXT("Control"));
23 Объявляет — const FName Rig(TEXT("Rig"));
24 Объявляет — const FName ControlRig(TEXT("ControlRig"));
26 Записывает в Unit.A значение Control
27 Записывает в Unit.B значение Rig
28 Вызывает Execute()
29 Вызывает AddErrorIfFalse(Unit.Result == ControlRig, TEXT("unexpected name concat result"))
31 Записывает в Unit.A значение Control
32 Записывает в Unit.B значение NAME_None
33 Вызывает Execute()
34 Вызывает AddErrorIfFalse(Unit.Result == Control, TEXT("unexpected name concat result"))
36 Записывает в Unit.A значение NAME_None
37 Записывает в Unit.B значение Rig
38 Вызывает Execute()
39 Вызывает AddErrorIfFalse(Unit.Result == Rig, TEXT("unexpected name concat result"))
40 Возвращает true
```

<a id="sym-729165"></a>

## FRigVMFunction_NameTruncate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 45 · function

```
FRigVMFunction_NameTruncate_Execute()
```

AST · строки 45–67

```
47 Вызывает check(ExecuteContext.GetNameCache())
49 Записывает в Remainder значение Name
50 Записывает в Chopped значение NAME_None
52 Если (Name.IsNone() || Count <= 0)
54   Завершает вызов без значения
57 Если (FromEnd)
59   Записывает в Remainder значение ExecuteContext.GetNameCache()->LeftChop(Name, Count)
60   Записывает в Chopped значение ExecuteContext.GetNameCache()->Right(Name, Count)
62 Иначе
64   Записывает в Remainder значение ExecuteContext.GetNameCache()->RightChop(Name, Count)
65   Записывает в Chopped значение ExecuteContext.GetNameCache()->Left(Name, Count)
```

<a id="sym-729166"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 71 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_NameTruncate)
```

AST · строки 71–114

```
73 Объявляет — const FName Control(TEXT("Control"));
74 Объявляет — const FName Rig(TEXT("Rig"));
75 Объявляет — const FName ControlRig(TEXT("ControlRig"));
76 Объявляет — const FName Con(TEXT("Con"));
77 Объявляет — const FName trolRig(TEXT("trolRig"));
79 Записывает в Unit.Name значение ControlRig
80 Записывает в Unit.Count значение 3
81 Записывает в Unit.FromEnd значение true
82 Вызывает Execute()
83 Вызывает AddErrorIfFalse(Unit.Chopped == Rig, *FString::Printf(TEXT("unexpected name truncate result 1 '%s'"), *Unit.Chopped.ToString()))
84 Вызывает AddErrorIfFalse(Unit.Remainder == Control, *FString::Printf(TEXT("unexpected name truncate result 2 '%s'"), *Unit.Remainder.ToString()))
86 Записывает в Unit.Name значение ControlRig
87 Записывает в Unit.Count значение 7
88 Записывает в Unit.FromEnd значение false
89 Вызывает Execute()
90 Вызывает AddErrorIfFalse(Unit.Chopped == Control, *FString::Printf(TEXT("unexpected name truncate result 3 '%s'"), *Unit.Chopped.ToString()))
91 Вызывает AddErrorIfFalse(Unit.Remainder == Rig, *FString::Printf(TEXT("unexpected name truncate result 4 '%s'"), *Unit.Remainder.ToString()))
93 Записывает в Unit.Name значение ControlRig
94 Записывает в Unit.Count значение 3
95 Записывает в Unit.FromEnd значение false
96 Вызывает Execute()
97 Вызывает AddErrorIfFalse(Unit.Chopped == Con, *FString::Printf(TEXT("unexpected name truncate result 5 '%s'"), *Unit.Chopped.ToString()))
98 Вызывает AddErrorIfFalse(Unit.Remainder == trolRig, *FString::Printf(TEXT("unexpected name truncate result 6 '%s'"), *Unit.Remainder.ToString()))
100 Записывает в Unit.Name значение ControlRig
101 Записывает в Unit.Count значение 0
102 Записывает в Unit.FromEnd значение false
103 Вызывает Execute()
104 Вызывает AddErrorIfFalse(Unit.Chopped == NAME_None, *FString::Printf(TEXT("unexpected name truncate result 7 '%s'"), *Unit.Chopped.ToString()))
105 Вызывает AddErrorIfFalse(Unit.Remainder == ControlRig, *FString::Printf(TEXT("unexpected name truncate result 8 '%s'"), *Unit.Remainder.ToString()))
107 Записывает в Unit.Name значение NAME_None
108 Записывает в Unit.Count значение 6
109 Записывает в Unit.FromEnd значение false
110 Вызывает Execute()
111 Вызывает AddErrorIfFalse(Unit.Chopped == NAME_None, *FString::Printf(TEXT("unexpected name truncate result 9 '%s'"), *Unit.Chopped.ToString()))
112 Вызывает AddErrorIfFalse(Unit.Remainder == NAME_None, *FString::Printf(TEXT("unexpected name truncate result 10 '%s'"), *Unit.Remainder.ToString()))
113 Возвращает true
```

<a id="sym-729167"></a>

## FRigVMFunction_NameReplace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 117 · function

```
FRigVMFunction_NameReplace_Execute()
```

AST · строки 117–122

```
119 Вызывает check(ExecuteContext.GetNameCache())
121 Записывает в Result значение ExecuteContext.GetNameCache()->Replace(Name, Old, New, ESearchCase::IgnoreCase)
```

<a id="sym-729168"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 126 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_NameReplace)
```

AST · строки 126–160

```
128 Объявляет — const FName Control(TEXT("Control"));
129 Объявляет — const FName Rig(TEXT("Rig"));
130 Объявляет — const FName ControlRig(TEXT("ControlRig"));
131 Объявляет — const FName Foo(TEXT("Foo"));
132 Объявляет — const FName FooRig(TEXT("FooRig"));
133 Объявляет — const FName ControlFoo(TEXT("ControlFoo"));
135 Записывает в Unit.Name значение ControlRig
136 Записывает в Unit.Old значение Control
137 Записывает в Unit.New значение Foo
138 Вызывает Execute()
139 Вызывает AddErrorIfFalse(Unit.Result == FooRig, TEXT("unexpected name replace result"))
141 Записывает в Unit.Name значение ControlRig
142 Записывает в Unit.Old значение Rig
143 Записывает в Unit.New значение Foo
144 Вызывает Execute()
145 Вызывает AddErrorIfFalse(Unit.Result == ControlFoo, TEXT("unexpected name replace result"))
147 Записывает в Unit.Name значение ControlRig
148 Записывает в Unit.Old значение NAME_None
149 Записывает в Unit.New значение Foo
150 Вызывает Execute()
151 Вызывает AddErrorIfFalse(Unit.Result == ControlRig, TEXT("unexpected name replace result"))
153 Записывает в Unit.Name значение ControlRig
154 Записывает в Unit.Old значение Control
155 Записывает в Unit.New значение NAME_None
156 Вызывает Execute()
157 Вызывает AddErrorIfFalse(Unit.Result == Rig, TEXT("unexpected name replace result"))
159 Возвращает true
```

<a id="sym-729169"></a>

## FRigVMFunction_EndsWith_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 163 · function

```
FRigVMFunction_EndsWith_Execute()
```

AST · строки 163–168

```
165 Вызывает check(ExecuteContext.GetNameCache())
167 Записывает в Result значение ExecuteContext.GetNameCache()->EndsWith(Name, Ending, ESearchCase::IgnoreCase)
```

<a id="sym-729170"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 172 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_EndsWith)
```

AST · строки 172–189

```
174 Объявляет — const FName Control(TEXT("Control"));
175 Объявляет — const FName Rig(TEXT("Rig"));
176 Объявляет — const FName ControlRig(TEXT("ControlRig"));
178 Записывает в Unit.Name значение ControlRig
179 Записывает в Unit.Ending значение Control
180 Вызывает Execute()
181 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected name endswith result"))
183 Записывает в Unit.Name значение ControlRig
184 Записывает в Unit.Ending значение Rig
185 Вызывает Execute()
186 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected name endswith result"))
188 Возвращает true
```

<a id="sym-729171"></a>

## FRigVMFunction_StartsWith_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 193 · function

```
FRigVMFunction_StartsWith_Execute()
```

AST · строки 193–198

```
195 Вызывает check(ExecuteContext.GetNameCache())
197 Записывает в Result значение ExecuteContext.GetNameCache()->StartsWith(Name, Start, ESearchCase::IgnoreCase)
```

<a id="sym-729172"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 202 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_StartsWith)
```

AST · строки 202–219

```
204 Объявляет — const FName Control(TEXT("Control"));
205 Объявляет — const FName Rig(TEXT("Rig"));
206 Объявляет — const FName ControlRig(TEXT("ControlRig"));
208 Записывает в Unit.Name значение ControlRig
209 Записывает в Unit.Start значение Control
210 Вызывает Execute()
211 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected name startswith result"))
213 Записывает в Unit.Name значение ControlRig
214 Записывает в Unit.Start значение Rig
215 Вызывает Execute()
216 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected name startswith result"))
218 Возвращает true
```

<a id="sym-729173"></a>

## FRigVMFunction_Contains_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 222 · function

```
FRigVMFunction_Contains_Execute()
```

AST · строки 222–227

```
224 Вызывает check(ExecuteContext.GetNameCache())
226 Записывает в Result значение ExecuteContext.GetNameCache()->Contains(Name, Search, ESearchCase::IgnoreCase)
```

<a id="sym-729174"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 231 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_Contains)
```

AST · строки 231–254

```
233 Объявляет — const FName Control(TEXT("Control"));
234 Объявляет — const FName Rig(TEXT("Rig"));
235 Объявляет — const FName Foo(TEXT("Foo"));
236 Объявляет — const FName ControlRig(TEXT("ControlRig"));
238 Записывает в Unit.Name значение ControlRig
239 Записывает в Unit.Search значение Control
240 Вызывает Execute()
241 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected name contains result"))
243 Записывает в Unit.Name значение ControlRig
244 Записывает в Unit.Search значение Rig
245 Вызывает Execute()
246 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected name contains result"))
248 Записывает в Unit.Name значение ControlRig
249 Записывает в Unit.Search значение Foo
250 Вызывает Execute()
251 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected name contains result"))
253 Возвращает true
```

<a id="sym-729175"></a>

## FRigVMFunction_IsNone_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 257 · function

```
FRigVMFunction_IsNone_Execute()
```

AST · строки 257–260

```
259 Записывает в Result значение Name.IsNone()
```

<a id="sym-729176"></a>

## FRigVMFunction_IsNameValid_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 262 · function

```
FRigVMFunction_IsNameValid_Execute()
```

AST · строки 262–265

```
264 Записывает в Result значение !Value.IsNone()
```

<a id="sym-729177"></a>

## FRigVMFunction_GetNameNumericSuffix_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_Name.cpp, строка 267 · function

```
FRigVMFunction_GetNameNumericSuffix_Execute()
```

AST · строки 267–291

```
269 Записывает в Suffix значение INDEX_NONE
270 Записывает в Success значение false
272 Если (Name.IsNone())
274   Завершает вызов без значения
277 Если (Name.GetNumber() != NAME_NO_NUMBER_INTERNAL)
279   Записывает в Suffix значение NAME_INTERNAL_TO_EXTERNAL(Name.GetNumber())
280   Записывает в Success значение true
281   Завершает вызов без значения
284 Вызывает FRigVMFunction_StringToInteger::StaticExecute( ExecuteContext, Name.ToString(), true, // chop left false, // chop right Suffix, Success)
```

<a id="sym-729178"></a>

## FRigVMFunction_StringConcat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 11 · function

```
FRigVMFunction_StringConcat_Execute()
```

AST · строки 11–14

```
13 Записывает в Result значение A + B
```

<a id="sym-729179"></a>

## FRigVMFunction_StringTruncate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 16 · function

```
FRigVMFunction_StringTruncate_Execute()
```

AST · строки 16–36

```
18 Записывает в Remainder значение Name
19 Записывает в Chopped значение FString()
21 Если (Name.IsEmpty() || Count <= 0)
23   Завершает вызов без значения
26 Если (FromEnd)
28   Записывает в Remainder значение Name.LeftChop(Count)
29   Записывает в Chopped значение Name.Right(Count)
31 Иначе
33   Записывает в Remainder значение Name.RightChop(Count)
34   Записывает в Chopped значение Name.Left(Count)
```

<a id="sym-729180"></a>

## FRigVMFunction_StringReplace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 38 · function

```
FRigVMFunction_StringReplace_Execute()
```

AST · строки 38–41

```
40 Записывает в Result значение Name.Replace(*Old, *New, ESearchCase::CaseSensitive)
```

<a id="sym-729181"></a>

## FRigVMFunction_StringEndsWith_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 43 · function

```
FRigVMFunction_StringEndsWith_Execute()
```

AST · строки 43–46

```
45 Записывает в Result значение Name.EndsWith(Ending, ESearchCase::CaseSensitive)
```

<a id="sym-729182"></a>

## FRigVMFunction_StringStartsWith_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 48 · function

```
FRigVMFunction_StringStartsWith_Execute()
```

AST · строки 48–51

```
50 Записывает в Result значение Name.StartsWith(Start, ESearchCase::CaseSensitive)
```

<a id="sym-729183"></a>

## FRigVMFunction_StringContains_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 53 · function

```
FRigVMFunction_StringContains_Execute()
```

AST · строки 53–56

```
55 Записывает в Result значение Name.Contains(Search, ESearchCase::CaseSensitive)
```

<a id="sym-729184"></a>

## FRigVMFunction_StringLength_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 58 · function

```
FRigVMFunction_StringLength_Execute()
```

AST · строки 58–61

```
60 Записывает в Length значение Value.Len()
```

<a id="sym-729185"></a>

## FRigVMFunction_StringTrimWhitespace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 63 · function

```
FRigVMFunction_StringTrimWhitespace_Execute()
```

AST · строки 63–67

```
65 Записывает в Result значение Value
66 Вызывает Result.TrimStartAndEndInline()
```

<a id="sym-729186"></a>

## FRigVMFunction_StringToUppercase_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 69 · function

```
FRigVMFunction_StringToUppercase_Execute()
```

AST · строки 69–72

```
71 Записывает в Result значение Value.ToUpper()
```

<a id="sym-729187"></a>

## FRigVMFunction_StringToLowercase_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 74 · function

```
FRigVMFunction_StringToLowercase_Execute()
```

AST · строки 74–77

```
76 Записывает в Result значение Value.ToLower()
```

<a id="sym-729188"></a>

## FRigVMFunction_StringReverse_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 79 · function

```
FRigVMFunction_StringReverse_Execute()
```

AST · строки 79–82

```
81 Записывает в Reverse значение Value.Reverse()
```

<a id="sym-729189"></a>

## FRigVMFunction_StringLeft_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 84 · function

```
FRigVMFunction_StringLeft_Execute()
```

AST · строки 84–87

```
86 Записывает в Result значение Value.Left(Count)
```

<a id="sym-729190"></a>

## FRigVMFunction_StringRight_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 89 · function

```
FRigVMFunction_StringRight_Execute()
```

AST · строки 89–92

```
91 Записывает в Result значение Value.Right(Count)
```

<a id="sym-729191"></a>

## FRigVMFunction_StringMiddle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 94 · function

```
FRigVMFunction_StringMiddle_Execute()
```

AST · строки 94–104

```
96 Если (Count < 0)
98   Записывает в Result значение Value.Mid(Start)
100 Иначе
102   Записывает в Result значение Value.Mid(Start, Count)
```

<a id="sym-729192"></a>

## FRigVMFunction_StringFind_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 106 · function

```
FRigVMFunction_StringFind_Execute()
```

AST · строки 106–116

```
108 Записывает в Index значение INDEX_NONE
110 Если (!Value.IsEmpty() && !Search.IsEmpty())
112   Записывает в Index значение Value.Find(Search, ESearchCase::CaseSensitive)
115 Записывает в Found значение Index != INDEX_NONE
```

<a id="sym-729193"></a>

## FRigVMFunction_StringSplit_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 118 · function

```
FRigVMFunction_StringSplit_Execute()
```

AST · строки 118–143

```
120 Вызывает Result.Reset()
121 Если (!Value.IsEmpty())
123   Если (Separator.IsEmpty())
125     Вызывает UE_RIGVMSTRUCT_REPORT_ERROR(TEXT("Separator is empty."))
126     Завершает вызов без значения
129   Объявляет — FString ValueRemaining = Value;
130   Объявляет — FString Left, Right;
131   Цикл с условием — while(ValueRemaining.Split(Separator, &Left, &Right, ESearchCase::CaseSensitive, ESearchDir::FromStart))
133     Вызывает Result.Add(Left)
134     Вызывает Left.Empty()
135     Записывает в ValueRemaining значение Right
138   Если (!Right.IsEmpty())
140     Вызывает Result.Add(Right)
```

<a id="sym-729194"></a>

## FRigVMFunction_StringJoin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 145 · function

```
FRigVMFunction_StringJoin_Execute()
```

AST · строки 145–152

```
147 Вызывает Result.Reset()
148 Если (!Values.IsEmpty())
150   Записывает в Result значение RigVMStringUtils::JoinStringsConst(Values, *Separator)
```

<a id="sym-729195"></a>

## FRigVMFunction_StringPadInteger_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 154 · function

```
FRigVMFunction_StringPadInteger_Execute()
```

AST · строки 154–164

```
156 Если (Digits >= 2 && Digits <= 16)
158   Записывает в Result значение FString::Printf(TEXT("%0*d"), Digits, Value)
160 Иначе
162   Записывает в Result значение FString::FormatAsNumber(Value)
```

<a id="sym-729196"></a>

## FRigVMFunction_StringToInteger_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 166 · function

```
FRigVMFunction_StringToInteger_Execute()
```

AST · строки 166–244

```
168 Записывает в Success значение false
169 Записывает в Result значение INDEX_NONE
171 Объявляет — FStringView View(Value);
173 Объявляет — auto IsValidChar = [](int32 InIndex, const TCHAR& InChar) { return FChar::IsDigit(InChar) || (InIndex == 0 && InChar == '-'); };
178 Если (ChopLeft)
180   Цикл — for (int32 Index = View.Len() - 1; Index >= 0; --Index)
182     Объявляет — const TCHAR& C = View[Index];
183     Если (!IsValidChar(Index, C))
185       Вызывает View.MidInline(Index+1)
186       Выходит из ближайшего цикла или switch — break;
191 Если (ChopRight)
193   Цикл — for (int32 Index = 0; Index < View.Len(); ++Index)
195     Объявляет — const TCHAR& C = View[Index];
196     Если (!IsValidChar(Index, C))
198       Вызывает View.LeftInline(Index)
199       Выходит из ближайшего цикла или switch — break;
203   Цикл с условием — while (!View.IsEmpty())
205     Объявляет — const int32 Index = View.Len()-1;
206     Объявляет — const TCHAR& C = View[Index];
207     Если (IsValidChar(Index, C))
209       Выходит из ближайшего цикла или switch — break;
211     Вызывает View.LeftChopInline(1)
215 Если (View.IsEmpty())
217   Завершает вызов без значения
220 Цикл — for (int32 i = 0; i < View.Len(); ++i)
222   Объявляет — const TCHAR& C = View[i];
223   Если (!IsValidChar(i, C))
225     Ветка препроцессора — #if WITH_EDITOR
226       Если (ExecuteContext.GetLog() != nullptr)
228         Вызывает ExecuteContext.Report(EMessageSeverity::Error, ExecuteContext.GetFunctionName(), ExecuteContext.GetInstructionIndex(), TEXT("String contains non-digit characters."))
231     Завершает вызов без значения
235 Если (View.Len() == Value.Len())
237   Записывает в Result значение FCString::Atoi(*Value)
239 Иначе
241   Записывает в Result значение FCString::Atoi(*FString(View))
243 Записывает в Success значение true
```

<a id="sym-729197"></a>

## FRigVMFunction_StringToInteger_Execute::__anonc21aba9a0102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 174 · function

```
FRigVMFunction_StringToInteger_Execute::__anonc21aba9a0102(int32 InIndex, const TCHAR& InChar)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает FChar::IsDigit(InChar) || (InIndex == 0 && InChar == '-')
```

<a id="sym-729198"></a>

## FRigDispatch_ToString::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 246 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_ToString::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 246–259

```
248 Если (CachedArgumentInfos.IsEmpty())
250   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
255   Вызывает CachedArgumentInfos.Emplace(TEXT("Value"), ERigVMPinDirection::Input, ValueCategories)
256   Вызывает CachedArgumentInfos.Emplace(TEXT("Result"), ERigVMPinDirection::Output, RigVMTypeUtils::TypeIndex::FString)
258 Возвращает CachedArgumentInfos
```

<a id="sym-729199"></a>

## FRigDispatch_ToString::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 261 · function

```
FRigVMTemplateTypeMap FRigDispatch_ToString::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 261–268

```
264 Объявляет — FRigVMTemplateTypeMap Types;
265 Вызывает Types.Add(TEXT("Value"), InTypeIndex)
266 Вызывает Types.Add(TEXT("Result"), RigVMTypeUtils::TypeIndex::FString)
267 Возвращает Types
```

<a id="sym-729200"></a>

## FRigDispatch_ToString::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 272 · function

```
FText FRigDispatch_ToString::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 272–283

```
274 Если (InArgumentName == TEXT("Value"))
276   Возвращает LOCTEXT("ToStringValueToolTip", "The value to convert to a string")
278 Если (InArgumentName == TEXT("Result"))
280   Возвращает LOCTEXT("ToStringResultToolTip", "The resulting string representation of the value")
282 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729201"></a>

## FRigDispatch_ToString::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 287 · function

```
FRigVMFunctionPtr FRigDispatch_ToString::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 287–317

```
290 Объявляет — const TRigVMTypeIndex& ValueTypeIndex = InTypes.FindChecked(TEXT("Value"));
291 Если (ValueTypeIndex == RigVMTypeUtils::TypeIndex::FName)
293   Возвращает [](FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates) { check(Handles[0].IsName()); check(Handles[1].IsString()); const FName& Value = *(const FName*)Handles[0].GetInputData(); FString& Result = *(FString*)Handles[1].GetOutputData(); Result = Value.ToString(); }
303 Если (ValueTypeIndex == RigVMTypeUtils::TypeIndex::FString)
305   Возвращает [](FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates) { check(Handles[0].IsString()); check(Handles[1].IsString()); const FString& Value = *(const FString*)Handles[0].GetInputData(); FString& Result = *(FString*)Handles[1].GetOutputData(); Result = Value; }
316 Возвращает &FRigDispatch_ToString::Execute
```

<a id="sym-729202"></a>

## FRigDispatch_ToString::GetDispatchFunctionImpl::__anonc21aba9a0202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 294 · function

```
FRigDispatch_ToString::GetDispatchFunctionImpl::__anonc21aba9a0202(FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates)
```

Лямбда AST · строки 294–301

```
293 Захват лямбды — []
295 Вызывает check(Handles[0].IsName())
296 Вызывает check(Handles[1].IsString())
298 Объявляет — const FName& Value = *(const FName*)Handles[0].GetInputData();
299 Объявляет — FString& Result = *(FString*)Handles[1].GetOutputData();
300 Записывает в Result значение Value.ToString()
```

<a id="sym-729203"></a>

## FRigDispatch_ToString::GetDispatchFunctionImpl::__anonc21aba9a0302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 306 · function

```
FRigDispatch_ToString::GetDispatchFunctionImpl::__anonc21aba9a0302(FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates)
```

Лямбда AST · строки 306–313

```
305 Захват лямбды — []
307 Вызывает check(Handles[0].IsString())
308 Вызывает check(Handles[1].IsString())
310 Объявляет — const FString& Value = *(const FString*)Handles[0].GetInputData();
311 Объявляет — FString& Result = *(FString*)Handles[1].GetOutputData();
312 Записывает в Result значение Value
```

<a id="sym-729204"></a>

## FRigDispatch_ToString::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 319 · function

```
void FRigDispatch_ToString::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 319–329

```
321 Объявляет — const FProperty* ValueProperty = Handles[0].GetResolvedProperty();
322 Вызывает check(ValueProperty)
323 Вызывает check(Handles[1].IsString())
325 Объявляет — const uint8* Value = Handles[0].GetInputData();
326 Объявляет — FString& Result = *(FString*)Handles[1].GetOutputData();
327 Вызывает Result.Reset()
328 Вызывает ValueProperty->ExportText_Direct(Result, Value, Value, nullptr, PPF_None, nullptr)
```

<a id="sym-729205"></a>

## FRigDispatch_FromString::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 331 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_FromString::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 331–344

```
333 Если (CachedArgumentInfos.IsEmpty())
335   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
340   Вызывает CachedArgumentInfos.Emplace(TEXT("String"), ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FString)
341   Вызывает CachedArgumentInfos.Emplace(TEXT("Result"), ERigVMPinDirection::Output, ValueCategories)
343 Возвращает CachedArgumentInfos
```

<a id="sym-729206"></a>

## FRigDispatch_FromString::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 346 · function

```
FRigVMTemplateTypeMap FRigDispatch_FromString::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 346–353

```
349 Объявляет — FRigVMTemplateTypeMap Types;
350 Вызывает Types.Add(TEXT("String"), RigVMTypeUtils::TypeIndex::FString)
351 Вызывает Types.Add(TEXT("Result"), InTypeIndex)
352 Возвращает Types
```

<a id="sym-729207"></a>

## FRigDispatch_FromString::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 357 · function

```
FText FRigDispatch_FromString::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 357–368

```
359 Если (InArgumentName == TEXT("String"))
361   Возвращает LOCTEXT("FromStringStringToolTip", "The string to convert the value from")
363 Если (InArgumentName == TEXT("Result"))
365   Возвращает LOCTEXT("FromStringResultToolTip", "The resulting value based on the string")
367 Возвращает FRigVMDispatchFactory::GetArgumentTooltip(InArgumentName, InTypeIndex)
```

<a id="sym-729208"></a>

## FRigDispatch_FromString::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 372 · function

```
FRigVMFunctionPtr FRigDispatch_FromString::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 372–402

```
375 Объявляет — const TRigVMTypeIndex& ResultTypeIndex = InTypes.FindChecked(TEXT("Result"));
376 Если (ResultTypeIndex == RigVMTypeUtils::TypeIndex::FName)
378   Возвращает [](FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates) { check(Handles[0].IsString()); check(Handles[1].IsName()); const FString& String = *(FString*)Handles[0].GetInputData(); FName& Result = *(FName*)Handles[1].GetOutputData(); Result = *String; }
388 Если (ResultTypeIndex == RigVMTypeUtils::TypeIndex::FString)
390   Возвращает [](FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates) { check(Handles[0].IsString()); check(Handles[1].IsString()); const FString& String = *(FString*)Handles[0].GetInputData(); FString& Result = *(FString*)Handles[1].GetOutputData(); Result = String; }
401 Возвращает &FRigDispatch_FromString::Execute
```

<a id="sym-729209"></a>

## FRigDispatch_FromString::GetDispatchFunctionImpl::__anonc21aba9a0402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 379 · function

```
FRigDispatch_FromString::GetDispatchFunctionImpl::__anonc21aba9a0402(FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates)
```

Лямбда AST · строки 379–386

```
378 Захват лямбды — []
380 Вызывает check(Handles[0].IsString())
381 Вызывает check(Handles[1].IsName())
383 Объявляет — const FString& String = *(FString*)Handles[0].GetInputData();
384 Объявляет — FName& Result = *(FName*)Handles[1].GetOutputData();
385 Записывает в Result значение *String
```

<a id="sym-729210"></a>

## FRigDispatch_FromString::GetDispatchFunctionImpl::__anonc21aba9a0502

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 391 · function

```
FRigDispatch_FromString::GetDispatchFunctionImpl::__anonc21aba9a0502(FRigVMExtendedExecuteContext& InContext, FRigVMMemoryHandleArray Handles, FRigVMPredicateBranchArray Predicates)
```

Лямбда AST · строки 391–398

```
390 Захват лямбды — []
392 Вызывает check(Handles[0].IsString())
393 Вызывает check(Handles[1].IsString())
395 Объявляет — const FString& String = *(FString*)Handles[0].GetInputData();
396 Объявляет — FString& Result = *(FString*)Handles[1].GetOutputData();
397 Записывает в Result значение String
```

<a id="sym-729211"></a>

## FRigDispatch_FromString::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 404 · function

```
void FRigDispatch_FromString::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 404–457

```
406 Объявляет — const FProperty* ValueProperty = Handles[1].GetResolvedProperty();
407 Вызывает check(ValueProperty)
408 Вызывает check(Handles[0].IsString())
410 Объявляет — const FString& String = *(const FString*)Handles[0].GetInputData();
411 Объявляет — uint8* Value = Handles[1].GetOutputData();
413 Операция — class FRigDispatch_FromString_ErrorPipe : public FOutputDevice { public: TArray<FString> Errors; FRigDispatch_FromString_ErrorPipe() : FOutputDevice() { } virtual void Serialize(const TCHAR* V, ELogVerbosity::Type Verbosity, const class FName& Category) override { Errors.Add(FString::Printf(TEXT("Error convert to string: %s"), V)); } }
430 Объявляет — FRigDispatch_FromString_ErrorPipe ErrorPipe;
431 Вызывает ValueProperty->ImportText_Direct(*String, Value, nullptr, PPF_None, &ErrorPipe)
433 Если (!ErrorPipe.Errors.IsEmpty())
435   Ветка препроцессора — #if WITH_EDITOR
436     Объявляет — const FRigVMExecuteContext& ExecuteContext = InContext.GetPublicData<>();
438   Вызывает ValueProperty->InitializeValue(Value)
439   Перебор — for(const FString& Error : ErrorPipe.Errors)
441     Ветка препроцессора — #if WITH_EDITOR
442       Если (ExecuteContext.GetLog() != nullptr)
444         Вызывает ExecuteContext.Report(EMessageSeverity::Error, InContext.GetPublicData<>().GetFunctionName(), InContext.GetPublicData<>().GetInstructionIndex(), Error)
447     Объявляет — FString ObjectPath;
448     Если (InContext.GetVM())
450       Записывает в ObjectPath значение InContext.GetVM()->GetName()
453     Объявляет — static constexpr TCHAR ErrorLogFormat[] = TEXT("%s: [%04d] %s");
454     Вызывает UE_LOG(LogRigVM, Error, ErrorLogFormat, *ObjectPath, InContext.GetPublicData<>().GetInstructionIndex(), *Error)
```

<a id="sym-729212"></a>

## FRigDispatch_FromString::Execute::FRigDispatch_FromString_ErrorPipe::FRigDispatch_FromString_ErrorPipe

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 419 · function

```
FRigDispatch_FromString::Execute::FRigDispatch_FromString_ErrorPipe::FRigDispatch_FromString_ErrorPipe()
```

AST · строки 419–422

```
420 Инициализирует — : FOutputDevice()
421 Пустое тело функции.
```

<a id="sym-729213"></a>

## FRigDispatch_FromString::Execute::FRigDispatch_FromString_ErrorPipe::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMFunction_String.cpp, строка 424 · function

```
void FRigDispatch_FromString::Execute::FRigDispatch_FromString_ErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 424–427

```
426 Вызывает Errors.Add(FString::Printf(TEXT("Error convert to string: %s"), V))
```

<a id="sym-729214"></a>

## FRigVMFunction_AccumulateFloatAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 7 · function

```
FRigVMFunction_AccumulateFloatAdd_Execute()
```

AST · строки 7–23

```
9 Если (!bIsInitialized)
11   Записывает в Result значение AccumulatedValue = InitialValue
12   Записывает в bIsInitialized значение true
15 Если (bIntegrateDeltaTime)
17   Записывает в Result значение AccumulatedValue = AccumulatedValue + Increment * ExecuteContext.GetDeltaTime<float>()
19 Иначе
21   Записывает в Result значение AccumulatedValue = AccumulatedValue + Increment
```

<a id="sym-729215"></a>

## FRigVMFunction_AccumulateVectorAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 25 · function

```
FRigVMFunction_AccumulateVectorAdd_Execute()
```

AST · строки 25–41

```
27 Если (!bIsInitialized)
29   Записывает в Result значение AccumulatedValue = InitialValue
30   Записывает в bIsInitialized значение true
33 Если (bIntegrateDeltaTime)
35   Записывает в Result значение AccumulatedValue = AccumulatedValue + Increment * ExecuteContext.GetDeltaTime()
37 Иначе
39   Записывает в Result значение AccumulatedValue = AccumulatedValue + Increment
```

<a id="sym-729216"></a>

## FRigVMFunction_AccumulateFloatMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 43 · function

```
FRigVMFunction_AccumulateFloatMul_Execute()
```

AST · строки 43–57

```
45 Если (!bIsInitialized)
47   Записывает в Result значение AccumulatedValue = InitialValue
48   Записывает в bIsInitialized значение true
51 Объявляет — float Factor = Multiplier;
52 Если (bIntegrateDeltaTime)
54   Записывает в Factor значение FMath::Lerp<float>(1.f, Factor, ExecuteContext.GetDeltaTime())
56 Записывает в Result значение AccumulatedValue = AccumulatedValue * Factor
```

<a id="sym-729217"></a>

## FRigVMFunction_AccumulateVectorMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 59 · function

```
FRigVMFunction_AccumulateVectorMul_Execute()
```

AST · строки 59–73

```
61 Если (!bIsInitialized)
63   Записывает в Result значение AccumulatedValue = InitialValue
64   Записывает в bIsInitialized значение true
67 Объявляет — FVector Factor = Multiplier;
68 Если (bIntegrateDeltaTime)
70   Записывает в Factor значение FMath::Lerp<FVector>(FVector::OneVector, Factor, ExecuteContext.GetDeltaTime())
72 Записывает в Result значение AccumulatedValue = AccumulatedValue * Factor
```

<a id="sym-729218"></a>

## FRigVMFunction_AccumulateQuatMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 75 · function

```
FRigVMFunction_AccumulateQuatMul_Execute()
```

AST · строки 75–96

```
77 Если (!bIsInitialized)
79   Записывает в Result значение AccumulatedValue = InitialValue
80   Записывает в bIsInitialized значение true
83 Объявляет — FQuat Factor = Multiplier;
84 Если (bIntegrateDeltaTime)
86   Записывает в Factor значение FQuat::Slerp(FQuat::Identity, Factor, ExecuteContext.GetDeltaTime())
88 Если (bFlipOrder)
90   Записывает в Result значение AccumulatedValue = Factor * AccumulatedValue
92 Иначе
94   Записывает в Result значение AccumulatedValue = AccumulatedValue * Factor
```

<a id="sym-729219"></a>

## FRigVMFunction_AccumulateTransformMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 98 · function

```
FRigVMFunction_AccumulateTransformMul_Execute()
```

AST · строки 98–121

```
100 Если (!bIsInitialized)
102   Записывает в Result значение AccumulatedValue = InitialValue
103   Записывает в bIsInitialized значение true
106 Объявляет — FTransform Factor = Multiplier;
107 Если (bIntegrateDeltaTime)
109   Вызывает Factor.SetTranslation(FMath::Lerp<FVector>(FVector::OneVector, Factor.GetTranslation(), ExecuteContext.GetDeltaTime()))
110   Вызывает Factor.SetRotation(FQuat::Slerp(FQuat::Identity, Factor.GetRotation(), ExecuteContext.GetDeltaTime()))
111   Вызывает Factor.SetScale3D(FMath::Lerp<FVector>(FVector::OneVector, Factor.GetScale3D(), ExecuteContext.GetDeltaTime()))
113 Если (bFlipOrder)
115   Записывает в Result значение AccumulatedValue = Factor * AccumulatedValue
117 Иначе
119   Записывает в Result значение AccumulatedValue = AccumulatedValue * Factor
```

<a id="sym-729220"></a>

## FRigVMFunction_AccumulateFloatLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 123 · function

```
FRigVMFunction_AccumulateFloatLerp_Execute()
```

AST · строки 123–132

```
125 Если (!bIsInitialized)
127   Записывает в Result значение AccumulatedValue = InitialValue
128   Записывает в bIsInitialized значение true
131 Записывает в Result значение AccumulatedValue = FMath::Lerp<float>(AccumulatedValue, TargetValue, FMath::Clamp<float>(bIntegrateDeltaTime ? ExecuteContext.GetDeltaTime<float>() * Blend : Blend, 0.f, 1.f))
```

<a id="sym-729221"></a>

## FRigVMFunction_AccumulateVectorLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 134 · function

```
FRigVMFunction_AccumulateVectorLerp_Execute()
```

AST · строки 134–143

```
136 Если (!bIsInitialized)
138   Записывает в Result значение AccumulatedValue = InitialValue
139   Записывает в bIsInitialized значение true
142 Записывает в Result значение AccumulatedValue = FMath::Lerp<FVector>(AccumulatedValue, TargetValue, FMath::Clamp<double>(bIntegrateDeltaTime ? ExecuteContext.GetDeltaTime() * Blend : Blend, 0., 1.))
```

<a id="sym-729222"></a>

## FRigVMFunction_AccumulateQuatLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 145 · function

```
FRigVMFunction_AccumulateQuatLerp_Execute()
```

AST · строки 145–154

```
147 Если (!bIsInitialized)
149   Записывает в Result значение AccumulatedValue = InitialValue
150   Записывает в bIsInitialized значение true
153 Записывает в Result значение AccumulatedValue = FQuat::Slerp(AccumulatedValue, TargetValue, FMath::Clamp<double>(bIntegrateDeltaTime ? ExecuteContext.GetDeltaTime() * Blend : Blend, 0., 1.))
```

<a id="sym-729223"></a>

## FRigVMFunction_AccumulateTransformLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 156 · function

```
FRigVMFunction_AccumulateTransformLerp_Execute()
```

AST · строки 156–169

```
158 Если (!bIsInitialized)
160   Записывает в Result значение AccumulatedValue = InitialValue
161   Записывает в bIsInitialized значение true
164 Объявляет — double B = FMath::Clamp<double>(bIntegrateDeltaTime ? ExecuteContext.GetDeltaTime() * Blend : Blend, 0., 1.);
165 Вызывает AccumulatedValue.SetTranslation(FMath::Lerp<FVector>(AccumulatedValue.GetTranslation(), TargetValue.GetTranslation(), B))
166 Вызывает AccumulatedValue.SetRotation(FQuat::Slerp(AccumulatedValue.GetRotation(), TargetValue.GetRotation(), B))
167 Вызывает AccumulatedValue.SetScale3D(FMath::Lerp<FVector>(AccumulatedValue.GetScale3D(), TargetValue.GetScale3D(), B))
168 Записывает в Result значение AccumulatedValue
```

<a id="sym-729224"></a>

## FRigVMFunction_AccumulateFloatRange_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 171 · function

```
FRigVMFunction_AccumulateFloatRange_Execute()
```

AST · строки 171–181

```
173 Если (!bIsInitialized)
175   Записывает в Minimum значение AccumulatedMinimum = Maximum = AccumulatedMaximum = Value
176   Записывает в bIsInitialized значение true
179 Записывает в Minimum значение AccumulatedMinimum = FMath::Min(AccumulatedMinimum, Value)
180 Записывает в Maximum значение AccumulatedMaximum = FMath::Max(AccumulatedMaximum, Value)
```

<a id="sym-729225"></a>

## FRigVMFunction_AccumulateVectorRange_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 183 · function

```
FRigVMFunction_AccumulateVectorRange_Execute()
```

AST · строки 183–197

```
185 Если (!bIsInitialized)
187   Записывает в Minimum значение AccumulatedMinimum = Maximum = AccumulatedMaximum = Value
188   Записывает в bIsInitialized значение true
191 Записывает в Minimum.X значение AccumulatedMinimum.X = FMath::Min(AccumulatedMinimum.X, Value.X)
192 Записывает в Minimum.Y значение AccumulatedMinimum.Y = FMath::Min(AccumulatedMinimum.Y, Value.Y)
193 Записывает в Minimum.Z значение AccumulatedMinimum.Z = FMath::Min(AccumulatedMinimum.Z, Value.Z)
194 Записывает в Maximum.X значение AccumulatedMaximum.X = FMath::Max(AccumulatedMaximum.X, Value.X)
195 Записывает в Maximum.Y значение AccumulatedMaximum.Y = FMath::Max(AccumulatedMaximum.Y, Value.Y)
196 Записывает в Maximum.Z значение AccumulatedMaximum.Z = FMath::Max(AccumulatedMaximum.Z, Value.Z)
```

<a id="sym-729226"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 202 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateFloatAdd)
```

AST · строки 202–219

```
204 Вызывает ExecuteContext.SetDeltaTime(0.5f)
206 Записывает в Unit.Increment значение 1.f
207 Вызывает InitAndExecute()
208 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected accumulate result"))
209 Вызывает InitAndExecute()
210 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected accumulate result"))
211 Вызывает Execute()
212 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected accumulate result"))
213 Вызывает Execute()
214 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected accumulate result"))
215 Записывает в Unit.bIntegrateDeltaTime значение true
216 Вызывает Execute()
217 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.5f), TEXT("unexpected accumulate result"))
218 Возвращает true
```

<a id="sym-729227"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 221 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateVectorAdd)
```

AST · строки 221–239

```
223 Операция — using TFloat = decltype(Unit.Result.X);
224 Вызывает ExecuteContext.SetDeltaTime(0.5f)
226 Записывает в Unit.Increment значение FVector(1.0f, 0.f, 0.f)
227 Вызывает InitAndExecute()
228 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)1.f), TEXT("unexpected accumulate result"))
229 Вызывает InitAndExecute()
230 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)1.f), TEXT("unexpected accumulate result"))
231 Вызывает Execute()
232 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)2.f), TEXT("unexpected accumulate result"))
233 Вызывает Execute()
234 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)3.f), TEXT("unexpected accumulate result"))
235 Записывает в Unit.bIntegrateDeltaTime значение true
236 Вызывает Execute()
237 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)3.5f), TEXT("unexpected accumulate result"))
238 Возвращает true
```

<a id="sym-729228"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 241 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateFloatMul)
```

AST · строки 241–253

```
243 Записывает в Unit.Multiplier значение 2.f
244 Вызывает InitAndExecute()
245 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected accumulate result"))
246 Вызывает InitAndExecute()
247 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected accumulate result"))
248 Вызывает Execute()
249 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected accumulate result"))
250 Вызывает Execute()
251 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 8.f), TEXT("unexpected accumulate result"))
252 Возвращает true
```

<a id="sym-729229"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 255 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateVectorMul)
```

AST · строки 255–268

```
257 Операция — using TFloat = decltype(Unit.Result.X);
258 Записывает в Unit.Multiplier значение FVector(2.f, 2.f, 2.f)
259 Вызывает InitAndExecute()
260 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)2.f), TEXT("unexpected accumulate result"))
261 Вызывает InitAndExecute()
262 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)2.f), TEXT("unexpected accumulate result"))
263 Вызывает Execute()
264 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)4.f), TEXT("unexpected accumulate result"))
265 Вызывает Execute()
266 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)8.f), TEXT("unexpected accumulate result"))
267 Возвращает true
```

<a id="sym-729230"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 270 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateFloatLerp)
```

AST · строки 270–284

```
272 Записывает в Unit.InitialValue значение 0.f
273 Записывает в Unit.TargetValue значение 8.f
274 Записывает в Unit.Blend значение 0.5f
275 Вызывает InitAndExecute()
276 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected accumulate result"))
277 Вызывает InitAndExecute()
278 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected accumulate result"))
279 Вызывает Execute()
280 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 6.f), TEXT("unexpected accumulate result"))
281 Вызывает Execute()
282 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 7.f), TEXT("unexpected accumulate result"))
283 Возвращает true
```

<a id="sym-729231"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 286 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateVectorLerp)
```

AST · строки 286–301

```
288 Операция — using TFloat = decltype(Unit.Result.X);
289 Записывает в Unit.InitialValue значение FVector::ZeroVector
290 Записывает в Unit.TargetValue значение FVector(8.f, 0.f, 0.f)
291 Записывает в Unit.Blend значение 0.5f
292 Вызывает InitAndExecute()
293 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)4.f), TEXT("unexpected accumulate result"))
294 Вызывает InitAndExecute()
295 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)4.f), TEXT("unexpected accumulate result"))
296 Вызывает Execute()
297 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)6.f), TEXT("unexpected accumulate result"))
298 Вызывает Execute()
299 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result.X, (TFloat)7.f), TEXT("unexpected accumulate result"))
300 Возвращает true
```

<a id="sym-729232"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 303 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateFloatRange)
```

AST · строки 303–326

```
305 Записывает в Unit.Value значение 4.f
306 Вызывает InitAndExecute()
307 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum, 4.f), TEXT("unexpected accumulate result"))
308 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum, 4.f), TEXT("unexpected accumulate result"))
309 Записывает в Unit.Value значение 5.f
310 Вызывает InitAndExecute()
311 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum, 5.f), TEXT("unexpected accumulate result"))
312 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum, 5.f), TEXT("unexpected accumulate result"))
313 Записывает в Unit.Value значение 3.f
314 Вызывает Execute()
315 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum, 3.f), TEXT("unexpected accumulate result"))
316 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum, 5.f), TEXT("unexpected accumulate result"))
317 Записывает в Unit.Value значение 7.f
318 Вызывает Execute()
319 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum, 3.f), TEXT("unexpected accumulate result"))
320 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum, 7.f), TEXT("unexpected accumulate result"))
321 Записывает в Unit.Value значение 2.f
322 Вызывает Execute()
323 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum, 2.f), TEXT("unexpected accumulate result"))
324 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum, 7.f), TEXT("unexpected accumulate result"))
325 Возвращает true
```

<a id="sym-729233"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Accumulate.cpp, строка 328 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AccumulateVectorRange)
```

AST · строки 328–364

```
330 Операция — using TFloat = decltype(Unit.Minimum.X);
331 Записывает в Unit.Value значение FVector(3.f, 4.f, 5.f)
332 Вызывает InitAndExecute()
333 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.X, (TFloat)3.f), TEXT("unexpected accumulate result"))
334 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Y, (TFloat)4.f), TEXT("unexpected accumulate result"))
335 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Z, (TFloat)5.f), TEXT("unexpected accumulate result"))
336 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.X, (TFloat)3.f), TEXT("unexpected accumulate result"))
337 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Y, (TFloat)4.f), TEXT("unexpected accumulate result"))
338 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Z, (TFloat)5.f), TEXT("unexpected accumulate result"))
339 Записывает в Unit.Value значение FVector(5.f, 6.f, 7.f)
340 Вызывает InitAndExecute()
341 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.X, (TFloat)5.f), TEXT("unexpected accumulate result"))
342 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Y, (TFloat)6.f), TEXT("unexpected accumulate result"))
343 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Z, (TFloat)7.f), TEXT("unexpected accumulate result"))
344 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.X, (TFloat)5.f), TEXT("unexpected accumulate result"))
345 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Y, (TFloat)6.f), TEXT("unexpected accumulate result"))
346 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Z, (TFloat)7.f), TEXT("unexpected accumulate result"))
347 Записывает в Unit.Value значение FVector(1.f, 2.f, 3.f)
348 Вызывает Execute()
349 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.X, (TFloat)1.f), TEXT("unexpected accumulate result"))
350 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Y, (TFloat)2.f), TEXT("unexpected accumulate result"))
351 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Z, (TFloat)3.f), TEXT("unexpected accumulate result"))
352 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.X, (TFloat)5.f), TEXT("unexpected accumulate result"))
353 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Y, (TFloat)6.f), TEXT("unexpected accumulate result"))
354 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Z, (TFloat)7.f), TEXT("unexpected accumulate result"))
355 Записывает в Unit.Value значение FVector(1.f, 12.f, 13.f)
356 Вызывает Execute()
357 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.X, (TFloat)1.f), TEXT("unexpected accumulate result"))
358 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Y, (TFloat)2.f), TEXT("unexpected accumulate result"))
359 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Minimum.Z, (TFloat)3.f), TEXT("unexpected accumulate result"))
360 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.X, (TFloat)5.f), TEXT("unexpected accumulate result"))
361 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Y, (TFloat)12.f), TEXT("unexpected accumulate result"))
362 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Maximum.Z, (TFloat)13.f), TEXT("unexpected accumulate result"))
363 Возвращает true
```

<a id="sym-729234"></a>

## FRigVMFunction_AlphaInterp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 7 · function

```
FRigVMFunction_AlphaInterp_Execute()
```

AST · строки 7–23

```
9 Записывает в ScaleBiasClamp.bMapRange значение bMapRange
10 Записывает в ScaleBiasClamp.bClampResult значение bClampResult
11 Записывает в ScaleBiasClamp.bInterpResult значение bInterpResult
13 Записывает в ScaleBiasClamp.InRange значение InRange
14 Записывает в ScaleBiasClamp.OutRange значение OutRange
15 Записывает в ScaleBiasClamp.ClampMin значение ClampMin
16 Записывает в ScaleBiasClamp.ClampMax значение ClampMax
17 Записывает в ScaleBiasClamp.Scale значение Scale
18 Записывает в ScaleBiasClamp.Bias значение Bias
19 Записывает в ScaleBiasClamp.InterpSpeedIncreasing значение InterpSpeedIncreasing
20 Записывает в ScaleBiasClamp.InterpSpeedDecreasing значение InterpSpeedDecreasing
22 Записывает в Result значение ScaleBiasClamp.ApplyTo(Value, ExecuteContext.GetDeltaTime<float>())
```

<a id="sym-729235"></a>

## FRigVMFunction_AlphaInterp::ProcessPinLabelForInjection

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 25 · function

```
FString FRigVMFunction_AlphaInterp::ProcessPinLabelForInjection(const FString & InLabel) const
```

AST · строки 25–46

```
27 Объявляет — FString Formula;
28 Если (bMapRange)
30   Обновляет Formula операцией += с FString::Printf(TEXT(" Map(%.02f, %.02f, %.02f, %.02f)"), InRange.Min, InRange.Max, OutRange.Min, OutRange.Max)
32 Если (bInterpResult)
34   Обновляет Formula операцией += с FString::Printf(TEXT(" Interp(%.02f, %.02f)"), InterpSpeedIncreasing, InterpSpeedDecreasing)
36 Если (bClampResult)
38   Обновляет Formula операцией += с FString::Printf(TEXT(" Clamp(%.02f, %.02f)"), ClampMin, ClampMax)
41 Если (Formula.IsEmpty())
43   Возвращает InLabel
45 Возвращает FString::Printf(TEXT("%s: %s"), *InLabel, *Formula)
```

<a id="sym-729236"></a>

## FRigVMFunction_AlphaInterpVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 48 · function

```
FRigVMFunction_AlphaInterpVector_Execute()
```

AST · строки 48–66

```
50 Записывает в ScaleBiasClamp.bMapRange значение bMapRange
51 Записывает в ScaleBiasClamp.bClampResult значение bClampResult
52 Записывает в ScaleBiasClamp.bInterpResult значение bInterpResult
54 Записывает в ScaleBiasClamp.InRange значение InRange
55 Записывает в ScaleBiasClamp.OutRange значение OutRange
56 Записывает в ScaleBiasClamp.ClampMin значение ClampMin
57 Записывает в ScaleBiasClamp.ClampMax значение ClampMax
58 Записывает в ScaleBiasClamp.Scale значение Scale
59 Записывает в ScaleBiasClamp.Bias значение Bias
60 Записывает в ScaleBiasClamp.InterpSpeedIncreasing значение InterpSpeedIncreasing
61 Записывает в ScaleBiasClamp.InterpSpeedDecreasing значение InterpSpeedDecreasing
63 Записывает в Result.X значение ScaleBiasClamp.ApplyTo(static_cast<float>(Value.X), ExecuteContext.GetDeltaTime<float>())
64 Записывает в Result.Y значение ScaleBiasClamp.ApplyTo(static_cast<float>(Value.Y), ExecuteContext.GetDeltaTime<float>())
65 Записывает в Result.Z значение ScaleBiasClamp.ApplyTo(static_cast<float>(Value.Z), ExecuteContext.GetDeltaTime<float>())
```

<a id="sym-729237"></a>

## FRigVMFunction_AlphaInterpVector::ProcessPinLabelForInjection

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 68 · function

```
FString FRigVMFunction_AlphaInterpVector::ProcessPinLabelForInjection(const FString & InLabel) const
```

AST · строки 68–89

```
70 Объявляет — FString Formula;
71 Если (bMapRange)
73   Обновляет Formula операцией += с FString::Printf(TEXT(" Map(%.02f, %.02f, %.02f, %.02f)"), InRange.Min, InRange.Max, OutRange.Min, OutRange.Max)
75 Если (bInterpResult)
77   Обновляет Formula операцией += с FString::Printf(TEXT(" Interp(%.02f, %.02f)"), InterpSpeedIncreasing, InterpSpeedDecreasing)
79 Если (bClampResult)
81   Обновляет Formula операцией += с FString::Printf(TEXT(" Clamp(%.02f, %.02f)"), ClampMin, ClampMax)
84 Если (Formula.IsEmpty())
86   Возвращает InLabel
88 Возвращает FString::Printf(TEXT("%s: %s"), *InLabel, *Formula)
```

<a id="sym-729238"></a>

## FRigVMFunction_AlphaInterpQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 91 · function

```
FRigVMFunction_AlphaInterpQuat_Execute()
```

AST · строки 91–108

```
93 Записывает в ScaleBiasClamp.bMapRange значение bMapRange
94 Записывает в ScaleBiasClamp.bClampResult значение bClampResult
95 Записывает в ScaleBiasClamp.bInterpResult значение bInterpResult
97 Записывает в ScaleBiasClamp.InRange значение InRange
98 Записывает в ScaleBiasClamp.OutRange значение OutRange
99 Записывает в ScaleBiasClamp.ClampMin значение ClampMin
100 Записывает в ScaleBiasClamp.ClampMax значение ClampMax
101 Записывает в ScaleBiasClamp.Scale значение Scale
102 Записывает в ScaleBiasClamp.Bias значение Bias
103 Записывает в ScaleBiasClamp.InterpSpeedIncreasing значение InterpSpeedIncreasing
104 Записывает в ScaleBiasClamp.InterpSpeedDecreasing значение InterpSpeedDecreasing
106 Объявляет — const double T = ScaleBiasClamp.ApplyTo(1.f, ExecuteContext.GetDeltaTime<float>());
107 Записывает в Result значение FQuat::Slerp(FQuat::Identity, Value, T)
```

<a id="sym-729239"></a>

## FRigVMFunction_AlphaInterpQuat::ProcessPinLabelForInjection

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_AlphaInterp.cpp, строка 110 · function

```
FString FRigVMFunction_AlphaInterpQuat::ProcessPinLabelForInjection(const FString & InLabel) const
```

AST · строки 110–131

```
112 Объявляет — FString Formula;
113 Если (bMapRange)
115   Обновляет Formula операцией += с FString::Printf(TEXT(" Map(%.02f, %.02f, %.02f, %.02f)"), InRange.Min, InRange.Max, OutRange.Min, OutRange.Max)
117 Если (bInterpResult)
119   Обновляет Formula операцией += с FString::Printf(TEXT(" Interp(%.02f, %.02f)"), InterpSpeedIncreasing, InterpSpeedDecreasing)
121 Если (bClampResult)
123   Обновляет Formula операцией += с FString::Printf(TEXT(" Clamp(%.02f, %.02f)"), ClampMin, ClampMax)
126 Если (Formula.IsEmpty())
128   Возвращает InLabel
130 Возвращает FString::Printf(TEXT("%s: %s"), *InLabel, *Formula)
```

<a id="sym-729240"></a>

## FRigVMFunction_DeltaFromPreviousFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_DeltaFromPrevious.cpp, строка 7 · function

```
FRigVMFunction_DeltaFromPreviousFloat_Execute()
```

AST · строки 7–23

```
9 Если (!bIsInitialized)
11   Записывает в Delta значение 0.f
12   Записывает в PreviousValue значение Cache = Value
13   Записывает в bIsInitialized значение true
16 Записывает в PreviousValue значение Cache
17 Записывает в Delta значение Cache - Value
19 Если (FMath::Abs(ExecuteContext.GetDeltaTime()) > SMALL_NUMBER)
21   Записывает в Cache значение Value
```

<a id="sym-729241"></a>

## FRigVMFunction_DeltaFromPreviousVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_DeltaFromPrevious.cpp, строка 25 · function

```
FRigVMFunction_DeltaFromPreviousVector_Execute()
```

AST · строки 25–41

```
27 Если (!bIsInitialized)
29   Записывает в Delta значение FVector::ZeroVector
30   Записывает в PreviousValue значение Cache = Value
31   Записывает в bIsInitialized значение true
34 Записывает в PreviousValue значение Cache
35 Записывает в Delta значение Cache - Value
37 Если (FMath::Abs(ExecuteContext.GetDeltaTime()) > SMALL_NUMBER)
39   Записывает в Cache значение Value
```

<a id="sym-729242"></a>

## FRigVMFunction_DeltaFromPreviousQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_DeltaFromPrevious.cpp, строка 43 · function

```
FRigVMFunction_DeltaFromPreviousQuat_Execute()
```

AST · строки 43–59

```
45 Если (!bIsInitialized)
47   Записывает в Delta значение FQuat::Identity
48   Записывает в PreviousValue значение Cache = Value
49   Записывает в bIsInitialized значение true
52 Записывает в PreviousValue значение Cache
53 Записывает в Delta значение Cache.Inverse() * Value
55 Если (FMath::Abs(ExecuteContext.GetDeltaTime()) > SMALL_NUMBER)
57   Записывает в Cache значение Value
```

<a id="sym-729243"></a>

## FRigVMFunction_DeltaFromPreviousTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_DeltaFromPrevious.cpp, строка 61 · function

```
FRigVMFunction_DeltaFromPreviousTransform_Execute()
```

AST · строки 61–77

```
63 Если (!bIsInitialized)
65   Записывает в Delta значение FTransform::Identity
66   Записывает в PreviousValue значение Cache = Value
67   Записывает в bIsInitialized значение true
70 Записывает в PreviousValue значение Cache
71 Записывает в Delta значение Value.GetRelativeTransform(Cache)
73 Если (FMath::Abs(ExecuteContext.GetDeltaTime()) > SMALL_NUMBER)
75   Записывает в Cache значение Value
```

<a id="sym-729244"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_DeltaFromPrevious.cpp, строка 82 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_DeltaFromPreviousFloat)
```

AST · строки 82–104

```
84 Вызывает ExecuteContext.SetDeltaTime(0.1f)
85 Записывает в Unit.Value значение 1.f
86 Вызывает Execute()
87 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Delta, 0.f), TEXT("unexpected average result"))
88 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.PreviousValue, 1.f), TEXT("unexpected average result"))
89 Вызывает Execute()
90 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Delta, 0.f), TEXT("unexpected average result"))
91 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.PreviousValue, 1.f), TEXT("unexpected average result"))
92 Вызывает Execute()
93 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Delta, 0.f), TEXT("unexpected average result"))
94 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.PreviousValue, 1.f), TEXT("unexpected average result"))
95 Записывает в Unit.Value значение 2.f
96 Вызывает Execute()
97 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Delta, -1.f), TEXT("unexpected average result"))
98 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.PreviousValue, 1.f), TEXT("unexpected average result"))
99 Записывает в Unit.Value значение 5.f
100 Вызывает Execute()
101 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Delta, -3.f), TEXT("unexpected average result"))
102 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.PreviousValue, 2.f), TEXT("unexpected average result"))
103 Возвращает true
```

<a id="sym-729245"></a>

## FRigVMFunction_KalmanFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Kalman.cpp, строка 8 · function

```
FRigVMFunction_KalmanFloat_Execute()
```

AST · строки 8–54

```
10 Если (BufferSize <= 0)
12   Если (Buffer.IsEmpty())
14     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
17   Записывает в Result значение Value
18   Завершает вызов без значения
21 Если (Buffer.Num() != BufferSize)
23   Вызывает Buffer.SetNum(BufferSize)
25   Перебор — for (float& Element : Buffer)
27     Записывает в Element значение FLT_MAX
28     Записывает в LastInsertIndex значение -1
32 Если (LastInsertIndex == Buffer.Num() - 1)
34   Записывает в LastInsertIndex значение -1
36 Записывает в Buffer[++LastInsertIndex] значение Value
38 Записывает в Result значение 0.f
39 Объявляет — int32 NumberValidEntries = 0;
40 Перебор — for(const float F : Buffer)
42   Если (F == FLT_MAX)
44     Выходит из ближайшего цикла или switch — break;
46   Обновляет Result операцией += с F
47   Операция — NumberValidEntries++
50 Если (NumberValidEntries > 0)
52   Записывает в Result значение Result / float(NumberValidEntries)
```

<a id="sym-729246"></a>

## FRigVMFunction_KalmanVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Kalman.cpp, строка 56 · function

```
FRigVMFunction_KalmanVector_Execute()
```

AST · строки 56–102

```
58 Если (BufferSize <= 0)
60   Если (Buffer.IsEmpty())
62     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
65   Записывает в Result значение Value
66   Завершает вызов без значения
69 Если (Buffer.Num() != BufferSize)
71   Вызывает Buffer.SetNum(BufferSize)
73   Перебор — for (FVector& Element : Buffer)
75     Записывает в Element.X значение FLT_MAX
76     Записывает в LastInsertIndex значение -1
80 Если (LastInsertIndex == Buffer.Num() - 1)
82   Записывает в LastInsertIndex значение -1
84 Записывает в Buffer[++LastInsertIndex] значение Value
86 Записывает в Result значение FVector::ZeroVector
87 Объявляет — int32 NumberValidEntries = 0;
88 Перебор — for (const FVector& F : Buffer)
90   Если (F.X == FLT_MAX)
92     Выходит из ближайшего цикла или switch — break;
94   Обновляет Result операцией += с F
95   Операция — NumberValidEntries++
98 Если (NumberValidEntries > 0)
100   Записывает в Result значение Result / float(NumberValidEntries)
```

<a id="sym-729247"></a>

## FRigVMFunction_KalmanTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Kalman.cpp, строка 104 · function

```
FRigVMFunction_KalmanTransform_Execute()
```

AST · строки 104–165

```
106 Если (BufferSize <= 0)
108   Если (Buffer.IsEmpty())
110     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
113   Записывает в Result значение Value
114   Завершает вызов без значения
117 Если (Buffer.Num() != BufferSize)
119   Вызывает Buffer.SetNum(BufferSize)
121   Перебор — for (FTransform& Element : Buffer)
123     Вызывает Element.SetTranslation(FVector(FLT_MAX))
124     Записывает в LastInsertIndex значение -1
128 Если (LastInsertIndex == Buffer.Num() - 1)
130   Записывает в LastInsertIndex значение -1
132 Записывает в Buffer[++LastInsertIndex] значение Value
134 Объявляет — FVector Location = FVector::ZeroVector;
135 Объявляет — FVector AxisX = FVector::ZeroVector;
136 Объявляет — FVector AxisY = FVector::ZeroVector;
137 Объявляет — FVector Scale = FVector::ZeroVector;
139 Объявляет — int32 NumberValidEntries = 0;
141 Перебор — for(const FTransform& F : Buffer)
143   Если (F.GetLocation().X == FLT_MAX)
145     Выходит из ближайшего цикла или switch — break;
147   Обновляет Location операцией += с F.GetLocation()
148   Обновляет AxisX операцией += с F.TransformVectorNoScale(FVector(1.f, 0.f, 0.f))
149   Обновляет AxisY операцией += с F.TransformVectorNoScale(FVector(0.f, 1.f, 0.f))
150   Обновляет Scale операцией += с F.GetScale3D()
151   Операция — NumberValidEntries++
154 Если (NumberValidEntries > 0)
156   Записывает в Location значение Location / float(NumberValidEntries)
157   Записывает в AxisX значение (AxisX / float(NumberValidEntries)).GetSafeNormal()
158   Записывает в AxisY значение (AxisY / float(NumberValidEntries)).GetSafeNormal()
159   Записывает в Scale значение Scale / float(NumberValidEntries)
162 Вызывает Result.SetLocation(Location)
163 Вызывает Result.SetRotation(FRotationMatrix::MakeFromXY(AxisX, AxisY).ToQuat())
164 Вызывает Result.SetScale3D(Scale)
```

<a id="sym-729248"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Kalman.cpp, строка 170 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_KalmanFloat)
```

AST · строки 170–190

```
172 Записывает в Unit.Value значение 1.f
173 Записывает в Unit.BufferSize значение 4
174 Вызывает InitAndExecute()
175 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected average result"))
176 Вызывает InitAndExecute()
177 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected average result"))
178 Вызывает Execute()
179 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected average result"))
180 Записывает в Unit.Value значение 4.f
181 Вызывает Execute()
182 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected average result"))
183 Записывает в Unit.Value значение 6.f
184 Вызывает Execute()
185 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected average result"))
186 Записывает в Unit.Value значение 5.f
187 Вызывает Execute()
188 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected average result"))
189 Возвращает true
```

<a id="sym-729249"></a>

## FRigVMFunction_TimeOffsetFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_TimeOffset.cpp, строка 8 · function

```
FRigVMFunction_TimeOffsetFloat_Execute()
```

AST · строки 8–114

```
10 Записывает в Result значение Value
12 Объявляет — const bool bIsInitialized = !Buffer.IsEmpty();
14 Если (BufferSize <= 0)
16   Если (!bIsInitialized)
18     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
20   Записывает в Result значение Value
21   Завершает вызов без значения
24 Если (TimeRange <= 0)
26   Если (!bIsInitialized)
28     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("TimeRange is too small."))
30   Записывает в Result значение Value
31   Завершает вызов без значения
34 Если (!bIsInitialized)
36   Записывает в UpperBound значение 0
39 Объявляет — int32 MaxSize = FMath::Clamp<int32>(BufferSize, 2, 512);
40 Вызывает Buffer.SetNum(MaxSize)
41 Вызывает DeltaTimes.SetNum(MaxSize)
42 Записывает в MaxSize значение FMath::Min<int32>(MaxSize, Buffer.Num())
44 Если (UpperBound == 0)
46   Записывает в Result значение Value
48 Иначе
50   Объявляет — float A = Value;
51   Объявляет — float B = Value;
52   Объявляет — float T = 0.f;
54   Объявляет — int32 Index = LastInsertIndex;
55   Если (SecondsAgo < DeltaTimes[Index] || UpperBound == 1)
57     Записывает в B значение Buffer[Index]
58     Записывает в T значение SecondsAgo / DeltaTimes[Index]
60   Иначе
62     Объявляет — float AccumulatedTime = 0.f;
63     Цикл — for (int32 TimeIndex = 0; TimeIndex < UpperBound; TimeIndex++)
65       Записывает в B значение Buffer[Index]
67       Если (AccumulatedTime >= SecondsAgo)
69         Записывает в T значение 1.f - (AccumulatedTime - SecondsAgo) / DeltaTimes[Index]
70         Выходит из ближайшего цикла или switch — break;
72       Записывает в AccumulatedTime значение AccumulatedTime + DeltaTimes[Index]
72       Операция — ;
73       Записывает в A значение B
75       Записывает в Index значение (Index - 1 + UpperBound) % UpperBound
79   Записывает в Result значение FMath::Lerp<float>(A, B, T)
82 Если (ExecuteContext.GetDeltaTime() > UE_SMALL_NUMBER)
84   Если (UpperBound == 0)
86     Записывает в LastInsertIndex значение UpperBound
87     Записывает в Buffer[UpperBound] значение Value
88     Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
90   Иначе
92     Объявляет — const float SecondsPerEntry = TimeRange / static_cast<float>(MaxSize - 1);
93     Если (DeltaTimes[LastInsertIndex] > (SecondsPerEntry - ExecuteContext.GetDeltaTime<float>() * 0.5f))
95       Если (UpperBound < MaxSize)
97         Записывает в LastInsertIndex значение UpperBound
98         Записывает в Buffer[UpperBound] значение Value
99         Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
101       Иначе
103         Записывает в LastInsertIndex значение (LastInsertIndex + 1) % UpperBound
104         Записывает в Buffer[LastInsertIndex] значение Value
105         Записывает в DeltaTimes[LastInsertIndex] значение ExecuteContext.GetDeltaTime<float>()
108     Иначе
110       Обновляет DeltaTimes[LastInsertIndex] операцией += с ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-729250"></a>

## FRigVMFunction_TimeOffsetVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_TimeOffset.cpp, строка 116 · function

```
FRigVMFunction_TimeOffsetVector_Execute()
```

AST · строки 116–222

```
118 Записывает в Result значение Value
120 Объявляет — const bool bIsInitialized = !Buffer.IsEmpty();
122 Если (BufferSize <= 0)
124   Если (!bIsInitialized)
126     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
128   Записывает в Result значение Value
129   Завершает вызов без значения
132 Если (TimeRange <= 0)
134   Если (!bIsInitialized)
136     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("TimeRange is too small."))
138   Записывает в Result значение Value
139   Завершает вызов без значения
142 Если (!bIsInitialized)
144   Записывает в UpperBound значение 0
147 Объявляет — int32 MaxSize = FMath::Clamp<int32>(BufferSize, 2, 512);
148 Вызывает Buffer.SetNum(MaxSize)
149 Вызывает DeltaTimes.SetNum(MaxSize)
150 Записывает в MaxSize значение FMath::Min<int32>(MaxSize, Buffer.Num())
152 Если (UpperBound == 0)
154   Записывает в Result значение Value
156 Иначе
158   Объявляет — FVector A = Value;
159   Объявляет — FVector B = Value;
160   Объявляет — float T = 0.f;
162   Объявляет — int32 Index = LastInsertIndex;
163   Если (SecondsAgo < DeltaTimes[Index] || UpperBound == 1)
165     Записывает в B значение Buffer[Index]
166     Записывает в T значение SecondsAgo / DeltaTimes[Index]
168   Иначе
170     Объявляет — float AccumulatedTime = 0.f;
171     Цикл — for (int32 TimeIndex = 0; TimeIndex < UpperBound; TimeIndex++)
173       Записывает в B значение Buffer[Index]
175       Если (AccumulatedTime >= SecondsAgo)
177         Записывает в T значение 1.f - (AccumulatedTime - SecondsAgo) / DeltaTimes[Index]
178         Выходит из ближайшего цикла или switch — break;
180       Записывает в AccumulatedTime значение AccumulatedTime + DeltaTimes[Index]
180       Операция — ;
181       Записывает в A значение B
183       Записывает в Index значение (Index - 1 + UpperBound) % UpperBound
187   Записывает в Result значение FMath::Lerp<FVector>(A, B, T)
190 Если (ExecuteContext.GetDeltaTime() > UE_SMALL_NUMBER)
192   Если (UpperBound == 0)
194     Записывает в LastInsertIndex значение UpperBound
195     Записывает в Buffer[UpperBound] значение Value
196     Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
198   Иначе
200     Объявляет — const float SecondsPerEntry = TimeRange / static_cast<float>(MaxSize - 1);
201     Если (DeltaTimes[LastInsertIndex] > (SecondsPerEntry - ExecuteContext.GetDeltaTime<float>() * 0.5f))
203       Если (UpperBound < MaxSize)
205         Записывает в LastInsertIndex значение UpperBound
206         Записывает в Buffer[UpperBound] значение Value
207         Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
209       Иначе
211         Записывает в LastInsertIndex значение (LastInsertIndex + 1) % UpperBound
212         Записывает в Buffer[LastInsertIndex] значение Value
213         Записывает в DeltaTimes[LastInsertIndex] значение ExecuteContext.GetDeltaTime<float>()
216     Иначе
218       Обновляет DeltaTimes[LastInsertIndex] операцией += с ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-729251"></a>

## FRigVMFunction_TimeOffsetTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_TimeOffset.cpp, строка 224 · function

```
FRigVMFunction_TimeOffsetTransform_Execute()
```

AST · строки 224–332

```
226 Записывает в Result значение Value
228 Объявляет — const bool bIsInitialized = !Buffer.IsEmpty();
230 Если (BufferSize <= 0)
232   Если (!bIsInitialized)
234     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("BufferSize is too small."))
236   Записывает в Result значение Value
237   Завершает вызов без значения
240 Если (TimeRange <= 0)
242   Если (!bIsInitialized)
244     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("TimeRange is too small."))
246   Записывает в Result значение Value
247   Завершает вызов без значения
250 Если (!bIsInitialized)
252   Записывает в UpperBound значение 0
255 Объявляет — int32 MaxSize = FMath::Clamp<int32>(BufferSize, 2, 512);
256 Вызывает Buffer.SetNum(MaxSize)
257 Вызывает DeltaTimes.SetNum(MaxSize)
258 Записывает в MaxSize значение FMath::Min<int32>(MaxSize, Buffer.Num())
260 Если (UpperBound == 0)
262   Записывает в Result значение Value
264 Иначе
266   Объявляет — FTransform A = Value;
267   Объявляет — FTransform B = Value;
268   Объявляет — float T = 0.f;
270   Объявляет — int32 Index = LastInsertIndex;
271   Если (SecondsAgo < DeltaTimes[Index] || UpperBound == 1)
273     Записывает в B значение Buffer[Index]
274     Записывает в T значение SecondsAgo / DeltaTimes[Index]
276   Иначе
278     Объявляет — float AccumulatedTime = 0.f;
279     Цикл — for (int32 TimeIndex = 0; TimeIndex < UpperBound; TimeIndex++)
281       Записывает в B значение Buffer[Index]
283       Если (AccumulatedTime >= SecondsAgo)
285         Записывает в T значение 1.f - (AccumulatedTime - SecondsAgo) / DeltaTimes[Index]
286         Выходит из ближайшего цикла или switch — break;
288       Записывает в AccumulatedTime значение AccumulatedTime + DeltaTimes[Index]
288       Операция — ;
289       Записывает в A значение B
291       Записывает в Index значение (Index - 1 + UpperBound) % UpperBound
295   Вызывает Result.SetTranslation(FMath::Lerp<FVector>(A.GetTranslation(), B.GetTranslation(), T))
296   Вызывает Result.SetRotation(FQuat::Slerp(A.GetRotation(), B.GetRotation(), T))
297   Вызывает Result.SetScale3D(FMath::Lerp<FVector>(A.GetScale3D(), B.GetScale3D(), T))
300 Если (ExecuteContext.GetDeltaTime() > UE_SMALL_NUMBER)
302   Если (UpperBound == 0)
304     Записывает в LastInsertIndex значение UpperBound
305     Записывает в Buffer[UpperBound] значение Value
306     Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
308   Иначе
310     Объявляет — const float SecondsPerEntry = TimeRange / static_cast<float>(MaxSize - 1);
311     Если (DeltaTimes[LastInsertIndex] > SecondsPerEntry - ExecuteContext.GetDeltaTime<float>() * 0.5f)
313       Если (UpperBound < MaxSize)
315         Записывает в LastInsertIndex значение UpperBound
316         Записывает в Buffer[UpperBound] значение Value
317         Записывает в DeltaTimes[UpperBound++] значение ExecuteContext.GetDeltaTime<float>()
319       Иначе
321         Записывает в LastInsertIndex значение (LastInsertIndex + 1) % UpperBound
322         Записывает в Buffer[LastInsertIndex] значение Value
323         Записывает в DeltaTimes[LastInsertIndex] значение ExecuteContext.GetDeltaTime<float>()
326     Иначе
328       Обновляет DeltaTimes[LastInsertIndex] операцией += с ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-729252"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_TimeOffset.cpp, строка 337 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_TimeOffsetFloat)
```

AST · строки 337–460

```
339 Вызывает ExecuteContext.SetDeltaTime(1.f)
340 Записывает в Unit.SecondsAgo значение 0.5
341 Записывает в Unit.TimeRange значение 5.f
342 Записывает в Unit.BufferSize значение 16
344 Записывает в Unit.Value значение 2.f
345 Вызывает InitAndExecute()
346 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected previous result"))
347 Вызывает InitAndExecute()
348 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected previous result"))
349 Записывает в Unit.Value значение 4.f
350 Вызывает Execute()
351 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected previous result"))
352 Записывает в Unit.Value значение 6.f
353 Вызывает Execute()
354 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 5.f), TEXT("unexpected previous result"))
355 Записывает в Unit.Value значение 8.f
356 Вызывает Execute()
357 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 7.f), TEXT("unexpected previous result"))
358 Записывает в Unit.Value значение 10.f
359 Вызывает Execute()
360 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 9.f), TEXT("unexpected previous result"))
361 Записывает в Unit.Value значение 12.f
362 Вызывает Execute()
363 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 11.f), TEXT("unexpected previous result"))
365 Вызывает ExecuteContext.SetDeltaTime(0.f)
366 Записывает в Unit.SecondsAgo значение 1.5
367 Вызывает Execute()
368 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 9.f), TEXT("unexpected previous result"))
369 Записывает в Unit.SecondsAgo значение 2.5
370 Вызывает Execute()
371 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 7.f), TEXT("unexpected previous result"))
372 Записывает в Unit.SecondsAgo значение 3.5
373 Вызывает Execute()
374 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 5.f), TEXT("unexpected previous result"))
375 Записывает в Unit.SecondsAgo значение 4.5
376 Вызывает Execute()
377 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected previous result"))
379 Вызывает ExecuteContext.SetDeltaTime(1.f)
380 Записывает в Unit.SecondsAgo значение 0.5
381 Записывает в Unit.Value значение 14.f
382 Вызывает Execute()
383 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 13.f), TEXT("unexpected previous result"))
384 Записывает в Unit.Value значение 16.f
385 Вызывает Execute()
386 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 15.f), TEXT("unexpected previous result"))
387 Записывает в Unit.Value значение 18.f
388 Вызывает Execute()
389 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 17.f), TEXT("unexpected previous result"))
390 Записывает в Unit.Value значение 20.f
391 Вызывает Execute()
392 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 19.f), TEXT("unexpected previous result"))
393 Записывает в Unit.Value значение 22.f
394 Вызывает Execute()
395 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 21.f), TEXT("unexpected previous result"))
396 Записывает в Unit.Value значение 24.f
397 Вызывает Execute()
398 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 23.f), TEXT("unexpected previous result"))
399 Записывает в Unit.Value значение 26.f
400 Вызывает Execute()
401 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 25.f), TEXT("unexpected previous result"))
402 Записывает в Unit.Value значение 28.f
403 Вызывает Execute()
404 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 27.f), TEXT("unexpected previous result"))
405 Записывает в Unit.Value значение 30.f
406 Вызывает Execute()
407 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 29.f), TEXT("unexpected previous result"))
408 Записывает в Unit.Value значение 32.f
409 Вызывает Execute()
410 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 31.f), TEXT("unexpected previous result"))
411 Записывает в Unit.Value значение 34.f
412 Вызывает Execute()
413 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 33.f), TEXT("unexpected previous result"))
414 Записывает в Unit.Value значение 36.f
415 Вызывает Execute()
416 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 35.f), TEXT("unexpected previous result"))
418 Вызывает ExecuteContext.SetDeltaTime(0.f)
419 Записывает в Unit.SecondsAgo значение 1.5
420 Вызывает Execute()
421 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 33.f), TEXT("unexpected previous result"))
422 Записывает в Unit.SecondsAgo значение 2.5
423 Вызывает Execute()
424 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 31.f), TEXT("unexpected previous result"))
425 Записывает в Unit.SecondsAgo значение 3.5
426 Вызывает Execute()
427 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 29.f), TEXT("unexpected previous result"))
428 Записывает в Unit.SecondsAgo значение 4.5
429 Вызывает Execute()
430 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 27.f), TEXT("unexpected previous result"))
433 Вызывает ExecuteContext.SetDeltaTime(1.f)
434 Записывает в Unit.TimeRange значение 8.f
435 Записывает в Unit.BufferSize значение 3
436 Записывает в Unit.SecondsAgo значение 0.5f
438 Записывает в Unit.Value значение 2.f
439 Вызывает InitAndExecute()
440 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected previous result"))
441 Записывает в Unit.Value значение 4.f
442 Вызывает Execute()
443 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected previous result"))
444 Записывает в Unit.Value значение 6.f
445 Вызывает Execute()
446 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 5.f), TEXT("unexpected previous result"))
448 Вызывает ExecuteContext.SetDeltaTime(0.f)
449 Записывает в Unit.SecondsAgo значение 1.5f
450 Вызывает Execute()
451 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected previous result"))
452 Записывает в Unit.SecondsAgo значение 2.f
453 Вызывает Execute()
454 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.33333f, 0.001f), TEXT("unexpected previous result"))
455 Записывает в Unit.SecondsAgo значение 3.f
456 Вызывает Execute()
457 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected previous result"))
459 Возвращает true
```

<a id="sym-729253"></a>

## FRigVMFunction_Timeline_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Timeline.cpp, строка 7 · function

```
FRigVMFunction_Timeline_Execute()
```

AST · строки 7–16

```
9 Если (!bIsInitialized)
11   Записывает в Time значение AccumulatedValue = 0.f
12   Записывает в bIsInitialized значение true
15 Записывает в Time значение AccumulatedValue = AccumulatedValue + ExecuteContext.GetDeltaTime<float>() * Speed
```

<a id="sym-729254"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Timeline.cpp, строка 21 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_Timeline)
```

AST · строки 21–36

```
23 Вызывает ExecuteContext.SetDeltaTime(1.f)
24 Вызывает InitAndExecute()
25 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Time, 1.f), TEXT("unexpected time"))
26 Вызывает InitAndExecute()
27 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Time, 1.f), TEXT("unexpected time"))
28 Вызывает Execute()
29 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Time, 2.f), TEXT("unexpected time"))
30 Вызывает Execute()
31 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Time, 3.f), TEXT("unexpected time"))
32 Записывает в Unit.Speed значение 0.5f
33 Вызывает Execute()
34 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Time, 3.5f), TEXT("unexpected time"))
35 Возвращает true
```

<a id="sym-729255"></a>

## FRigVMFunction_TimeLoop_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Timeline.cpp, строка 40 · function

```
FRigVMFunction_TimeLoop_Execute()
```

AST · строки 40–78

```
42 Если (!bIsInitialized)
44   Записывает в Absolute значение Relative = FlipFlop = AccumulatedAbsolute = AccumulatedRelative = 0.f
45   Записывает в NumIterations значение 0
46   Записывает в Even значение false
47   Записывает в bIsInitialized значение true
50 Объявляет — const float DurationClamped = FMath::Max(Duration, 0.0001f);
51 Объявляет — const float Increment = ExecuteContext.GetDeltaTime<float>() * Speed;
52 Записывает в Absolute значение AccumulatedAbsolute = AccumulatedAbsolute + Increment
54 Записывает в AccumulatedRelative значение AccumulatedRelative + Increment
55 Цикл с условием — while(AccumulatedRelative > DurationClamped)
57   Обновляет AccumulatedRelative операцией -= с DurationClamped
58   Операция — NumIterations++
61 Записывает в Relative значение AccumulatedRelative
63 Записывает в Even значение (NumIterations & 1) == 0
64 Если (Even)
66   Записывает в FlipFlop значение Relative
68 Иначе
70   Записывает в FlipFlop значение Duration - Relative
73 Если (Normalize)
75   Записывает в Relative значение Relative / DurationClamped
76   Записывает в FlipFlop значение FlipFlop / DurationClamped
```

<a id="sym-729256"></a>

## FRigVMFunction_TimerValue_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Timeline.cpp, строка 80 · function

```
FRigVMFunction_TimerValue_Execute()
```

AST · строки 80–130

```
82 Если (!bIsInitialized || Reset)
84   Записывает в AccumulatedValue значение 0.f
85   Записывает в bIsInitialized значение true
86   Записывает в IsRunning значение true
89 Объявляет — const float AbsoluteDuration = FMath::Abs(Duration);
90 Если (!IsRunning || AbsoluteDuration < SMALL_NUMBER)
92   Записывает в JustStarted значение JustFinished = false
94 Иначе
94   Если (IsRunning)
96     Записывает в JustStarted значение AccumulatedValue < SMALL_NUMBER
97     Записывает в IsRunning значение AccumulatedValue < AbsoluteDuration + SMALL_NUMBER
99     Записывает в AccumulatedValue значение AccumulatedValue + ExecuteContext.GetDeltaTime<float>() * Speed
101     Записывает в JustFinished значение AccumulatedValue > AbsoluteDuration - SMALL_NUMBER
102     Если (JustFinished)
104       Записывает в IsRunning значение false
108 Записывает в Time значение FMath::Clamp(AccumulatedValue, 0.f, AbsoluteDuration)
109 Если (AbsoluteDuration < SMALL_NUMBER)
111   Записывает в Ratio значение 0.f
113 Иначе
115   Записывает в Ratio значение FMath::Clamp(Time / AbsoluteDuration, 0.f, 1.f)
118 Если (JustFinished)
120   Если (Repeats)
122     Записывает в AccumulatedValue значение 0.f
123     Записывает в IsRunning значение true
125   Иначе
127     Записывает в IsRunning значение false
```

<a id="sym-729257"></a>

## FRigVMFunction_VerletIntegrateVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Simulation/RigVMFunction_Verlet.cpp, строка 7 · function

```
FRigVMFunction_VerletIntegrateVector_Execute()
```

AST · строки 7–28

```
9 Если (!bInitialized)
11   Записывает в Point.Mass значение 1.f
12   Записывает в Position значение Point.Position = Target
13   Записывает в Velocity значение Acceleration = Point.LinearVelocity = FVector::ZeroVector
14   Записывает в bInitialized значение true
17 Записывает в Point.LinearDamping значение Damp
18 Если (ExecuteContext.GetDeltaTime() > UE_SMALL_NUMBER)
20   Объявляет — float U = FMath::Clamp<float>(Blend * ExecuteContext.GetDeltaTime<float>(), 0.f, 1.f);
21   Объявляет — const FVector CombinedForce = (Target - Point.Position) * FMath::Max(Strength, 0.0001f) + Force * ExecuteContext.GetDeltaTime() * 60.f;
22   Объявляет — const FVector PreviousVelocity = Point.LinearVelocity;
23   Записывает в Point значение Point.IntegrateVerlet(CombinedForce, Blend, ExecuteContext.GetDeltaTime<float>())
24   Записывает в Acceleration значение (Point.LinearVelocity - PreviousVelocity) / ExecuteContext.GetDeltaTime<float>()
25   Записывает в Position значение Point.Position
26   Записывает в Velocity значение Point.LinearVelocity
```

<a id="sym-729258"></a>

## URigVMHost::URigVMHost

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 36 · function

```
URigVMHost::URigVMHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–68

```
37 Инициализирует — : Super(ObjectInitializer) , DeltaTime(0.0f) , AbsoluteTime(0.0f) , FramesPerSecond(0.0f) , bAccumulateTime(true) #if WITH_EDITOR , bIsBeingDebugged(false) , bEnableNativizedVMs(true) #endif #if RIGVM_TRACE_ENABLED , bIsPlayingRewindDebugTrace(false) #endif #if WITH_EDITOR , RigVMLog(nullptr) , bEnableLogging(true) #endif , EventQueue() , EventQueueToRun() , EventsToRunOnce() , EvaluationsLeft(INDEX_NONE) , bRequiresInitExecution(false) , InitBracket(0) , ExecuteBracket(0) #if WITH_EDITOR , DebugInfo(MakeShared<FRigVMDebugInfo>()) #endif #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM , ProfilingRunsLeft(0) , AccumulatedCycles(0)
67 Пустое тело функции.
```

<a id="sym-729259"></a>

## URigVMHost::FindRigVMHosts

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 70 · function

```
TArray<URigVMHost * > URigVMHost::FindRigVMHosts(UObject * Outer,TSubclassOf<URigVMHost> OptionalClass)
```

AST · строки 70–114

```
72 Объявляет — TArray<URigVMHost*> Result;
74 Если (Outer == nullptr)
76   Возвращает Result
79 Объявляет — const AActor* OuterActor = Cast<AActor>(Outer);
80 Если (OuterActor == nullptr)
82   Записывает в OuterActor значение Outer->GetTypedOuter<AActor>()
85 Цикл — for (TObjectIterator<URigVMHost> Itr; Itr; ++Itr)
87   Объявляет — URigVMHost* RigInstance = *Itr;
88   Если (!RigInstance)
90     Переходит к следующей итерации — continue;
93   Объявляет — const UClass* RigInstanceClass = RigInstance->GetClass();
94   Если (OptionalClass == nullptr || (RigInstanceClass && RigInstanceClass->IsChildOf(OptionalClass)))
96     Если (RigInstance->IsInOuter(Outer))
98       Вызывает Result.Add(RigInstance)
99       Переходит к следующей итерации — continue;
102     Если (OuterActor)
104       Если (RigInstance->IsInOuter(OuterActor))
106         Вызывает Result.Add(RigInstance)
107         Переходит к следующей итерации — continue;
113 Возвращает Result
```

<a id="sym-729260"></a>

## URigVMHost::IsGarbageOrDestroyed

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 116 · function

```
bool URigVMHost::IsGarbageOrDestroyed(const UObject * InObject)
```

AST · строки 116–124

```
118 Если (!IsValid(InObject))
120   Возвращает true
122 Возвращает InObject->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) || InObject->HasAnyInternalFlags(EInternalObjectFlags::Garbage)
```

<a id="sym-729261"></a>

## URigVMHost::GetWorld

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 126 · function

```
UWorld * URigVMHost::GetWorld() const
```

AST · строки 126–133

```
128 Если (const UObject* Outer = GetOuter())
130   Возвращает Outer->GetWorld()
132 Возвращает nullptr
```

<a id="sym-729262"></a>

## URigVMHost::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 135 · function

```
void URigVMHost::Serialize(FArchive & Ar)
```

AST · строки 135–164

```
137 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, FString::Printf(TEXT("URigVMHost(%s)"), *GetName()))
139 Вызывает Super::Serialize(Ar)
140 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("Super::Serialize"))
142 Вызывает Ar.UsingCustomVersion(FRigVMObjectVersion::GUID)
146 Если (Ar.IsObjectReferenceCollector() && VM != nullptr)
148   Объявляет — const TArray<const UObject*> UserDefinedDependencies = VM->GetUserDefinedDependencies({ GetDefaultMemoryByType(ERigVMMemoryType::Literal), GetDefaultMemoryByType(ERigVMMemoryType::Work) });
149   Перебор — for (const UObject* UserDefinedDependency : UserDefinedDependencies)
151     Если (Cast<UUserDefinedStruct>(UserDefinedDependency) || Cast<UUserDefinedEnum>(UserDefinedDependency))
154       Объявляет — FSoftObjectPath PathToTypeObject(UserDefinedDependency);
155       Вызывает PathToTypeObject.Serialize(Ar)
160 Если (Ar.IsLoading())
162   Вызывает RecreateCachedMemory()
```

<a id="sym-729263"></a>

## URigVMHost::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 166 · function

```
void URigVMHost::PostLoad()
```

AST с фрагментами · строки 166–199

```
168 Вызывает Super::PostLoad()
170 Вызывает FRigVMRegistry_RWLock::Get().RefreshEngineTypesIfRequired()
172 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
174 Вызывает ExtendedExecuteContext.InvalidateCachedMemory()
178 Ветка препроцессора — #if WITH_EDITOR
179   Если (GetPackage()->bIsCookedForEditor)
179     Операция — 
182 Если (VM != nullptr)
185   Вызывает VM->ConditionalPostLoad()
187   Если (HasAnyFlags(RF_ClassDefaultObject))
189     Вызывает InitializeCDOVM()
192   Если (!ensure(VM->ValidateBytecode()))
194     Вызывает UE_LOGF(LogRigVM, Warning, "%ls: Invalid bytecode detected. VM will be reset.", *GetPathName())
195     Вызывает VM->Reset(ExtendedExecuteContext)
```

<a id="sym-729264"></a>

## URigVMHost::PreSave

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 201 · function

```
void URigVMHost::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 201–207

```
203 Вызывает Super::PreSave(SaveContext)
205 Вызывает GenerateUserDefinedDependenciesData(GetRigVMExtendedExecuteContext())
206 Вызывает GenerateRequiredPluginsData(GetRigVMExtendedExecuteContext())
```

<a id="sym-729265"></a>

## URigVMHost::BeginDestroy

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 209 · function

```
void URigVMHost::BeginDestroy()
```

AST · строки 209–222

```
211 Если (GeneratedBy)
213   Вызывает GeneratedBy->RemoveInstance(this)
216 Вызывает Super::BeginDestroy()
218 Вызывает InitializedEvent.Clear()
219 Вызывает ExecutedEvent.Clear()
221 Вызывает TRACE_OBJECT_LIFETIME_END(this)
```

<a id="sym-729266"></a>

## URigVMHost::PostDuplicate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 226 · function

```
void URigVMHost::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 226–239

```
228 Вызывает Super::PostDuplicate(bDuplicateForPIE)
230 Если (HasAnyFlags(RF_ClassDefaultObject))
232   Завершает вызов без значения
235 Если (GeneratedBy)
237   Вызывает GeneratedBy->InitializeInstance(this)
```

<a id="sym-729267"></a>

## URigVMHost::PostEditImport

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 242 · function

```
void URigVMHost::PostEditImport()
```

AST · строки 242–255

```
244 Вызывает Super::PostEditImport()
246 Если (HasAnyFlags(RF_ClassDefaultObject))
248   Завершает вызов без значения
251 Если (GeneratedBy)
253   Вызывает GeneratedBy->InitializeInstance(this)
```

<a id="sym-729268"></a>

## URigVMHost::SetDeltaTime

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 258 · function

```
void URigVMHost::SetDeltaTime(float InDeltaTime)
```

Выполняет присваивание DeltaTime из InDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-729269"></a>

## URigVMHost::SetAbsoluteTime

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 263 · function

```
void URigVMHost::SetAbsoluteTime(float InAbsoluteTime,bool InSetDeltaTimeZero)
```

AST · строки 263–271

```
265 Если (InSetDeltaTimeZero)
267   Записывает в DeltaTime значение 0.f
269 Записывает в AbsoluteTime значение InAbsoluteTime
270 Записывает в bAccumulateTime значение false
```

<a id="sym-729270"></a>

## URigVMHost::SetAbsoluteAndDeltaTime

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 273 · function

```
void URigVMHost::SetAbsoluteAndDeltaTime(float InAbsoluteTime,float InDeltaTime)
```

AST · строки 273–277

```
275 Записывает в AbsoluteTime значение InAbsoluteTime
276 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-729271"></a>

## URigVMHost::SetFramesPerSecond

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 279 · function

```
void URigVMHost::SetFramesPerSecond(float InFramesPerSecond)
```

Выполняет присваивание FramesPerSecond из InFramesPerSecond. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в FramesPerSecond значение InFramesPerSecond
```

<a id="sym-729272"></a>

## URigVMHost::GetCurrentFramesPerSecond

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 284 · function

```
float URigVMHost::GetCurrentFramesPerSecond() const
```

AST · строки 284–295

```
286 Если (FramesPerSecond > SMALL_NUMBER)
288   Возвращает FramesPerSecond
290 Если (DeltaTime > SMALL_NUMBER)
292   Возвращает 1.f / DeltaTime
294 Возвращает 60.f
```

<a id="sym-729273"></a>

## URigVMHost::CanExecute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 297 · function

```
bool URigVMHost::CanExecute() const
```

AST · строки 297–300

```
299 Возвращает DisableExecution() == false
```

<a id="sym-729274"></a>

## URigVMHost::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 302 · function

```
void URigVMHost::Initialize(bool bRequestInit)
```

AST · строки 302–325

```
304 Вызывает TRACE_OBJECT_LIFETIME_BEGIN_WITH_OUTER(this, GetBoundOuterForTrace())
306 Если (IsInitializing())
308   Вызывает UE_LOGF(LogRigVM, Warning, "%ls: Initialize is being called recursively.", *GetPathName())
309   Завершает вызов без значения
312 Если (IsTemplate())
315   Завершает вызов без значения
318 Вызывает InitializeFromCDO()
319 Вызывает InstantiateVMFromCDO()
321 Если (bRequestInit)
323   Вызывает RequestInit()
```

<a id="sym-729275"></a>

## URigVMHost::InitializeVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 327 · function

```
bool URigVMHost::InitializeVM(const FName & InEventName)
```

AST · строки 327–388

```
329 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
331 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariablesImpl(false);
332 Если (!VM->IsNativized())
334   Если (VM->GetExternalVariableDefs().Num() != ExternalVariables.Num())
336     Возвращает false
342   Если (GeneratedBy.GetObject() != nullptr)
344     Если (const UPropertyBag* AssetVariablesStruct = Cast<UPropertyBag>(GeneratedBy->GetVariablesStruct()))
346       Если (Variables.GetPropertyBagStruct() != AssetVariablesStruct)
348         Вызывает Variables.MigrateToNewBagStruct(AssetVariablesStruct)
349         Вызывает Variables.Refresh()
350         Записывает в ExternalVariables значение GetExternalVariablesImpl(false)
353         Объявляет — const bool bStillUnresolved = ExternalVariables.ContainsByPredicate( [](const FRigVMExternalVariable& InVariable) { return InVariable.GetMemory() == nullptr; });
355         Если (bStillUnresolved)
357           Вызывает UE_LOGF(LogRigVM, Warning, "%ls: skipping InitializeVM - external variables could not be reconciled with '%ls'.", *GetPathName(), *GeneratedBy.GetObject()->GetPathName())
360           Возвращает false
368 Вызывает VM->SetExternalVariablesInstanceData(ExtendedExecuteContext, ExternalVariables)
370 Объявляет — const bool bResult = VM->InitializeInstance(ExtendedExecuteContext);
371 Если (bResult)
373   Записывает в bRequiresInitExecution значение false
377 Записывает в AbsoluteTime значение DeltaTime = 0.f
379 Вызывает ExtendedExecuteContext.GetPublicDataSafe<>().GetNameCache()->Reset()
381 Если (InitializedEvent.IsBound())
383   Объявляет — FRigVMBracketScope BracketScope(InitBracket);
384   Вызывает InitializedEvent.Broadcast(this, InEventName)
387 Возвращает bResult
```

<a id="sym-729276"></a>

## URigVMHost::InitializeVM::__anonf0506b0f0102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 354 · function

```
URigVMHost::InitializeVM::__anonf0506b0f0102(const FRigVMExternalVariable& InVariable)
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — []
354 Возвращает InVariable.GetMemory() == nullptr
```

<a id="sym-729277"></a>

## URigVMHost::Evaluate_AnyThread

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 390 · function

```
void URigVMHost::Evaluate_AnyThread()
```

AST · строки 390–444

```
399 Объявляет — UE::TScopeLock EvaluateLock(GetEvaluateMutex());
402 Вызывает ensureMsgf(EventQueueToRun.IsEmpty(), TEXT("Detected a recursive call to the control rig evaluation function %s"), *GetPackage()->GetPathName())
405 Если (EvaluationsLeft >= 0 && !IsReadOnly())
407   Если (EvaluationsLeft == 0)
409     Вызывает EarlyExitEvent.Broadcast(this, EEarlyExitReason_NoEvaluationsLeft)
410     Завершает вызов без значения
416 Объявляет — TGuardValue<TArray<FName>> EventQueueToRunGuard(EventQueueToRun, EventQueue);
418 Вызывает AdaptEventQueueForEvaluate(EventQueueToRun)
422 Объявляет — UE::TScopeLock EventQueueToRunOnceLock(GetEventQueueToRunOnceMutex());
423 Вызывает EventQueueToRun.Insert(EventsToRunOnce, 0)
426 Ветка препроцессора — #if WITH_EDITOR
427   Объявляет — FName FirstEvent = NAME_None;
428   Если (!EventQueueToRun.IsEmpty())
430     Записывает в FirstEvent значение EventQueueToRun[0]
432   Объявляет — FFirstEntryEventGuard FirstEntryEventGuard(&InstructionVisitInfo, FirstEvent);
435 Перебор — for (const FName& EventName : EventQueueToRun)
437   Вызывает Execute(EventName)
440 Если (EvaluationsLeft > 0)
442   Операция — EvaluationsLeft--
```

<a id="sym-729278"></a>

## URigVMHost::IsReadOnly

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 446 · function

```
bool URigVMHost::IsReadOnly() const
```

AST · строки 446–453

```
448 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
449   Возвращает IsPlayingRewindDebugTrace()
450   Ветка препроцессора — #else
451     Возвращает false
```

<a id="sym-729279"></a>

## URigVMHost::IsPlayingRewindDebugTrace

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 457 · function

```
bool URigVMHost::IsPlayingRewindDebugTrace() const
```

AST · строки 457–460

```
459 Возвращает bIsPlayingRewindDebugTrace
```

<a id="sym-729280"></a>

## URigVMHost::StartPlayingRewindDebugTrace

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 462 · function

```
void URigVMHost::StartPlayingRewindDebugTrace()
```

AST · строки 462–474

```
464 Записывает в bIsPlayingRewindDebugTrace значение true
466 Если (RigVMExtendedExecuteContext)
468   Ветка препроцессора — #if WITH_EDITOR
469     Записывает в RigVMExtendedExecuteContext->InstructionVisitInfo значение &InstructionVisitInfo
470     Записывает в RigVMExtendedExecuteContext->ProfilingInfo значение &ProfilingInfo
471     Записывает в RigVMExtendedExecuteContext->DebugInfoWeak значение DebugInfo.ToWeakPtr()
```

<a id="sym-729281"></a>

## URigVMHost::StopPlayingRewindDebugTrace

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 476 · function

```
void URigVMHost::StopPlayingRewindDebugTrace()
```

AST · строки 476–488

```
478 Записывает в bIsPlayingRewindDebugTrace значение false
480 Если (RigVMExtendedExecuteContext)
482   Ветка препроцессора — #if WITH_EDITOR
483     Записывает в RigVMExtendedExecuteContext->InstructionVisitInfo значение nullptr
484     Записывает в RigVMExtendedExecuteContext->ProfilingInfo значение nullptr
485     Вызывает RigVMExtendedExecuteContext->DebugInfoWeak.Reset()
```

<a id="sym-729282"></a>

## URigVMHost::GetBoundOuterForTrace

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 492 · function

```
UObject * URigVMHost::GetBoundOuterForTrace() const
```

Возвращает результат GetOuter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает GetOuter()
```

<a id="sym-729283"></a>

## URigVMHost::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 497 · function

```
TArray<FRigVMExternalVariable> URigVMHost::GetExternalVariables() const
```

Возвращает результат GetExternalVariablesImpl с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает GetExternalVariablesImpl(true)
```

<a id="sym-729284"></a>

## URigVMHost::GetPublicVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 502 · function

```
TArray<FRigVMExternalVariable> URigVMHost::GetPublicVariables() const
```

AST · строки 502–508

```
504 Возвращает GetExternalVariables().FilterByPredicate([] (const FRigVMExternalVariable& Variable) -> bool { return Variable.IsPublic(); })
```

<a id="sym-729285"></a>

## URigVMHost::GetPublicVariables::__anonf0506b0f0202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 505 · function

```
bool URigVMHost::GetPublicVariables::__anonf0506b0f0202(const FRigVMExternalVariable& Variable)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — []
506 Возвращает Variable.IsPublic()
```

<a id="sym-729286"></a>

## URigVMHost::GetVariablesStruct

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 510 · function

```
UStruct * URigVMHost::GetVariablesStruct() const
```

AST · строки 510–517

```
512 Если (GeneratedBy)
514   Возвращает const_cast<UPropertyBag*>(Variables.GetPropertyBagStruct())
516 Возвращает GetClass()
```

<a id="sym-729287"></a>

## URigVMHost::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 519 · function

```
uint8 * URigVMHost::GetVariablesMemory()
```

AST · строки 519–526

```
521 Если (GeneratedBy)
523   Возвращает Variables.GetMutableValue().GetMemory()
525 Возвращает (uint8*) this
```

<a id="sym-729288"></a>

## URigVMHost::GetVariableByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 528 · function

```
FRigVMExternalVariable URigVMHost::GetVariableByName(const FName & InVariableName) const
```

AST · строки 528–535

```
530 Если (const FProperty* Property = GetVariableProperty(InVariableName))
532   Возвращает FRigVMExternalVariable::Make(GetVariableGuid(InVariableName), Property, const_cast<URigVMHost*>(this)->GetVariablesMemory())
534 Возвращает FRigVMExternalVariable()
```

<a id="sym-729289"></a>

## URigVMHost::GetPublicVariableByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 537 · function

```
FRigVMExternalVariable URigVMHost::GetPublicVariableByName(const FName & InVariableName) const
```

AST · строки 537–544

```
539 Если (const FProperty* Property = GetPublicVariableProperty(InVariableName))
541   Возвращает FRigVMExternalVariable::Make(GetVariableGuid(InVariableName), Property, const_cast<URigVMHost*>(this)->GetVariablesMemory())
543 Возвращает FRigVMExternalVariable()
```

<a id="sym-729290"></a>

## URigVMHost::GetScriptAccessibleVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 546 · function

```
TArray<FName> URigVMHost::GetScriptAccessibleVariables() const
```

AST · строки 546–555

```
548 Объявляет — TArray<FRigVMExternalVariable> PublicVariables = GetPublicVariables();
549 Объявляет — TArray<FName> Names;
550 Перебор — for (const FRigVMExternalVariable& PublicVariable : PublicVariables)
552   Вызывает Names.Add(PublicVariable.GetName())
554 Возвращает Names
```

<a id="sym-729291"></a>

## URigVMHost::GetVariableType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 557 · function

```
FName URigVMHost::GetVariableType(const FName & InVariableName) const
```

AST · строки 557–565

```
559 Объявляет — const FRigVMExternalVariable PublicVariable = GetPublicVariableByName(InVariableName);
560 Если (PublicVariable.IsValid(true /* allow nullptr */))
562   Возвращает PublicVariable.GetExtendedCPPType()
564 Возвращает NAME_None
```

<a id="sym-729292"></a>

## URigVMHost::GetVariableAsString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 567 · function

```
FString URigVMHost::GetVariableAsString(const FName & InVariableName) const
```

AST · строки 567–581

```
569 Ветка препроцессора — #if WITH_EDITOR
570   Если (const FProperty* Property = GetVariableProperty(InVariableName))
572     Объявляет — FString Result;
573     Объявляет — const uint8* Container = const_cast<URigVMHost*>(this)->GetVariablesMemory();
574     Если (FBlueprintEditorUtils::PropertyValueToString(Property, Container, Result, nullptr))
576       Возвращает Result
580 Возвращает FString()
```

<a id="sym-729293"></a>

## URigVMHost::SetVariableFromString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 583 · function

```
bool URigVMHost::SetVariableFromString(const FName & InVariableName,const FString & InValue)
```

AST · строки 583–593

```
585 Ветка препроцессора — #if WITH_EDITOR
586   Если (const FProperty* Property = GetVariableProperty(InVariableName))
588     Объявляет — uint8* Container = GetVariablesMemory();
589     Возвращает FBlueprintEditorUtils::PropertyValueFromString(Property, InValue, Container, nullptr)
592 Возвращает false
```

<a id="sym-729294"></a>

## URigVMHost::InvalidateCachedMemory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 595 · function

```
void URigVMHost::InvalidateCachedMemory()
```

AST · строки 595–601

```
597 Если (VM)
599   Вызывает VM->InvalidateCachedMemory(GetRigVMExtendedExecuteContext())
```

<a id="sym-729295"></a>

## URigVMHost::RecreateCachedMemory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 603 · function

```
void URigVMHost::RecreateCachedMemory()
```

AST · строки 603–609

```
605 Если (VM)
607   Вызывает RequestInit()
```

<a id="sym-729296"></a>

## URigVMHost::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 611 · function

```
bool URigVMHost::Execute(const FName & InEventName)
```

AST · строки 611–768

```
613 Если (!CanExecute())
615   Возвращает false
618 Объявляет — bool bJustRanInit = false;
619 Если (bRequiresInitExecution)
621   Объявляет — const TGuardValue<float> AbsoluteTimeGuard(AbsoluteTime, AbsoluteTime);
622   Объявляет — const TGuardValue<float> DeltaTimeGuard(DeltaTime, DeltaTime);
623   Если (!InitializeVM(InEventName))
625     Возвращает false
627   Записывает в bJustRanInit значение true
630 Если (EventQueueToRun.IsEmpty())
632   Записывает в EventQueueToRun значение EventQueue
635 Объявляет — const bool bIsEventInQueue = EventQueueToRun.Contains(InEventName);
636 Объявляет — const bool bIsEventFirstInQueue = !EventQueueToRun.IsEmpty() && EventQueueToRun[0] == InEventName;
637 Объявляет — const bool bIsEventLastInQueue = !EventQueueToRun.IsEmpty() && EventQueueToRun.Last() == InEventName;
639 Вызывает ensure(!HasAnyFlags(RF_ClassDefaultObject))
641 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
643 Объявляет — TGuardValue<TFunction<void(const FName& InEventName)>> OnExecutionReachedExitCallback(ExtendedExecuteContext.OnExecutionReachedExitCallback, TFunction<void(const FName & InEventName)>([this](const FName& InEventName) { HandleExecutionReachedExit(InEventName); }));
648 Объявляет — FRigVMExecuteContext& PublicContext = ExtendedExecuteContext.GetPublicData<>();
649 Вызывает PublicContext.SetDeltaTime(DeltaTime)
650 Вызывает PublicContext.SetAbsoluteTime(AbsoluteTime)
651 Вызывает PublicContext.SetFramesPerSecond(GetCurrentFramesPerSecond())
652 Ветка препроцессора — #if WITH_EDITOR
653   Вызывает PublicContext.SetHostBeingDebugged(bIsBeingDebugged)
655 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
656   Вызывает PublicContext.SetHostPlayingRewindDebugTrace(bIsPlayingRewindDebugTrace)
658 Вызывает PublicContext.SetOwningComponent(GetOwningSceneComponent())
659 Ветка препроцессора — #if UE_RIGVM_DEBUG_EXECUTION
660   Записывает в PublicContext.bDebugExecution значение bDebugExecutionEnabled
663 Объявляет — TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAssetInterface = GeneratedBy;
664 Ветка препроцессора — #if WITH_EDITOR
665   Вызывает ExtendedExecuteContext.SetInstructionVisitInfo(&InstructionVisitInfo)
667   Если (!RuntimeAssetInterface)
669     Записывает в RuntimeAssetInterface значение GetClass()
672   Вызывает ExtendedExecuteContext.SetDebugInfo(DebugInfo, false)
674   Если (IsProfilingEnabled())
676     Вызывает ExtendedExecuteContext.SetProfilingInfo(&ProfilingInfo)
678   Иначе
680     Вызывает ExtendedExecuteContext.SetProfilingInfo(nullptr)
685 Если (!bIsEventInQueue || bIsEventFirstInQueue)
687   Если (!IsReadOnly())
689     Вызывает DrawInterface.Reset()
692 Вызывает PublicContext.SetDrawInterface(&DrawInterface)
697 Если (RuntimeAssetInterface && !HasAnyFlags(RF_ClassDefaultObject))
699   Записывает в DrawContainer значение RuntimeAssetInterface->GetDrawContainer()
701 Вызывает PublicContext.SetDrawContainer(&DrawContainer)
704 Если (IsExecuting())
706   Вызывает UE_LOGF(LogRigVM, Warning, "%ls: Execute is being called recursively.", *GetPathName())
707   Возвращает false
710 Если (ExecutedEvent.IsBound())
712   Объявляет — FRigVMBracketScope BracketScope(ExecuteBracket);
713   Вызывает PreExecutedEvent.Broadcast(this, InEventName)
716 Объявляет — const bool bSuccess = Execute_Internal(InEventName);
718 Ветка препроцессора — #if WITH_EDITOR
721   Если (RigVMLog != nullptr && bEnableLogging)
723     Если (bJustRanInit)
725       Вызывает RigVMLog->KnownMessages.Reset()
726       Вызывает LoggedMessages.Reset()
728     Иначе
728       Если (bIsEventLastInQueue)
730         Перебор — for (const FRigVMLog::FLogEntry& Entry : RigVMLog->Entries)
732           Если (Entry.FunctionName == NAME_None || Entry.InstructionIndex == INDEX_NONE || Entry.Message.IsEmpty())
734             Переходит к следующей итерации — continue;
737           Объявляет — FString PerInstructionMessage = FString::Printf( TEXT("Instruction[%d] '%s': '%s'"), Entry.InstructionIndex, *Entry.FunctionName.ToString(), *Entry.Message );
745           Вызывает LogOnce(Entry.Severity, Entry.InstructionIndex, PerInstructionMessage)
751 Если (!bIsEventInQueue || bIsEventLastInQueue)
753   Записывает в DeltaTime значение 0.f
756 Если (ExecutedEvent.IsBound())
758   Объявляет — FRigVMBracketScope BracketScope(ExecuteBracket);
759   Вызывает ExecutedEvent.Broadcast(this, InEventName)
762 Если (PublicContext.GetDrawInterface() && PublicContext.GetDrawContainer() && bIsEventLastInQueue)
764   Вызывает PublicContext.GetDrawInterface()->Instructions.Append(PublicContext.GetDrawContainer()->Instructions)
767 Возвращает bSuccess
```

<a id="sym-729297"></a>

## URigVMHost::Execute::__anonf0506b0f0302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 644 · function

```
URigVMHost::Execute::__anonf0506b0f0302(const FName& InEventName)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this]
645 Вызывает HandleExecutionReachedExit(InEventName)
```

<a id="sym-729298"></a>

## URigVMHost::DisableExecution

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 770 · function

```
bool URigVMHost::DisableExecution()
```

AST · строки 770–773

```
772 Возвращает CVarRigVMDisableExecutionAll->GetInt() == 1
```

<a id="sym-729299"></a>

## URigVMHost::TraceConstantData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 777 · function

```
void URigVMHost::TraceConstantData(FRigVMTraceArchiveWriter & InArchive) const
```

AST · строки 777–785

```
779 Вызывает InArchive.UsingCustomVersion(FRigVMObjectVersion::GUID)
781 Объявляет — uint32 VMHash = VM ? VM->GetVMHash() : 0;
782 Операция — InArchive << VMHash
783 Объявляет — uint32 ByteCodeHash = VM ? VM->GetByteCode().GetByteCodeHash() : 0;
784 Операция — InArchive << ByteCodeHash
```

<a id="sym-729300"></a>

## URigVMHost::MatchesTracedConstantData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 787 · function

```
bool URigVMHost::MatchesTracedConstantData(FRigVMTraceArchiveReader & InArchive) const
```

AST · строки 787–797

```
789 Объявляет — const uint32 ExpectedVMHash = VM ? VM->GetVMHash() : 0;
790 Объявляет — uint32 VMHash = 0;
791 Операция — InArchive << VMHash
792 Объявляет — const uint32 ExpectedByteCodeHash = VM ? VM->GetByteCode().GetByteCodeHash() : 0;
793 Объявляет — uint32 ByteCodeHash = 0;
794 Операция — InArchive << ByteCodeHash
796 Возвращает VMHash == ExpectedVMHash && ByteCodeHash == ExpectedByteCodeHash
```

<a id="sym-729301"></a>

## URigVMHost::LoadTracedConstantData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 799 · function

```
void URigVMHost::LoadTracedConstantData(FRigVMTraceArchiveReader & InArchive)
```

AST · строки 799–802

```
800 Пустое тело функции.
```

<a id="sym-729302"></a>

## URigVMHost::TraceExecuteData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 804 · function

```
void URigVMHost::TraceExecuteData(FRigVMTraceArchiveWriter & InArchive) const
```

AST · строки 804–812

```
806 Вызывает InArchive.UsingCustomVersion(FRigVMObjectVersion::GUID)
808 Объявляет — const FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
810 Объявляет — TArray<FName> CurrentEventQueue = EventQueue;
811 Операция — InArchive << CurrentEventQueue
```

<a id="sym-729303"></a>

## URigVMHost::LoadTracedExecuteData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 814 · function

```
void URigVMHost::LoadTracedExecuteData(FRigVMTraceArchiveReader & InArchive)
```

AST · строки 814–821

```
816 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
818 Объявляет — TArray<FName> CurrentEventQueue;
819 Операция — InArchive << CurrentEventQueue
820 Записывает в EventQueue значение CurrentEventQueue
```

<a id="sym-729304"></a>

## URigVMHost::InitializeCDOVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 825 · function

```
bool URigVMHost::InitializeCDOVM()
```

AST · строки 825–836

```
827 Вызывает check(VM != nullptr)
828 Вызывает check(VM->HasAnyFlags(RF_ClassDefaultObject | RF_DefaultSubObject))
830 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
833 Вызывает VM->ClearExternalVariables(ExtendedExecuteContext)
834 Вызывает VM->SetExternalVariableDefs(GetExternalVariablesImpl(false))
835 Возвращает VM->Initialize(ExtendedExecuteContext)
```

<a id="sym-729305"></a>

## URigVMHost::Execute_Internal

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 838 · function

```
bool URigVMHost::Execute_Internal(const FName & InEventName)
```

AST · строки 838–899

```
840 Если (VM == nullptr)
842   Возвращает false
845 Если (IsReadOnly())
847   Возвращает true
850 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
852 Объявляет — static constexpr TCHAR InvalidatedVMFormat[] = TEXT("%s: Invalidated VM - aborting execution.");
853 Если (VM->IsNativized())
855   Если (!IsValidLowLevel() || !VM->IsValidLowLevel())
858     Вызывает UE_LOG(LogRigVM, Warning, InvalidatedVMFormat, *GetClass()->GetName())
859     Возвращает false
862 Иначе
865   Если (!VM->IsContextValidForExecution(ExtendedExecuteContext) || !IsValidLowLevel() || !VM->IsValidLowLevel() )
870     Вызывает UE_LOG(LogRigVM, Warning, InvalidatedVMFormat, *GetClass()->GetName())
871     Возвращает false
875 Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
876   Объявляет — const uint64 StartCycles = FPlatformTime::Cycles64();
877   Если (ProfilingRunsLeft <= 0)
879     Записывает в ProfilingRunsLeft значение UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
880     Записывает в AccumulatedCycles значение 0
884 Объявляет — const bool bSuccess = VM->ExecuteVM(ExtendedExecuteContext, InEventName) != ERigVMExecuteResult::Failed;
886 Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
887   Объявляет — const uint64 EndCycles = FPlatformTime::Cycles64();
888   Объявляет — const uint64 Cycles = EndCycles - StartCycles;
889   Обновляет AccumulatedCycles операцией += с Cycles
890   Операция — ProfilingRunsLeft--
891   Если (ProfilingRunsLeft == 0)
893     Объявляет — const double Milliseconds = FPlatformTime::ToMilliseconds64(AccumulatedCycles);
894     Вызывает UE_LOGF(LogRigVM, Display, "%ls: %d runs took %.03lfms.", *GetClass()->GetName(), UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM, Milliseconds)
898 Возвращает bSuccess
```

<a id="sym-729306"></a>

## URigVMHost::SupportsEvent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 901 · function

```
bool URigVMHost::SupportsEvent(const FName & InEventName) const
```

AST · строки 901–908

```
903 Если (VM)
905   Возвращает VM->ContainsEntry(InEventName)
907 Возвращает false
```

<a id="sym-729307"></a>

## URigVMHost::GetSupportedEvents

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 910 · function

```
const TArray<FName> & URigVMHost::GetSupportedEvents() const
```

Границы Ctags · строки 910–919

```
912 Если (VM)
914   Возвращает VM->GetEntryNames()
917 Объявляет — static const TArray<FName> EmptyEvents;
918 Возвращает EmptyEvents
```

<a id="sym-729308"></a>

## URigVMHost::ExecuteEvent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 921 · function

```
bool URigVMHost::ExecuteEvent(const FName & InEventName)
```

AST · строки 921–930

```
923 Если (SupportsEvent(InEventName))
925   Объявляет — TGuardValue<TArray<FName>> EventQueueGuard(EventQueue, {InEventName});
926   Вызывает Evaluate_AnyThread()
927   Возвращает true
929 Возвращает false
```

<a id="sym-729309"></a>

## URigVMHost::RequestInit

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 932 · function

```
void URigVMHost::RequestInit()
```

Выполняет присваивание bRequiresInitExecution из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 932–935

```
934 Записывает в bRequiresInitExecution значение true
```

<a id="sym-729310"></a>

## URigVMHost::RequestRunOnceEvent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 937 · function

```
void URigVMHost::RequestRunOnceEvent(const FName & InEventName,int32 InEventIndex)
```

AST · строки 937–941

```
939 Объявляет — UE::TScopeLock EventQueueToRunOnceLock(GetEventQueueToRunOnceMutex());
940 Вызывает EventsToRunOnce.AddUnique(InEventName)
```

<a id="sym-729311"></a>

## URigVMHost::RemoveRunOnceEvent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 943 · function

```
bool URigVMHost::RemoveRunOnceEvent(const FName & InEventName)
```

AST · строки 943–947

```
945 Объявляет — UE::TScopeLock EventQueueToRunOnceLock(GetEventQueueToRunOnceMutex());
946 Возвращает EventsToRunOnce.Remove(InEventName) > 0
```

<a id="sym-729312"></a>

## URigVMHost::IsRunOnceEvent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 949 · function

```
bool URigVMHost::IsRunOnceEvent(const FName & InEventName) const
```

AST · строки 949–953

```
951 Объявляет — UE::TScopeLock EventQueueToRunOnceLock(GetEventQueueToRunOnceMutex());
952 Возвращает EventsToRunOnce.Contains(InEventName)
```

<a id="sym-729313"></a>

## URigVMHost::SetEventQueue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 955 · function

```
void URigVMHost::SetEventQueue(const TArray<FName> & InEventNames)
```

Выполняет присваивание EventQueue из InEventNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 955–958

```
957 Записывает в EventQueue значение InEventNames
```

<a id="sym-729314"></a>

## URigVMHost::UpdateVMSettings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 960 · function

```
void URigVMHost::UpdateVMSettings()
```

AST · строки 960–983

```
962 Если (VM)
964   Ветка препроцессора — #if WITH_EDITOR
966     Вызывает VMRuntimeSettings.SetLogFunction([this](const FRigVMLogSettings& InLogSettings, const FRigVMExecuteContext* InContext, const FString& Message) { check(InContext); if (RigVMLog) { RigVMLog->Report(InLogSettings, InContext->GetFunctionName(), InContext->GetInstructionIndex(), Message); } else { LogOnce(InLogSettings.Severity, InContext->GetInstructionIndex(), Message); } })
981   Вызывает GetRigVMExtendedExecuteContext().SetRuntimeSettings(VMRuntimeSettings)
```

<a id="sym-729315"></a>

## URigVMHost::UpdateVMSettings::__anonf0506b0f0402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 967 · function

```
URigVMHost::UpdateVMSettings::__anonf0506b0f0402(const FRigVMLogSettings& InLogSettings, const FRigVMExecuteContext* InContext, const FString& Message)
```

Лямбда AST · строки 967–978

```
966 Захват лямбды — [this]
968 Вызывает check(InContext)
970 Если (RigVMLog)
972   Вызывает RigVMLog->Report(InLogSettings, InContext->GetFunctionName(), InContext->GetInstructionIndex(), Message)
974 Иначе
976   Вызывает LogOnce(InLogSettings.Severity, InContext->GetInstructionIndex(), Message)
```

<a id="sym-729316"></a>

## URigVMHost::GetVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 985 · function

```
URigVM * URigVMHost::GetVM()
```

AST · строки 985–993

```
987 Если (VM == nullptr)
989   Вызывает Initialize(true)
990   Вызывает check(VM)
992 Возвращает VM
```

<a id="sym-729317"></a>

## URigVMHost::GetSourceVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 995 · function

```
URigVM * URigVMHost::GetSourceVM() const
```

AST · строки 995–1012

```
997 Объявляет — URigVMHost* CDO = GetClass()->GetDefaultObject<URigVMHost>();
998 Объявляет — URigVM* SourceVM = nullptr;
999 Если (GeneratedBy && GeneratedBy->GetVM())
1001   Записывает в SourceVM значение GeneratedBy->GetVM()
1003 Иначе
1003   Если (CDO && CDO->VM)
1005     Записывает в SourceVM значение CDO->VM
1007   Иначе
1009     Вызывает ensure(false)
1011 Возвращает SourceVM
```

<a id="sym-729318"></a>

## URigVMHost::GetDefaultMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1014 · function

```
const FRigVMMemoryStorageStruct * URigVMHost::GetDefaultMemoryByType(ERigVMMemoryType InMemoryType) const
```

AST · строки 1014–1018

```
1016 Вызывает check(VM)
1017 Возвращает VM->GetDefaultMemoryByType(InMemoryType)
```

<a id="sym-729319"></a>

## URigVMHost::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1020 · function

```
FRigVMMemoryStorageStruct * URigVMHost::GetMemoryByType(ERigVMMemoryType InMemoryType)
```

AST · строки 1020–1024

```
1022 Вызывает check(VM)
1023 Возвращает VM->GetMemoryByType(GetRigVMExtendedExecuteContext(), InMemoryType)
```

<a id="sym-729320"></a>

## URigVMHost::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1026 · function

```
const FRigVMMemoryStorageStruct * URigVMHost::GetMemoryByType(ERigVMMemoryType InMemoryType) const
```

AST · строки 1026–1030

```
1028 Вызывает check(VM)
1029 Возвращает VM->GetMemoryByType(GetRigVMExtendedExecuteContext(), InMemoryType)
```

<a id="sym-729321"></a>

## URigVMHost::GetDebugMemory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1032 · function

```
FRigVMMemoryStorageStruct * URigVMHost::GetDebugMemory(bool bCreateIfRequired)
```

AST · строки 1032–1049

```
1034 Если (bCreateIfRequired)
1036   Если (GetMemoryByType(ERigVMMemoryType::Debug)->Num() == 0)
1038     Если (GetMemoryByType(ERigVMMemoryType::Work)->Num() > 0)
1040       Если (VM)
1043         Возвращает VM->CreateDebugMemory(GetRigVMExtendedExecuteContext())
1048 Возвращает GetMemoryByType(ERigVMMemoryType::Debug)
```

<a id="sym-729322"></a>

## URigVMHost::DrawIntoPDI

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1051 · function

```
void URigVMHost::DrawIntoPDI(FPrimitiveDrawInterface * PDI,const FTransform & InTransform)
```

AST · строки 1051–1110

```
1053 Перебор — for (const FRigVMDrawInstruction& Instruction : DrawInterface)
1055   Если (!Instruction.IsValid())
1057     Переходит к следующей итерации — continue;
1060   Объявляет — FTransform InstructionTransform = Instruction.Transform * InTransform;
1061   Выбор ветви — switch (Instruction.PrimitiveType)
1063     Ветка ERigVMDrawSettings::Points
1065       Перебор — for (const FVector& Point : Instruction.Positions)
1067         Вызывает PDI->DrawPoint(InstructionTransform.TransformPosition(Point), Instruction.Color, Instruction.Thickness, SDPG_Foreground)
1069       Выходит из ближайшего цикла или switch — break;
1071     Ветка ERigVMDrawSettings::Lines
1073       Объявляет — const TArray<FVector>& Points = Instruction.Positions;
1074       Вызывает PDI->AddReserveLines(SDPG_Foreground, Points.Num() / 2, false, Instruction.Thickness > SMALL_NUMBER)
1075       Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex += 2)
1077         Вызывает PDI->DrawLine(InstructionTransform.TransformPosition(Points[PointIndex]), InstructionTransform.TransformPosition(Points[PointIndex + 1]), Instruction.Color, SDPG_Foreground, Instruction.Thickness)
1079       Выходит из ближайшего цикла или switch — break;
1081     Ветка ERigVMDrawSettings::LineStrip
1083       Объявляет — const TArray<FVector>& Points = Instruction.Positions;
1084       Вызывает PDI->AddReserveLines(SDPG_Foreground, Points.Num() - 1, false, Instruction.Thickness > SMALL_NUMBER)
1085       Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
1087         Вызывает PDI->DrawLine(InstructionTransform.TransformPosition(Points[PointIndex]), InstructionTransform.TransformPosition(Points[PointIndex + 1]), Instruction.Color, SDPG_Foreground, Instruction.Thickness)
1089       Выходит из ближайшего цикла или switch — break;
1091     Ветка ERigVMDrawSettings::DynamicMesh
1093       Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1094       Вызывает MeshBuilder.AddVertices(Instruction.MeshVerts)
1095       Вызывает MeshBuilder.AddTriangles(Instruction.MeshIndices)
1096       Вызывает MeshBuilder.Draw(PDI, InstructionTransform.ToMatrixWithScale(), Instruction.MaterialRenderProxy, SDPG_World/*SDPG_Foreground*/)
1097       Выходит из ближайшего цикла или switch — break;
1099     Ветка ERigVMDrawSettings::Text
1102       Выходит из ближайшего цикла или switch — break;
1104     Ветка default
1106       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-729323"></a>

## URigVMHost::DrawIntoCanvas

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1112 · function

```
void URigVMHost::DrawIntoCanvas(FCanvas * Canvas,const FSceneView * View,const FTransform & InTransform)
```

AST · строки 1112–1154

```
1114 Если (!Canvas || !View)
1116   Завершает вызов без значения
1119 Объявляет — const UFont* Font = GEngine ? GEngine->GetSmallFont() : nullptr;
1120 Если (!Font)
1122   Завершает вызов без значения
1125 Перебор — for (const FRigVMDrawInstruction& Instruction : DrawInterface)
1127   Если (Instruction.PrimitiveType != ERigVMDrawSettings::Text || !Instruction.IsValid())
1129     Переходит к следующей итерации — continue;
1132   Объявляет — const FTransform InstructionTransform = Instruction.Transform * InTransform;
1133   Объявляет — const FVector WorldPos = InstructionTransform.TransformPosition(Instruction.Positions[0]);
1137   Объявляет — const FVector4 ScreenPoint = View->WorldToScreen(WorldPos);
1138   Если (ScreenPoint.W <= 0.0f)
1140     Переходит к следующей итерации — continue;
1143   Объявляет — FVector2D ScreenPos;
1144   Если (!View->ScreenToPixel(ScreenPoint, ScreenPos))
1146     Переходит к следующей итерации — continue;
1149   Объявляет — FCanvasTextItem TextItem(ScreenPos, FText::FromString(Instruction.Text), Font, Instruction.Color);
1150   Записывает в TextItem.Scale значение FVector2D(FMath::Max(Instruction.FontScale, 0.0f))
1151   Вызывает TextItem.EnableShadow(FLinearColor::Black)
1152   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-729324"></a>

## URigVMHost::GetOwningSceneComponent

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1156 · function

```
USceneComponent * URigVMHost::GetOwningSceneComponent()
```

AST · строки 1156–1159

```
1158 Возвращает GetTypedOuter<USceneComponent>()
```

<a id="sym-729325"></a>

## URigVMHost::PostInitInstanceIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1161 · function

```
void URigVMHost::PostInitInstanceIfRequired()
```

Передаёт управление Variables.Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1161–1164

```
1163 Вызывает Variables.Refresh()
```

<a id="sym-729326"></a>

## URigVMHost::SwapVMToNativizedIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1166 · function

```
void URigVMHost::SwapVMToNativizedIfRequired(UClass * InNativizedClass)
```

AST · строки 1166–1252

```
1168 Если (HasAnyFlags(RF_NeedPostLoad))
1170   Завершает вызов без значения
1173 Если (VM == nullptr)
1175   Завершает вызов без значения
1178 Объявляет — const bool bNativizedVMEnabled = AreNativizedVMsEnabled();
1181 Если (InNativizedClass == nullptr && bNativizedVMEnabled)
1183   Объявляет — const uint32 Hash = VM->GetVMHash();
1184   Если (LastNativizedVMHash.Get(0) == Hash && WeakNativizedVMClass.IsSet())
1186     Записывает в InNativizedClass значение WeakNativizedVMClass.GetValue().Get()
1188   Иначе
1190     Объявляет — const TArray<FRigVMExternalVariableDef> ExternalVariableDefs = RigVMTypeUtils::GetExternalVariableDefs(GetExternalVariables());
1191     Если (!HasAnyFlags(RF_ClassDefaultObject))
1193       Если (URigVM* SourceVM = GetSourceVM())
1195         Если (SourceVM->IsNativized())
1197           Записывает в InNativizedClass значение SourceVM->GetClass()
1199         Иначе
1201           Записывает в InNativizedClass значение SourceVM->GetNativizedClass(Hash)
1205     Иначе
1207       Записывает в InNativizedClass значение VM->GetNativizedClass(Hash)
1210     Записывает в LastNativizedVMHash значение Hash
1211     Записывает в WeakNativizedVMClass значение InNativizedClass
1215 Если (VM->IsNativized())
1217   Если ((InNativizedClass == nullptr) || !bNativizedVMEnabled)
1219     Записывает в VM значение GetSourceVM()
1220     Вызывает GetRigVMExtendedExecuteContext().ResetNumExecutions()
1221     Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
1222       Записывает в ProfilingRunsLeft значение 0
1223       Записывает в AccumulatedCycles значение 0
1227 Иначе
1229   Если (InNativizedClass && bNativizedVMEnabled)
1231     Ветка препроцессора — #if WITH_EDITOR
1232       Объявляет — URigVM* SourceVM = VM;
1234     Записывает в VM значение InNativizedClass->GetDefaultObject<URigVM>()
1235     Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
1236       Записывает в ProfilingRunsLeft значение 0
1237       Записывает в AccumulatedCycles значение 0
1240     Ветка препроцессора — #if WITH_EDITOR
1244       Если (URigVMNativized* NativizedVM = Cast<URigVMNativized>(VM))
1246         Вызывает NativizedVM->SetSourceVM(SourceVM)
1248       Вызывает GetRigVMExtendedExecuteContext().ResetNumExecutions()
```

<a id="sym-729327"></a>

## URigVMHost::AreNativizedVMsEnabled

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1254 · function

```
bool URigVMHost::AreNativizedVMsEnabled() const
```

AST · строки 1254–1261

```
1256 Ветка препроцессора — #if WITH_EDITOR
1257   Возвращает bEnableNativizedVMs && (CVarRigVMEnableNativizedVMs->GetInt() != 0)
1258   Ветка препроцессора — #else
1259     Возвращает CVarRigVMEnableNativizedVMs->GetInt() != 0
```

<a id="sym-729328"></a>

## URigVMHost::CanSwapVMToNativized

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1263 · function

```
bool URigVMHost::CanSwapVMToNativized() const
```

AST · строки 1263–1288

```
1265 Если (VM == nullptr)
1267   Возвращает false
1270 Если (VM->IsNativized())
1272   Возвращает true
1275 Объявляет — const uint32 Hash = VM->GetVMHash();
1276 Если (LastNativizedVMHash.Get(0) != Hash || !WeakNativizedVMClass.IsSet())
1278   Записывает в LastNativizedVMHash значение Hash
1279   Записывает в WeakNativizedVMClass значение VM->GetNativizedClass(LastNativizedVMHash.GetValue())
1282 Если (WeakNativizedVMClass.IsSet())
1284   Возвращает WeakNativizedVMClass.GetValue().IsValid()
1287 Возвращает false
```

<a id="sym-729329"></a>

## URigVMHost::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1291 · function

```
void URigVMHost::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1291–1296

```
1293 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1294 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(URigVM::StaticClass()))
1295 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(URigVMMemoryStorage::StaticClass()))
```

<a id="sym-729330"></a>

## URigVMHost::GetDebugExecutionString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1299 · function

```
const FString URigVMHost::GetDebugExecutionString()
```

AST · строки 1299–1308

```
1301 Объявляет — TGuardValue<bool> DebugExecutionGuard(bDebugExecutionEnabled, true);
1302 Объявляет — FRigVMExecuteContext& PublicContext = GetRigVMExtendedExecuteContext().GetPublicData<FRigVMExecuteContext>();
1303 Вызывает PublicContext.DebugMemoryString.Reset()
1305 Вызывает Evaluate_AnyThread()
1307 Возвращает PublicContext.DebugMemoryString
```

<a id="sym-729331"></a>

## URigVMHost::SetRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1312 · function

```
void URigVMHost::SetRigVMExtendedExecuteContext(FRigVMExtendedExecuteContext * InRigVMExtendedExecuteContext)
```

AST · строки 1312–1323

```
1314 Если (RigVMExtendedExecuteContext)
1316   Записывает в RigVMExtendedExecuteContext->Host значение nullptr
1318 Записывает в RigVMExtendedExecuteContext значение InRigVMExtendedExecuteContext
1319 Если (RigVMExtendedExecuteContext)
1321   Записывает в RigVMExtendedExecuteContext->Host значение this
```

<a id="sym-729332"></a>

## URigVMHost::ResolveUserDefinedTypeById

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1325 · function

```
UObject * URigVMHost::ResolveUserDefinedTypeById(const FString & InTypeName) const
```

AST · строки 1325–1346

```
1327 Объявляет — const FSoftObjectPath* ResultPathPtr = UserDefinedStructGuidToPathName.Find(InTypeName);
1328 Если (ResultPathPtr == nullptr)
1330   Записывает в ResultPathPtr значение UserDefinedEnumToPathName.Find(InTypeName)
1333 Если (ResultPathPtr == nullptr)
1335   Возвращает nullptr
1338 Если (UObject* TypeObject = ResultPathPtr->TryLoad())
1341   Вызывает const_cast<URigVMHost*>(this)->UserDefinedTypesInUse.Add(TypeObject)
1342   Возвращает TypeObject
1345 Возвращает nullptr
```

<a id="sym-729333"></a>

## URigVMHost::PostInitInstance

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1348 · function

```
void URigVMHost::PostInitInstance(URigVMHost * InCDO)
```

AST · строки 1348–1399

```
1350 Объявляет — const EObjectFlags SubObjectFlags = HasAnyFlags(RF_ClassDefaultObject) ? RF_Public | RF_DefaultSubObject : RF_Transient | RF_Transactional;
1355 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
1357 Вызывает ExtendedExecuteContext.SetContextPublicDataStruct(GetPublicContextStruct())
1359 Ветка препроцессора — #if WITH_EDITOR
1360   Вызывает ExtendedExecuteContext.GetPublicData<>().SetLog(RigVMLog)
1363 Вызывает UpdateVMSettings()
1365 Если (!HasAnyFlags(RF_ClassDefaultObject))
1367   Если (InCDO)
1369     Вызывает ensure(VM == nullptr || VM == InCDO->GetVM())
1370     Если (VM == nullptr)
1372       Записывает в VM значение InCDO->GetVM()
1376 Иначе
1379   Если (VM == nullptr)
1381     Записывает в VM значение NewObject<URigVM>(this, TEXT("RigVM_VM"), SubObjectFlags)
1392   Если (GetClass()->IsNative())
1394     Вызывает VM->AddToRoot()
1398 Вызывает RequestInit()
```

<a id="sym-729334"></a>

## URigVMHost::PostInitProperties

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1401 · function

```
void URigVMHost::PostInitProperties()
```

AST · строки 1401–1413

```
1404 Вызывает Super::PostInitProperties()
1406 Если (!HasAnyFlags(RF_ClassDefaultObject))
1408   Если (GeneratedBy)
1410     Вызывает PostInitInstance(nullptr)
```

<a id="sym-729335"></a>

## URigVMHost::GenerateUserDefinedDependenciesData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1415 · function

```
void URigVMHost::GenerateUserDefinedDependenciesData(FRigVMExtendedExecuteContext & InContext)
```

AST · строки 1415–1438

```
1417 Если (VM)
1419   Объявляет — const TArray<const UObject*> UserDefinedDependencies = GetUserDefinedDependencies({ GetDefaultMemoryByType(ERigVMMemoryType::Literal), GetDefaultMemoryByType(ERigVMMemoryType::Work) });
1420   Вызывает UserDefinedStructGuidToPathName.Reset()
1421   Вызывает UserDefinedEnumToPathName.Reset()
1422   Вызывает UserDefinedTypesInUse.Reset()
1424   Перебор — for (const UObject* UserDefinedDependency : UserDefinedDependencies)
1426     Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(UserDefinedDependency))
1428       Объявляет — const FString GuidBasedName = RigVMTypeUtils::GetUniqueStructTypeName(UserDefinedStruct);
1429       Вызывает UserDefinedStructGuidToPathName.Add(GuidBasedName, UserDefinedStruct)
1431     Иначе
1431       Если (const UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(UserDefinedDependency))
1433         Объявляет — const FString EnumName = RigVMTypeUtils::CPPTypeFromEnum(UserDefinedEnum);
1434         Вызывает UserDefinedEnumToPathName.Add(EnumName, UserDefinedEnum)
```

<a id="sym-729336"></a>

## URigVMHost::GetUserDefinedDependencies

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1440 · function

```
TArray<const UObject * > URigVMHost::GetUserDefinedDependencies(const TArray<const FRigVMMemoryStorageStruct * > InMemory)
```

AST · строки 1440–1479

```
1442 Объявляет — TArray<const UObject*> Dependencies;
1443 Перебор — for (const FRigVMMemoryStorageStruct* MemoryStorage : InMemory)
1445   Если (MemoryStorage)
1447     Вызывает MemoryStorage->GetUserDefinedDependencies(Dependencies)
1451 Объявляет — const TArray<const FRigVMFunction*>& Functions = VM->GetFunctions();
1452 Перебор — for (const FRigVMFunction* Function : Functions)
1454   Объявляет — FRigVMRegistry_NoLock* Registry = VM->GetLocalizedRegistry();
1458   Объявляет — TUniquePtr<FRigVMRegistryReadLock> ReadLock;
1459   Если (Registry == nullptr)
1461     Объявляет — FRigVMRegistry_RWLock& RegistryRef = FRigVMRegistry_RWLock::Get();
1462     Записывает в Registry значение &RegistryRef
1463     Записывает в ReadLock значение MakeUnique<FRigVMRegistryReadLock>(RegistryRef)
1466   Объявляет — const TArray<TRigVMTypeIndex>& TypeIndices = Function->GetArgumentTypeIndices_NoLock(Registry->GetHandle_NoLock());
1467   Перебор — for (const TRigVMTypeIndex& TypeIndex : TypeIndices)
1469     Объявляет — const FRigVMTemplateArgumentType& Type = Registry->GetType_NoLock(TypeIndex);
1470     Если (Cast<UUserDefinedStruct>(Type.CPPTypeObject) || Cast<UUserDefinedEnum>(Type.CPPTypeObject))
1473       Вызывает Dependencies.AddUnique(Type.CPPTypeObject)
1478 Возвращает Dependencies
```

<a id="sym-729337"></a>

## URigVMHost::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1481 · function

```
const TArray<FString> & URigVMHost::GetRequiredPlugins() const
```

Границы Ctags · строки 1481–1484

```
1483 Возвращает RequiredPlugins
```

<a id="sym-729338"></a>

## URigVMHost::GenerateRequiredPluginsData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1486 · function

```
void URigVMHost::GenerateRequiredPluginsData(FRigVMExtendedExecuteContext & InContext)
```

AST · строки 1486–1507

```
1488 Вызывает RequiredPlugins.Reset()
1489 Если (VM)
1491   Вызывает VM->GetRequiredPlugins(RequiredPlugins)
1494 Объявляет — const TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariables();
1495 Перебор — for (const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
1497   Если (!ExternalVariable.GetCPPTypeObject())
1499     Переходит к следующей итерации — continue;
1501   Объявляет — const FString PluginName = RigVMTypeUtils::GetPluginName(ExternalVariable.GetCPPTypeObject());
1502   Если (!PluginName.IsEmpty())
1504     Вызывает RequiredPlugins.AddUnique(PluginName)
```

<a id="sym-729339"></a>

## URigVMHost::EnableNativizedVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1511 · function

```
void URigVMHost::EnableNativizedVM(bool bEnable)
```

AST · строки 1511–1519

```
1513 Если (bEnableNativizedVMs == bEnable)
1515   Завершает вызов без значения
1517 Записывает в bEnableNativizedVMs значение bEnable
1518 Вызывает Initialize(true)
```

<a id="sym-729340"></a>

## URigVMHost::HandleExecutionReachedExit

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1523 · function

```
void URigVMHost::HandleExecutionReachedExit(const FName & InEventName)
```

AST · строки 1523–1529

```
1525 Если (bAccumulateTime)
1527   Обновляет AbsoluteTime операцией += с DeltaTime
```

<a id="sym-729341"></a>

## URigVMHost::GetExternalVariablesImpl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1531 · function

```
TArray<FRigVMExternalVariable> URigVMHost::GetExternalVariablesImpl(bool bFallbackToBlueprint) const
```

AST · строки 1531–1639

```
1533 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables;
1535 Если (GeneratedBy)
1537   Объявляет — URigVMHost* MutableThis = const_cast<URigVMHost*>(this);
1538   Объявляет — FRigVMPropertyBag& MutableVariables = MutableThis->Variables;
1539   Записывает в ExternalVariables значение GeneratedBy->GetExternalVariables()
1541   Если (MutableVariables.Num() != ExternalVariables.Num())
1543     Вызывает GeneratedBy->InitializeVariables(MutableThis)
1544     Записывает в ExternalVariables значение GeneratedBy->GetExternalVariables()
1546   Иначе
1548     Цикл — for (int32 VariableIndex = 0; VariableIndex < MutableVariables.Num(); VariableIndex++)
1550       Если (!MutableVariables.GetProperty(VariableIndex)->SameType(ExternalVariables[VariableIndex].GetProperty()))
1552         Вызывает GeneratedBy->InitializeVariables(MutableThis)
1553         Записывает в ExternalVariables значение GeneratedBy->GetExternalVariables()
1554         Выходит из ближайшего цикла или switch — break;
1559   Перебор — for (FRigVMExternalVariable& Variable : ExternalVariables)
1561     Вызывает Variable.SetMemory(MutableVariables.GetDataByName<uint8>(Variable.GetName()))
1564 Иначе
1566   Цикл — for (TFieldIterator<FProperty> PropertyIt(GetClass()); PropertyIt; ++PropertyIt)
1568     Объявляет — FProperty* Property = *PropertyIt;
1569     Если (Property->IsNative())
1571       Переходит к следующей итерации — continue;
1574     Объявляет — const FGuid Guid = Cast<UBlueprintGeneratedClass>(GetClass())->FindBlueprintPropertyGuidFromName(Property->GetFName());
1575     Объявляет — FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(Guid, Property, (UObject*)this);
1576     Если (!ExternalVariable.IsValid())
1578       Вызывает UE_LOGF(LogRigVM, Warning, "%ls: Property '%ls' of type '%ls' is not supported.", *GetClass()->GetName(), *Property->GetName(), *Property->GetCPPType())
1579       Переходит к следующей итерации — continue;
1582     Вызывает ExternalVariables.Add(ExternalVariable)
1585   Ветка препроцессора — #if WITH_EDITOR
1587     Если (bFallbackToBlueprint)
1592       Если (UBlueprint* Blueprint = Cast<UBlueprint>(GetClass()->ClassGeneratedBy))
1594         Объявляет — TArray<FRigVMExternalVariable> BlueprintVariables;
1595         Перебор — for (const FBPVariableDescription& VariableDescription : Blueprint->NewVariables)
1597           Объявляет — FRigVMExternalVariable ExternalVariable = RigVMTypeUtils::ExternalVariableFromBPVariableDescription(VariableDescription, GetClass(),(UObject*)this);
1598           Если (ExternalVariable.GetBaseCPPType().IsNone())
1600             Переходит к следующей итерации — continue;
1603           Вызывает ExternalVariable.SetMemory(nullptr)
1604           Вызывает BlueprintVariables.Add(ExternalVariable)
1607         Если (ExternalVariables.Num() != BlueprintVariables.Num())
1609           Возвращает BlueprintVariables
1612         Объявляет — TMap<FName, int32> NameMap;
1613         Цикл — for (int32 Index = 0; Index < ExternalVariables.Num(); Index++)
1615           Вызывает NameMap.Add(ExternalVariables[Index].GetName(), Index)
1618         Перебор — for (FRigVMExternalVariable BlueprintVariable : BlueprintVariables)
1620           Объявляет — const int32* Index = NameMap.Find(BlueprintVariable.GetName());
1621           Если (Index == nullptr)
1623             Возвращает BlueprintVariables
1626           Объявляет — FRigVMExternalVariable ExternalVariable = ExternalVariables[*Index];
1627           Если (!ExternalVariable.IsSameType(BlueprintVariable) || ExternalVariable.IsPublic() != BlueprintVariable.IsPublic())
1630             Возвращает BlueprintVariables
1638 Возвращает ExternalVariables
```

<a id="sym-729342"></a>

## URigVMHost::InstantiateVMFromCDO

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1641 · function

```
void URigVMHost::InstantiateVMFromCDO()
```

AST · строки 1641–1684

```
1643 Если (!HasAnyFlags(RF_ClassDefaultObject))
1645   Вызывает SwapVMToNativizedIfRequired()
1647   Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
1649   Объявляет — URigVMHost* CDO = GetClass()->GetDefaultObject<URigVMHost>();
1650   Объявляет — URigVM* SourceVM = nullptr;
1651   Если (GeneratedBy && GeneratedBy->GetVM())
1653     Записывает в SourceVM значение GeneratedBy->GetVM()
1655   Иначе
1655     Если (CDO && CDO->VM)
1657       Записывает в SourceVM значение CDO->VM
1659     Иначе
1661       Вызывает ensure(false)
1663   Если (VM && SourceVM)
1665     Если (!VM->IsNativized())
1667       Записывает в ExtendedExecuteContext.WorkMemoryStorage значение SourceVM->GetDefaultWorkMemory()
1668       Записывает в ExtendedExecuteContext.DebugMemoryStorage значение FRigVMMemoryStorageStruct(ERigVMMemoryType::Invalid)
1669       Записывает в ExtendedExecuteContext.VMHash значение SourceVM->GetVMHash()
1672   Иначе
1672     Если (VM)
1674       Вызывает VM->Reset(ExtendedExecuteContext)
1675       Вызывает ExtendedExecuteContext.Reset()
1677     Иначе
1679       Вызывает ensure(false)
1683 Вызывает RequestInit()
```

<a id="sym-729343"></a>

## URigVMHost::CopyExternalVariableDefaultValuesFromCDO

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1686 · function

```
void URigVMHost::CopyExternalVariableDefaultValuesFromCDO()
```

AST · строки 1686–1701

```
1688 Если (!HasAnyFlags(RF_ClassDefaultObject))
1690   Объявляет — TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = GeneratedBy;
1691   Если (!RuntimeAsset)
1693     Записывает в RuntimeAsset значение GetClass()
1696   Если (RuntimeAsset)
1698     Вызывает RuntimeAsset->InitializeVariables(this)
```

<a id="sym-729344"></a>

## URigVMHost::InitializeFromCDO

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1703 · function

```
void URigVMHost::InitializeFromCDO()
```

AST · строки 1703–1744

```
1706 Если (!HasAnyFlags(RF_ClassDefaultObject))
1711   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = GeneratedBy)
1713     Если ((VM == nullptr || VM != RuntimeAsset->GetVM()) && RuntimeAsset->GetVM())
1715       Записывает в VM значение RuntimeAsset->GetVM()
1718     Вызывает PostInitInstanceIfRequired()
1721     Записывает в DrawContainer значение RuntimeAsset->GetDrawContainer()
1724     Записывает в VMRuntimeSettings значение RuntimeAsset->GetVMRuntimeSettings()
1726   Иначе
1728     Объявляет — URigVMHost* CDO = GetClass()->GetDefaultObject<URigVMHost>();
1730     Если ((VM == nullptr || VM != CDO->VM) && CDO->VM)
1732       Записывает в VM значение CDO->VM
1735     Вызывает PostInitInstanceIfRequired()
1738     Записывает в DrawContainer значение CDO->DrawContainer
1741     Записывает в VMRuntimeSettings значение CDO->VMRuntimeSettings
```

<a id="sym-729345"></a>

## URigVMHost::CopyVMMemory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1746 · function

```
void URigVMHost::CopyVMMemory(FRigVMExtendedExecuteContext & TargetContext,const FRigVMExtendedExecuteContext & SourceContext)
```

Передаёт управление TargetContext.CopyMemoryStorage с аргументами SourceContext. Сам вызов записан как отдельная инструкция.

AST · строки 1746–1749

```
1748 Вызывает TargetContext.CopyMemoryStorage(SourceContext)
```

<a id="sym-729346"></a>

## URigVMHost::AddAssetUserData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1751 · function

```
void URigVMHost::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 1751–1758

```
1753 Если (InUserData != NULL)
1755   Вызывает RemoveUserDataOfClass(InUserData->GetClass())
1756   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-729347"></a>

## URigVMHost::GetAssetUserDataOfClass

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1760 · function

```
UAssetUserData * URigVMHost::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 1760–1772

```
1762 Объявляет — const TArray<UAssetUserData*>* ArrayPtr = GetAssetUserDataArray();
1763 Цикл — for (int32 DataIdx = 0; DataIdx < ArrayPtr->Num(); DataIdx++)
1765   Объявляет — UAssetUserData* Datum = (*ArrayPtr)[DataIdx];
1766   Если (Datum != NULL && Datum->IsA(InUserDataClass))
1768     Возвращает Datum
1771 Возвращает NULL
```

<a id="sym-729348"></a>

## URigVMHost::RemoveUserDataOfClass

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1774 · function

```
void URigVMHost::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 1774–1796

```
1776 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
1778   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
1779   Если (Datum != NULL && Datum->IsA(InUserDataClass))
1781     Вызывает AssetUserData.RemoveAt(DataIdx)
1782     Завершает вызов без значения
1785 Ветка препроцессора — #if WITH_EDITOR
1786   Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserDataEditorOnly.Num(); DataIdx++)
1788     Объявляет — UAssetUserData* Datum = AssetUserDataEditorOnly[DataIdx];
1789     Если (Datum != NULL && Datum->IsA(InUserDataClass))
1791       Вызывает AssetUserDataEditorOnly.RemoveAt(DataIdx)
1792       Завершает вызов без значения
```

<a id="sym-729349"></a>

## URigVMHost::GetAssetUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1798 · function

```
const TArray<UAssetUserData * > * URigVMHost::GetAssetUserDataArray() const
```

AST · строки 1798–1816

```
1800 Ветка препроцессора — #if WITH_EDITOR
1801   Если (IsRunningCookCommandlet())
1803     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
1805   Иначе
1807     Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
1808     Вызывает CachedAssetUserData.Reset()
1809     Вызывает CachedAssetUserData.Append(AssetUserData)
1810     Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
1811     Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
1813   Ветка препроцессора — #else
1814     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-729350"></a>

## URigVMHost::LogOnce

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMHost.cpp, строка 1820 · function

```
void URigVMHost::LogOnce(EMessageSeverity::Type InSeverity,int32 InInstructionIndex,const FString & InMessage)
```

AST · строки 1820–1852

```
1822 Если (LoggedMessages.Contains(InMessage))
1824   Завершает вызов без значения
1827 Выбор ветви — switch (InSeverity)
1829   Ветка EMessageSeverity::Error
1831     Вызывает UE_LOGF(LogRigVM, Error, "%ls", *InMessage)
1832     Выходит из ближайшего цикла или switch — break;
1834   Ветка EMessageSeverity::PerformanceWarning
1835   Ветка EMessageSeverity::Warning
1837     Вызывает UE_LOGF(LogRigVM, Warning, "%ls", *InMessage)
1838     Выходит из ближайшего цикла или switch — break;
1840   Ветка EMessageSeverity::Info
1842     Вызывает UE_LOGF(LogRigVM, Display, "%ls", *InMessage)
1843     Выходит из ближайшего цикла или switch — break;
1845   Ветка default
1847     Выходит из ближайшего цикла или switch — break;
1851 Вызывает LoggedMessages.Add(InMessage, true)
```

<a id="sym-729351"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FRigVMModule,RigVM)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-729352"></a>

## FRigVMModule::StartupModule

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMModule.cpp, строка 38 · function

```
void FRigVMModule::StartupModule()
```

AST · строки 38–50

```
40 Ветка препроцессора — #if WITH_EDITOR
42   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("RigVMMemoryStorageStruct", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyBagDetails::MakeInstance))
44   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
47 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
48   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &RewindDebuggerRigVMExtension)
```

<a id="sym-729353"></a>

## FRigVMModule::ShutdownModule

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMModule.cpp, строка 52 · function

```
void FRigVMModule::ShutdownModule()
```

AST · строки 52–66

```
54 Ветка препроцессора — #if WITH_EDITOR
56   Если (FPropertyEditorModule* PropertyModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
58     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("RigVMMemoryStorageStruct")
59     Вызывает PropertyModule->NotifyCustomizationModuleChanged()
63 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
64   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &RewindDebuggerRigVMExtension)
```

<a id="sym-729354"></a>

## RigVMCore::SupportsUObjects

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMModule.cpp, строка 68 · function

```
bool RigVMCore::SupportsUObjects()
```

AST · строки 68–75

```
70 Ветка препроцессора — #if UE_RIGVM_UOBJECT_PROPERTIES_ENABLED
71   Возвращает CVarRigVMEnableUObjects.GetValueOnAnyThread()
72   Ветка препроцессора — #else
73     Возвращает false
```

<a id="sym-729355"></a>

## RigVMCore::SupportsUInterfaces

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMModule.cpp, строка 77 · function

```
bool RigVMCore::SupportsUInterfaces()
```

AST · строки 77–84

```
79 Ветка препроцессора — #if UE_RIGVM_UINTERFACE_PROPERTIES_ENABLED
80   Возвращает CVarRigVMEnableUInterfaces.GetValueOnAnyThread()
81   Ветка препроцессора — #else
82     Возвращает false
```

<a id="sym-729356"></a>

## RigVMPropertyUtils::GetTypeFromProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 26 · function

```
void RigVMPropertyUtils::GetTypeFromProperty(const FProperty * InProperty,FName & OutTypeName,UObject * & OutTypeObject)
```

AST · строки 26–159

```
28 Если (CastField<FBoolProperty>(InProperty))
30   Записывает в OutTypeName значение TypeName_Bool
31   Записывает в OutTypeObject значение nullptr
33 Иначе
33   Если (CastField<FIntProperty>(InProperty))
35     Записывает в OutTypeName значение TypeName_Int32
36     Записывает в OutTypeObject значение nullptr
38   Иначе
38     Если (CastField<FInt64Property>(InProperty))
40       Записывает в OutTypeName значение TypeName_Int64
41       Записывает в OutTypeObject значение nullptr
43     Иначе
43       Если (CastField<FUInt32Property>(InProperty))
45         Записывает в OutTypeName значение TypeName_UInt32
46         Записывает в OutTypeObject значение nullptr
48       Иначе
48         Если (CastField<FUInt64Property>(InProperty))
50           Записывает в OutTypeName значение TypeName_UInt64
51           Записывает в OutTypeObject значение nullptr
53         Иначе
53           Если (CastField<FFloatProperty>(InProperty))
55             Записывает в OutTypeName значение TypeName_Float
56             Записывает в OutTypeObject значение nullptr
58           Иначе
58             Если (CastField<FDoubleProperty>(InProperty))
60               Записывает в OutTypeName значение TypeName_Double
61               Записывает в OutTypeObject значение nullptr
63             Иначе
63               Если (CastField<FStrProperty>(InProperty))
65                 Записывает в OutTypeName значение TypeName_FString
66                 Записывает в OutTypeObject значение nullptr
68               Иначе
68                 Если (CastField<FNameProperty>(InProperty))
70                   Записывает в OutTypeName значение TypeName_FName
71                   Записывает в OutTypeObject значение nullptr
73                 Иначе
73                   Если (CastField<FTextProperty>(InProperty))
75                     Записывает в OutTypeName значение TypeName_FText
76                     Записывает в OutTypeObject значение nullptr
78                   Иначе
78                     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
80                       Записывает в OutTypeName значение *RigVMTypeUtils::CPPTypeFromEnum(EnumProperty->GetEnum())
81                       Записывает в OutTypeObject значение EnumProperty->GetEnum()
83                     Иначе
83                       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
85                         Если (UEnum* BytePropertyEnum = ByteProperty->Enum)
87                           Записывает в OutTypeName значение *RigVMTypeUtils::CPPTypeFromEnum(BytePropertyEnum)
88                           Записывает в OutTypeObject значение BytePropertyEnum
90                         Иначе
92                           Записывает в OutTypeName значение TypeName_UInt8
93                           Записывает в OutTypeObject значение nullptr
96                       Иначе
96                         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
98                           Записывает в OutTypeName значение *RigVMTypeUtils::GetUniqueStructTypeName(StructProperty->Struct)
99                           Записывает в OutTypeObject значение StructProperty->Struct
101                         Иначе
101                           Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
103                             Объявляет — FName InnerTypeName = NAME_None;
104                             Вызывает GetTypeFromProperty(ArrayProperty->Inner, InnerTypeName, OutTypeObject)
105                             Записывает в OutTypeName значение *RigVMTypeUtils::ArrayTypeFromBaseType(InnerTypeName.ToString())
107                           Иначе
107                             Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty))
109                               Если (RigVMCore::SupportsUObjects())
111                                 Записывает в OutTypeName значение *FString::Printf(TEXT("TSubclassOf<%s%s>"), ClassProperty->MetaClass->GetPrefixCPP(), *ClassProperty->MetaClass->GetName())
114                                 Записывает в OutTypeObject значение ClassProperty->MetaClass
116                               Иначе
118                                 Записывает в OutTypeName значение NAME_None
119                                 Записывает в OutTypeObject значение nullptr
122                             Иначе
122                               Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
124                                 Если (RigVMCore::SupportsUObjects())
126                                   Записывает в OutTypeName значение *FString::Printf(TEXT("TObjectPtr<%s%s>"), ObjectProperty->PropertyClass->GetPrefixCPP(), *ObjectProperty->PropertyClass->GetName())
129                                   Записывает в OutTypeObject значение ObjectProperty->PropertyClass
131                                 Иначе
133                                   Записывает в OutTypeName значение NAME_None
134                                   Записывает в OutTypeObject значение nullptr
137                               Иначе
137                                 Если (const FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(InProperty))
139                                   Если (RigVMCore::SupportsUInterfaces())
141                                     Записывает в OutTypeName значение *FString::Printf(TEXT("TScriptInterface<%s%s>"), InterfaceProperty->InterfaceClass->GetPrefixCPP(), *InterfaceProperty->InterfaceClass->GetName())
144                                     Записывает в OutTypeObject значение InterfaceProperty->InterfaceClass
146                                   Иначе
148                                     Записывает в OutTypeName значение NAME_None
149                                     Записывает в OutTypeObject значение nullptr
152                                 Иначе
156                                   Записывает в OutTypeName значение NAME_None
157                                   Записывает в OutTypeObject значение nullptr
```

<a id="sym-729357"></a>

## FHashCombineFast::operator ()

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 163 · function

```
uint32 FHashCombineFast::operator ()(uint32 A,uint32 B) const
```

Возвращает результат HashCombineFast с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает HashCombineFast(A, B)
```

<a id="sym-729358"></a>

## FHashCombineStable::operator ()

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 168 · function

```
uint32 FHashCombineStable::operator ()(uint32 A,uint32 B) const
```

Возвращает результат HashCombine с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает HashCombine(A, B)
```

<a id="sym-729359"></a>

## GetPropertyHashPrivate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 172 · function

```
uint32 GetPropertyHashPrivate(const FProperty * InProperty,const uint8 * InMemory,EPropertyPointerType InContainerType)
```

AST · строки 172–250

```
174 Если (!ensure(InProperty) || InMemory == nullptr)
176   Возвращает 0
180 Если (InContainerType == EPropertyPointerType::Container)
182   Обновляет InMemory операцией += с InProperty->GetOffset_ForInternal()
187 Если (InProperty->PropertyFlags & CPF_HasGetValueTypeHash)
189   Возвращает InProperty->GetValueTypeHash(InMemory)
192 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
194   Возвращает BoolProperty->GetPropertyValue(InMemory)
196 Иначе
196   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
198     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, InMemory);
199     Объявляет — int32 Hash = ::GetTypeHash(ArrayHelper.Num());
200     Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); Index++)
202       Записывает в Hash значение HASH_COMBINE_OP{}(Hash, GetPropertyHashPrivate<HASH_COMBINE_OP>(ArrayProperty->Inner, ArrayHelper.GetRawPtr(Index), EPropertyPointerType::Direct))
204     Возвращает Hash
206   Иначе
206     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
208       Объявляет — FScriptMapHelper MapHelper(MapProperty, InMemory);
209       Объявляет — int32 Hash = ::GetTypeHash(MapHelper.Num());
210       Цикл — for (int32 Index = 0; Index < MapHelper.Num(); Index++)
212         Записывает в Hash значение HASH_COMBINE_OP{}(Hash, GetPropertyHashPrivate<HASH_COMBINE_OP>(MapProperty->KeyProp, MapHelper.GetKeyPtr(Index), EPropertyPointerType::Direct))
213         Записывает в Hash значение HASH_COMBINE_OP{}(Hash, GetPropertyHashPrivate<HASH_COMBINE_OP>(MapProperty->ValueProp, MapHelper.GetValuePtr(Index), EPropertyPointerType::Direct))
215       Возвращает Hash
217     Иначе
217       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
219         Объявляет — FScriptSetHelper SetHelper(SetProperty, InMemory);
220         Объявляет — int32 Hash = ::GetTypeHash(SetHelper.Num());
221         Цикл — for (int32 Index = 0; Index < SetHelper.Num(); Index++)
223           Записывает в Hash значение HASH_COMBINE_OP{}(Hash, GetPropertyHashPrivate<HASH_COMBINE_OP>(SetProperty->ElementProp, SetHelper.GetElementPtr(Index), EPropertyPointerType::Direct))
225         Возвращает Hash
227       Иначе
227         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
229           Объявляет — const UScriptStruct* StructType = StructProperty->Struct;
231           Если (StructType->IsA<UUserDefinedStruct>() || (StructType->GetCppStructOps() && StructType->GetCppStructOps()->HasGetTypeHash()))
233             Возвращает StructType->GetStructTypeHash(InMemory)
235           Иначе
237             Объявляет — uint32 Hash = 0;
238             Цикл — for (TFieldIterator<FProperty> It(StructType); It; ++It)
240               Объявляет — const FProperty* SubProperty = *It;
241               Записывает в Hash значение HASH_COMBINE_OP{}(Hash, GetPropertyHashPrivate<HASH_COMBINE_OP>(*It, InMemory + SubProperty->GetOffset_ForInternal(), EPropertyPointerType::Direct))
243             Возвращает Hash
248 Вызывает checkNoEntry()
249 Возвращает 0
```

<a id="sym-729360"></a>

## RigVMPropertyUtils::GetPropertyHashFast

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 252 · function

```
uint32 RigVMPropertyUtils::GetPropertyHashFast(const FProperty * InProperty,const uint8 * InMemory,EPropertyPointerType InContainerType)
```

AST · строки 252–255

```
254 Возвращает GetPropertyHashPrivate<FHashCombineFast>(InProperty, InMemory, InContainerType)
```

<a id="sym-729361"></a>

## RigVMPropertyUtils::GetPropertyHashStable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMPropertyUtils.cpp, строка 257 · function

```
uint32 RigVMPropertyUtils::GetPropertyHashStable(const FProperty * InProperty,const uint8 * InMemory,EPropertyPointerType InContainerType)
```

AST · строки 257–260

```
259 Возвращает GetPropertyHashPrivate<FHashCombineStable>(InProperty, InMemory, InContainerType)
```

<a id="sym-729362"></a>

## URigVMRuntimeAsset::IsUpToDate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 16 · function

```
bool URigVMRuntimeAsset::IsUpToDate() const
```

AST · строки 16–19

```
18 Возвращает RVMA_UpToDate == Status || RVMA_UpToDateWithWarnings == Status
```

<a id="sym-729363"></a>

## URigVMRuntimeAsset::MarkAssetAsModified

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 21 · function

```
void URigVMRuntimeAsset::MarkAssetAsModified(FPropertyChangedEvent PropertyChangedEvent)
```

AST · строки 21–27

```
23 Вызывает MarkPackageDirty()
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-729364"></a>

## URigVMRuntimeAsset::MarkAssetAsStructurallyModified

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 29 · function

```
void URigVMRuntimeAsset::MarkAssetAsStructurallyModified(bool bSkipDirtyAssetStatus)
```

AST · строки 29–37

```
31 Объявляет — TSharedPtr<TGuardValue<TEnumAsByte<ERigVMAssetStatus>>> StatusGuard;
32 Если (bSkipDirtyAssetStatus)
34   Записывает в StatusGuard значение MakeShared<TGuardValue<TEnumAsByte<ERigVMAssetStatus>>>(Status, Status)
36 Вызывает MarkAssetAsModified()
```

<a id="sym-729365"></a>

## URigVMRuntimeAsset::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 39 · function

```
const TArray<FString> & URigVMRuntimeAsset::GetRequiredPlugins(bool bRefresh) const
```

Границы Ctags · строки 39–48

```
41 Если (bRefresh)
43   Объявляет — URigVMRuntimeAsset* MutableThis = const_cast<URigVMRuntimeAsset*>(this);
44   Вызывает MutableThis->GenerateRequiredPluginsData(MutableThis->ExecuteContext)
47 Возвращает RequiredPlugins
```

<a id="sym-729366"></a>

## URigVMRuntimeAsset::PostInitProperties

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 50 · function

```
void URigVMRuntimeAsset::PostInitProperties()
```

AST · строки 50–55

```
52 Вызывает Super::PostInitProperties()
54 Вызывает ExecuteContext.SetContextPublicDataStruct(FRigVMExecuteContext::StaticStruct())
```

<a id="sym-729367"></a>

## URigVMRuntimeAsset::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 57 · function

```
void URigVMRuntimeAsset::Initialize(UClass * InEditorOnlyDataClass)
```

AST · строки 57–74

```
59 Вызывает Variables.AddProperties({})
60 Вызывает ensure(Variables.GetPropertyBagStruct())
62 Объявляет — const FString VMName = FString::Printf(TEXT("%s_VM"), *GetName());
63 Записывает в VM значение NewObject<URigVM>(this, URigVM::StaticClass(), *VMName)
65 Ветка препроцессора — #if WITH_EDITORONLY_DATA
66   Вызывает check(EditorAsset.Get() == nullptr)
71   Объявляет — const FString EditorAssetName = FString::Printf(TEXT("%s_EditorOnly"), *GetName());
72   Записывает в EditorAsset значение NewObject<UObject>(this, InEditorOnlyDataClass, *EditorAssetName, RF_Transactional)
```

<a id="sym-729368"></a>

## URigVMRuntimeAsset::RemoveInstance

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 76 · function

```
void URigVMRuntimeAsset::RemoveInstance(UObject * InInstance)
```

Передаёт управление ArchetypeInstances.Remove с аргументами InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает ArchetypeInstances.Remove(InInstance)
```

<a id="sym-729369"></a>

## URigVMRuntimeAsset::GenerateRequiredPluginsData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 81 · function

```
void URigVMRuntimeAsset::GenerateRequiredPluginsData(FRigVMExtendedExecuteContext & InContext)
```

AST · строки 81–102

```
83 Вызывает RequiredPlugins.Reset()
84 Если (VM)
86   Вызывает VM->GetRequiredPlugins(RequiredPlugins)
89 Объявляет — const TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariables();
90 Перебор — for (const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
92   Если (!ExternalVariable.GetCPPTypeObject())
94     Переходит к следующей итерации — continue;
96   Объявляет — const FString PluginName = RigVMTypeUtils::GetPluginName(ExternalVariable.GetCPPTypeObject());
97   Если (!PluginName.IsEmpty())
99     Вызывает RequiredPlugins.AddUnique(PluginName)
```

<a id="sym-729370"></a>

## IRigVMRuntimeAssetInterface::GetInterfaceOuter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 104 · function

```
TScriptInterface<IRigVMRuntimeAssetInterface> IRigVMRuntimeAssetInterface::GetInterfaceOuter(const UObject * InObject)
```

AST · строки 104–121

```
106 Если (!InObject)
108   Возвращает nullptr
111 Объявляет — UObject* Outer = InObject->GetOuter();
112 Цикл с условием — while (Outer)
114   Если (Outer->Implements<URigVMRuntimeAssetInterface>())
116     Возвращает Outer
118   Записывает в Outer значение Outer->GetOuter()
120 Возвращает nullptr
```

<a id="sym-729371"></a>

## URigVMRuntimeAsset::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 123 · function

```
void URigVMRuntimeAsset::PostLoad()
```

AST · строки 123–147

```
125 Вызывает Super::PostLoad()
126 Ветка препроцессора — #if WITH_EDITORONLY_DATA
127   Если (EditorAsset)
129     Если (!EditorAsset->HasAnyFlags(RF_Transactional))
131       Вызывает EditorAsset->SetFlags(RF_Transactional)
136     Объявляет — TArray<UObject*> EditorAssetObjects;
137     Вызывает EditorAssetObjects.Add(EditorAsset)
138     Вызывает GetObjectsWithOuter(EditorAsset, EditorAssetObjects, EGetObjectsFlags::IncludeNestedObjects)
139     Перебор — for (UObject* EditorAssetObject : EditorAssetObjects)
141       Вызывает EditorAssetObject->ClearFlags(RF_Public)
144     Вызывает EditorAsset->PostLoad()
```

<a id="sym-729372"></a>

## URigVMRuntimeAsset::PreDuplicate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 149 · function

```
void URigVMRuntimeAsset::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 149–155

```
151 Вызывает Super::PreDuplicate(DupParams)
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Вызывает EditorAsset->PreDuplicate(DupParams)
```

<a id="sym-729373"></a>

## URigVMRuntimeAsset::PostDuplicate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 157 · function

```
void URigVMRuntimeAsset::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 157–164

```
159 Вызывает Super::PostDuplicate(bDuplicateForPIE)
160 Ветка препроцессора — #if WITH_EDITORONLY_DATA
161   Объявляет — const FString NewEditorAssetName = FString::Printf(TEXT("%s_EditorOnly"), *GetName());
162   Вызывает EditorAsset->Rename(*NewEditorAssetName, this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
```

<a id="sym-729374"></a>

## URigVMRuntimeAsset::PostRename

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 166 · function

```
void URigVMRuntimeAsset::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 166–212

```
168 Вызывает Super::PostRename(OldOuter, OldName)
169 Ветка препроцессора — #if WITH_EDITORONLY_DATA
176   Объявляет — TArray<UObject*> Objects;
177   Вызывает GetObjectsWithOuter(OldOuter->GetPackage(), Objects, EGetObjectsFlags::None)
178   Перебор — for (UObject* Object : Objects)
180     Если (URigVMMemoryStorageGeneratorClass* MemoryClass = Cast<URigVMMemoryStorageGeneratorClass>(Object))
182       Вызывает MemoryClass->Rename(nullptr, GetPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
190   Записывает в PreRenameOldAssetPath значение FString::Printf(TEXT("%s.%s"), *OldOuter->GetPathName(), *OldName.ToString())
191   Записывает в PreRenameNewAssetPath значение GetPathName()
193   Если (EditorAsset)
195     Объявляет — const FString OldEditorAssetName = EditorAsset->GetName();
196     Объявляет — const FString NewEditorAssetName = FString::Printf(TEXT("%s_EditorOnly"), *GetName());
198     Вызывает EditorAsset->Rename(*NewEditorAssetName, this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
202     Если (OldEditorAssetName == NewEditorAssetName)
204       Вызывает EditorAsset->PostRename(this, EditorAsset->GetFName())
209   Вызывает PreRenameOldAssetPath.Empty()
210   Вызывает PreRenameNewAssetPath.Empty()
```

<a id="sym-729375"></a>

## URigVMRuntimeAsset::MarkInstancesAsGarbage

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 214 · function

```
void URigVMRuntimeAsset::MarkInstancesAsGarbage()
```

AST · строки 214–226

```
217 Объявляет — TArray<UObject*> InstancesToDestroy = GetArchetypeInstances(false);
218 Перебор — for (UObject* Instance : InstancesToDestroy)
220   Если (IsValid(Instance))
222     Вызывает Instance->MarkAsGarbage()
225 Вызывает ArchetypeInstances.Empty()
```

<a id="sym-729376"></a>

## URigVMRuntimeAsset::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 228 · function

```
TArray<FRigVMExternalVariable> URigVMRuntimeAsset::GetExternalVariables()
```

AST · строки 228–246

```
230 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables;
231 Объявляет — TArray<FRigVMGraphVariableDescription> GraphVariables = GetAssetVariables();
232 Вызывает Algo::Transform(GraphVariables, ExternalVariables, [](const FRigVMGraphVariableDescription& Variable) { return RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription(Variable); })
237 Перебор — for (FRigVMExternalVariable& Variable : ExternalVariables)
239   Если (const FProperty* Property = FindGeneratedPropertyByName(Variable.GetName()))
241     Вызывает Variable.SetProperty(Property)
242     Вызывает Variable.SetMemory(Variables.GetDataByName<uint8>(Property->GetFName()))
245 Возвращает ExternalVariables
```

<a id="sym-729377"></a>

## URigVMRuntimeAsset::GetExternalVariables::__anond4a090b50102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 233 · function

```
URigVMRuntimeAsset::GetExternalVariables::__anond4a090b50102(const FRigVMGraphVariableDescription& Variable)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — []
234 Возвращает RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription(Variable)
```

<a id="sym-729378"></a>

## URigVMRuntimeAsset::GetAssetVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 248 · function

```
TArray<FRigVMGraphVariableDescription> URigVMRuntimeAsset::GetAssetVariables() const
```

AST · строки 248–264

```
250 Объявляет — TArray<FRigVMGraphVariableDescription> VariableDescs;
252 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
253 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
254 Вызывает VariableDescs.Reserve(PropertyDescs.Num())
256 Цикл — for (int32 PropertyIndex=0; PropertyIndex<PropertyDescs.Num(); PropertyIndex++)
258   Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyDescs[PropertyIndex];
259   Объявляет — FRigVMGraphVariableDescription& NewVariable = VariableDescs.Add_GetRef(RigVMVariableUtils::VariableDescriptionFromPropertyDesc(Desc));
260   Записывает в NewVariable.DefaultValue значение Variables.GetDataAsString(PropertyIndex)
263 Возвращает VariableDescs
```

<a id="sym-729379"></a>

## URigVMRuntimeAsset::FindAssetVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 266 · function

```
FRigVMGraphVariableDescription URigVMRuntimeAsset::FindAssetVariable(const FName & InName) const
```

AST с фрагментами · строки 266–287

```
268 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
269 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
271 Цикл — for (int32 PropertyIndex=0; PropertyIndex<PropertyDescs.Num(); PropertyIndex++)
273   Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyDescs[PropertyIndex];
274   Ветка препроцессора — #if WITH_EDITOR
275     Если (Desc.GetMetaData(FRigVMPropertyDescription::MD_DisplayName).Equals(InName.ToString()))
277       Если (Desc.Name.IsEqual(InName))
277         Операция — 
280   Объявляет — FRigVMGraphVariableDescription Result = RigVMVariableUtils::VariableDescriptionFromPropertyDesc(Desc);
281   Записывает в Result.DefaultValue значение Variables.GetDataAsStringByNameSafe(Desc.Name)
282   Возвращает Result
286 Возвращает FRigVMGraphVariableDescription()
```

<a id="sym-729380"></a>

## URigVMRuntimeAsset::GetVariableIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 289 · function

```
int32 URigVMRuntimeAsset::GetVariableIndex(const FName & InName) const
```

AST с фрагментами · строки 289–308

```
291 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
292 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
294 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyDescs.Num(); PropertyIndex++)
296   Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyDescs[PropertyIndex];
297   Ветка препроцессора — #if WITH_EDITOR
298     Если (Desc.GetMetaData(FRigVMPropertyDescription::MD_DisplayName).Equals(InName.ToString()))
300       Если (Desc.Name.IsEqual(InName))
300         Операция — 
303   Возвращает PropertyIndex
307 Возвращает INDEX_NONE
```

<a id="sym-729381"></a>

## URigVMRuntimeAsset::GetVariableIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 310 · function

```
int32 URigVMRuntimeAsset::GetVariableIndex(const FGuid & InGuid) const
```

AST · строки 310–339

```
312 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
315 Объявляет — const FPropertyBagPropertyDesc* FoundDesc = PropertyBag->FindPropertyDescByID(InGuid);
316 Если (!FoundDesc)
318   Возвращает INDEX_NONE
322 Объявляет — const int32 CachedIndex = FoundDesc->GetCachedIndex();
323 Если (CachedIndex != INDEX_NONE)
325   Возвращает CachedIndex
329 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
330 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyDescs.Num(); PropertyIndex++)
332   Если (&PropertyDescs[PropertyIndex] == FoundDesc)
334     Возвращает PropertyIndex
338 Возвращает INDEX_NONE
```

<a id="sym-729382"></a>

## URigVMRuntimeAsset::GetAssetUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 341 · function

```
const TArray<UAssetUserData * > * URigVMRuntimeAsset::GetAssetUserDataArray() const
```

AST · строки 341–359

```
343 Ветка препроцессора — #if WITH_EDITOR
344   Если (IsRunningCookCommandlet())
346     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
348   Иначе
350     Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
351     Вызывает CachedAssetUserData.Reset()
352     Вызывает CachedAssetUserData.Append(AssetUserData)
353     Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
354     Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
356   Ветка препроцессора — #else
357     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-729383"></a>

## URigVMRuntimeAsset::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 361 · function

```
FProperty * URigVMRuntimeAsset::FindGeneratedPropertyByName(const FName & InName)
```

AST · строки 361–365

```
363 Объявляет — const FName SanitizedName = Variables.SanitizePropertyName(InName);
364 Возвращает Variables.FindPropertyByName(SanitizedName)
```

<a id="sym-729384"></a>

## URigVMRuntimeAsset::RemoveMemberVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 369 · function

```
bool URigVMRuntimeAsset::RemoveMemberVariable(const FName & InName)
```

AST · строки 369–376

```
371 Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, InName);
373 Вызывает Modify()
374 Объявляет — const FName SanitizedName = Variables.SanitizePropertyName(InName);
375 Возвращает Variables.RemovePropertyByName(SanitizedName) == EPropertyBagAlterationResult::Success
```

<a id="sym-729385"></a>

## URigVMRuntimeAsset::BulkRemoveMemberVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 378 · function

```
bool URigVMRuntimeAsset::BulkRemoveMemberVariables(const TArray<FName> & InNames)
```

AST · строки 378–391

```
380 Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, NAME_None);
382 Вызывает Modify()
383 Объявляет — TArray<FName> SanitizedNames;
384 Вызывает Algo::Transform(InNames, SanitizedNames, [this](const FName& InName) { return Variables.SanitizePropertyName(InName); })
388 Объявляет — EPropertyBagAlterationResult Result = Variables.RemovePropertiesByName(SanitizedNames);
389 Вызывает Variables.Refresh()
390 Возвращает Result == EPropertyBagAlterationResult::Success
```

<a id="sym-729386"></a>

## URigVMRuntimeAsset::BulkRemoveMemberVariables::__anond4a090b50202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 385 · function

```
URigVMRuntimeAsset::BulkRemoveMemberVariables::__anond4a090b50202(const FName& InName)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Возвращает Variables.SanitizePropertyName(InName)
```

<a id="sym-729387"></a>

## URigVMRuntimeAsset::RenameMemberVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 393 · function

```
bool URigVMRuntimeAsset::RenameMemberVariable(const FName & InOldName,const FName & InNewName)
```

AST · строки 393–427

```
395 Если (FindGeneratedPropertyByName(InNewName) != nullptr)
397   Возвращает false
400 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InOldName);
401 Если (!Variable.Name.IsNone())
404   Объявляет — const int32 OriginalIndex = GetVariableIndex(InOldName);
406   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
407   Вызывает Modify()
410   Если (Variables.RemovePropertyByName(InOldName) == EPropertyBagAlterationResult::Success)
412     Записывает в Variable.Name значение InNewName
413     Объявляет — FRigVMPropertyDescription NewDesc = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
414     Вызывает Variables.AddProperties({NewDesc})
417     Если (OriginalIndex != INDEX_NONE)
419       Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
422     Возвращает true
426 Возвращает false
```

<a id="sym-729388"></a>

## URigVMRuntimeAsset::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 429 · function

```
bool URigVMRuntimeAsset::ChangeMemberVariableType(const FName & InName,const FString & InCPPType,bool bIsPublic,bool bIsReadOnly,FString InDefaultValue)
```

AST · строки 429–461

```
431 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
432 Если (!Variable.Name.IsNone())
435   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
437   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
438   Вызывает Modify()
439   Вызывает RemoveMemberVariable(InName)
441   Записывает в Variable.CPPType значение InCPPType
442   Записывает в Variable.CPPTypeObject значение nullptr
443   Записывает в Variable.CPPTypeObjectPath значение NAME_None
444   Вызывает RigVMTypeUtils::FixCPPTypeAndObject(Variable.CPPType, Variable.CPPTypeObject)
445   Записывает в Variable.bPublic значение bIsPublic
446   Записывает в Variable.bPrivate значение bIsReadOnly
447   Записывает в Variable.DefaultValue значение InDefaultValue
448   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
450   Вызывает Variables.AddProperties({Description})
453   Если (OriginalIndex != INDEX_NONE)
455     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
458   Возвращает true
460 Возвращает false
```

<a id="sym-729389"></a>

## URigVMRuntimeAsset::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 463 · function

```
bool URigVMRuntimeAsset::SetVariableIndex(const FName & InName,int32 NewIndex)
```

AST · строки 463–472

```
466 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
467 Если (!Variable.Name.IsNone())
469   Возвращает SetVariableIndex(Variable.Guid, NewIndex)
471 Возвращает false
```

<a id="sym-729390"></a>

## URigVMRuntimeAsset::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 474 · function

```
bool URigVMRuntimeAsset::SetVariableIndex(const FGuid & InVariableGuid,int32 NewIndex)
```

AST · строки 474–533

```
477 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
478 Объявляет — const FPropertyBagPropertyDesc* SourceDesc = PropertyBag->FindPropertyDescByID(InVariableGuid);
479 Если (!SourceDesc)
481   Возвращает false
485 Объявляет — const int32 OldIndex = SourceDesc->GetCachedIndex();
486 Если (OldIndex == INDEX_NONE)
488   Возвращает false
492 Если (OldIndex == NewIndex)
494   Возвращает true
498 Объявляет — const FPropertyBagPropertyDesc* TargetDesc = PropertyBag->FindPropertyDescByIndex(NewIndex);
499 Если (!TargetDesc)
501   Возвращает false
504 Объявляет — const FName SourceName = SourceDesc->Name;
505 Объявляет — const FName TargetName = TargetDesc->Name;
507 Ветка препроцессора — #if WITH_EDITOR
509   Объявляет — const FName VariableDisplayName = *SourceDesc->GetMetaData(FRigVMPropertyDescription::MD_DisplayName);
510   Ветка препроцессора — #else
511     Объявляет — const FName VariableDisplayName = SourceName;
515 Вызывает Modify()
518 Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, VariableDisplayName);
523 Объявляет — const bool bInsertBefore = (OldIndex > NewIndex);
524 Объявляет — const EPropertyBagAlterationResult Result = Variables.ReorderProperty(SourceName, TargetName, bInsertBefore);
525 Вызывает Variables.Refresh()
527 Если (Result != EPropertyBagAlterationResult::Success)
529   Возвращает false
532 Возвращает true
```

<a id="sym-729391"></a>

## URigVMRuntimeAsset::GetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 535 · function

```
FText URigVMRuntimeAsset::GetVariableTooltip(const FName & InName) const
```

AST · строки 535–538

```
537 Возвращает FText::FromString(GetVariableMetadataValue(InName, FBlueprintMetadata::MD_Tooltip))
```

<a id="sym-729392"></a>

## URigVMRuntimeAsset::SetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 540 · function

```
bool URigVMRuntimeAsset::SetVariableTooltip(const FName & InName,const FText & InTooltip)
```

AST · строки 540–543

```
542 Возвращает SetVariableMetadataValue(InName, FBlueprintMetadata::MD_Tooltip, InTooltip.ToString())
```

<a id="sym-729393"></a>

## URigVMRuntimeAsset::GetVariableCategory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 545 · function

```
FString URigVMRuntimeAsset::GetVariableCategory(const FName & InName) const
```

AST · строки 545–548

```
547 Возвращает GetVariableMetadataValue(InName, TEXT("Category"))
```

<a id="sym-729394"></a>

## URigVMRuntimeAsset::SetVariableCategory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 550 · function

```
bool URigVMRuntimeAsset::SetVariableCategory(const FName & InName,const FString & InCategory)
```

AST · строки 550–553

```
552 Возвращает SetVariableMetadataValue(InName, TEXT("Category"), InCategory)
```

<a id="sym-729395"></a>

## URigVMRuntimeAsset::GetVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 555 · function

```
FString URigVMRuntimeAsset::GetVariableMetadataValue(const FName & InName,const FName & InKey) const
```

AST · строки 555–562

```
557 Если (const FProperty* Property = Variables.FindPropertyByName(InName))
559   Возвращает Property->GetMetaData(InKey)
561 Возвращает FString()
```

<a id="sym-729396"></a>

## URigVMRuntimeAsset::SetVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 564 · function

```
bool URigVMRuntimeAsset::SetVariableMetadataValue(const FName & InName,const FName & InKey,const FString & InValue)
```

AST · строки 564–589

```
566 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
567 Если (!Variable.Name.IsNone())
570   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
572   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
573   Вызывает RemoveMemberVariable(InName)
575   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
576   Записывает в Description.MetaData.FindOrAdd(InKey) значение InValue
578   Вызывает Variables.AddProperties({Description})
581   Если (OriginalIndex != INDEX_NONE)
583     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
586   Возвращает true
588 Возвращает false
```

<a id="sym-729397"></a>

## URigVMRuntimeAsset::RemoveVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 591 · function

```
bool URigVMRuntimeAsset::RemoveVariableMetadataValue(const FName & InName,const FName & InKey)
```

AST · строки 591–616

```
593 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
594 Если (!Variable.Name.IsNone())
597   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
599   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
600   Вызывает RemoveMemberVariable(InName)
602   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
603   Вызывает Description.MetaData.Remove(InKey)
605   Вызывает Variables.AddProperties({Description})
608   Если (OriginalIndex != INDEX_NONE)
610     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
613   Возвращает true
615 Возвращает false
```

<a id="sym-729398"></a>

## URigVMRuntimeAsset::SetVariableExposeOnSpawn

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 618 · function

```
bool URigVMRuntimeAsset::SetVariableExposeOnSpawn(const FName & InName,const bool bInExposeOnSpawn)
```

AST · строки 618–642

```
620 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
621 Если (!Variable.Name.IsNone())
624   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
626   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
627   Вызывает RemoveMemberVariable(InName)
628   Записывает в Variable.bExposedOnSpawn значение bInExposeOnSpawn
630   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
631   Вызывает Variables.AddProperties({Description})
634   Если (OriginalIndex != INDEX_NONE)
636     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
639   Возвращает true
641 Возвращает false
```

<a id="sym-729399"></a>

## URigVMRuntimeAsset::SetVariableExposeToCinematics

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 644 · function

```
bool URigVMRuntimeAsset::SetVariableExposeToCinematics(const FName & InName,const bool bInExposeToCinematics)
```

AST · строки 644–668

```
646 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
647 Если (!Variable.Name.IsNone())
650   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
652   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
653   Вызывает RemoveMemberVariable(InName)
654   Записывает в Variable.bExposeToCinematics значение bInExposeToCinematics
656   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
657   Вызывает Variables.AddProperties({Description})
660   Если (OriginalIndex != INDEX_NONE)
662     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
665   Возвращает true
667 Возвращает false
```

<a id="sym-729400"></a>

## URigVMRuntimeAsset::SetVariablePrivate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 670 · function

```
bool URigVMRuntimeAsset::SetVariablePrivate(const FName & InName,const bool bInPrivate)
```

AST · строки 670–694

```
672 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
673 Если (!Variable.Name.IsNone())
676   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
678   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
679   Вызывает RemoveMemberVariable(InName)
680   Записывает в Variable.bPrivate значение bInPrivate
682   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
683   Вызывает Variables.AddProperties({Description})
686   Если (OriginalIndex != INDEX_NONE)
688     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
691   Возвращает true
693 Возвращает false
```

<a id="sym-729401"></a>

## URigVMRuntimeAsset::SetVariablePublic

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 696 · function

```
bool URigVMRuntimeAsset::SetVariablePublic(const FName & InName,const bool bIsPublic)
```

AST · строки 696–720

```
698 Объявляет — FRigVMGraphVariableDescription Variable = FindAssetVariable(InName);
699 Если (!Variable.Name.IsNone())
702   Объявляет — const int32 OriginalIndex = GetVariableIndex(InName);
704   Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, Variable.Name);
705   Вызывает RemoveMemberVariable(InName)
706   Записывает в Variable.bPublic значение bIsPublic
708   Объявляет — FRigVMPropertyDescription Description = RigVMVariableUtils::PropertyDescriptionFromVariableDescription(Variable, true);
709   Вызывает Variables.AddProperties({Description})
712   Если (OriginalIndex != INDEX_NONE)
714     Вызывает SetVariableIndex(Variable.Name, OriginalIndex)
717   Возвращает true
719 Возвращает false
```

<a id="sym-729402"></a>

## URigVMRuntimeAsset::AddHostMemberVariableFromExternal

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 722 · function

```
FName URigVMRuntimeAsset::AddHostMemberVariableFromExternal(FRigVMExternalVariable InVariableToCreate,FString InDefaultValue)
```

AST · строки 722–803

```
724 Объявляет — FRigVMAssetVariablesChangeScope VariablesChangeScope(this, InVariableToCreate.GetName());
725 Вызывает Modify()
727 Объявляет — TSet<FString> VariableNames;
728 Цикл — for (int32 i=0; i<Variables.Num(); i++)
730   Объявляет — const FProperty* Property = Variables.GetProperty(i);
731   Если (Property->HasMetaData(FRigVMPropertyDescription::MD_DisplayName))
733     Вызывает VariableNames.Add(Property->GetMetaData(FRigVMPropertyDescription::MD_DisplayName))
737 Объявляет — FString VariableName = InVariableToCreate.GetName().ToString();
738 Вызывает FRigVMPropertyDescription::SanitizeName(VariableName, true)
739 Объявляет — int32 Index=1;
740 Цикл с условием — while (VariableNames.Contains(VariableName))
742   Записывает в VariableName значение FString::Printf(TEXT("%s_%d"), *InVariableToCreate.GetName().ToString(), Index++)
743   Вызывает FRigVMPropertyDescription::SanitizeName(VariableName, true)
746 Объявляет — FString CPPType;
747 Объявляет — UObject* CPPTypeObject = nullptr;
748 Вызывает RigVMTypeUtils::CPPTypeFromExternalVariable(InVariableToCreate, CPPType, &CPPTypeObject)
750 Объявляет — FRigVMPropertyDescription Description(*VariableName, CPPType, CPPTypeObject, InDefaultValue, true);
751 Записывает в Description.Guid значение InVariableToCreate.GetGuid()
752 Записывает в Description.PropertyFlags значение CPF_Edit | CPF_BlueprintVisible | CPF_DisableEditOnInstance | CPF_Interp
753 Если (InVariableToCreate.IsPublic())
755   Обновляет Description.PropertyFlags операцией &= с ~CPF_DisableEditOnInstance
757 Иначе
759   Обновляет Description.PropertyFlags операцией |= с CPF_DisableEditOnInstance
767 Если (Description.Guid.IsValid())
769   Если (const UPropertyBag* BagStruct = Variables.GetPropertyBagStruct())
771     Перебор — for (const FPropertyBagPropertyDesc& ExistingDesc : BagStruct->GetPropertyDescs())
773       Если (ExistingDesc.ID == Description.Guid)
778         Вызывает ensureMsgf(false, TEXT("AddHostMemberVariableFromExternal: incoming variable '%s' shared Guid %s with existing variable '%s'; regenerating Guid."), *VariableName, *Description.Guid.ToString(), *ExistingDesc.Name.ToString())
780         Вызывает UE_LOGF(LogRigVM, Warning, "AddHostMemberVariableFromExternal: incoming variable '%ls' shared Guid %ls with existing variable '%ls'; regenerating Guid.", *VariableName, *Description.Guid.ToString(), *ExistingDesc.Name.ToString())
783         Записывает в Description.Guid значение FGuid::NewGuid()
784         Выходит из ближайшего цикла или switch — break;
789 Иначе
791   Записывает в Description.Guid значение FGuid::NewGuid()
794 Объявляет — int32 OldNumVariables = Variables.Num();
796 Вызывает Variables.AddProperties({Description})
797 Если (Variables.Num() == OldNumVariables)
799   Возвращает NAME_None
802 Возвращает Description.Name
```

<a id="sym-729403"></a>

## URigVMRuntimeAsset::UpdateSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 807 · function

```
void URigVMRuntimeAsset::UpdateSupportedEventNames()
```

AST · строки 807–814

```
809 Вызывает SupportedEventNames.Empty()
810 Если (VM)
812   Записывает в SupportedEventNames значение VM->GetEntryNames()
```

<a id="sym-729404"></a>

## URigVMRuntimeAsset::GetArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 816 · function

```
TArray<UObject * > URigVMRuntimeAsset::GetArchetypeInstances(bool bIncludeDerivedClass) const
```

AST · строки 816–825

```
818 Записывает в ArchetypeInstances значение ArchetypeInstances.FilterByPredicate([](TWeakObjectPtr<UObject> Instance) { return Instance.IsValid() && !Instance->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed | RF_MirroredGarbage); })
822 Объявляет — TArray<UObject*> RawPtrs;
823 Вызывает Algo::Transform(ArchetypeInstances, RawPtrs, [](TWeakObjectPtr<UObject> Instance){ return Instance.Get(); })
824 Возвращает RawPtrs
```

<a id="sym-729405"></a>

## URigVMRuntimeAsset::GetArchetypeInstances::__anond4a090b50302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 819 · function

```
URigVMRuntimeAsset::GetArchetypeInstances::__anond4a090b50302(TWeakObjectPtr<UObject> Instance)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — []
820 Возвращает Instance.IsValid() && !Instance->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed | RF_MirroredGarbage)
```

<a id="sym-729406"></a>

## URigVMRuntimeAsset::GetArchetypeInstances::__anond4a090b50402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 823 · function

```
URigVMRuntimeAsset::GetArchetypeInstances::__anond4a090b50402(TWeakObjectPtr<UObject> Instance)
```

Лямбда AST · строки 823–823

```
823 Захват лямбды — []
823 Возвращает Instance.Get()
```

<a id="sym-729407"></a>

## URigVMRuntimeAsset::InstantiateObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 827 · function

```
URigVMHost * URigVMRuntimeAsset::InstantiateObject(UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 827–833

```
829 Объявляет — URigVMHost* Host = NewObject<URigVMHost>(InOuter, GetRigVMHostClass(), InName, InFlags);
830 Записывает в Host->GeneratedBy значение TScriptInterface<IRigVMRuntimeAssetInterface>(this)
831 Вызывает InitializeInstance(Host)
832 Возвращает Host
```

<a id="sym-729408"></a>

## URigVMRuntimeAsset::InitializeInstance

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 835 · function

```
bool URigVMRuntimeAsset::InitializeInstance(URigVMHost * InInstance)
```

AST · строки 835–862

```
837 Если (ensure(InInstance->GeneratedBy == this))
839   Объявляет — UE::TScopeLock EvaluateLock(InInstance->GetEvaluateMutex());
840   Вызывает InInstance->PostInitInstanceIfRequired()
841   Записывает в InInstance->Variables значение Variables
842   Записывает в InInstance->VM значение VM
844   Объявляет — FRigVMExtendedExecuteContext& Context = InInstance->GetRigVMExtendedExecuteContext();
847   Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = InInstance->GetExternalVariables();
848   Вызывает VM->SetExternalVariableDefs(ExternalVariables)
849   Вызывает VM->SetExternalVariablesInstanceData(Context, ExternalVariables)
851   Вызывает VM->InitializeInstance(Context)
852   Вызывает VM->Initialize(Context)
853   Записывает в InInstance->DrawContainer значение DrawContainer
854   Записывает в InInstance->VMRuntimeSettings значение RuntimeSettings
858   Вызывает ArchetypeInstances.AddUnique(InInstance)
859   Возвращает true
861 Возвращает false
```

<a id="sym-729409"></a>

## URigVMRuntimeAsset::InitializeVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 864 · function

```
bool URigVMRuntimeAsset::InitializeVariables(URigVMHost * InInstance)
```

AST · строки 864–873

```
866 Если (ensure(InInstance->GeneratedBy == this))
868   Объявляет — UE::TScopeLock EvaluateLock(InInstance->GetEvaluateMutex());
869   Записывает в InInstance->Variables значение Variables
870   Возвращает true
872 Возвращает false
```

<a id="sym-729410"></a>

## FRigVMAssetVariablesChangeScope::FRigVMAssetVariablesChangeScope

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 876 · function

```
FRigVMAssetVariablesChangeScope::FRigVMAssetVariablesChangeScope(URigVMRuntimeAsset * InAsset,const FName InVariableName)
```

AST · строки 876–886

```
877 Инициализирует — : VariableName(InVariableName) , Asset(nullptr)
880 Если (InAsset && !InAsset->bIsModifyingVariables)
882   Записывает в Asset значение InAsset
883   Записывает в Asset->bIsModifyingVariables значение true
884   Вызывает Asset->OnPreVariablesChangedDelegate.Broadcast(InVariableName)
```

<a id="sym-729411"></a>

## FRigVMAssetVariablesChangeScope::~FRigVMAssetVariablesChangeScope

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMRuntimeAsset.cpp, строка 888 · function

```
FRigVMAssetVariablesChangeScope::~FRigVMAssetVariablesChangeScope()
```

AST · строки 888–895

```
890 Если (Asset)
892   Записывает в Asset->bIsModifyingVariables значение false
893   Вызывает Asset->OnPostVariablesChangedDelegate.Broadcast(VariableName)
```

<a id="sym-729412"></a>

## URigVMEditorSettings::URigVMEditorSettings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMSettings.cpp, строка 9 · function

```
URigVMEditorSettings::URigVMEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–23

```
10 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bEnableContextMenuTimeSlicing(true) , bEnableFuzzySearchInActionMenu(false) , MinimumFuzzyScore(25.f)
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Записывает в bHighlightSimilarNodes значение false
19   Записывает в bFadeOutUnrelatedNodes значение false
20   Записывает в bUseFlashLight значение false
21   Записывает в bAutoLinkMutableNodes значение false
```

<a id="sym-729413"></a>

## URigVMProjectSettings::URigVMProjectSettings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMSettings.cpp, строка 25 · function

```
URigVMProjectSettings::URigVMProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–31

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-729414"></a>

## URigVMProjectSettings::GetTag

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMSettings.cpp, строка 34 · function

```
FRigVMTag URigVMProjectSettings::GetTag(FName InTagName) const
```

AST · строки 34–41

```
36 Если (const FRigVMTag* FoundTag = FindTag(InTagName))
38   Возвращает *FoundTag
40 Возвращает FRigVMTag()
```

<a id="sym-729415"></a>

## URigVMProjectSettings::FindTag

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMSettings.cpp, строка 43 · function

```
const FRigVMTag * URigVMProjectSettings::FindTag(FName InTagName) const
```

AST · строки 43–49

```
45 Возвращает VariantTags.FindByPredicate([InTagName](const FRigVMTag& Tag) { return InTagName == Tag.Name; })
```

<a id="sym-729416"></a>

## URigVMProjectSettings::FindTag::__anonbfbd4fc20102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMSettings.cpp, строка 46 · function

```
URigVMProjectSettings::FindTag::__anonbfbd4fc20102(const FRigVMTag& Tag)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [InTagName]
47 Возвращает InTagName == Tag.Name
```

<a id="sym-729417"></a>

## RigVMStringUtils::JoinStrings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 7 · function

```
FString RigVMStringUtils::JoinStrings(const FString & InStringA,const FString & InStringB,const TCHAR * InSeparator,const TCHAR * InPrefix,const TCHAR * InSuffix)
```

AST · строки 7–30

```
9 Объявляет — const int32 SeparatorLen = FCString::Strlen(InSeparator);
10 Объявляет — const int32 PrefixLen = InPrefix ? FCString::Strlen(InPrefix) : 0;
11 Объявляет — const int32 SuffixLen = InSuffix ? FCString::Strlen(InSuffix) : 0;
13 Объявляет — const int32 RequiredLen = PrefixLen + InStringA.Len() + SeparatorLen + InStringB.Len() + SuffixLen;
15 Объявляет — TStringBuilder<256> Builder;
16 Вызывает Builder.Reserve(RequiredLen + 1 /* \0 */)
18 Если (InPrefix)
20   Вызывает Builder.Append(InPrefix)
22 Вызывает Builder.Append(InStringA)
23 Вызывает Builder.Append(InSeparator)
24 Вызывает Builder.Append(InStringB)
25 Если (InSuffix)
27   Вызывает Builder.Append(InSuffix)
29 Возвращает FString(Builder)
```

<a id="sym-729418"></a>

## RigVMStringUtils::JoinStrings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 32 · function

```
FString RigVMStringUtils::JoinStrings(const TArray<FString> & InStrings,const TCHAR * InSeparator,const TCHAR * InPrefix,const TCHAR * InSuffix)
```

AST · строки 32–35

```
34 Возвращает JoinStringsConst(TArrayView<const FString>(InStrings.GetData(), InStrings.Num()), InSeparator, InPrefix, InSuffix)
```

<a id="sym-729419"></a>

## RigVMStringUtils::JoinStrings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 37 · function

```
FString RigVMStringUtils::JoinStrings(const TArrayView<FString> & InStrings,const TCHAR * InSeparator,const TCHAR * InPrefix,const TCHAR * InSuffix)
```

AST · строки 37–40

```
39 Возвращает JoinStringsConst(TArrayView<const FString>(InStrings.GetData(), InStrings.Num()), InSeparator, InPrefix, InSuffix)
```

<a id="sym-729420"></a>

## RigVMStringUtils::JoinStringsConst

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 42 · function

```
FString RigVMStringUtils::JoinStringsConst(const TArrayView<const FString> & InStrings,const TCHAR * InSeparator,const TCHAR * InPrefix,const TCHAR * InSuffix)
```

AST · строки 42–91

```
44 Если (InStrings.IsEmpty())
46   Если (InPrefix && InSuffix)
48     Возвращает FString(InPrefix) + FString(InSuffix)
50   Если (InPrefix)
52     Возвращает InPrefix
54   Если (InSuffix)
56     Возвращает InSuffix
58   Возвращает FString()
61 Объявляет — const int32 SeparatorLen = FCString::Strlen(InSeparator);
62 Объявляет — const int32 PrefixLen = InPrefix ? FCString::Strlen(InPrefix) : 0;
63 Объявляет — const int32 SuffixLen = InSuffix ? FCString::Strlen(InSuffix) : 0;
64 Объявляет — int32 StringsTotalLen = 0;
65 Перебор — for(const FString& String : InStrings)
67   Обновляет StringsTotalLen операцией += с String.Len()
70 Объявляет — const int32 RequiredLen = PrefixLen + StringsTotalLen + SeparatorLen * (InStrings.Num() - 1) + SuffixLen;
71 Объявляет — TStringBuilder<256> Builder;
72 Вызывает Builder.Reserve(RequiredLen + 1 /* \0 */)
74 Если (InPrefix)
76   Вызывает Builder.Append(InPrefix)
78 Цикл — for(int32 Index = 0; Index < InStrings.Num(); Index++)
80   Если (Index > 0)
82     Вызывает Builder.Append(InSeparator)
84   Вызывает Builder.Append(InStrings[Index])
86 Если (InSuffix)
88   Вызывает Builder.Append(InSuffix)
90 Возвращает FString(Builder)
```

<a id="sym-729421"></a>

## RigVMStringUtils::SplitString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 94 · function

```
bool RigVMStringUtils::SplitString(const FString & InString,const TCHAR * InSeparator,TArray<FString> & InOutParts)
```

AST · строки 94–113

```
96 Объявляет — const int32 OriginalPartsCount = InOutParts.Num();
97 Объявляет — FStringView Remaining = InString;
99 Объявляет — int32 Index = Remaining.Find(InSeparator, 0, ESearchCase::IgnoreCase);
100 Цикл с условием — while (Index != INDEX_NONE)
102   Вызывает InOutParts.Emplace(Remaining.Left(Index))
103   Вызывает Remaining.RightChopInline(Index + 1)
104   Записывает в Index значение Remaining.Find(InSeparator, 0, ESearchCase::IgnoreCase)
107 Если (!Remaining.IsEmpty())
109   Вызывает InOutParts.Emplace(Remaining)
112 Возвращает InOutParts.Num() > OriginalPartsCount
```

<a id="sym-729422"></a>

## RigVMStringUtils::MakeTemplateNotation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 116 · function

```
FString RigVMStringUtils::MakeTemplateNotation(const FString & InTemplateName,const TArray<FString> & InArgumentNotations)
```

AST · строки 116–125

```
118 Объявляет — const FString JoinedArguments = JoinStrings(InArgumentNotations, TEXT(","), TEXT("("), TEXT(")"));
120 Объявляет — TStringBuilder<256> Builder;
121 Вызывает Builder.Reserve(InTemplateName.Len() + JoinedArguments.Len() + 1 /* \0 */)
122 Вызывает Builder.Append(InTemplateName)
123 Вызывает Builder.Append(JoinedArguments)
124 Возвращает FString(Builder)
```

<a id="sym-729423"></a>

## RigVMStringUtils::SplitNodePathAtStart

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 127 · function

```
bool RigVMStringUtils::SplitNodePathAtStart(const FString & InNodePath,FString & LeftMost,FString & Right)
```

AST · строки 127–130

```
129 Возвращает InNodePath.Split(TEXT("|"), &LeftMost, &Right, ESearchCase::IgnoreCase, ESearchDir::FromStart)
```

<a id="sym-729424"></a>

## RigVMStringUtils::SplitNodePathAtEnd

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 132 · function

```
bool RigVMStringUtils::SplitNodePathAtEnd(const FString & InNodePath,FString & Left,FString & RightMost)
```

AST · строки 132–135

```
134 Возвращает InNodePath.Split(TEXT("|"), &Left, &RightMost, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
```

<a id="sym-729425"></a>

## RigVMStringUtils::SplitNodePath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 137 · function

```
bool RigVMStringUtils::SplitNodePath(const FString & InNodePath,TArray<FString> & Parts)
```

AST · строки 137–140

```
139 Возвращает SplitString(InNodePath, TEXT("|"), Parts)
```

<a id="sym-729426"></a>

## RigVMStringUtils::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 142 · function

```
FString RigVMStringUtils::JoinNodePath(const FString & Left,const FString & Right)
```

AST · строки 142–151

```
144 Вызывает ensure(!Left.IsEmpty() && !Right.IsEmpty())
145 Объявляет — TStringBuilder<256> Builder;
146 Вызывает Builder.Reserve(Left.Len() + 1 + Right.Len() + 1 /* \0 */)
147 Вызывает Builder.Append(Left)
148 Вызывает Builder.Append(TEXT("|"))
149 Вызывает Builder.Append(Right)
150 Возвращает FString(Builder)
```

<a id="sym-729427"></a>

## RigVMStringUtils::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 153 · function

```
FString RigVMStringUtils::JoinNodePath(const TArray<FString> & InParts)
```

AST · строки 153–156

```
155 Возвращает JoinStrings(InParts, TEXT("|"))
```

<a id="sym-729428"></a>

## RigVMStringUtils::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 158 · function

```
bool RigVMStringUtils::SplitPinPathAtStart(const FString & InPinPath,FString & LeftMost,FString & Right)
```

AST · строки 158–161

```
160 Возвращает InPinPath.Split(TEXT("."), &LeftMost, &Right, ESearchCase::IgnoreCase, ESearchDir::FromStart)
```

<a id="sym-729429"></a>

## RigVMStringUtils::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 163 · function

```
bool RigVMStringUtils::SplitPinPathAtStart(FStringView InPinPath,FStringView & LeftMost,FStringView & Right)
```

AST · строки 163–166

```
165 Возвращает UE::String::SplitFirst(InPinPath, TEXT("."), LeftMost, Right, ESearchCase::IgnoreCase)
```

<a id="sym-729430"></a>

## RigVMStringUtils::SplitPinPathAtEnd

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 168 · function

```
bool RigVMStringUtils::SplitPinPathAtEnd(const FString & InPinPath,FString & Left,FString & RightMost)
```

AST · строки 168–171

```
170 Возвращает InPinPath.Split(TEXT("."), &Left, &RightMost, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
```

<a id="sym-729431"></a>

## RigVMStringUtils::SplitPinPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 173 · function

```
bool RigVMStringUtils::SplitPinPath(const FString & InPinPath,TArray<FString> & Parts)
```

AST · строки 173–176

```
175 Возвращает SplitString(InPinPath, TEXT("."), Parts)
```

<a id="sym-729432"></a>

## RigVMStringUtils::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 178 · function

```
FString RigVMStringUtils::JoinPinPath(const FString & Left,const FString & Right)
```

AST · строки 178–187

```
180 Вызывает ensure(!Left.IsEmpty() && !Right.IsEmpty())
181 Объявляет — TStringBuilder<256> Builder;
182 Вызывает Builder.Reserve(Left.Len() + 1 + Right.Len() + 1 /* \0 */)
183 Вызывает Builder.Append(Left)
184 Вызывает Builder.Append(TEXT("."))
185 Вызывает Builder.Append(Right)
186 Возвращает FString(Builder)
```

<a id="sym-729433"></a>

## RigVMStringUtils::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 189 · function

```
FString RigVMStringUtils::JoinPinPath(const TArray<FString> & InParts)
```

AST · строки 189–192

```
191 Возвращает JoinStrings(InParts, TEXT("."))
```

<a id="sym-729434"></a>

## RigVMStringUtils::JoinDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 194 · function

```
FString RigVMStringUtils::JoinDefaultValue(const TArray<FString> & InParts)
```

AST · строки 194–197

```
196 Возвращает JoinStrings(InParts, TEXT(","), TEXT("("), TEXT(")"))
```

<a id="sym-729435"></a>

## RigVMStringUtils::SplitDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 199 · function

```
TArray<FString> RigVMStringUtils::SplitDefaultValue(const FString & InDefaultValue)
```

AST · строки 199–278

```
201 Объявляет — TArray<FString> Parts;
202 Если (InDefaultValue.IsEmpty())
204   Возвращает Parts
207 Если (InDefaultValue[0] != TCHAR('('))
209   Возвращает Parts
211 Если (InDefaultValue[InDefaultValue.Len() - 1] != TCHAR(')'))
213   Возвращает Parts
216 Объявляет — FString Content = InDefaultValue.Mid(1, InDefaultValue.Len() - 2);
217 Объявляет — int32 BraceCount = 0;
218 Объявляет — int32 QuoteCount = 0;
220 Объявляет — const int32 ContentLen = Content.Len();
221 Объявляет — FString CurrentPart;
222 Вызывает CurrentPart.Reserve(ContentLen)
224 Объявляет — int32 LastPartStartIndex = 0;
225 Цикл — for (int32 CharIndex = 0; CharIndex < ContentLen; CharIndex++)
227   Объявляет — const TCHAR Char = Content[CharIndex];
229   Если (Char == TCHAR(' ') && QuoteCount == 0)
231     Переходит к следующей итерации — continue;
234   Если (QuoteCount > 0)
236     Если (Char == TCHAR('"'))
238       Записывает в QuoteCount значение 0
241   Иначе
241     Если (Char == TCHAR('"'))
243       Записывает в QuoteCount значение 1
246   Если (Char == TCHAR('('))
248     Если (QuoteCount == 0)
250       Операция — BraceCount++
253   Иначе
253     Если (Char == TCHAR(')'))
255       Если (QuoteCount == 0)
257         Операция — BraceCount--
258         Записывает в BraceCount значение FMath::Max<int32>(BraceCount, 0)
261     Иначе
261       Если (Char == TCHAR(',') && BraceCount == 0 && QuoteCount == 0)
263         Вызывает Parts.Add(CurrentPart)
264         Записывает в LastPartStartIndex значение CharIndex + 1
265         Вызывает CurrentPart.Reset()
266         Переходит к следующей итерации — continue;
269   Вызывает CurrentPart.AppendChar(Char)
272 Если (!Content.IsEmpty())
275   Вызывает Parts.Add(Content.Mid(LastPartStartIndex).TrimStartAndEnd())
277 Возвращает Parts
```

<a id="sym-729436"></a>

## RigVMStringUtils::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMStringUtils.cpp, строка 281 · function

```
void RigVMStringUtils::SanitizeName(FString & InOutName,bool bAllowPeriod,bool bAllowSpace,int32 InMaxNameLength)
```

AST · строки 281–305

```
284 Цикл — for (int32 i = 0; i < InOutName.Len(); ++i)
286   Объявляет — TCHAR& C = InOutName[i];
288   Объявляет — const bool bGoodChar = FChar::IsAlpha(C) || // Any letter (upper and lowercase) anytime (C == '_') || (C == '-') || // _ and - anytime (bAllowPeriod && (C == '.')) || (bAllowSpace && (C == ' ')) || ((i > 0) && FChar::IsDigit(C));
295   Если (!bGoodChar)
297     Записывает в C значение '_'
301 Если (InOutName.Len() > InMaxNameLength)
303   Вызывает InOutName.LeftChopInline(InOutName.Len() - InMaxNameLength)
```

<a id="sym-729437"></a>

## UE_TRACE_EVENT_DEFINE

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 15 · prototype

```
RigVMChannel,"Traces RigVM (Rig Virtual Machine) execution and variable state for rewind debugging including literal memory, work memory, debug memory, external memory, draw interface, instruction visit info, and profiling data for debugging rig evaluation and control rig behavior." UE_TRACE_EVENT_DEFINE(RigVM,Literals)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-729438"></a>

## UE_TRACE_EVENT_DEFINE

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 16 · prototype

```
UE_TRACE_EVENT_DEFINE(RigVM,Execute)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-729439"></a>

## FRigVMTrace::RecordingStarted

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 20 · function

```
void FRigVMTrace::RecordingStarted()
```

AST · строки 20–27

```
22 Если (!CVarRigVMEnableRewindDebuggerTracing.GetValueOnAnyThread())
24   Завершает вызов без значения
26 Вызывает UE::Trace::ToggleChannel(TEXT("RigVM"), true)
```

<a id="sym-729440"></a>

## FRigVMTrace::RecordingStopped

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 29 · function

```
void FRigVMTrace::RecordingStopped()
```

AST · строки 29–32

```
31 Вызывает UE::Trace::ToggleChannel(TEXT("RigVM"), false)
```

<a id="sym-729441"></a>

## FRigVMTrace::SetupRigVMEvaluation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 34 · function

```
void FRigVMTrace::SetupRigVMEvaluation(FRigVMExtendedExecuteContext & InContext)
```

AST · строки 34–76

```
36 Объявляет — URigVMHost* Host = InContext.Host;
37 Если (Host == nullptr)
39   Завершает вызов без значения
42 Объявляет — URigVM* VM = Host->GetVM();
43 Если (VM == nullptr)
45   Завершает вызов без значения
48 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(RigVMChannel);
49 Если (!bChannelEnabled || VM == nullptr)
51   Завершает вызов без значения
54 Если (CANNOT_TRACE_OBJECT(Host))
56   Завершает вызов без значения
62 Объявляет — UWorld* World = Host->GetWorld();
63 Если (!World || CANNOT_TRACE_OBJECT(World) || CANNOT_TRACE_OBJECT(VM))
65   Завершает вызов без значения
68 Ветка препроцессора — #if WITH_EDITOR
69   Вызывает Host->SetIsInDebugMode(true)
72 Вызывает VM->CreateDebugMemory(InContext)
73 Вызывает InContext.MarkAllOperandsForDebugging()
75 Вызывает TRACE_OBJECT_WITH_OUTER(Host, Host->GetBoundOuterForTrace())
```

<a id="sym-729442"></a>

## FRigVMTrace::TraceRigVMEvaluation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 78 · function

```
void FRigVMTrace::TraceRigVMEvaluation(const FRigVMExtendedExecuteContext & InContext)
```

AST с фрагментами · строки 78–310

```
80 Объявляет — URigVMHost* Host = InContext.Host;
81 Если (Host == nullptr)
83   Завершает вызов без значения
86 Объявляет — URigVM* VM = Host->GetVM();
87 Если (VM == nullptr)
89   Завершает вызов без значения
92 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(RigVMChannel);
93 Если (!bChannelEnabled || VM == nullptr)
95   Завершает вызов без значения
98 Если (CANNOT_TRACE_OBJECT(Host))
100   Завершает вызов без значения
106 Объявляет — UWorld* World = Host->GetWorld();
107 Если (!World || CANNOT_TRACE_OBJECT(World) || CANNOT_TRACE_OBJECT(VM))
109   Завершает вызов без значения
112 Вызывает TRACE_OBJECT_WITH_OUTER(Host, Host->GetBoundOuterForTrace())
114 Объявляет — const bool bTraceLiterals = TRACE_OBJECT(VM);
115 Объявляет — constexpr bool bTraceExecute = true;
117 Объявляет — FRigVMTraceArchive LiteralMemoryArchive;
118 Если (bTraceLiterals)
120   Объявляет — FRigVMTraceArchiveWriter LiteralMemoryWriter(LiteralMemoryArchive);
121   Операция — LiteralMemoryWriter << VM->GetDefaultLiteralMemory()
124 Объявляет — FRigVMTraceArchive WorkMemoryArchive;
125 Если (bTraceExecute)
127   Объявляет — FRigVMTraceArchiveWriter WorkMemoryWriter(WorkMemoryArchive);
128   Операция — WorkMemoryWriter << const_cast<FRigVMMemoryStorageStruct&>(InContext.WorkMemoryStorage)
131 Объявляет — FRigVMTraceArchive DebugMemoryArchive;
132 Если (bTraceExecute)
134   Объявляет — FRigVMTraceArchiveWriter DebugMemoryWriter(DebugMemoryArchive);
135   Операция — DebugMemoryWriter << const_cast<FRigVMMemoryStorageStruct&>(InContext.DebugMemoryStorage)
138 Объявляет — FRigVMTraceArchive ExternalMemoryArchive;
139 Если (bTraceExecute)
141   Объявляет — FRigVMTraceArchiveWriter ExternalMemoryWriter(ExternalMemoryArchive);
143   Объявляет — FBinaryArchiveFormatter BinaryArchiveFormatter(ExternalMemoryWriter);
145   Объявляет — FStructuredArchive StructuredArchive(BinaryArchiveFormatter);
147   Объявляет — FStructuredArchive::FRecord RootRecord = StructuredArchive.Open().EnterRecord();
149   Объявляет — TArray<FName> FieldNames;
150   Объявляет — const TArray<FRigVMExternalVariable> ExternalVariables = Host->GetExternalVariablesImpl(false);
151   Объявляет — TArray<FRigVMExternalVariable> FilteredExternalVariables;
152   Перебор — for (const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
154     Если (ExternalVariable.GetProperty() && ExternalVariable.GetMemory())
156       Вызывает FilteredExternalVariables.Add(ExternalVariable)
157       Объявляет — const FName FieldName = FilteredExternalVariables.Last().GetProperty()->GetFName();
158       Вызывает FieldNames.Add(FieldName)
162   Операция — ExternalMemoryWriter << FieldNames
164   Перебор — for (FRigVMExternalVariable& FilteredExternalVariable : FilteredExternalVariables)
166     Вызывает check (FilteredExternalVariable.GetProperty() && FilteredExternalVariable.GetMemory())
168     Объявляет — const FName FieldName = FilteredExternalVariable.GetProperty()->GetFName();
169     Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*FieldName.ToString());
170     Вызывает FilteredExternalVariable.GetProperty()->SerializeItem(PropertyField, FilteredExternalVariable.GetMemory())
178 Объявляет — FRigVMTraceArchive DrawInterfaceArchive;
179 Если (bTraceExecute)
181   Объявляет — FRigVMTraceArchiveWriter DrawInterfaceWriter(DrawInterfaceArchive);
183   Объявляет — FBinaryArchiveFormatter BinaryArchiveFormatter(DrawInterfaceWriter);
185   Объявляет — FStructuredArchive StructuredArchive(BinaryArchiveFormatter);
187   Объявляет — FStructuredArchive::FRecord RootRecord = StructuredArchive.Open().EnterRecord();
189   Если (const FProperty* DrawInterfaceProperty = URigVMHost::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URigVMHost, DrawInterface)))
191     Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*DrawInterfaceProperty->GetName());
192     Вызывает DrawInterfaceProperty->SerializeItem(PropertyField, &Host->GetDrawInterface())
194   Если (const FProperty* DrawContainerProperty = URigVMHost::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URigVMHost, DrawContainer)))
196     Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*DrawContainerProperty->GetName());
197     Вызывает DrawContainerProperty->SerializeItem(PropertyField, &Host->GetDrawContainer())
205 Объявляет — FRigVMTraceArchive HostConstantDataArchive;
206 Если (bTraceLiterals)
208   Объявляет — FRigVMTraceArchiveWriter HostConstantDataWriter(HostConstantDataArchive);
209   Вызывает Host->TraceConstantData(HostConstantDataWriter)
212 Объявляет — FRigVMTraceArchive HostExecuteDataArchive;
213 Если (bTraceExecute)
215   Объявляет — FRigVMTraceArchiveWriter HostExecuteDataWriter(HostExecuteDataArchive);
216   Вызывает Host->TraceExecuteData(HostExecuteDataWriter)
219 Объявляет — FString JoinedEntries;
220 Если (bTraceExecute)
222   Объявляет — TArray<FString> Entries;
223   Перебор — for (const int32& EntryIndex : InContext.EntriesBeingExecuted)
225     Если (EntryIndex >= 0 && EntryIndex < VM->GetByteCode().NumEntries())
227       Вызывает Entries.AddUnique(VM->GetByteCode().GetEntry(EntryIndex).Name.ToString())
230   Если (Entries.Num() > 0)
232     Записывает в JoinedEntries значение RigVMStringUtils::JoinStrings(Entries, TEXT(","))
236 Объявляет — static const TArray<int32> EmptyInt32Array;
237 Объявляет — static const TArray<uint64> EmptyUInt64Array;
239 Ветка препроцессора — #if WITH_EDITOR
240   Объявляет — FRigVMInstructionVisitInfo* InstructionVisitInfo = InContext.GetRigVMInstructionVisitInfo();
241   Объявляет — const TArray<int32>& VisitedInstructions = InstructionVisitInfo ? InstructionVisitInfo->GetInstructionVisitOrder() : EmptyInt32Array;
243   Объявляет — FRigVMProfilingInfo* ProfilingInfo = InContext.GetRigVMProfilingInfo();
244   Объявляет — uint64 OverallCycles = ProfilingInfo ? ProfilingInfo->GetOverallCycles() : 0;
245   Объявляет — const TArray<uint64>& InstructionCycles = ProfilingInfo ? ProfilingInfo->InstructionCyclesDuringLastRun : EmptyUInt64Array;
246   Ветка препроцессора — #else
247     Объявляет — const TArray<int32>& VisitedInstructions = EmptyInt32Array;
248     Объявляет — uint64 OverallCycles = 0;
249     Объявляет — const TArray<uint64>& InstructionCycles = EmptyUInt64Array;
252 Если (bTraceLiterals)
254   Вызывает LiteralMemoryArchive.Compress()
255   Вызывает HostConstantDataArchive.Compress()
257   Объявляет — FString HostGeneratedBy;
258   Ветка препроцессора — #if WITH_EDITOR
259     Если (const UClass* Class = Host->GetClass())
261       Если (const UObject* GeneratedBy = Class->ClassGeneratedBy.Get())
263         Если (const UPackage* Package = GeneratedBy->GetOutermost())
265           Записывает в HostGeneratedBy значение Package->GetPathName()
271   Операция — UE_TRACE_LOG(RigVM, Literals, RigVMChannel) << Literals.Cycles(FPlatformTime::Cycles64()) << Literals.RecordingTime(FObjectTrace::GetObjectWorldElapsedTime(World)) << Literals.RigVMObjectVersion(FRigVMObjectVersion::LatestVersion) << Literals.HostId(FObjectTrace::GetObjectId(Host)) << Literals.BoundOuterId(FObjectTrace::GetObjectId(Host->GetBoundOuterForTrace())) << Literals.VMHash(InContext.VMHash) << Literals.ByteCodeHash(VM->GetByteCode().GetByteCodeHash()) << Literals.LiteralMemory(LiteralMemoryArchive.GetOverallData(), LiteralMemoryArchive.OverallNum()) << Literals.HostGeneratedBy(*HostGeneratedBy, HostGeneratedBy.Len()) << Literals.HostConstantData(HostConstantDataArchive.GetOverallData(), HostConstantDataArchive.OverallNum())
284 Если (bTraceExecute)
286   Вызывает WorkMemoryArchive.Compress()
287   Вызывает DebugMemoryArchive.Compress()
288   Вызывает ExternalMemoryArchive.Compress()
289   Вызывает DrawInterfaceArchive.Compress()
290   Вызывает HostExecuteDataArchive.Compress()
292   Операция — UE_TRACE_LOG(RigVM, Execute, RigVMChannel) << Execute.Cycles(FPlatformTime::Cycles64()) << Execute.RecordingTime(FObjectTrace::GetObjectWorldElapsedTime(World)) << Execute.AbsoluteTime(Host->GetAbsoluteTime()) << Execute.DeltaTime(Host->GetDeltaTime()) << Execute.HostId(FObjectTrace::GetObjectId(Host)) << Execute.WorldId(FObjectTrace::GetObjectId(World)) << Execute.RigVMObjectVersion(FRigVMObjectVersion::LatestVersion) << Execute.WorkMemory(WorkMemoryArchive.GetOverallData(), WorkMemoryArchive.OverallNum()) << Execute.DebugMemory(DebugMemoryArchive.GetOverallData(), DebugMemoryArchive.OverallNum()) << Execute.ExternalMemory(ExternalMemoryArchive.GetOverallData(), ExternalMemoryArchive.OverallNum()) << Execute.Entries(*JoinedEntries, JoinedEntries.Len()) << Execute.VisitedInstructions(VisitedInstructions.GetData(), VisitedInstructions.Num()) << Execute.OverallCycles(OverallCycles) << Execute.InstructionCycles(InstructionCycles.GetData(), InstructionCycles.Num()) << Execute.DrawInterface(DrawInterfaceArchive.GetOverallData(), DrawInterfaceArchive.OverallNum()) << Execute.HostExecuteData(HostExecuteDataArchive.GetOverallData(), HostExecuteDataArchive.OverallNum())
```

<a id="sym-729443"></a>

## FRigVMTrace::RestoreRigVMConstantData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 312 · function

```
bool FRigVMTrace::RestoreRigVMConstantData(FRigVMExtendedExecuteContext & InOutContext,const FRigVMTraceConstantData & InConstantData)
```

AST · строки 312–346

```
314 Объявляет — URigVMHost* Host = InOutContext.Host;
315 Если (Host == nullptr)
317   Возвращает false
320 Объявляет — URigVM* VM = InOutContext.GetVM();
321 Если (VM == nullptr)
323   Возвращает false
326 Если (VM->GetVMHash() != InConstantData.VMHash)
328   Возвращает false
331 Вызывает Host->StartPlayingRewindDebugTrace()
335 Объявляет — FRigVMTraceArchiveReader LiteralMemoryReader(const_cast<FRigVMTraceArchive&>(InConstantData.LiteralMemory));
336 Вызывает VM->GetDefaultLiteralMemory().Serialize(LiteralMemoryReader)
341 Объявляет — FRigVMTraceArchiveReader HostConstantDataReader(const_cast<FRigVMTraceArchive&>(InConstantData.HostConstantData));
342 Вызывает Host->LoadTracedConstantData(HostConstantDataReader)
345 Возвращает true
```

<a id="sym-729444"></a>

## FRigVMTrace::RestoreRigVMExecuteData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTrace.cpp, строка 348 · function

```
bool FRigVMTrace::RestoreRigVMExecuteData(FRigVMExtendedExecuteContext & InOutContext,const FRigVMTraceExecuteData & InExecuteData)
```

AST · строки 348–523

```
350 Ветка препроцессора — #if WITH_EDITOR
352   Объявляет — URigVMHost* Host = InOutContext.Host;
353   Если (Host == nullptr)
355     Возвращает false
358   Объявляет — URigVM* VM = InOutContext.GetVM();
359   Если (VM == nullptr)
361     Возвращает false
364   Вызывает Host->StartPlayingRewindDebugTrace()
367   Вызывает Host->SetAbsoluteAndDeltaTime(static_cast<float>(InExecuteData.AbsoluteTime), static_cast<float>(InExecuteData.DeltaTime))
370   Объявляет — TArray<FString> Entries;
371   Если (!InExecuteData.Entries.IsEmpty())
373     Вызывает RigVMStringUtils::SplitString(InExecuteData.Entries, TEXT(","), Entries)
376   Объявляет — TArray<FString> EntriesInByteCode;
377   Цикл — for(int32 EntryIndex = 0; EntryIndex < VM->GetByteCode().NumEntries(); EntryIndex++)
379     Объявляет — const FRigVMByteCodeEntry& Entry = VM->GetByteCode().GetEntry(EntryIndex);
380     Вызывает EntriesInByteCode.Add(Entry.Name.ToString())
383   Вызывает InOutContext.EntriesBeingExecuted.Reset()
384   Перебор — for (const FString& Entry : Entries)
386     Объявляет — const int32 EntryIndex = EntriesInByteCode.Find(Entry);
387     Если (EntryIndex != INDEX_NONE)
389       Вызывает InOutContext.EntriesBeingExecuted.Add(EntryIndex)
394   Если (InOutContext.InstructionVisitInfo)
396     Вызывает InOutContext.InstructionVisitInfo->SetupInstructionTracking(VM->GetByteCode().GetNumInstructions(), VM->GetByteCode().NumCallables())
398     Если (Entries.Num() > 0)
400       Записывает в InOutContext.InstructionVisitInfo->FirstEntryEventInQueue значение *Entries[0]
403     Записывает в InOutContext.InstructionVisitInfo->InstructionVisitOrder значение InExecuteData.VisitedInstructions
404     Перебор — for (const int32& VisitedInstruction : InExecuteData.VisitedInstructions)
406       Если (InOutContext.InstructionVisitInfo->InstructionVisitedDuringLastRun.IsValidIndex(VisitedInstruction))
408         Операция — InOutContext.InstructionVisitInfo->InstructionVisitedDuringLastRun[VisitedInstruction]++
414   Если (InOutContext.ProfilingInfo)
416     Вызывает InOutContext.ProfilingInfo->SetupInstructionTracking(VM->GetByteCode().GetNumInstructions(), VM->GetByteCode().NumCallables(), true)
417     Записывает в InOutContext.ProfilingInfo->OverallCycles значение InExecuteData.OverallCycles
418     Записывает в InOutContext.ProfilingInfo->LastExecutionMicroSeconds значение static_cast<double>(InOutContext.ProfilingInfo->OverallCycles) * FPlatformTime::GetSecondsPerCycle() * 1000.0 * 1000.0
419     Записывает в InOutContext.ProfilingInfo->InstructionCyclesDuringLastRun значение InExecuteData.InstructionCycles
423   Если (!InExecuteData.WorkMemory.IsPayloadEmpty())
425     Если (FRigVMMemoryStorageStruct* WorkMemory = VM->GetWorkMemory(InOutContext))
427       Объявляет — FRigVMTraceArchiveReader WorkMemoryReader(const_cast<FRigVMTraceArchive&>(InExecuteData.WorkMemory));
428       Вызывает WorkMemory->Serialize(WorkMemoryReader)
430     Иначе
432       Возвращает false
437   Если (!InExecuteData.DebugMemory.IsPayloadEmpty())
439     Объявляет — FRigVMMemoryStorageStruct* DebugMemory = VM->GetDebugMemory(InOutContext);
440     Если (!DebugMemory || DebugMemory->Num() == 0)
442       Записывает в DebugMemory значение VM->CreateDebugMemory(InOutContext)
443       Вызывает InOutContext.MarkAllOperandsForDebugging()
446     Объявляет — FRigVMTraceArchiveReader DebugMemoryReader(const_cast<FRigVMTraceArchive&>(InExecuteData.DebugMemory));
447     Вызывает DebugMemory->Serialize(DebugMemoryReader)
451   Если (!InExecuteData.ExternalMemory.IsPayloadEmpty())
453     Объявляет — FRigVMTraceArchiveReader ExternalMemoryReader(const_cast<FRigVMTraceArchive&>(InExecuteData.ExternalMemory));
455     Объявляет — FBinaryArchiveFormatter BinaryArchiveFormatter(ExternalMemoryReader);
457     Объявляет — FStructuredArchive StructuredArchive(BinaryArchiveFormatter);
459     Объявляет — FStructuredArchive::FRecord RootRecord = StructuredArchive.Open().EnterRecord();
461     Объявляет — TArray<FName> FieldNames;
462     Операция — ExternalMemoryReader << FieldNames
464     Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = Host->GetExternalVariablesImpl(false);
465     Перебор — for (FRigVMExternalVariable& ExternalVariable : ExternalVariables)
467       Если (ExternalVariable.GetProperty() && ExternalVariable.GetMemory())
469         Объявляет — const FName FieldName = ExternalVariable.GetProperty()->GetFName();
470         Если (!FieldNames.Contains(FieldName))
472           Переходит к следующей итерации — continue;
474         Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*FieldName.ToString());
475         Вызывает ExternalVariable.GetProperty()->SerializeItem(PropertyField, ExternalVariable.GetMemory())
485   Если (!InExecuteData.DrawInterface.IsPayloadEmpty())
487     Объявляет — FRigVMTraceArchiveReader DrawInterfaceReader(const_cast<FRigVMTraceArchive&>(InExecuteData.DrawInterface));
489     Объявляет — FBinaryArchiveFormatter BinaryArchiveFormatter(DrawInterfaceReader);
491     Объявляет — FStructuredArchive StructuredArchive(BinaryArchiveFormatter);
493     Объявляет — FStructuredArchive::FRecord RootRecord = StructuredArchive.Open().EnterRecord();
495     Объявляет — const FProperty* DrawInterfaceProperty = URigVMHost::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URigVMHost, DrawInterface));
496     Вызывает check(DrawInterfaceProperty)
498     Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*DrawInterfaceProperty->GetName());
499     Вызывает DrawInterfaceProperty->SerializeItem(PropertyField, &Host->GetDrawInterface())
501     Объявляет — const FProperty* DrawContainerProperty = URigVMHost::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URigVMHost, DrawContainer));
502     Вызывает check(DrawContainerProperty)
504     Объявляет — FStructuredArchiveSlot PropertyField = RootRecord.EnterField(*DrawContainerProperty->GetName());
505     Вызывает DrawContainerProperty->SerializeItem(PropertyField, &Host->GetDrawContainer())
514   Если (!InExecuteData.HostExecuteData.IsPayloadEmpty())
516     Объявляет — FRigVMTraceArchiveReader HostExecuteDataReader(const_cast<FRigVMTraceArchive&>(InExecuteData.HostExecuteData));
517     Вызывает Host->LoadTracedExecuteData(HostExecuteDataReader)
522 Возвращает true
```

<a id="sym-729445"></a>

## FRigVMTraceArchive::FRigVMTraceArchive

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 9 · function

```
FRigVMTraceArchive::FRigVMTraceArchive()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Reset()
```

<a id="sym-729446"></a>

## FRigVMTraceArchive::Reset

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 14 · function

```
void FRigVMTraceArchive::Reset()
```

AST · строки 14–19

```
16 Вызывает Buffer.Reset()
17 Вызывает Buffer.AddZeroed(sizeof(FHeader))
18 Записывает в Header() значение FHeader()
```

<a id="sym-729447"></a>

## FRigVMTraceArchive::Empty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 21 · function

```
void FRigVMTraceArchive::Empty()
```

AST · строки 21–26

```
23 Вызывает Buffer.Empty()
24 Вызывает Buffer.AddZeroed(sizeof(FHeader))
25 Записывает в Header() значение FHeader()
```

<a id="sym-729448"></a>

## FRigVMTraceArchive::IsPayloadEmpty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 28 · function

```
bool FRigVMTraceArchive::IsPayloadEmpty() const
```

AST · строки 28–31

```
30 Возвращает PayloadNum() == 0
```

<a id="sym-729449"></a>

## FRigVMTraceArchive::Compress

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 33 · function

```
bool FRigVMTraceArchive::Compress()
```

AST · строки 33–82

```
35 Если (IsCompressed())
37   Возвращает false
40 Если (IsPayloadEmpty())
42   Возвращает false
45 Объявляет — const FHeader OriginalHeader = Header();
46 Вызывает verify(OriginalHeader.UncompressedSize != INDEX_NONE)
47 Вызывает verify(OriginalHeader.UncompressedSize == PayloadNum())
50 Объявляет — const int32 UpperCompressedSizePayloadOnly = FCompression::CompressMemoryBound(NAME_Oodle, OriginalHeader.UncompressedSize);
51 Объявляет — const int32 UpperCompressedSizeIncludingHeader = UpperCompressedSizePayloadOnly + sizeof(FHeader);
53 Объявляет — TArray<uint8> CompressedBuffer;
54 Вызывает CompressedBuffer.SetNumUninitialized(UpperCompressedSizeIncludingHeader)
56 Объявляет — int32 CompressedSizePayloadOnly = UpperCompressedSizePayloadOnly;
59 Если (FCompression::CompressMemory(NAME_Oodle, CompressedBuffer.GetData() + sizeof(FHeader), CompressedSizePayloadOnly, GetPayloadData(), PayloadNum(), COMPRESS_BiasMemory))
62   Если (CompressedSizePayloadOnly < OriginalHeader.UncompressedSize)
64     Вызывает CompressedBuffer.SetNum(CompressedSizePayloadOnly + sizeof(FHeader))
65     Записывает в Buffer значение MoveTemp(CompressedBuffer)
66     Вызывает Buffer.Shrink()
68     Объявляет — FHeader& CurrentHeader = Header();
69     Записывает в CurrentHeader значение OriginalHeader
70     Записывает в CurrentHeader.CompressedSize значение CompressedSizePayloadOnly
71     Записывает в CurrentHeader.bIsCompressed значение true
73     Вызывает verify(CurrentHeader.CompressedSize != INDEX_NONE)
74     Вызывает verify(CurrentHeader.CompressedSize == PayloadNum())
75     Вызывает verify(CurrentHeader.UncompressedSize != INDEX_NONE)
76     Вызывает verify(CurrentHeader.UncompressedSize > CurrentHeader.CompressedSize)
77     Возвращает true
81 Возвращает false
```

<a id="sym-729450"></a>

## FRigVMTraceArchive::Decompress

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 84 · function

```
bool FRigVMTraceArchive::Decompress()
```

AST · строки 84–115

```
86 Если (!IsCompressed())
88   Возвращает true
91 Объявляет — const FHeader OriginalHeader = Header();
92 Вызывает verify(OriginalHeader.CompressedSize != INDEX_NONE)
93 Вызывает verify(OriginalHeader.UncompressedSize != INDEX_NONE)
94 Вызывает verify(OriginalHeader.UncompressedSize > OriginalHeader.CompressedSize)
95 Вызывает verify(OriginalHeader.CompressedSize == PayloadNum())
97 Объявляет — TArray<uint8> UncompressedBuffer;
98 Вызывает UncompressedBuffer.SetNumUninitialized(OriginalHeader.UncompressedSize + sizeof(FHeader))
100 Если (FCompression::UncompressMemory(NAME_Oodle, UncompressedBuffer.GetData() + sizeof(FHeader), OriginalHeader.UncompressedSize, GetPayloadData(), PayloadNum()))
102   Записывает в Buffer значение MoveTemp(UncompressedBuffer)
104   Объявляет — FHeader& CurrentHeader = Header();
105   Записывает в CurrentHeader значение OriginalHeader
106   Записывает в CurrentHeader.CompressedSize значение INDEX_NONE
107   Записывает в CurrentHeader.bIsCompressed значение false
109   Вызывает verify(CurrentHeader.UncompressedSize != INDEX_NONE)
110   Вызывает verify(CurrentHeader.UncompressedSize == PayloadNum())
111   Возвращает true
114 Возвращает false
```

<a id="sym-729451"></a>

## FRigVMTraceArchive::GetHeader

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 117 · function

```
const FRigVMTraceArchive::FHeader & FRigVMTraceArchive::GetHeader() const
```

Границы Ctags · строки 117–120

```
119 Возвращает const_cast<FRigVMTraceArchive*>(this)->Header()
```

<a id="sym-729452"></a>

## FRigVMTraceArchive::Header

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 122 · function

```
FRigVMTraceArchive::FHeader & FRigVMTraceArchive::Header()
```

Границы Ctags · строки 122–126

```
124 Вызывает check(Buffer.Num() >= sizeof(FHeader))
125 Возвращает *reinterpret_cast<FHeader*>(GetOverallData())
```

<a id="sym-729453"></a>

## FRigVMTraceArchive::IsCompressed

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 128 · function

```
bool FRigVMTraceArchive::IsCompressed() const
```

AST · строки 128–131

```
130 Возвращает GetHeader().bIsCompressed
```

<a id="sym-729454"></a>

## FRigVMTraceArchive::GetUncompressedSize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 133 · function

```
int32 FRigVMTraceArchive::GetUncompressedSize() const
```

AST · строки 133–136

```
135 Возвращает GetHeader().UncompressedSize
```

<a id="sym-729455"></a>

## FRigVMTraceArchive::GetCompressedSize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 138 · function

```
int32 FRigVMTraceArchive::GetCompressedSize() const
```

AST · строки 138–141

```
140 Возвращает GetHeader().CompressedSize
```

<a id="sym-729456"></a>

## FRigVMTraceArchive::GetPayloadData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 143 · function

```
uint8 * FRigVMTraceArchive::GetPayloadData()
```

AST · строки 143–150

```
145 Если (IsPayloadEmpty())
147   Возвращает nullptr
149 Возвращает Buffer.GetData() + sizeof(FHeader)
```

<a id="sym-729457"></a>

## FRigVMTraceArchive::GetPayloadData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 152 · function

```
const uint8 * FRigVMTraceArchive::GetPayloadData() const
```

AST · строки 152–159

```
154 Если (IsPayloadEmpty())
156   Возвращает nullptr
158 Возвращает Buffer.GetData() + sizeof(FHeader)
```

<a id="sym-729458"></a>

## FRigVMTraceArchive::PayloadNum

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 161 · function

```
int32 FRigVMTraceArchive::PayloadNum() const
```

AST · строки 161–164

```
163 Возвращает FMath::Max<int32>(0, Buffer.Num() - sizeof(FHeader))
```

<a id="sym-729459"></a>

## FRigVMTraceArchive::GetOverallData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 166 · function

```
uint8 * FRigVMTraceArchive::GetOverallData()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Buffer.GetData()
```

<a id="sym-729460"></a>

## FRigVMTraceArchive::GetOverallData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 171 · function

```
const uint8 * FRigVMTraceArchive::GetOverallData() const
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает Buffer.GetData()
```

<a id="sym-729461"></a>

## FRigVMTraceArchive::OverallNum

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 176 · function

```
int32 FRigVMTraceArchive::OverallNum() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Buffer.Num()
```

<a id="sym-729462"></a>

## FRigVMTraceArchive::SetOverallBuffer

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 181 · function

```
void FRigVMTraceArchive::SetOverallBuffer(const TArrayView<const uint8> & InBuffer)
```

AST · строки 181–184

```
183 Вызывает SetOverallBuffer(TArrayView<uint8>(const_cast<uint8*>(InBuffer.GetData()), InBuffer.Num()))
```

<a id="sym-729463"></a>

## FRigVMTraceArchive::SetOverallBuffer

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 186 · function

```
void FRigVMTraceArchive::SetOverallBuffer(const TArrayView<uint8> & InBuffer)
```

AST с фрагментами · строки 186–212

```
188 Если (InBuffer.IsEmpty())
190   Вызывает Reset()
191   Завершает вызов без значения
194 Вызывает check(InBuffer.Num() >= sizeof(FHeader))
195 Вызывает Buffer.Reset()
196 Вызывает Buffer.Append(InBuffer)
198 Объявляет — FHeader& H = Header();
200 Если (H.bIsCompressed)
202   Вызывает verify(H.CompressedSize != INDEX_NONE)
203   Вызывает verify(H.UncompressedSize != INDEX_NONE)
204   Вызывает verify(H.CompressedSize < H.UncompressedSize)
206 Иначе
208   Вызывает verify(H.CompressedSize == INDEX_NONE)
211 Вызывает verify(H.VersionsOffset < H.UncompressedSize)
```

<a id="sym-729464"></a>

## FRigVMTraceArchiveWriter::FRigVMTraceArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 214 · function

```
FRigVMTraceArchiveWriter::FRigVMTraceArchiveWriter(FRigVMTraceArchive & InArchive)
```

AST · строки 214–222

```
215 Инициализирует — : Archive( InArchive ) , Offset(0)
218 Вызывает SetIsSaving(true)
219 Вызывает SetIsLoading(false)
220 Вызывает UsingCustomVersion(FRigVMObjectVersion::GUID)
221 Записывает в ArIgnoreOuterRef значение 1
```

<a id="sym-729465"></a>

## FRigVMTraceArchiveWriter::~FRigVMTraceArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 224 · function

```
FRigVMTraceArchiveWriter::~FRigVMTraceArchiveWriter()
```

AST · строки 224–235

```
226 Если (IsSaving())
228   Вызывает WriteVersions()
230   Объявляет — FRigVMTraceArchive::FHeader& H = Archive.Header();
231   Вызывает verify(!H.bIsCompressed)
232   Вызывает verify(H.CompressedSize == INDEX_NONE)
233   Записывает в H.UncompressedSize значение Archive.PayloadNum()
```

<a id="sym-729466"></a>

## FRigVMTraceArchiveWriter::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 237 · function

```
void FRigVMTraceArchiveWriter::Serialize(void * V,int64 Length)
```

AST · строки 237–268

```
239 Если (Length == 0)
241   Вызывает check(V == nullptr)
243 Иначе
245   Вызывает check(V)
246   Объявляет — int32 Start = IntCastChecked<int32, int64>(Offset) + sizeof(FRigVMTraceArchive::FHeader);
248   Если (Archive.Buffer.IsValidIndex(Start))
250     Объявляет — const int32 MissingBytes = IntCastChecked<int32, int64>(Length) - (Archive.Buffer.Num() - Start);
251     Если (MissingBytes > 0)
253       Операция — (void)Archive.Buffer.AddUninitialized(MissingBytes)
256   Иначе
256     Если (Start == Archive.Buffer.Num())
258       Записывает в Start значение Archive.Buffer.AddUninitialized(IntCastChecked<int32, int64>(Length))
260     Иначе
262       Вызывает checkNoEntry()
265   Вызывает FMemory::Memcpy( Archive.GetOverallData() + Start, V, Length )
266   Обновляет Offset операцией += с Length
```

<a id="sym-729467"></a>

## FRigVMTraceArchiveWriter::Tell

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 270 · function

```
int64 FRigVMTraceArchiveWriter::Tell()
```

AST · строки 270–273

```
272 Возвращает Offset
```

<a id="sym-729468"></a>

## FRigVMTraceArchiveWriter::TotalSize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 275 · function

```
int64 FRigVMTraceArchiveWriter::TotalSize()
```

Возвращает результат Archive.PayloadNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Archive.PayloadNum()
```

<a id="sym-729469"></a>

## FRigVMTraceArchiveWriter::Seek

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 280 · function

```
void FRigVMTraceArchiveWriter::Seek(int64 InPos)
```

AST · строки 280–284

```
282 Вызывает check((InPos >= 0) && (InPos <= Archive.PayloadNum()))
283 Записывает в Offset значение InPos
```

<a id="sym-729470"></a>

## FRigVMTraceArchiveWriter::WriteUObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 286 · function

```
void FRigVMTraceArchiveWriter::WriteUObject(const UObject * Obj)
```

AST · строки 286–316

```
288 Объявляет — uint64 Id = 0;
290 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
291   Если (Obj)
293     Если (const uint64* ExistingId = ObjectIdMap.Find(Obj))
295       Записывает в Id значение *ExistingId
297     Иначе
300       Если (const UClass* Class = Cast<UClass>(Obj))
302         Вызывает TRACE_TYPE(Class)
304       Вызывает TRACE_OBJECT(Obj)
307       Записывает в Id значение FObjectTrace::GetObjectId(Obj)
310       Вызывает ObjectIdMap.Add(Obj, Id)
315 Операция — *this << Id
```

<a id="sym-729471"></a>

## FRigVMTraceArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 318 · function

```
FArchive & FRigVMTraceArchiveWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 318–322

```
320 Вызывает WriteUObject(Obj)
321 Возвращает *this
```

<a id="sym-729472"></a>

## FRigVMTraceArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 324 · function

```
FArchive & FRigVMTraceArchiveWriter::operator <<(FName & Value)
```

Границы Ctags · строки 324–343

```
326 Если (const int64* StringOffsetPtr = NameToOffset.Find(Value))
328   Объявляет — uint8 State = StoringStringAsOffset;
329   Операция — *this << State
331   Объявляет — int64 StringOffset = *StringOffsetPtr;
332   Операция — *this << StringOffset
334 Иначе
336   Объявляет — uint8 State = StoringStringAsString;
337   Операция — *this << State
338   Вызывает NameToOffset.Add(Value, Tell())
339   Объявляет — FString NameAsString = Value.IsNone() ? FString() : Value.ToString();
340   Операция — *this << NameAsString
342 Возвращает *this
```

<a id="sym-729473"></a>

## FRigVMTraceArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 345 · function

```
FArchive & FRigVMTraceArchiveWriter::operator <<(FText & Value)
```

Границы Ctags · строки 345–350

```
347 Объявляет — FString ValueString = Value.ToString();
348 Операция — *this << ValueString
349 Возвращает *this
```

<a id="sym-729474"></a>

## FRigVMTraceArchiveWriter::WriteVersions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 352 · function

```
void FRigVMTraceArchiveWriter::WriteVersions()
```

AST · строки 352–365

```
354 Вызывает verify(!Archive.Header().bIsCompressed)
356 Объявляет — const FCustomVersionContainer& Versions = GetCustomVersions();
357 Объявляет — FCustomVersionArray VersionArray = Versions.GetAllVersions();
358 Если (VersionArray.IsEmpty())
360   Завершает вызов без значения
362 Записывает в Archive.Header().NumVersions значение VersionArray.Num()
363 Записывает в Archive.Header().VersionsOffset значение Offset
364 Операция — *this << VersionArray
```

<a id="sym-729475"></a>

## FRigVMTraceArchiveReader::FRigVMTraceArchiveReader

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 367 · function

```
FRigVMTraceArchiveReader::FRigVMTraceArchiveReader(FRigVMTraceArchive & InArchive)
```

AST · строки 367–378

```
368 Инициализирует — : FRigVMTraceArchiveWriter(InArchive)
370 Вызывает SetIsSaving(false)
371 Вызывает SetIsLoading(true)
372 Если (!Archive.Decompress())
374   Вызывает checkNoEntry()
375   Завершает вызов без значения
377 Вызывает ReadVersions()
```

<a id="sym-729476"></a>

## FRigVMTraceArchiveReader::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 380 · function

```
void FRigVMTraceArchiveReader::Serialize(void * V,int64 Length)
```

AST · строки 380–393

```
382 Если (Length == 0)
384   Вызывает check(V == nullptr)
386 Иначе
388   Вызывает check(V)
389   Вызывает check(Archive.PayloadNum() >= Offset + Length)
390   Вызывает FMemory::Memcpy( V, Archive.GetPayloadData() + IntCastChecked<int32, int64>(Offset), Length )
391   Обновляет Offset операцией += с Length
```

<a id="sym-729477"></a>

## FRigVMTraceArchiveReader::ReadUObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 395 · function

```
void FRigVMTraceArchiveReader::ReadUObject(UObject * & Obj)
```

AST · строки 395–413

```
397 Объявляет — uint64 Id = 0;
398 Объявляет — const int64 OffsetOfId = Tell();
399 Операция — *this << Id
401 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
402   Если (Id == 0)
404     Записывает в Obj значение nullptr
406   Иначе
408     Записывает в Obj значение FObjectTrace::GetObjectFromId(Id)
410   Ветка препроцессора — #else
411     Записывает в Obj значение nullptr
```

<a id="sym-729478"></a>

## FRigVMTraceArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 415 · function

```
FArchive & FRigVMTraceArchiveReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 415–419

```
417 Вызывает ReadUObject(Obj)
418 Возвращает *this
```

<a id="sym-729479"></a>

## FRigVMTraceArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 421 · function

```
FArchive & FRigVMTraceArchiveReader::operator <<(FName & Value)
```

Границы Ctags · строки 421–472

```
423 Объявляет — uint8 State = UINT8_MAX;
424 Операция — *this << State
426 Объявляет — auto ReadNameString = [this, &Value]() { const int64 OffsetOfString = Tell(); FString NameAsString; *this << NameAsString; if(NameAsString.IsEmpty()) { Value = FName(NAME_None); } else { Value = *NameAsString; } OffsetToName.FindOrAdd(OffsetOfString) = Value; };
442 Если (State == StoringStringAsString)
445   Вызывает ReadNameString()
447 Иначе
447   Если (State == StoringStringAsOffset)
449     Объявляет — int64 OffsetOfString = -1;
450     Операция — *this << OffsetOfString
452     Объявляет — const int32 OffsetOfString32 = IntCastChecked<int32, int64>(OffsetOfString);
453     Вызывает check(OffsetOfString32 >= 0 && OffsetOfString32 < Archive.PayloadNum())
455     Если (const FName* NamePtr = OffsetToName.Find(OffsetOfString))
457       Записывает в Value значение *NamePtr
459     Иначе
461       Объявляет — TGuardValue<int64> OffsetGuard(Offset, Offset);
462       Вызывает Seek(OffsetOfString)
463       Вызывает ReadNameString()
466   Иначе
468     Вызывает checkNoEntry()
471 Возвращает *this
```

<a id="sym-729480"></a>

## FRigVMTraceArchiveReader::operator <<::__anonb6f386820102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 427 · function

```
FRigVMTraceArchiveReader::operator <<::__anonb6f386820102()
```

Лямбда AST · строки 427–440

```
426 Захват лямбды — [this, &Value]
428 Объявляет — const int64 OffsetOfString = Tell();
429 Объявляет — FString NameAsString;
430 Операция — *this << NameAsString
431 Если (NameAsString.IsEmpty())
433   Записывает в Value значение FName(NAME_None)
435 Иначе
437   Записывает в Value значение *NameAsString
439 Записывает в OffsetToName.FindOrAdd(OffsetOfString) значение Value
```

<a id="sym-729481"></a>

## FRigVMTraceArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 474 · function

```
FArchive & FRigVMTraceArchiveReader::operator <<(FText & Value)
```

Границы Ctags · строки 474–480

```
476 Объявляет — FString ValueString;
477 Операция — *this << ValueString
478 Записывает в Value значение FText::FromString(ValueString)
479 Возвращает *this
```

<a id="sym-729482"></a>

## FRigVMTraceArchiveReader::ReadVersions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 482 · function

```
void FRigVMTraceArchiveReader::ReadVersions()
```

AST · строки 482–508

```
484 Объявляет — const FRigVMTraceArchive::FHeader Header = Archive.Header();
485 Вызывает verify(!Header.bIsCompressed)
486 Вызывает verify(Header.CompressedSize == INDEX_NONE)
488 Объявляет — const int32 NumVersions = Header.NumVersions;
489 Если (NumVersions > 0)
491   Объявляет — const int64 VersionOffset = Header.VersionsOffset;
492   Вызывает check(VersionOffset != INDEX_NONE)
494   Объявляет — TGuardValue<int64> OffsetGuard(Offset, Offset);
495   Вызывает Seek(VersionOffset)
497   Объявляет — FCustomVersionArray VersionArray;
498   Операция — *this << VersionArray
500   Объявляет — FCustomVersionContainer VersionContainer;
501   Перебор — for (const FCustomVersion& Version : VersionArray)
503     Объявляет — const FName FriendlyName = Version.GetFriendlyName();
504     Вызывает VersionContainer.SetVersion(Version.Key, Version.Version, FriendlyName)
506   Вызывает SetCustomVersions(VersionContainer)
```

<a id="sym-729483"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTraceArchive.cpp, строка 510 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMTraceArchive & Data)
```

Границы Ctags · строки 510–514

```
512 Операция — Ar << Data.Buffer
513 Возвращает Ar
```

<a id="sym-729484"></a>

## __anon85ee21440102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 19 · function

```
__anon85ee21440102()
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Вызывает FRigVMPluginsPrefixCache::Get()->Refresh()
```

<a id="sym-729485"></a>

## RigVMTypeUtils::BoolTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 45 · prototype

```
const FLazyName RigVMTypeUtils::BoolTypeName(BoolType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729486"></a>

## RigVMTypeUtils::FloatTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 46 · prototype

```
const FLazyName RigVMTypeUtils::FloatTypeName(FloatType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729487"></a>

## RigVMTypeUtils::DoubleTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 47 · prototype

```
const FLazyName RigVMTypeUtils::DoubleTypeName(DoubleType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729488"></a>

## RigVMTypeUtils::IntTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 48 · prototype

```
const FLazyName RigVMTypeUtils::IntTypeName(IntType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729489"></a>

## RigVMTypeUtils::Int32TypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 49 · prototype

```
const FLazyName RigVMTypeUtils::Int32TypeName(Int32Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-729490"></a>

## RigVMTypeUtils::Int64TypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 50 · prototype

```
const FLazyName RigVMTypeUtils::Int64TypeName(Int64Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-729491"></a>

## RigVMTypeUtils::UInt8TypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 51 · prototype

```
const FLazyName RigVMTypeUtils::UInt8TypeName(UInt8Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-729492"></a>

## RigVMTypeUtils::UInt32TypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 52 · prototype

```
const FLazyName RigVMTypeUtils::UInt32TypeName(UInt32Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-729493"></a>

## RigVMTypeUtils::UInt64TypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 53 · prototype

```
const FLazyName RigVMTypeUtils::UInt64TypeName(UInt64Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-729494"></a>

## RigVMTypeUtils::FNameTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 54 · prototype

```
const FLazyName RigVMTypeUtils::FNameTypeName(FNameType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729495"></a>

## RigVMTypeUtils::FStringTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 55 · prototype

```
const FLazyName RigVMTypeUtils::FStringTypeName(FStringType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729496"></a>

## RigVMTypeUtils::FTextTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 56 · prototype

```
const FLazyName RigVMTypeUtils::FTextTypeName(FTextType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729497"></a>

## RigVMTypeUtils::BoolArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 57 · prototype

```
const FLazyName RigVMTypeUtils::BoolArrayTypeName(BoolArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729498"></a>

## RigVMTypeUtils::FloatArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 58 · prototype

```
const FLazyName RigVMTypeUtils::FloatArrayTypeName(FloatArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729499"></a>

## RigVMTypeUtils::DoubleArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 59 · prototype

```
const FLazyName RigVMTypeUtils::DoubleArrayTypeName(DoubleArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729500"></a>

## RigVMTypeUtils::Int32ArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 60 · prototype

```
const FLazyName RigVMTypeUtils::Int32ArrayTypeName(Int32ArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729501"></a>

## RigVMTypeUtils::UInt32ArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 61 · prototype

```
const FLazyName RigVMTypeUtils::UInt32ArrayTypeName(UInt32ArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729502"></a>

## RigVMTypeUtils::UInt8ArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 62 · prototype

```
const FLazyName RigVMTypeUtils::UInt8ArrayTypeName(UInt8ArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729503"></a>

## RigVMTypeUtils::FNameArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 63 · prototype

```
const FLazyName RigVMTypeUtils::FNameArrayTypeName(FNameArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729504"></a>

## RigVMTypeUtils::FStringArrayTypeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 64 · prototype

```
const FLazyName RigVMTypeUtils::FStringArrayTypeName(FStringArrayType)
```

Реализация для этой записи пока не установлена.

<a id="sym-729505"></a>

## RigVMTypeUtils::RequiresCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 88 · function

```
bool RigVMTypeUtils::RequiresCPPTypeObject(const FString & InCPPType)
```

AST · строки 88–133

```
90 Объявляет — static const TCHAR* PrefixesRequiringCPPTypeObject[] = { TEXT("F"), TEXT("E"), TEXT("U"), TEXT("TObjectPtr<"), TEXT("TScriptInterface<"), TEXT("TSubclassOf<") };
98 Объявляет — static const TCHAR* CPPTypesNotRequiringCPPTypeObject[] = { TEXT("FString"), TEXT("FName"), TEXT("float"), TEXT("uint"), TEXT("uint8"), TEXT("uint16"), TEXT("uint32"), TEXT("uint64") };
109 Объявляет — FStringView InCPPTypeView = InCPPType;
110 Цикл с условием — while (InCPPTypeView.StartsWith(TEXT("TArray<")) && InCPPTypeView.EndsWith(TEXT(">")))
112   Вызывает InCPPTypeView.RemovePrefix(UE_ARRAY_COUNT("TArray<") - 1)
113   Вызывает InCPPTypeView.RemoveSuffix(1)
116 Перебор — for(const TCHAR* Type : CPPTypesNotRequiringCPPTypeObject)
118   Если (InCPPTypeView == Type)
120     Возвращает false
124 Перебор — for(const TCHAR* Prefix : PrefixesRequiringCPPTypeObject)
126   Если (InCPPTypeView.StartsWith(Prefix, ESearchCase::CaseSensitive))
128     Возвращает true
132 Возвращает false
```

<a id="sym-729506"></a>

## RigVMTypeUtils::FindObjectGlobally

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 135 · function

```
UObject * RigVMTypeUtils::FindObjectGlobally(const TCHAR * InObjectName,bool bUseRedirector)
```

AST · строки 135–196

```
139 Объявляет — UObject* Object = FindFirstObject<UField>(InObjectName, EFindFirstObjectOptions::NativeFirst);
140 Если (Object != nullptr)
142   Возвращает Object
146 Объявляет — FString ObjectNameStr(InObjectName);
147 Если (!ObjectNameStr.IsEmpty() && ObjectNameStr[0] == 'E')
149   Объявляет — FString Left, Right;
150   Если (ObjectNameStr.Split(TEXT("::"), &Left, &Right))
152     Записывает в ObjectNameStr значение Left
153     Записывает в Object значение FindFirstObject<UField>(*ObjectNameStr, EFindFirstObjectOptions::NativeFirst)
154     Если (Object != nullptr)
156       Возвращает Object
161 Если (!bUseRedirector)
163   Возвращает nullptr
166 Объявляет — FCoreRedirectObjectName OldObjectName (ObjectNameStr);
167 Объявляет — FCoreRedirectObjectName NewObjectName;
168 Объявляет — const bool bFoundRedirect = FCoreRedirects::RedirectNameAndValues( ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Type_Struct | ECoreRedirectFlags::Type_Enum, OldObjectName, NewObjectName, nullptr, ECoreRedirectMatchFlags::AllowPartialMatch);
175 Если (!bFoundRedirect)
177   Возвращает nullptr
180 Объявляет — const FString RedirectedObjectName = NewObjectName.ObjectName.ToString();
181 Объявляет — UPackage *Package = nullptr;
182 Если (!NewObjectName.PackageName.IsNone())
184   Записывает в Package значение FindPackage(nullptr, *NewObjectName.PackageName.ToString())
186 Если (Package != nullptr)
188   Записывает в Object значение FindObject<UField>(Package, *RedirectedObjectName)
190 Если (Package == nullptr || Object == nullptr)
193   Записывает в Object значение FindFirstObject<UField>(*RedirectedObjectName, EFindFirstObjectOptions::NativeFirst)
195 Возвращает Object
```

<a id="sym-729507"></a>

## RigVMTypeUtils::CPPTypeFromObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 198 · function

```
FString RigVMTypeUtils::CPPTypeFromObject(const UObject * InCPPTypeObject,EClassArgType InClassArgType)
```

AST · строки 198–225

```
200 Если (const UClass* Class = Cast<UClass>(InCPPTypeObject))
202   Если (InClassArgType == EClassArgType::AsClass)
204     Возвращает FString::Printf(RigVMTypeUtils::TSubclassOfTemplate, Class->GetPrefixCPP(), *Class->GetName())
206   Иначе
206     Если (Class->IsChildOf(UInterface::StaticClass()))
208       Возвращает FString::Printf(RigVMTypeUtils::TScriptInterfaceTemplate, TEXT("I"), *Class->GetName())
210     Иначе
212       Возвращает FString::Printf(RigVMTypeUtils::TObjectPtrTemplate, Class->GetPrefixCPP(), *Class->GetName())
215 Иначе
215   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InCPPTypeObject))
217     Возвращает GetUniqueStructTypeName(ScriptStruct)
219   Иначе
219     Если (const UEnum* Enum = Cast<UEnum>(InCPPTypeObject))
221       Возвращает RigVMTypeUtils::CPPTypeFromEnum(Enum)
224 Возвращает FString()
```

<a id="sym-729508"></a>

## RigVMTypeUtils::UserDefinedTypeFromCPPType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 227 · function

```
UObject * RigVMTypeUtils::UserDefinedTypeFromCPPType(FString & InOutCPPType,const FRigVMUserDefinedTypeResolver * InTypeResolver)
```

AST · строки 227–390

```
229 Объявляет — const FString OriginalTypeName = InOutCPPType;
230 Объявляет — UObject* CPPTypeObject = nullptr;
231 Вызывает InOutCPPType.Reset()
234 Если (InOutCPPType.IsEmpty() && InTypeResolver != nullptr && InTypeResolver->IsValid())
236   Объявляет — FString TypeNameToLookUp = OriginalTypeName;
237   Цикл с условием — while(IsArrayType(TypeNameToLookUp))
239     Записывает в TypeNameToLookUp значение BaseTypeFromArrayType(TypeNameToLookUp)
244   Записывает в CPPTypeObject значение InTypeResolver->GetTypeObjectByName(TypeNameToLookUp)
245   Если (CPPTypeObject)
247     Записывает в InOutCPPType значение PostProcessCPPType(OriginalTypeName, CPPTypeObject)
248     Возвращает CPPTypeObject
252 Ветка препроцессора — #if WITH_EDITOR
255   Если (InOutCPPType.IsEmpty())
257     Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
259     Объявляет — TArray<FAssetData> AssetDataList;
260     Объявляет — FARFilter AssetFilter;
261     Записывает в AssetFilter.bRecursiveClasses значение true
262     Записывает в AssetFilter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
264     Записывает в InOutCPPType значение OriginalTypeName
265     Цикл с условием — while(IsArrayType(InOutCPPType))
267       Записывает в InOutCPPType значение BaseTypeFromArrayType(InOutCPPType)
270     Если (OriginalTypeName.Contains(TEXT("FUserDefinedStruct_")))
272       Объявляет — static const FLazyName GuidTag(GET_MEMBER_NAME_CHECKED(UUserDefinedStruct, Guid));
274       Записывает в AssetFilter.ClassPaths значение { UUserDefinedStruct::StaticClass()->GetClassPathName() }
275       Вызывает AssetRegistry.GetAssets(AssetFilter, AssetDataList)
283       Объявляет — TArray<FString> OldPathNames = FLinkerLoad::FindPreviousPathNamesForClass(UUserDefinedStruct::StaticClass()->GetClassPathName().ToString(), false);
284       Перебор — for (const FString& OldPathName : OldPathNames)
286         Записывает в AssetFilter.ClassPaths значение { FTopLevelAssetPath(OldPathName) }
287         Вызывает AssetRegistry.GetAssets(AssetFilter, AssetDataList)
291       Если (CPPTypeObject == nullptr)
293         Перебор — for(const FAssetData& AssetData : AssetDataList)
295           Если (AssetData.FindTag(GuidTag))
297             Объявляет — const FString GuidBasedName = GetUniqueStructTypeName(AssetData.GetTagValueRef<FGuid>(GuidTag));
298             Если (GuidBasedName == InOutCPPType)
301               Объявляет — UObject* Obj = AssetData.FastGetAsset(!IsAsyncLoading());
302               Если (Obj == nullptr)
304                 Записывает в Obj значение AssetData.ToSoftObjectPath().ResolveObject()
306               Объявляет — UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(Obj);
307               Если (UserDefinedStruct == nullptr)
309                 Записывает в UserDefinedStruct значение Cast<UUserDefinedStruct>(AssetData.GetAsset())
311               Если (UserDefinedStruct)
313                 Записывает в CPPTypeObject значение UserDefinedStruct
314                 Записывает в InOutCPPType значение PostProcessCPPType(OriginalTypeName, CPPTypeObject)
315                 Возвращает CPPTypeObject
323       Если (CPPTypeObject == nullptr)
325         Перебор — for(const FAssetData& AssetData : AssetDataList)
327           Если (AssetData.FindTag(GuidTag))
329             Переходит к следующей итерации — continue;
333           Объявляет — UObject* Obj = AssetData.FastGetAsset(!IsAsyncLoading());
334           Если (Obj == nullptr)
336             Записывает в Obj значение AssetData.ToSoftObjectPath().ResolveObject()
338           Объявляет — UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(Obj);
339           Если (UserDefinedStruct == nullptr)
341             Записывает в UserDefinedStruct значение Cast<UUserDefinedStruct>(AssetData.GetAsset())
343           Если (UserDefinedStruct)
345             Объявляет — const FString GuidBasedName = GetUniqueStructTypeName(UserDefinedStruct);
346             Если (GuidBasedName == InOutCPPType)
348               Записывает в CPPTypeObject значение UserDefinedStruct
349               Записывает в InOutCPPType значение PostProcessCPPType(OriginalTypeName, CPPTypeObject)
350               Возвращает CPPTypeObject
356     Иначе
358       Записывает в AssetFilter.ClassPaths значение { UUserDefinedEnum::StaticClass()->GetClassPathName() }
359       Вызывает AssetRegistry.GetAssets(AssetFilter, AssetDataList)
361       Перебор — for(const FAssetData& AssetData : AssetDataList)
364         Объявляет — UObject* Obj = AssetData.FastGetAsset(!IsAsyncLoading());
365         Если (Obj == nullptr)
367           Записывает в Obj значение AssetData.ToSoftObjectPath().ResolveObject()
369         Объявляет — UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(Obj);
370         Если (UserDefinedEnum == nullptr)
372           Записывает в UserDefinedEnum значение Cast<UUserDefinedEnum>(AssetData.GetAsset())
374         Если (UserDefinedEnum)
376           Объявляет — const FString EnumCPPName = CPPTypeFromEnum(UserDefinedEnum);
377           Если (EnumCPPName == InOutCPPType)
379             Записывает в CPPTypeObject значение UserDefinedEnum
380             Записывает в InOutCPPType значение PostProcessCPPType(OriginalTypeName, CPPTypeObject)
381             Возвращает CPPTypeObject
389 Возвращает CPPTypeObject
```

<a id="sym-729509"></a>

## RigVMTypeUtils::ObjectFromCPPType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 392 · function

```
UObject * RigVMTypeUtils::ObjectFromCPPType(FString & InOutCPPType,bool bUseRedirector,const FRigVMUserDefinedTypeResolver * InTypeResolver)
```

AST · строки 392–455

```
394 Если (!RequiresCPPTypeObject(InOutCPPType))
396   Возвращает nullptr
400 Объявляет — FString BaseCPPType = InOutCPPType;
401 Цикл с условием — while (IsArrayType(BaseCPPType))
403   Записывает в BaseCPPType значение BaseTypeFromArrayType(BaseCPPType)
405 Объявляет — FString CPPType = BaseCPPType;
406 Объявляет — const bool bIsClass = CPPType.StartsWith(TSubclassOfPrefix);
408 Объявляет — static const FString PrefixObjectPtr = TObjectPtrPrefix;
409 Объявляет — static const FString PrefixSubclassOf = TSubclassOfPrefix;
410 Объявляет — static const FString PrefixScriptInterface = TScriptInterfacePrefix;
412 Если (CPPType.StartsWith(PrefixObjectPtr))
415   Записывает в CPPType значение CPPType.Mid(PrefixObjectPtr.Len() + 1, CPPType.Len() - (PrefixObjectPtr.Len() + 2))
417 Иначе
417   Если (CPPType.StartsWith(PrefixSubclassOf))
420     Записывает в CPPType значение CPPType.Mid(PrefixSubclassOf.Len() + 1, CPPType.Len() - (PrefixSubclassOf.Len() + 2))
422   Иначе
422     Если (CPPType.StartsWith(TScriptInterfacePrefix))
425       Записывает в CPPType значение CPPType.Mid(PrefixScriptInterface.Len() + 1, CPPType.Len() - (PrefixScriptInterface.Len() + 2))
428 Объявляет — UObject* CPPTypeObject = FindObjectGlobally(*CPPType, bUseRedirector);
429 Если (CPPTypeObject == nullptr)
433   Если (!CPPType.IsEmpty() && (CPPType[0] == TEXT('F') || CPPType[0] == TEXT('U') || CPPType[0] == TEXT('A')))
435     Записывает в CPPType значение CPPType.Mid(1)
437   Записывает в CPPTypeObject значение RigVMTypeUtils::FindObjectGlobally(*CPPType, bUseRedirector)
440 Если (CPPTypeObject == nullptr)
442   Записывает в CPPType значение BaseCPPType
443   Записывает в CPPTypeObject значение UserDefinedTypeFromCPPType(CPPType, InTypeResolver)
446 Если (CPPTypeObject == nullptr)
448   Вызывает InOutCPPType.Reset()
449   Возвращает nullptr
452 Записывает в CPPType значение CPPTypeFromObject(CPPTypeObject, bIsClass ? EClassArgType::AsClass : EClassArgType::AsObject)
453 Вызывает InOutCPPType.ReplaceInline(*BaseCPPType, *CPPType)
454 Возвращает CPPTypeObject
```

<a id="sym-729510"></a>

## RigVMTypeUtils::GetCPPTypeObjectFromProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 457 · function

```
UObject * RigVMTypeUtils::GetCPPTypeObjectFromProperty(const FProperty * InProperty)
```

AST · строки 457–494

```
459 Объявляет — UObject* CPPTypeObject = nullptr;
461 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
463   Записывает в InProperty значение ArrayProperty->Inner
466 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
468   Записывает в CPPTypeObject значение StructProperty->Struct
470 Иначе
470   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
472     Записывает в CPPTypeObject значение EnumProperty->GetEnum()
474   Иначе
474     Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
476       Записывает в CPPTypeObject значение ByteProperty->Enum
478     Иначе
478       Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty))
480         Если (RigVMCore::SupportsUObjects())
482           Записывает в CPPTypeObject значение ClassProperty->MetaClass
485       Иначе
485         Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
487           Если (RigVMCore::SupportsUObjects())
489             Записывает в CPPTypeObject значение ObjectProperty->PropertyClass
493 Возвращает CPPTypeObject
```

<a id="sym-729511"></a>

## RigVMTypeUtils::PostProcessCPPType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 496 · function

```
FString RigVMTypeUtils::PostProcessCPPType(const FString & InCPPType,UObject * InCPPTypeObject,const FRigVMUserDefinedTypeResolver * InResolvalInfo,bool bIsSerializing)
```

AST · строки 496–525

```
498 Объявляет — FString CPPType = InCPPType;
499 Вызывает CleanupCPPType(CPPType)
501 Если (InCPPTypeObject)
503   Объявляет — const bool bIsClass = CPPType.StartsWith(TSubclassOfPrefix);
504   Записывает в CPPType значение CPPTypeFromObject(InCPPTypeObject, bIsClass ? EClassArgType::AsClass : EClassArgType::AsObject)
505   Если (CPPType != InCPPType)
507     Объявляет — FString TemplateType = InCPPType;
508     Цикл с условием — while (RigVMTypeUtils::IsArrayType(TemplateType))
510       Записывает в CPPType значение RigVMTypeUtils::ArrayTypeFromBaseType(CPPType)
511       Записывает в TemplateType значение RigVMTypeUtils::BaseTypeFromArrayType(TemplateType)
515 Иначе
515   Если (RequiresCPPTypeObject(CPPType))
517     Если (!bIsSerializing)
520       Вызывает ObjectFromCPPType(CPPType, true, InResolvalInfo)
524 Возвращает CPPType
```

<a id="sym-729512"></a>

## RigVMTypeUtils::FixCPPTypeAndObject

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 527 · function

```
bool RigVMTypeUtils::FixCPPTypeAndObject(FString & InOutCPPType,TObjectPtr<UObject> & InOutCPPTypeObject,const FRigVMUserDefinedTypeResolver * InResolvalInfo)
```

AST · строки 527–551

```
529 Объявляет — const FString OldCPPType = InOutCPPType;
530 Объявляет — UObject* OldCPPTypeObject = InOutCPPTypeObject;
531 Записывает в InOutCPPType значение PostProcessCPPType(InOutCPPType, InOutCPPTypeObject, InResolvalInfo)
534 Объявляет — bool bFindObjectAgain = true;
537 Если (const UEnum* Enum = Cast<UEnum>(InOutCPPTypeObject))
539   Если (Enum->CppType.IsEmpty())
541     Записывает в bFindObjectAgain значение false
545 Если (bFindObjectAgain)
547   Записывает в InOutCPPTypeObject значение ObjectFromCPPType(InOutCPPType)
550 Возвращает !InOutCPPType.Equals(OldCPPType) || InOutCPPTypeObject != OldCPPTypeObject
```

<a id="sym-729513"></a>

## RigVMTypeUtils::FindObjectFromCPPTypeObjectPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 553 · function

```
UObject * RigVMTypeUtils::FindObjectFromCPPTypeObjectPath(const FString & InObjectPath)
```

AST · строки 553–595

```
555 Объявляет — UObject* Result = nullptr;
556 Если (InObjectPath.IsEmpty())
558   Возвращает Result
561 Если (InObjectPath == FName(NAME_None).ToString())
563   Возвращает Result
568 Объявляет — UPackage* Package = nullptr;
569 Объявляет — FString PackageName;
570 Объявляет — FString CPPTypeObjectName = InObjectPath;
571 Если (InObjectPath.Split(TEXT("."), &PackageName, &CPPTypeObjectName))
573   Записывает в Package значение FindPackage(nullptr, *PackageName)
576 Если (UObject* ObjectWithinPackage = FindObject<UObject>(Package, *CPPTypeObjectName))
578   Записывает в Result значение ObjectWithinPackage
581 Если (!Result)
583   Записывает в Result значение FindFirstObject<UObject>(*InObjectPath, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)
585 Если (!Result)
587   Объявляет — const FCoreRedirectObjectName OldObjectName(InObjectPath);
588   Объявляет — const FCoreRedirectObjectName NewObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Struct, OldObjectName);
589   Если (OldObjectName != NewObjectName)
591     Записывает в Result значение FindObjectFromCPPTypeObjectPath(NewObjectName.ToString())
594 Возвращает Result
```

<a id="sym-729514"></a>

## RigVMTypeUtils::AreCompatible

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 597 · function

```
bool RigVMTypeUtils::AreCompatible(const FProperty * InSourceProperty,const FProperty * InTargetProperty)
```

AST · строки 597–642

```
599 Объявляет — bool bCompatible = InSourceProperty->SameType(InTargetProperty);
600 Если (!bCompatible)
602   Если (const FFloatProperty* TargetFloatProperty = CastField<FFloatProperty>(InTargetProperty))
604     Записывает в bCompatible значение InSourceProperty->IsA<FDoubleProperty>()
606   Иначе
606     Если (const FDoubleProperty* TargetDoubleProperty = CastField<FDoubleProperty>(InTargetProperty))
608       Записывает в bCompatible значение InSourceProperty->IsA<FFloatProperty>()
610     Иначе
610       Если (const FByteProperty* TargetByteProperty = CastField<FByteProperty>(InTargetProperty))
612         Записывает в bCompatible значение InSourceProperty->IsA<FEnumProperty>()
614       Иначе
614         Если (const FEnumProperty* TargetEnumProperty = CastField<FEnumProperty>(InTargetProperty))
616           Записывает в bCompatible значение InSourceProperty->IsA<FByteProperty>()
618         Иначе
618           Если (const FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(InTargetProperty))
620             Если (const FArrayProperty* SourceArrayProperty = CastField<FArrayProperty>(InSourceProperty))
622               Если (TargetArrayProperty->Inner->IsA<FFloatProperty>())
624                 Записывает в bCompatible значение SourceArrayProperty->Inner->IsA<FDoubleProperty>()
626               Иначе
626                 Если (TargetArrayProperty->Inner->IsA<FDoubleProperty>())
628                   Записывает в bCompatible значение SourceArrayProperty->Inner->IsA<FFloatProperty>()
630                 Иначе
630                   Если (FByteProperty* TargetArrayInnerByteProperty = CastField<FByteProperty>(TargetArrayProperty->Inner))
632                     Записывает в bCompatible значение SourceArrayProperty->Inner->IsA<FEnumProperty>()
634                   Иначе
634                     Если (FEnumProperty* TargetArrayInnerEnumProperty = CastField<FEnumProperty>(TargetArrayProperty->Inner))
636                       Записывает в bCompatible значение SourceArrayProperty->Inner->IsA<FByteProperty>()
641 Возвращает bCompatible
```

<a id="sym-729515"></a>

## RigVMTypeUtils::GetPluginName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 644 · function

```
FString RigVMTypeUtils::GetPluginName(const UObject * InObject)
```

AST · строки 644–652

```
646 Если (!InObject)
648   Возвращает FString()
651 Возвращает FRigVMPluginsPrefixCache::Get()->GetPluginName(InObject)
```

<a id="sym-729516"></a>

## RigVMTypeUtils::GetPluginModulePrefixes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 654 · function

```
TArray<FString> RigVMTypeUtils::GetPluginModulePrefixes(const IPlugin & InPlugin)
```

AST · строки 654–671

```
656 Объявляет — const FPluginDescriptor Descriptor = InPlugin.GetDescriptor();
658 Объявляет — TArray<FString> ModulePrefixes;
659 Вызывает ModulePrefixes.Reserve(Descriptor.Modules.Num())
661 Перебор — for (const FModuleDescriptor& Module : Descriptor.Modules)
663   Объявляет — static constexpr TCHAR Format[] = TEXT("/Script/%s.");
664   Вызывает ModulePrefixes.Add(FString::Printf(Format, *Module.Name.ToString()))
667 Объявляет — static constexpr TCHAR PluginFormat[] = TEXT("/%s/");
668 Вызывает ModulePrefixes.AddUnique(FString::Printf(PluginFormat, *InPlugin.GetName()))
670 Возвращает ModulePrefixes
```

<a id="sym-729517"></a>

## RigVMTypeUtils::CPPTypeFromExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 673 · function

```
bool RigVMTypeUtils::CPPTypeFromExternalVariable(const FRigVMExternalVariable & InExternalVariable,FString & OutCPPType,UObject ** OutCPPTypeObject)
```

AST · строки 673–731

```
675 Объявляет — FString Prefix = "";
676 Объявляет — FString Suffix = "";
677 Если (InExternalVariable.IsArray())
679   Записывает в Prefix значение TEXT("TArray<")
680   Записывает в Suffix значение TEXT(">")
683 Записывает в *OutCPPTypeObject значение nullptr
684 Если (InExternalVariable.GetBaseCPPType() == BoolTypeName)
686   Записывает в OutCPPType значение Prefix + BoolType + Suffix
688 Иначе
688   Если (InExternalVariable.GetBaseCPPType() == Int32TypeName)
690     Записывает в OutCPPType значение Prefix + Int32Type + Suffix
692   Иначе
692     Если (InExternalVariable.GetBaseCPPType() == FloatTypeName)
694       Записывает в OutCPPType значение Prefix + FloatType + Suffix
696     Иначе
696       Если (InExternalVariable.GetBaseCPPType() == DoubleTypeName)
698         Записывает в OutCPPType значение Prefix + DoubleType + Suffix
700       Иначе
700         Если (InExternalVariable.GetBaseCPPType() == FNameTypeName)
702           Записывает в OutCPPType значение Prefix + FNameType + Suffix
704         Иначе
704           Если (InExternalVariable.GetBaseCPPType() == FStringTypeName)
706             Записывает в OutCPPType значение Prefix + FStringType + Suffix
708           Иначе
708             Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InExternalVariable.GetCPPTypeObject()))
710               Записывает в OutCPPType значение Prefix + *GetUniqueStructTypeName(Struct) + Suffix
711               Записывает в *OutCPPTypeObject значение const_cast<UScriptStruct*>(Struct)
713             Иначе
713               Если (const UEnum* Enum = Cast<UEnum>(InExternalVariable.GetCPPTypeObject()))
715                 Записывает в OutCPPType значение Prefix + Enum->GetFName().ToString() + Suffix
716                 Записывает в *OutCPPTypeObject значение const_cast<UEnum*>(Enum)
718               Иначе
718                 Если (const UClass* Class = Cast<UClass>(InExternalVariable.GetCPPTypeObject()))
720                   Обновляет Prefix операцией += с TEXT("TObjectPtr<U")
721                   Обновляет Suffix операцией += с TEXT(">")
722                   Записывает в OutCPPType значение Prefix + Class->GetFName().ToString() + Suffix
723                   Записывает в *OutCPPTypeObject значение const_cast<UClass*>(Class)
725                 Иначе
727                   Возвращает false
730 Возвращает true
```

<a id="sym-729518"></a>

## FRigVMPluginsPrefixCache::Get

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 733 · function

```
TSharedRef<FRigVMPluginsPrefixCache> FRigVMPluginsPrefixCache::Get()
```

AST · строки 733–747

```
735 Объявляет — static TSharedRef<FRigVMPluginsPrefixCache> sPluginsCache = MakeShared<FRigVMPluginsPrefixCache>();
736 Объявляет — static bool bDelegatesRegistered = false;
737 Если (!bDelegatesRegistered)
739   Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
741   Вызывает PluginManager.OnNewPluginMounted().AddSP(sPluginsCache, &FRigVMPluginsPrefixCache::OnPluginMounted)
742   Вызывает PluginManager.OnPluginUnmounted().AddSP(sPluginsCache, &FRigVMPluginsPrefixCache::OnPluginUnmounted)
744   Записывает в bDelegatesRegistered значение true
746 Возвращает sPluginsCache
```

<a id="sym-729519"></a>

## FRigVMPluginsPrefixCache::GetPluginName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 749 · function

```
FString FRigVMPluginsPrefixCache::GetPluginName(const UObject * InObject) const
```

AST · строки 749–789

```
751 Если (!bInitialized)
753   Вызывает const_cast<FRigVMPluginsPrefixCache*>(this)->Refresh()
756 Объявляет — const FString Path = FSoftObjectPath(InObject).ToString();
757 Если (Path.IsEmpty())
759   Возвращает FString()
762 Объявляет — FReadScopeLock ReadLock(CacheLock);
764 Объявляет — static const FString ScriptPrefix = TEXT("/Script/");
765 Если (Path.StartsWith(ScriptPrefix))
767   Объявляет — int32 PeriodPos = INDEX_NONE;
768   Если (Path.FindChar(TEXT('.'), PeriodPos))
770     Если (const FRigVMPluginReferences* References = CachedPluginPrefixes.Find(Path.Left(PeriodPos + 1)))
772       Возвращает *References->PluginName
776 Иначе
778   Объявляет — const int32 SecondSlashPos = Path.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromStart, 1);
779   Если (SecondSlashPos != INDEX_NONE)
781     Если (const FRigVMPluginReferences* References = CachedPluginPrefixes.Find(Path.Left(SecondSlashPos + 1)))
783       Возвращает *References->PluginName
788 Возвращает FString()
```

<a id="sym-729520"></a>

## FRigVMPluginsPrefixCache::Refresh

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 791 · function

```
void FRigVMPluginsPrefixCache::Refresh()
```

AST · строки 791–810

```
793 Объявляет — FWriteScopeLock WriteLock(CacheLock);
795 Вызывает CachedPluginPrefixes.Reset()
797 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetDiscoveredPlugins();
798 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
800   Объявляет — const TArray<FString> Prefixes = RigVMTypeUtils::GetPluginModulePrefixes(Plugin.Get());
801   Перебор — for (const FString& Prefix : Prefixes)
803     Объявляет — FRigVMPluginReferences& NewPrefix = CachedPluginPrefixes.FindOrAdd(Prefix);
804     Записывает в NewPrefix.PluginName значение Plugin->GetName()
805     Операция — NewPrefix.Count++
809 Записывает в bInitialized значение true
```

<a id="sym-729521"></a>

## FRigVMPluginsPrefixCache::FRigVMPluginsPrefixCache

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 812 · function

```
FRigVMPluginsPrefixCache::FRigVMPluginsPrefixCache()
```

AST · строки 812–816

```
813 Инициализирует — : bInitialized(false)
814 Пустое тело функции.
```

<a id="sym-729522"></a>

## FRigVMPluginsPrefixCache::~FRigVMPluginsPrefixCache

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 818 · function

```
FRigVMPluginsPrefixCache::~FRigVMPluginsPrefixCache()
```

AST · строки 818–823

```
820 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
821 Вызывает PluginManager.OnNewPluginMounted().RemoveAll(this)
822 Вызывает PluginManager.OnPluginUnmounted().RemoveAll(this)
```

<a id="sym-729523"></a>

## FRigVMPluginsPrefixCache::OnPluginMounted

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 825 · function

```
void FRigVMPluginsPrefixCache::OnPluginMounted(IPlugin & InPlugin)
```

AST · строки 825–835

```
827 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigVMPluginsPrefixCache::OnPluginLoaded")
828 Объявляет — const TArray<FString> Prefixes = RigVMTypeUtils::GetPluginModulePrefixes(InPlugin);
829 Перебор — for (const FString& Prefix : Prefixes)
831   Объявляет — FRigVMPluginReferences& NewPrefix = CachedPluginPrefixes.FindOrAdd(Prefix);
832   Записывает в NewPrefix.PluginName значение InPlugin.GetName()
833   Операция — NewPrefix.Count++
```

<a id="sym-729524"></a>

## FRigVMPluginsPrefixCache::OnPluginUnmounted

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMTypeUtils.cpp, строка 837 · function

```
void FRigVMPluginsPrefixCache::OnPluginUnmounted(IPlugin & InPlugin)
```

AST · строки 837–851

```
839 Объявляет — const TArray<FString> Prefixes = RigVMTypeUtils::GetPluginModulePrefixes(InPlugin);
840 Перебор — for (const FString& Prefix : Prefixes)
842   Если (FRigVMPluginReferences* Plugin = CachedPluginPrefixes.Find(Prefix))
844     Операция — Plugin->Count--
845     Если (Plugin->Count == 0)
847       Вызывает CachedPluginPrefixes.Remove(Prefix)
```

<a id="sym-729525"></a>

## URigVMBlueprintGeneratedClass::GetPersistentUberGraphFrame

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 24 · prototype

```
UE_API uint8 * URigVMBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727390)

Комментарий исходника

```
UClass interface
```

<a id="sym-729526"></a>

## URigVMBlueprintGeneratedClass::PostInitInstance

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 25 · prototype

```
UE_API void URigVMBlueprintGeneratedClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-0728.md#sym-727391)

<a id="sym-729527"></a>

## URigVMBlueprintGeneratedClass::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 28 · prototype

```
UE_API void URigVMBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727392)

Комментарий исходника

```
UObject interface
```

<a id="sym-729528"></a>

## URigVMBlueprintGeneratedClass::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 29 · prototype

```
UE_API void URigVMBlueprintGeneratedClass::PostLoad()
```

[Разбор связанной реализации](symbols-0728.md#sym-727393)

<a id="sym-729529"></a>

## URigVMBlueprintGeneratedClass::GetAssetRegistryTags

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 30 · prototype

```
UE_API void URigVMBlueprintGeneratedClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727394)

<a id="sym-729530"></a>

## URigVMBlueprintGeneratedClass::GetRigVMGraphFunctionStore

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 33 · function

```
const FRigVMGraphFunctionStore * URigVMBlueprintGeneratedClass::GetRigVMGraphFunctionStore() const
```

Применяет унарный оператор & к GraphFunctionStore и возвращает результат.

AST · строки 33–33

```
33 Возвращает &GraphFunctionStore
```

<a id="sym-729531"></a>

## URigVMBlueprintGeneratedClass::GetRigVMGraphFunctionStore

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 34 · function

```
FRigVMGraphFunctionStore * URigVMBlueprintGeneratedClass::GetRigVMGraphFunctionStore()
```

Применяет унарный оператор & к GraphFunctionStore и возвращает результат.

AST · строки 34–34

```
34 Возвращает &GraphFunctionStore
```

<a id="sym-729532"></a>

## URigVMBlueprintGeneratedClass::GetEditorOnlyData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 38 · function

```
UObject * URigVMBlueprintGeneratedClass::GetEditorOnlyData()
```

AST · строки 38–38

```
38 Возвращает ClassGeneratedBy
```

<a id="sym-729533"></a>

## URigVMBlueprintGeneratedClass::GetEditorOnlyData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 39 · function

```
const UObject * URigVMBlueprintGeneratedClass::GetEditorOnlyData() const
```

AST · строки 39–39

```
39 Возвращает ClassGeneratedBy
```

<a id="sym-729534"></a>

## URigVMBlueprintGeneratedClass::GetRigVMHostClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 41 · prototype

```
UE_API UClass * URigVMBlueprintGeneratedClass::GetRigVMHostClass() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727395)

<a id="sym-729535"></a>

## URigVMBlueprintGeneratedClass::GetVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 42 · function

```
URigVM * URigVMBlueprintGeneratedClass::GetVM()
```

AST · строки 42–42

```
42 Возвращает GetDefaultObject<URigVMHost>()->GetVM()
```

<a id="sym-729536"></a>

## URigVMBlueprintGeneratedClass::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 43 · function

```
TArray<FRigVMExternalVariable> URigVMBlueprintGeneratedClass::GetExternalVariables()
```

AST · строки 43–43

```
43 Возвращает GetDefaultObject<URigVMHost>()->GetExternalVariables()
```

<a id="sym-729537"></a>

## URigVMBlueprintGeneratedClass::GetVariablesStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 44 · function

```
const UStruct * URigVMBlueprintGeneratedClass::GetVariablesStruct()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 44–44

```
44 Возвращает this
```

<a id="sym-729538"></a>

## URigVMBlueprintGeneratedClass::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 45 · function

```
uint8 * URigVMBlueprintGeneratedClass::GetVariablesMemory()
```

AST · строки 45–45

```
45 Возвращает reinterpret_cast<uint8*>(GetDefaultObject())
```

<a id="sym-729539"></a>

## URigVMBlueprintGeneratedClass::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 46 · function

```
const uint8 * URigVMBlueprintGeneratedClass::GetVariablesMemory() const
```

AST · строки 46–46

```
46 Возвращает reinterpret_cast<const uint8*>(GetDefaultObject())
```

<a id="sym-729540"></a>

## URigVMBlueprintGeneratedClass::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 47 · function

```
FProperty * URigVMBlueprintGeneratedClass::FindGeneratedPropertyByName(const FName & InName)
```

Возвращает результат FindPropertyByName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FindPropertyByName(InName)
```

<a id="sym-729541"></a>

## URigVMBlueprintGeneratedClass::GetVMRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 48 · function

```
FRigVMRuntimeSettings & URigVMBlueprintGeneratedClass::GetVMRuntimeSettings()
```

Границы Ctags · строки 48–48

```
48 Возвращает GetDefaultObject<URigVMHost>()->VMRuntimeSettings
```

<a id="sym-729542"></a>

## URigVMBlueprintGeneratedClass::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 49 · function

```
FRigVMVariant & URigVMBlueprintGeneratedClass::GetAssetVariant()
```

Границы Ctags · строки 49–49

```
49 Возвращает AssetVariant
```

<a id="sym-729543"></a>

## URigVMBlueprintGeneratedClass::GetUserDefinedStructGuidToPathName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 50 · function

```
TMap<FString,FSoftObjectPath> & URigVMBlueprintGeneratedClass::GetUserDefinedStructGuidToPathName()
```

Границы Ctags · строки 50–50

```
50 Возвращает GetDefaultObject<URigVMHost>()->UserDefinedStructGuidToPathName
```

<a id="sym-729544"></a>

## URigVMBlueprintGeneratedClass::GetUserDefinedEnumToPathName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 51 · function

```
TMap<FString,FSoftObjectPath> & URigVMBlueprintGeneratedClass::GetUserDefinedEnumToPathName()
```

Границы Ctags · строки 51–51

```
51 Возвращает GetDefaultObject<URigVMHost>()->UserDefinedEnumToPathName
```

<a id="sym-729545"></a>

## URigVMBlueprintGeneratedClass::GetUserDefinedTypesInUse

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 52 · function

```
TSet<TObjectPtr<UObject>> & URigVMBlueprintGeneratedClass::GetUserDefinedTypesInUse()
```

Границы Ctags · строки 52–52

```
52 Возвращает GetDefaultObject<URigVMHost>()->UserDefinedTypesInUse
```

<a id="sym-729546"></a>

## URigVMBlueprintGeneratedClass::GetSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 53 · function

```
TArray<FName> & URigVMBlueprintGeneratedClass::GetSupportedEventNames()
```

Границы Ctags · строки 53–53

```
53 Возвращает SupportedEventNames
```

<a id="sym-729547"></a>

## URigVMBlueprintGeneratedClass::UpdateSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 54 · prototype

```
UE_API void URigVMBlueprintGeneratedClass::UpdateSupportedEventNames()
```

[Разбор связанной реализации](symbols-0728.md#sym-727396)

<a id="sym-729548"></a>

## URigVMBlueprintGeneratedClass::GetArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 55 · prototype

```
UE_API TArray<UObject * > URigVMBlueprintGeneratedClass::GetArchetypeInstances(bool bIncludeDerivedClass) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727397)

<a id="sym-729549"></a>

## URigVMBlueprintGeneratedClass::GetRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 56 · function

```
FRigVMExtendedExecuteContext * URigVMBlueprintGeneratedClass::GetRigVMExtendedExecuteContext()
```

AST · строки 56–56

```
56 Возвращает &GetDefaultObject<URigVMHost>()->GetRigVMExtendedExecuteContext()
```

<a id="sym-729550"></a>

## URigVMBlueprintGeneratedClass::RemoveInstance

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 57 · function

```
void URigVMBlueprintGeneratedClass::RemoveInstance(UObject * InInstance)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-729551"></a>

## URigVMBlueprintGeneratedClass::InstantiateObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 58 · function

```
URigVMHost * URigVMBlueprintGeneratedClass::InstantiateObject(UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 58–58

```
58 Возвращает NewObject<URigVMHost>(InOuter, this, InName, InFlags)
```

<a id="sym-729552"></a>

## URigVMBlueprintGeneratedClass::InitializeInstance

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 59 · function

```
bool URigVMBlueprintGeneratedClass::InitializeInstance(URigVMHost * InInstance)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-729553"></a>

## URigVMBlueprintGeneratedClass::InitializeVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 60 · prototype

```
UE_API bool URigVMBlueprintGeneratedClass::InitializeVariables(URigVMHost * InInstance)
```

[Разбор связанной реализации](symbols-0728.md#sym-727398)

<a id="sym-729554"></a>

## URigVMBlueprintGeneratedClass::IsObjectInstanceOfAsset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 61 · function

```
bool URigVMBlueprintGeneratedClass::IsObjectInstanceOfAsset(URigVMHost * InInstance)
```

Возвращает результат InInstance->IsA с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает InInstance->IsA(this)
```

<a id="sym-729555"></a>

## URigVMBlueprintGeneratedClass::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 62 · function

```
FRigVMDrawContainer & URigVMBlueprintGeneratedClass::GetDrawContainer()
```

Границы Ctags · строки 62–62

```
62 Возвращает GetDefaultObject<URigVMHost>()->DrawContainer
```

<a id="sym-729556"></a>

## URigVMBlueprintGeneratedClass::GetAssetUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 63 · function

```
const TArray<UAssetUserData * > * URigVMBlueprintGeneratedClass::GetAssetUserDataArray() const
```

AST · строки 63–63

```
63 Возвращает GetDefaultObject<URigVMHost>()->GetAssetUserDataArray()
```

<a id="sym-729557"></a>

## URigVMBlueprintGeneratedClass::GetDebugInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMBlueprintGeneratedClass.h, строка 65 · function

```
FRigVMDebugInfo & URigVMBlueprintGeneratedClass::GetDebugInfo()
```

Границы Ctags · строки 65–65

```
65 Возвращает GetDefaultObject<URigVMHost>()->GetDebugInfo()
```

<a id="sym-729558"></a>

## FRigVMParameter::FRigVMParameter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 73 · function

```
FRigVMParameter::FRigVMParameter()
```

AST · строки 73–81

```
74 Инициализирует — : Type(ERigVMParameterType::Invalid) , Name(NAME_None) , RegisterIndex(INDEX_NONE) , CPPType() , ScriptStruct(nullptr) , ScriptStructPath()
80 Пустое тело функции.
```

<a id="sym-729559"></a>

## FRigVMParameter::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 83 · prototype

```
void FRigVMParameter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727399)

<a id="sym-729560"></a>

## FRigVMParameter::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 84 · prototype

```
void FRigVMParameter::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727400)

<a id="sym-729561"></a>

## FRigVMParameter::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 85 · prototype

```
void FRigVMParameter::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727401)

<a id="sym-729562"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 87 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMParameter & P)
```

Границы Ctags · строки 87–91

```
89 Вызывает P.Serialize(Ar)
90 Возвращает Ar
```

<a id="sym-729563"></a>

## FRigVMParameter::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 94 · function

```
bool FRigVMParameter::IsValid() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ERigVMParameterType::Invalid.

AST · строки 94–94

```
94 Возвращает Type != ERigVMParameterType::Invalid
```

<a id="sym-729564"></a>

## FRigVMParameter::GetType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 97 · function

```
ERigVMParameterType FRigVMParameter::GetType() const
```

AST · строки 97–97

```
97 Возвращает Type
```

<a id="sym-729565"></a>

## FRigVMParameter::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 100 · function

```
const FName & FRigVMParameter::GetName() const
```

Границы Ctags · строки 100–100

```
100 Возвращает Name
```

<a id="sym-729566"></a>

## FRigVMParameter::GetRegisterIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 103 · function

```
int32 FRigVMParameter::GetRegisterIndex() const
```

AST · строки 103–103

```
103 Возвращает RegisterIndex
```

<a id="sym-729567"></a>

## FRigVMParameter::GetCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 106 · function

```
FString FRigVMParameter::GetCPPType() const
```

AST · строки 106–106

```
106 Возвращает CPPType
```

<a id="sym-729568"></a>

## FRigVMParameter::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 109 · prototype

```
UScriptStruct * FRigVMParameter::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727402)

Комментарий исходника

```
Returns the script struct used by this parameter (in case it is a struct)
```

<a id="sym-729569"></a>

## FRigVMParameter::FRigVMParameter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 113 · function

```
FRigVMParameter::FRigVMParameter(ERigVMParameterType InType,const FName & InName,int32 InRegisterIndex,const FString & InCPPType,UScriptStruct * InScriptStruct)
```

AST · строки 113–125

```
114 Инициализирует — : Type(InType) , Name(InName) , RegisterIndex(InRegisterIndex) , CPPType(InCPPType) , ScriptStruct(InScriptStruct) , ScriptStructPath(NAME_None)
121 Если (ScriptStruct)
123   Записывает в ScriptStructPath значение *ScriptStruct->GetPathName()
```

<a id="sym-729570"></a>

## URigVM::URigVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 160 · prototype

```
URigVM::URigVM()
```

[Разбор связанной реализации](symbols-0728.md#sym-727403)

<a id="sym-729571"></a>

## URigVM::~URigVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 161 · prototype

```
URigVM::~URigVM()
```

[Разбор связанной реализации](symbols-0728.md#sym-727404)

<a id="sym-729572"></a>

## URigVM::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 164 · prototype

```
void URigVM::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727405)

Комментарий исходника

```
UObject interface
```

<a id="sym-729573"></a>

## URigVM::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 165 · prototype

```
void URigVM::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727406)

<a id="sym-729574"></a>

## URigVM::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 166 · prototype

```
void URigVM::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727407)

<a id="sym-729575"></a>

## URigVM::CopyDataForSerialization

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 167 · prototype

```
void URigVM::CopyDataForSerialization(URigVM * InVM)
```

[Разбор связанной реализации](symbols-0728.md#sym-727408)

<a id="sym-729576"></a>

## URigVM::CopyExternalVariableDefs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 168 · prototype

```
void URigVM::CopyExternalVariableDefs(URigVM * InVM)
```

[Разбор связанной реализации](symbols-0728.md#sym-727409)

<a id="sym-729577"></a>

## URigVM::IsSerializingToDisk

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 170 · prototype

```
bool URigVM::IsSerializingToDisk(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727410)

<a id="sym-729578"></a>

## URigVM::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 172 · prototype

```
void URigVM::PostLoad()
```

[Разбор связанной реализации](symbols-0728.md#sym-727411)

<a id="sym-729579"></a>

## URigVM::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 175 · prototype

```
void URigVM::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0728.md#sym-727413)

<a id="sym-729580"></a>

## URigVM::IsContextValidForExecution

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 178 · prototype

```
bool URigVM::IsContextValidForExecution(FRigVMExtendedExecuteContext & Context) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727414)

<a id="sym-729581"></a>

## URigVM::IsNativized

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 181 · function

```
bool URigVM::IsNativized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-729582"></a>

## URigVM::SetVMHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 184 · prototype

```
void URigVM::SetVMHash(uint32 InVMHash)
```

[Разбор связанной реализации](symbols-0728.md#sym-727415)

Комментарий исходника

```
Stores the current VM hash
```

<a id="sym-729583"></a>

## URigVM::GetVMHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 187 · prototype

```
uint32 URigVM::GetVMHash() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727416)

Комментарий исходника

```
returns the cached VM hash
```

<a id="sym-729584"></a>

## URigVM::ComputeVMHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 190 · prototype

```
uint32 URigVM::ComputeVMHash() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727417)

Комментарий исходника

```
Generates a unique hash to compare VMs
```

<a id="sym-729585"></a>

## URigVM::ComputeVMHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 191 · prototype

```
uint32 URigVM::ComputeVMHash(const TArray<FRigVMExternalVariableDef> & InExternalVariables) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727418)

<a id="sym-729586"></a>

## URigVM::ComputeVMHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 192 · prototype

```
uint32 URigVM::ComputeVMHash(const TArray<FRigVMExternalVariable> & InExternalVariables) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727419)

<a id="sym-729587"></a>

## URigVM::GetNativizedClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 195 · prototype

```
UClass * URigVM::GetNativizedClass(uint32 InHash) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727420)

Комментарий исходника

```
returns the VM's matching nativized class if it exists
```

<a id="sym-729588"></a>

## URigVM::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 198 · prototype

```
void URigVM::Reset(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727425)

Комментарий исходника

```
resets the container and maintains all memory
```

<a id="sym-729589"></a>

## URigVM::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 201 · prototype

```
void URigVM::Empty(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727426)

Комментарий исходника

```
resets the container and removes all memory
```

<a id="sym-729590"></a>

## URigVM::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 204 · prototype

```
bool URigVM::Initialize(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727461)

Комментарий исходника

```
Prepares caches and memory for execution
```

<a id="sym-729591"></a>

## URigVM::InitializeInstance

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 207 · prototype

```
bool URigVM::InitializeInstance(FRigVMExtendedExecuteContext & Context,bool bCopyMemory=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727462)

Комментарий исходника

```
Initializes cached memory handles and optionally copies work memory from the CDO to the Context
```

<a id="sym-729592"></a>

## URigVM::ExecuteVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 211 · prototype

```
ERigVMExecuteResult URigVM::ExecuteVM(FRigVMExtendedExecuteContext & Context,const FName & InEntryName=NAME_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727463)

Комментарий исходника

```
Executes the VM.
You can optionally provide optional additional operands.
```

<a id="sym-729593"></a>

## URigVM::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 215 · function

```
bool URigVM::Execute(FRigVMExtendedExecuteContext & Context,const FName & InEntryName=NAME_None)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-729594"></a>

## URigVM::ExecuteBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 218 · prototype

```
ERigVMExecuteResult URigVM::ExecuteBranch(FRigVMExtendedExecuteContext & Context,const FRigVMBranchInfo & InBranchToRun)
```

[Разбор связанной реализации](symbols-0728.md#sym-727468)

Комментарий исходника

```
Executes a single branch on the VM. We assume that the memory is already set correctly at this point.
```

<a id="sym-729595"></a>

## URigVM::ExecuteInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 221 · prototype

```
ERigVMExecuteResult URigVM::ExecuteInstructions(FRigVMExtendedExecuteContext & Context,int32 InFirstInstruction,int32 InLastInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727466)

<a id="sym-729596"></a>

## URigVM::AddRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 228 · prototype

```
int32 URigVM::AddRigVMFunction(UScriptStruct * InRigVMStruct,const FName & InMethodName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727427)

Комментарий исходника

```
Add a function for execute instructions to this VM.
Execute instructions can then refer to the function by index.
```

<a id="sym-729597"></a>

## URigVM::AddRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 229 · prototype

```
int32 URigVM::AddRigVMFunction(const FString & InFunctionName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727428)

<a id="sym-729598"></a>

## URigVM::AddRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 230 · prototype

```
int32 URigVM::AddRigVMFunction(const FName & InFunctionFName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727429)

<a id="sym-729599"></a>

## URigVM::AddRigVMFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 233 · prototype

```
int32 URigVM::AddRigVMFunctionImpl(const FName & InFunctionFName,const FString & InFunctionName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727430)

<a id="sym-729600"></a>

## URigVM::GetRigVMFunctionName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 238 · prototype

```
FString URigVM::GetRigVMFunctionName(int32 InFunctionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727431)

Комментарий исходника

```
Returns the name of a function given its index
```

<a id="sym-729601"></a>

## URigVM::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 241 · prototype

```
FRigVMMemoryStorageStruct * URigVM::GetMemoryByType(FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727432)

Комментарий исходника

```
Returns a memory storage by type
```

<a id="sym-729602"></a>

## URigVM::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 242 · prototype

```
const FRigVMMemoryStorageStruct * URigVM::GetMemoryByType(const FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727433)

<a id="sym-729603"></a>

## URigVM::GetLiteralMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 245 · function

```
FRigVMMemoryStorageStruct * URigVM::GetLiteralMemory()
```

Применяет унарный оператор & к LiteralMemoryStorage и возвращает результат.

AST · строки 245–248

```
247 Возвращает &LiteralMemoryStorage
```

<a id="sym-729604"></a>

## URigVM::GetLiteralMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 249 · function

```
const FRigVMMemoryStorageStruct * URigVM::GetLiteralMemory() const
```

Применяет унарный оператор & к LiteralMemoryStorage и возвращает результат.

AST · строки 249–252

```
251 Возвращает &LiteralMemoryStorage
```

<a id="sym-729605"></a>

## URigVM::GetWorkMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 255 · function

```
FRigVMMemoryStorageStruct * URigVM::GetWorkMemory(FRigVMExtendedExecuteContext & Context)
```

Возвращает результат GetMemoryByType с аргументами Context, ERigVMMemoryType::Work. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает GetMemoryByType(Context, ERigVMMemoryType::Work)
```

<a id="sym-729606"></a>

## URigVM::GetWorkMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 259 · function

```
const FRigVMMemoryStorageStruct * URigVM::GetWorkMemory(const FRigVMExtendedExecuteContext & Context) const
```

Возвращает результат GetMemoryByType с аргументами Context, ERigVMMemoryType::Work. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает GetMemoryByType(Context, ERigVMMemoryType::Work)
```

<a id="sym-729607"></a>

## URigVM::GetDebugMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 265 · function

```
FRigVMMemoryStorageStruct * URigVM::GetDebugMemory(FRigVMExtendedExecuteContext & Context)
```

Возвращает результат GetMemoryByType с аргументами Context, ERigVMMemoryType::Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает GetMemoryByType(Context, ERigVMMemoryType::Debug)
```

<a id="sym-729608"></a>

## URigVM::GetDebugMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 269 · function

```
const FRigVMMemoryStorageStruct * URigVM::GetDebugMemory(const FRigVMExtendedExecuteContext & Context) const
```

Возвращает результат GetMemoryByType с аргументами Context, ERigVMMemoryType::Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает GetMemoryByType(Context, ERigVMMemoryType::Debug)
```

<a id="sym-729609"></a>

## URigVM::CreateDebugMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 275 · prototype

```
FRigVMMemoryStorageStruct * URigVM::CreateDebugMemory(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727434)

Комментарий исходника

```
creates the debug memory for a single instance of this VM
```

<a id="sym-729610"></a>

## URigVM::GetDefaultLiteralMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 278 · function

```
const FRigVMMemoryStorageStruct & URigVM::GetDefaultLiteralMemory() const
```

Границы Ctags · строки 278–281

```
280 Возвращает LiteralMemoryStorage
```

<a id="sym-729611"></a>

## URigVM::GetDefaultLiteralMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 282 · function

```
FRigVMMemoryStorageStruct & URigVM::GetDefaultLiteralMemory()
```

Границы Ctags · строки 282–285

```
284 Возвращает LiteralMemoryStorage
```

<a id="sym-729612"></a>

## URigVM::GetDefaultWorkMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 288 · function

```
const FRigVMMemoryStorageStruct & URigVM::GetDefaultWorkMemory() const
```

Границы Ctags · строки 288–291

```
290 Возвращает DefaultWorkMemoryStorage
```

<a id="sym-729613"></a>

## URigVM::GetDefaultWorkMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 292 · function

```
FRigVMMemoryStorageStruct & URigVM::GetDefaultWorkMemory()
```

Границы Ctags · строки 292–295

```
294 Возвращает DefaultWorkMemoryStorage
```

<a id="sym-729614"></a>

## URigVM::GenerateMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 298 · prototype

```
void URigVM::GenerateMemoryType(FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType,const TArray<FRigVMPropertyDescription> * InProperties)
```

[Разбор связанной реализации](symbols-0728.md#sym-727435)

Комментарий исходника

```
Generates the Default memory and copy it to the Context if required by the type of memory
```

<a id="sym-729615"></a>

## URigVM::GenerateDefaultMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 301 · prototype

```
void URigVM::GenerateDefaultMemoryType(ERigVMMemoryType InMemoryType,const TArray<FRigVMPropertyDescription> * InProperties)
```

[Разбор связанной реализации](symbols-0728.md#sym-727436)

Комментарий исходника

```
Used by the compiler and EngineTests to generate the default VM memory storages
```

<a id="sym-729616"></a>

## URigVM::GetDefaultMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 304 · prototype

```
const FRigVMMemoryStorageStruct * URigVM::GetDefaultMemoryByType(ERigVMMemoryType InMemoryType) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727438)

Комментарий исходника

```
Returns a default memory storage by type
```

<a id="sym-729617"></a>

## URigVM::GetDefaultMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 305 · prototype

```
FRigVMMemoryStorageStruct * URigVM::GetDefaultMemoryByType(ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727437)

<a id="sym-729618"></a>

## URigVM::ClearMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 310 · prototype

```
void URigVM::ClearMemory(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727440)

<a id="sym-729619"></a>

## URigVM::GetByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 346 · function

```
FRigVMByteCode & URigVM::GetByteCode()
```

Границы Ctags · строки 346–346

```
346 Возвращает const_cast<FRigVMByteCode&>(const_cast<const URigVM*>(this)->GetByteCode())
```

<a id="sym-729620"></a>

## URigVM::GetByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 347 · function

```
const FRigVMByteCode & URigVM::GetByteCode() const
```

Границы Ctags · строки 347–347

```
347 Возвращает *ByteCodePtr
```

<a id="sym-729621"></a>

## URigVM::GetInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 350 · prototype

```
const FRigVMInstructionArray & URigVM::GetInstructions()
```

[Разбор связанной реализации](symbols-0728.md#sym-727441)

Комментарий исходника

```
Returns the instructions of the VM
```

<a id="sym-729622"></a>

## URigVM::ContainsEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 353 · prototype

```
bool URigVM::ContainsEntry(const FName & InEntryName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727442)

Комментарий исходника

```
Returns true if this VM's bytecode contains a given entry
```

<a id="sym-729623"></a>

## URigVM::FindEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 356 · prototype

```
int32 URigVM::FindEntry(const FName & InEntryName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727443)

Комментарий исходника

```
Returns the index of an entry
```

<a id="sym-729624"></a>

## URigVM::GetEntryNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 359 · prototype

```
const TArray<FName> & URigVM::GetEntryNames() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727444)

Комментарий исходника

```
Returns a list of all valid entry names for this VM's bytecode
```

<a id="sym-729625"></a>

## URigVM::CanExecuteEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 362 · prototype

```
bool URigVM::CanExecuteEntry(const FRigVMExtendedExecuteContext & Context,const FName & InEntryName,bool bLogErrorForMissingEntry=true) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727445)

Комментарий исходника

```
returns false if an entry can not be executed
```

<a id="sym-729626"></a>

## URigVM::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 365 · function

```
TMap<int32,TArray<FRigVMTraitScope>> URigVM::GetTraits(FRigVMExtendedExecuteContext & InContext,const UScriptStruct * InScriptStruct=nullptr)
```

AST · строки 365–368

```
367 Возвращает GetByteCode().GetTraits(*GetLiteralMemory(), InContext.WorkMemoryStorage, InScriptStruct)
```

<a id="sym-729627"></a>

## URigVM::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 372 · function

```
TMap<int32,TArray<FRigVMTraitScope>> URigVM::GetTraits(FRigVMExtendedExecuteContext & InContext)
```

AST · строки 372–375

```
374 Возвращает GetByteCode().GetTraits<T>(*GetLiteralMemory(), InContext.WorkMemoryStorage)
```

<a id="sym-729628"></a>

## URigVM::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 378 · function

```
TMap<int32,TArray<FRigVMTraitScope>> URigVM::GetTraits(FRigVMExtendedExecuteContext & InContext,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles,const UScriptStruct * InScriptStruct=nullptr)
```

AST · строки 378–381

```
380 Возвращает GetByteCode().GetTraits(*GetLiteralMemory(), InContext.WorkMemoryStorage, OutAdditionalMemoryHandles, InScriptStruct)
```

<a id="sym-729629"></a>

## URigVM::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 385 · function

```
TMap<int32,TArray<FRigVMTraitScope>> URigVM::GetTraits(FRigVMExtendedExecuteContext & InContext,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles)
```

AST · строки 385–388

```
387 Возвращает GetByteCode().GetTraits<T>(*GetLiteralMemory(), InContext.WorkMemoryStorage, OutAdditionalMemoryHandles)
```

<a id="sym-729630"></a>

## URigVM::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 391 · function

```
TArray<FRigVMTraitScope> URigVM::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMExtendedExecuteContext & InContext,const UScriptStruct * InScriptStruct=nullptr)
```

AST · строки 391–394

```
393 Возвращает GetByteCode().GetTraitsForInstruction(InInstruction, *GetLiteralMemory(), InContext.WorkMemoryStorage, InScriptStruct)
```

<a id="sym-729631"></a>

## URigVM::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 398 · function

```
TArray<FRigVMTraitScope> URigVM::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMExtendedExecuteContext & InContext)
```

AST · строки 398–401

```
400 Возвращает GetByteCode().GetTraitsForInstruction<T>(InInstruction, *GetLiteralMemory(), InContext.WorkMemoryStorage)
```

<a id="sym-729632"></a>

## URigVM::WasInstructionVisitedDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 406 · function

```
bool URigVM::WasInstructionVisitedDuringLastRun(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 406–409

```
408 Возвращает GetInstructionVisitedCount(Context, InIndex) > 0
```

<a id="sym-729633"></a>

## URigVM::GetInstructionVisitedCount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 412 · function

```
int32 URigVM::GetInstructionVisitedCount(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 412–419

```
414 Если (const FRigVMInstructionVisitInfo* InstructionVisitInfo = Context.GetRigVMInstructionVisitInfo())
416   Возвращает InstructionVisitInfo->GetInstructionVisitedCountDuringLastRun(InIndex)
418 Возвращает 0
```

<a id="sym-729634"></a>

## URigVM::GetCallableVisitedCount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 422 · function

```
int32 URigVM::GetCallableVisitedCount(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 422–429

```
424 Если (const FRigVMInstructionVisitInfo* InstructionVisitInfo = Context.GetRigVMInstructionVisitInfo())
426   Возвращает InstructionVisitInfo->GetCallableVisitedCountDuringLastRun(InIndex)
428 Возвращает 0
```

<a id="sym-729635"></a>

## URigVM::GetInstructionCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 434 · function

```
uint64 URigVM::GetInstructionCycles(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 434–441

```
436 Если (const FRigVMProfilingInfo* RigVMProfilingInfo = Context.GetRigVMProfilingInfo())
438   Возвращает RigVMProfilingInfo->GetInstructionCyclesDuringLastRun(InIndex)
440 Возвращает UINT64_MAX
```

<a id="sym-729636"></a>

## URigVM::GetCallableCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 446 · function

```
uint64 URigVM::GetCallableCycles(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 446–453

```
448 Если (const FRigVMProfilingInfo* RigVMProfilingInfo = Context.GetRigVMProfilingInfo())
450   Возвращает RigVMProfilingInfo->GetCallableCyclesDuringLastRun(InIndex)
452 Возвращает UINT64_MAX
```

<a id="sym-729637"></a>

## URigVM::GetInstructionMicroSeconds

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 458 · function

```
double URigVM::GetInstructionMicroSeconds(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 458–466

```
460 Объявляет — const uint64 Cycles = GetInstructionCycles(Context, InIndex);
461 Если (Cycles == UINT64_MAX)
463   Возвращает -1.0
465 Возвращает double(Cycles) * FPlatformTime::GetSecondsPerCycle() * 1000.0 * 1000.0
```

<a id="sym-729638"></a>

## URigVM::GetCallableMicroSeconds

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 471 · function

```
double URigVM::GetCallableMicroSeconds(const FRigVMExtendedExecuteContext & Context,int32 InIndex) const
```

AST · строки 471–479

```
473 Объявляет — const uint64 Cycles = GetCallableCycles(Context, InIndex);
474 Если (Cycles == UINT64_MAX)
476   Возвращает -1.0
478 Возвращает double(Cycles) * FPlatformTime::GetSecondsPerCycle() * 1000.0 * 1000.0
```

<a id="sym-729639"></a>

## URigVM::GetInstructionVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 482 · function

```
const TArray<int32> URigVM::GetInstructionVisitOrder(const FRigVMExtendedExecuteContext & Context) const
```

AST · строки 482–490

```
484 Если (const FRigVMInstructionVisitInfo* InstructionVisitInfo = Context.GetRigVMInstructionVisitInfo())
486   Возвращает InstructionVisitInfo->GetInstructionVisitOrder()
489 Возвращает TArray<int32>()
```

<a id="sym-729640"></a>

## URigVM::ResumeExecution

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 493 · prototype

```
bool URigVM::ResumeExecution(FRigVMExtendedExecuteContext & Context,const FName & InEntryName=NAME_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727446)

<a id="sym-729641"></a>

## URigVM::GetParameters

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 498 · prototype

```
const TArray<FRigVMParameter> & URigVM::GetParameters() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727447)

Комментарий исходника

```
Returns the parameters of the VM
```

<a id="sym-729642"></a>

## URigVM::GetParameterByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 501 · prototype

```
FRigVMParameter URigVM::GetParameterByName(const FName & InParameterName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727448)

Комментарий исходника

```
Returns a parameter given it's name
```

<a id="sym-729643"></a>

## URigVM::AddParameter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 503 · function

```
FRigVMParameter URigVM::AddParameter(FRigVMExtendedExecuteContext & Context,ERigVMParameterType InType,const FName & InParameterName,const FName & InWorkMemoryPropertyName)
```

AST · строки 503–528

```
505 Вызывает check(GetWorkMemory(Context))
507 Если (ParametersNameMap.Contains(InParameterName))
509   Возвращает FRigVMParameter()
512 Объявляет — const FProperty* Property = GetWorkMemory(Context)->FindPropertyByName(InWorkMemoryPropertyName);
513 Если (Property == nullptr)
515   Возвращает FRigVMParameter()
517 Объявляет — const int32 PropertyIndex = GetWorkMemory(Context)->GetPropertyIndex(Property);
519 Объявляет — UScriptStruct* Struct = nullptr;
520 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
522   Записывает в Struct значение StructProperty->Struct
525 Объявляет — FRigVMParameter Parameter(InType, InParameterName, PropertyIndex, Property->GetCPPType(), Struct);
526 Вызывает ParametersNameMap.Add(Parameter.Name, Parameters.Add(Parameter))
527 Возвращает Parameter
```

<a id="sym-729644"></a>

## URigVM::GetParameterArraySize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 531 · function

```
int32 URigVM::GetParameterArraySize(FRigVMExtendedExecuteContext & Context,const FRigVMParameter & InParameter)
```

AST · строки 531–545

```
533 Объявляет — const int32 PropertyIndex = InParameter.GetRegisterIndex();
534 Если (PropertyIndex != INDEX_NONE)
536   Объявляет — const FProperty* Property = GetWorkMemory(Context)->GetProperties()[PropertyIndex];
537   Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
538   Если (ArrayProperty)
540     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, GetWorkMemory(Context)->GetData<uint8>(PropertyIndex));
541     Возвращает ArrayHelper.Num()
544 Возвращает 1
```

<a id="sym-729645"></a>

## URigVM::GetParameterArraySize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 548 · function

```
int32 URigVM::GetParameterArraySize(FRigVMExtendedExecuteContext & Context,int32 InParameterIndex)
```

Возвращает результат GetParameterArraySize с аргументами Context, Parameters[InParameterIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает GetParameterArraySize(Context, Parameters[InParameterIndex])
```

<a id="sym-729646"></a>

## URigVM::GetParameterArraySize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 554 · function

```
int32 URigVM::GetParameterArraySize(FRigVMExtendedExecuteContext & Context,const FName & InParameterName)
```

AST · строки 554–558

```
556 Объявляет — const int32 ParameterIndex = ParametersNameMap.FindChecked(InParameterName);
557 Возвращает GetParameterArraySize(Context, ParameterIndex)
```

<a id="sym-729647"></a>

## URigVM::GetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 565 · function

```
T URigVM::GetParameterValue(FRigVMExtendedExecuteContext & Context,const FRigVMParameter & InParameter,int32 InArrayIndex=0,T DefaultValue=T{})
```

AST · строки 565–583

```
567 Если (InParameter.GetRegisterIndex() != INDEX_NONE)
569   Если (GetWorkMemory(Context)->IsArray(InParameter.GetRegisterIndex()))
571     Объявляет — TArray<T>& Storage = *GetWorkMemory(Context)->GetData<TArray<T>>(InParameter.GetRegisterIndex());
572     Если (Storage.IsValidIndex(InArrayIndex))
574       Возвращает Storage[InArrayIndex]
577   Иначе
579     Возвращает *GetWorkMemory(Context)->GetData<T>(InParameter.GetRegisterIndex())
582 Возвращает DefaultValue
```

<a id="sym-729648"></a>

## URigVM::GetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 590 · function

```
T URigVM::GetParameterValue(FRigVMExtendedExecuteContext & Context,int32 InParameterIndex,int32 InArrayIndex=0,T DefaultValue=T{})
```

AST · строки 590–593

```
592 Возвращает GetParameterValue<T>(Context, Parameters[InParameterIndex], InArrayIndex, DefaultValue)
```

<a id="sym-729649"></a>

## URigVM::GetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 600 · function

```
T URigVM::GetParameterValue(FRigVMExtendedExecuteContext & Context,const FName & InParameterName,int32 InArrayIndex=0,T DefaultValue=T{})
```

AST · строки 600–604

```
602 Объявляет — int32 ParameterIndex = ParametersNameMap.FindChecked(InParameterName);
603 Возвращает GetParameterValue<T>(Context, ParameterIndex, InArrayIndex, DefaultValue)
```

<a id="sym-729650"></a>

## URigVM::SetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 611 · function

```
void URigVM::SetParameterValue(FRigVMExtendedExecuteContext & Context,const FRigVMParameter & InParameter,const T & InNewValue,int32 InArrayIndex=0)
```

AST · строки 611–629

```
613 Если (InParameter.GetRegisterIndex() != INDEX_NONE)
615   Если (GetWorkMemory(Context)->IsArray(InParameter.GetRegisterIndex()))
617     Объявляет — TArray<T>& Storage = *GetWorkMemory(Context)->GetData<TArray<T>>(InParameter.GetRegisterIndex());
618     Если (Storage.IsValidIndex(InArrayIndex))
620       Записывает в Storage[InArrayIndex] значение InNewValue
623   Иначе
625     Объявляет — T& Storage = *GetWorkMemory(Context)->GetData<T>(InParameter.GetRegisterIndex());
626     Записывает в Storage значение InNewValue
```

<a id="sym-729651"></a>

## URigVM::SetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 636 · function

```
void URigVM::SetParameterValue(FRigVMExtendedExecuteContext & Context,int32 ParameterIndex,const T & InNewValue,int32 InArrayIndex=0)
```

AST · строки 636–639

```
638 Возвращает SetParameterValue<T>(Context, Parameters[ParameterIndex], InNewValue, InArrayIndex)
```

<a id="sym-729652"></a>

## URigVM::SetParameterValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 646 · function

```
void URigVM::SetParameterValue(FRigVMExtendedExecuteContext & Context,const FName & InParameterName,const T & InNewValue,int32 InArrayIndex=0)
```

AST · строки 646–650

```
648 Объявляет — int32 ParameterIndex = ParametersNameMap.FindChecked(InParameterName);
649 Возвращает SetParameterValue<T>(Context, ParameterIndex, InNewValue, InArrayIndex)
```

<a id="sym-729653"></a>

## URigVM::GetParameterValueBool

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 653 · function

```
bool URigVM::GetParameterValueBool(const FName & InParameterName,int32 InArrayIndex=0)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 653–653

```
653 Возвращает false
```

<a id="sym-729654"></a>

## URigVM::GetParameterValueFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 656 · function

```
float URigVM::GetParameterValueFloat(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 656–656

```
656 Возвращает 0.f
```

<a id="sym-729655"></a>

## URigVM::GetParameterValueDouble

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 659 · function

```
double URigVM::GetParameterValueDouble(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 659–659

```
659 Возвращает 0.0
```

<a id="sym-729656"></a>

## URigVM::GetParameterValueInt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 662 · function

```
int32 URigVM::GetParameterValueInt(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 662–662

```
662 Возвращает 0
```

<a id="sym-729657"></a>

## URigVM::GetParameterValueName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 665 · function

```
FName URigVM::GetParameterValueName(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 665–665

```
665 Возвращает NAME_None
```

<a id="sym-729658"></a>

## URigVM::GetParameterValueString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 668 · function

```
FString URigVM::GetParameterValueString(const FName & InParameterName,int32 InArrayIndex=0)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–668

```
668 Возвращает FString()
```

<a id="sym-729659"></a>

## URigVM::GetParameterValueVector2D

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 671 · function

```
FVector2D URigVM::GetParameterValueVector2D(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 671–671

```
671 Возвращает FVector2D::ZeroVector
```

<a id="sym-729660"></a>

## URigVM::GetParameterValueVector

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 674 · function

```
FVector URigVM::GetParameterValueVector(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 674–674

```
674 Возвращает FVector::ZeroVector
```

<a id="sym-729661"></a>

## URigVM::GetParameterValueQuat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 677 · function

```
FQuat URigVM::GetParameterValueQuat(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 677–677

```
677 Возвращает FQuat::Identity
```

<a id="sym-729662"></a>

## URigVM::GetParameterValueTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 680 · function

```
FTransform URigVM::GetParameterValueTransform(const FName & InParameterName,int32 InArrayIndex=0)
```

AST · строки 680–680

```
680 Возвращает FTransform::Identity
```

<a id="sym-729663"></a>

## URigVM::SetParameterValueBool

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 683 · function

```
void URigVM::SetParameterValueBool(const FName & InParameterName,bool InValue,int32 InArrayIndex=0)
```

AST · строки 683–683

```
683 Пустое тело функции.
```

<a id="sym-729664"></a>

## URigVM::SetParameterValueFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 686 · function

```
void URigVM::SetParameterValueFloat(const FName & InParameterName,float InValue,int32 InArrayIndex=0)
```

AST · строки 686–686

```
686 Пустое тело функции.
```

<a id="sym-729665"></a>

## URigVM::SetParameterValueDouble

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 689 · function

```
void URigVM::SetParameterValueDouble(const FName & InParameterName,double InValue,int32 InArrayIndex=0)
```

AST · строки 689–689

```
689 Пустое тело функции.
```

<a id="sym-729666"></a>

## URigVM::SetParameterValueInt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 692 · function

```
void URigVM::SetParameterValueInt(const FName & InParameterName,int32 InValue,int32 InArrayIndex=0)
```

AST · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-729667"></a>

## URigVM::SetParameterValueName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 695 · function

```
void URigVM::SetParameterValueName(const FName & InParameterName,const FName & InValue,int32 InArrayIndex=0)
```

AST · строки 695–695

```
695 Пустое тело функции.
```

<a id="sym-729668"></a>

## URigVM::SetParameterValueString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 698 · function

```
void URigVM::SetParameterValueString(const FName & InParameterName,const FString & InValue,int32 InArrayIndex=0)
```

AST · строки 698–698

```
698 Пустое тело функции.
```

<a id="sym-729669"></a>

## URigVM::SetParameterValueVector2D

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 701 · function

```
void URigVM::SetParameterValueVector2D(const FName & InParameterName,const FVector2D & InValue,int32 InArrayIndex=0)
```

AST · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-729670"></a>

## URigVM::SetParameterValueVector

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 704 · function

```
void URigVM::SetParameterValueVector(const FName & InParameterName,const FVector & InValue,int32 InArrayIndex=0)
```

AST · строки 704–704

```
704 Пустое тело функции.
```

<a id="sym-729671"></a>

## URigVM::SetParameterValueQuat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 707 · function

```
void URigVM::SetParameterValueQuat(const FName & InParameterName,const FQuat & InValue,int32 InArrayIndex=0)
```

AST · строки 707–707

```
707 Пустое тело функции.
```

<a id="sym-729672"></a>

## URigVM::SetParameterValueTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 710 · function

```
void URigVM::SetParameterValueTransform(const FName & InParameterName,const FTransform & InValue,int32 InArrayIndex=0)
```

AST · строки 710–710

```
710 Пустое тело функции.
```

<a id="sym-729673"></a>

## URigVM::ClearExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 713 · prototype

```
void URigVM::ClearExternalVariables(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727469)

Комментарий исходника

```
Clears the external variables of the VM
```

<a id="sym-729674"></a>

## URigVM::GetExternalVariableDefs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 716 · function

```
const TArray<FRigVMExternalVariableDef> & URigVM::GetExternalVariableDefs() const
```

Границы Ctags · строки 716–719

```
718 Возвращает ExternalVariables
```

<a id="sym-729675"></a>

## URigVM::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 722 · function

```
const TArray<FRigVMExternalVariable> URigVM::GetExternalVariables(const FRigVMExtendedExecuteContext & Context) const
```

AST · строки 722–736

```
724 Объявляет — TArray<FRigVMExternalVariable> ExternalVariablesWithInstanceData;
726 Объявляет — const int32 Num = ExternalVariables.Num();
727 Цикл — for (int i=0; i<Num; ++i)
729   Объявляет — const FRigVMExternalVariableDef& ExternalVariable = ExternalVariables[i];
730   Объявляет — const FRigVMExternalVariableRuntimeData& ExternalVariableData = Context.ExternalVariableRuntimeData[i];
732   Вызывает ExternalVariablesWithInstanceData.Add(FRigVMExternalVariable(ExternalVariable, ExternalVariableData.Memory))
735 Возвращает ExternalVariablesWithInstanceData
```

<a id="sym-729676"></a>

## URigVM::GetExternalVariableDefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 739 · prototype

```
FRigVMExternalVariableDef URigVM::GetExternalVariableDefByName(const FName & InExternalVariableName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727470)

Комментарий исходника

```
Returns an external variable Def given it's name
```

<a id="sym-729677"></a>

## URigVM::GetExternalVariableByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 742 · prototype

```
FRigVMExternalVariable URigVM::GetExternalVariableByName(const FRigVMExtendedExecuteContext & Context,const FName & InExternalVariableName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727471)

Комментарий исходника

```
Returns an external variable given it's name
```

<a id="sym-729678"></a>

## URigVM::SetExternalVariableDefs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 745 · prototype

```
void URigVM::SetExternalVariableDefs(const TArray<FRigVMExternalVariable> & InExternalVariables)
```

[Разбор связанной реализации](symbols-0728.md#sym-727472)

Комментарий исходника

```
Sets the external variables without the instance data
```

<a id="sym-729679"></a>

## URigVM::SetExternalVariablesInstanceData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 748 · function

```
void URigVM::SetExternalVariablesInstanceData(FRigVMExtendedExecuteContext & Context,const TArray<FRigVMExternalVariable> & InExternalVariables,bool bAllowNullMemory=false)
```

AST · строки 748–767

```
750 Объявляет — const int32 NumExternalVariables = InExternalVariables.Num();
751 Вызывает check(ExternalVariables.Num() == NumExternalVariables)
753 Вызывает Context.ExternalVariableRuntimeData.Reset(NumExternalVariables)
755 Цикл — for (int32 i = 0; i < NumExternalVariables; i++)
757   Объявляет — const FRigVMExternalVariable& InExternalVariable = InExternalVariables[i];
758   Объявляет — FRigVMExternalVariableDef& ExternalVariableDef = ExternalVariables[i];
761   Вызывает check(ExternalVariableDef.GetName() == InExternalVariable.GetName())
762   Вызывает check(ExternalVariableDef.GetProperty() == InExternalVariable.GetProperty())
763   Вызывает check(bAllowNullMemory || InExternalVariable.GetMemory() != nullptr)
765   Вызывает Context.ExternalVariableRuntimeData.Add(FRigVMExternalVariableRuntimeData(const_cast<uint8*>(InExternalVariable.GetMemory())))
```

<a id="sym-729680"></a>

## URigVM::AddExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 770 · function

```
FRigVMOperand URigVM::AddExternalVariable(FRigVMExtendedExecuteContext & Context,const FRigVMExternalVariable & InExternalVariable,bool bAllowNullMemory=false)
```

AST · строки 770–778

```
772 Вызывает check(bAllowNullMemory || InExternalVariable.GetMemory() != nullptr)
774 Объявляет — const int32 VariableIndex = ExternalVariables.Add(InExternalVariable);
775 Вызывает Context.ExternalVariableRuntimeData.Add(FRigVMExternalVariableRuntimeData(const_cast<uint8*>(InExternalVariable.GetMemory())))
777 Возвращает FRigVMOperand(ERigVMMemoryType::External, VariableIndex)
```

<a id="sym-729681"></a>

## URigVM::SetPropertyValueFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 780 · prototype

```
void URigVM::SetPropertyValueFromString(FRigVMExtendedExecuteContext & Context,const FRigVMOperand & InOperand,const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0728.md#sym-727473)

<a id="sym-729682"></a>

## URigVM::GetStatistics

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 784 · function

```
FRigVMStatistics URigVM::GetStatistics() const
```

AST · строки 784–809

```
786 Объявляет — FRigVMStatistics Statistics;
787 Если (GetLiteralMemory())
796 Записывает в Statistics.ByteCode значение ByteCodePtr->GetStatistics()
797 Записывает в Statistics.BytesForCaching значение static_cast<int32>(FirstHandleForInstruction.GetAllocatedSize())
798 Записывает в Statistics.BytesForCDO значение Statistics.LiteralMemory.TotalBytes + Statistics.WorkMemory.TotalBytes + Statistics.ByteCode.DataBytes + Statistics.BytesForCaching
804 Записывает в Statistics.BytesPerInstance значение Statistics.WorkMemory.DataBytes + Statistics.BytesForCaching
808 Возвращает Statistics
```

<a id="sym-729683"></a>

## URigVM::GetLocalizedRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 812 · prototype

```
FRigVMRegistry_NoLock * URigVM::GetLocalizedRegistry() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727474)

Комментарий исходника

```
Returns the localized registry this VM uses or nullptr
```

<a id="sym-729684"></a>

## URigVM::CreateLocalizedRegistryIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 815 · prototype

```
bool URigVM::CreateLocalizedRegistryIfRequired(bool bForce=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727475)

Комментарий исходника

```
Creates a localized registry for this VM
```

<a id="sym-729685"></a>

## URigVM::CreateLocalizedRegistryIfRequired_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 816 · prototype

```
bool URigVM::CreateLocalizedRegistryIfRequired_NoLock(bool bForce=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727476)

<a id="sym-729686"></a>

## URigVM::GetLocalizedRegistryAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 822 · prototype

```
FString URigVM::GetLocalizedRegistryAsString() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727479)

<a id="sym-729687"></a>

## URigVM::SetLocalizedRegistryFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 823 · prototype

```
void URigVM::SetLocalizedRegistryFromString(const FString & InData)
```

[Разбор связанной реализации](symbols-0728.md#sym-727480)

<a id="sym-729688"></a>

## URigVM::DumpByteCodeAsTextArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 829 · prototype

```
TArray<FString> URigVM::DumpByteCodeAsTextArray(FRigVMExtendedExecuteContext & Context,const TArray<int32> & InInstructionOrder=TArray<int32> (),bool bIncludeLineNumbers=true,TFunction<FString (const FString & RegisterName,const FString & RegisterOffsetName)> OperandFormatFunction=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727481)

Комментарий исходника

```
returns the instructions as text, OperandFormatFunction is an optional argument that allows you to override how operands are displayed, for example, see SRigVMExecutionStackView::PopulateStackView
```

<a id="sym-729689"></a>

## URigVM::DumpByteCodeAsText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 831 · prototype

```
FString URigVM::DumpByteCodeAsText(FRigVMExtendedExecuteContext & Context,const TArray<int32> & InInstructionOrder=TArray<int32> (),bool bIncludeLineNumbers=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727482)

<a id="sym-729690"></a>

## URigVM::GetOperandLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 836 · prototype

```
FString URigVM::GetOperandLabel(FRigVMExtendedExecuteContext & Context,const FRigVMOperand & InOperand,TFunction<FString (const FString & RegisterName,const FString & RegisterOffsetName)> FormatFunction=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727483)

Комментарий исходника

```
FormatFunction is an optional argument that allows you to override how operands are displayed, for example, see SRigVMExecutionStackView::PopulateStackView
```

<a id="sym-729691"></a>

## URigVM::ResolveFunctionsIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 840 · prototype

```
bool URigVM::ResolveFunctionsIfRequired()
```

[Разбор связанной реализации](symbols-0728.md#sym-727449)

<a id="sym-729692"></a>

## URigVM::RefreshInstructionsIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 841 · prototype

```
void URigVM::RefreshInstructionsIfRequired()
```

[Разбор связанной реализации](symbols-0728.md#sym-727451)

<a id="sym-729693"></a>

## URigVM::InvalidateCachedMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 844 · prototype

```
void URigVM::InvalidateCachedMemory(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727453)

<a id="sym-729694"></a>

## URigVM::InstructionOpEval

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 847 · prototype

```
void URigVM::InstructionOpEval(FRigVMExtendedExecuteContext & Context,FRigVMRegistryHandle & RegistryHandle,int32 InstructionIndex,int32 InHandleBaseIndex,const TFunctionRef<void (FRigVMExtendedExecuteContext &,FRigVMRegistryHandle &,int32,int32,const FRigVMBranchInfoKey &,const FRigVMOperand &)> & InOpFunc)
```

[Разбор связанной реализации](symbols-0728.md#sym-727454)

<a id="sym-729695"></a>

## URigVM::PrepareMemoryForExecution

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 860 · prototype

```
void URigVM::PrepareMemoryForExecution(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727455)

<a id="sym-729696"></a>

## URigVM::CacheMemoryHandles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 861 · prototype

```
void URigVM::CacheMemoryHandles(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727457)

<a id="sym-729697"></a>

## URigVM::RebuildByteCodeOnLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 862 · prototype

```
void URigVM::RebuildByteCodeOnLoad()
```

[Разбор связанной реализации](symbols-0728.md#sym-727460)

<a id="sym-729698"></a>

## URigVM::SetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 869 · function

```
bool URigVM::SetInstructionIndex(FRigVMExtendedExecuteContext & Context,FRigVMExecuteContext & PublicData,int32 InInstructionIndex) const
```

AST · строки 869–882

```
871 Ветка препроцессора — #if WITH_EDITOR
872   Если (Context.DebugInfoStrong != nullptr && Context.DebugInfoStrong->IsActive())
874     Если (Context.DebugInfoStrong->ShouldStop(Context, PublicData.InstructionIndex))
876       Возвращает false
880 Записывает в PublicData.InstructionIndex значение InInstructionIndex
881 Возвращает true
```

<a id="sym-729699"></a>

## URigVM::IncrementInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 884 · function

```
bool URigVM::IncrementInstructionIndex(FRigVMExtendedExecuteContext & Context,FRigVMExecuteContext & PublicData) const
```

Возвращает результат SetInstructionIndex с аргументами Context, PublicData, PublicData.InstructionIndex + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает SetInstructionIndex(Context, PublicData, PublicData.InstructionIndex + 1)
```

<a id="sym-729700"></a>

## URigVM::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 894 · prototype

```
URigVM::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(AccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-729701"></a>

## URigVM::ValidateBytecode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 897 · prototype

```
bool URigVM::ValidateBytecode()
```

[Разбор связанной реализации](symbols-0728.md#sym-727421)

<a id="sym-729702"></a>

## URigVM::RefreshArgumentNameCaches

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 898 · prototype

```
void URigVM::RefreshArgumentNameCaches()
```

[Разбор связанной реализации](symbols-0728.md#sym-727412)

<a id="sym-729703"></a>

## URigVM::GetUserDefinedDependencies

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 899 · prototype

```
TArray<const UObject * > URigVM::GetUserDefinedDependencies(const TArray<const FRigVMMemoryStorageStruct * > InMemory)
```

[Разбор связанной реализации](symbols-0728.md#sym-727492)

<a id="sym-729704"></a>

## URigVM::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 900 · prototype

```
void URigVM::GetRequiredPlugins(TArray<FString> & OutPlugins)
```

[Разбор связанной реализации](symbols-0728.md#sym-727493)

<a id="sym-729705"></a>

## URigVM::GetFunctionNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 908 · function

```
TArray<FName> & URigVM::GetFunctionNames()
```

Границы Ctags · строки 908–908

```
908 Возвращает const_cast<TArray<FName>&>(const_cast<const URigVM*>(this)->GetFunctionNames())
```

<a id="sym-729706"></a>

## URigVM::GetFunctionNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 909 · function

```
const TArray<FName> & URigVM::GetFunctionNames() const
```

Границы Ctags · строки 909–909

```
909 Возвращает *FunctionNamesPtr
```

<a id="sym-729707"></a>

## URigVM::GetFunctions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 914 · function

```
TArray<const FRigVMFunction * > & URigVM::GetFunctions()
```

Границы Ctags · строки 914–914

```
914 Возвращает const_cast<TArray<const FRigVMFunction*>&>(const_cast<const URigVM*>(this)->GetFunctions())
```

<a id="sym-729708"></a>

## URigVM::GetFunctions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 915 · function

```
const TArray<const FRigVMFunction * > & URigVM::GetFunctions() const
```

Границы Ctags · строки 915–915

```
915 Возвращает *FunctionsPtr
```

<a id="sym-729709"></a>

## URigVM::GetFactories

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 920 · function

```
TArray<const FRigVMDispatchFactory * > & URigVM::GetFactories()
```

Границы Ctags · строки 920–920

```
920 Возвращает const_cast<TArray<const FRigVMDispatchFactory*>&>(const_cast<const URigVM*>(this)->GetFactories())
```

<a id="sym-729710"></a>

## URigVM::GetFactories

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 921 · function

```
const TArray<const FRigVMDispatchFactory * > & URigVM::GetFactories() const
```

Границы Ctags · строки 921–921

```
921 Возвращает *FactoriesPtr
```

<a id="sym-729711"></a>

## URigVM::GetContainerIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 940 · function

```
int32 URigVM::GetContainerIndex(ERigVMMemoryType InType)
```

AST · строки 940–952

```
942 Если (InType == ERigVMMemoryType::External)
944   Возвращает (int32)ERigVMMemoryType::Work
947 Если (InType == ERigVMMemoryType::Debug)
949   Возвращает 2
951 Возвращает (int32)InType
```

<a id="sym-729712"></a>

## URigVM::ClearDebugMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 955 · prototype

```
void URigVM::ClearDebugMemory(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727484)

Комментарий исходника

```
debug watch register memory needs to be cleared for each execution
```

<a id="sym-729713"></a>

## URigVM::PreCacheSingleMemoryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 957 · prototype

```
void URigVM::PreCacheSingleMemoryHandle(const FRigVMRegistryHandle & InRegistry,int32 InInstructionIndex,int32 InHandleIndex,const FRigVMBranchInfoKey & InBranchInfoKey,const FRigVMOperand & InArg,bool bForExecute=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727485)

<a id="sym-729714"></a>

## URigVM::GeneratePatchedHandles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 959 · prototype

```
void URigVM::GeneratePatchedHandles(const TArrayView<FRigVMMemoryHandle> & OutHandles,const TArray<FRigVMExternalVariableRuntimeData> & ExternalVariablesRuntimeData,const TStaticArray<uint8 *,(int32)ERigVMMemoryType::Num> & VMMemoryPtrs,const TArray<FRigVMMemoryHandle> & PreCachedMemoryHandles,const TArray<ERigVMMemoryType> & PreCachedMemoryHandlesMemoryType,int32 FirstHandleIndex,int32 OperandCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727486)

<a id="sym-729715"></a>

## URigVM::GeneratePatchedHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 968 · prototype

```
FRigVMMemoryHandle URigVM::GeneratePatchedHandle(const TArray<FRigVMExternalVariableRuntimeData> & ExternalVariablesRuntimeData,const TStaticArray<uint8 *,(int32)ERigVMMemoryType::Num> & VMMemoryPtrs,ERigVMMemoryType HandleMemoryType,const FRigVMMemoryHandle & PreCachedHandle)
```

[Разбор связанной реализации](symbols-0728.md#sym-727487)

<a id="sym-729716"></a>

## URigVM::CopyOperandForDebuggingIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 974 · function

```
void URigVM::CopyOperandForDebuggingIfNeeded(FRigVMExtendedExecuteContext & Context,const FRigVMOperand & InArg,const FRigVMMemoryHandle & InHandle)
```

AST · строки 974–982

```
976 Ветка препроцессора — #if WITH_EDITOR
977   Если (const FRigVMOperand* DebugOperandPtr = Context.GetDebugOperandForOperand(InArg))
979     Вызывает CopyOperandForDebuggingImpl(Context, InArg, InHandle, *DebugOperandPtr)
```

<a id="sym-729717"></a>

## URigVM::CopyOperandForDebuggingImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 984 · prototype

```
void URigVM::CopyOperandForDebuggingImpl(FRigVMExtendedExecuteContext & Context,const FRigVMOperand & InArg,const FRigVMMemoryHandle & InHandle,const FRigVMOperand & InDebugOperand)
```

[Разбор связанной реализации](symbols-0728.md#sym-727488)

<a id="sym-729718"></a>

## URigVM::GetCopyOpForOperands

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 986 · prototype

```
FRigVMCopyOp URigVM::GetCopyOpForOperands(const FRigVMOperand & InSource,const FRigVMOperand & InTarget)
```

[Разбор связанной реализации](symbols-0728.md#sym-727489)

<a id="sym-729719"></a>

## URigVM::RefreshExternalPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 987 · prototype

```
void URigVM::RefreshExternalPropertyPaths()
```

[Разбор связанной реализации](symbols-0728.md#sym-727490)

<a id="sym-729720"></a>

## URigVM::FEntryExecuteGuard::FEntryExecuteGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 994 · function

```
URigVM::FEntryExecuteGuard::FEntryExecuteGuard(TArray<int32> & InOutStack,int32 InEntryIndex)
```

AST · строки 994–998

```
995 Инициализирует — : Stack(InOutStack)
997 Вызывает Stack.Push(InEntryIndex)
```

<a id="sym-729721"></a>

## URigVM::FEntryExecuteGuard::~FEntryExecuteGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1000 · function

```
URigVM::FEntryExecuteGuard::~FEntryExecuteGuard()
```

Передаёт управление Stack.Pop с аргументами EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 1000–1004

```
1003 Вызывает Stack.Pop(EAllowShrinking::No)
```

<a id="sym-729722"></a>

## URigVM::FInstructionBracketGuard::FInstructionBracketGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1014 · function

```
URigVM::FInstructionBracketGuard::FInstructionBracketGuard(FRigVMExtendedExecuteContext & InOutContext,int32 InFirstInstruction,int32 InLastInstruction)
```

AST · строки 1014–1024

```
1015 Инициализирует — : Context(InOutContext)
1017 Объявляет — const TTuple<int32, int32> Tuple(InFirstInstruction, InLastInstruction);
1018 Если (Context.InstructionBrackets.Contains(Tuple))
1020   Объявляет — static constexpr TCHAR Format[] = TEXT("Re-Entry of Instructions %d - %d.");
1021   Записывает в ErrorMessage значение FString::Printf(Format, Tuple.Get<0>(), Tuple.Get<1>())
1023 Вызывает Context.InstructionBrackets.Add(Tuple)
```

<a id="sym-729723"></a>

## URigVM::FInstructionBracketGuard::~FInstructionBracketGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1026 · function

```
URigVM::FInstructionBracketGuard::~FInstructionBracketGuard()
```

Передаёт управление Context.InstructionBrackets.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1026–1029

```
1028 Вызывает Context.InstructionBrackets.Pop()
```

<a id="sym-729724"></a>

## URigVM::GetHostCDO

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1052 · prototype

```
const URigVMHost * URigVM::GetHostCDO() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727423)

<a id="sym-729725"></a>

## URigVM::Reset_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1054 · prototype

```
void URigVM::Reset_Internal()
```

[Разбор связанной реализации](symbols-0728.md#sym-727424)

<a id="sym-729726"></a>

## URigVM::ClearMemory_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1055 · prototype

```
void URigVM::ClearMemory_Internal()
```

[Разбор связанной реализации](symbols-0728.md#sym-727439)

<a id="sym-729727"></a>

## URigVM::InvalidateCachedMemory_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1056 · prototype

```
void URigVM::InvalidateCachedMemory_Internal()
```

[Разбор связанной реализации](symbols-0728.md#sym-727452)

<a id="sym-729728"></a>

## URigVM::SetupInstructionTracking

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1058 · prototype

```
void URigVM::SetupInstructionTracking(FRigVMExtendedExecuteContext & Context,int32 InInstructionCount,int32 InCallableCount,const FName & InEntryName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727494)

<a id="sym-729729"></a>

## URigVM::StartProfiling

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1059 · prototype

```
void URigVM::StartProfiling(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727495)

<a id="sym-729730"></a>

## URigVM::StopProfiling

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVM.h, строка 1060 · prototype

```
void URigVM::StopProfiling(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727496)

<a id="sym-729731"></a>

## UNameSpacedUserData::FUserData::FUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 27 · function

```
UNameSpacedUserData::FUserData::FUserData()
```

AST · строки 27–33

```
28 Инициализирует — : Path() , CPPType(NAME_None) , Property(nullptr) , Memory(nullptr)
32 Пустое тело функции.
```

<a id="sym-729732"></a>

## UNameSpacedUserData::FUserData::FUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 35 · function

```
UNameSpacedUserData::FUserData::FUserData(const FString & InPath,const FProperty * InProperty,const uint8 * InMemory)
```

AST · строки 35–41

```
36 Инициализирует — : Path(InPath) , CPPType(NAME_None) , Property(InProperty) , Memory(InMemory)
40 Пустое тело функции.
```

<a id="sym-729733"></a>

## UNameSpacedUserData::FUserData::FUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 43 · function

```
UNameSpacedUserData::FUserData::FUserData(const FString & InPath,const FName & InCPPType,const FProperty * InProperty,const uint8 * InMemory)
```

AST · строки 43–49

```
44 Инициализирует — : Path(InPath) , CPPType(InCPPType) , Property(InProperty) , Memory(InMemory)
48 Пустое тело функции.
```

<a id="sym-729734"></a>

## UNameSpacedUserData::FUserData::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 52 · function

```
bool UNameSpacedUserData::FUserData::IsValid() const
```

AST · строки 52–55

```
54 Возвращает (!Path.IsEmpty()) && (Memory != nullptr)
```

<a id="sym-729735"></a>

## UNameSpacedUserData::FUserData::operator bool

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 57 · function

```
UNameSpacedUserData::FUserData::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–57

```
57 Возвращает IsValid()
```

<a id="sym-729736"></a>

## UNameSpacedUserData::FUserData::operator FString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 59 · function

```
UNameSpacedUserData::FUserData::operator FString() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Path
```

<a id="sym-729737"></a>

## UNameSpacedUserData::FUserData::GetPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 62 · function

```
const FString & UNameSpacedUserData::FUserData::GetPath() const
```

Границы Ctags · строки 62–62

```
62 Возвращает Path
```

<a id="sym-729738"></a>

## UNameSpacedUserData::FUserData::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 65 · prototype

```
FString UNameSpacedUserData::FUserData::GetName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727497)

Комментарий исходника

```
returns the name of the last segment of the path
```

<a id="sym-729739"></a>

## UNameSpacedUserData::FUserData::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 70 · prototype

```
FString UNameSpacedUserData::FUserData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727498)

Комментарий исходника

```
returns the display name of the last segment of the path
```

<a id="sym-729740"></a>

## UNameSpacedUserData::FUserData::GetCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 75 · function

```
const FName & UNameSpacedUserData::FUserData::GetCPPType() const
```

Границы Ctags · строки 75–82

```
77 Если (CPPType.IsNone() && Property != nullptr)
79   Записывает в CPPType значение *RigVMTypeUtils::GetCPPTypeFromProperty(Property)
81 Возвращает CPPType
```

<a id="sym-729741"></a>

## UNameSpacedUserData::FUserData::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 84 · prototype

```
bool UNameSpacedUserData::FUserData::IsArray() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727499)

<a id="sym-729742"></a>

## UNameSpacedUserData::FUserData::IsArrayElement

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 86 · prototype

```
bool UNameSpacedUserData::FUserData::IsArrayElement() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727500)

<a id="sym-729743"></a>

## UNameSpacedUserData::FUserData::IsUObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 88 · prototype

```
bool UNameSpacedUserData::FUserData::IsUObject() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727501)

<a id="sym-729744"></a>

## UNameSpacedUserData::FUserData::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 91 · function

```
const FProperty * UNameSpacedUserData::FUserData::GetProperty() const
```

AST · строки 91–91

```
91 Возвращает Property
```

<a id="sym-729745"></a>

## UNameSpacedUserData::FUserData::GetMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 94 · function

```
const uint8 * UNameSpacedUserData::FUserData::GetMemory() const
```

AST · строки 94–94

```
94 Возвращает Memory
```

<a id="sym-729746"></a>

## UNameSpacedUserData::FUserData::Join

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 97 · function

```
FString UNameSpacedUserData::FUserData::Join(const FString & InLeft,const FString & InRight)
```

AST · строки 97–102

```
99 Вызывает check(!InLeft.IsEmpty())
100 Вызывает check(!InRight.IsEmpty())
101 Возвращает InLeft + TEXT(".") + InRight
```

<a id="sym-729747"></a>

## UNameSpacedUserData::FUserData::SplitAtStart

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 105 · function

```
bool UNameSpacedUserData::FUserData::SplitAtStart(const FString & InPath,FString & OutLeft,FString & OutRight)
```

AST · строки 105–108

```
107 Возвращает InPath.Split(TEXT("."), &OutLeft, &OutRight, ESearchCase::IgnoreCase, ESearchDir::FromStart)
```

<a id="sym-729748"></a>

## UNameSpacedUserData::FUserData::SplitAtEnd

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 111 · function

```
bool UNameSpacedUserData::FUserData::SplitAtEnd(const FString & InPath,FString & OutLeft,FString & OutRight)
```

AST · строки 111–114

```
113 Возвращает InPath.Split(TEXT("."), &OutLeft, &OutRight, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
```

<a id="sym-729749"></a>

## UNameSpacedUserData::FUserData::GetSuperStructs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 116 · prototype

```
TArray<UStruct * > UNameSpacedUserData::FUserData::GetSuperStructs(UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0728.md#sym-727502)

<a id="sym-729750"></a>

## UNameSpacedUserData::~UNameSpacedUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 126 · function

```
UNameSpacedUserData::~UNameSpacedUserData()
```

Передаёт управление InvalidateCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает InvalidateCache()
```

<a id="sym-729751"></a>

## UNameSpacedUserData::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 131 · prototype

```
void UNameSpacedUserData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727503)

<a id="sym-729752"></a>

## UNameSpacedUserData::ContainsUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 138 · function

```
bool UNameSpacedUserData::ContainsUserData(const FString & InPath) const
```

AST · строки 138–138

```
138 Возвращает GetUserData(InPath) != nullptr
```

<a id="sym-729753"></a>

## UNameSpacedUserData::GetUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 141 · prototype

```
const FUserData * UNameSpacedUserData::GetUserData(const FString & InPath,FString * OutErrorMessage=nullptr) const
```

Комментарий исходника

```
Returns a user data path given its string path
```

<a id="sym-729754"></a>

## UNameSpacedUserData::GetUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 144 · prototype

```
const TArray<const FUserData * > & UNameSpacedUserData::GetUserDataArray(const FString & InParentPath=FString (),FString * OutErrorMessage=nullptr) const
```

Комментарий исходника

```
Retrieves the user data paths given a (optional) parent path
```

<a id="sym-729755"></a>

## UNameSpacedUserData::GetParentUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 147 · function

```
const FUserData * UNameSpacedUserData::GetParentUserData(const FString & InPath,FString * OutErrorMessage=nullptr) const
```

AST · строки 147–155

```
149 Объявляет — FString Left, Right;
150 Если (FUserData::SplitAtEnd(InPath, Left, Right))
152   Возвращает GetUserData(Left, OutErrorMessage)
154 Возвращает nullptr
```

<a id="sym-729756"></a>

## UNameSpacedUserData::GetUserDataWithinStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 159 · prototype

```
const FUserData * UNameSpacedUserData::GetUserDataWithinStruct(const UStruct * InStruct,const uint8 * InMemory,const FString & InPath,const FString & InPropertyName,FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729757"></a>

## UNameSpacedUserData::GetUserDataArrayWithinStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 160 · prototype

```
const TArray<const FUserData * > & UNameSpacedUserData::GetUserDataArrayWithinStruct(UStruct * InStruct,const uint8 * InMemory,const FString & InPath,FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729758"></a>

## UNameSpacedUserData::GetUserDataArrayWithinArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 161 · prototype

```
const TArray<const FUserData * > & UNameSpacedUserData::GetUserDataArrayWithinArray(const FArrayProperty * InArrayProperty,const uint8 * InMemory,const FString & InPath,FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729759"></a>

## UNameSpacedUserData::FindPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 162 · prototype

```
const FProperty * UNameSpacedUserData::FindPropertyByName(const UStruct * InStruct,const FName & InName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727509)

<a id="sym-729760"></a>

## UNameSpacedUserData::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 164 · prototype

```
void UNameSpacedUserData::InvalidateCache() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727510)

<a id="sym-729761"></a>

## UNameSpacedUserData::StoreCacheForUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 165 · prototype

```
const FUserData * UNameSpacedUserData::StoreCacheForUserData(const FUserData & InUserData) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-0728.md#sym-727506)

<a id="sym-729762"></a>

## UNameSpacedUserData::StoreCacheForUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 166 · prototype

```
const TArray<const FUserData * > & UNameSpacedUserData::StoreCacheForUserDataArray(const FString & InPath,const TArray<const FUserData * > & InUserDataArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729763"></a>

## UNameSpacedUserData::IsPropertySupported

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 167 · prototype

```
bool UNameSpacedUserData::IsPropertySupported(const FProperty * InProperty,const FString & InPath,bool bCheckPropertyFlags,FString * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727513)

<a id="sym-729764"></a>

## UDataAssetLink::GetDataAsset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 197 · function

```
TSoftObjectPtr<UDataAsset> UDataAssetLink::GetDataAsset() const
```

AST · строки 197–197

```
197 Возвращает DataAsset
```

<a id="sym-729765"></a>

## UDataAssetLink::SetDataAsset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 200 · prototype

```
void UDataAssetLink::SetDataAsset(TSoftObjectPtr<UDataAsset> InDataAsset)
```

[Разбор связанной реализации](symbols-0728.md#sym-727514)

<a id="sym-729766"></a>

## UDataAssetLink::GetUserData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 202 · prototype

```
const FUserData * UDataAssetLink::GetUserData(const FString & InPath,FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729767"></a>

## UDataAssetLink::GetUserDataArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 203 · prototype

```
const TArray<const FUserData * > & UDataAssetLink::GetUserDataArray(const FString & InParentPath=FString (),FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-729768"></a>

## UDataAssetLink::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 205 · prototype

```
void UDataAssetLink::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727517)

<a id="sym-729769"></a>

## UDataAssetLink::IsPostLoadThreadSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 207 · function

```
bool UDataAssetLink::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–207

```
207 Возвращает false
```

<a id="sym-729770"></a>

## UDataAssetLink::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 208 · prototype

```
void UDataAssetLink::PostLoad()
```

[Разбор связанной реализации](symbols-0728.md#sym-727518)

<a id="sym-729771"></a>

## UDataAssetLink::PostEditChangeProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMAssetUserData.h, строка 209 · prototype

```
void UDataAssetLink::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0728.md#sym-727519)

<a id="sym-729772"></a>

## FRigVMBranchInfoKey::FRigVMBranchInfoKey

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 35 · function

```
FRigVMBranchInfoKey::FRigVMBranchInfoKey()
```

AST · строки 35–39

```
36 Инициализирует — : InstructionIndex(INDEX_NONE) , ArgumentIndex(INDEX_NONE) , Label(NAME_None)
39 Пустое тело функции.
```

<a id="sym-729773"></a>

## FRigVMBranchInfoKey::FRigVMBranchInfoKey

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 41 · function

```
FRigVMBranchInfoKey::FRigVMBranchInfoKey(int32 InInstructionIndex,int32 InArgumentIndex)
```

AST · строки 41–45

```
42 Инициализирует — : InstructionIndex(InInstructionIndex) , ArgumentIndex(InArgumentIndex) , Label(NAME_None)
45 Пустое тело функции.
```

<a id="sym-729774"></a>

## FRigVMBranchInfoKey::FRigVMBranchInfoKey

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 47 · function

```
FRigVMBranchInfoKey::FRigVMBranchInfoKey(int32 InInstructionIndex,const FName & InLabel)
```

AST · строки 47–51

```
48 Инициализирует — : InstructionIndex(InInstructionIndex) , ArgumentIndex(INDEX_NONE) , Label(InLabel)
51 Пустое тело функции.
```

<a id="sym-729775"></a>

## FRigVMBranchInfoKey::FRigVMBranchInfoKey

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 53 · function

```
FRigVMBranchInfoKey::FRigVMBranchInfoKey(int32 InInstructionIndex,int32 InArgumentIndex,const FName & InLabel)
```

AST · строки 53–57

```
54 Инициализирует — : InstructionIndex(InInstructionIndex) , ArgumentIndex(InArgumentIndex) , Label(InLabel)
57 Пустое тело функции.
```

<a id="sym-729776"></a>

## FRigVMBranchInfoKey::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 59 · function

```
bool FRigVMBranchInfoKey::IsValid() const
```

AST · строки 59–62

```
61 Возвращает InstructionIndex != INDEX_NONE && ArgumentIndex != INDEX_NONE && !Label.IsNone()
```

<a id="sym-729777"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 64 · function

```
uint32 GetTypeHash(const FRigVMBranchInfoKey & InKey)
```

AST · строки 64–73

```
66 Возвращает HashCombine( HashCombine( GetTypeHash(InKey.InstructionIndex), GetTypeHash(InKey.ArgumentIndex) ), GetTypeHash(InKey.Label.ToString()) )
```

<a id="sym-729778"></a>

## FRigVMBranchInfoKey::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 75 · function

```
bool FRigVMBranchInfoKey::operator ==(const FRigVMBranchInfoKey & InOther) const
```

AST · строки 75–93

```
77 Если (InstructionIndex != InOther.InstructionIndex)
79   Возвращает false
82 Если (ArgumentIndex != INDEX_NONE && InOther.ArgumentIndex != INDEX_NONE)
84   Возвращает ArgumentIndex == InOther.ArgumentIndex
87 Если (!Label.IsNone() && !InOther.Label.IsNone())
89   Возвращает Label == InOther.Label
92 Возвращает true
```

<a id="sym-729779"></a>

## FRigVMPredicateBranch::FRigVMPredicateBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 106 · function

```
FRigVMPredicateBranch::FRigVMPredicateBranch()
```

AST · строки 106–110

```
107 Инициализирует — : VM(nullptr)
108 Пустое тело функции.
```

<a id="sym-729780"></a>

## FRigVMPredicateBranch::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 112 · prototype

```
UE_API ERigVMExecuteResult FRigVMPredicateBranch::Execute(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727520)

<a id="sym-729781"></a>

## FRigVMPredicateBranch::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 113 · function

```
bool FRigVMPredicateBranch::IsValid()
```

Возвращает результат BranchInfo.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает BranchInfo.IsValid()
```

<a id="sym-729782"></a>

## FRigVMCallableArgument::FRigVMCallableArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 126 · function

```
FRigVMCallableArgument::FRigVMCallableArgument()
```

AST · строки 126–129

```
127 Инициализирует — : Name(NAME_None) , Direction(ERigVMPinDirection::Invalid)
129 Пустое тело функции.
```

<a id="sym-729783"></a>

## FRigVMCallableArgument::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 146 · prototype

```
void FRigVMCallableArgument::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727521)

<a id="sym-729784"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 147 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMCallableArgument & P)
```

Границы Ctags · строки 147–151

```
149 Вызывает P.Serialize(Ar)
150 Возвращает Ar
```

<a id="sym-729785"></a>

## FRigVMCallableArgument::IsInput

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 153 · function

```
bool FRigVMCallableArgument::IsInput() const
```

AST · строки 153–156

```
155 Возвращает Direction == ERigVMPinDirection::Input || Direction == ERigVMPinDirection::IO
```

<a id="sym-729786"></a>

## FRigVMCallableArgument::IsOutput

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 158 · function

```
bool FRigVMCallableArgument::IsOutput() const
```

AST · строки 158–161

```
160 Возвращает Direction == ERigVMPinDirection::Output || Direction == ERigVMPinDirection::IO
```

<a id="sym-729787"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 163 · function

```
uint32 GetTypeHash(const FRigVMCallableArgument & InArgument)
```

AST · строки 163–171

```
165 Возвращает HashCombine( GetTypeHash(InArgument.Name.ToString()), GetTypeHash(InArgument.TypeString), GetTypeHash(InArgument.InterfaceOperand), GetTypeHash(InArgument.ForwardedOperand), GetTypeHash(InArgument.Direction))
```

<a id="sym-729788"></a>

## FRigVMCallableInfo::FRigVMCallableInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 182 · function

```
FRigVMCallableInfo::FRigVMCallableInfo()
```

AST · строки 182–189

```
183 Инициализирует — : Index(INDEX_NONE) , Name(NAME_None) , FunctionHash(0) , FirstInstruction(INDEX_NONE) , LastInstruction(INDEX_NONE)
188 Пустое тело функции.
```

<a id="sym-729789"></a>

## FRigVMCallableInfo::FRigVMCallableInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 191 · function

```
FRigVMCallableInfo::FRigVMCallableInfo(int32 InIndex,const FName & InName,uint32 InHash,int32 InFirstInstruction,int32 InLastInstruction)
```

AST · строки 191–198

```
192 Инициализирует — : Index(InIndex) , Name(InName) , FunctionHash(InHash) , FirstInstruction(InFirstInstruction) , LastInstruction(InLastInstruction)
197 Пустое тело функции.
```

<a id="sym-729790"></a>

## FRigVMCallableInfo::GetArgumentIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 218 · prototype

```
int32 FRigVMCallableInfo::GetArgumentIndex(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727522)

<a id="sym-729791"></a>

## FRigVMCallableInfo::FindArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 219 · prototype

```
const FRigVMCallableArgument * FRigVMCallableInfo::FindArgument(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727524)

<a id="sym-729792"></a>

## FRigVMCallableInfo::GetNumInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 220 · function

```
int32 FRigVMCallableInfo::GetNumInstructions() const
```

Возвращает результат FMath::Max с аргументами 0, LastInstruction - FirstInstruction + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает FMath::Max(0, LastInstruction - FirstInstruction + 1)
```

<a id="sym-729793"></a>

## FRigVMCallableInfo::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 225 · prototype

```
void FRigVMCallableInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727526)

<a id="sym-729794"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 226 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMCallableInfo & P)
```

Границы Ctags · строки 226–230

```
228 Вызывает P.Serialize(Ar)
229 Возвращает Ar
```

<a id="sym-729795"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 232 · function

```
uint32 GetTypeHash(const FRigVMCallableInfo & InCallableInfo)
```

AST · строки 232–245

```
234 Объявляет — uint32 Hash = HashCombine( GetTypeHash(InCallableInfo.Index), GetTypeHash(InCallableInfo.Name.ToString()), GetTypeHash(InCallableInfo.FirstInstruction), GetTypeHash(InCallableInfo.LastInstruction) );
240 Перебор — for (const FRigVMCallableArgument& Argument : InCallableInfo.Arguments)
242   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument))
244 Возвращает Hash
```

<a id="sym-729796"></a>

## FRigVMBaseOp::FRigVMBaseOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 368 · function

```
GENERATED_USTRUCT_BODY () FRigVMBaseOp::FRigVMBaseOp(ERigVMOpCode InOpCode=ERigVMOpCode::Invalid)
```

AST · строки 368–371

```
369 Инициализирует — : OpCode(InOpCode)
370 Пустое тело функции.
```

<a id="sym-729797"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 375 · function

```
uint32 GetTypeHash(const FRigVMBaseOp & Op)
```

Возвращает результат GetTypeHash с аргументами Op.OpCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает GetTypeHash(Op.OpCode)
```

<a id="sym-729798"></a>

## FRigVMBaseOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 380 · function

```
void FRigVMBaseOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 380–383

```
382 Вызывает RigVM::ZeroPaddedMemory(&InMemory->OpCode, reinterpret_cast<uint8*>(InMemory) + sizeof(FRigVMBaseOp))
```

<a id="sym-729799"></a>

## FRigVMInvokeCallableOp::FRigVMInvokeCallableOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 392 · function

```
GENERATED_USTRUCT_BODY () FRigVMInvokeCallableOp::FRigVMInvokeCallableOp()
```

AST · строки 392–397

```
393 Инициализирует — : FRigVMBaseOp() , CallableIndex(0) , ArgumentCount(0)
396 Пустое тело функции.
```

<a id="sym-729800"></a>

## FRigVMInvokeCallableOp::FRigVMInvokeCallableOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 399 · function

```
FRigVMInvokeCallableOp::FRigVMInvokeCallableOp(uint16 InCallableIndex,uint16 InArgumentCount)
```

AST · строки 399–404

```
400 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::InvokeCallable) , CallableIndex(InCallableIndex) , ArgumentCount(InArgumentCount)
403 Пустое тело функции.
```

<a id="sym-729801"></a>

## FRigVMInvokeCallableOp::FRigVMInvokeCallableOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 406 · function

```
FRigVMInvokeCallableOp::FRigVMInvokeCallableOp(ERigVMOpCode InOpCode,uint16 InCallableIndex,uint16 InArgumentCount)
```

AST · строки 406–411

```
407 Инициализирует — : FRigVMBaseOp(InOpCode) , CallableIndex(InCallableIndex) , ArgumentCount(InArgumentCount)
410 Пустое тело функции.
```

<a id="sym-729802"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 416 · function

```
uint32 GetTypeHash(const FRigVMInvokeCallableOp & Op)
```

AST · строки 416–425

```
418 Возвращает HashCombine( GetTypeHash((const FRigVMBaseOp&)Op), HashCombine( GetTypeHash(Op.CallableIndex), GetTypeHash(Op.ArgumentCount) ) )
```

<a id="sym-729803"></a>

## FRigVMInvokeCallableOp::GetOperandCount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 427 · function

```
uint16 FRigVMInvokeCallableOp::GetOperandCount() const
```

AST · строки 427–427

```
427 Возвращает ArgumentCount
```

<a id="sym-729804"></a>

## FRigVMInvokeCallableOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 429 · prototype

```
UE_API void FRigVMInvokeCallableOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727527)

<a id="sym-729805"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 430 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMInvokeCallableOp & P)
```

Границы Ctags · строки 430–434

```
432 Вызывает P.Serialize(Ar)
433 Возвращает Ar
```

<a id="sym-729806"></a>

## FRigVMInvokeCallableOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 436 · function

```
void FRigVMInvokeCallableOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 436–440

```
438 Объявляет — FRigVMInvokeCallableOp* This = reinterpret_cast<FRigVMInvokeCallableOp*>(InMemory);
439 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->CallableIndex)
```

<a id="sym-729807"></a>

## FRigVMExecuteOp::FRigVMExecuteOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 449 · function

```
GENERATED_USTRUCT_BODY () FRigVMExecuteOp::FRigVMExecuteOp()
```

AST · строки 449–454

```
450 Инициализирует — : FRigVMInvokeCallableOp() , FirstPredicateIndex(INDEX_NONE) , PredicateCount(0)
453 Пустое тело функции.
```

<a id="sym-729808"></a>

## FRigVMExecuteOp::FRigVMExecuteOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 456 · function

```
FRigVMExecuteOp::FRigVMExecuteOp(uint16 InFunctionIndex,uint16 InArgumentCount)
```

AST · строки 456–461

```
457 Инициализирует — : FRigVMInvokeCallableOp(ERigVMOpCode::Execute, InFunctionIndex, InArgumentCount) , FirstPredicateIndex(INDEX_NONE) , PredicateCount(0)
460 Пустое тело функции.
```

<a id="sym-729809"></a>

## FRigVMExecuteOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 466 · prototype

```
UE_API void FRigVMExecuteOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727528)

<a id="sym-729810"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 467 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMExecuteOp & P)
```

Границы Ctags · строки 467–471

```
469 Вызывает P.Serialize(Ar)
470 Возвращает Ar
```

<a id="sym-729811"></a>

## FRigVMUnaryOp::FRigVMUnaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 480 · function

```
GENERATED_USTRUCT_BODY () FRigVMUnaryOp::FRigVMUnaryOp()
```

AST · строки 480–484

```
481 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , Arg()
483 Пустое тело функции.
```

<a id="sym-729812"></a>

## FRigVMUnaryOp::FRigVMUnaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 486 · function

```
FRigVMUnaryOp::FRigVMUnaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArg)
```

AST · строки 486–504

```
487 Инициализирует — : FRigVMBaseOp(InOpCode) , Arg(InArg)
490 Вызывает check( InOpCode == ERigVMOpCode::Zero || InOpCode == ERigVMOpCode::BoolFalse || InOpCode == ERigVMOpCode::BoolTrue || InOpCode == ERigVMOpCode::Increment || InOpCode == ERigVMOpCode::Decrement || InOpCode == ERigVMOpCode::JumpAbsoluteIf || InOpCode == ERigVMOpCode::JumpForwardIf || InOpCode == ERigVMOpCode::JumpBackwardIf || InOpCode == ERigVMOpCode::ChangeType || InOpCode == ERigVMOpCode::JumpToBranch || InOpCode == ERigVMOpCode::RunInstructions || InOpCode == ERigVMOpCode::SetupTraits )
```

<a id="sym-729813"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 508 · function

```
uint32 GetTypeHash(const FRigVMUnaryOp & Op)
```

AST · строки 508–511

```
510 Возвращает HashCombine(GetTypeHash(static_cast<const FRigVMBaseOp&>(Op)), GetTypeHash(Op.Arg))
```

<a id="sym-729814"></a>

## FRigVMUnaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 513 · prototype

```
UE_API void FRigVMUnaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727529)

<a id="sym-729815"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 514 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMUnaryOp & P)
```

Границы Ctags · строки 514–518

```
516 Вызывает P.Serialize(Ar)
517 Возвращает Ar
```

<a id="sym-729816"></a>

## FRigVMUnaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 520 · function

```
void FRigVMUnaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 520–525

```
522 Объявляет — FRigVMUnaryOp* This = reinterpret_cast<FRigVMUnaryOp*>(InMemory);
523 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->Arg)
524 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->Arg)
```

<a id="sym-729817"></a>

## FRigVMBinaryOp::FRigVMBinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 534 · function

```
GENERATED_USTRUCT_BODY () FRigVMBinaryOp::FRigVMBinaryOp()
```

AST · строки 534–539

```
535 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , ArgA() , ArgB()
538 Пустое тело функции.
```

<a id="sym-729818"></a>

## FRigVMBinaryOp::FRigVMBinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 541 · function

```
FRigVMBinaryOp::FRigVMBinaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArgA,FRigVMOperand InArgB)
```

AST · строки 541–546

```
542 Инициализирует — : FRigVMBaseOp(InOpCode) , ArgA(InArgA) , ArgB(InArgB)
545 Пустое тело функции.
```

<a id="sym-729819"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 551 · function

```
uint32 GetTypeHash(const FRigVMBinaryOp & Op)
```

AST · строки 551–557

```
553 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
554 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgA))
555 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgB))
556 Возвращает Hash
```

<a id="sym-729820"></a>

## FRigVMBinaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 559 · prototype

```
UE_API void FRigVMBinaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727530)

<a id="sym-729821"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 560 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMBinaryOp & P)
```

Границы Ctags · строки 560–564

```
562 Вызывает P.Serialize(Ar)
563 Возвращает Ar
```

<a id="sym-729822"></a>

## FRigVMBinaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 566 · function

```
void FRigVMBinaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 566–572

```
568 Объявляет — FRigVMBinaryOp* This = reinterpret_cast<FRigVMBinaryOp*>(InMemory);
569 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->ArgA)
570 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgA)
571 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgB)
```

<a id="sym-729823"></a>

## FRigVMTernaryOp::FRigVMTernaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 581 · function

```
GENERATED_USTRUCT_BODY () FRigVMTernaryOp::FRigVMTernaryOp()
```

AST · строки 581–587

```
582 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , ArgA() , ArgB() , ArgC()
586 Пустое тело функции.
```

<a id="sym-729824"></a>

## FRigVMTernaryOp::FRigVMTernaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 589 · function

```
FRigVMTernaryOp::FRigVMTernaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArgA,FRigVMOperand InArgB,FRigVMOperand InArgC)
```

AST · строки 589–595

```
590 Инициализирует — : FRigVMBaseOp(InOpCode) , ArgA(InArgA) , ArgB(InArgB) , ArgC(InArgC)
594 Пустое тело функции.
```

<a id="sym-729825"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 601 · function

```
uint32 GetTypeHash(const FRigVMTernaryOp & Op)
```

AST · строки 601–608

```
603 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
604 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgA))
605 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgB))
606 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgC))
607 Возвращает Hash
```

<a id="sym-729826"></a>

## FRigVMTernaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 610 · prototype

```
UE_API void FRigVMTernaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727531)

<a id="sym-729827"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 611 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMTernaryOp & P)
```

Границы Ctags · строки 611–615

```
613 Вызывает P.Serialize(Ar)
614 Возвращает Ar
```

<a id="sym-729828"></a>

## FRigVMTernaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 617 · function

```
void FRigVMTernaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 617–624

```
619 Объявляет — FRigVMTernaryOp* This = reinterpret_cast<FRigVMTernaryOp*>(InMemory);
620 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->ArgA)
621 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgA)
622 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgB)
623 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgC)
```

<a id="sym-729829"></a>

## FRigVMQuaternaryOp::FRigVMQuaternaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 633 · function

```
GENERATED_USTRUCT_BODY () FRigVMQuaternaryOp::FRigVMQuaternaryOp()
```

AST · строки 633–640

```
634 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , ArgA() , ArgB() , ArgC() , ArgD()
639 Пустое тело функции.
```

<a id="sym-729830"></a>

## FRigVMQuaternaryOp::FRigVMQuaternaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 642 · function

```
FRigVMQuaternaryOp::FRigVMQuaternaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArgA,FRigVMOperand InArgB,FRigVMOperand InArgC,FRigVMOperand InArgD)
```

AST · строки 642–650

```
643 Инициализирует — : FRigVMBaseOp(InOpCode) , ArgA(InArgA) , ArgB(InArgB) , ArgC(InArgC) , ArgD(InArgD)
649 Вызывает check(InOpCode == ERigVMOpCode::ArrayFind)
```

<a id="sym-729831"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 657 · function

```
uint32 GetTypeHash(const FRigVMQuaternaryOp & Op)
```

AST · строки 657–665

```
659 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
660 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgA))
661 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgB))
662 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgC))
663 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgD))
664 Возвращает Hash
```

<a id="sym-729832"></a>

## FRigVMQuaternaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 667 · prototype

```
UE_API void FRigVMQuaternaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727532)

<a id="sym-729833"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 668 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMQuaternaryOp & P)
```

Границы Ctags · строки 668–672

```
670 Вызывает P.Serialize(Ar)
671 Возвращает Ar
```

<a id="sym-729834"></a>

## FRigVMQuaternaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 674 · function

```
void FRigVMQuaternaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 674–682

```
676 Объявляет — FRigVMQuaternaryOp* This = reinterpret_cast<FRigVMQuaternaryOp*>(InMemory);
677 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->ArgA)
678 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgA)
679 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgB)
680 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgC)
681 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgD)
```

<a id="sym-729835"></a>

## FRigVMQuinaryOp::FRigVMQuinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 691 · function

```
GENERATED_USTRUCT_BODY () FRigVMQuinaryOp::FRigVMQuinaryOp()
```

AST · строки 691–699

```
692 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , ArgA() , ArgB() , ArgC() , ArgD() , ArgE()
698 Пустое тело функции.
```

<a id="sym-729836"></a>

## FRigVMQuinaryOp::FRigVMQuinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 701 · function

```
FRigVMQuinaryOp::FRigVMQuinaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArgA,FRigVMOperand InArgB,FRigVMOperand InArgC,FRigVMOperand InArgD,FRigVMOperand InArgE)
```

AST · строки 701–709

```
702 Инициализирует — : FRigVMBaseOp(InOpCode) , ArgA(InArgA) , ArgB(InArgB) , ArgC(InArgC) , ArgD(InArgD) , ArgE(InArgE)
708 Пустое тело функции.
```

<a id="sym-729837"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 717 · function

```
uint32 GetTypeHash(const FRigVMQuinaryOp & Op)
```

AST · строки 717–726

```
719 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
720 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgA))
721 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgB))
722 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgC))
723 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgD))
724 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgE))
725 Возвращает Hash
```

<a id="sym-729838"></a>

## FRigVMQuinaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 728 · prototype

```
UE_API void FRigVMQuinaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727533)

<a id="sym-729839"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 729 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMQuinaryOp & P)
```

Границы Ctags · строки 729–733

```
731 Вызывает P.Serialize(Ar)
732 Возвращает Ar
```

<a id="sym-729840"></a>

## FRigVMQuinaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 735 · function

```
void FRigVMQuinaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 735–744

```
737 Объявляет — FRigVMQuinaryOp* This = reinterpret_cast<FRigVMQuinaryOp*>(InMemory);
738 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->ArgA)
739 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgA)
740 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgB)
741 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgC)
742 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgD)
743 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgE)
```

<a id="sym-729841"></a>

## FRigVMSenaryOp::FRigVMSenaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 753 · function

```
GENERATED_USTRUCT_BODY () FRigVMSenaryOp::FRigVMSenaryOp()
```

AST · строки 753–762

```
754 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , ArgA() , ArgB() , ArgC() , ArgD() , ArgE() , ArgF()
761 Пустое тело функции.
```

<a id="sym-729842"></a>

## FRigVMSenaryOp::FRigVMSenaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 764 · function

```
FRigVMSenaryOp::FRigVMSenaryOp(ERigVMOpCode InOpCode,FRigVMOperand InArgA,FRigVMOperand InArgB,FRigVMOperand InArgC,FRigVMOperand InArgD,FRigVMOperand InArgE,FRigVMOperand InArgF)
```

AST · строки 764–773

```
765 Инициализирует — : FRigVMBaseOp(InOpCode) , ArgA(InArgA) , ArgB(InArgB) , ArgC(InArgC) , ArgD(InArgD) , ArgE(InArgE) , ArgF(InArgF)
772 Пустое тело функции.
```

<a id="sym-729843"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 782 · function

```
uint32 GetTypeHash(const FRigVMSenaryOp & Op)
```

AST · строки 782–792

```
784 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
785 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgA))
786 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgB))
787 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgC))
788 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgD))
789 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgE))
790 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.ArgF))
791 Возвращает Hash
```

<a id="sym-729844"></a>

## FRigVMSenaryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 794 · prototype

```
UE_API void FRigVMSenaryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727534)

<a id="sym-729845"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 795 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMSenaryOp & P)
```

Границы Ctags · строки 795–799

```
797 Вызывает P.Serialize(Ar)
798 Возвращает Ar
```

<a id="sym-729846"></a>

## FRigVMSenaryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 801 · function

```
void FRigVMSenaryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 801–811

```
803 Объявляет — FRigVMSenaryOp* This = reinterpret_cast<FRigVMSenaryOp*>(InMemory);
804 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->ArgA)
805 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgA)
806 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgB)
807 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgC)
808 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgD)
809 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgE)
810 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->ArgF)
```

<a id="sym-729847"></a>

## FRigVMCopyOp::GENERATED_USTRUCT_BODY

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 827 · function

```
FRigVMCopyOp::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 827–838

```
837 Пустое тело функции.
```

<a id="sym-729848"></a>

## FRigVMCopyOp::FRigVMCopyOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 840 · function

```
FRigVMCopyOp::FRigVMCopyOp(FRigVMOperand InSource,FRigVMOperand InTarget)
```

AST · строки 840–850

```
844 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Copy) , Source(InSource) , Target(InTarget) , RegisterType(ERigVMRegisterType::Invalid) , CopyType(ERigVMCopyType::Default)
849 Пустое тело функции.
```

<a id="sym-729849"></a>

## FRigVMCopyOp::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 852 · function

```
bool FRigVMCopyOp::IsValid() const
```

AST · строки 852–859

```
854 Возвращает Source.IsValid() && Target.IsValid() && (Source != Target) && (Target.GetMemoryType() != ERigVMMemoryType::Literal)
```

<a id="sym-729850"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 864 · function

```
uint32 GetTypeHash(const FRigVMCopyOp & Op)
```

AST · строки 864–870

```
866 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
867 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.Source))
868 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.Target))
869 Возвращает Hash
```

<a id="sym-729851"></a>

## FRigVMCopyOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 877 · prototype

```
UE_API void FRigVMCopyOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727535)

<a id="sym-729852"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 878 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMCopyOp & P)
```

Границы Ctags · строки 878–882

```
880 Вызывает P.Serialize(Ar)
881 Возвращает Ar
```

<a id="sym-729853"></a>

## FRigVMCopyOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 884 · function

```
void FRigVMCopyOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 884–892

```
886 Объявляет — FRigVMCopyOp* This = reinterpret_cast<FRigVMCopyOp*>(InMemory);
887 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->Source)
888 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->Source)
889 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->Target)
890 Вызывает RigVM::ZeroPaddedMemory(&This->RegisterType, &This->CopyType)
891 Вызывает RigVM::ZeroPaddedMemory(&This->CopyType, reinterpret_cast<uint8*>(This) + sizeof(FRigVMCopyOp))
```

<a id="sym-729854"></a>

## FRigVMComparisonOp::FRigVMComparisonOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 901 · function

```
GENERATED_USTRUCT_BODY () FRigVMComparisonOp::FRigVMComparisonOp()
```

AST · строки 901–907

```
902 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , A() , B() , Result()
906 Пустое тело функции.
```

<a id="sym-729855"></a>

## FRigVMComparisonOp::FRigVMComparisonOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 909 · function

```
FRigVMComparisonOp::FRigVMComparisonOp(ERigVMOpCode InOpCode,FRigVMOperand InA,FRigVMOperand InB,FRigVMOperand InResult)
```

AST · строки 909–924

```
915 Инициализирует — : FRigVMBaseOp(InOpCode) , A(InA) , B(InB) , Result(InResult)
920 Вызывает check( InOpCode == ERigVMOpCode::Equals || InOpCode == ERigVMOpCode::NotEquals )
```

<a id="sym-729856"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 930 · function

```
uint32 GetTypeHash(const FRigVMComparisonOp & Op)
```

AST · строки 930–937

```
932 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
933 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.A))
934 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.B))
935 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.Result))
936 Возвращает Hash
```

<a id="sym-729857"></a>

## FRigVMComparisonOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 939 · prototype

```
UE_API void FRigVMComparisonOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727536)

<a id="sym-729858"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 940 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMComparisonOp & P)
```

Границы Ctags · строки 940–944

```
942 Вызывает P.Serialize(Ar)
943 Возвращает Ar
```

<a id="sym-729859"></a>

## FRigVMComparisonOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 946 · function

```
void FRigVMComparisonOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 946–953

```
948 Объявляет — FRigVMComparisonOp* This = reinterpret_cast<FRigVMComparisonOp*>(InMemory);
949 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->A)
950 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->A)
951 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->B)
952 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->Result)
```

<a id="sym-729860"></a>

## FRigVMJumpOp::FRigVMJumpOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 964 · function

```
GENERATED_USTRUCT_BODY () FRigVMJumpOp::FRigVMJumpOp()
```

AST · строки 964–968

```
965 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::Invalid) , InstructionIndex(INDEX_NONE)
967 Пустое тело функции.
```

<a id="sym-729861"></a>

## FRigVMJumpOp::FRigVMJumpOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 970 · function

```
FRigVMJumpOp::FRigVMJumpOp(ERigVMOpCode InOpCode,int32 InInstructionIndex)
```

AST · строки 970–976

```
971 Инициализирует — : FRigVMBaseOp(InOpCode) , InstructionIndex(InInstructionIndex)
974 Вызывает check(InOpCode >= ERigVMOpCode::JumpAbsolute)
975 Вызывает check(InOpCode <= ERigVMOpCode::JumpBackward)
```

<a id="sym-729862"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 980 · function

```
uint32 GetTypeHash(const FRigVMJumpOp & Op)
```

AST · строки 980–985

```
982 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
983 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.InstructionIndex))
984 Возвращает Hash
```

<a id="sym-729863"></a>

## FRigVMJumpOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 987 · prototype

```
UE_API void FRigVMJumpOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727537)

<a id="sym-729864"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 988 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMJumpOp & P)
```

Границы Ctags · строки 988–992

```
990 Вызывает P.Serialize(Ar)
991 Возвращает Ar
```

<a id="sym-729865"></a>

## FRigVMJumpOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 994 · function

```
void FRigVMJumpOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 994–998

```
996 Объявляет — FRigVMJumpOp* This = reinterpret_cast<FRigVMJumpOp*>(InMemory);
997 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->InstructionIndex)
```

<a id="sym-729866"></a>

## FRigVMJumpOp::GetTargetInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1000 · function

```
int32 FRigVMJumpOp::GetTargetInstruction(ERigVMOpCode InOpCode,const int32 InCurrentInstruction,const int32 InOpJumpIndex)
```

AST · строки 1000–1022

```
1002 Вызывает check(InOpCode == ERigVMOpCode::JumpAbsolute || InOpCode == ERigVMOpCode::JumpForward || InOpCode == ERigVMOpCode::JumpBackward || InOpCode == ERigVMOpCode::JumpAbsoluteIf || InOpCode == ERigVMOpCode::JumpForwardIf || InOpCode == ERigVMOpCode::JumpBackwardIf)
1009 Если (InOpCode == ERigVMOpCode::JumpAbsolute || InOpCode == ERigVMOpCode::JumpAbsoluteIf)
1012   Возвращает InOpJumpIndex
1015 Если (InOpCode == ERigVMOpCode::JumpForward || InOpCode == ERigVMOpCode::JumpForwardIf)
1018   Возвращает InCurrentInstruction + InOpJumpIndex
1021 Возвращает InCurrentInstruction - InOpJumpIndex
```

<a id="sym-729867"></a>

## FRigVMJumpIfOp::FRigVMJumpIfOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1033 · function

```
GENERATED_USTRUCT_BODY () FRigVMJumpIfOp::FRigVMJumpIfOp()
```

AST · строки 1033–1037

```
1034 Инициализирует — : InstructionIndex(INDEX_NONE) , Condition(true)
1036 Пустое тело функции.
```

<a id="sym-729868"></a>

## FRigVMJumpIfOp::FRigVMJumpIfOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1039 · function

```
FRigVMJumpIfOp::FRigVMJumpIfOp(ERigVMOpCode InOpCode,FRigVMOperand InConditionArg,int32 InInstructionIndex,bool InCondition=false)
```

AST · строки 1039–1046

```
1040 Инициализирует — : FRigVMUnaryOp(InOpCode, InConditionArg) , InstructionIndex(InInstructionIndex) , Condition(InCondition)
1044 Вызывает ensure(InOpCode >= ERigVMOpCode::JumpAbsoluteIf)
1045 Вызывает ensure(InOpCode <= ERigVMOpCode::JumpBackwardIf)
```

<a id="sym-729869"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1051 · function

```
uint32 GetTypeHash(const FRigVMJumpIfOp & Op)
```

AST · строки 1051–1057

```
1053 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMUnaryOp&>(Op));
1054 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.InstructionIndex))
1055 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.Condition))
1056 Возвращает Hash
```

<a id="sym-729870"></a>

## FRigVMJumpIfOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1059 · prototype

```
UE_API void FRigVMJumpIfOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727538)

<a id="sym-729871"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1060 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMJumpIfOp & P)
```

Границы Ctags · строки 1060–1064

```
1062 Вызывает P.Serialize(Ar)
1063 Возвращает Ar
```

<a id="sym-729872"></a>

## FRigVMJumpIfOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1066 · function

```
void FRigVMJumpIfOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 1066–1072

```
1068 Объявляет — FRigVMJumpIfOp* This = reinterpret_cast<FRigVMJumpIfOp*>(InMemory);
1069 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->Arg)
1070 Вызывает FRigVMOperand::ZeroPaddedMemoryIfNeeded(&This->Arg)
1071 Вызывает RigVM::ZeroPaddedMemory<bool>(&This->Condition, reinterpret_cast<uint8*>(This) + sizeof(FRigVMJumpIfOp))
```

<a id="sym-729873"></a>

## FRigVMChangeTypeOp::GENERATED_USTRUCT_BODY

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1079 · prototype

```
FRigVMChangeTypeOp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-729874"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1082 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMChangeTypeOp & P)
```

Границы Ctags · строки 1082–1086

```
1084 Вызывает P.Serialize(Ar)
1085 Возвращает Ar
```

<a id="sym-729875"></a>

## FRigVMInvokeEntryOp::FRigVMInvokeEntryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1095 · function

```
GENERATED_USTRUCT_BODY () FRigVMInvokeEntryOp::FRigVMInvokeEntryOp()
```

AST · строки 1095–1098

```
1096 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::InvokeEntry) , EntryName(NAME_None)
1098 Пустое тело функции.
```

<a id="sym-729876"></a>

## FRigVMInvokeEntryOp::FRigVMInvokeEntryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1100 · function

```
FRigVMInvokeEntryOp::FRigVMInvokeEntryOp(FName InEntryName)
```

AST · строки 1100–1103

```
1101 Инициализирует — : FRigVMBaseOp(ERigVMOpCode::InvokeEntry) , EntryName(InEntryName)
1103 Пустое тело функции.
```

<a id="sym-729877"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1107 · function

```
uint32 GetTypeHash(const FRigVMInvokeEntryOp & Op)
```

AST · строки 1107–1110

```
1109 Возвращает HashCombine(GetTypeHash(static_cast<const FRigVMBaseOp&>(Op)), GetTypeHash(Op.EntryName.ToString()))
```

<a id="sym-729878"></a>

## FRigVMInvokeEntryOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1112 · prototype

```
UE_API void FRigVMInvokeEntryOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727540)

<a id="sym-729879"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1113 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMInvokeEntryOp & P)
```

Границы Ctags · строки 1113–1117

```
1115 Вызывает P.Serialize(Ar)
1116 Возвращает Ar
```

<a id="sym-729880"></a>

## FRigVMInvokeEntryOp::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1119 · function

```
void FRigVMInvokeEntryOp::ZeroPaddedMemoryIfNeeded(FRigVMBaseOp * InMemory)
```

AST · строки 1119–1123

```
1121 Объявляет — FRigVMInvokeEntryOp* This = reinterpret_cast<FRigVMInvokeEntryOp*>(InMemory);
1122 Вызывает RigVM::ZeroPaddedMemory(&This->OpCode, &This->EntryName)
```

<a id="sym-729881"></a>

## FRigVMJumpToBranchOp::FRigVMJumpToBranchOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1132 · function

```
GENERATED_USTRUCT_BODY () FRigVMJumpToBranchOp::FRigVMJumpToBranchOp()
```

AST · строки 1132–1136

```
1133 Инициализирует — : FRigVMUnaryOp() , FirstBranchInfoIndex(INDEX_NONE)
1135 Пустое тело функции.
```

<a id="sym-729882"></a>

## FRigVMJumpToBranchOp::FRigVMJumpToBranchOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1138 · function

```
FRigVMJumpToBranchOp::FRigVMJumpToBranchOp(FRigVMOperand InBranchNameArg,int32 InFirstBranchInfoIndex)
```

AST · строки 1138–1142

```
1139 Инициализирует — : FRigVMUnaryOp(ERigVMOpCode::JumpToBranch, InBranchNameArg) , FirstBranchInfoIndex(InFirstBranchInfoIndex)
1141 Пустое тело функции.
```

<a id="sym-729883"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1146 · function

```
uint32 GetTypeHash(const FRigVMJumpToBranchOp & Op)
```

AST · строки 1146–1151

```
1148 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
1149 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.FirstBranchInfoIndex))
1150 Возвращает Hash
```

<a id="sym-729884"></a>

## FRigVMJumpToBranchOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1153 · prototype

```
UE_API void FRigVMJumpToBranchOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727541)

<a id="sym-729885"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1154 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMJumpToBranchOp & P)
```

Границы Ctags · строки 1154–1158

```
1156 Вызывает P.Serialize(Ar)
1157 Возвращает Ar
```

<a id="sym-729886"></a>

## FRigVMRunInstructionsOp::FRigVMRunInstructionsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1167 · function

```
GENERATED_USTRUCT_BODY () FRigVMRunInstructionsOp::FRigVMRunInstructionsOp()
```

AST · строки 1167–1172

```
1168 Инициализирует — : FRigVMUnaryOp() , StartInstruction(INDEX_NONE) , EndInstruction(INDEX_NONE)
1171 Пустое тело функции.
```

<a id="sym-729887"></a>

## FRigVMRunInstructionsOp::FRigVMRunInstructionsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1174 · function

```
FRigVMRunInstructionsOp::FRigVMRunInstructionsOp(FRigVMOperand InExecutionStateArg,int32 InStartInstruction,int32 InEndInstruction)
```

AST · строки 1174–1179

```
1175 Инициализирует — : FRigVMUnaryOp(ERigVMOpCode::RunInstructions, InExecutionStateArg) , StartInstruction(InStartInstruction) , EndInstruction(InEndInstruction)
1178 Пустое тело функции.
```

<a id="sym-729888"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1184 · function

```
uint32 GetTypeHash(const FRigVMRunInstructionsOp & Op)
```

AST · строки 1184–1190

```
1186 Объявляет — uint32 Hash = GetTypeHash(static_cast<const FRigVMBaseOp&>(Op));
1187 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.StartInstruction))
1188 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Op.EndInstruction))
1189 Возвращает Hash
```

<a id="sym-729889"></a>

## FRigVMRunInstructionsOp::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1192 · prototype

```
UE_API void FRigVMRunInstructionsOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727542)

<a id="sym-729890"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1193 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMRunInstructionsOp & P)
```

Границы Ctags · строки 1193–1197

```
1195 Вызывает P.Serialize(Ar)
1196 Возвращает Ar
```

<a id="sym-729891"></a>

## FRigVMSetupTraitsOp::FRigVMSetupTraitsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1206 · function

```
GENERATED_USTRUCT_BODY () FRigVMSetupTraitsOp::FRigVMSetupTraitsOp()
```

AST · строки 1206–1209

```
1207 Инициализирует — : FRigVMUnaryOp()
1208 Пустое тело функции.
```

<a id="sym-729892"></a>

## FRigVMSetupTraitsOp::FRigVMSetupTraitsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1211 · function

```
FRigVMSetupTraitsOp::FRigVMSetupTraitsOp(FRigVMOperand InTraitListArg)
```

AST · строки 1211–1214

```
1212 Инициализирует — : FRigVMUnaryOp(ERigVMOpCode::SetupTraits, InTraitListArg)
1213 Пустое тело функции.
```

<a id="sym-729893"></a>

## FRigVMInstruction::FRigVMInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1226 · function

```
GENERATED_USTRUCT_BODY () FRigVMInstruction::FRigVMInstruction(ERigVMOpCode InOpCode=ERigVMOpCode::Invalid,int32 InIndex=INDEX_NONE,int32 InByteCodeIndex=INDEX_NONE,uint8 InOperandAlignment=0)
```

AST · строки 1226–1232

```
1227 Инициализирует — : Index(InIndex) , ByteCodeIndex(InByteCodeIndex) , OpCode(InOpCode) , OperandAlignment(InOperandAlignment)
1231 Пустое тело функции.
```

<a id="sym-729894"></a>

## FRigVMInstructionArray::FRigVMInstructionArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1259 · prototype

```
UE_API FRigVMInstructionArray::FRigVMInstructionArray()
```

[Разбор связанной реализации](symbols-0728.md#sym-727543)

<a id="sym-729895"></a>

## FRigVMInstructionArray::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1262 · prototype

```
UE_API void FRigVMInstructionArray::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727545)

Комментарий исходника

```
Resets the data structure and maintains all storage.
```

<a id="sym-729896"></a>

## FRigVMInstructionArray::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1265 · prototype

```
UE_API void FRigVMInstructionArray::Empty()
```

[Разбор связанной реализации](symbols-0728.md#sym-727546)

Комментарий исходника

```
Resets the data structure and removes all storage.
```

<a id="sym-729897"></a>

## FRigVMInstructionArray::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1268 · function

```
bool FRigVMInstructionArray::IsValidIndex(int32 InIndex) const
```

Возвращает результат Instructions.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1268

```
1268 Возвращает Instructions.IsValidIndex(InIndex)
```

<a id="sym-729898"></a>

## FRigVMInstructionArray::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1271 · function

```
int32 FRigVMInstructionArray::Num() const
```

Возвращает результат Instructions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1271

```
1271 Возвращает Instructions.Num()
```

<a id="sym-729899"></a>

## FRigVMInstructionArray::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1274 · function

```
const FRigVMInstruction & FRigVMInstructionArray::operator [](int32 InIndex) const
```

Возвращает результат индексирования Instructions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Instructions.

Границы Ctags · строки 1274–1274

```
1274 Возвращает Instructions[InIndex]
```

<a id="sym-729900"></a>

## FRigVMInstructionArray::begin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1276 · function

```
TArray<FRigVMInstruction>::RangedForConstIteratorType FRigVMInstructionArray::begin() const
```

Возвращает результат Instructions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1276

```
1276 Возвращает Instructions.begin()
```

<a id="sym-729901"></a>

## FRigVMInstructionArray::end

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1277 · function

```
TArray<FRigVMInstruction>::RangedForConstIteratorType FRigVMInstructionArray::end() const
```

Возвращает результат Instructions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1277

```
1277 Возвращает Instructions.end()
```

<a id="sym-729902"></a>

## FRigVMInstructionArray::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1279 · function

```
const FRigVMInstruction * FRigVMInstructionArray::GetData() const
```

Возвращает результат Instructions.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1279

```
1279 Возвращает Instructions.GetData()
```

<a id="sym-729903"></a>

## FRigVMInstructionArray::FRigVMInstructionArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1284 · prototype

```
UE_API FRigVMInstructionArray::FRigVMInstructionArray(const FRigVMByteCode & InByteCode,bool bByteCodeIsAligned=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727544)

Комментарий исходника

```
hide utility constructor
```

<a id="sym-729904"></a>

## FRigVMByteCodeEntry::FRigVMByteCodeEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1297 · function

```
GENERATED_USTRUCT_BODY () FRigVMByteCodeEntry::FRigVMByteCodeEntry()
```

AST · строки 1297–1300

```
1298 Инициализирует — : Name(NAME_None) , InstructionIndex(0)
1300 Пустое тело функции.
```

<a id="sym-729905"></a>

## FRigVMByteCodeEntry::GetSanitizedName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1308 · prototype

```
UE_API FString FRigVMByteCodeEntry::GetSanitizedName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727547)

<a id="sym-729906"></a>

## FRigVMByteCode::FRigVMByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1324 · prototype

```
UE_API FRigVMByteCode::FRigVMByteCode()
```

[Разбор связанной реализации](symbols-0728.md#sym-727548)

<a id="sym-729907"></a>

## FRigVMByteCode::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1326 · prototype

```
UE_API void FRigVMByteCode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727549)

<a id="sym-729908"></a>

## FRigVMByteCode::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1327 · prototype

```
UE_API void FRigVMByteCode::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727550)

<a id="sym-729909"></a>

## FRigVMByteCode::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1328 · prototype

```
UE_API void FRigVMByteCode::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727551)

<a id="sym-729910"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1329 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMByteCode & P)
```

Границы Ctags · строки 1329–1333

```
1331 Вызывает P.Serialize(Ar)
1332 Возвращает Ar
```

<a id="sym-729911"></a>

## FRigVMByteCode::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1336 · prototype

```
UE_API void FRigVMByteCode::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727552)

Комментарий исходника

```
resets the container and maintains all memory
```

<a id="sym-729912"></a>

## FRigVMByteCode::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1339 · prototype

```
UE_API void FRigVMByteCode::Empty()
```

[Разбор связанной реализации](symbols-0728.md#sym-727553)

Комментарий исходника

```
resets the container and removes all memory
```

<a id="sym-729913"></a>

## FRigVMByteCode::Shrink

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1342 · prototype

```
UE_API void FRigVMByteCode::Shrink()
```

[Разбор связанной реализации](symbols-0728.md#sym-727554)

Комментарий исходника

```
shrinks the container and reduces the memory
```

<a id="sym-729914"></a>

## FRigVMByteCode::GetByteCodeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1345 · prototype

```
UE_API uint32 FRigVMByteCode::GetByteCodeHash() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727555)

Комментарий исходника

```
returns a unique hash identifying this bytecode
```

<a id="sym-729915"></a>

## FRigVMByteCode::GetOperatorHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1348 · prototype

```
UE_API uint32 FRigVMByteCode::GetOperatorHash(const FRigVMInstruction & InInstruction) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727556)

Комментарий исходника

```
returns a unique hash for an operator at a given instruction index
```

<a id="sym-729916"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1351 · function

```
uint32 GetTypeHash(const FRigVMByteCode & InByteCode)
```

Возвращает результат InByteCode.GetByteCodeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1354

```
1353 Возвращает InByteCode.GetByteCodeHash()
```

<a id="sym-729917"></a>

## FRigVMByteCode::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1357 · prototype

```
UE_API int32 FRigVMByteCode::Num() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727557)

Комментарий исходника

```
returns the number of instructions in this container
```

<a id="sym-729918"></a>

## FRigVMByteCode::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1360 · function

```
const uint8 & FRigVMByteCode::operator [](int32 InIndex) const
```

Возвращает результат индексирования ByteCode значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ByteCode.

Границы Ctags · строки 1360–1360

```
1360 Возвращает ByteCode[InIndex]
```

<a id="sym-729919"></a>

## FRigVMByteCode::NumEntries

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1363 · prototype

```
UE_API int32 FRigVMByteCode::NumEntries() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727558)

Комментарий исходника

```
returns the number of entries
```

<a id="sym-729920"></a>

## FRigVMByteCode::GetEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1366 · prototype

```
UE_API const FRigVMByteCodeEntry & FRigVMByteCode::GetEntry(int32 InEntryIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727559)

Комментарий исходника

```
returns the entry with a given index
```

<a id="sym-729921"></a>

## FRigVMByteCode::FindEntryIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1369 · prototype

```
UE_API int32 FRigVMByteCode::FindEntryIndex(const FName & InEntryName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727560)

Комментарий исходника

```
returns the index of an entry given a name or INDEX_NONE
```

<a id="sym-729922"></a>

## FRigVMByteCode::NumCallables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1372 · prototype

```
UE_API int32 FRigVMByteCode::NumCallables() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727561)

Комментарий исходника

```
returns the number of callables
```

<a id="sym-729923"></a>

## FRigVMByteCode::IsValidCallableIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1375 · prototype

```
UE_API bool FRigVMByteCode::IsValidCallableIndex(int32 InCallableIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727562)

Комментарий исходника

```
returns true if the provided callable index is valid
```

<a id="sym-729924"></a>

## FRigVMByteCode::IsValidCallableIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1376 · prototype

```
UE_API bool FRigVMByteCode::IsValidCallableIndex(uint16 InCallableIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727563)

<a id="sym-729925"></a>

## FRigVMByteCode::GetCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1379 · prototype

```
UE_API const FRigVMCallableInfo * FRigVMByteCode::GetCallable(int32 InCallableIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727564)

Комментарий исходника

```
returns the callable info with a given index
```

<a id="sym-729926"></a>

## FRigVMByteCode::GetCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1380 · prototype

```
UE_API FRigVMCallableInfo * FRigVMByteCode::GetCallable(int32 InCallableIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727565)

<a id="sym-729927"></a>

## FRigVMByteCode::GetCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1381 · prototype

```
UE_API const FRigVMCallableInfo * FRigVMByteCode::GetCallable(uint16 InCallableIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727566)

<a id="sym-729928"></a>

## FRigVMByteCode::GetCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1382 · prototype

```
UE_API FRigVMCallableInfo * FRigVMByteCode::GetCallable(uint16 InCallableIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727567)

<a id="sym-729929"></a>

## FRigVMByteCode::GetCallableIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1385 · prototype

```
UE_API int32 FRigVMByteCode::GetCallableIndex(const uint32 & InHash) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727568)

Комментарий исходника

```
returns the callable's index' with a given its hash
```

<a id="sym-729930"></a>

## FRigVMByteCode::FindCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1388 · prototype

```
UE_API const FRigVMCallableInfo * FRigVMByteCode::FindCallable(const uint32 & InHash) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727570)

Комментарий исходника

```
returns a callable given its hash
```

<a id="sym-729931"></a>

## FRigVMByteCode::FindCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1391 · prototype

```
UE_API const FRigVMCallableInfo * FRigVMByteCode::FindCallable(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727572)

Комментарий исходника

```
returns a callable given its name
```

<a id="sym-729932"></a>

## FRigVMByteCode::FindCallableForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1394 · prototype

```
UE_API const FRigVMCallableInfo * FRigVMByteCode::FindCallableForInstruction(int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727574)

Комментарий исходника

```
returns a callable given an instruction within the callable
```

<a id="sym-729933"></a>

## FRigVMByteCode::AddExecuteOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1397 · prototype

```
UE_API int32 FRigVMByteCode::AddExecuteOp(int32 InFunctionIndex,const FRigVMOperandArray & InOperands,const int32 InStartPredicateIndex,const int32 InPredicateCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727588)

Комментарий исходника

```
adds an execute operator given its function index operands
```

<a id="sym-729934"></a>

## FRigVMByteCode::InlineFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1400 · prototype

```
UE_API int32 FRigVMByteCode::InlineFunction(const FRigVMByteCode * FunctionByteCode,int32 InFirstIndex,int32 InLastIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727589)

Комментарий исходника

```
adds an execute operator given its function index operands
```

<a id="sym-729935"></a>

## FRigVMByteCode::AddZeroOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1403 · prototype

```
UE_API int32 FRigVMByteCode::AddZeroOp(const FRigVMOperand & InArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727577)

Комментарий исходника

```
adds a zero operator to zero the memory of a given argument
```

<a id="sym-729936"></a>

## FRigVMByteCode::AddFalseOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1406 · prototype

```
UE_API int32 FRigVMByteCode::AddFalseOp(const FRigVMOperand & InArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727578)

Комментарий исходника

```
adds a false operator to set a given argument to false
```

<a id="sym-729937"></a>

## FRigVMByteCode::AddTrueOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1409 · prototype

```
UE_API int32 FRigVMByteCode::AddTrueOp(const FRigVMOperand & InArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727579)

Комментарий исходника

```
adds a true operator to set a given argument to true
```

<a id="sym-729938"></a>

## FRigVMByteCode::AddCopyOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1412 · prototype

```
UE_API int32 FRigVMByteCode::AddCopyOp(const FRigVMOperand & InSource,const FRigVMOperand & InTarget)
```

[Разбор связанной реализации](symbols-0728.md#sym-727580)

Комментарий исходника

```
adds a copy operator to copy the content of a source argument to a target argument
```

<a id="sym-729939"></a>

## FRigVMByteCode::AddCopyOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1415 · prototype

```
UE_API int32 FRigVMByteCode::AddCopyOp(const FRigVMCopyOp & InCopyOp)
```

[Разбор связанной реализации](symbols-0728.md#sym-727581)

Комментарий исходника

```
adds a copy operator to copy the content of a source argument to a target argument
```

<a id="sym-729940"></a>

## FRigVMByteCode::AddIncrementOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1418 · prototype

```
UE_API int32 FRigVMByteCode::AddIncrementOp(const FRigVMOperand & InArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727582)

Комментарий исходника

```
adds an increment operator to increment a int32 argument
```

<a id="sym-729941"></a>

## FRigVMByteCode::AddDecrementOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1421 · prototype

```
UE_API int32 FRigVMByteCode::AddDecrementOp(const FRigVMOperand & InArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727583)

Комментарий исходника

```
adds an decrement operator to decrement a int32 argument
```

<a id="sym-729942"></a>

## FRigVMByteCode::AddEqualsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1424 · prototype

```
UE_API int32 FRigVMByteCode::AddEqualsOp(const FRigVMOperand & InA,const FRigVMOperand & InB,const FRigVMOperand & InResult)
```

[Разбор связанной реализации](symbols-0728.md#sym-727584)

Комментарий исходника

```
adds an equals operator to store the comparison result of A and B into a Result argument
```

<a id="sym-729943"></a>

## FRigVMByteCode::AddNotEqualsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1427 · prototype

```
UE_API int32 FRigVMByteCode::AddNotEqualsOp(const FRigVMOperand & InA,const FRigVMOperand & InB,const FRigVMOperand & InResult)
```

[Разбор связанной реализации](symbols-0728.md#sym-727585)

Комментарий исходника

```
adds an not-equals operator to store the comparison result of A and B into a Result argument
```

<a id="sym-729944"></a>

## FRigVMByteCode::AddJumpOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1430 · prototype

```
UE_API int32 FRigVMByteCode::AddJumpOp(ERigVMOpCode InOpCode,int32 InInstructionIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727586)

Комментарий исходника

```
adds an absolute, forward or backward jump operator
```

<a id="sym-729945"></a>

## FRigVMByteCode::AddJumpIfOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1433 · prototype

```
UE_API int32 FRigVMByteCode::AddJumpIfOp(ERigVMOpCode InOpCode,int32 InInstructionIndex,const FRigVMOperand & InConditionArg,bool bJumpWhenConditionIs=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727587)

Комментарий исходника

```
adds an absolute, forward or backward jump operator based on a condition argument
```

<a id="sym-729946"></a>

## FRigVMByteCode::AddExitOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1436 · prototype

```
UE_API int32 FRigVMByteCode::AddExitOp()
```

[Разбор связанной реализации](symbols-0728.md#sym-727590)

Комментарий исходника

```
adds an exit operator to exit the execution loop
```

<a id="sym-729947"></a>

## FRigVMByteCode::AddBeginBlockOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1439 · prototype

```
UE_API int32 FRigVMByteCode::AddBeginBlockOp(FRigVMOperand InCountArg,FRigVMOperand InIndexArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727592)

Комментарий исходника

```
adds an operator to end the last memory slice
```

<a id="sym-729948"></a>

## FRigVMByteCode::AddEndBlockOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1442 · prototype

```
UE_API int32 FRigVMByteCode::AddEndBlockOp()
```

[Разбор связанной реализации](symbols-0728.md#sym-727593)

Комментарий исходника

```
adds an operator to end the last memory slice
```

<a id="sym-729949"></a>

## FRigVMByteCode::AddInvokeEntryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1445 · prototype

```
UE_API int32 FRigVMByteCode::AddInvokeEntryOp(const FName & InEntryName)
```

[Разбор связанной реализации](symbols-0728.md#sym-727594)

Комментарий исходника

```
adds an invoke entry operator
```

<a id="sym-729950"></a>

## FRigVMByteCode::AddInvokeCallableOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1448 · prototype

```
UE_API int32 FRigVMByteCode::AddInvokeCallableOp(const uint32 & InCallableHash,const FRigVMOperandArray & InOperands)
```

[Разбор связанной реализации](symbols-0728.md#sym-727595)

Комментарий исходника

```
adds an invoke callable operator
```

<a id="sym-729951"></a>

## FRigVMByteCode::AddInvokeCallableOpByIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1449 · prototype

```
UE_API int32 FRigVMByteCode::AddInvokeCallableOpByIndex(const uint16 & InCallableIndex,const FRigVMOperandArray & InOperands)
```

[Разбор связанной реализации](symbols-0728.md#sym-727596)

<a id="sym-729952"></a>

## FRigVMByteCode::AddJumpToBranchOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1452 · prototype

```
UE_API int32 FRigVMByteCode::AddJumpToBranchOp(FRigVMOperand InBranchNameArg,int32 InFirstBranchInfoIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727597)

Комментарий исходника

```
adds a jump to branch operator
```

<a id="sym-729953"></a>

## FRigVMByteCode::AddRunInstructionsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1455 · prototype

```
UE_API int32 FRigVMByteCode::AddRunInstructionsOp(FRigVMOperand InExecuteStateArg,int32 InStartInstruction,int32 InEndInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727598)

Комментарий исходника

```
adds a run instructions op
```

<a id="sym-729954"></a>

## FRigVMByteCode::AddSetupTraitsOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1458 · prototype

```
UE_API int32 FRigVMByteCode::AddSetupTraitsOp(FRigVMOperand InTraitListArg)
```

[Разбор связанной реализации](symbols-0728.md#sym-727599)

Комментарий исходника

```
adds a setup traits op
```

<a id="sym-729955"></a>

## FRigVMByteCode::AddBranchInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1461 · prototype

```
UE_API int32 FRigVMByteCode::AddBranchInfo(const FRigVMBranchInfo & InBranchInfo)
```

[Разбор связанной реализации](symbols-0728.md#sym-727600)

Комментарий исходника

```
adds information about a branch for an instruction's argument
```

<a id="sym-729956"></a>

## FRigVMByteCode::AddBranchInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1462 · prototype

```
UE_API int32 FRigVMByteCode::AddBranchInfo(const FName & InBranchLabel,int32 InInstructionIndex,int32 InArgumentIndex,int32 InFirstBranchInstruction,int32 InLastBranchInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727601)

<a id="sym-729957"></a>

## FRigVMByteCode::AddPredicateBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1465 · prototype

```
UE_API int32 FRigVMByteCode::AddPredicateBranch(const FRigVMPredicateBranch & InPredicateBranch)
```

[Разбор связанной реализации](symbols-0728.md#sym-727602)

Комментарий исходника

```
adds information about a predicate branch for an instruction
```

<a id="sym-729958"></a>

## FRigVMByteCode::NumBranches

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1468 · function

```
int32 FRigVMByteCode::NumBranches() const
```

Возвращает результат BranchInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1468–1468

```
1468 Возвращает BranchInfos.Num()
```

<a id="sym-729959"></a>

## FRigVMByteCode::GetBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1471 · function

```
const FRigVMBranchInfo & FRigVMByteCode::GetBranch(int32 InIndex) const
```

Возвращает результат индексирования BranchInfos значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BranchInfos.

Границы Ctags · строки 1471–1474

```
1473 Возвращает BranchInfos[InIndex]
```

<a id="sym-729960"></a>

## FRigVMByteCode::FindBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1477 · prototype

```
UE_API const FRigVMBranchInfo * FRigVMByteCode::FindBranch(int32 InInstructionIndex,int32 InArgumentIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727603)

Комментарий исходника

```
returns the branch for a given argument index
```

<a id="sym-729961"></a>

## FRigVMByteCode::FindBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1480 · prototype

```
UE_API const FRigVMBranchInfo * FRigVMByteCode::FindBranch(int32 InInstructionIndex,const FName & InLabel) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727604)

Комментарий исходника

```
returns the branch for a given label
```

<a id="sym-729962"></a>

## FRigVMByteCode::NumPredicateBranches

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1483 · function

```
int32 FRigVMByteCode::NumPredicateBranches() const
```

Возвращает результат PredicateBranches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1483

```
1483 Возвращает PredicateBranches.Num()
```

<a id="sym-729963"></a>

## FRigVMByteCode::GetPredicateBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1486 · function

```
const FRigVMPredicateBranch & FRigVMByteCode::GetPredicateBranch(int32 InIndex) const
```

Возвращает результат индексирования PredicateBranches значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа PredicateBranches.

Границы Ctags · строки 1486–1489

```
1488 Возвращает PredicateBranches[InIndex]
```

<a id="sym-729964"></a>

## FRigVMByteCode::GetInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1492 · function

```
FRigVMInstructionArray FRigVMByteCode::GetInstructions() const
```

Возвращает результат FRigVMInstructionArray с аргументами *this, bByteCodeIsAligned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1492–1495

```
1494 Возвращает FRigVMInstructionArray(*this, bByteCodeIsAligned)
```

<a id="sym-729965"></a>

## FRigVMByteCode::IsCallableOpCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1498 · function

```
bool FRigVMByteCode::IsCallableOpCode(const ERigVMOpCode InOpCode)
```

AST · строки 1498–1501

```
1500 Возвращает InOpCode == ERigVMOpCode::InvokeCallable || InOpCode == ERigVMOpCode::Execute
```

<a id="sym-729966"></a>

## FRigVMByteCode::GetCallableOpSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1504 · function

```
int32 FRigVMByteCode::GetCallableOpSize(const ERigVMOpCode InOpCode)
```

AST · строки 1504–1507

```
1506 Возвращает InOpCode == ERigVMOpCode::Execute ? sizeof(FRigVMExecuteOp) : sizeof(FRigVMInvokeCallableOp)
```

<a id="sym-729967"></a>

## FRigVMByteCode::GetOpCodeAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1510 · function

```
ERigVMOpCode FRigVMByteCode::GetOpCodeAt(int32 InByteCodeIndex) const
```

AST · строки 1510–1514

```
1512 Вызывает checkSlow(InByteCodeIndex >= 0 && InByteCodeIndex < ByteCode.Num())
1513 Возвращает static_cast<ERigVMOpCode>(ByteCode[InByteCodeIndex])
```

<a id="sym-729968"></a>

## FRigVMByteCode::GetOpNumBytesAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1517 · prototype

```
UE_API int32 FRigVMByteCode::GetOpNumBytesAt(int32 InByteCodeIndex,bool bIncludeOperands) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727576)

Комментарий исходника

```
returns the size of the operator in bytes at a given byte index
```

<a id="sym-729969"></a>

## FRigVMByteCode::GetOpAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1521 · function

```
const OpType & FRigVMByteCode::GetOpAt(int32 InByteCodeIndex) const
```

Границы Ctags · строки 1521–1525

```
1523 Вызывает checkSlow(InByteCodeIndex >= 0 && InByteCodeIndex <= ByteCode.Num() - sizeof(OpType))
1524 Возвращает *reinterpret_cast<const OpType*>(ByteCode.GetData() + InByteCodeIndex)
```

<a id="sym-729970"></a>

## FRigVMByteCode::GetOpAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1529 · function

```
const OpType & FRigVMByteCode::GetOpAt(const FRigVMInstruction & InInstruction) const
```

Границы Ctags · строки 1529–1532

```
1531 Возвращает GetOpAt<OpType>(InInstruction.ByteCodeIndex)
```

<a id="sym-729971"></a>

## FRigVMByteCode::GetOpAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1536 · function

```
OpType & FRigVMByteCode::GetOpAt(int32 InByteCodeIndex)
```

Границы Ctags · строки 1536–1540

```
1538 Вызывает checkSlow(InByteCodeIndex >= 0 && InByteCodeIndex <= ByteCode.Num() - sizeof(OpType))
1539 Возвращает *reinterpret_cast<OpType*>(ByteCode.GetData() + InByteCodeIndex)
```

<a id="sym-729972"></a>

## FRigVMByteCode::GetOpAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1544 · function

```
OpType & FRigVMByteCode::GetOpAt(const FRigVMInstruction & InInstruction)
```

Границы Ctags · строки 1544–1547

```
1546 Возвращает GetOpAt<OpType>(InInstruction.ByteCodeIndex)
```

<a id="sym-729973"></a>

## FRigVMByteCode::GetOperandsAt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1550 · function

```
FRigVMOperandArray FRigVMByteCode::GetOperandsAt(int32 InByteCodeIndex,int32 InArgumentCount) const
```

AST · строки 1550–1559

```
1552 Если (InArgumentCount == 0)
1554   Возвращает {}
1557 Вызывает checkSlow(InByteCodeIndex >= 0 && InByteCodeIndex <= ByteCode.Num() - sizeof(FRigVMOperand) * InArgumentCount)
1558 Возвращает FRigVMOperandArray(&GetOpAt<FRigVMOperand>(InByteCodeIndex), InArgumentCount)
```

<a id="sym-729974"></a>

## FRigVMByteCode::GetOperandsForExecuteOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1563 · function

```
FRigVMOperandArray FRigVMByteCode::GetOperandsForExecuteOp(const FRigVMInstruction & InInstruction) const
```

Возвращает результат GetOperandsForCallableOp с аргументами InInstruction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1566

```
1565 Возвращает GetOperandsForCallableOp(InInstruction)
```

<a id="sym-729975"></a>

## FRigVMByteCode::GetOperandsForCallableOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1568 · function

```
FRigVMOperandArray FRigVMByteCode::GetOperandsForCallableOp(const FRigVMInstruction & InInstruction) const
```

AST · строки 1568–1581

```
1570 Объявляет — int32 ByteCodeIndex = InInstruction.ByteCodeIndex;
1571 Объявляет — const FRigVMInvokeCallableOp& CallableOp = GetOpAt<FRigVMInvokeCallableOp>(ByteCodeIndex);
1574 Вызывает check(bByteCodeIsAligned || InInstruction.OperandAlignment == 0)
1576 Если (IsCallableOpCode(CallableOp.OpCode))
1578   Обновляет ByteCodeIndex операцией += с GetCallableOpSize(CallableOp.OpCode) + InInstruction.OperandAlignment
1580 Возвращает GetOperandsAt(ByteCodeIndex, CallableOp.GetOperandCount())
```

<a id="sym-729976"></a>

## FRigVMByteCode::GetOperandsForOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1584 · prototype

```
UE_API FRigVMOperandArray FRigVMByteCode::GetOperandsForOp(const FRigVMInstruction & InInstruction) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727605)

Комментарий исходника

```
returns all of the operands for a given instruction
```

<a id="sym-729977"></a>

## FRigVMByteCode::GetFirstOperandByteIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1587 · prototype

```
UE_API int32 FRigVMByteCode::GetFirstOperandByteIndex(const FRigVMInstruction & InInstruction) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727606)

Комментарий исходника

```
returns the byte index of the first operand for this instructions
```

<a id="sym-729978"></a>

## FRigVMByteCode::GetInstructionsForOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1590 · prototype

```
UE_API TArray<int32> FRigVMByteCode::GetInstructionsForOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727607)

Комментарий исходника

```
returns all instructions for a given operand
```

<a id="sym-729979"></a>

## FRigVMByteCode::GetInstructionsForInputOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1594 · prototype

```
UE_API TArray<int32> FRigVMByteCode::GetInstructionsForInputOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727608)

Комментарий исходника

```
returns all instructions for a given input operand
```

<a id="sym-729980"></a>

## FRigVMByteCode::GetInstructionsForOutputOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1597 · prototype

```
UE_API TArray<int32> FRigVMByteCode::GetInstructionsForOutputOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727609)

Комментарий исходника

```
returns all instructions for a given output operand
```

<a id="sym-729981"></a>

## FRigVMByteCode::IsOperandShared

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1601 · function

```
bool FRigVMByteCode::IsOperandShared(const FRigVMOperand & InOperand) const
```

AST · строки 1601–1601

```
1601 Возвращает GetInstructionsForOperand(InOperand).Num() > 1
```

<a id="sym-729982"></a>

## FRigVMByteCode::GetByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1604 · function

```
TConstArrayView<uint8> FRigVMByteCode::GetByteCode() const
```

AST · строки 1604–1607

```
1606 Возвращает {ByteCode.GetData(), ByteCode.Num()}
```

<a id="sym-729983"></a>

## FRigVMByteCode::GetStatistics

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1610 · function

```
FRigVMByteCodeStatistics FRigVMByteCode::GetStatistics() const
```

AST · строки 1610–1616

```
1612 Объявляет — FRigVMByteCodeStatistics Statistics;
1613 Записывает в Statistics.InstructionCount значение GetInstructions().Num()
1614 Записывает в Statistics.DataBytes значение static_cast<int32>(ByteCode.GetAllocatedSize())
1615 Возвращает Statistics
```

<a id="sym-729984"></a>

## FRigVMByteCode::GetNumInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1619 · function

```
int32 FRigVMByteCode::GetNumInstructions() const
```

AST · строки 1619–1619

```
1619 Возвращает NumInstructions
```

<a id="sym-729985"></a>

## FRigVMByteCode::GetOpAlignment

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1622 · prototype

```
UE_API int32 FRigVMByteCode::GetOpAlignment(ERigVMOpCode InOpCode)
```

[Разбор связанной реализации](symbols-0728.md#sym-727610)

Комментарий исходника

```
returns the alignment for an operator given its opcode
```

<a id="sym-729986"></a>

## FRigVMByteCode::GetOperandAlignment

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1625 · prototype

```
UE_API int32 FRigVMByteCode::GetOperandAlignment()
```

[Разбор связанной реализации](symbols-0728.md#sym-727611)

Комментарий исходника

```
returns the alignment for an operand
```

<a id="sym-729987"></a>

## FRigVMByteCode::DumpToText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1627 · prototype

```
UE_API FString FRigVMByteCode::DumpToText() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727591)

<a id="sym-729988"></a>

## FRigVMByteCode::HasPublicContextAssetPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1629 · function

```
bool FRigVMByteCode::HasPublicContextAssetPath() const
```

AST · строки 1629–1632

```
1631 Возвращает bHasPublicContextAssetPath
```

<a id="sym-729989"></a>

## FRigVMByteCode::GetPublicContextAssetPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1634 · function

```
const FTopLevelAssetPath & FRigVMByteCode::GetPublicContextAssetPath() const
```

Границы Ctags · строки 1634–1637

```
1636 Возвращает PublicContextAssetPath
```

<a id="sym-729990"></a>

## FRigVMByteCode::SetPublicContextAssetPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1639 · function

```
void FRigVMByteCode::SetPublicContextAssetPath(const FTopLevelAssetPath & InPublicContextAssetPath)
```

AST · строки 1639–1643

```
1641 Записывает в PublicContextAssetPath значение InPublicContextAssetPath
1642 Записывает в bHasPublicContextAssetPath значение true
```

<a id="sym-729991"></a>

## FRigVMByteCode::GetSubjectForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1648 · prototype

```
UE_API UObject * FRigVMByteCode::GetSubjectForInstruction(int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727613)

Комментарий исходника

```
returns the subject which was used to inject a given instruction
```

<a id="sym-729992"></a>

## FRigVMByteCode::GetFirstInstructionIndexForSubject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1651 · prototype

```
UE_API int32 FRigVMByteCode::GetFirstInstructionIndexForSubject(UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727614)

Комментарий исходника

```
returns the first hit instruction index for a given subject (or INDEX_NONE)
```

<a id="sym-729993"></a>

## FRigVMByteCode::GetAllInstructionIndicesForSubject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1654 · prototype

```
UE_API const TArray<int32> & FRigVMByteCode::GetAllInstructionIndicesForSubject(UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727615)

Комментарий исходника

```
returns all found instruction indices for a given subject
```

<a id="sym-729994"></a>

## FRigVMByteCode::GetCallPathForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1657 · prototype

```
UE_API FString FRigVMByteCode::GetCallPathForInstruction(int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727616)

Комментарий исходника

```
returns the callpath which was used to inject a given instruction
```

<a id="sym-729995"></a>

## FRigVMByteCode::GetFirstInstructionIndexForCallPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1660 · prototype

```
UE_API int32 FRigVMByteCode::GetFirstInstructionIndexForCallPath(const FString & InCallPath,bool bStartsWith=false,bool bEndsWith=false) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727617)

Комментарий исходника

```
returns the first hit instruction index for a given callpath (or INDEX_NONE)
```

<a id="sym-729996"></a>

## FRigVMByteCode::GetAllInstructionIndicesForCallPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1663 · prototype

```
UE_API TArray<int32> FRigVMByteCode::GetAllInstructionIndicesForCallPath(const FString & InCallPath,bool bStartsWith=false,bool bEndsWith=false) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727618)

Комментарий исходника

```
returns all found instruction indices for a given callpath
```

<a id="sym-729997"></a>

## FRigVMByteCode::GetFirstInstructionIndexForCallstack

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1666 · prototype

```
UE_API int32 FRigVMByteCode::GetFirstInstructionIndexForCallstack(const TArray<TWeakObjectPtr<UObject>> & InCallstack) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727619)

Комментарий исходника

```
returns the first hit instruction index for a given callpath (or INDEX_NONE)
```

<a id="sym-729998"></a>

## FRigVMByteCode::GetAllInstructionIndicesForCallstack

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1669 · prototype

```
UE_API const TArray<int32> & FRigVMByteCode::GetAllInstructionIndicesForCallstack(const TArray<TWeakObjectPtr<UObject>> & InCallstack) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727620)

Комментарий исходника

```
returns all found instruction indices for a given callpath
```

<a id="sym-729999"></a>

## FRigVMByteCode::GetCallstackForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1672 · prototype

```
UE_API const TArray<TWeakObjectPtr<UObject>> * FRigVMByteCode::GetCallstackForInstruction(int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727623)

Комментарий исходника

```
returns the callstack which was used to inject a given instruction
```

<a id="sym-730000"></a>

## FRigVMByteCode::GetCallstackHashForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1675 · prototype

```
UE_API uint32 FRigVMByteCode::GetCallstackHashForInstruction(int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727624)

Комментарий исходника

```
returns the callstack hash which was used to inject a given instruction
```

