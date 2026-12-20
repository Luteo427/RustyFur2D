# Записи 1566001–1567000

[По модулям](README.md) · [Предыдущий том](symbols-1566.md) · [Следующий том](symbols-1568.md)

<a id="sym-1566001"></a>

## FSlateInvalidationWidgetList::ProcessAttributeRegistrationInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 735 · function

```
void FSlateInvalidationWidgetList::ProcessAttributeRegistrationInvalidation(const InvalidationWidgetType & InvalidationWidget)
```

AST · строки 735–750

```
737 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
739 Объявляет — SWidget* WidgetPtr = InvalidationWidget.GetWidget();
740 Вызывает check(WidgetPtr)
742 Если (ShouldBeAddedToAttributeList(*WidgetPtr))
744   Вызывает Data[InvalidationWidget.Index.ArrayIndex].ElementIndexList_WidgetWithRegisteredSlateAttribute.InsertUnique(InvalidationWidget.Index.ElementIndex)
746 Иначе
748   Вызывает Data[InvalidationWidget.Index.ArrayIndex].ElementIndexList_WidgetWithRegisteredSlateAttribute.RemoveSingle(InvalidationWidget.Index.ElementIndex)
```

<a id="sym-1566002"></a>

## FSlateInvalidationWidgetList::ProcessVolatileUpdateInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 753 · function

```
void FSlateInvalidationWidgetList::ProcessVolatileUpdateInvalidation(InvalidationWidgetType & InvalidationWidget)
```

AST · строки 753–769

```
755 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
757 Объявляет — SWidget* WidgetPtr = InvalidationWidget.GetWidget();
758 Вызывает check(WidgetPtr)
760 Если (ShouldBeAddedToVolatileUpdateList(*WidgetPtr))
762   Вызывает Data[InvalidationWidget.Index.ArrayIndex].ElementIndexList_VolatileUpdateWidget.InsertUnique(InvalidationWidget.Index.ElementIndex)
764 Иначе
766   Вызывает Data[InvalidationWidget.Index.ArrayIndex].ElementIndexList_VolatileUpdateWidget.RemoveSingle(InvalidationWidget.Index.ElementIndex)
768 Записывает в InvalidationWidget.bIsVolatilePrepass значение WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePrepass)
```

<a id="sym-1566003"></a>

## InvalidationList::ForEachChildren

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 775 · function

```
void InvalidationList::ForEachChildren(TSlateInvalidationWidgetList & Self,const typename TSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget,FSlateInvalidationWidgetIndex WidgetIndex,Predicate InPredicate)
```

AST · строки 775–798

```
777 Операция — using SlateInvalidationWidgetType = std::conditional_t<std::is_const_v<TSlateInvalidationWidgetList>, const typename TSlateInvalidationWidgetList::InvalidationWidgetType, typename TSlateInvalidationWidgetList::InvalidationWidgetType>;
778 Если (InvalidationWidget.LeafMostChildIndex != WidgetIndex)
780   Объявляет — FSlateInvalidationWidgetIndex CurrentWidgetIndex = Self.IncrementIndex(WidgetIndex);
781   Цикл с условием — while (true)
783     Объявляет — SlateInvalidationWidgetType& CurrentInvalidationWidget = Self[CurrentWidgetIndex];
784     Вызывает InPredicate(CurrentInvalidationWidget)
785     Записывает в CurrentWidgetIndex значение CurrentInvalidationWidget.LeafMostChildIndex
786     Если (InvalidationWidget.LeafMostChildIndex == CurrentWidgetIndex)
788       Выходит из ближайшего цикла или switch — break;
790     Записывает в CurrentWidgetIndex значение Self.IncrementIndex(CurrentWidgetIndex)
791     Если (InvalidationWidget.LeafMostChildIndex == CurrentWidgetIndex)
793       Вызывает InPredicate(Self[CurrentWidgetIndex])
794       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1566004"></a>

## FSlateInvalidationWidgetList::Internal_FindChildren

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 802 · function

```
void FSlateInvalidationWidgetList::Internal_FindChildren(FSlateInvalidationWidgetIndex WidgetIndex,TArray<FFindChildrenElement,FConcurrentLinearArrayAllocator> & Widgets) const
```

AST · строки 802–810

```
804 Вызывает Widgets.Reserve(16)
805 Объявляет — const InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
806 Вызывает InvalidationList::ForEachChildren(*this, InvalidationWidget, WidgetIndex, [&Widgets](const InvalidationWidgetType& ChildWidget) { Widgets.Emplace(ChildWidget.GetWidget(), ChildWidget.Index); })
```

<a id="sym-1566005"></a>

## FSlateInvalidationWidgetList::Internal_FindChildren::__anon385eba3f0502

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 807 · function

```
FSlateInvalidationWidgetList::Internal_FindChildren::__anon385eba3f0502(const InvalidationWidgetType& ChildWidget)
```

Лямбда AST · строки 807–809

```
806 Захват лямбды — [&Widgets]
808 Вызывает Widgets.Emplace(ChildWidget.GetWidget(), ChildWidget.Index)
```

<a id="sym-1566006"></a>

## FSlateInvalidationWidgetList::IncrementIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 813 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::IncrementIndex(FSlateInvalidationWidgetIndex Index) const
```

AST · строки 813–828

```
815 Вызывает check(Data.IsValidIndex(Index.ArrayIndex))
816 Операция — ++Index.ElementIndex
817 Если (Index.ElementIndex >= Data[Index.ArrayIndex].ElementList.Num())
819   Если (Data[Index.ArrayIndex].NextArrayIndex == INDEX_NONE)
821     Возвращает FSlateInvalidationWidgetIndex::Invalid
823   Вызывает check(Data[Index.ArrayIndex].NextArrayIndex < FSlateInvalidationWidgetIndex::Invalid.ArrayIndex)
824   Записывает в Index.ArrayIndex значение (IndexType)Data[Index.ArrayIndex].NextArrayIndex
825   Записывает в Index.ElementIndex значение Data[Index.ArrayIndex].StartIndex
827 Возвращает Index
```

<a id="sym-1566007"></a>

## FSlateInvalidationWidgetList::DecrementIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 831 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::DecrementIndex(FSlateInvalidationWidgetIndex Index) const
```

AST · строки 831–850

```
833 Вызывает check(Data.IsValidIndex(Index.ArrayIndex))
834 Если (Index.ElementIndex == Data[Index.ArrayIndex].StartIndex)
836   Если (Data[Index.ArrayIndex].PreviousArrayIndex == INDEX_NONE)
838     Возвращает FSlateInvalidationWidgetIndex::Invalid
840   Вызывает check(Data[Index.ArrayIndex].PreviousArrayIndex < FSlateInvalidationWidgetIndex::Invalid.ArrayIndex)
841   Записывает в Index.ArrayIndex значение (IndexType)Data[Index.ArrayIndex].PreviousArrayIndex
842   Вызывает check(Data[Index.ArrayIndex].ElementList.Num() > 0)
843   Записывает в Index.ElementIndex значение (IndexType)(Data[Index.ArrayIndex].ElementList.Num() - 1)
845 Иначе
847   Операция — --Index.ElementIndex
849 Возвращает Index
```

<a id="sym-1566008"></a>

## FSlateInvalidationWidgetList::FindNextSibling

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 854 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FindNextSibling(FSlateInvalidationWidgetIndex WidgetIndex) const
```

AST · строки 854–868

```
856 Объявляет — FSlateInvalidationWidgetIndex Result = FSlateInvalidationWidgetIndex::Invalid;
857 Объявляет — const InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
858 Объявляет — const FSlateInvalidationWidgetIndex NextSiblingIndex = IncrementIndex(InvalidationWidget.LeafMostChildIndex);
859 Если (NextSiblingIndex != FSlateInvalidationWidgetIndex::Invalid)
861   Объявляет — const InvalidationWidgetType& NextSiblingInvalidationWidget = (*this)[NextSiblingIndex];
862   Если (NextSiblingInvalidationWidget.ParentIndex == InvalidationWidget.ParentIndex)
864     Записывает в Result значение NextSiblingIndex
867 Возвращает Result
```

<a id="sym-1566009"></a>

## FSlateInvalidationWidgetList::Empty

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 871 · function

```
void FSlateInvalidationWidgetList::Empty()
```

AST · строки 871–879

```
873 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
875 Вызывает Data.Empty()
876 Вызывает Root.Reset()
877 Записывает в FirstArrayIndex значение INDEX_NONE
878 Записывает в LastArrayIndex значение INDEX_NONE
```

<a id="sym-1566010"></a>

## FSlateInvalidationWidgetList::Reset

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 882 · function

```
void FSlateInvalidationWidgetList::Reset()
```

AST · строки 882–890

```
884 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
886 Вызывает Data.Reset()
887 Вызывает Root.Reset()
888 Записывает в FirstArrayIndex значение INDEX_NONE
889 Записывает в LastArrayIndex значение INDEX_NONE
```

<a id="sym-1566011"></a>

## FSlateInvalidationWidgetList::AddArrayNodeIfNeeded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 893 · function

```
FSlateInvalidationWidgetList::IndexType FSlateInvalidationWidgetList::AddArrayNodeIfNeeded(bool bReserveElementList)
```

AST · строки 893–925

```
895 Если (LastArrayIndex == INDEX_NONE || Data[LastArrayIndex].ElementList.Num() + 1 > WidgetListConfig.PreferedElementsNum)
897   Если (Data.Num() + 1 == FSlateInvalidationWidgetIndex::Invalid.ArrayIndex)
899     Вызывает ensureAlwaysMsgf(false, TEXT("The widget array is split more time that we support. Widget will not be updated properly. Try to increase Slate.InvalidationList.MaxArrayElements"))
900     Возвращает (IndexType)LastArrayIndex
903   Вызывает check(NumberOfLock == 0)
904   Объявляет — const int32 Index = Data.Add(FArrayNode());
905   Вызывает check(Index < std::numeric_limits<IndexType>::max())
906   Если (bReserveElementList)
908     Вызывает Data[Index].ElementList.Reserve(WidgetListConfig.PreferedElementsNum)
911   Если (LastArrayIndex != INDEX_NONE)
913     Записывает в Data[LastArrayIndex].NextArrayIndex значение Index
914     Записывает в Data[Index].SortOrder значение Data[LastArrayIndex].SortOrder + WidgetListConfig.SortOrderPaddingBetweenArray
916   Записывает в Data[Index].PreviousArrayIndex значение LastArrayIndex
918   Записывает в LastArrayIndex значение Index
919   Если (FirstArrayIndex == INDEX_NONE)
921     Записывает в FirstArrayIndex значение LastArrayIndex
924 Возвращает (IndexType)LastArrayIndex
```

<a id="sym-1566012"></a>

## FSlateInvalidationWidgetList::InsertArrayNodeIfNeeded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 928 · function

```
FSlateInvalidationWidgetList::IndexType FSlateInvalidationWidgetList::InsertArrayNodeIfNeeded(IndexType AfterArrayIndex,bool bReserveElementList)
```

AST · строки 928–939

```
930 Если (AfterArrayIndex == FSlateInvalidationWidgetIndex::Invalid.ArrayIndex)
932   Возвращает AddArrayNodeIfNeeded(bReserveElementList)
934 Иначе
934   Если (Data[AfterArrayIndex].ElementList.Num() + 1 > WidgetListConfig.PreferedElementsNum)
936     Возвращает InsertDataNodeAfter(AfterArrayIndex, bReserveElementList)
938 Возвращает AfterArrayIndex
```

<a id="sym-1566013"></a>

## FSlateInvalidationWidgetList::RebuildOrderIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 942 · function

```
void FSlateInvalidationWidgetList::RebuildOrderIndex(IndexType StartFrom)
```

AST · строки 942–1051

```
944 Вызывает check(StartFrom != INDEX_NONE)
945 Вызывает check(WidgetListConfig.PreferedElementsNum < WidgetListConfig.MaxPreferedElementsNum)
947 Объявляет — FSlateInvalidationWidgetList* Self = this;
948 Объявляет — auto SetValue = [Self](IndexType ArrayIndex, int32 NewSortOrder) { check(Self->NumberOfLock == 0); ElementListType& ElementList = Self->Data[ArrayIndex].ElementList; int32 ElementIndex = Self->Data[ArrayIndex].StartIndex; const int32 PreviousSortOrder = Self->Data[ArrayIndex].SortOrder; if (ElementIndex < ElementList.Num()) { const FSlateInvalidationWidgetIndex FirstWidgetIndex = { ArrayIndex, (IndexType)ElementIndex }; const FSlateInvalidationWidgetIndex LastWidgetIndex = { ArrayIndex, (IndexType)(ElementIndex + ElementList.Num() - 1) }; const FIndexRange ResortRange = { *Self, FirstWidgetIndex, LastWidgetIndex }; Self->Data[ArrayIndex].SortOrder = NewSortOrder; if (Self->CurrentInvalidationCallback) { const IProcessChildOrderInvalidationCallback::FReSortOperation SortOperation { ResortRange }; Self->CurrentInvalidationCallback->ProxiesPreResort(SortOperation); } for (; ElementIndex < ElementList.Num(); ++ElementIndex) { FSlateInvalidationWidgetIndex WidgetIndex = { ArrayIndex, (IndexType)ElementIndex }; FSlateInvalidationWidgetSortOrder SortOrder = { *Self, WidgetIndex }; if (ElementList[ElementIndex].GetWidget()) { ElementList[ElementIndex].GetWidget()->SetFastPathSortOrder(SortOrder); } } if (Self->CurrentInvalidationCallback) { Self->CurrentInvalidationCallback->ProxiesPostResort(); } } else { Self->Data[ArrayIndex].SortOrder = NewSortOrder; } };
990 Вызывает checkf(WidgetListConfig.PreferedElementsNum <= WidgetListConfig.SortOrderPaddingBetweenArray, TEXT("It should have been confirmed at initialization."))
991 Цикл — for (int32 CurrentIndex = StartFrom; CurrentIndex != INDEX_NONE; CurrentIndex = Data[CurrentIndex].NextArrayIndex)
993   Объявляет — const int32 PreviousIndex = Data[CurrentIndex].PreviousArrayIndex;
994   Объявляет — const int32 NextIndex = Data[CurrentIndex].NextArrayIndex;
996   Если (PreviousIndex == INDEX_NONE)
998     Вызывает SetValue((IndexType)CurrentIndex, 0)
1000   Иначе
1000     Если (NextIndex == INDEX_NONE)
1002       Объявляет — const int32 PreviousMaxSortOrder = Data[PreviousIndex].SortOrder + WidgetListConfig.PreferedElementsNum;
1003       Объявляет — const int32 CurrentSortOrder = Data[CurrentIndex].SortOrder;
1004       Если (CurrentSortOrder < PreviousMaxSortOrder)
1006         Объявляет — const int32 NewSortOrder = Data[PreviousIndex].SortOrder + WidgetListConfig.SortOrderPaddingBetweenArray;
1007         Вызывает SetValue((IndexType)CurrentIndex, NewSortOrder)
1009       Выходит из ближайшего цикла или switch — break;
1011     Иначе
1013       Объявляет — const int32 PreviousMinSortOrder = Data[PreviousIndex].SortOrder;
1014       Объявляет — const int32 PreviousMaxSortOrder = Data[PreviousIndex].SortOrder + WidgetListConfig.PreferedElementsNum;
1015       Объявляет — const int32 NextMinSortOrder = Data[NextIndex].SortOrder;
1016       Объявляет — const int32 CurrentSortOrder = Data[CurrentIndex].SortOrder;
1019       Если (PreviousMaxSortOrder < CurrentSortOrder && CurrentSortOrder + WidgetListConfig.PreferedElementsNum < NextMinSortOrder)
1021         Выходит из ближайшего цикла или switch — break;
1024       Иначе
1024         Если (PreviousMinSortOrder + WidgetListConfig.SortOrderPaddingBetweenArray < NextMinSortOrder)
1026           Объявляет — const int32 NewSortOrder = PreviousMinSortOrder + WidgetListConfig.SortOrderPaddingBetweenArray;
1027           Вызывает SetValue((IndexType)CurrentIndex, NewSortOrder)
1030         Иначе
1030           Если (NextMinSortOrder > PreviousMaxSortOrder && NextMinSortOrder - PreviousMaxSortOrder >= WidgetListConfig.PreferedElementsNum)
1034             Объявляет — const int32 NumSpacesAvailable = (NextMinSortOrder - PreviousMaxSortOrder) / WidgetListConfig.PreferedElementsNum;
1035             Объявляет — const int32 NewCurrentOrderIndex = PreviousMaxSortOrder + (WidgetListConfig.PreferedElementsNum * (NumSpacesAvailable/2));
1036             Вызывает check(PreviousMaxSortOrder <= NewCurrentOrderIndex && NewCurrentOrderIndex + WidgetListConfig.PreferedElementsNum <= NextMinSortOrder)
1037             Объявляет — const int32 NewSortOrder = NewCurrentOrderIndex;
1038             Вызывает SetValue((IndexType)CurrentIndex, NewSortOrder)
1041           Иначе
1043             Объявляет — const int32 NewSortOrder = PreviousMaxSortOrder + FMath::Min(WidgetListConfig.PreferedElementsNum * 2, WidgetListConfig.SortOrderPaddingBetweenArray);
1044             Вызывает SetValue((IndexType)CurrentIndex, NewSortOrder)
1047   Вызывает ensureMsgf(Data[CurrentIndex].SortOrder <= WidgetListConfig.MaxSortOrderPaddingBetweenArray , TEXT("The order index '%d' is too big to be contained inside the WidgetSortIndex. The Widget order will not be valid.") , Data[CurrentIndex].SortOrder)
```

<a id="sym-1566014"></a>

## FSlateInvalidationWidgetList::RebuildOrderIndex::__anon385eba3f0602

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 949 · function

```
FSlateInvalidationWidgetList::RebuildOrderIndex::__anon385eba3f0602(IndexType ArrayIndex, int32 NewSortOrder)
```

Лямбда AST · строки 949–988

```
948 Захват лямбды — [Self]
950 Вызывает check(Self->NumberOfLock == 0)
951 Объявляет — ElementListType& ElementList = Self->Data[ArrayIndex].ElementList;
952 Объявляет — int32 ElementIndex = Self->Data[ArrayIndex].StartIndex;
953 Объявляет — const int32 PreviousSortOrder = Self->Data[ArrayIndex].SortOrder;
954 Если (ElementIndex < ElementList.Num())
956   Объявляет — const FSlateInvalidationWidgetIndex FirstWidgetIndex = { ArrayIndex, (IndexType)ElementIndex };
957   Объявляет — const FSlateInvalidationWidgetIndex LastWidgetIndex = { ArrayIndex, (IndexType)(ElementIndex + ElementList.Num() - 1) };
958   Объявляет — const FIndexRange ResortRange = { *Self, FirstWidgetIndex, LastWidgetIndex };
960   Записывает в Self->Data[ArrayIndex].SortOrder значение NewSortOrder
962   Если (Self->CurrentInvalidationCallback)
964     Объявляет — const IProcessChildOrderInvalidationCallback::FReSortOperation SortOperation { ResortRange };
965     Вызывает Self->CurrentInvalidationCallback->ProxiesPreResort(SortOperation)
969   Цикл — for (; ElementIndex < ElementList.Num(); ++ElementIndex)
971     Объявляет — FSlateInvalidationWidgetIndex WidgetIndex = { ArrayIndex, (IndexType)ElementIndex };
972     Объявляет — FSlateInvalidationWidgetSortOrder SortOrder = { *Self, WidgetIndex };
973     Если (ElementList[ElementIndex].GetWidget())
975       Вызывает ElementList[ElementIndex].GetWidget()->SetFastPathSortOrder(SortOrder)
979   Если (Self->CurrentInvalidationCallback)
981     Вызывает Self->CurrentInvalidationCallback->ProxiesPostResort()
984 Иначе
986   Записывает в Self->Data[ArrayIndex].SortOrder значение NewSortOrder
```

<a id="sym-1566015"></a>

## FSlateInvalidationWidgetList::InsertDataNodeAfter

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1054 · function

```
FSlateInvalidationWidgetList::IndexType FSlateInvalidationWidgetList::InsertDataNodeAfter(IndexType AfterIndex,bool bReserveElementList)
```

AST · строки 1054–1109

```
1056 Если (FirstArrayIndex == INDEX_NONE)
1058   Вызывает check(AfterIndex == INDEX_NONE)
1059   Вызывает check(LastArrayIndex == INDEX_NONE)
1060   Объявляет — const IndexType NewLastArrayIndex = AddArrayNodeIfNeeded(bReserveElementList);
1061   Вызывает check(NewLastArrayIndex == LastArrayIndex)
1062   Возвращает NewLastArrayIndex
1064 Иначе
1066   Вызывает check(NumberOfLock == 0)
1067   Вызывает check(AfterIndex != INDEX_NONE)
1069   Если (Data.Num() + 1 == FSlateInvalidationWidgetIndex::Invalid.ArrayIndex)
1071     Вызывает ensureAlwaysMsgf(false, TEXT("The widget array is split more time that we support. Widget will not be updated properly. Try to increase Slate.InvalidationList.MaxArrayElements"))
1072     Возвращает (IndexType)LastArrayIndex
1075   Объявляет — const int32 NewIndex = Data.Add(FArrayNode());
1076   Вызывает check(NewIndex < std::numeric_limits<IndexType>::max())
1077   Если (bReserveElementList)
1079     Вызывает Data[NewIndex].ElementList.Reserve(WidgetListConfig.PreferedElementsNum)
1082   Объявляет — FArrayNode& AfterArrayNode = Data[AfterIndex];
1083   Если (AfterArrayNode.NextArrayIndex != INDEX_NONE)
1085     Записывает в Data[AfterArrayNode.NextArrayIndex].PreviousArrayIndex значение NewIndex
1086     Записывает в Data[NewIndex].NextArrayIndex значение AfterArrayNode.NextArrayIndex
1088     Записывает в AfterArrayNode.NextArrayIndex значение NewIndex
1089     Записывает в Data[NewIndex].PreviousArrayIndex значение AfterIndex
1091     Если (LastArrayIndex == AfterIndex)
1093       Записывает в LastArrayIndex значение NewIndex
1096     Вызывает RebuildOrderIndex((IndexType)NewIndex)
1098   Иначе
1100     Вызывает check(LastArrayIndex == AfterIndex)
1101     Записывает в LastArrayIndex значение NewIndex
1102     Записывает в Data[NewIndex].PreviousArrayIndex значение AfterIndex
1103     Записывает в Data[AfterIndex].NextArrayIndex значение NewIndex
1104     Записывает в Data[NewIndex].SortOrder значение Data[AfterIndex].SortOrder + WidgetListConfig.SortOrderPaddingBetweenArray
1107   Возвращает (IndexType)NewIndex
```

<a id="sym-1566016"></a>

## FSlateInvalidationWidgetList::RemoveDataNode

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1112 · function

```
void FSlateInvalidationWidgetList::RemoveDataNode(IndexType Index)
```

AST · строки 1112–1153

```
1114 Вызывает check(NumberOfLock == 0)
1115 Вызывает check(Index != INDEX_NONE && Index != std::numeric_limits<IndexType>::max())
1116 Объявляет — FArrayNode& ArrayNode = Data[Index];
1117 Если (ArrayNode.PreviousArrayIndex != INDEX_NONE)
1119   Записывает в Data[ArrayNode.PreviousArrayIndex].NextArrayIndex значение ArrayNode.NextArrayIndex
1121 Иначе
1123   Записывает в FirstArrayIndex значение ArrayNode.NextArrayIndex
1126 Если (ArrayNode.NextArrayIndex != INDEX_NONE)
1128   Записывает в Data[ArrayNode.NextArrayIndex].PreviousArrayIndex значение ArrayNode.PreviousArrayIndex
1130 Иначе
1132   Записывает в LastArrayIndex значение ArrayNode.PreviousArrayIndex
1134 Вызывает ArrayNode.ElementList.Empty()
1135 Вызывает ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.Empty()
1136 Вызывает ArrayNode.ElementIndexList_VolatileUpdateWidget.Empty()
1137 Вызывает Data.RemoveAt(Index)
1143 Вызывает check(FirstArrayIndex != Index)
1144 Вызывает check(LastArrayIndex != Index)
1145 Если (Data.Num() == 0)
1147   Вызывает check(LastArrayIndex == INDEX_NONE && FirstArrayIndex == INDEX_NONE)
1149 Иначе
1151   Вызывает check(FirstArrayIndex != INDEX_NONE && LastArrayIndex != INDEX_NONE)
```

<a id="sym-1566017"></a>

## FSlateInvalidationWidgetList::UpdateParentLeafIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1156 · function

```
void FSlateInvalidationWidgetList::UpdateParentLeafIndex(const InvalidationWidgetType & NewInvalidationWidget,FSlateInvalidationWidgetIndex OldWidgetIndex,FSlateInvalidationWidgetIndex NewWidgetIndex)
```

AST · строки 1156–1170

```
1158 Если (NewInvalidationWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1160   Объявляет — InvalidationWidgetType* ParentInvalidationWidget = &(*this)[NewInvalidationWidget.ParentIndex];
1161   Цикл с условием — while (ParentInvalidationWidget->LeafMostChildIndex == OldWidgetIndex)
1163     Записывает в ParentInvalidationWidget->LeafMostChildIndex значение NewWidgetIndex
1164     Если (ParentInvalidationWidget->ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1166       Записывает в ParentInvalidationWidget значение &(*this)[ParentInvalidationWidget->ParentIndex]
```

<a id="sym-1566018"></a>

## FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1179 · function

```
void FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent(const FIndexRange Range)
```

AST · строки 1179–1335

```
1187 Объявляет — const InvalidationWidgetType& InvalidationWidgetStart = (*this)[Range.GetInclusiveMinWidgetIndex()];
1188 Объявляет — const InvalidationWidgetType& InvalidationWidgetEnd = (*this)[Range.GetInclusiveMaxWidgetIndex()];
1191 Если (InvalidationWidgetStart.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1194   Объявляет — const InvalidationWidgetType& InvalidationWidgetParentStart = (*this)[InvalidationWidgetStart.ParentIndex];
1195   Если (Range.Include(FSlateInvalidationWidgetSortOrder{ *this, InvalidationWidgetParentStart.LeafMostChildIndex }))
1198     Вызывает check(Range.Include(FSlateInvalidationWidgetSortOrder{ *this, (*this)[InvalidationWidgetEnd.ParentIndex].LeafMostChildIndex }))
1199     Объявляет — const FSlateInvalidationWidgetIndex PreviousWidget = DecrementIndex(Range.GetInclusiveMinWidgetIndex());
1200     Вызывает UpdateParentLeafIndex(InvalidationWidgetStart, InvalidationWidgetParentStart.LeafMostChildIndex, PreviousWidget)
1214 Объявляет — const int32 NumberElementLeft = Data[Range.GetInclusiveMaxWidgetIndex().ArrayIndex].ElementList.Num() //- Data[Range.GetInclusiveMax().ArrayIndex].StartIndex - Range.GetInclusiveMaxWidgetIndex().ElementIndex - 1;
1218 Объявляет — const bool bRangeIsInSameElementArray = Range.GetInclusiveMinWidgetIndex().ArrayIndex == Range.GetInclusiveMaxWidgetIndex().ArrayIndex;
1219 Объявляет — const bool bShouldCutArray = NumberElementLeft < WidgetListConfig.NumberElementsLeftBeforeSplitting || (bRangeIsInSameElementArray && Data[Range.GetInclusiveMinWidgetIndex().ArrayIndex].StartIndex != Range.GetInclusiveMinWidgetIndex().ElementIndex);
1221 Если (bShouldCutArray)
1223   Вызывает Internal_CutArray(Range.GetInclusiveMaxWidgetIndex())
1228 Объявляет — FSlateInvalidationWidgetList* Self = this;
1229 Объявляет — auto ResetInvalidationWidgetHandle = [Self](IndexType ArrayIndex, int32 StartIndex, int32 Num) { for (int32 ElementIndex = StartIndex; ElementIndex < Num; ++ElementIndex) { InvalidationWidgetType& InvalidationWidget = Self->Data[ArrayIndex].ElementList[ElementIndex]; if (SWidget* Widget = InvalidationWidget.GetWidget()) { Widget->SetFastPathProxyHandle(FWidgetProxyHandle()); } } };
1240 Объявляет — auto ResetInvalidationWidget = [Self](IndexType ArrayIndex, IndexType StartIndex, int32 Num) { if (Num > 0) { FArrayNode& ArrayNode = Self->Data[ArrayIndex]; ElementListType& ResetElementList = ArrayNode.ElementList; for (int32 ElementIndex = StartIndex; ElementIndex < Num; ++ElementIndex) { InvalidationWidgetType& InvalidationWidget = ResetElementList[ElementIndex]; if (SWidget* Widget = InvalidationWidget.GetWidget()) { Widget->SetFastPathProxyHandle(FWidgetProxyHandle()); } InvalidationWidget.ResetWidget(); } ArrayNode.RemoveElementIndexBetweenOrEqualThan(StartIndex, (IndexType)(StartIndex + Num - 1)); } };
1259 Объявляет — auto RemoveDataNodeIfNeeded = [Self](IndexType ArrayIndex) -> bool { if (Self->Data[ArrayIndex].StartIndex >= Self->Data[ArrayIndex].ElementList.Num()) { Self->RemoveDataNode(ArrayIndex); return true; } return false; };
1270 Если (!bRangeIsInSameElementArray)
1272   Объявляет — const IndexType BeginArrayIndex = (IndexType)Data[Range.GetInclusiveMinWidgetIndex().ArrayIndex].NextArrayIndex;
1273   Объявляет — const IndexType EndArrayIndex = Range.GetInclusiveMaxWidgetIndex().ArrayIndex;
1275   Объявляет — IndexType CurrentArrayIndex = BeginArrayIndex;
1276   Цикл с условием — while (CurrentArrayIndex != EndArrayIndex)
1278     Вызывает ResetInvalidationWidgetHandle(CurrentArrayIndex, Data[CurrentArrayIndex].StartIndex, Data[CurrentArrayIndex].ElementList.Num())
1279     Объявляет — IndexType NextToRemove = (IndexType)Data[CurrentArrayIndex].NextArrayIndex;
1280     Вызывает RemoveDataNode(CurrentArrayIndex)
1281     Записывает в CurrentArrayIndex значение NextToRemove
1286 Если (bShouldCutArray && !bRangeIsInSameElementArray)
1289   Вызывает ResetInvalidationWidgetHandle(Range.GetInclusiveMaxWidgetIndex().ArrayIndex, Data[Range.GetInclusiveMaxWidgetIndex().ArrayIndex].StartIndex, Range.GetInclusiveMaxWidgetIndex().ElementIndex + 1)
1290   Вызывает RemoveDataNode(Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
1292 Иначе
1292   Если (!bRangeIsInSameElementArray)
1295     Вызывает check(Range.GetInclusiveMinWidgetIndex().ArrayIndex != Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
1297     Вызывает ResetInvalidationWidget(Range.GetInclusiveMaxWidgetIndex().ArrayIndex, Data[Range.GetInclusiveMaxWidgetIndex().ArrayIndex].StartIndex, Range.GetInclusiveMaxWidgetIndex().ElementIndex + 1)
1298     Записывает в Data[Range.GetInclusiveMaxWidgetIndex().ArrayIndex].StartIndex значение Range.GetInclusiveMaxWidgetIndex().ElementIndex + 1
1299     Вызывает RemoveDataNodeIfNeeded(Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
1303 Если (bShouldCutArray || !bRangeIsInSameElementArray)
1306   Объявляет — FArrayNode& ArrayNode = Data[Range.GetInclusiveMinWidgetIndex().ArrayIndex];
1307   Объявляет — ElementListType& RemoveElementList = ArrayNode.ElementList;
1308   Если (bRangeIsInSameElementArray)
1310     Вызывает ResetInvalidationWidgetHandle(Range.GetInclusiveMinWidgetIndex().ArrayIndex, Range.GetInclusiveMinWidgetIndex().ElementIndex, Range.GetInclusiveMaxWidgetIndex().ElementIndex)
1312   Иначе
1314     Вызывает ResetInvalidationWidgetHandle(Range.GetInclusiveMinWidgetIndex().ArrayIndex, Range.GetInclusiveMinWidgetIndex().ElementIndex, RemoveElementList.Num())
1317   Объявляет — const IndexType RemoveArrayAt = Range.GetInclusiveMinWidgetIndex().ElementIndex;
1318   Вызывает RemoveElementList.RemoveAt(RemoveArrayAt, RemoveElementList.Num() - RemoveArrayAt, EAllowShrinking::Yes)
1319   Если (!RemoveDataNodeIfNeeded(Range.GetInclusiveMinWidgetIndex().ArrayIndex))
1321     Вызывает ArrayNode.RemoveElementIndexBiggerOrEqualThan(RemoveArrayAt)
1324 Иначе
1327   Вызывает check(Range.GetInclusiveMinWidgetIndex().ArrayIndex == Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
1328   Вызывает check(Range.GetInclusiveMinWidgetIndex().ElementIndex == Data[Range.GetInclusiveMinWidgetIndex().ArrayIndex].StartIndex)
1330   Вызывает ResetInvalidationWidget(Range.GetInclusiveMinWidgetIndex().ArrayIndex, Range.GetInclusiveMinWidgetIndex().ElementIndex, Range.GetInclusiveMaxWidgetIndex().ElementIndex + 1)
1331   Записывает в Data[Range.GetInclusiveMinWidgetIndex().ArrayIndex].StartIndex значение Range.GetInclusiveMaxWidgetIndex().ElementIndex + 1
1332   Вызывает RemoveDataNodeIfNeeded(Range.GetInclusiveMinWidgetIndex().ArrayIndex)
```

<a id="sym-1566019"></a>

## FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0702

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1230 · function

```
FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0702(IndexType ArrayIndex, int32 StartIndex, int32 Num)
```

Лямбда AST · строки 1230–1239

```
1229 Захват лямбды — [Self]
1231 Цикл — for (int32 ElementIndex = StartIndex; ElementIndex < Num; ++ElementIndex)
1233   Объявляет — InvalidationWidgetType& InvalidationWidget = Self->Data[ArrayIndex].ElementList[ElementIndex];
1234   Если (SWidget* Widget = InvalidationWidget.GetWidget())
1236     Вызывает Widget->SetFastPathProxyHandle(FWidgetProxyHandle())
```

<a id="sym-1566020"></a>

## FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0802

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1241 · function

```
FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0802(IndexType ArrayIndex, IndexType StartIndex, int32 Num)
```

Лямбда AST · строки 1241–1257

```
1240 Захват лямбды — [Self]
1242 Если (Num > 0)
1244   Объявляет — FArrayNode& ArrayNode = Self->Data[ArrayIndex];
1245   Объявляет — ElementListType& ResetElementList = ArrayNode.ElementList;
1246   Цикл — for (int32 ElementIndex = StartIndex; ElementIndex < Num; ++ElementIndex)
1248     Объявляет — InvalidationWidgetType& InvalidationWidget = ResetElementList[ElementIndex];
1249     Если (SWidget* Widget = InvalidationWidget.GetWidget())
1251       Вызывает Widget->SetFastPathProxyHandle(FWidgetProxyHandle())
1253     Вызывает InvalidationWidget.ResetWidget()
1255   Вызывает ArrayNode.RemoveElementIndexBetweenOrEqualThan(StartIndex, (IndexType)(StartIndex + Num - 1))
```

<a id="sym-1566021"></a>

## FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0902

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1260 · function

```
bool FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent::__anon385eba3f0902(IndexType ArrayIndex)
```

Лямбда AST · строки 1260–1267

```
1259 Захват лямбды — [Self]
1261 Если (Self->Data[ArrayIndex].StartIndex >= Self->Data[ArrayIndex].ElementList.Num())
1263   Вызывает Self->RemoveDataNode(ArrayIndex)
1264   Возвращает true
1266 Возвращает false
```

<a id="sym-1566022"></a>

## FSlateInvalidationWidgetList::CutArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1338 · function

```
FSlateInvalidationWidgetList::FCutResult FSlateInvalidationWidgetList::CutArray(const FSlateInvalidationWidgetIndex WhereToCut)
```

AST · строки 1338–1359

```
1340 Объявляет — FCutResult CutResult = Internal_CutArray(WhereToCut);
1343 Если (CutResult.OldElementIndexStart != INDEX_NONE)
1345   Объявляет — FArrayNode& ArrayNode = Data[WhereToCut.ArrayIndex];
1346   Объявляет — ElementListType& RemoveElementList = Data[WhereToCut.ArrayIndex].ElementList;
1347   Вызывает RemoveElementList.RemoveAt(CutResult.OldElementIndexStart, RemoveElementList.Num() - CutResult.OldElementIndexStart, EAllowShrinking::Yes)
1348   Если (RemoveElementList.Num() == 0)
1350     Вызывает RemoveDataNode(WhereToCut.ArrayIndex)
1352   Иначе
1354     Вызывает ArrayNode.RemoveElementIndexBiggerOrEqualThan((IndexType)CutResult.OldElementIndexStart)
1358 Возвращает CutResult
```

<a id="sym-1566023"></a>

## FSlateInvalidationWidgetList::Internal_CutArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1362 · function

```
FSlateInvalidationWidgetList::FCutResult FSlateInvalidationWidgetList::Internal_CutArray(const FSlateInvalidationWidgetIndex WhereToCut)
```

AST · строки 1362–1495

```
1364 Объявляет — FCutResult Result;
1366 Объявляет — FIndexRange ProxiesReIndexed;
1368 Объявляет — FSlateInvalidationWidgetIndex ReIndexTarget = FSlateInvalidationWidgetIndex::Invalid;
1372 Если (WhereToCut.ElementIndex < Data[WhereToCut.ArrayIndex].ElementList.Num() - 1)
1374   Вызывает check(NumberOfLock == 0)
1377   Объявляет — const IndexType OldArrayIndex = WhereToCut.ArrayIndex;
1378   Объявляет — const IndexType OldElementIndexStart = WhereToCut.ElementIndex + 1;
1379   Объявляет — const IndexType OldElementIndexEnd = (IndexType)Data[WhereToCut.ArrayIndex].ElementList.Num();
1380   Объявляет — const IndexType NewArrayIndex = InsertDataNodeAfter(OldArrayIndex, false);
1381   Объявляет — const int32 NewExpectedElementArraySize = OldElementIndexEnd - OldElementIndexStart;
1382   Вызывает Data[NewArrayIndex].ElementList.Reserve(NewExpectedElementArraySize)
1384   Объявляет — const FIndexRange OldRange = { *this, FSlateInvalidationWidgetIndex{ OldArrayIndex, OldElementIndexStart }, FSlateInvalidationWidgetIndex{ OldArrayIndex, (IndexType)(OldElementIndexEnd - 1) } };
1386   Объявляет — auto OldToNewIndex = [NewArrayIndex, OldElementIndexStart](FSlateInvalidationWidgetIndex OldIndex) -> FSlateInvalidationWidgetIndex { const IndexType NewElementIndex = OldIndex.ElementIndex - OldElementIndexStart; const FSlateInvalidationWidgetIndex NewWidgetIndex = { NewArrayIndex, NewElementIndex }; return NewWidgetIndex; };
1393   Если (OldElementIndexStart < OldElementIndexEnd)
1395     Объявляет — FSlateInvalidationWidgetIndex ResultStart = { OldArrayIndex, OldElementIndexStart };
1396     Объявляет — FSlateInvalidationWidgetIndex ResultEnd = { OldArrayIndex, (IndexType)(OldElementIndexEnd - 1) };
1397     Записывает в ProxiesReIndexed значение FIndexRange{ *this, ResultStart , ResultEnd }
1400   Записывает в Result.OldElementIndexStart значение OldElementIndexStart
1403   Цикл — for (IndexType OldElementIndex = OldElementIndexStart; OldElementIndex < OldElementIndexEnd; ++OldElementIndex)
1405     Объявляет — const FSlateInvalidationWidgetIndex MoveWidgetIndex = { OldArrayIndex, OldElementIndex };
1406     Объявляет — const IndexType NewElementIndex = (IndexType)Data[NewArrayIndex].ElementList.Add(MoveTemp((*this)[MoveWidgetIndex]));
1407     Вызывает (*this)[MoveWidgetIndex].ResetWidget()
1408     Объявляет — const FSlateInvalidationWidgetIndex NewWidgetIndex = { NewArrayIndex, NewElementIndex };
1409     Вызывает check(OldToNewIndex(MoveWidgetIndex) == NewWidgetIndex)
1410     Объявляет — InvalidationWidgetType& NewInvalidationWidget = (*this)[NewWidgetIndex];
1412     Если (ReIndexTarget == FSlateInvalidationWidgetIndex::Invalid)
1414       Записывает в ReIndexTarget значение NewWidgetIndex
1418     Записывает в NewInvalidationWidget.Index значение NewWidgetIndex
1422     Если (OldRange.Include(FSlateInvalidationWidgetSortOrder{ *this, NewInvalidationWidget.ParentIndex }))
1424       Записывает в NewInvalidationWidget.ParentIndex значение OldToNewIndex(NewInvalidationWidget.ParentIndex)
1430     Если (OldRange.Include(FSlateInvalidationWidgetSortOrder{ *this, NewInvalidationWidget.LeafMostChildIndex }))
1432       Записывает в NewInvalidationWidget.LeafMostChildIndex значение OldToNewIndex(NewInvalidationWidget.LeafMostChildIndex)
1434     Вызывает check(NewInvalidationWidget.LeafMostChildIndex != FSlateInvalidationWidgetIndex::Invalid)
1439     Объявляет — InvalidationWidgetType* ParentInvalidationWidget = &(*this)[NewInvalidationWidget.ParentIndex];
1441     Цикл с условием — while (OldRange.Include(FSlateInvalidationWidgetSortOrder{ *this, ParentInvalidationWidget->LeafMostChildIndex }))
1443       Записывает в ParentInvalidationWidget->LeafMostChildIndex значение OldToNewIndex(ParentInvalidationWidget->LeafMostChildIndex)
1444       Если (ParentInvalidationWidget->ParentIndex == FSlateInvalidationWidgetIndex::Invalid)
1446         Выходит из ближайшего цикла или switch — break;
1448       Записывает в ParentInvalidationWidget значение &(*this)[ParentInvalidationWidget->ParentIndex]
1453     Если (SWidget* Widget = NewInvalidationWidget.GetWidget())
1455       Объявляет — FSlateInvalidationWidgetSortOrder SortIndex = { *this, NewWidgetIndex };
1456       Вызывает Widget->SetFastPathProxyHandle(FWidgetProxyHandle{ Owner, NewWidgetIndex, SortIndex })
1459       Если (ShouldBeAddedToAttributeList(*Widget))
1461         Вызывает Data[NewArrayIndex].ElementIndexList_WidgetWithRegisteredSlateAttribute.AddUnsorted(NewElementIndex)
1462         Вызывает EnumRemoveFlags(NewInvalidationWidget.CurrentInvalidateReason, EInvalidateWidgetReason::AttributeRegistration)
1464       Если (ShouldBeAddedToVolatileUpdateList(*Widget))
1466         Вызывает Data[NewArrayIndex].ElementIndexList_VolatileUpdateWidget.AddUnsorted(NewElementIndex)
1472   Вызывает check(Data[NewArrayIndex].ElementList.Num() == NewExpectedElementArraySize)
1473   Вызывает check(Data[NewArrayIndex].StartIndex == 0)
1474   Цикл — for (IndexType NewElementIndex = 0; NewElementIndex < NewExpectedElementArraySize; ++NewElementIndex)
1476     Объявляет — const FSlateInvalidationWidgetIndex NewWidgetIndex = { NewArrayIndex, NewElementIndex };
1477     Объявляет — InvalidationWidgetType& NewInvalidationWidget = (*this)[NewWidgetIndex];
1480     Вызывает check(NewInvalidationWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1481     Вызывает InvalidationList::ForEachChildren(*this, NewInvalidationWidget, NewWidgetIndex, [NewWidgetIndex](InvalidationWidgetType& NewChildInvalidationWidget) { NewChildInvalidationWidget.ParentIndex = NewWidgetIndex; })
1488 Если (CurrentInvalidationCallback && ProxiesReIndexed.IsValid())
1490   Объявляет — IProcessChildOrderInvalidationCallback::FReIndexOperation Operation{ ProxiesReIndexed, ReIndexTarget };
1491   Вызывает CurrentInvalidationCallback->ProxiesReIndexed(Operation)
1494 Возвращает Result
```

<a id="sym-1566024"></a>

## FSlateInvalidationWidgetList::Internal_CutArray::__anon385eba3f0a02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1387 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::Internal_CutArray::__anon385eba3f0a02(FSlateInvalidationWidgetIndex OldIndex)
```

Лямбда AST · строки 1387–1391

```
1386 Захват лямбды — [NewArrayIndex, OldElementIndexStart]
1388 Объявляет — const IndexType NewElementIndex = OldIndex.ElementIndex - OldElementIndexStart;
1389 Объявляет — const FSlateInvalidationWidgetIndex NewWidgetIndex = { NewArrayIndex, NewElementIndex };
1390 Возвращает NewWidgetIndex
```

<a id="sym-1566025"></a>

## FSlateInvalidationWidgetList::Internal_CutArray::__anon385eba3f0b02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1482 · function

```
FSlateInvalidationWidgetList::Internal_CutArray::__anon385eba3f0b02(InvalidationWidgetType& NewChildInvalidationWidget)
```

Лямбда AST · строки 1482–1484

```
1481 Захват лямбды — [NewWidgetIndex]
1483 Записывает в NewChildInvalidationWidget.ParentIndex значение NewWidgetIndex
```

<a id="sym-1566026"></a>

## FSlateInvalidationWidgetList::FindWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1498 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FindWidget(const SWidget & WidgetToFind) const
```

AST · строки 1498–1509

```
1500 Объявляет — const SWidget* WidgetToFindPtr = &WidgetToFind;
1501 Цикл — for (FSlateInvalidationWidgetIndex Index = FirstIndex(); Index != FSlateInvalidationWidgetIndex::Invalid; Index = IncrementIndex(Index))
1503   Если (WidgetToFindPtr == (*this)[Index].GetWidget())
1505     Возвращает Index
1508 Возвращает FSlateInvalidationWidgetIndex::Invalid
```

<a id="sym-1566027"></a>

## FSlateInvalidationWidgetList::RemoveWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1512 · function

```
void FSlateInvalidationWidgetList::RemoveWidget(const FSlateInvalidationWidgetIndex WidgetIndex)
```

AST · строки 1512–1521

```
1514 Если (WidgetIndex != FSlateInvalidationWidgetIndex::Invalid && IsValidIndex(WidgetIndex))
1516   Объявляет — const InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
1518   Объявляет — const FIndexRange Range = { *this, WidgetIndex, InvalidationWidget.LeafMostChildIndex };
1519   Вызывает Internal_RemoveRangeFromSameParent(Range)
```

<a id="sym-1566028"></a>

## FSlateInvalidationWidgetList::RemoveWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1524 · function

```
void FSlateInvalidationWidgetList::RemoveWidget(const SWidget & WidgetToRemove)
```

AST · строки 1524–1537

```
1526 Если (ensure(WidgetToRemove.GetProxyHandle().GetInvalidationRootHandle().GetUniqueId() == Owner.GetUniqueId()))
1528   Объявляет — FSlateInvalidationWidgetIndex WidgetIndex = WidgetToRemove.GetProxyHandle().GetWidgetIndex();
1529   Если (WidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
1531     Объявляет — const InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
1532     Объявляет — const FIndexRange Range = { *this, WidgetIndex, InvalidationWidget.LeafMostChildIndex };
1533     Вызывает Internal_RemoveRangeFromSameParent(Range)
```

<a id="sym-1566029"></a>

## FSlateInvalidationWidgetList::FindChildren

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1540 · function

```
TArray<TSharedPtr<SWidget>> FSlateInvalidationWidgetList::FindChildren(const SWidget & Widget) const
```

AST · строки 1540–1561

```
1542 Объявляет — TArray<TSharedPtr<SWidget>> Result;
1543 Если (ensure(Widget.GetProxyHandle().GetInvalidationRootHandle().GetUniqueId() == Owner.GetUniqueId()))
1545   Объявляет — FSlateInvalidationWidgetIndex WidgetIndex = Widget.GetProxyHandle().GetWidgetIndex();
1546   Если (WidgetIndex == FSlateInvalidationWidgetIndex::Invalid)
1548     Возвращает Result
1551   Объявляет — TArray<FFindChildrenElement, FConcurrentLinearArrayAllocator> PreviousChildrenWidget;
1552   Вызывает Internal_FindChildren(WidgetIndex, PreviousChildrenWidget)
1554   Вызывает Result.Reserve(PreviousChildrenWidget.Num())
1555   Перебор — for (const FFindChildrenElement& ChildrenElement : PreviousChildrenWidget)
1557     Вызывает Result.Add(ChildrenElement.Get<0>() ? ChildrenElement.Get<0>()->AsShared() : TSharedPtr<SWidget>())
1560 Возвращает Result
```

<a id="sym-1566030"></a>

## FSlateInvalidationWidgetList::DeepCompare

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1564 · function

```
bool FSlateInvalidationWidgetList::DeepCompare(const FSlateInvalidationWidgetList & Other) const
```

AST · строки 1564–1609

```
1566 Если (Root.Pin() != Other.Root.Pin())
1568   Возвращает false
1571 Объявляет — FSlateInvalidationWidgetIndex IndexA = FirstIndex();
1572 Объявляет — FSlateInvalidationWidgetIndex IndexB = Other.FirstIndex();
1573 Цикл — for (; IndexA != FSlateInvalidationWidgetIndex::Invalid && IndexB != FSlateInvalidationWidgetIndex::Invalid; IndexA = IncrementIndex(IndexA), IndexB = Other.IncrementIndex(IndexB))
1575   Объявляет — const InvalidationWidgetType& InvalidationWidgetA = (*this)[IndexA];
1576   Объявляет — const InvalidationWidgetType& InvalidationWidgetB = Other[IndexB];
1577   Если (InvalidationWidgetA.GetWidget() != InvalidationWidgetB.GetWidget())
1579     Возвращает false
1581   Если (InvalidationWidgetA.ParentIndex == FSlateInvalidationWidgetIndex::Invalid)
1583     Если (InvalidationWidgetA.ParentIndex != InvalidationWidgetB.ParentIndex)
1585       Возвращает false
1588   Иначе
1590     Если ((*this)[InvalidationWidgetA.ParentIndex].GetWidget() != Other[InvalidationWidgetB.ParentIndex].GetWidget())
1592       Возвращает false
1595   Вызывает check(InvalidationWidgetA.LeafMostChildIndex != FSlateInvalidationWidgetIndex::Invalid)
1596   Вызывает check(InvalidationWidgetB.LeafMostChildIndex != FSlateInvalidationWidgetIndex::Invalid)
1597   Если ((*this)[InvalidationWidgetA.LeafMostChildIndex].GetWidget() != Other[InvalidationWidgetB.LeafMostChildIndex].GetWidget())
1599     Возвращает false
1603 Если (IndexA != FSlateInvalidationWidgetIndex::Invalid || IndexB != FSlateInvalidationWidgetIndex::Invalid)
1605   Возвращает false
1608 Возвращает true
```

<a id="sym-1566031"></a>

## FSlateInvalidationWidgetList::LogWidgetsList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1612 · function

```
void FSlateInvalidationWidgetList::LogWidgetsList(bool bOnlyVisible) const
```

AST · строки 1612–1687

```
1614 Объявляет — auto GetDepth = [this](FSlateInvalidationWidgetIndex Index) { int32 Depth = 0; while(Index != FSlateInvalidationWidgetIndex::Invalid) { ++Depth; Index = (*this)[Index].ParentIndex; } return Depth-1; };
1625 Объявляет — TStringBuilder<512> Builder;
1626 Цикл — for (FSlateInvalidationWidgetIndex Index = FirstIndex(); Index != FSlateInvalidationWidgetIndex::Invalid; Index = IncrementIndex(Index))
1628   Вызывает Builder.Reset()
1630   Объявляет — const InvalidationWidgetType& InvalidateWidget = (*this)[Index];
1631   Если (!bOnlyVisible || InvalidateWidget.Visibility.IsVisible())
1633     Цикл — for (int32 Depth = GetDepth(Index); Depth > 0; --Depth)
1635       Операция — Builder << TEXT(' ')
1638     Если (SWidget* Widget = InvalidateWidget.GetWidget())
1640       Операция — Builder << FReflectionMetaData::GetWidgetDebugInfo(Widget) << TEXT('(') << Widget->GetTag() << TEXT(')') << TEXT('[') << Widget->GetPersistentState().LayerId << TEXT(',') << Widget->GetPersistentState().OutgoingLayerId << TEXT(']')
1644     Иначе
1646       Операция — Builder << TEXT("[None]")
1648     Операция — Builder << TEXT("\t")
1650     Если (InvalidateWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1652       Если (SWidget* Widget = (*this)[InvalidateWidget.ParentIndex].GetWidget())
1654         Операция — Builder << FReflectionMetaData::GetWidgetDebugInfo(Widget) << TEXT("(") << Widget->GetTag() << TEXT(")")
1656       Иначе
1658         Операция — Builder << TEXT("[None]")
1661     Иначе
1663       Операция — Builder << TEXT("[---]")
1665     Операция — Builder << TEXT("\t")
1667     Если (InvalidateWidget.LeafMostChildIndex != FSlateInvalidationWidgetIndex::Invalid)
1669       Если (SWidget* Widget = (*this)[InvalidateWidget.LeafMostChildIndex].GetWidget())
1671         Операция — Builder << FReflectionMetaData::GetWidgetDebugInfo(Widget) << TEXT("(") << Widget->GetTag() << TEXT(")")
1673       Иначе
1675         Операция — Builder << TEXT("[None]")
1678     Иначе
1680       Операция — Builder << TEXT("[---]")
1682     Операция — Builder << TEXT("\t")
1684     Вызывает UE_LOGF(LogSlate, Log, "%ls", Builder.ToString())
```

<a id="sym-1566032"></a>

## FSlateInvalidationWidgetList::LogWidgetsList::__anon385eba3f0c02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1615 · function

```
FSlateInvalidationWidgetList::LogWidgetsList::__anon385eba3f0c02(FSlateInvalidationWidgetIndex Index)
```

Лямбда AST · строки 1615–1623

```
1614 Захват лямбды — [this]
1616 Объявляет — int32 Depth = 0;
1617 Цикл с условием — while(Index != FSlateInvalidationWidgetIndex::Invalid)
1619   Операция — ++Depth
1620   Записывает в Index значение (*this)[Index].ParentIndex
1622 Возвращает Depth-1
```

<a id="sym-1566033"></a>

## FSlateInvalidationWidgetList::VerifyWidgetsIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1690 · function

```
bool FSlateInvalidationWidgetList::VerifyWidgetsIndex() const
```

AST · строки 1690–1723

```
1692 Объявляет — bool bResult = true;
1693 Цикл — for (FSlateInvalidationWidgetIndex Index = FirstIndex(); Index != FSlateInvalidationWidgetIndex::Invalid; Index = IncrementIndex(Index))
1695   Объявляет — const InvalidationWidgetType& InvalidateWidget = (*this)[Index];
1696   Если (SWidget* Widget = InvalidateWidget.GetWidget())
1698     Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Widget->GetProxyHandle().GetWidgetIndex();
1699     Если (Index != WidgetIndex)
1701       Вызывает UE_LOGF(LogSlate, Warning, "Widget '%ls' at index [%d,%d] is set to [%d,%d]." , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , Index.ArrayIndex, Index.ElementIndex , WidgetIndex.ArrayIndex, WidgetIndex.ElementIndex)
1705       Записывает в bResult значение false
1707     Иначе
1707       Если (InvalidateWidget.Index != Index)
1709         Вызывает UE_LOGF(LogSlate, Warning, "Widget '%ls' at index [%d,%d] is set to the correct proxy index [%d,%d]." , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , Index.ArrayIndex, Index.ElementIndex , WidgetIndex.ArrayIndex, WidgetIndex.ElementIndex)
1713         Записывает в bResult значение false
1716   Иначе
1718     Вызывает UE_LOGF(LogSlate, Warning, "Widget at index [%d,%d] is [null]", Index.ArrayIndex, Index.ElementIndex)
1719     Записывает в bResult значение false
1722 Возвращает bResult
```

<a id="sym-1566034"></a>

## FSlateInvalidationWidgetList::VerifyProxiesWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1726 · function

```
bool FSlateInvalidationWidgetList::VerifyProxiesWidget() const
```

AST · строки 1726–1756

```
1728 Объявляет — bool bResult = true;
1729 Перебор — for (const FArrayNode& Node : Data)
1732   Цикл — for (int32 ElementIndex = 0; ElementIndex < Node.StartIndex; ++ElementIndex)
1734     Если (SWidget* Widget = Node.ElementList[ElementIndex].GetWidget())
1736       Вызывает UE_LOGF(LogSlate, Warning, "Element '%d' in the array of sort value '%d' as a valid widget '%ls' when it should be set to none." , ElementIndex, Node.SortOrder , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1739       Записывает в bResult значение false
1744   Цикл — for (int32 ElementIndex = Node.StartIndex; ElementIndex < Node.ElementList.Num(); ++ElementIndex)
1746     Объявляет — SWidget* Widget = Node.ElementList[ElementIndex].GetWidget();
1747     Если (!Widget)
1749       Вызывает UE_LOGF(LogSlate, Warning, "Element '%d' in the array of sort value '%d' does not have a valid widget." , ElementIndex, Node.SortOrder)
1751       Записывает в bResult значение false
1755 Возвращает bResult
```

<a id="sym-1566035"></a>

## FSlateInvalidationWidgetList::VerifySortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1759 · function

```
bool FSlateInvalidationWidgetList::VerifySortOrder() const
```

AST · строки 1759–1777

```
1761 Объявляет — bool bResult = true;
1762 Если (FirstArrayIndex != INDEX_NONE)
1764   Объявляет — int32 PreviousSortOrder = Data[FirstArrayIndex].SortOrder;
1765   Цикл — for (int32 ArrayIndex = Data[FirstArrayIndex].NextArrayIndex; ArrayIndex != INDEX_NONE; ArrayIndex = Data[ArrayIndex].NextArrayIndex)
1767     Если (PreviousSortOrder >= Data[ArrayIndex].SortOrder)
1769       Вызывает UE_LOGF(LogSlate, Warning, "Array '%d' has a bigger sort order than previous array node '%d'." , ArrayIndex, Data[ArrayIndex].PreviousArrayIndex)
1771       Записывает в bResult значение false
1772       Выходит из ближайшего цикла или switch — break;
1776 Возвращает bResult
```

<a id="sym-1566036"></a>

## FSlateInvalidationWidgetList::VerifyElementIndexList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1780 · function

```
bool FSlateInvalidationWidgetList::VerifyElementIndexList() const
```

AST · строки 1780–1854

```
1782 Объявляет — bool bResult = true;
1785 Если (bResult)
1787   Объявляет — TArray<const SWidget*> WidgetListWithIterator;
1788   Объявляет — FSlateInvalidationWidgetList::FWidgetAttributeIterator AttributeItt = CreateWidgetAttributeIterator();
1789   Цикл с условием — while (AttributeItt.IsValid())
1791     Объявляет — const SWidget* WidgetPtr = (*this)[AttributeItt.GetCurrentIndex()].GetWidget();
1792     Если (WidgetPtr)
1794       Вызывает WidgetListWithIterator.Add(WidgetPtr)
1796     Вызывает AttributeItt.Advance()
1800   Объявляет — TArray<const SWidget*> WidgetListWithForEachWidget;
1801   Вызывает WidgetListWithForEachWidget.Reset(WidgetListWithIterator.Num())
1802   Объявляет — int32 Index = 0;
1803   Вызывает const_cast<FSlateInvalidationWidgetList*>(this)->ForEachWidget([&](const SWidget& Widget) { if (ShouldBeAddedToAttributeList(Widget)) { WidgetListWithForEachWidget.Add(&Widget); } })
1811   Записывает в bResult значение WidgetListWithIterator == WidgetListWithForEachWidget
1812   Если (!bResult)
1814     Вызывает UE_LOGF(LogSlate, Warning, "The 2 lists are not identical. With Attribute: %d. With ForEach: %d", WidgetListWithIterator.Num(), WidgetListWithForEachWidget.Num())
1819 Если (bResult)
1821   Перебор — for (const FArrayNode& ArrayNode : Data)
1823     Перебор — for (IndexType ElementIndex : ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute)
1825       Если (!ArrayNode.ElementList.IsValidIndex(ElementIndex))
1827         Вызывает UE_LOGF(LogSlate, Warning, "ElementIndex '%d' in the array of sort value '%d' is invalid." , ElementIndex, ArrayNode.SortOrder)
1829         Записывает в bResult значение false
1830         Выходит из ближайшего цикла или switch — break;
1833       Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = ArrayNode.ElementList[ElementIndex];
1834       Если (const SWidget* Widget = InvalidationWidget.GetWidget())
1836         Если (!Widget->HasRegisteredSlateAttribute())
1838           Вызывает UE_LOGF(LogSlate, Warning, "ElementIndex '%d' in the array of sort value '%d' should not be there since widget '%ls' doesn't have registered SlateAttribute." , ElementIndex, ArrayNode.SortOrder , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1841           Записывает в bResult значение false
1843         Иначе
1843           Если (!InvalidationWidget.Visibility.IsCollapsed() && !InvalidationWidget.bDebug_AttributeUpdated)
1845             Вызывает UE_LOGF(LogSlate, Warning, "The widget '%ls' was not updated.", *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1846             Записывает в bResult значение false
1853 Возвращает bResult
```

<a id="sym-1566037"></a>

## FSlateInvalidationWidgetList::VerifyElementIndexList::__anon385eba3f0d02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 1804 · function

```
FSlateInvalidationWidgetList::VerifyElementIndexList::__anon385eba3f0d02(const SWidget& Widget)
```

Лямбда AST · строки 1804–1809

```
1803 Захват лямбды — [&]
1805 Если (ShouldBeAddedToAttributeList(Widget))
1807   Вызывает WidgetListWithForEachWidget.Add(&Widget)
```

<a id="sym-1566038"></a>

## FSlateInvalidationWidgetList::FIndexRange::FIndexRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 41 · prototype

```
FSlateInvalidationWidgetList::FIndexRange::FIndexRange()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566039"></a>

## FSlateInvalidationWidgetList::FIndexRange::FIndexRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 42 · function

```
FSlateInvalidationWidgetList::FIndexRange::FIndexRange(const FSlateInvalidationWidgetList & Self,FSlateInvalidationWidgetIndex InFrom,FSlateInvalidationWidgetIndex InEnd)
```

AST · строки 42–49

```
43 Инициализирует — : InclusiveMin(InFrom), InclusiveMax(InEnd) , OrderMin(Self, InFrom), OrderMax(Self, InEnd)
46 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_RANGECHECK
47   Вызывает check(OrderMin <= OrderMax)
```

<a id="sym-1566040"></a>

## FSlateInvalidationWidgetList::FIndexRange::Include

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 50 · function

```
bool FSlateInvalidationWidgetList::FIndexRange::Include(FSlateInvalidationWidgetSortOrder Other) const
```

AST · строки 50–53

```
52 Возвращает OrderMin <= Other && Other <= OrderMax
```

<a id="sym-1566041"></a>

## FSlateInvalidationWidgetList::FIndexRange::IsValid

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 54 · function

```
bool FSlateInvalidationWidgetList::FIndexRange::IsValid() const
```

Результат определяет оператор != для левого операнда InclusiveMin и правого операнда FSlateInvalidationWidgetIndex::Invalid.

AST · строки 54–54

```
54 Возвращает InclusiveMin != FSlateInvalidationWidgetIndex::Invalid
```

<a id="sym-1566042"></a>

## FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMinWidgetIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 56 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMinWidgetIndex() const
```

AST · строки 56–56

```
56 Возвращает InclusiveMin
```

<a id="sym-1566043"></a>

## FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMaxWidgetIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 57 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMaxWidgetIndex() const
```

AST · строки 57–57

```
57 Возвращает InclusiveMax
```

<a id="sym-1566044"></a>

## FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMinWidgetSortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 58 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMinWidgetSortOrder() const
```

AST · строки 58–58

```
58 Возвращает OrderMin
```

<a id="sym-1566045"></a>

## FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMaxWidgetSortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 59 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetList::FIndexRange::GetInclusiveMaxWidgetSortOrder() const
```

AST · строки 59–59

```
59 Возвращает OrderMax
```

<a id="sym-1566046"></a>

## FSlateInvalidationWidgetList::FIndexRange::operator ==

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 61 · function

```
bool FSlateInvalidationWidgetList::FIndexRange::operator ==(const FIndexRange & Other) const
```

AST · строки 61–61

```
61 Возвращает Other.InclusiveMin == InclusiveMin && Other.InclusiveMax == InclusiveMax
```

<a id="sym-1566047"></a>

## FSlateInvalidationWidgetList::FSlateInvalidationWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 92 · prototype

```
FSlateInvalidationWidgetList::FSlateInvalidationWidgetList(FSlateInvalidationRootHandle Owner,const FArguments & Args)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565994)

<a id="sym-1566048"></a>

## FSlateInvalidationWidgetList::BuildWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 95 · prototype

```
void FSlateInvalidationWidgetList::BuildWidgetList(const TSharedRef<SWidget> & Root)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565997)

Комментарий исходника

```
Build the widget list from the root widget.
```

<a id="sym-1566049"></a>

## FSlateInvalidationWidgetList::GetRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 98 · function

```
TWeakPtr<SWidget> FSlateInvalidationWidgetList::GetRoot()
```

AST · строки 98–98

```
98 Возвращает Root
```

<a id="sym-1566050"></a>

## FSlateInvalidationWidgetList::GetRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 100 · function

```
const TWeakPtr<SWidget> FSlateInvalidationWidgetList::GetRoot() const
```

AST · строки 100–100

```
100 Возвращает Root
```

<a id="sym-1566051"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::FReIndexOperation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 107 · function

```
FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::FReIndexOperation(const FIndexRange & InRange,FSlateInvalidationWidgetIndex InReIndexTarget)
```

AST · строки 107–107

```
107 Инициализирует — : Range(InRange), ReIndexTarget(InReIndexTarget)
107 Пустое тело функции.
```

<a id="sym-1566052"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::GetRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 108 · function

```
const FIndexRange & FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::GetRange() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Range
```

<a id="sym-1566053"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::ReIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 109 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::ReIndex(FSlateInvalidationWidgetIndex Index) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565970)

<a id="sym-1566054"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReSortOperation::FReSortOperation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 116 · function

```
FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReSortOperation::FReSortOperation(const FIndexRange & InRange)
```

AST · строки 116–116

```
116 Инициализирует — : Range(InRange)
116 Пустое тело функции.
```

<a id="sym-1566055"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReSortOperation::GetRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 117 · function

```
const FIndexRange & FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReSortOperation::GetRange() const
```

Границы Ctags · строки 117–117

```
117 Возвращает Range
```

<a id="sym-1566056"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::PreChildRemove

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 123 · function

```
void FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::PreChildRemove(const FIndexRange & Range)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1566057"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesReIndexed

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 125 · function

```
void FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesReIndexed(const FReIndexOperation & Operation)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1566058"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesPreResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 127 · function

```
void FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesPreResort(const FReSortOperation & Operation)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1566059"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesPostResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 129 · function

```
void FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesPostResort()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1566060"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesBuilt

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 132 · function

```
void FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::ProxiesBuilt(const FIndexRange & Range)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1566061"></a>

## FSlateInvalidationWidgetList::ProcessChildOrderInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 141 · prototype

```
bool FSlateInvalidationWidgetList::ProcessChildOrderInvalidation(FSlateInvalidationWidgetIndex WidgetIndex,IProcessChildOrderInvalidationCallback & Callback)
```

[Разбор связанной реализации](symbols-1566.md#sym-1566000)

Комментарий исходника

```
Process widget that have a ChildOrder invalidation.
@note the Invalidation may break the reference. You shouldn't use the InvalidationWidget after this point.
@returns true if the WidgetIndex is still valid.
```

<a id="sym-1566062"></a>

## FSlateInvalidationWidgetList::ProcessAttributeRegistrationInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 145 · prototype

```
void FSlateInvalidationWidgetList::ProcessAttributeRegistrationInvalidation(const InvalidationWidgetType & InvalidationWidget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566001)

Комментарий исходника

```
Test, then adds or removes from the registered attribute list.
```

<a id="sym-1566063"></a>

## FSlateInvalidationWidgetList::ProcessVolatileUpdateInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 148 · prototype

```
void FSlateInvalidationWidgetList::ProcessVolatileUpdateInvalidation(InvalidationWidgetType & InvalidationWidget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566002)

Комментарий исходника

```
Test, then adds or removes from the volatile update list.
```

<a id="sym-1566064"></a>

## FSlateInvalidationWidgetList::ForEachWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 152 · function

```
void FSlateInvalidationWidgetList::ForEachWidget(Predicate Pred)
```

AST · строки 152–169

```
154 Объявляет — int32 ArrayIndex = FirstArrayIndex;
155 Цикл с условием — while (ArrayIndex != INDEX_NONE)
157   Объявляет — ElementListType& ElementList = Data[ArrayIndex].ElementList;
158   Объявляет — const int32 ElementNum = ElementList.Num();
159   Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
161     Если (SWidget* Widget = ElementList[ElementIndex].GetWidget())
163       Вызывает Pred(*Widget)
167   Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
```

<a id="sym-1566065"></a>

## FSlateInvalidationWidgetList::ForEachWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 173 · function

```
void FSlateInvalidationWidgetList::ForEachWidget(Predicate Pred) const
```

AST · строки 173–190

```
175 Объявляет — int32 ArrayIndex = FirstArrayIndex;
176 Цикл с условием — while (ArrayIndex != INDEX_NONE)
178   Объявляет — const ElementListType& ElementList = Data[ArrayIndex].ElementList;
179   Объявляет — const int32 ElementNum = ElementList.Num();
180   Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
182     Если (const SWidget* Widget = ElementList[ElementIndex].GetWidget())
184       Вызывает Pred(*Widget)
188   Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
```

<a id="sym-1566066"></a>

## FSlateInvalidationWidgetList::ForEachInvalidationWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 194 · function

```
void FSlateInvalidationWidgetList::ForEachInvalidationWidget(Predicate Pred)
```

AST · строки 194–208

```
196 Объявляет — int32 ArrayIndex = FirstArrayIndex;
197 Цикл с условием — while (ArrayIndex != INDEX_NONE)
199   Объявляет — ElementListType& ElementList = Data[ArrayIndex].ElementList;
200   Объявляет — const int32 ElementNum = ElementList.Num();
201   Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
203     Вызывает Pred(ElementList[ElementIndex])
206   Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
```

<a id="sym-1566067"></a>

## FSlateInvalidationWidgetList::ForEachInvalidationWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 212 · function

```
void FSlateInvalidationWidgetList::ForEachInvalidationWidget(Predicate Pred) const
```

AST · строки 212–226

```
214 Объявляет — int32 ArrayIndex = FirstArrayIndex;
215 Цикл с условием — while (ArrayIndex != INDEX_NONE)
217   Объявляет — const ElementListType& ElementList = Data[ArrayIndex].ElementList;
218   Объявляет — const int32 ElementNum = ElementList.Num();
219   Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
221     Вызывает Pred(ElementList[ElementIndex])
224   Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
```

<a id="sym-1566068"></a>

## FSlateInvalidationWidgetList::ForEachInvalidationWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 230 · function

```
void FSlateInvalidationWidgetList::ForEachInvalidationWidget(FSlateInvalidationWidgetIndex BellowWidgetIndex,Predicate Pred)
```

AST · строки 230–281

```
232 Вызывает check(IsValidIndex(BellowWidgetIndex))
233 Объявляет — const InvalidationWidgetType& BeginInvalidationWidget = (*this)[BellowWidgetIndex];
234 Объявляет — const FSlateInvalidationWidgetIndex EndWidgetIndex = BeginInvalidationWidget.LeafMostChildIndex;
235 Если (BellowWidgetIndex == EndWidgetIndex)
237   Завершает вызов без значения
240 Объявляет — const FSlateInvalidationWidgetIndex BeginWidgetIndex = IncrementIndex(BellowWidgetIndex);
241 Если (BeginWidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
243   Объявляет — const bool bSameWidgetArrayIndex = BeginWidgetIndex.ArrayIndex == EndWidgetIndex.ArrayIndex;
244   Объявляет — int32 ArrayIndex = BeginWidgetIndex.ArrayIndex;
246   Объявляет — ElementListType& ElementList = Data[ArrayIndex].ElementList;
247   Объявляет — const int32 ElementNum = bSameWidgetArrayIndex ? EndWidgetIndex.ElementIndex + 1 : ElementList.Num();
248   Цикл — for (int32 ElementIndex = BeginWidgetIndex.ElementIndex; ElementIndex < ElementNum; ++ElementIndex)
250     Вызывает Pred(ElementList[ElementIndex])
253   Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
256   Если (!bSameWidgetArrayIndex)
258     Цикл с условием — while (ArrayIndex != EndWidgetIndex.ArrayIndex)
260       Объявляет — ElementListType& ElementList = Data[ArrayIndex].ElementList;
261       Объявляет — const int32 ElementNum = ElementList.Num();
262       Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
264         Вызывает Pred(ElementList[ElementIndex])
267       Записывает в ArrayIndex значение Data[ArrayIndex].NextArrayIndex
271     Вызывает check(ArrayIndex == EndWidgetIndex.ArrayIndex)
272     Объявляет — ElementListType& ElementList = Data[ArrayIndex].ElementList;
273     Объявляет — const int32 ElementNum = EndWidgetIndex.ElementIndex + 1;
274     Цикл — for (int32 ElementIndex = Data[ArrayIndex].StartIndex; ElementIndex < ElementNum; ++ElementIndex)
276       Вызывает Pred(ElementList[ElementIndex])
```

<a id="sym-1566069"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::~FWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 297 · prototype

```
FSlateInvalidationWidgetList::FWidgetAttributeIterator::~FWidgetAttributeIterator()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565972)

<a id="sym-1566070"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 298 · prototype

```
FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator(const FSlateInvalidationWidgetList & InWidgetList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565971)

<a id="sym-1566071"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 299 · prototype

```
FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator(const FWidgetAttributeIterator &)
```

Явное объявление · строки 299–299

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1566072"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::operator =

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 300 · prototype

```
FWidgetAttributeIterator & FSlateInvalidationWidgetList::FWidgetAttributeIterator::operator =(const FWidgetAttributeIterator &)
```

Явное объявление · строки 300–300

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1566073"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::PreChildRemove

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 304 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::PreChildRemove(const FIndexRange & Range)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565973)

Комментарий исходника

```
~ Handle operation
```

<a id="sym-1566074"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::ReIndexed

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 306 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::ReIndexed(const IProcessChildOrderInvalidationCallback::FReIndexOperation & Operation)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565974)

<a id="sym-1566075"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::PostResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 308 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::PostResort()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565975)

<a id="sym-1566076"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::ProxiesBuilt

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 310 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::ProxiesBuilt(const FIndexRange & Range)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565976)

<a id="sym-1566077"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::FixCurrentWidgetIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 312 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::FixCurrentWidgetIndex()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565977)

<a id="sym-1566078"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Seek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 313 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Seek(FSlateInvalidationWidgetIndex SeekTo)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565978)

<a id="sym-1566079"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::GetCurrentIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 316 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FWidgetAttributeIterator::GetCurrentIndex() const
```

AST · строки 316–316

```
316 Возвращает CurrentWidgetIndex
```

<a id="sym-1566080"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::GetCurrentSortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 319 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetList::FWidgetAttributeIterator::GetCurrentSortOrder() const
```

AST · строки 319–319

```
319 Возвращает CurrentWidgetSortOrder
```

<a id="sym-1566081"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 322 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Advance()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565979)

Комментарий исходника

```
Advance the iterator to the next valid widget index.
```

<a id="sym-1566082"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextSibling

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 325 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextSibling()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565980)

Комментарий исходника

```
Advance the iterator to the next valid widget index that is a child of this widget.
```

<a id="sym-1566083"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextParent

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 328 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextParent()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565981)

Комментарий исходника

```
Advance the iterator to the next valid widget index that is a sibling of this widget's parent.
```

<a id="sym-1566084"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::IsValid

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 331 · function

```
bool FSlateInvalidationWidgetList::FWidgetAttributeIterator::IsValid() const
```

Результат определяет оператор != для левого операнда CurrentWidgetIndex и правого операнда FSlateInvalidationWidgetIndex::Invalid.

AST · строки 331–331

```
331 Возвращает CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid
```

<a id="sym-1566085"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceArrayIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 334 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceArrayIndex(int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565982)

<a id="sym-1566086"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Clear

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 335 · prototype

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Clear()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565983)

<a id="sym-1566087"></a>

## FSlateInvalidationWidgetList::CreateWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 338 · function

```
FWidgetAttributeIterator FSlateInvalidationWidgetList::CreateWidgetAttributeIterator() const
```

Возвращает результат FWidgetAttributeIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FWidgetAttributeIterator(*this)
```

<a id="sym-1566088"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::FWidgetVolatileUpdateIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 354 · prototype

```
FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::FWidgetVolatileUpdateIterator(const FSlateInvalidationWidgetList & InWidgetList,bool bInSkipCollapsed)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565984)

<a id="sym-1566089"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::GetCurrentIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 357 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::GetCurrentIndex() const
```

AST · строки 357–357

```
357 Возвращает CurrentWidgetIndex
```

<a id="sym-1566090"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 360 · prototype

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Advance()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565985)

Комментарий исходника

```
Advance the iterator to the next valid widget index.
```

<a id="sym-1566091"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::IsValid

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 363 · function

```
bool FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::IsValid() const
```

Результат определяет оператор != для левого операнда CurrentWidgetIndex и правого операнда FSlateInvalidationWidgetIndex::Invalid.

AST · строки 363–363

```
363 Возвращает CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid
```

<a id="sym-1566092"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Internal_Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 366 · prototype

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Internal_Advance()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565986)

<a id="sym-1566093"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::SkipToNextExpend

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 367 · prototype

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::SkipToNextExpend()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565987)

<a id="sym-1566094"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Seek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 368 · prototype

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Seek(FSlateInvalidationWidgetIndex SeekTo)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565988)

<a id="sym-1566095"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::AdvanceArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 369 · prototype

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::AdvanceArray(int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565989)

<a id="sym-1566096"></a>

## FSlateInvalidationWidgetList::CreateWidgetVolatileUpdateIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 372 · function

```
FWidgetVolatileUpdateIterator FSlateInvalidationWidgetList::CreateWidgetVolatileUpdateIterator(bool bSkipCollapsed) const
```

Возвращает результат FWidgetVolatileUpdateIterator с аргументами *this, bSkipCollapsed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает FWidgetVolatileUpdateIterator(*this, bSkipCollapsed)
```

<a id="sym-1566097"></a>

## FSlateInvalidationWidgetList::operator []

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 380 · function

```
InvalidationWidgetType & FSlateInvalidationWidgetList::operator [](const FSlateInvalidationWidgetIndex Index)
```

Границы Ctags · строки 380–386

```
382 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_RANGECHECK
383   Вызывает check(IsValidIndex(Index))
385 Возвращает Data[Index.ArrayIndex].ElementList[Index.ElementIndex]
```

<a id="sym-1566098"></a>

## FSlateInvalidationWidgetList::operator []

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 389 · function

```
const InvalidationWidgetType & FSlateInvalidationWidgetList::operator [](const FSlateInvalidationWidgetIndex Index) const
```

Границы Ctags · строки 389–395

```
391 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_RANGECHECK
392   Вызывает check(IsValidIndex(Index))
394 Возвращает Data[Index.ArrayIndex].ElementList[Index.ElementIndex]
```

<a id="sym-1566099"></a>

## FSlateInvalidationWidgetList::IsValidIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 398 · function

```
bool FSlateInvalidationWidgetList::IsValidIndex(const FSlateInvalidationWidgetIndex Index) const
```

AST · строки 398–405

```
400 Если (Data.IsValidIndex(Index.ArrayIndex))
402   Возвращает Index.ElementIndex >= Data[Index.ArrayIndex].StartIndex && Index.ElementIndex < Data[Index.ArrayIndex].ElementList.Num()
404 Возвращает false
```

<a id="sym-1566100"></a>

## FSlateInvalidationWidgetList::IsEmpty

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 408 · function

```
bool FSlateInvalidationWidgetList::IsEmpty() const
```

AST · строки 408–411

```
410 Возвращает FirstArrayIndex == INDEX_NONE || Data[FirstArrayIndex].ElementList.Num() == 0
```

<a id="sym-1566101"></a>

## FSlateInvalidationWidgetList::FirstIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 414 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FirstIndex() const
```

AST · строки 414–419

```
416 Возвращает FirstArrayIndex == INDEX_NONE ? FSlateInvalidationWidgetIndex::Invalid : FSlateInvalidationWidgetIndex{ (IndexType)FirstArrayIndex, Data[FirstArrayIndex].StartIndex }
```

<a id="sym-1566102"></a>

## FSlateInvalidationWidgetList::LastIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 422 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::LastIndex() const
```

AST · строки 422–425

```
424 Возвращает LastArrayIndex == INDEX_NONE ? FSlateInvalidationWidgetIndex::Invalid : FSlateInvalidationWidgetIndex{ (IndexType)LastArrayIndex, (IndexType)(Data[LastArrayIndex].ElementList.Num() - 1) }
```

<a id="sym-1566103"></a>

## FSlateInvalidationWidgetList::IncrementIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 428 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::IncrementIndex(FSlateInvalidationWidgetIndex Index) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566006)

Комментарий исходника

```
Increment a widget index to the next entry in the WidgetList.
```

<a id="sym-1566104"></a>

## FSlateInvalidationWidgetList::DecrementIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 431 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::DecrementIndex(FSlateInvalidationWidgetIndex Index) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566007)

Комментарий исходника

```
Decrement a widget index to the next entry in the WidgetList.
```

<a id="sym-1566105"></a>

## FSlateInvalidationWidgetList::FindNextSibling

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 434 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FindNextSibling(FSlateInvalidationWidgetIndex WidgetIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566008)

Комментарий исходника

```
Find the next widget index that share the same parent. Return Invalid if there is no sibling.
```

<a id="sym-1566106"></a>

## FSlateInvalidationWidgetList::Empty

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 437 · prototype

```
void FSlateInvalidationWidgetList::Empty()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566009)

Комментарий исходника

```
Empties the WidgetList.
```

<a id="sym-1566107"></a>

## FSlateInvalidationWidgetList::Reset

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 440 · prototype

```
void FSlateInvalidationWidgetList::Reset()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566010)

Комментарий исходника

```
Empties the WidgetList, but doesn't change the memory allocations.
```

<a id="sym-1566108"></a>

## FSlateInvalidationWidgetList::FindWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 445 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::FindWidget(const SWidget & Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566026)

Комментарий исходника

```
For testing purposes. Return the InvalidationWidgetIndex of the Widget within the InvalidationWidgetList.
```

<a id="sym-1566109"></a>

## FSlateInvalidationWidgetList::RemoveWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 448 · prototype

```
void FSlateInvalidationWidgetList::RemoveWidget(const FSlateInvalidationWidgetIndex ToRemove)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566027)

Комментарий исходника

```
For testing purposes. Use ProcessChildOrderInvalidation.
```

<a id="sym-1566110"></a>

## FSlateInvalidationWidgetList::RemoveWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 450 · prototype

```
void FSlateInvalidationWidgetList::RemoveWidget(const SWidget & WidgetToRemove)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566028)

Комментарий исходника

```
For testing purposes. Use ProcessChildOrderInvalidation.
```

<a id="sym-1566111"></a>

## FSlateInvalidationWidgetList::FindChildren

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 453 · prototype

```
TArray<TSharedPtr<SWidget>> FSlateInvalidationWidgetList::FindChildren(const SWidget & Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566029)

Комментарий исходника

```
For testing purposes. Use to test ProcessChildOrderInvalidation
```

<a id="sym-1566112"></a>

## FSlateInvalidationWidgetList::DeepCompare

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 461 · prototype

```
bool FSlateInvalidationWidgetList::DeepCompare(const FSlateInvalidationWidgetList & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566030)

Комментарий исходника

```
For testing purposes.
The list may not be the same, but the InvalidationWidgetType must:
(1) be in the same order
(2) point the same SWidget (itself, parent, leaf)
```

<a id="sym-1566113"></a>

## FSlateInvalidationWidgetList::LogWidgetsList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 464 · prototype

```
void FSlateInvalidationWidgetList::LogWidgetsList(bool bOnlyVisible) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566031)

Комментарий исходника

```
For testing purposes. Log the tree.
```

<a id="sym-1566114"></a>

## FSlateInvalidationWidgetList::VerifyWidgetsIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 467 · prototype

```
bool FSlateInvalidationWidgetList::VerifyWidgetsIndex() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566033)

Комментарий исходника

```
For testing purposes. Verify that every widgets has the correct index.
```

<a id="sym-1566115"></a>

## FSlateInvalidationWidgetList::VerifyProxiesWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 470 · prototype

```
bool FSlateInvalidationWidgetList::VerifyProxiesWidget() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566034)

Комментарий исходника

```
For testing purposes. Verify that every WidgetProxy has a valid SWidget.
```

<a id="sym-1566116"></a>

## FSlateInvalidationWidgetList::VerifySortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 473 · prototype

```
bool FSlateInvalidationWidgetList::VerifySortOrder() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566035)

Комментарий исходника

```
For testing purposes. Verify that every the sorting order is increasing between widgets.
```

<a id="sym-1566117"></a>

## FSlateInvalidationWidgetList::VerifyElementIndexList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 476 · prototype

```
bool FSlateInvalidationWidgetList::VerifyElementIndexList() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566036)

Комментарий исходника

```
For testing purposes. Verify that the ElementIndexList_ have valid indexes and are sorted.
```

<a id="sym-1566118"></a>

## FSlateInvalidationWidgetList::ShouldDoRecursion

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 480 · function

```
bool FSlateInvalidationWidgetList::ShouldDoRecursion(const SWidget & Widget) const
```

AST · строки 480–483

```
482 Возвращает !Widget.Advanced_IsInvalidationRoot() || IsEmpty()
```

<a id="sym-1566119"></a>

## FSlateInvalidationWidgetList::ShouldDoRecursion

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 484 · function

```
bool FSlateInvalidationWidgetList::ShouldDoRecursion(const TSharedRef<const SWidget> & Widget) const
```

AST · строки 484–487

```
486 Возвращает ShouldDoRecursion(Widget.Get())
```

<a id="sym-1566120"></a>

## FSlateInvalidationWidgetList::ShouldBeAdded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 488 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAdded(const SWidget & Widget)
```

AST · строки 488–491

```
490 Возвращает &Widget != &(SNullWidget::NullWidget.Get())
```

<a id="sym-1566121"></a>

## FSlateInvalidationWidgetList::ShouldBeAdded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 492 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAdded(const TSharedRef<const SWidget> & Widget)
```

Результат определяет оператор != для левого операнда Widget и правого операнда SNullWidget::NullWidget.

AST · строки 492–495

```
494 Возвращает Widget != SNullWidget::NullWidget
```

<a id="sym-1566122"></a>

## FSlateInvalidationWidgetList::ShouldBeAddedToAttributeList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 496 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAddedToAttributeList(const SWidget & Widget)
```

AST · строки 496–499

```
498 Возвращает Widget.HasRegisteredSlateAttribute() && Widget.IsAttributesUpdatesEnabled()
```

<a id="sym-1566123"></a>

## FSlateInvalidationWidgetList::ShouldBeAddedToAttributeList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 500 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAddedToAttributeList(const TSharedRef<const SWidget> & Widget)
```

AST · строки 500–503

```
502 Возвращает ShouldBeAddedToAttributeList(Widget.Get())
```

<a id="sym-1566124"></a>

## FSlateInvalidationWidgetList::HasVolatileUpdateFlags

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 504 · function

```
bool FSlateInvalidationWidgetList::HasVolatileUpdateFlags(EWidgetUpdateFlags UpdateFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами UpdateFlags, EWidgetUpdateFlags::NeedsTick | EWidgetUpdateFlags::NeedsActiveTimerUpdate | EWidgetUpdateFlags::NeedsVolatilePaint | EWidgetUpdateFlags::NeedsVolatilePrepass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsTick | EWidgetUpdateFlags::NeedsActiveTimerUpdate | EWidgetUpdateFlags::NeedsVolatilePaint | EWidgetUpdateFlags::NeedsVolatilePrepass)
```

<a id="sym-1566125"></a>

## FSlateInvalidationWidgetList::ShouldBeAddedToVolatileUpdateList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 508 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAddedToVolatileUpdateList(const SWidget & Widget)
```

Возвращает результат Widget.HasAnyUpdateFlags с аргументами EWidgetUpdateFlags::NeedsTick | EWidgetUpdateFlags::NeedsActiveTimerUpdate | EWidgetUpdateFlags::NeedsVolatilePaint | EWidgetUpdateFlags::NeedsVolatilePrepass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает Widget.HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsTick | EWidgetUpdateFlags::NeedsActiveTimerUpdate | EWidgetUpdateFlags::NeedsVolatilePaint | EWidgetUpdateFlags::NeedsVolatilePrepass)
```

<a id="sym-1566126"></a>

## FSlateInvalidationWidgetList::ShouldBeAddedToVolatileUpdateList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 512 · function

```
bool FSlateInvalidationWidgetList::ShouldBeAddedToVolatileUpdateList(const TSharedRef<const SWidget> & Widget)
```

AST · строки 512–515

```
514 Возвращает ShouldBeAddedToVolatileUpdateList(Widget.Get())
```

<a id="sym-1566127"></a>

## FSlateInvalidationWidgetList::Emplace

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 519 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::Emplace(ArgsType &&...Args)
```

AST · строки 519–524

```
521 Объявляет — const IndexType ArrayIndex = AddArrayNodeIfNeeded(true);
522 Объявляет — const IndexType ElementIndex = (IndexType)Data[ArrayIndex].ElementList.Emplace(Forward<ArgsType>(Args)...);
523 Возвращает FSlateInvalidationWidgetIndex{ ArrayIndex, ElementIndex }
```

<a id="sym-1566128"></a>

## FSlateInvalidationWidgetList::EmplaceInsertAfter

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 526 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::EmplaceInsertAfter(IndexType AfterArrayIndex,ArgsType &&...Args)
```

AST · строки 526–531

```
528 Объявляет — const IndexType ArrayIndex = InsertArrayNodeIfNeeded(AfterArrayIndex, true);
529 Объявляет — const IndexType ElementIndex = (IndexType)Data[ArrayIndex].ElementList.Emplace(Forward<ArgsType>(Args)...);
530 Возвращает FSlateInvalidationWidgetIndex{ ArrayIndex, ElementIndex }
```

<a id="sym-1566129"></a>

## FSlateInvalidationWidgetList::FCutResult::FCutResult

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 536 · prototype

```
FSlateInvalidationWidgetList::FCutResult::FCutResult()
```

Явное объявление · строки 536–536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566130"></a>

## FSlateInvalidationWidgetList::AddArrayNodeIfNeeded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 542 · prototype

```
IndexType FSlateInvalidationWidgetList::AddArrayNodeIfNeeded(bool bReserveElementList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566011)

<a id="sym-1566131"></a>

## FSlateInvalidationWidgetList::InsertArrayNodeIfNeeded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 543 · prototype

```
IndexType FSlateInvalidationWidgetList::InsertArrayNodeIfNeeded(IndexType AfterArrayIndex,bool bReserveElementList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566012)

<a id="sym-1566132"></a>

## FSlateInvalidationWidgetList::InsertDataNodeAfter

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 544 · prototype

```
IndexType FSlateInvalidationWidgetList::InsertDataNodeAfter(IndexType AfterIndex,bool bReserveElementList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566015)

<a id="sym-1566133"></a>

## FSlateInvalidationWidgetList::RemoveDataNode

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 545 · prototype

```
void FSlateInvalidationWidgetList::RemoveDataNode(IndexType Index)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566016)

<a id="sym-1566134"></a>

## FSlateInvalidationWidgetList::RebuildOrderIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 546 · prototype

```
void FSlateInvalidationWidgetList::RebuildOrderIndex(IndexType StartFrom)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566013)

<a id="sym-1566135"></a>

## FSlateInvalidationWidgetList::UpdateParentLeafIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 547 · prototype

```
void FSlateInvalidationWidgetList::UpdateParentLeafIndex(const InvalidationWidgetType & InvalidationWidget,FSlateInvalidationWidgetIndex OldIndex,FSlateInvalidationWidgetIndex NewIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566017)

<a id="sym-1566136"></a>

## FSlateInvalidationWidgetList::CutArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 548 · prototype

```
FCutResult FSlateInvalidationWidgetList::CutArray(const FSlateInvalidationWidgetIndex WhereToCut)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566022)

<a id="sym-1566137"></a>

## FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 551 · prototype

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive(SWidget & Widget,FSlateInvalidationWidgetIndex ParentIndex,IndexType & LastestIndex,FSlateInvalidationWidgetVisibility ParentVisibility,bool bParentVolatile)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565995)

<a id="sym-1566138"></a>

## FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 552 · prototype

```
void FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree(SWidget & Widget,int32 ChildAtIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565998)

<a id="sym-1566139"></a>

## FSlateInvalidationWidgetList::Internal_FindChildren

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 554 · prototype

```
void FSlateInvalidationWidgetList::Internal_FindChildren(FSlateInvalidationWidgetIndex WidgetIndex,TArray<FFindChildrenElement,FConcurrentLinearArrayAllocator> & Widgets) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566004)

<a id="sym-1566140"></a>

## FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 555 · prototype

```
void FSlateInvalidationWidgetList::Internal_RemoveRangeFromSameParent(const FIndexRange Range)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566018)

<a id="sym-1566141"></a>

## FSlateInvalidationWidgetList::Internal_CutArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 556 · prototype

```
FCutResult FSlateInvalidationWidgetList::Internal_CutArray(const FSlateInvalidationWidgetIndex WhereToCut)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566023)

<a id="sym-1566142"></a>

## FSlateInvalidationWidgetList::FArrayNode::FArrayNode

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 561 · prototype

```
FSlateInvalidationWidgetList::FArrayNode::FArrayNode()
```

Явное объявление · строки 561–561

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566143"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 570 · prototype

```
void FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan(IndexType ElementIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565990)

<a id="sym-1566144"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.h, строка 571 · prototype

```
void FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan(IndexType StartElementIndex,IndexType EndElementIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565992)

<a id="sym-1566145"></a>

## FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetSortOrder.cpp, строка 9 · function

```
FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder(const FSlateInvalidationWidgetList & List,FSlateInvalidationWidgetIndex Index)
```

AST · строки 9–15

```
10 Инициализирует — : Order()
14 Записывает в Order значение (List.Data[Index.ArrayIndex].SortOrder << 10) + Index.ElementIndex
```

<a id="sym-1566146"></a>

## FSlateInvalidationWidgetSortOrder::LimitMax

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetSortOrder.cpp, строка 18 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetSortOrder::LimitMax()
```

AST · строки 18–21

```
20 Возвращает FSlateInvalidationWidgetSortOrder{ std::numeric_limits<uint32>::max() }
```

<a id="sym-1566147"></a>

## FSlateInvalidationWidgetSortOrder::LimitMin

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetSortOrder.cpp, строка 24 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetSortOrder::LimitMin()
```

AST · строки 24–27

```
26 Возвращает FSlateInvalidationWidgetSortOrder{0}
```

<a id="sym-1566148"></a>

## FWidgetProxy::FWidgetProxy

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 22 · function

```
FWidgetProxy::FWidgetProxy(SWidget & InWidget)
```

Границы Ctags · строки 22–41

```
38 Ветка препроцессора — #if UE_SLATE_WITH_WIDGETPROXY_WIDGETTYPE
39   Записывает в WidgetName значение GetWidget()->GetType()
```

<a id="sym-1566149"></a>

## FWidgetProxy::GetWidgetAsShared

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 43 · function

```
TSharedPtr<SWidget> FWidgetProxy::GetWidgetAsShared() const
```

AST · строки 43–50

```
45 Ветка препроцессора — #if UE_SLATE_WITH_WIDGETPROXY_WEAKPTR
46   Возвращает Widget.Pin()
47   Ветка препроцессора — #else
48     Возвращает Widget ? Widget->AsShared() : TSharedPtr<SWidget>()
```

<a id="sym-1566150"></a>

## FWidgetProxy::Update

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 52 · function

```
FWidgetProxy::FUpdateResult FWidgetProxy::Update(const FPaintArgs & PaintArgs,FSlateWindowElementList & OutDrawElements)
```

AST · строки 52–112

```
54 Объявляет — TSharedPtr<SWidget> CurrentWidget = GetWidgetAsShared();
55 Вызывает check(Visibility.IsVisible())
58 Объявляет — FUpdateResult Result;
60 Если (!CurrentWidget.IsValid())
61   Возвращает Result
63 Если (CurrentWidget->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsRepaint|EWidgetUpdateFlags::NeedsVolatilePaint))
65   Записывает в Result значение Repaint(PaintArgs, OutDrawElements)
67 Иначе
69   Вызывает UE_TRACE_SCOPED_SLATE_WIDGET_UPDATE(CurrentWidget.Get())
70   Объявляет — EWidgetUpdateFlags PreviousUpdateFlag = CurrentWidget->UpdateFlags;
71   Если (CurrentWidget->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate))
73     Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateExecuteActiveTimers)
74     Вызывает CurrentWidget->ExecuteActiveTimers(PaintArgs.GetCurrentTime(), PaintArgs.GetDeltaTime())
76     Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
77       Записывает в bDebug_Updated значение true
81   Если (CurrentWidget->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsTick))
83     Объявляет — const FSlateWidgetPersistentState& MyState = CurrentWidget->GetPersistentState();
85     Вызывает INC_DWORD_STAT(STAT_SlateNumTickedWidgets)
86     Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateTickWidgets)
88     Вызывает CurrentWidget->Tick(MyState.DesktopGeometry, PaintArgs.GetCurrentTime(), PaintArgs.GetDeltaTime())
90     Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
91       Записывает в bDebug_Updated значение true
106   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
107     Вызывает FSlateDebugging::BroadcastWidgetUpdated(CurrentWidget.Get(), PreviousUpdateFlag)
111 Возвращает Result
```

<a id="sym-1566151"></a>

## FWidgetProxy::ProcessLayoutInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 114 · function

```
void FWidgetProxy::ProcessLayoutInvalidation(FSlateInvalidationWidgetPostHeap & UpdateList,FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationRoot & Root)
```

AST · строки 114–189

```
116 Объявляет — SWidget* WidgetPtr = GetWidget();
117 Вызывает SCOPE_CYCLE_SWIDGET(WidgetPtr)
118 Ветка препроцессора — #if UE_TRACE_ASSET_METADATA_ENABLED
119   Объявляет — FName AssetName = NAME_None;
120   Объявляет — FName ClassName = NAME_None;
121   Объявляет — FName PackageName = NAME_None;
122   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(AssetMetadataChannel))
124     Объявляет — TSharedPtr<FReflectionMetaData> AssetMetaData = FReflectionMetaData::GetWidgetOrParentMetaData(WidgetPtr);
125     Если (AssetMetaData.IsValid())
127       Если (const UObject* AssetPtr = AssetMetaData->Asset.Get())
129         Записывает в AssetName значение AssetMetaData->Name
130         Записывает в ClassName значение AssetMetaData->Class.Get()->GetFName()
131         Записывает в PackageName значение AssetPtr->GetPackage()->GetFName()
135   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(PackageName, ELLMTagSet::Assets)
136   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(ClassName, ELLMTagSet::AssetClasses)
137   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(AssetName, ClassName, PackageName)
140 Объявляет — const FVector2f CurrentDesiredSize = WidgetPtr->GetDesiredSize();
141 Объявляет — FVector2f NewDesiredSize = FVector2f::ZeroVector;
142 Если (!Visibility.IsCollapseDirectly())
144   Если (WidgetPtr->NeedsPrepass())
146     Вызывает WidgetPtr->SlatePrepass(WidgetPtr->GetPrepassLayoutScaleMultiplier())
148   Иначе
150     Вызывает WidgetPtr->CacheDesiredSize(WidgetPtr->GetPrepassLayoutScaleMultiplier())
153   Записывает в NewDesiredSize значение WidgetPtr->GetDesiredSize()
157 Если (!WidgetPtr->IsVolatileIndirectly() && Visibility.IsVisible())
160   Обновляет WidgetPtr->UpdateFlags операцией |= с EWidgetUpdateFlags::NeedsRepaint
164 Если (NewDesiredSize != CurrentDesiredSize || EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::RenderTransform))
166   Если (ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
168     Объявляет — FWidgetProxy& ParentProxy = FastWidgetPathList[ParentIndex];
169     Если (ParentIndex == FastWidgetPathList.FirstIndex())
172       Вызывает Root.InvalidateRootLayout(WidgetPtr)
174     Иначе
174       Если (!ParentProxy.Visibility.IsCollapseDirectly())
176         Обновляет ParentProxy.CurrentInvalidateReason операцией |= с EInvalidateWidgetReason::Layout
177         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
178           Вызывает FSlateDebugging::BroadcastWidgetInvalidate(ParentProxy.GetWidget(), WidgetPtr, EInvalidateWidgetReason::Layout)
180         Вызывает UE_TRACE_SLATE_WIDGET_INVALIDATED(ParentProxy.GetWidget(), WidgetPtr, EInvalidateWidgetReason::Layout)
181         Вызывает UpdateList.PushBackOrHeapUnique(ParentProxy)
184   Иначе
184     Если (TSharedPtr<SWidget> ParentWidget = WidgetPtr->GetParentWidget())
186       Вызывает ParentWidget->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1566152"></a>

## FWidgetProxy::ProcessPostInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 191 · function

```
bool FWidgetProxy::ProcessPostInvalidation(FSlateInvalidationWidgetPostHeap & UpdateList,FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationRoot & Root)
```

AST · строки 191–229

```
193 Объявляет — bool bWidgetNeedsRepaint = false;
194 Объявляет — SWidget* WidgetPtr = GetWidget();
196 Если (Visibility.IsVisible() && ParentIndex != FSlateInvalidationWidgetIndex::Invalid && !WidgetPtr->bPrepassLayoutScaleMultiplierSet)
198   Вызывает SCOPE_CYCLE_SWIDGET(WidgetPtr)
200   Объявляет — FWidgetProxy& ParentProxy = FastWidgetPathList[ParentIndex];
201   Если (SWidget* ParentWidgetPtr = ParentProxy.GetWidget())
203     Вызывает ParentWidgetPtr->MarkPrepassAsDirty()
204     Обновляет ParentProxy.CurrentInvalidateReason операцией |= с EInvalidateWidgetReason::Layout
205     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
206       Вызывает FSlateDebugging::BroadcastWidgetInvalidate(ParentWidgetPtr, WidgetPtr, EInvalidateWidgetReason::Layout)
208     Вызывает UE_TRACE_SLATE_WIDGET_INVALIDATED(ParentWidgetPtr, WidgetPtr, EInvalidateWidgetReason::Layout)
209     Вызывает UpdateList.HeapPushUnique(ParentProxy)
211   Записывает в bWidgetNeedsRepaint значение true
213 Иначе
213   Если (EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::RenderTransform | EInvalidateWidgetReason::Layout))
215     Вызывает ProcessLayoutInvalidation(UpdateList, FastWidgetPathList, Root)
217     Записывает в bWidgetNeedsRepaint значение true
219   Иначе
219     Если (EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::Paint) && !WidgetPtr->IsVolatileIndirectly())
221       Вызывает SCOPE_CYCLE_SWIDGET(WidgetPtr)
223       Обновляет WidgetPtr->UpdateFlags операцией |= с EWidgetUpdateFlags::NeedsRepaint
225       Записывает в bWidgetNeedsRepaint значение true
228 Возвращает bWidgetNeedsRepaint
```

<a id="sym-1566153"></a>

## FWidgetProxy::MarkProxyUpdatedThisFrame

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 231 · function

```
void FWidgetProxy::MarkProxyUpdatedThisFrame(FSlateInvalidationWidgetPostHeap & PostUpdateList)
```

AST · строки 231–239

```
233 Объявляет — SWidget* WidgetPtr = GetWidget();
234 Если (WidgetPtr && Visibility.IsVisible() && WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::AnyUpdate))
237   Вызывает PostUpdateList.PushBackUnique(*this)
```

<a id="sym-1566154"></a>

## FWidgetProxy::Repaint

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 241 · function

```
FWidgetProxy::FUpdateResult FWidgetProxy::Repaint(const FPaintArgs & PaintArgs,FSlateWindowElementList & OutDrawElements) const
```

AST · строки 241–310

```
243 Объявляет — SWidget* WidgetPtr = GetWidget();
244 Вызывает check(WidgetPtr)
246 Объявляет — const FSlateWidgetPersistentState& MyState = WidgetPtr->GetPersistentState();
248 Объявляет — const int32 StartingClipIndex = OutDrawElements.GetClippingIndex();
251 Объявляет — const bool bNeedsNewClipState = MyState.InitialClipState.IsSet();
252 Если (bNeedsNewClipState)
254   Вызывает OutDrawElements.GetClippingManager().PushClippingState(MyState.InitialClipState.GetValue())
257 Объявляет — const int32 PrevUserIndex = PaintArgs.GetHittestGrid().GetUserIndex();
259 Вызывает PaintArgs.GetHittestGrid().SetUserIndex(MyState.IncomingUserIndex)
261 Объявляет — FSlateRenderer* Renderer = FSlateApplicationBase::Get().GetRenderer();
262 Объявляет — const int32 PrevSceneIndex = Renderer->GetCurrentSceneIndex();
263 Вызывает Renderer->SetCurrentSceneIndex(MyState.IncomingSceneIndex)
265 Объявляет — TGuardValue<EFlowDirection> FlowGuard(GSlateFlowDirection, MyState.IncomingFlowDirection);
267 Объявляет — FPaintArgs UpdatedArgs = PaintArgs.WithNewParent(MyState.PaintParent.Pin().Get());
268 Вызывает UpdatedArgs.SetInheritedHittestability(MyState.bInheritedHittestability)
269 Вызывает UpdatedArgs.SetDeferredPaint(MyState.bDeferredPainting)
271 Объявляет — int32 PrevLayerId = MyState.OutgoingLayerId;
273 Если (GSlateEnableGlobalInvalidation)
275   Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint))
278     Если (WidgetPtr->ShouldInvalidatePrepassDueToVolatility())
280       Вызывает WidgetPtr->MarkPrepassAsDirty()
281       Вызывает WidgetPtr->SlatePrepass(WidgetPtr->GetPrepassLayoutScaleMultiplier())
286 Если (MyState.InitialPixelSnappingMethod != EWidgetPixelSnapping::Inherit)
288   Вызывает OutDrawElements.PushPixelSnappingMethod(MyState.InitialPixelSnappingMethod)
291 Объявляет — const int32 NewLayerId = WidgetPtr->Paint(UpdatedArgs, MyState.AllottedGeometry, MyState.CullingBounds, OutDrawElements, MyState.LayerId, MyState.WidgetStyle, MyState.bParentEnabled);
293 Вызывает PaintArgs.GetHittestGrid().SetUserIndex(PrevUserIndex)
294 Вызывает Renderer->SetCurrentSceneIndex(PrevSceneIndex)
296 Если (bNeedsNewClipState)
298   Вызывает OutDrawElements.PopClip()
300   Вызывает check(StartingClipIndex == OutDrawElements.GetClippingIndex())
303 Если (MyState.InitialPixelSnappingMethod != EWidgetPixelSnapping::Inherit)
305   Вызывает OutDrawElements.PopPixelSnappingMethod()
308 Вызывает OutDrawElements.SetIsInProjectContent(MyState.IsProjectContent())
309 Возвращает FUpdateResult{ PrevLayerId, NewLayerId }
```

<a id="sym-1566155"></a>

## FWidgetProxyHandle::FWidgetProxyHandle

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 312 · function

```
FWidgetProxyHandle::FWidgetProxyHandle(const FSlateInvalidationRootHandle & InInvalidationRoot,FSlateInvalidationWidgetIndex InIndex,FSlateInvalidationWidgetSortOrder InSortIndex)
```

AST · строки 312–317

```
313 Инициализирует — : InvalidationRootHandle(InInvalidationRoot) , WidgetIndex(InIndex) , WidgetSortOrder(InSortIndex)
316 Пустое тело функции.
```

<a id="sym-1566156"></a>

## FWidgetProxyHandle::FWidgetProxyHandle

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 319 · function

```
FWidgetProxyHandle::FWidgetProxyHandle(FSlateInvalidationWidgetIndex InIndex)
```

AST · строки 319–324

```
320 Инициализирует — : InvalidationRootHandle() , WidgetIndex(InIndex) , WidgetSortOrder()
323 Пустое тело функции.
```

<a id="sym-1566157"></a>

## FWidgetProxyHandle::IsValid

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 326 · function

```
bool FWidgetProxyHandle::IsValid(const SWidget & Widget) const
```

AST · строки 326–332

```
328 Объявляет — FSlateInvalidationRoot* InvalidationRoot = InvalidationRootHandle.GetInvalidationRoot();
329 Возвращает InvalidationRoot && InvalidationRoot->GetFastPathWidgetList().IsValidIndex(WidgetIndex) && InvalidationRoot->GetFastPathWidgetList()[WidgetIndex].GetWidget() == &Widget
```

<a id="sym-1566158"></a>

## FWidgetProxyHandle::IsValid

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 334 · function

```
bool FWidgetProxyHandle::IsValid(const SWidget * Widget) const
```

AST · строки 334–338

```
336 Вызывает check(Widget)
337 Возвращает IsValid(*Widget)
```

<a id="sym-1566159"></a>

## FWidgetProxyHandle::GetWidgetVisibility

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 340 · function

```
FSlateInvalidationWidgetVisibility FWidgetProxyHandle::GetWidgetVisibility(const SWidget * Widget) const
```

AST · строки 340–347

```
342 Если (IsValid(Widget))
344   Возвращает GetProxy().Visibility
346 Возвращает FSlateInvalidationWidgetVisibility()
```

<a id="sym-1566160"></a>

## FWidgetProxyHandle::HasAllInvalidationReason

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 349 · function

```
bool FWidgetProxyHandle::HasAllInvalidationReason(const SWidget * Widget,EInvalidateWidgetReason Reason) const
```

AST · строки 349–356

```
351 Если (IsValid(Widget))
353   Возвращает EnumHasAllFlags(GetProxy().CurrentInvalidateReason, Reason)
355 Возвращает false
```

<a id="sym-1566161"></a>

## FWidgetProxyHandle::HasAnyInvalidationReason

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 358 · function

```
bool FWidgetProxyHandle::HasAnyInvalidationReason(const SWidget * Widget,EInvalidateWidgetReason Reason) const
```

AST · строки 358–365

```
360 Если (IsValid(Widget))
362   Возвращает EnumHasAnyFlags(GetProxy().CurrentInvalidateReason, Reason)
364 Возвращает false
```

<a id="sym-1566162"></a>

## FWidgetProxyHandle::GetProxy

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 367 · function

```
FWidgetProxy & FWidgetProxyHandle::GetProxy()
```

Границы Ctags · строки 367–370

```
369 Возвращает GetInvalidationRoot_NoCheck()->GetFastPathWidgetList()[WidgetIndex]
```

<a id="sym-1566163"></a>

## FWidgetProxyHandle::GetProxy

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 372 · function

```
const FWidgetProxy & FWidgetProxyHandle::GetProxy() const
```

Границы Ctags · строки 372–375

```
374 Возвращает GetInvalidationRoot_NoCheck()->GetFastPathWidgetList()[WidgetIndex]
```

<a id="sym-1566164"></a>

## FWidgetProxyHandle::MarkWidgetDirty_NoCheck

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 377 · function

```
void FWidgetProxyHandle::MarkWidgetDirty_NoCheck(EInvalidateWidgetReason InvalidateReason)
```

AST · строки 377–381

```
379 Объявляет — FWidgetProxy& Proxy = GetInvalidationRoot_NoCheck()->GetFastPathWidgetList()[WidgetIndex];
380 Вызывает GetInvalidationRoot_NoCheck()->InvalidateWidget(Proxy, InvalidateReason)
```

<a id="sym-1566165"></a>

## FWidgetProxyHandle::MarkWidgetDirty_NoCheck

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 383 · function

```
void FWidgetProxyHandle::MarkWidgetDirty_NoCheck(FWidgetProxy & Proxy)
```

AST · строки 383–386

```
385 Вызывает GetInvalidationRoot_NoCheck()->InvalidateWidget(Proxy, Proxy.CurrentInvalidateReason)
```

<a id="sym-1566166"></a>

## FWidgetProxyHandle::UpdateWidgetFlags

Source/Runtime/SlateCore/Private/FastUpdate/WidgetProxy.cpp, строка 388 · function

```
void FWidgetProxyHandle::UpdateWidgetFlags(const SWidget * Widget,EWidgetUpdateFlags PreviousFlags,EWidgetUpdateFlags NewFlags)
```

AST · строки 388–402

```
390 Если (PreviousFlags != NewFlags)
392   Если ( FSlateInvalidationWidgetList::HasVolatileUpdateFlags(PreviousFlags) != FSlateInvalidationWidgetList::HasVolatileUpdateFlags(NewFlags) || EnumHasAnyFlags(PreviousFlags, EWidgetUpdateFlags::NeedsVolatilePrepass) != EnumHasAnyFlags(NewFlags, EWidgetUpdateFlags::NeedsVolatilePrepass))
395     Если (IsValid(Widget))
397       Объявляет — FWidgetProxy& Proxy = GetProxy();
398       Вызывает GetInvalidationRoot_NoCheck()->GetFastPathWidgetList().ProcessVolatileUpdateInvalidation(Proxy)
```

<a id="sym-1566167"></a>

## FFontFaceData::FFontFaceData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 20 · function

```
FFontFaceData::FFontFaceData()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1566168"></a>

## FFontFaceData::FFontFaceData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 24 · function

```
FFontFaceData::FFontFaceData(TArray<uint8> && InData)
```

AST · строки 24–28

```
25 Инициализирует — : Data(MoveTemp(InData))
27 Вызывает TrackMemoryUsage()
```

<a id="sym-1566169"></a>

## FFontFaceData::~FFontFaceData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 30 · function

```
FFontFaceData::~FFontFaceData()
```

Передаёт управление UntrackMemoryUsage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UntrackMemoryUsage()
```

<a id="sym-1566170"></a>

## FFontFaceData::SetData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 35 · function

```
void FFontFaceData::SetData(TArray<uint8> && InData)
```

AST · строки 35–41

```
37 Вызывает UntrackMemoryUsage()
38 Записывает в Data значение MoveTemp(InData)
39 Вызывает PreprocessedFontGeometries.Reset()
40 Вызывает TrackMemoryUsage()
```

<a id="sym-1566171"></a>

## FFontFaceData::SetPreprocessedFontGeometries

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 43 · function

```
void FFontFaceData::SetPreprocessedFontGeometries(TArray<UE::Slate::FPreprocessedFontGeometry> && InPreprocessedFontGeometries)
```

AST · строки 43–48

```
45 Вызывает UntrackMemoryUsage()
46 Записывает в PreprocessedFontGeometries значение MoveTemp(InPreprocessedFontGeometries)
47 Вызывает TrackMemoryUsage()
```

<a id="sym-1566172"></a>

## FFontFaceData::GetAllocatedSize

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 50 · function

```
SIZE_T FFontFaceData::GetAllocatedSize() const
```

AST · строки 50–58

```
52 Объявляет — SIZE_T TotalSize = Data.GetAllocatedSize()+PreprocessedFontGeometries.GetAllocatedSize();
53 Перебор — for (const UE::Slate::FPreprocessedFontGeometry &SubFaceGeometry : PreprocessedFontGeometries)
55   Обновляет TotalSize операцией += с SubFaceGeometry.GetAllocatedSize()
57 Возвращает TotalSize
```

<a id="sym-1566173"></a>

## FFontFaceData::Serialize

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 60 · function

```
void FFontFaceData::Serialize(FArchive & Ar)
```

AST · строки 60–80

```
62 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
63 Если (Ar.IsLoading())
65   Вызывает UntrackMemoryUsage()
67 Операция — Ar << Data
68 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddedPreprocessedFontGeometry)
70   Операция — Ar << PreprocessedFontGeometries
72 Иначе
72   Если (Ar.IsLoading())
74     Вызывает PreprocessedFontGeometries.Reset()
76 Если (Ar.IsLoading())
78   Вызывает TrackMemoryUsage()
```

<a id="sym-1566174"></a>

## FFontFaceData::TrackMemoryUsage

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 82 · function

```
void FFontFaceData::TrackMemoryUsage() const
```

AST · строки 82–85

```
84 Вызывает INC_DWORD_STAT_BY(STAT_SlateRawFontDataMemory, GetAllocatedSize())
```

<a id="sym-1566175"></a>

## FFontFaceData::UntrackMemoryUsage

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 87 · function

```
void FFontFaceData::UntrackMemoryUsage() const
```

AST · строки 87–90

```
89 Вызывает DEC_DWORD_STAT_BY(STAT_SlateRawFontDataMemory, GetAllocatedSize())
```

<a id="sym-1566176"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 92 · function

```
FFontData::FFontData()
```

AST · строки 92–104

```
93 Инициализирует — : FontFilename() , Hinting(EFontHinting::Default) , LoadingPolicy(EFontLoadingPolicy::LazyLoad) , SubFaceIndex(0) , FontFaceAsset(nullptr) #if WITH_EDITORONLY_DATA , BulkDataPtr_DEPRECATED(nullptr) , FontData_DEPRECATED()
103 Записывает в FontFilenameHash значение GetTypeHash(FontFilename)
```

<a id="sym-1566177"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 106 · function

```
FFontData::FFontData(const UObject * const InFontFaceAsset,const int32 InSubFaceIndex)
```

AST · строки 106–122

```
107 Инициализирует — : FontFilename() , Hinting(EFontHinting::Default) , LoadingPolicy(EFontLoadingPolicy::LazyLoad) , SubFaceIndex(InSubFaceIndex) , FontFaceAsset(InFontFaceAsset) #if WITH_EDITORONLY_DATA , BulkDataPtr_DEPRECATED(nullptr) , FontData_DEPRECATED()
117 Записывает в FontFilenameHash значение GetTypeHash(FontFilename)
118 Если (FontFaceAsset)
120   Вызывает CastChecked<const IFontFaceInterface>(FontFaceAsset)
```

<a id="sym-1566178"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 124 · function

```
FFontData::FFontData(FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy,const int32 InSubFaceIndex)
```

AST · строки 124–137

```
125 Инициализирует — : FontFilename(MoveTemp(InFontFilename)) , Hinting(InHinting) , LoadingPolicy(InLoadingPolicy) , SubFaceIndex(InSubFaceIndex) , FontFaceAsset(nullptr) #if WITH_EDITORONLY_DATA , BulkDataPtr_DEPRECATED(nullptr) , FontData_DEPRECATED()
135 Вызывает check(InLoadingPolicy != EFontLoadingPolicy::Inline)
136 Записывает в FontFilenameHash значение GetTypeHash(FontFilename)
```

<a id="sym-1566179"></a>

## FFontData::HasFont

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 139 · function

```
bool FFontData::HasFont() const
```

AST · строки 139–143

```
141 Объявляет — FFontFaceDataConstPtr FontFaceData = GetFontFaceData();
142 Возвращает (FontFaceData.IsValid() && FontFaceData->HasData()) || (!GetFontFilename().IsEmpty())
```

<a id="sym-1566180"></a>

## FFontData::GetFontFilename

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 145 · function

```
const FString & FFontData::GetFontFilename() const
```

Границы Ctags · строки 145–153

```
147 Если (FontFaceAsset)
149   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
150   Возвращает FontFace->GetFontFilename()
152 Возвращает FontFilename
```

<a id="sym-1566181"></a>

## FFontData::GetHinting

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 155 · function

```
EFontHinting FFontData::GetHinting() const
```

AST · строки 155–163

```
157 Если (FontFaceAsset)
159   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
160   Возвращает FontFace->GetHinting()
162 Возвращает Hinting
```

<a id="sym-1566182"></a>

## FFontData::GetLoadingPolicy

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 165 · function

```
EFontLoadingPolicy FFontData::GetLoadingPolicy() const
```

AST · строки 165–173

```
167 Если (FontFaceAsset)
169   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
170   Возвращает FontFace->GetLoadingPolicy()
172 Возвращает LoadingPolicy
```

<a id="sym-1566183"></a>

## FFontData::GetSubFaceIndex

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 175 · function

```
int32 FFontData::GetSubFaceIndex() const
```

AST · строки 175–178

```
177 Возвращает SubFaceIndex
```

<a id="sym-1566184"></a>

## FFontData::SetSubFaceIndex

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 180 · function

```
void FFontData::SetSubFaceIndex(const int32 InSubFaceIndex)
```

Выполняет присваивание SubFaceIndex из InSubFaceIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в SubFaceIndex значение InSubFaceIndex
```

<a id="sym-1566185"></a>

## FFontData::GetLayoutMethod

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 185 · function

```
EFontLayoutMethod FFontData::GetLayoutMethod() const
```

AST · строки 185–193

```
187 Если (FontFaceAsset)
189   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
190   Возвращает FontFace->GetLayoutMethod()
192 Возвращает EFontLayoutMethod::Metrics
```

<a id="sym-1566186"></a>

## FFontData::IsAscendOverridden

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 195 · function

```
bool FFontData::IsAscendOverridden() const
```

AST · строки 195–203

```
197 Если (FontFaceAsset)
199   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
200   Возвращает FontFace->IsAscendOverridden()
202 Возвращает false
```

<a id="sym-1566187"></a>

## FFontData::GetAscendOverriddenValue

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 205 · function

```
int32 FFontData::GetAscendOverriddenValue() const
```

AST · строки 205–213

```
207 Если (FontFaceAsset)
209   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
210   Возвращает FontFace->GetAscendOverriddenValue()
212 Возвращает 0
```

<a id="sym-1566188"></a>

## FFontData::IsDescendOverridden

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 215 · function

```
bool FFontData::IsDescendOverridden() const
```

AST · строки 215–223

```
217 Если (FontFaceAsset)
219   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
220   Возвращает FontFace->IsDescendOverridden()
222 Возвращает false
```

<a id="sym-1566189"></a>

## FFontData::GetDescendOverriddenValue

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 225 · function

```
int32 FFontData::GetDescendOverriddenValue() const
```

AST · строки 225–233

```
227 Если (FontFaceAsset)
229   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
230   Возвращает FontFace->GetDescendOverriddenValue()
232 Возвращает 0
```

<a id="sym-1566190"></a>

## FFontData::GetStrikeBrushHeightPercentage

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 235 · function

```
int32 FFontData::GetStrikeBrushHeightPercentage() const
```

AST · строки 235–243

```
237 Если (FontFaceAsset)
239   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
240   Возвращает FontFace->GetStrikeBrushHeightPercentage()
242 Возвращает 60
```

<a id="sym-1566191"></a>

## FFontData::GetFontFaceData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 245 · function

```
FFontFaceDataConstPtr FFontData::GetFontFaceData() const
```

AST · строки 245–253

```
247 Если (FontFaceAsset)
249   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
250   Возвращает FontFace->GetFontFaceData()
252 Возвращает nullptr
```

<a id="sym-1566192"></a>

## FFontData::GetFontFaceAsset

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 255 · function

```
const UObject * FFontData::GetFontFaceAsset() const
```

AST · строки 255–258

```
257 Возвращает FontFaceAsset
```

<a id="sym-1566193"></a>

## FFontData::GetFontRasterizationSettings

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 260 · function

```
FFontRasterizationSettings FFontData::GetFontRasterizationSettings() const
```

AST · строки 260–268

```
262 Если (FontFaceAsset && IsSlateSdfTextFeatureEnabled())
264   Объявляет — const IFontFaceInterface* FontFace = CastChecked<const IFontFaceInterface>(FontFaceAsset);
265   Возвращает FontFace->GetRasterizationSettings()
267 Возвращает FFontRasterizationSettings()
```

<a id="sym-1566194"></a>

## FFontData::HasLegacyData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 271 · function

```
bool FFontData::HasLegacyData() const
```

AST · строки 271–274

```
273 Возвращает FontData_DEPRECATED.Num() > 0 || BulkDataPtr_DEPRECATED
```

<a id="sym-1566195"></a>

## FFontData::ConditionalUpgradeFontDataToBulkData

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 276 · function

```
void FFontData::ConditionalUpgradeFontDataToBulkData(UObject * InOuter)
```

AST · строки 276–286

```
278 Если (FontData_DEPRECATED.Num() > 0)
280   Объявляет — UFontBulkData* NewBulkData = NewObject<UFontBulkData>(InOuter);
281   Записывает в BulkDataPtr_DEPRECATED значение NewBulkData
283   Вызывает NewBulkData->Initialize(FontData_DEPRECATED.GetData(), FontData_DEPRECATED.Num())
284   Вызывает FontData_DEPRECATED.Empty()
```

<a id="sym-1566196"></a>

## FFontData::ConditionalUpgradeBulkDataToFontFace

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 288 · function

```
void FFontData::ConditionalUpgradeBulkDataToFontFace(UObject * InOuter,UClass * InFontFaceClass,const FName InFontFaceName)
```

AST · строки 288–306

```
290 Если (BulkDataPtr_DEPRECATED)
292   Объявляет — int64 RawBulkDataSizeBytes = 0;
293   Объявляет — const void* RawBulkData = BulkDataPtr_DEPRECATED->Lock(RawBulkDataSizeBytes);
294   Если (RawBulkDataSizeBytes > 0)
296     Объявляет — UObject* NewFontFaceAsset = NewObject<UObject>(InOuter, InFontFaceClass, InFontFaceName);
297     Записывает в FontFaceAsset значение NewFontFaceAsset
299     Объявляет — IFontFaceInterface* NewFontFace = CastChecked<IFontFaceInterface>(NewFontFaceAsset);
300     Вызывает ensure(RawBulkDataSizeBytes >= 0 && RawBulkDataSizeBytes <= std::numeric_limits<int32>::max())
301     Вызывает NewFontFace->InitializeFromBulkData(FontFilename, Hinting, RawBulkData, (int32)RawBulkDataSizeBytes)
303   Вызывает BulkDataPtr_DEPRECATED->Unlock()
304   Записывает в BulkDataPtr_DEPRECATED значение nullptr
```

<a id="sym-1566197"></a>

## FFontData::operator ==

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 309 · function

```
bool FFontData::operator ==(const FFontData & Other) const
```

AST · строки 309–336

```
313 Если (this == &Other)
315   Возвращает true
318 Если (FontFaceAsset != Other.FontFaceAsset)
321   Возвращает false
324 Если (FontFaceAsset && FontFaceAsset == Other.FontFaceAsset)
327   Возвращает true
331 Возвращает FontFilenameHash == Other.FontFilenameHash && Hinting == Other.Hinting && LoadingPolicy == Other.LoadingPolicy && SubFaceIndex == Other.SubFaceIndex && FontFilename == Other.FontFilename
```

<a id="sym-1566198"></a>

## FFontData::operator !=

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 338 · function

```
bool FFontData::operator !=(const FFontData & Other) const
```

AST · строки 338–341

```
340 Возвращает !(*this == Other)
```

<a id="sym-1566199"></a>

## FFontData::Serialize

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 343 · function

```
bool FFontData::Serialize(FArchive & Ar)
```

AST · строки 343–389

```
345 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
347 Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::AddedFontFaceAssets)
350   Возвращает false
353 Объявляет — bool bIsCooked = Ar.IsCooking();
354 Операция — Ar << bIsCooked
356 Если (bIsCooked)
359   Объявляет — UObject* LocalFontFaceAsset = const_cast<UObject*>(ToRawPtr(FontFaceAsset));
360   Операция — Ar << LocalFontFaceAsset
361   Записывает в FontFaceAsset значение LocalFontFaceAsset
363   Если (!FontFaceAsset)
366     Операция — Ar << FontFilename
367     Операция — Ar << Hinting
368     Операция — Ar << LoadingPolicy
371   Операция — Ar << SubFaceIndex
373 Иначе
376   Объявляет — UScriptStruct* FontDataStruct = StaticStruct();
377   Если (FontDataStruct->UseBinarySerialization(Ar))
379     Вызывает FontDataStruct->SerializeBin(Ar, (uint8*)this)
381   Иначе
383     Вызывает FontDataStruct->SerializeTaggedProperties(Ar, (uint8*)this, FontDataStruct, nullptr)
387 Записывает в FontFilenameHash значение GetTypeHash(FontFilename)
388 Возвращает true
```

<a id="sym-1566200"></a>

## FFontData::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 391 · function

```
void FFontData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 391–397

```
393 Вызывает Collector.AddReferencedObject(FontFaceAsset)
394 Ветка препроцессора — #if WITH_EDITORONLY_DATA
395   Вызывает Collector.AddReferencedObject(BulkDataPtr_DEPRECATED)
```

<a id="sym-1566201"></a>

## FStandaloneCompositeFont::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 399 · function

```
void FStandaloneCompositeFont::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 399–413

```
401 Перебор — for (FTypefaceEntry& TypefaceEntry : DefaultTypeface.Fonts)
403   Вызывает TypefaceEntry.Font.AddReferencedObjects(Collector)
406 Перебор — for (FCompositeSubFont& SubFont : SubTypefaces)
408   Перебор — for (FTypefaceEntry& TypefaceEntry : SubFont.Typeface.Fonts)
410     Вызывает TypefaceEntry.Font.AddReferencedObjects(Collector)
```

<a id="sym-1566202"></a>

## FStandaloneCompositeFont::GetReferencerName

Source/Runtime/SlateCore/Private/Fonts/CompositeFont.cpp, строка 415 · function

```
FString FStandaloneCompositeFont::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FStandaloneCompositeFont". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает TEXT("FStandaloneCompositeFont")
```

<a id="sym-1566203"></a>

## UFontBulkData::UFontBulkData

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 15 · function

```
UFontBulkData::UFontBulkData()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-1566204"></a>

## UFontBulkData::Initialize

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 20 · function

```
void UFontBulkData::Initialize(const FString & InFontFilename)
```

AST · строки 20–40

```
23 Вызывает BulkData.ClearBulkDataFlags( BULKDATA_SingleUse )
25 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*InFontFilename, 0));
26 Если (Reader)
28   Объявляет — const int64 FontDataSizeBytes = Reader->TotalSize();
30   Вызывает BulkData.Lock(LOCK_READ_WRITE)
31   Объявляет — void* const LockedFontData = BulkData.Realloc(FontDataSizeBytes);
32   Вызывает Reader->Serialize(LockedFontData, FontDataSizeBytes)
33   Вызывает BulkData.Unlock()
34   Вызывает INC_DWORD_STAT_BY( STAT_SlateBulkFontDataMemory, BulkData.GetBulkDataSize() )
36 Иначе
38   Вызывает UE_LOGF(LogSlate, Warning, "Failed to load font data from '%ls'", *InFontFilename)
```

<a id="sym-1566205"></a>

## UFontBulkData::Initialize

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 42 · function

```
void UFontBulkData::Initialize(const void * const InFontData,const int64 InFontDataSizeBytes)
```

AST · строки 42–54

```
46 Вызывает BulkData.ClearBulkDataFlags( BULKDATA_SingleUse )
48 Вызывает BulkData.Lock(LOCK_READ_WRITE)
49 Объявляет — void* const LockedFontData = BulkData.Realloc(InFontDataSizeBytes);
50 Вызывает FMemory::Memcpy(LockedFontData, InFontData, InFontDataSizeBytes)
51 Вызывает BulkData.Unlock()
53 Вызывает INC_DWORD_STAT_BY( STAT_SlateBulkFontDataMemory, BulkData.GetBulkDataSize() )
```

<a id="sym-1566206"></a>

## UFontBulkData::Lock

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 56 · function

```
const void * UFontBulkData::Lock(int64 & OutFontDataSizeBytes) const
```

AST · строки 56–76

```
58 Вызывает CriticalSection.Lock()
60 Ветка препроцессора — #if STATS
61   Объявляет — bool bWasLoaded = BulkData.IsBulkDataLoaded();
64 Записывает в OutFontDataSizeBytes значение BulkData.GetBulkDataSize()
66 Объявляет — const void* Data = BulkData.LockReadOnly();
68 Ветка препроцессора — #if STATS
69   Если ( !bWasLoaded && BulkData.IsBulkDataLoaded() )
71     Вызывает INC_DWORD_STAT_BY( STAT_SlateBulkFontDataMemory, BulkData.GetBulkDataSize() )
75 Возвращает Data
```

<a id="sym-1566207"></a>

## UFontBulkData::Unlock

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 78 · function

```
void UFontBulkData::Unlock()
```

AST · строки 78–91

```
80 Объявляет — bool bWasLoaded = BulkData.IsBulkDataLoaded();
81 Объявляет — int64 BulkDataSize = BulkData.GetBulkDataSize();
82 Вызывает BulkData.Unlock()
84 Ветка препроцессора — #if STATS
85   Если ( bWasLoaded && !BulkData.IsBulkDataLoaded() )
87     Вызывает DEC_DWORD_STAT_BY( STAT_SlateBulkFontDataMemory, BulkDataSize )
90 Вызывает CriticalSection.Unlock()
```

<a id="sym-1566208"></a>

## UFontBulkData::GetBulkDataSize

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 93 · function

```
int64 UFontBulkData::GetBulkDataSize() const
```

Возвращает результат BulkData.GetBulkDataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает BulkData.GetBulkDataSize()
```

<a id="sym-1566209"></a>

## UFontBulkData::Serialize

Source/Runtime/SlateCore/Private/Fonts/FontBulkData.cpp, строка 98 · function

```
void UFontBulkData::Serialize(FArchive & Ar)
```

AST · строки 98–120

```
100 Вызывает Super::Serialize(Ar)
102 Если (Ar.IsSaving())
104   Вызывает BulkData.SetBulkDataFlags(BULKDATA_SerializeCompressed)
107 Вызывает BulkData.Serialize(Ar, this, INDEX_NONE, false)
109 Если ( !GIsEditor && Ar.IsLoading() )
111   Вызывает BulkData.SetBulkDataFlags( BULKDATA_SingleUse )
114 Ветка препроцессора — #if STATS
115   Если ( Ar.IsLoading() && BulkData.IsBulkDataLoaded() )
117     Вызывает INC_DWORD_STAT_BY( STAT_SlateBulkFontDataMemory, BulkData.GetBulkDataSize() )
```

<a id="sym-1566210"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_SlateFontMeasureCacheMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1566211"></a>

## OnSlateSdfTextEnablementChanged

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 80 · prototype

```
void OnSlateSdfTextEnablementChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566213)

<a id="sym-1566212"></a>

## IsSlateSdfTextFeatureEnabled

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 91 · function

```
bool IsSlateSdfTextFeatureEnabled()
```

AST · строки 91–94

```
93 Возвращает bSlateSdfTextEnable
```

<a id="sym-1566213"></a>

## OnSlateSdfTextEnablementChanged

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 96 · function

```
void OnSlateSdfTextEnablementChanged(IConsoleVariable *)
```

AST · строки 96–105

```
98 Если (FSlateApplicationBase::IsInitialized())
100   Если (const FSlateRenderer* Renderer = FSlateApplicationBase::Get().GetRenderer())
102     Вызывает Renderer->GetFontCache()->RequestFlushCache(TEXT("Value of UI.SlateSDFText.Enable changed."))
```

<a id="sym-1566214"></a>

## GetDefaultTextShapingMethod

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 107 · function

```
ETextShapingMethod GetDefaultTextShapingMethod()
```

AST · строки 107–115

```
109 Объявляет — const int32 DefaultTextShapingMethodAsInt = CVarDefaultTextShapingMethod.AsVariable()->GetInt();
110 Если (DefaultTextShapingMethodAsInt >= static_cast<int32>(ETextShapingMethod::Auto) && DefaultTextShapingMethodAsInt <= static_cast<int32>(ETextShapingMethod::FullShaping))
112   Возвращает static_cast<ETextShapingMethod>(DefaultTextShapingMethodAsInt)
114 Возвращает ETextShapingMethod::Auto
```

<a id="sym-1566215"></a>

## FShapedGlyphEntry::HasValidGlyph

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 118 · function

```
bool FShapedGlyphEntry::HasValidGlyph() const
```

AST · строки 118–130

```
120 Ветка препроцессора — #if WITH_FREETYPE
121   Объявляет — TSharedPtr<FFreeTypeFace> FontFacePin = FontFaceData ? FontFaceData->FontFace.Pin() : nullptr;
122   Если (FontFacePin && GlyphIndex != 0)
124     Объявляет — const uint32 InvalidSubCharGlyphIndex = FT_Get_Char_Index(FontFacePin->GetFace(), SlateFontRendererUtils::InvalidSubChar);
125     Возвращает GlyphIndex != InvalidSubCharGlyphIndex
129 Возвращает false
```

<a id="sym-1566216"></a>

## FShapedGlyphEntry::GetBitmapRenderScale

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 132 · function

```
float FShapedGlyphEntry::GetBitmapRenderScale() const
```

Выбирает возвращаемое выражение по условию FontFaceData. При истинном условии вычисляется FontFaceData->BitmapRenderScale, при ложном — 1.0f.

AST · строки 132–135

```
134 Возвращает FontFaceData ? FontFaceData->BitmapRenderScale : 1.0f
```

<a id="sym-1566217"></a>

## FShapedGlyphEntryKey::FShapedGlyphEntryKey

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 138 · function

```
FShapedGlyphEntryKey::FShapedGlyphEntryKey(const FShapedGlyphFaceData & InFontFaceData,uint32 InGlyphIndex,const FFontOutlineSettings & InOutlineSettings)
```

AST · строки 138–160

```
139 Инициализирует — : FontFace(InFontFaceData.FontFace) , OutlineMiteredCorners(InOutlineSettings.bMiteredCorners) , OutlineSeparateFillAlpha(InOutlineSettings.bSeparateFillAlpha) , GlyphIndex(InGlyphIndex) , KeyHash(0) , FontSkew(InFontFaceData.FontSkew)
146 Ветка препроцессора — #if WITH_FREETYPE
147   Записывает в FontRenderSize значение FreeTypeUtils::ComputeFontPixelSize(InFontFaceData.FontSize, InFontFaceData.FontScale)
148   Ветка препроцессора — #else
149     Записывает в FontRenderSize значение 0
151 Записывает в OutlineRenderSize значение FMath::TruncToInt(FMath::RoundToFloat(InOutlineSettings.OutlineSize * InFontFaceData.FontScale))
153 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontFace))
154 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontRenderSize))
155 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineRenderSize))
156 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineMiteredCorners))
157 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineSeparateFillAlpha))
158 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(GlyphIndex))
159 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontSkew))
```

<a id="sym-1566218"></a>

## FSdfGlyphEntryKey::FSdfGlyphEntryKey

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 166 · function

```
FSdfGlyphEntryKey::FSdfGlyphEntryKey(const TWeakPtr<FFreeTypeFace> InFontFace,uint32 InGlyphIndex,ESlateFontAtlasContentType InAtlasContentType,int32 InPpem,float InEmOuterSpread,float InEmInnerSpread)
```

AST · строки 166–179

```
167 Инициализирует — : FontFace(InFontFace) , GlyphIndex(InGlyphIndex) , AtlasContentType(InAtlasContentType) , Ppem(InPpem) , SpreadCategory(GetSpreadCategory(InEmOuterSpread, InEmInnerSpread)) , KeyHash(0)
174 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontFace))
175 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(GlyphIndex))
176 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(AtlasContentType))
177 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Ppem))
178 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(SpreadCategory))
```

<a id="sym-1566219"></a>

## FSdfGlyphEntryKey::GetSpreadCategory

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 181 · function

```
int32 FSdfGlyphEntryKey::GetSpreadCategory(float InEmOuterSpread,float InEmInnerSpread)
```

AST · строки 181–185

```
183 Операция — (void) InEmInnerSpread
184 Возвращает FMath::FloorToInt(FMath::Loge(InEmOuterSpread))
```

<a id="sym-1566220"></a>

## FSdfGlyphTaskKey::FSdfGlyphTaskKey

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 187 · function

```
FSdfGlyphTaskKey::FSdfGlyphTaskKey(const FSdfGlyphEntryKey & InSdfGlyphEntryKey,float InEmOuterSpread,float InEmInnerSpread)
```

AST · строки 187–196

```
188 Инициализирует — : SdfGlyphEntryKey(InSdfGlyphEntryKey) , EmOuterSpread(InEmOuterSpread) , EmInnerSpread(InEmInnerSpread) , KeyHash(0)
193 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(SdfGlyphEntryKey))
194 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(EmOuterSpread))
195 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(EmInnerSpread))
```

<a id="sym-1566221"></a>

## FShapedGlyphSequence::FShapedGlyphSequence

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 202 · function

```
FShapedGlyphSequence::FShapedGlyphSequence(TArray<FShapedGlyphEntry> InGlyphsToRender,const int16 InTextBaseline,const uint16 InMaxTextHeight,const UObject * InFontMaterial,const bool InMaterialIsStencil,const FFontOutlineSettings & InOutlineSettings,const FSourceTextRange & InSourceTextRange)
```

AST · строки 202–291

```
203 Инициализирует — : GlyphsToRender(MoveTemp(InGlyphsToRender)) , TextBaseline(InTextBaseline) , MaxTextHeight(InMaxTextHeight) , bMaterialIsStencil(InMaterialIsStencil) , FontMaterial(InFontMaterial) , OutlineSettings(InOutlineSettings) , SequenceWidth(0) , GlyphFontFaces() , SourceIndicesToGlyphData(InSourceTextRange) , CachedFontSkew(GlyphsToRender.Num() > 0 ? GlyphsToRender[0].FontFaceData->FontSkew : 0.f)
214 Объявляет — const int32 NumGlyphsToRender = GlyphsToRender.Num();
215 Цикл — for (int32 CurrentGlyphIndex = 0; CurrentGlyphIndex < NumGlyphsToRender; ++CurrentGlyphIndex)
217   Объявляет — const FShapedGlyphEntry& CurrentGlyph = GlyphsToRender[CurrentGlyphIndex];
218   Вызывает check(FMath::IsNearlyEqual(CachedFontSkew, CurrentGlyph.FontFaceData->FontSkew))
220   Если (CurrentGlyph.FontFaceData->FontFace.IsValid())
222     Вызывает GlyphFontFaces.AddUnique(CurrentGlyph.FontFaceData->FontFace)
226   Обновляет SequenceWidth операцией += с CurrentGlyph.XAdvance
228   Объявляет — FSourceIndexToGlyphData* SourceIndexToGlyphData = SourceIndicesToGlyphData.GetGlyphData(CurrentGlyph.SourceIndex);
231   Если (!SourceIndexToGlyphData)
234     Вызывает UE_LOGF(LogSlate, Warning, "No Glyph! Index %i. Valid %i, %i, Valid Glyph %i, Visible %i, Num %i, Grapheme %i, Dir %u", CurrentGlyph.SourceIndex, SourceIndicesToGlyphData.GetSourceTextStartIndex(), SourceIndicesToGlyphData.GetSourceTextEndIndex(), CurrentGlyph.HasValidGlyph(), CurrentGlyph.bIsVisible, CurrentGlyph.NumCharactersInGlyph, CurrentGlyph.NumGraphemeClustersInGlyph, int(CurrentGlyph.TextDirection))
244     Ветка препроцессора — #if WITH_FREETYPE
246       Если (CurrentGlyph.FontFaceData.IsValid())
248         Если (TSharedPtr<FFreeTypeFace> FontFacePtr = CurrentGlyph.FontFaceData->FontFace.Pin())
250           Объявляет — FT_Face FontFace = FontFacePtr->GetFace();
251           Вызывает UE_LOGF(LogSlate, Warning, "Font missing Gylph. Valid %i, Loading %i", FontFacePtr->IsFaceValid(), FontFacePtr->IsFaceLoading())
258     Если (!CurrentGlyph.HasValidGlyph() || !CurrentGlyph.bIsVisible)
260       Переходит к следующей итерации — continue;
264   Вызывает checkSlow(SourceIndexToGlyphData)
265   Если (SourceIndexToGlyphData->IsValid())
268     Вызывает SourceIndexToGlyphData->AdditionalGlyphIndices.Add(CurrentGlyphIndex)
270   Иначе
272     Записывает в *SourceIndexToGlyphData значение FSourceIndexToGlyphData(CurrentGlyphIndex)
276 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_SHAPED_GLYPH_SEQUENCE
277   Если (FontMaterial)
279     Записывает в FontMaterialWeakPtr значение FontMaterial
280     Записывает в DebugFontMaterialName значение FontMaterial->GetFName()
282   Если (OutlineSettings.OutlineMaterial)
284     Записывает в OutlineMaterialWeakPtr значение OutlineSettings.OutlineMaterial
285     Записывает в DebugOutlineMaterialName значение OutlineSettings.OutlineMaterial->GetFName()
290 Вызывает INC_MEMORY_STAT_BY(STAT_SlateShapedGlyphSequenceMemory, GetAllocatedSize())
```

<a id="sym-1566222"></a>

## FShapedGlyphSequence::~FShapedGlyphSequence

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 293 · function

```
FShapedGlyphSequence::~FShapedGlyphSequence()
```

AST · строки 293–297

```
296 Вызывает DEC_MEMORY_STAT_BY(STAT_SlateShapedGlyphSequenceMemory, GetAllocatedSize())
```

<a id="sym-1566223"></a>

## FShapedGlyphSequence::GetAllocatedSize

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 299 · function

```
SIZE_T FShapedGlyphSequence::GetAllocatedSize() const
```

AST · строки 299–302

```
301 Возвращает GlyphsToRender.GetAllocatedSize() + GlyphFontFaces.GetAllocatedSize() + SourceIndicesToGlyphData.GetAllocatedSize()
```

<a id="sym-1566224"></a>

## FShapedGlyphSequence::IsDirty

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 304 · function

```
bool FShapedGlyphSequence::IsDirty() const
```

AST · строки 304–315

```
306 Перебор — for (const auto& GlyphFontFace : GlyphFontFaces)
308   Если (!GlyphFontFace.IsValid())
310     Возвращает true
314 Возвращает false
```

<a id="sym-1566225"></a>

## FShapedGlyphSequence::GetFontSkew

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 317 · function

```
float FShapedGlyphSequence::GetFontSkew() const
```

AST · строки 317–320

```
319 Возвращает CachedFontSkew
```

<a id="sym-1566226"></a>

## FShapedGlyphSequence::GetMeasuredWidth

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 322 · function

```
int32 FShapedGlyphSequence::GetMeasuredWidth() const
```

AST · строки 322–325

```
324 Возвращает SequenceWidth
```

<a id="sym-1566227"></a>

## FShapedGlyphSequence::GetMeasuredWidth

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 327 · function

```
TOptional<int32> FShapedGlyphSequence::GetMeasuredWidth(const int32 InStartIndex,const int32 InEndIndex,const bool InIncludeKerningWithPrecedingGlyph) const
```

AST · строки 327–349

```
329 Объявляет — int32 MeasuredWidth = 0;
331 Если (InIncludeKerningWithPrecedingGlyph && InStartIndex > 0)
333   Объявляет — const TOptional<int8> Kerning = GetKerning(InStartIndex - 1);
334   Обновляет MeasuredWidth операцией += с Kerning.Get(0)
337 Объявляет — auto GlyphCallback = [&](const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex) -> bool { MeasuredWidth += CurrentGlyph.XAdvance; return true; };
343 Если (EnumerateLogicalGlyphsInSourceRange(InStartIndex, InEndIndex, GlyphCallback) == EEnumerateGlyphsResult::EnumerationComplete)
345   Возвращает MeasuredWidth
348 Возвращает TOptional<int32>()
```

<a id="sym-1566228"></a>

## FShapedGlyphSequence::GetMeasuredWidth::__anonefcfec480102

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 338 · function

```
bool FShapedGlyphSequence::GetMeasuredWidth::__anonefcfec480102(const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex)
```

Лямбда AST · строки 338–341

```
337 Захват лямбды — [&]
339 Обновляет MeasuredWidth операцией += с CurrentGlyph.XAdvance
340 Возвращает true
```

<a id="sym-1566229"></a>

## FShapedGlyphSequence::GetGlyphAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 351 · function

```
FShapedGlyphSequence::FGlyphOffsetResult FShapedGlyphSequence::GetGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InHorizontalOffset,const int32 InStartOffset) const
```

AST · строки 351–387

```
353 Если (GlyphsToRender.Num() == 0)
355   Возвращает FGlyphOffsetResult()
358 Объявляет — int32 CurrentOffset = InStartOffset;
359 Объявляет — const FShapedGlyphEntry* MatchedGlyph = nullptr;
361 Объявляет — const int32 NumGlyphsToRender = GlyphsToRender.Num();
362 Цикл — for (int32 CurrentGlyphIndex = 0; CurrentGlyphIndex < NumGlyphsToRender; ++CurrentGlyphIndex)
364   Объявляет — const FShapedGlyphEntry& CurrentGlyph = GlyphsToRender[CurrentGlyphIndex];
366   Если (HasFoundGlyphAtOffset(InFontCache, InHorizontalOffset, CurrentGlyph, CurrentGlyphIndex, /*InOut*/CurrentOffset, /*Out*/MatchedGlyph))
368     Выходит из ближайшего цикла или switch — break;
373 Если (MatchedGlyph)
375   Возвращает FGlyphOffsetResult(MatchedGlyph, CurrentOffset)
379 Если (GlyphsToRender.Last().TextDirection == TextBiDi::ETextDirection::LeftToRight)
381   Возвращает FGlyphOffsetResult(SourceIndicesToGlyphData.GetSourceTextEndIndex())
383 Иначе
385   Возвращает FGlyphOffsetResult(SourceIndicesToGlyphData.GetSourceTextStartIndex())
```

<a id="sym-1566230"></a>

## FShapedGlyphSequence::GetGlyphAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 389 · function

```
TOptional<FShapedGlyphSequence::FGlyphOffsetResult> FShapedGlyphSequence::GetGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InStartIndex,const int32 InEndIndex,const int32 InHorizontalOffset,const int32 InStartOffset,const bool InIncludeKerningWithPrecedingGlyph) const
```

AST · строки 389–438

```
391 Объявляет — int32 CurrentOffset = InStartOffset;
392 Объявляет — const FShapedGlyphEntry* MatchedGlyph = nullptr;
393 Объявляет — const FShapedGlyphEntry* RightmostGlyph = nullptr;
395 Если (InIncludeKerningWithPrecedingGlyph && InStartIndex > 0)
397   Объявляет — const TOptional<int8> Kerning = GetKerning(InStartIndex - 1);
398   Обновляет CurrentOffset операцией += с Kerning.Get(0)
401 Объявляет — auto GlyphCallback = [&](const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex) -> bool { if (HasFoundGlyphAtOffset(InFontCache, InHorizontalOffset, CurrentGlyph, CurrentGlyphIndex, /*InOut*/CurrentOffset, /*Out*/MatchedGlyph)) { return false; // triggers the enumeration to abort } RightmostGlyph = &CurrentGlyph; return true; };
412 Если (EnumerateVisualGlyphsInSourceRange(InStartIndex, InEndIndex, GlyphCallback) != EEnumerateGlyphsResult::EnumerationFailed)
415   Если (MatchedGlyph)
417     Возвращает FGlyphOffsetResult(MatchedGlyph, CurrentOffset)
421   Если (!RightmostGlyph || RightmostGlyph->TextDirection == TextBiDi::ETextDirection::LeftToRight)
423     Если (InEndIndex >= SourceIndicesToGlyphData.GetSourceTextStartIndex() && InEndIndex <= SourceIndicesToGlyphData.GetSourceTextEndIndex())
425       Возвращает FGlyphOffsetResult(InEndIndex)
428   Иначе
430     Если (InStartIndex >= SourceIndicesToGlyphData.GetSourceTextStartIndex() && InStartIndex <= SourceIndicesToGlyphData.GetSourceTextEndIndex())
432       Возвращает FGlyphOffsetResult(InStartIndex)
437 Возвращает TOptional<FGlyphOffsetResult>()
```

<a id="sym-1566231"></a>

## FShapedGlyphSequence::GetGlyphAtOffset::__anonefcfec480202

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 402 · function

```
bool FShapedGlyphSequence::GetGlyphAtOffset::__anonefcfec480202(const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex)
```

Лямбда AST · строки 402–410

```
401 Захват лямбды — [&]
403 Если (HasFoundGlyphAtOffset(InFontCache, InHorizontalOffset, CurrentGlyph, CurrentGlyphIndex, /*InOut*/CurrentOffset, /*Out*/MatchedGlyph))
405   Возвращает false
408 Записывает в RightmostGlyph значение &CurrentGlyph
409 Возвращает true
```

<a id="sym-1566232"></a>

## FShapedGlyphSequence::HasFoundGlyphAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 440 · function

```
bool FShapedGlyphSequence::HasFoundGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InHorizontalOffset,const FShapedGlyphEntry & InCurrentGlyph,const int32 InCurrentGlyphIndex,int32 & InOutCurrentOffset,const FShapedGlyphEntry * & OutMatchedGlyph) const
```

AST · строки 440–501

```
443 Если (InCurrentGlyph.NumCharactersInGlyph == 0)
445   Возвращает false
449 Объявляет — int32 TotalGlyphSpacing = 0;
450 Объявляет — int32 TotalGlyphAdvance = 0;
451 Цикл — for (int32 SubGlyphIndex = InCurrentGlyphIndex;; ++SubGlyphIndex)
453   Объявляет — const FShapedGlyphEntry& SubGlyph = GlyphsToRender[SubGlyphIndex];
454   Объявляет — int16 HorizontalOffset = 0;
456   Если (SubGlyph.bIsVisible)
458     Объявляет — const FShapedGlyphFontAtlasData SubGlyphAtlasData = InFontCache.GetShapedGlyphFontAtlasData(SubGlyph, FFontOutlineSettings::NoOutline);
459     Записывает в HorizontalOffset значение SubGlyphAtlasData.HorizontalOffset
462   Обновляет TotalGlyphSpacing операцией += с HorizontalOffset + SubGlyph.XAdvance
463   Обновляет TotalGlyphAdvance операцией += с SubGlyph.XAdvance
465   Объявляет — const bool bIsWithinGlyphCluster = GlyphsToRender.IsValidIndex(SubGlyphIndex + 1) && SubGlyph.SourceIndex == GlyphsToRender[SubGlyphIndex + 1].SourceIndex;
466   Если (!bIsWithinGlyphCluster)
468     Выходит из ближайшего цикла или switch — break;
473 Объявляет — const int32 GlyphWidthToTest = (InCurrentGlyph.NumGraphemeClustersInGlyph > 1) ? TotalGlyphSpacing : TotalGlyphSpacing / 2;
476 Если (InHorizontalOffset < (InOutCurrentOffset + GlyphWidthToTest))
478   Если (InCurrentGlyph.TextDirection == TextBiDi::ETextDirection::LeftToRight)
480     Записывает в OutMatchedGlyph значение &InCurrentGlyph
482   Иначе
485     Объявляет — const int32 PreviousGlyphIndex = InCurrentGlyphIndex - 1;
486     Если (GlyphsToRender.IsValidIndex(PreviousGlyphIndex))
488       Записывает в OutMatchedGlyph значение &GlyphsToRender[PreviousGlyphIndex]
490     Иначе
492       Записывает в OutMatchedGlyph значение &InCurrentGlyph
496   Возвращает true
499 Обновляет InOutCurrentOffset операцией += с TotalGlyphAdvance
500 Возвращает false
```

<a id="sym-1566233"></a>

## FShapedGlyphSequence::GetKerning

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 503 · function

```
TOptional<int8> FShapedGlyphSequence::GetKerning(const int32 InIndex) const
```

AST · строки 503–515

```
505 Объявляет — const FSourceIndexToGlyphData* SourceIndexToGlyphData = SourceIndicesToGlyphData.GetGlyphData(InIndex);
506 Если (SourceIndexToGlyphData && SourceIndexToGlyphData->IsValid())
508   Объявляет — const FShapedGlyphEntry& CurrentGlyph = GlyphsToRender[SourceIndexToGlyphData->GlyphIndex];
509   Вызывает checkSlow(CurrentGlyph.SourceIndex == InIndex)
510   Возвращает CurrentGlyph.Kerning
514 Возвращает TOptional<int8>()
```

<a id="sym-1566234"></a>

## FShapedGlyphSequence::GetSubSequence

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 517 · function

```
FShapedGlyphSequencePtr FShapedGlyphSequence::GetSubSequence(const int32 InStartIndex,const int32 InEndIndex) const
```

AST · строки 517–540

```
519 Объявляет — TArray<FShapedGlyphEntry> SubGlyphsToRender;
520 Вызывает SubGlyphsToRender.Reserve(InEndIndex - InStartIndex)
522 Объявляет — FSourceTextRange SubSequenceRange(InStartIndex, InEndIndex - InStartIndex);
524 Объявляет — auto GlyphCallback = [&SubGlyphsToRender, &SubSequenceRange](const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex) -> bool { SubGlyphsToRender.Add(CurrentGlyph); SubSequenceRange.TextStart = FMath::Min(SubSequenceRange.TextStart, CurrentGlyph.SourceIndex); SubSequenceRange.TextLen = FMath::Max(SubSequenceRange.TextLen, static_cast<int32>(CurrentGlyph.NumCharactersInGlyph)); return true; };
534 Если (EnumerateVisualGlyphsInSourceRange(InStartIndex, InEndIndex, GlyphCallback) == EEnumerateGlyphsResult::EnumerationComplete)
536   Возвращает MakeShared<FShapedGlyphSequence>(MoveTemp(SubGlyphsToRender), TextBaseline, MaxTextHeight, FontMaterial, bMaterialIsStencil, OutlineSettings, SubSequenceRange)
539 Возвращает nullptr
```

<a id="sym-1566235"></a>

## FShapedGlyphSequence::GetSubSequence::__anonefcfec480302

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 525 · function

```
bool FShapedGlyphSequence::GetSubSequence::__anonefcfec480302(const FShapedGlyphEntry& CurrentGlyph, int32 CurrentGlyphIndex)
```

Лямбда AST · строки 525–532

```
524 Захват лямбды — [&SubGlyphsToRender, &SubSequenceRange]
526 Вызывает SubGlyphsToRender.Add(CurrentGlyph)
528 Записывает в SubSequenceRange.TextStart значение FMath::Min(SubSequenceRange.TextStart, CurrentGlyph.SourceIndex)
529 Записывает в SubSequenceRange.TextLen значение FMath::Max(SubSequenceRange.TextLen, static_cast<int32>(CurrentGlyph.NumCharactersInGlyph))
531 Возвращает true
```

<a id="sym-1566236"></a>

## FShapedGlyphSequence::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 542 · function

```
void FShapedGlyphSequence::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 542–572

```
544 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_SHAPED_GLYPH_SEQUENCE
545   Если (GSlateCheckUObjectShapedGlyphSequence)
548     Объявляет — const bool bEvenIfPendingKill = true;
550     Объявляет — const bool bThreadSafe = true;
551     Если (!DebugFontMaterialName.IsNone())
553       Объявляет — const UObject* FontMaterialPin = FontMaterialWeakPtr.GetEvenIfUnreachable();
554       Если (FontMaterial != FontMaterialPin)
556         Вызывает UE_LOGF(LogSlate, Fatal, "Material % ls has become invalid. This means the FShapedGlyphSequence::FontMaterial was garbage collected while slate was using it", *DebugFontMaterialName.ToString())
559     Если (!DebugOutlineMaterialName.IsNone())
561       Объявляет — const UObject* OutlineMaterialPin = OutlineMaterialWeakPtr.GetEvenIfUnreachable();
562       Если (OutlineSettings.OutlineMaterial != OutlineMaterialPin)
564         Вызывает UE_LOGF(LogSlate, Fatal, "Material %ls has become invalid. This means the FShapedGlyphSequence::OutlineSettings::OutlineMaterial was garbage collected while slate was using it", *DebugOutlineMaterialName.ToString())
570 Вызывает Collector.AddReferencedObject(FontMaterial)
571 Вызывает Collector.AddReferencedObject(OutlineSettings.OutlineMaterial)
```

<a id="sym-1566237"></a>

## FShapedGlyphSequence::EnumerateLogicalGlyphsInSourceRange

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 574 · function

```
FShapedGlyphSequence::EEnumerateGlyphsResult FShapedGlyphSequence::EnumerateLogicalGlyphsInSourceRange(const int32 InStartIndex,const int32 InEndIndex,const FForEachShapedGlyphEntryCallback & InGlyphCallback) const
```

AST · строки 574–611

```
576 Если (InStartIndex == InEndIndex)
579   Возвращает EEnumerateGlyphsResult::EnumerationComplete
583 Объявляет — int32 SourceIndex = InStartIndex;
584 Цикл с условием — while (SourceIndex < InEndIndex)
587   Объявляет — const FSourceIndexToGlyphData* SourceIndexToGlyphData = SourceIndicesToGlyphData.GetGlyphData(SourceIndex);
588   Если (!(SourceIndexToGlyphData && SourceIndexToGlyphData->IsValid()))
590     Возвращает EEnumerateGlyphsResult::EnumerationFailed
594   Объявляет — const int32 StartGlyphIndex = SourceIndexToGlyphData->GetLowestGlyphIndex();
595   Объявляет — const int32 EndGlyphIndex = SourceIndexToGlyphData->GetHighestGlyphIndex();
596   Цикл — for (int32 CurrentGlyphIndex = StartGlyphIndex; CurrentGlyphIndex <= EndGlyphIndex; ++CurrentGlyphIndex)
598     Объявляет — const FShapedGlyphEntry& CurrentGlyph = GlyphsToRender[CurrentGlyphIndex];
600     Если (!InGlyphCallback(CurrentGlyph, CurrentGlyphIndex))
602       Возвращает EEnumerateGlyphsResult::EnumerationAborted
606     Обновляет SourceIndex операцией += с CurrentGlyph.NumCharactersInGlyph
610 Возвращает (SourceIndex == InEndIndex) ? EEnumerateGlyphsResult::EnumerationComplete : EEnumerateGlyphsResult::EnumerationFailed
```

<a id="sym-1566238"></a>

## FShapedGlyphSequence::EnumerateVisualGlyphsInSourceRange

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 613 · function

```
FShapedGlyphSequence::EEnumerateGlyphsResult FShapedGlyphSequence::EnumerateVisualGlyphsInSourceRange(const int32 InStartIndex,const int32 InEndIndex,const FForEachShapedGlyphEntryCallback & InGlyphCallback) const
```

AST · строки 613–689

```
615 Если (InStartIndex == InEndIndex)
618   Возвращает EEnumerateGlyphsResult::EnumerationComplete
622 Объявляет — const FSourceIndexToGlyphData* StartSourceIndexToGlyphData = SourceIndicesToGlyphData.GetGlyphData(InStartIndex);
623 Объявляет — const FSourceIndexToGlyphData* EndSourceIndexToGlyphData = SourceIndicesToGlyphData.GetGlyphData(InEndIndex - 1);
626 Если ((StartSourceIndexToGlyphData && StartSourceIndexToGlyphData->IsValid()) && !(EndSourceIndexToGlyphData && EndSourceIndexToGlyphData->IsValid()))
628   Объявляет — const FShapedGlyphEntry& StartGlyph = GlyphsToRender[StartSourceIndexToGlyphData->GlyphIndex];
630   Объявляет — const int32 GlyphEndSourceIndex = StartGlyph.SourceIndex + StartGlyph.NumCharactersInGlyph;
631   Если (GlyphEndSourceIndex == InEndIndex)
633     Записывает в EndSourceIndexToGlyphData значение StartSourceIndexToGlyphData
638 Если (!(StartSourceIndexToGlyphData && StartSourceIndexToGlyphData->IsValid() && EndSourceIndexToGlyphData && EndSourceIndexToGlyphData->IsValid()))
640   Возвращает EEnumerateGlyphsResult::EnumerationFailed
644 Объявляет — int32 StartGlyphIndex = INDEX_NONE;
645 Объявляет — int32 EndGlyphIndex = INDEX_NONE;
646 Если (StartSourceIndexToGlyphData->GlyphIndex <= EndSourceIndexToGlyphData->GlyphIndex)
648   Записывает в StartGlyphIndex значение StartSourceIndexToGlyphData->GetLowestGlyphIndex()
649   Записывает в EndGlyphIndex значение EndSourceIndexToGlyphData->GetHighestGlyphIndex()
651 Иначе
653   Записывает в StartGlyphIndex значение EndSourceIndexToGlyphData->GetLowestGlyphIndex()
654   Записывает в EndGlyphIndex значение StartSourceIndexToGlyphData->GetHighestGlyphIndex()
656 Вызывает check(StartGlyphIndex <= EndGlyphIndex)
658 Объявляет — bool bStartIndexInRange = SourceIndicesToGlyphData.GetSourceTextStartIndex() == InStartIndex;
659 Объявляет — bool bEndIndexInRange = SourceIndicesToGlyphData.GetSourceTextEndIndex() == InEndIndex;
662 Цикл — for (int32 CurrentGlyphIndex = StartGlyphIndex; CurrentGlyphIndex <= EndGlyphIndex; ++CurrentGlyphIndex)
664   Объявляет — const FShapedGlyphEntry& CurrentGlyph = GlyphsToRender[CurrentGlyphIndex];
666   Если (!bStartIndexInRange || !bEndIndexInRange)
668     Объявляет — const int32 GlyphStartSourceIndex = CurrentGlyph.SourceIndex;
669     Объявляет — const int32 GlyphEndSourceIndex = CurrentGlyph.SourceIndex + CurrentGlyph.NumCharactersInGlyph;
671     Если (!bStartIndexInRange && GlyphStartSourceIndex == InStartIndex)
673       Записывает в bStartIndexInRange значение true
676     Если (!bEndIndexInRange && GlyphEndSourceIndex == InEndIndex)
678       Записывает в bEndIndexInRange значение true
682   Если (!InGlyphCallback(CurrentGlyph, CurrentGlyphIndex))
684     Возвращает EEnumerateGlyphsResult::EnumerationAborted
688 Возвращает (bStartIndexInRange && bEndIndexInRange) ? EEnumerateGlyphsResult::EnumerationComplete : EEnumerateGlyphsResult::EnumerationFailed
```

<a id="sym-1566239"></a>

## FCharacterList::FCharacterList

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 691 · function

```
FCharacterList::FCharacterList(const FSlateFontKey & InFontKey,FSlateFontCache & InFontCache)
```

AST · строки 691–707

```
692 Инициализирует — : FontKey( InFontKey ) , FontCache( InFontCache ) #if WITH_EDITORONLY_DATA , CompositeFontHistoryRevision( INDEX_NONE ) #endif // WITH_EDITORONLY_DATA , MaxHeight( 0 ) , Baseline( 0 )
700 Ветка препроцессора — #if WITH_EDITORONLY_DATA
701   Объявляет — const FCompositeFont* const CompositeFont = InFontKey.GetFontInfo().GetCompositeFont();
702   Если ( CompositeFont )
704     Записывает в CompositeFontHistoryRevision значение CompositeFont->HistoryRevision
```

<a id="sym-1566240"></a>

## FCharacterList::IsStale

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 710 · function

```
bool FCharacterList::IsStale() const
```

AST · строки 710–714

```
712 Объявляет — const FCompositeFont* const CompositeFont = FontKey.GetFontInfo().GetCompositeFont();
713 Возвращает CompositeFontHistoryRevision != (CompositeFont ? CompositeFont->HistoryRevision : INDEX_NONE)
```

<a id="sym-1566241"></a>

## FCharacterList::GetKerning

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 717 · function

```
int8 FCharacterList::GetKerning(TCHAR FirstChar,TCHAR SecondChar,const EFontFallback MaxFontFallback)
```

AST · строки 717–722

```
719 Объявляет — const FCharacterEntry& First = GetCharacter(FirstChar, MaxFontFallback);
720 Объявляет — const FCharacterEntry& Second = GetCharacter(SecondChar, MaxFontFallback);
721 Возвращает GetKerning(First, Second)
```

<a id="sym-1566242"></a>

## FCharacterList::GetKerning

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 724 · function

```
int8 FCharacterList::GetKerning(const FCharacterEntry & FirstCharacterEntry,const FCharacterEntry & SecondCharacterEntry)
```

AST · строки 724–747

```
726 Ветка препроцессора — #if WITH_FREETYPE
728   Если (FirstCharacterEntry.Valid && SecondCharacterEntry.Valid && FirstCharacterEntry.FontData && FirstCharacterEntry.HasKerning && *FirstCharacterEntry.FontData == *SecondCharacterEntry.FontData )
735     Объявляет — const TSharedPtr<FFreeTypeKerningCache>& KerningCache = FirstCharacterEntry.KerningCache;
736     Если (KerningCache)
738       Объявляет — FT_Vector KerningVector;
739       Если (KerningCache->FindOrCache(FirstCharacterEntry.GlyphIndex, SecondCharacterEntry.GlyphIndex, KerningVector))
741         Возвращает FreeTypeUtils::Convert26Dot6ToRoundedPixel<int8>(KerningVector.x)
746 Возвращает 0
```

<a id="sym-1566243"></a>

## FCharacterList::GetMaxHeight

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 749 · function

```
uint16 FCharacterList::GetMaxHeight() const
```

AST · строки 749–757

```
751 Если ( MaxHeight == 0 )
753   Записывает в MaxHeight значение FontCache.GetMaxCharacterHeight( FontKey.GetFontInfo(), FontKey.GetScale() )
756 Возвращает MaxHeight
```

<a id="sym-1566244"></a>

## FCharacterList::GetBaseline

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 759 · function

```
int16 FCharacterList::GetBaseline() const
```

AST · строки 759–767

```
761 Если (Baseline == 0)
763   Записывает в Baseline значение FontCache.GetBaseline( FontKey.GetFontInfo(), FontKey.GetScale() )
766 Возвращает Baseline
```

<a id="sym-1566245"></a>

## FCharacterList::CanCacheCharacter

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 769 · function

```
bool FCharacterList::CanCacheCharacter(TCHAR Character,const EFontFallback MaxFontFallback) const
```

AST · строки 769–786

```
771 Объявляет — bool bReturnVal = false;
773 Если (Character == SlateFontRendererUtils::InvalidSubChar)
775   Записывает в bReturnVal значение true
777 Иначе
779   Объявляет — float SubFontScalingFactor = 1.0f;
780   Объявляет — const FFontData& FontData = FontCache.CompositeFontCache->GetFontDataForCodepoint(FontKey.GetFontInfo(), Character, SubFontScalingFactor);
782   Записывает в bReturnVal значение FontCache.FontRenderer->CanLoadCodepoint(FontData, Character, MaxFontFallback)
785 Возвращает bReturnVal
```

<a id="sym-1566246"></a>

## FCharacterList::GetCharacter

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 788 · function

```
const FCharacterEntry & FCharacterList::GetCharacter(TCHAR Character,const EFontFallback MaxFontFallback)
```

Границы Ctags · строки 788–819

```
790 Ветка препроцессора — #if WITH_FREETYPE
791   Если (const FCharacterEntry* const FoundEntry = MappedEntries.Find(Character))
794     Если (Character == SlateFontRendererUtils::InvalidSubChar || MaxFontFallback >= FoundEntry->FallbackLevel)
796       Возвращает *FoundEntry
799   Иначе
799     Если (CanCacheCharacter(Character, MaxFontFallback))
801       Если (const FCharacterEntry* NewEntry = CacheCharacter(Character))
803         Возвращает *NewEntry
809   Если (Character != SlateFontRendererUtils::InvalidSubChar)
811     Возвращает GetCharacter(SlateFontRendererUtils::InvalidSubChar, MaxFontFallback)
817 Объявляет — static const FCharacterEntry Invalid{};
818 Возвращает Invalid
```

<a id="sym-1566247"></a>

## FCharacterList::CacheCharacter

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 821 · function

```
const FCharacterEntry * FCharacterList::CacheCharacter(TCHAR Character)
```

AST · строки 821–916

```
823 Ветка препроцессора — #if WITH_FREETYPE
826   Объявляет — const FSlateFontInfo& FontInfo = FontKey.GetFontInfo();
829   Объявляет — float SubFontScalingFactor = 1.0f;
830   Объявляет — const FFontData* FontDataPtr = &FontCache.CompositeFontCache->GetFontDataForCodepoint(FontInfo, Character, SubFontScalingFactor);
831   Объявляет — FFreeTypeFaceGlyphData FaceGlyphData = FontCache.FontRenderer->GetFontFaceForCodepoint(*FontDataPtr, Character, FontInfo.FontFallback);
834   Если (FaceGlyphData.FaceAndMemory.IsValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading() && FaceGlyphData.FaceAndMemory->IsFaceValid())
837     Если (!FT_IS_SCALABLE(FaceGlyphData.FaceAndMemory->GetFace()))
839       Записывает в SubFontScalingFactor значение 1.0f
842     Объявляет — const float FinalFontScale = FontKey.GetScale() * SubFontScalingFactor;
844     Объявляет — uint32 GlyphFlags = 0;
845     Вызывает SlateFontRendererUtils::AppendGlyphFlags(*FaceGlyphData.FaceAndMemory, *FontDataPtr, GlyphFlags)
847     Объявляет — const bool bHasKerning = FT_HAS_KERNING(FaceGlyphData.FaceAndMemory->GetFace()) != 0;
849     Объявляет — const bool bIsWhitespace = FTextChar::IsWhitespace(Character);
850     Объявляет — const uint32 GlyphIndex = FT_Get_Char_Index(FaceGlyphData.FaceAndMemory->GetFace(), Character);
851     Объявляет — const uint32 FontRenderSize = FreeTypeUtils::ComputeFontPixelSize(FontInfo.Size, FinalFontScale);
852     Объявляет — int16 XAdvance = 0;
854     Объявляет — FT_Fixed CachedAdvanceData = 0;
855     Объявляет — TSharedRef<FFreeTypeAdvanceCache> AdvanceCache = FontCache.FTCacheDirectory->GetAdvanceCache(FaceGlyphData.FaceAndMemory->GetFace(), GlyphFlags, FontRenderSize);
856     Если (AdvanceCache->FindOrCache(GlyphIndex, CachedAdvanceData))
858       Записывает в XAdvance значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>((CachedAdvanceData + (1 << 9)) >> 10)
862     Объявляет — FShapedGlyphEntry ShapedGlyphEntry;
863     Объявляет — const FFontRasterizationSettings FontRasterizationSettings = FontDataPtr->GetFontRasterizationSettings();
864     Записывает в ShapedGlyphEntry.FontFaceData значение MakeShared<FShapedGlyphFaceData>(FaceGlyphData.FaceAndMemory, GlyphFlags, FontInfo.Size, FinalFontScale, 0.f, FontRasterizationSettings.Mode, FontRasterizationSettings.DistanceFieldPpem)
871     Записывает в ShapedGlyphEntry.GlyphIndex значение GlyphIndex
872     Записывает в ShapedGlyphEntry.XAdvance значение XAdvance
873     Записывает в ShapedGlyphEntry.bIsVisible значение !bIsWhitespace
875     Объявляет — FCharacterEntry CharEntry;
876     Записывает в CharEntry.Valid значение Character == 0 || GlyphIndex != 0
879     Если (CharEntry.Valid)
881       Объявляет — const FShapedGlyphFontAtlasData ShapedGlyphFontAtlasData = FontCache.GetShapedGlyphFontAtlasData(ShapedGlyphEntry, FontKey.GetFontOutlineSettings());
882       Если (ShapedGlyphFontAtlasData.Valid)
884         Записывает в CharEntry.Character значение Character
885         Записывает в CharEntry.GlyphIndex значение GlyphIndex
886         Записывает в CharEntry.FontData значение FontDataPtr
887         Записывает в CharEntry.KerningCache значение FontCache.FontRenderer->GetKerningCache(*FontDataPtr, FontRenderSize)
888         Записывает в CharEntry.FontScale значение ShapedGlyphEntry.FontFaceData->FontScale
889         Записывает в CharEntry.BitmapRenderScale значение ShapedGlyphEntry.FontFaceData->BitmapRenderScale
890         Записывает в CharEntry.StartU значение ShapedGlyphFontAtlasData.StartU
891         Записывает в CharEntry.StartV значение ShapedGlyphFontAtlasData.StartV
892         Записывает в CharEntry.USize значение ShapedGlyphFontAtlasData.USize
893         Записывает в CharEntry.VSize значение ShapedGlyphFontAtlasData.VSize
894         Записывает в CharEntry.VerticalOffset значение ShapedGlyphFontAtlasData.VerticalOffset
895         Записывает в CharEntry.HorizontalOffset значение ShapedGlyphFontAtlasData.HorizontalOffset
896         Записывает в CharEntry.GlobalDescender значение GetBaseline()
897         Записывает в CharEntry.XAdvance значение ShapedGlyphEntry.XAdvance
898         Записывает в CharEntry.TextureIndex значение ShapedGlyphFontAtlasData.TextureIndex
899         Записывает в CharEntry.FallbackLevel значение FaceGlyphData.CharFallbackLevel
900         Записывает в CharEntry.HasKerning значение bHasKerning
901         Записывает в CharEntry.SupportsOutline значение ShapedGlyphFontAtlasData.SupportsOutline
903       Иначе
905         Записывает в CharEntry.Valid значение false
908       Возвращает &MappedEntries.Add(Character, MoveTemp(CharEntry))
915 Возвращает nullptr
```

<a id="sym-1566248"></a>

## FSlateFontCache::FSlateFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 918 · function

```
FSlateFontCache::FSlateFontCache(TSharedRef<ISlateFontAtlasFactory> InFontAtlasFactory,ESlateTextureAtlasThreadId InOwningThread)
```

AST · строки 918–932

```
919 Инициализирует — : FSlateFlushableAtlasCache(&FontAtlasFlushParams) , FTLibrary( new FFreeTypeLibrary() ) , FTCacheDirectory( new FFreeTypeCacheDirectory() ) , CompositeFontCache( new FCompositeFontCache( FTLibrary.Get() ) ) , FontRenderer( new FSlateFontRenderer( FTLibrary.Get(), FTCacheDirectory.Get(), CompositeFontCache.Get() ) ) , TextShaper( new FSlateTextShaper( FTCacheDirectory.Get(), CompositeFontCache.Get(), FontRenderer.Get(), this ) ) , SdfGenerator(FSlateSdfGenerator::create()) , FontAtlasFactory( InFontAtlasFactory ) , bFlushRequested( false ) , OwningThread(InOwningThread) , EllipsisText(NSLOCTEXT("FontCache", "TextOverflowIndicator", "\u2026"))
931 Вызывает FInternationalization::Get().OnCultureChanged().AddRaw(this, &FSlateFontCache::HandleCultureChanged)
```

<a id="sym-1566249"></a>

## FSlateFontCache::~FSlateFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 934 · function

```
FSlateFontCache::~FSlateFontCache()
```

AST · строки 934–946

```
936 Вызывает FInternationalization::Get().OnCultureChanged().RemoveAll(this)
939 Вызывает FTCacheDirectory.Reset()
940 Вызывает FontToCharacterListCache.Empty()
941 Вызывает ShapedGlyphToAtlasData.Empty()
942 Вызывает TextShaper.Reset()
943 Вызывает FontRenderer.Reset()
944 Вызывает CompositeFontCache.Reset()
945 Вызывает FTLibrary.Reset()
```

<a id="sym-1566250"></a>

## FSlateFontCache::GetNumAtlasPages

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 948 · function

```
int32 FSlateFontCache::GetNumAtlasPages() const
```

AST · строки 948–951

```
950 Возвращает GrayscaleFontAtlasIndices.Num() + ColorFontAtlasIndices.Num() + MsdfFontAtlasIndices.Num()
```

<a id="sym-1566251"></a>

## FSlateFontCache::GetAtlasPageResource

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 953 · function

```
FSlateShaderResource * FSlateFontCache::GetAtlasPageResource(const int32 InIndex) const
```

AST · строки 953–956

```
955 Возвращает AllFontTextures[GetAllFontTexturesIndex(InIndex)]->GetSlateTexture()
```

<a id="sym-1566252"></a>

## FSlateFontCache::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 958 · function

```
bool FSlateFontCache::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

AST · строки 958–961

```
960 Возвращает AllFontTextures[GetAllFontTexturesIndex(InIndex)]->GetContentType() == ESlateFontAtlasContentType::Alpha
```

<a id="sym-1566253"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 964 · function

```
FAtlasSlotInfo FSlateFontCache::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

AST · строки 964–1075

```
966 Если (!AllFontTextures.IsValidIndex(AtlasIndex))
968   Возвращает FAtlasSlotInfo()
971 Объявляет — const int32 TextureIndex = GetAllFontTexturesIndex(AtlasIndex);
972 Объявляет — const FSlateTextureAtlas& Atlas = static_cast<FSlateFontAtlas&>(AllFontTextures[TextureIndex].Get());
974 Объявляет — const FAtlasedTextureSlot* Slot = Atlas.GetSlotAtPosition(InPosition);
975 Если (Slot)
977   Объявляет — TStringBuilder<512> Builder;
978   Объявляет — auto FeedFaceInfo = [&Builder](const TWeakPtr<FFreeTypeFace>& FontFace) { #if WITH_FREETYPE FFreeTypeFace* FreeTypeFace = FontFace.Pin().Get(); if (FreeTypeFace) { FT_Face FT_face = FreeTypeFace->GetFace(); Builder += TEXT("Font: "); Builder += FT_face->family_name; Builder += TEXT(" "); Builder += FT_face->style_name; } #endif };
994   Объявляет — const TPair<FShapedGlyphEntryKey, TSharedRef<FShapedGlyphFontAtlasData>>* Glyph = Algo::FindByPredicate(ShapedGlyphToAtlasData, [&Slot, &TextureIndex](const TPair<FShapedGlyphEntryKey, TSharedRef<FShapedGlyphFontAtlasData>>& Entry) { const FShapedGlyphFontAtlasData& AtlasData = Entry.Value.Get(); return AtlasData.StartU == Slot->X && AtlasData.StartV == Slot->Y && TextureIndex == AtlasData.TextureIndex; });
1003   Если (Glyph != nullptr)
1005     Объявляет — const FShapedGlyphEntryKey& EntryKey = Glyph->Key;
1007     Вызывает FeedFaceInfo(EntryKey.FontFace)
1008     Обновляет Builder операцией += с TEXT("\nSize: ")
1009     Обновляет Builder операцией += с FString::FromInt(EntryKey.FontRenderSize)
1010     Обновляет Builder операцией += с TEXT("\nOutlineSize: ")
1011     Обновляет Builder операцией += с LexToString(EntryKey.OutlineRenderSize)
1012     Обновляет Builder операцией += с TEXT("\nGlyphIndex: ")
1013     Обновляет Builder операцией += с FString::FromInt(EntryKey.GlyphIndex)
1014     Обновляет Builder операцией += с TEXT("\nFontSkew: ")
1015     Обновляет Builder операцией += с LexToString(EntryKey.FontSkew)
1017     Объявляет — FAtlasSlotInfo NewInfo;
1018     Записывает в NewInfo.AtlasSlotRect значение FSlateRect(FVector2f(static_cast<float>(Slot->X), static_cast<float>(Slot->Y)), FVector2f(static_cast<float>(Slot->X + Slot->Width), static_cast<float>(Slot->Y + Slot->Height)))
1019     Записывает в NewInfo.TextureName значение Builder.ToString()
1020     Возвращает NewInfo
1024   Объявляет — const TPair<FSdfGlyphEntryKey, TSharedRef<FSdfGlyphFontAtlasData>>* SdfGlyph = Algo::FindByPredicate(SdfGlyphToAtlasData, [&Slot, &TextureIndex](const TPair<FSdfGlyphEntryKey, TSharedRef<FSdfGlyphFontAtlasData>>& Entry) { const FSdfGlyphFontAtlasData& AtlasData = Entry.Value.Get(); return AtlasData.StartU == Slot->X + Slot->Padding && AtlasData.StartV == Slot->Y + Slot->Padding && AtlasData.TextureIndex == TextureIndex; });
1033   Объявляет — const FSdfGlyphEntryKey* EntryKey = nullptr;
1034   Если (SdfGlyph != nullptr)
1036     Записывает в EntryKey значение &(SdfGlyph->Key)
1038   Иначе
1041     Объявляет — const TPair<FSdfGlyphTaskKey, TSharedRef<FSdfGlyphFontAtlasData>>* SdfTaskGlyph = Algo::FindByPredicate(SdfTaskToAtlasData, [&Slot, &TextureIndex](const TPair<FSdfGlyphTaskKey, TSharedRef<FSdfGlyphFontAtlasData>>& Entry) { const FSdfGlyphFontAtlasData& AtlasData = Entry.Value.Get(); return AtlasData.StartU == Slot->X + Slot->Padding && AtlasData.StartV == Slot->Y + Slot->Padding && AtlasData.TextureIndex == TextureIndex; });
1049     Если (SdfTaskGlyph != nullptr)
1051       Записывает в EntryKey значение &(SdfTaskGlyph->Key.SdfGlyphEntryKey)
1052       Обновляет Builder операцией += с TEXT("***Temporary glyph***\n")
1057   Если (EntryKey != nullptr)
1059     Вызывает FeedFaceInfo(EntryKey->FontFace)
1060     Обновляет Builder операцией += с TEXT("\nSize: ")
1061     Обновляет Builder операцией += с FString::FromInt(EntryKey->Ppem)
1062     Обновляет Builder операцией += с TEXT("\nGlyphIndex: ")
1063     Обновляет Builder операцией += с FString::FromInt(EntryKey->GlyphIndex)
1064     Обновляет Builder операцией += с TEXT("\nSpreadCategory: ")
1065     Обновляет Builder операцией += с LexToString(EntryKey->SpreadCategory)
1067     Объявляет — FAtlasSlotInfo NewInfo;
1068     Записывает в NewInfo.AtlasSlotRect значение FSlateRect(FVector2f(static_cast<float>(Slot->X), static_cast<float>(Slot->Y)), FVector2f(static_cast<float>(Slot->X + Slot->Width), static_cast<float>(Slot->Y + Slot->Height)))
1069     Записывает в NewInfo.TextureName значение Builder.ToString()
1070     Возвращает NewInfo
1074 Возвращает FAtlasSlotInfo()
```

<a id="sym-1566254"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480402

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 979 · function

```
FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480402(const TWeakPtr<FFreeTypeFace>& FontFace)
```

Лямбда AST · строки 979–991

```
978 Захват лямбды — [&Builder]
980 Ветка препроцессора — #if WITH_FREETYPE
981   Объявляет — FFreeTypeFace* FreeTypeFace = FontFace.Pin().Get();
982   Если (FreeTypeFace)
984     Объявляет — FT_Face FT_face = FreeTypeFace->GetFace();
985     Обновляет Builder операцией += с TEXT("Font: ")
986     Обновляет Builder операцией += с FT_face->family_name
987     Обновляет Builder операцией += с TEXT(" ")
988     Обновляет Builder операцией += с FT_face->style_name
```

<a id="sym-1566255"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480502

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 995 · function

```
FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480502(const TPair<FShapedGlyphEntryKey, TSharedRef<FShapedGlyphFontAtlasData>>& Entry)
```

Лямбда AST · строки 995–1000

```
994 Захват лямбды — [&Slot, &TextureIndex]
996 Объявляет — const FShapedGlyphFontAtlasData& AtlasData = Entry.Value.Get();
997 Возвращает AtlasData.StartU == Slot->X && AtlasData.StartV == Slot->Y && TextureIndex == AtlasData.TextureIndex
```

<a id="sym-1566256"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480602

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1025 · function

```
FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480602(const TPair<FSdfGlyphEntryKey, TSharedRef<FSdfGlyphFontAtlasData>>& Entry)
```

Лямбда AST · строки 1025–1030

```
1024 Захват лямбды — [&Slot, &TextureIndex]
1026 Объявляет — const FSdfGlyphFontAtlasData& AtlasData = Entry.Value.Get();
1027 Возвращает AtlasData.StartU == Slot->X + Slot->Padding && AtlasData.StartV == Slot->Y + Slot->Padding && AtlasData.TextureIndex == TextureIndex
```

<a id="sym-1566257"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480702

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1042 · function

```
FSlateFontCache::GetAtlasSlotInfoAtPosition::__anonefcfec480702(const TPair<FSdfGlyphTaskKey, TSharedRef<FSdfGlyphFontAtlasData>>& Entry)
```

Лямбда AST · строки 1042–1047

```
1041 Захват лямбды — [&Slot, &TextureIndex]
1043 Объявляет — const FSdfGlyphFontAtlasData& AtlasData = Entry.Value.Get();
1044 Возвращает AtlasData.StartU == Slot->X + Slot->Padding && AtlasData.StartV == Slot->Y + Slot->Padding && AtlasData.TextureIndex == TextureIndex
```

<a id="sym-1566258"></a>

## FSlateFontCache::AddNewEntry

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1078 · function

```
bool FSlateFontCache::AddNewEntry(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings,FShapedGlyphFontAtlasData & OutAtlasData)
```

AST · строки 1078–1098

```
1081 Объявляет — FCharacterRenderData RenderData;
1082 Объявляет — const bool bDidRender = FontRenderer->GetRenderData(InShapedGlyph, InOutlineSettings, RenderData);
1084 Объявляет — uint8 PaddingOffset = 0;
1085 Записывает в OutAtlasData.Valid значение bDidRender && AddNewEntry(RenderData, OutAtlasData.TextureIndex, OutAtlasData.StartU, OutAtlasData.StartV, OutAtlasData.USize, OutAtlasData.VSize, PaddingOffset)
1086 Если (OutAtlasData.Valid)
1088   Объявляет — int32 VerticalOffset = RenderData.VerticalOffset + (int32)PaddingOffset;
1089   Объявляет — int32 HorizontalOffset = RenderData.HorizontalOffset - (int32)PaddingOffset;
1090   Вызывает ensureMsgf(VerticalOffset >= std::numeric_limits<int16>::min() && VerticalOffset <= std::numeric_limits<int16>::max(), TEXT("The Glyph offset is too big"))
1091   Вызывает ensureMsgf(HorizontalOffset >= std::numeric_limits<int16>::min() && HorizontalOffset <= std::numeric_limits<int16>::max(), TEXT("The Glyph offset is too big"))
1092   Записывает в OutAtlasData.VerticalOffset значение (int16)VerticalOffset
1093   Записывает в OutAtlasData.HorizontalOffset значение (int16)HorizontalOffset
1094   Записывает в OutAtlasData.SupportsOutline значение RenderData.bSupportsOutline
1097 Возвращает OutAtlasData.Valid
```

<a id="sym-1566259"></a>

## FSlateFontCache::AddNewEntry

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1100 · function

```
bool FSlateFontCache::AddNewEntry(const FCharacterRenderData InRenderData,uint8 & OutTextureIndex,uint16 & OutGlyphX,uint16 & OutGlyphY,uint16 & OutGlyphWidth,uint16 & OutGlyphHeight,uint8 & OutPaddingOffset)
```

AST · строки 1100–1222

```
1103 Объявляет — const FIntPoint FontAtlasSize = FontAtlasFactory->GetAtlasSize(InRenderData.ContentType);
1104 Если (InRenderData.SizeX > FontAtlasSize.X || InRenderData.SizeY > FontAtlasSize.Y)
1106   Объявляет — TSharedPtr<ISlateFontTexture> NonAtlasedTexture = FontAtlasFactory->CreateNonAtlasedTexture(InRenderData.SizeX, InRenderData.SizeY, InRenderData.ContentType, InRenderData.RawPixels);
1107   Если (NonAtlasedTexture.IsValid())
1109     Вызывает INC_DWORD_STAT_BY(STAT_SlateNumFontNonAtlasedTextures, 1)
1111     Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Glyph texture is too large to store in the font atlas, so we're falling back to a non-atlased texture for this glyph. This may have SERIOUS performance implications. Atlas page size: { %d, %d }. Glyph render size: { %d, %d }", FontAtlasSize.X, FontAtlasSize.Y, InRenderData.SizeX, InRenderData.SizeY )
1116     Если (AllFontTextures.Num() >= std::numeric_limits<uint8>::max())
1118       Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Glyph texture has more than 256 textures.")
1119       Возвращает false
1121     Записывает в OutTextureIndex значение (uint8)AllFontTextures.Add(NonAtlasedTexture.ToSharedRef())
1122     Вызывает NonAtlasedTextureIndices.Add(OutTextureIndex)
1124     Записывает в OutGlyphX значение 0
1125     Записывает в OutGlyphY значение 0
1126     Записывает в OutGlyphWidth значение InRenderData.SizeX
1127     Записывает в OutGlyphHeight значение InRenderData.SizeY
1128     Записывает в OutPaddingOffset значение 0
1130     Если (!bFlushRequested)
1132       Вызывает UpdateFlushCounters(GrayscaleFontAtlasIndices.Num(), ColorFontAtlasIndices.Num(), MsdfFontAtlasIndices.Num(), NonAtlasedTextureIndices.Num())
1135     Возвращает true
1138   Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Glyph texture is too large to store in the font atlas, but we cannot support rendering such a large texture. Atlas page size: { %d, %d }. Glyph render size: { %d, %d }", FontAtlasSize.X, FontAtlasSize.Y, InRenderData.SizeX, InRenderData.SizeY)
1142   Возвращает false
1145 Объявляет — auto FillOutputParamsFromAtlasedTextureSlot = [&](const FAtlasedTextureSlot& AtlasedTextureSlot) { uint32 GlyphX = AtlasedTextureSlot.X; uint32 GlyphY = AtlasedTextureSlot.Y; uint32 GlyphWidth = AtlasedTextureSlot.Width; uint32 GlyphHeight = AtlasedTextureSlot.Height; ensureMsgf(GlyphX <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big")); ensureMsgf(GlyphY <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big")); ensureMsgf(GlyphWidth <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big")); ensureMsgf(GlyphHeight <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big")); OutGlyphX = (uint16)GlyphX; OutGlyphY = (uint16)GlyphY; OutGlyphWidth = (uint16)GlyphWidth; OutGlyphHeight = (uint16)GlyphHeight; OutPaddingOffset = AtlasedTextureSlot.Padding; };
1162 Объявляет — TArray<uint8>* FontAtlasIndicesPtr = NULL;
1163 Выбор ветви — switch (InRenderData.ContentType)
1165   Ветка ESlateFontAtlasContentType::Alpha
1166     Записывает в FontAtlasIndicesPtr значение &GrayscaleFontAtlasIndices
1167     Выходит из ближайшего цикла или switch — break;
1168   Ветка ESlateFontAtlasContentType::Color
1169     Записывает в FontAtlasIndicesPtr значение &ColorFontAtlasIndices
1170     Выходит из ближайшего цикла или switch — break;
1171   Ветка ESlateFontAtlasContentType::Msdf
1172     Записывает в FontAtlasIndicesPtr значение &MsdfFontAtlasIndices
1173     Выходит из ближайшего цикла или switch — break;
1174   Ветка default
1175     Вызывает checkNoEntry()
1177     Записывает в FontAtlasIndicesPtr значение &ColorFontAtlasIndices
1178     Выходит из ближайшего цикла или switch — break;
1180 Вызывает check(FontAtlasIndicesPtr != NULL)
1182 Перебор — for (const uint8 FontAtlasIndex : *FontAtlasIndicesPtr)
1184   Объявляет — FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[FontAtlasIndex].Get());
1185   Вызывает checkSlow(FontAtlas.GetContentType() == InRenderData.ContentType)
1188   Объявляет — const FAtlasedTextureSlot* NewSlot = FontAtlas.AddCharacter(InRenderData);
1189   Если ( NewSlot )
1191     Записывает в OutTextureIndex значение FontAtlasIndex
1192     Вызывает FillOutputParamsFromAtlasedTextureSlot(*NewSlot)
1193     Возвращает true
1197 Если (AllFontTextures.Num() >= std::numeric_limits<uint8>::max())
1199   Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Atlas has more than 256 textures.")
1200   Возвращает false
1203 Объявляет — TSharedRef<FSlateFontAtlas> FontAtlas = FontAtlasFactory->CreateFontAtlas(InRenderData.ContentType);
1204 Записывает в OutTextureIndex значение (uint8)AllFontTextures.Add(FontAtlas)
1205 Вызывает FontAtlasIndicesPtr->Add(OutTextureIndex)
1207 Вызывает INC_DWORD_STAT_BY(STAT_SlateNumFontAtlases, 1)
1210 Объявляет — const FAtlasedTextureSlot* NewSlot = FontAtlas->AddCharacter(InRenderData);
1211 Если ( NewSlot )
1213   Вызывает FillOutputParamsFromAtlasedTextureSlot(*NewSlot)
1216 Если (!bFlushRequested)
1218   Вызывает UpdateFlushCounters(GrayscaleFontAtlasIndices.Num(), ColorFontAtlasIndices.Num(), MsdfFontAtlasIndices.Num(), NonAtlasedTextureIndices.Num())
1221 Возвращает NewSlot != nullptr
```

<a id="sym-1566260"></a>

## FSlateFontCache::AddNewEntry::__anonefcfec480802

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1146 · function

```
FSlateFontCache::AddNewEntry::__anonefcfec480802(const FAtlasedTextureSlot& AtlasedTextureSlot)
```

Лямбда AST · строки 1146–1160

```
1145 Захват лямбды — [&]
1147 Объявляет — uint32 GlyphX = AtlasedTextureSlot.X;
1148 Объявляет — uint32 GlyphY = AtlasedTextureSlot.Y;
1149 Объявляет — uint32 GlyphWidth = AtlasedTextureSlot.Width;
1150 Объявляет — uint32 GlyphHeight = AtlasedTextureSlot.Height;
1151 Вызывает ensureMsgf(GlyphX <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big"))
1152 Вызывает ensureMsgf(GlyphY <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big"))
1153 Вызывает ensureMsgf(GlyphWidth <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big"))
1154 Вызывает ensureMsgf(GlyphHeight <= std::numeric_limits<uint16>::max(), TEXT("The Glyph size is too big"))
1155 Записывает в OutGlyphX значение (uint16)GlyphX
1156 Записывает в OutGlyphY значение (uint16)GlyphY
1157 Записывает в OutGlyphWidth значение (uint16)GlyphWidth
1158 Записывает в OutGlyphHeight значение (uint16)GlyphHeight
1159 Записывает в OutPaddingOffset значение AtlasedTextureSlot.Padding
```

<a id="sym-1566261"></a>

## FSlateFontCache::ShapeBidirectionalText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1224 · function

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeBidirectionalText(const FString & InText,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

AST · строки 1224–1227

```
1226 Возвращает ShapeBidirectionalText(*InText, 0, InText.Len(), InFontInfo, InFontScale, InBaseDirection, InTextShapingMethod, OutLoadingFontFaces)
```

<a id="sym-1566262"></a>

## FSlateFontCache::ShapeBidirectionalText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1229 · function

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeBidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

Возвращает результат TextShaper->ShapeBidirectionalText с аргументами InText, InTextStart, InTextLen, InFontInfo, InFontScale, InBaseDirection, InTextShapingMethod, OutLoadingFontFaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1232

```
1231 Возвращает TextShaper->ShapeBidirectionalText(InText, InTextStart, InTextLen, InFontInfo, InFontScale, InBaseDirection, InTextShapingMethod, OutLoadingFontFaces)
```

<a id="sym-1566263"></a>

## FSlateFontCache::ShapeUnidirectionalText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1234 · function

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeUnidirectionalText(const FString & InText,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

AST · строки 1234–1237

```
1236 Возвращает ShapeUnidirectionalText(*InText, 0, InText.Len(), InFontInfo, InFontScale, InTextDirection, InTextShapingMethod, OutLoadingFontFaces)
```

<a id="sym-1566264"></a>

## FSlateFontCache::ShapeUnidirectionalText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1239 · function

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeUnidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

Возвращает результат TextShaper->ShapeUnidirectionalText с аргументами InText, InTextStart, InTextLen, InFontInfo, InFontScale, InTextDirection, InTextShapingMethod, OutLoadingFontFaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает TextShaper->ShapeUnidirectionalText(InText, InTextStart, InTextLen, InFontInfo, InFontScale, InTextDirection, InTextShapingMethod, OutLoadingFontFaces)
```

<a id="sym-1566265"></a>

## FSlateFontCache::GetCharacterList

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1244 · function

```
FCharacterList & FSlateFontCache::GetCharacterList(const FSlateFontInfo & InFontInfo,float FontScale,const FFontOutlineSettings & InOutlineSettings)
```

Границы Ctags с фрагментами · строки 1244–1268

```
1247 Объявляет — const FSlateFontKey FontKey( InFontInfo, InOutlineSettings, FontScale );
1249 Объявляет — TUniquePtr<FCharacterList>* CachedCharacterList = FontToCharacterListCache.Find( FontKey );
1251 Если (CachedCharacterList)
1253   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1255     Если ((*CachedCharacterList)->IsStale())
1257       Вызывает FontToCharacterListCache.Remove(FontKey)
1258       Вызывает FlushData()
1260     Фрагмент с неоднозначным синтаксисом — else
1263   Возвращает **CachedCharacterList
1267 Возвращает *FontToCharacterListCache.Add(FontKey, MakeUnique<FCharacterList>(FontKey, *this))
```

<a id="sym-1566266"></a>

## FSlateFontCache::GetShapedGlyphFontAtlasData

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1270 · function

```
FShapedGlyphFontAtlasData FSlateFontCache::GetShapedGlyphFontAtlasData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings)
```

AST с фрагментами · строки 1270–1312

```
1272 Объявляет — uint8 CachedTypeIndex = (uint8)(InOutlineSettings.OutlineSize <= 0 ? EFontCacheAtlasDataType::Regular : EFontCacheAtlasDataType::Outline);
1274 Объявляет — const int32 CachedAtlasDataThreadIndex = static_cast<int32>(OwningThread);
1278 Объявляет — TSharedPtr<FShapedGlyphFontAtlasData> CachedAtlasDataPin = InShapedGlyph.CachedAtlasData[CachedTypeIndex][CachedAtlasDataThreadIndex].Pin();
1279 Если (CachedAtlasDataPin.IsValid())
1281   Возвращает *CachedAtlasDataPin
1287 Объявляет — const FShapedGlyphEntryKey GlyphKey(*InShapedGlyph.FontFaceData, InShapedGlyph.GlyphIndex, InOutlineSettings);
1290 Объявляет — const TSharedRef<FShapedGlyphFontAtlasData>* FoundAtlasData = ShapedGlyphToAtlasData.Find(GlyphKey);
1291 Если (FoundAtlasData)
1293   Записывает в InShapedGlyph.CachedAtlasData[CachedTypeIndex][CachedAtlasDataThreadIndex] значение *FoundAtlasData
1294   Возвращает **FoundAtlasData
1298 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SlateFontCacheAddNewShapedEntry)
1301 Объявляет — TSharedRef<FShapedGlyphFontAtlasData> NewAtlasData = MakeShareable(new FShapedGlyphFontAtlasData());
1302 Вызывает AddNewEntry(InShapedGlyph, InOutlineSettings, *NewAtlasData)
1304 Если (NewAtlasData->Valid)
1306   Записывает в InShapedGlyph.CachedAtlasData[CachedTypeIndex][CachedAtlasDataThreadIndex] значение NewAtlasData
1307   Вызывает ShapedGlyphToAtlasData.Add(GlyphKey, NewAtlasData)
1310 Возвращает *NewAtlasData
```

<a id="sym-1566267"></a>

## CeilSdfHalfSpread

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1314 · function

```
float CeilSdfHalfSpread(float InEmSpread,float Ppem)
```

AST · строки 1314–1323

```
1316 Объявляет — const float InPixelSpread = Ppem*InEmSpread;
1317 Объявляет — float PixelSpread = 2.f;
1318 Цикл с условием — while (PixelSpread < InPixelSpread)
1320   Обновляет PixelSpread операцией *= с 2.f
1322 Возвращает PixelSpread/Ppem
```

<a id="sym-1566268"></a>

## FSlateFontCache::GetSdfGlyphFontAtlasData

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1325 · function

```
FSdfGlyphFontAtlasData FSlateFontCache::GetSdfGlyphFontAtlasData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings)
```

AST · строки 1325–1599

```
1327 Вызывает LLM_SCOPE_BYTAG(UI_Text)
1329 Если (!InShapedGlyph.bIsVisible || InShapedGlyph.FontFaceData->RasterizationMode == EFontRasterizationMode::Bitmap || !IsSlateSdfTextFeatureEnabled())
1333   Возвращает { /* EarlyCheckIfCannotUseSdf */ }
1335 Объявляет — const int32 CachedAtlasDataThreadIndex = static_cast<int32>(OwningThread);
1336 Вызывает check(CachedAtlasDataThreadIndex >= 0 && CachedAtlasDataThreadIndex < 2)
1338 Объявляет — const bool bPlaceholderOnly = InShapedGlyph.FontFaceData->RasterizationMode == EFontRasterizationMode::SdfApproximation;
1339 Ветка препроцессора — #if WITH_FREETYPE
1340   Объявляет — const float TargetPpem = FMath::Max(1.f, static_cast<float>(FreeTypeUtils::ComputeFontPixelSize(InShapedGlyph.FontFaceData->FontSize, InShapedGlyph.FontFaceData->FontScale)));
1341   Ветка препроцессора — #else
1342     Объявляет — const float TargetPpem = FMath::Max(1.f, 1.f/72.f*static_cast<float>(FontConstants::RenderDPI)*InShapedGlyph.FontFaceData->FontSize*InShapedGlyph.FontFaceData->FontScale);
1344 Объявляет — const int32 SdfPpem = InShapedGlyph.FontFaceData->SdfPpem;
1345 Объявляет — const float Scale = TargetPpem/float(SdfPpem);
1346 Объявляет — const float EmOutlineSize = FMath::RoundToFloat(InOutlineSettings.OutlineSize * InShapedGlyph.FontFaceData->FontScale)/TargetPpem;
1348 Объявляет — float EmInnerSpread = FMath::Clamp(2.f/TargetPpem, 0.05f, 0.25f);
1349 Объявляет — float EmOuterSpread = FMath::Min(EmInnerSpread + EmOutlineSize, 8.f);
1351 Объявляет — FSlateSdfGenerator::ESdfType SdfType = FSlateSdfGenerator::ESdfType::MultichannelAndSimple;
1352 Объявляет — ESlateFontAtlasContentType AtlasType = ESlateFontAtlasContentType::Msdf;
1353 Объявляет — TArray<uint8>* FontAtlasIndicesPtr = &MsdfFontAtlasIndices;
1354 Выбор ветви — switch (InShapedGlyph.FontFaceData->RasterizationMode)
1356   Ветка EFontRasterizationMode::Bitmap
1357   Ветка default
1358     Вызывает checkNoEntry()
1359     Выходит из ближайшего цикла или switch — break;
1360   Ветка EFontRasterizationMode::Msdf
1361     Записывает в SdfType значение FSlateSdfGenerator::ESdfType::MultichannelAndSimple
1362     Записывает в AtlasType значение ESlateFontAtlasContentType::Msdf
1363     Записывает в FontAtlasIndicesPtr значение &MsdfFontAtlasIndices
1364     Выходит из ближайшего цикла или switch — break;
1365   Ветка EFontRasterizationMode::Sdf
1366   Ветка EFontRasterizationMode::SdfApproximation
1367     Записывает в SdfType значение FSlateSdfGenerator::ESdfType::Simple
1368     Записывает в AtlasType значение ESlateFontAtlasContentType::Alpha
1369     Записывает в FontAtlasIndicesPtr значение &GrayscaleFontAtlasIndices
1370     Выходит из ближайшего цикла или switch — break;
1373 Объявляет — auto TryRespawn = [&](const FSdfGlyphFontAtlasData& GlyphAtlasData) -> bool { const FSdfGlyphEntryKey GlyphKey(InShapedGlyph.FontFaceData->FontFace, InShapedGlyph.GlyphIndex, AtlasType, SdfPpem, GlyphAtlasData.EmOuterSpread, GlyphAtlasData.EmInnerSpread); FSlateSdfGenerator::FRequestDescriptor SdfRequestDescriptor = { GlyphKey.FontFace, GlyphKey.GlyphIndex, SdfType, GlyphAtlasData.EmOuterSpread, GlyphAtlasData.EmInnerSpread, GlyphKey.Ppem }; FSlateSdfGenerator::FRequestOutputInfo SdfRequestInfo = {}; SdfRequestInfo.ImageWidth = GlyphAtlasData.USize; SdfRequestInfo.ImageHeight = GlyphAtlasData.VSize; SdfRequestInfo.BearingX = GlyphAtlasData.HorizontalOffset; SdfRequestInfo.BearingY = GlyphAtlasData.VerticalOffset; const FSlateSdfGenerator::ERequestResponse RespawnStatus = SdfGenerator->Respawn(SdfRequestDescriptor, SdfRequestInfo); check(RespawnStatus != FSlateSdfGenerator::ERequestResponse::BAD_REQUEST); return RespawnStatus == FSlateSdfGenerator::ERequestResponse::SUCCESS; };
1396 Объявляет — TSharedPtr<FSdfGlyphFontAtlasData> CachedAtlasDataPin = InShapedGlyph.CachedSdfFontAtlasData[CachedAtlasDataThreadIndex].Pin();
1397 Если (CachedAtlasDataPin.IsValid())
1399   Объявляет — FSdfGlyphFontAtlasData Output = *CachedAtlasDataPin;
1400   Если (!Output.bSupportsSdf)
1402     Возвращает Output
1406   Если (CachedAtlasDataPin->EmOuterSpread >= EmOuterSpread && CachedAtlasDataPin->EmInnerSpread >= EmInnerSpread)
1408     Если (CachedAtlasDataPin->bPendingRespawn)
1410       Записывает в CachedAtlasDataPin->bPendingRespawn значение !TryRespawn(*CachedAtlasDataPin)
1412     Записывает в Output.Metrics значение InShapedGlyph.CachedSdfMetrics[CachedAtlasDataThreadIndex]
1413     Возвращает Output
1416   Записывает в EmOuterSpread значение FMath::Max(EmOuterSpread, CachedAtlasDataPin->EmOuterSpread)
1417   Записывает в EmInnerSpread значение FMath::Max(EmInnerSpread, CachedAtlasDataPin->EmInnerSpread)
1421 Записывает в EmOuterSpread значение CeilSdfHalfSpread(EmOuterSpread, float(SdfPpem))
1422 Записывает в EmInnerSpread значение CeilSdfHalfSpread(EmInnerSpread, float(SdfPpem))
1424 Объявляет — auto FinalizeEntry = [&](const TSharedRef<FSdfGlyphFontAtlasData>& InFontData) -> FSdfGlyphFontAtlasData { InShapedGlyph.CachedSdfFontAtlasData[CachedAtlasDataThreadIndex] = InFontData; FSdfGlyphFontAtlasData Output = *InFontData; #if WITH_FREETYPE if (Output.bSupportsSdf) { // One half of a pixel's width is cut off from each side (so that we have texel centers at edges) Output.Metrics.BearingX = Scale*(static_cast<float>(Output.HorizontalOffset)+0.5f); Output.Metrics.BearingY = Scale*(static_cast<float>(Output.VerticalOffset)-0.5f); Output.Metrics.Width = Scale*static_cast<float>(Output.USize-1); Output.Metrics.Height = Scale*static_cast<float>(Output.VSize-1); InShapedGlyph.CachedSdfMetrics[CachedAtlasDataThreadIndex] = Output.Metrics; } #endif return Output; };
1443 Объявляет — const FSdfGlyphEntryKey GlyphKey(InShapedGlyph.FontFaceData->FontFace, InShapedGlyph.GlyphIndex, AtlasType, SdfPpem, EmOuterSpread, EmInnerSpread);
1447 Объявляет — const TSharedRef<FSdfGlyphFontAtlasData>* FoundAtlasData = SdfGlyphToAtlasData.Find(GlyphKey);
1448 Если (FoundAtlasData && (*FoundAtlasData)->EmOuterSpread >= EmOuterSpread && (*FoundAtlasData)->EmInnerSpread >= EmInnerSpread)
1450   Если ((*FoundAtlasData)->bPendingRespawn)
1452     Записывает в (*FoundAtlasData)->bPendingRespawn значение !TryRespawn(**FoundAtlasData)
1454   Возвращает FinalizeEntry(*FoundAtlasData)
1458 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FSlateFontCache::GetSdfGlyphFontAtlasData_AddEntry")
1461 Объявляет — FSlateSdfGenerator::FRequestDescriptor SdfRequestDescriptor = { GlyphKey.FontFace, GlyphKey.GlyphIndex, SdfType, EmOuterSpread, EmInnerSpread, GlyphKey.Ppem };
1469 Объявляет — FSlateSdfGenerator::FRequestOutputInfo SdfRequestOutputInfo = {};
1470 Объявляет — FCharacterRenderData PlaceholderRenderData;
1471 Объявляет — const FSlateSdfGenerator::ERequestResponse SpawnStatus = bPlaceholderOnly ? SdfGenerator->MakePlaceholder(SdfRequestDescriptor, SdfRequestOutputInfo, PlaceholderRenderData.RawPixels) : SdfGenerator->SpawnWithPlaceholder(SdfRequestDescriptor, SdfRequestOutputInfo, PlaceholderRenderData.RawPixels);
1474 Объявляет — TSharedRef<FSdfGlyphFontAtlasData> NewAtlasData = MakeShareable(new FSdfGlyphFontAtlasData());
1476 Выбор ветви — switch (SpawnStatus)
1478   Ветка FSlateSdfGenerator::ERequestResponse::SUCCESS
1479     Выходит из ближайшего цикла или switch — break;
1480   Ветка FSlateSdfGenerator::ERequestResponse::SDF_UNAVAILABLE
1481     Записывает в NewAtlasData->bSupportsSdf значение false
1482     Записывает в NewAtlasData->Valid значение true
1483     Вызывает SdfGlyphToAtlasData.Add(GlyphKey, NewAtlasData)
1484     Возвращает FinalizeEntry(NewAtlasData)
1485   Ветка FSlateSdfGenerator::ERequestResponse::BUSY
1487     Возвращает { }
1488   Ветка FSlateSdfGenerator::ERequestResponse::PLACEHOLDER_ONLY
1489     Записывает в NewAtlasData->bPendingRespawn значение !bPlaceholderOnly
1490     Выходит из ближайшего цикла или switch — break;
1491   Ветка FSlateSdfGenerator::ERequestResponse::BAD_REQUEST
1492   Ветка default
1493     Вызывает checkNoEntry()
1494     Возвращает { }
1497 Записывает в NewAtlasData->bSupportsSdf значение true
1498 Записывает в NewAtlasData->HorizontalOffset значение SdfRequestOutputInfo.BearingX
1499 Записывает в NewAtlasData->VerticalOffset значение SdfRequestOutputInfo.BearingY
1500 Записывает в NewAtlasData->EmOuterSpread значение EmOuterSpread
1501 Записывает в NewAtlasData->EmInnerSpread значение EmInnerSpread
1502 Записывает в NewAtlasData->Metrics.BearingX значение SdfRequestOutputInfo.BearingX
1503 Записывает в NewAtlasData->Metrics.BearingY значение SdfRequestOutputInfo.BearingY
1504 Записывает в NewAtlasData->Metrics.Width значение SdfRequestOutputInfo.ImageWidth
1505 Записывает в NewAtlasData->Metrics.Height значение SdfRequestOutputInfo.ImageHeight
1506 Записывает в NewAtlasData->Valid значение true
1508 Вызывает check(SdfRequestOutputInfo.ImageWidth*SdfRequestOutputInfo.ImageHeight > 0)
1509 Объявляет — const bool bPlaceholderAvailable = PlaceholderRenderData.RawPixels.GetAllocatedSize() >= SdfRequestOutputInfo.ImageWidth*SdfRequestOutputInfo.ImageHeight;
1510 Вызывает check(bPlaceholderAvailable)
1511 Если (bPlaceholderAvailable)
1513   Записывает в PlaceholderRenderData.SizeX значение SdfRequestOutputInfo.ImageWidth
1514   Записывает в PlaceholderRenderData.SizeY значение SdfRequestOutputInfo.ImageHeight
1515   Записывает в PlaceholderRenderData.HorizontalOffset значение SdfRequestOutputInfo.BearingX
1516   Записывает в PlaceholderRenderData.VerticalOffset значение SdfRequestOutputInfo.BearingY
1517   Записывает в PlaceholderRenderData.ContentType значение AtlasType
1518   Записывает в PlaceholderRenderData.bSupportsOutline значение true
1520 Иначе
1520   Если (bPlaceholderOnly)
1522     Возвращает { }
1525 Объявляет — auto TryAddToAtlas = [&](FSlateFontAtlas& FontAtlas, uint8 FontAtlasIndex) -> bool { if (bPlaceholderAvailable) { if (const FAtlasedTextureSlot* NewSlot = FontAtlas.AddCharacter(PlaceholderRenderData)) { NewAtlasData->TextureIndex = FontAtlasIndex; NewAtlasData->StartU = NewSlot->X + NewSlot->Padding; NewAtlasData->StartV = NewSlot->Y + NewSlot->Padding; NewAtlasData->USize = NewSlot->Width - 2 * NewSlot->Padding; NewAtlasData->VSize = NewSlot->Height - 2 * NewSlot->Padding; return true; } } else if (!bPlaceholderOnly) { // Deferred add character begins by reserving the character box/slot in the texture FDeferredCharacterRenderData RenderData; if (FontAtlas.BeginDeferredAddCharacter(SdfRequestOutputInfo.ImageWidth, SdfRequestOutputInfo.ImageHeight, RenderData)) { NewAtlasData->TextureIndex = FontAtlasIndex; NewAtlasData->StartU = RenderData.StartU; NewAtlasData->StartV = RenderData.StartV; NewAtlasData->USize = RenderData.USize; NewAtlasData->VSize = RenderData.VSize; check(RenderData.USize == SdfRequestOutputInfo.ImageWidth && RenderData.VSize == SdfRequestOutputInfo.ImageHeight); return true; } } return false; };
1557 Вызывает check(FontAtlasIndicesPtr)
1558 Перебор — for (const uint8 FontAtlasIndex : *FontAtlasIndicesPtr)
1560   Объявляет — FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[FontAtlasIndex].Get());
1561   Если (TryAddToAtlas(FontAtlas, FontAtlasIndex))
1563     Вызывает SdfTaskToAtlasData.Add(FSdfGlyphTaskKey(GlyphKey, EmOuterSpread, EmInnerSpread), NewAtlasData)
1564     Вызывает SdfGlyphToAtlasData.Add(GlyphKey, NewAtlasData)
1565     Возвращает FinalizeEntry(NewAtlasData)
1569 Если (AllFontTextures.Num() >= std::numeric_limits<uint8>::max())
1571   Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Atlas has more than 256 textures.")
1572   Возвращает { /*AtlasHasTooManyTexturesTryAgainLater*/ }
1575 Объявляет — TSharedRef<FSlateFontAtlas> FontAtlas = FontAtlasFactory->CreateFontAtlas(AtlasType);
1576 Объявляет — const uint8 TextureIndex = (uint8)AllFontTextures.Add(FontAtlas);
1577 Вызывает FontAtlasIndicesPtr->Add(TextureIndex)
1579 Вызывает INC_DWORD_STAT_BY(STAT_SlateNumFontAtlases, 1)
1581 Если (TryAddToAtlas(*FontAtlas, TextureIndex))
1583   Вызывает SdfTaskToAtlasData.Add(FSdfGlyphTaskKey(GlyphKey, EmOuterSpread, EmInnerSpread), NewAtlasData)
1585 Иначе
1588   Записывает в NewAtlasData->bSupportsSdf значение false
1589   Вызывает UE_LOGF(LogSlate, Warning, "SlateFontCache - Requested SDF cannot fit font atlas.")
1591 Вызывает SdfGlyphToAtlasData.Add(GlyphKey, NewAtlasData)
1593 Если (!bFlushRequested)
1595   Вызывает UpdateFlushCounters(GrayscaleFontAtlasIndices.Num(), ColorFontAtlasIndices.Num(), MsdfFontAtlasIndices.Num(), NonAtlasedTextureIndices.Num())
1598 Возвращает FinalizeEntry(NewAtlasData)
```

<a id="sym-1566269"></a>

## FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480902

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1374 · function

```
bool FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480902(const FSdfGlyphFontAtlasData& GlyphAtlasData)
```

Лямбда AST · строки 1374–1392

```
1373 Захват лямбды — [&]
1375 Объявляет — const FSdfGlyphEntryKey GlyphKey(InShapedGlyph.FontFaceData->FontFace, InShapedGlyph.GlyphIndex, AtlasType, SdfPpem, GlyphAtlasData.EmOuterSpread, GlyphAtlasData.EmInnerSpread);
1376 Объявляет — FSlateSdfGenerator::FRequestDescriptor SdfRequestDescriptor = { GlyphKey.FontFace, GlyphKey.GlyphIndex, SdfType, GlyphAtlasData.EmOuterSpread, GlyphAtlasData.EmInnerSpread, GlyphKey.Ppem };
1384 Объявляет — FSlateSdfGenerator::FRequestOutputInfo SdfRequestInfo = {};
1385 Записывает в SdfRequestInfo.ImageWidth значение GlyphAtlasData.USize
1386 Записывает в SdfRequestInfo.ImageHeight значение GlyphAtlasData.VSize
1387 Записывает в SdfRequestInfo.BearingX значение GlyphAtlasData.HorizontalOffset
1388 Записывает в SdfRequestInfo.BearingY значение GlyphAtlasData.VerticalOffset
1389 Объявляет — const FSlateSdfGenerator::ERequestResponse RespawnStatus = SdfGenerator->Respawn(SdfRequestDescriptor, SdfRequestInfo);
1390 Вызывает check(RespawnStatus != FSlateSdfGenerator::ERequestResponse::BAD_REQUEST)
1391 Возвращает RespawnStatus == FSlateSdfGenerator::ERequestResponse::SUCCESS
```

<a id="sym-1566270"></a>

## FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480a02

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1425 · function

```
FSdfGlyphFontAtlasData FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480a02(const TSharedRef<FSdfGlyphFontAtlasData>& InFontData)
```

Лямбда AST · строки 1425–1440

```
1424 Захват лямбды — [&]
1426 Записывает в InShapedGlyph.CachedSdfFontAtlasData[CachedAtlasDataThreadIndex] значение InFontData
1427 Объявляет — FSdfGlyphFontAtlasData Output = *InFontData;
1428 Ветка препроцессора — #if WITH_FREETYPE
1429   Если (Output.bSupportsSdf)
1432     Записывает в Output.Metrics.BearingX значение Scale*(static_cast<float>(Output.HorizontalOffset)+0.5f)
1433     Записывает в Output.Metrics.BearingY значение Scale*(static_cast<float>(Output.VerticalOffset)-0.5f)
1434     Записывает в Output.Metrics.Width значение Scale*static_cast<float>(Output.USize-1)
1435     Записывает в Output.Metrics.Height значение Scale*static_cast<float>(Output.VSize-1)
1436     Записывает в InShapedGlyph.CachedSdfMetrics[CachedAtlasDataThreadIndex] значение Output.Metrics
1439 Возвращает Output
```

<a id="sym-1566271"></a>

## FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480b02

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1526 · function

```
bool FSlateFontCache::GetSdfGlyphFontAtlasData::__anonefcfec480b02(FSlateFontAtlas& FontAtlas, uint8 FontAtlasIndex)
```

Лямбда AST · строки 1526–1555

```
1525 Захват лямбды — [&]
1527 Если (bPlaceholderAvailable)
1529   Если (const FAtlasedTextureSlot* NewSlot = FontAtlas.AddCharacter(PlaceholderRenderData))
1531     Записывает в NewAtlasData->TextureIndex значение FontAtlasIndex
1532     Записывает в NewAtlasData->StartU значение NewSlot->X + NewSlot->Padding
1533     Записывает в NewAtlasData->StartV значение NewSlot->Y + NewSlot->Padding
1534     Записывает в NewAtlasData->USize значение NewSlot->Width - 2 * NewSlot->Padding
1535     Записывает в NewAtlasData->VSize значение NewSlot->Height - 2 * NewSlot->Padding
1536     Возвращает true
1539 Иначе
1539   Если (!bPlaceholderOnly)
1542     Объявляет — FDeferredCharacterRenderData RenderData;
1543     Если (FontAtlas.BeginDeferredAddCharacter(SdfRequestOutputInfo.ImageWidth, SdfRequestOutputInfo.ImageHeight, RenderData))
1545       Записывает в NewAtlasData->TextureIndex значение FontAtlasIndex
1546       Записывает в NewAtlasData->StartU значение RenderData.StartU
1547       Записывает в NewAtlasData->StartV значение RenderData.StartV
1548       Записывает в NewAtlasData->USize значение RenderData.USize
1549       Записывает в NewAtlasData->VSize значение RenderData.VSize
1550       Вызывает check(RenderData.USize == SdfRequestOutputInfo.ImageWidth && RenderData.VSize == SdfRequestOutputInfo.ImageHeight)
1551       Возвращает true
1554 Возвращает false
```

<a id="sym-1566272"></a>

## FSlateFontCache::GetOverflowEllipsisText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1602 · function

```
FShapedGlyphSequenceRef FSlateFontCache::GetOverflowEllipsisText(const FSlateFontInfo & InFontInfo,const float InFontScale)
```

Возвращает результат ShapeOverflowEllipsisText с аргументами InFontInfo, InFontScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1605

```
1604 Возвращает ShapeOverflowEllipsisText(InFontInfo, InFontScale)
```

<a id="sym-1566273"></a>

## FSlateFontCache::ShapeOverflowEllipsisText

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1607 · function

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeOverflowEllipsisText(const FSlateFontInfo & InFontInfo,const float InFontScale)
```

AST · строки 1607–1610

```
1609 Возвращает ShapeBidirectionalText(EllipsisText.ToString(), InFontInfo, InFontScale, TextBiDi::ETextDirection::LeftToRight, GetDefaultTextShapingMethod())
```

<a id="sym-1566274"></a>

## FSlateFontCache::GetDefaultFontData

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1612 · function

```
const FFontData & FSlateFontCache::GetDefaultFontData(const FSlateFontInfo & InFontInfo) const
```

Возвращает результат CompositeFontCache->GetDefaultFontData с аргументами InFontInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1612–1615

```
1614 Возвращает CompositeFontCache->GetDefaultFontData(InFontInfo)
```

<a id="sym-1566275"></a>

## FSlateFontCache::GetFontDataForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1617 · function

```
const FFontData & FSlateFontCache::GetFontDataForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint,float & OutScalingFactor) const
```

Возвращает результат CompositeFontCache->GetFontDataForCodepoint с аргументами InFontInfo, InCodepoint, OutScalingFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1617–1620

```
1619 Возвращает CompositeFontCache->GetFontDataForCodepoint(InFontInfo, InCodepoint, OutScalingFactor)
```

<a id="sym-1566276"></a>

## FSlateFontCache::HasLoadedFontForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1622 · function

```
bool FSlateFontCache::HasLoadedFontForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint) const
```

Возвращает результат CompositeFontCache->HasLoadedFontForCodepoint с аргументами InFontInfo, InCodepoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1622–1625

```
1624 Возвращает CompositeFontCache->HasLoadedFontForCodepoint(InFontInfo, InCodepoint)
```

<a id="sym-1566277"></a>

## FSlateFontCache::GetMaxCharacterHeight

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1627 · function

```
uint16 FSlateFontCache::GetMaxCharacterHeight(const FSlateFontInfo & InFontInfo,float FontScale) const
```

Возвращает результат FontRenderer->GetMaxHeight с аргументами InFontInfo, FontScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1627–1630

```
1629 Возвращает FontRenderer->GetMaxHeight(InFontInfo, FontScale)
```

<a id="sym-1566278"></a>

## FSlateFontCache::GetBaseline

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1632 · function

```
int16 FSlateFontCache::GetBaseline(const FSlateFontInfo & InFontInfo,float FontScale) const
```

Возвращает результат FontRenderer->GetBaseline с аргументами InFontInfo, FontScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1632–1635

```
1634 Возвращает FontRenderer->GetBaseline(InFontInfo, FontScale)
```

<a id="sym-1566279"></a>

## FSlateFontCache::GetUnderlineMetrics

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1637 · function

```
void FSlateFontCache::GetUnderlineMetrics(const FSlateFontInfo & InFontInfo,const float FontScale,int16 & OutUnderlinePos,int16 & OutUnderlineThickness) const
```

Передаёт управление FontRenderer->GetUnderlineMetrics с аргументами InFontInfo, FontScale, OutUnderlinePos, OutUnderlineThickness. Сам вызов записан как отдельная инструкция.

AST · строки 1637–1640

```
1639 Вызывает FontRenderer->GetUnderlineMetrics(InFontInfo, FontScale, OutUnderlinePos, OutUnderlineThickness)
```

<a id="sym-1566280"></a>

## FSlateFontCache::GetStrikeMetrics

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1642 · function

```
void FSlateFontCache::GetStrikeMetrics(const FSlateFontInfo & InFontInfo,const float FontScale,int16 & OutStrikeLinePos,int16 & OutStrikeLineThickness) const
```

Передаёт управление FontRenderer->GetStrikeMetrics с аргументами InFontInfo, FontScale, OutStrikeLinePos, OutStrikeLineThickness. Сам вызов записан как отдельная инструкция.

AST · строки 1642–1645

```
1644 Вызывает FontRenderer->GetStrikeMetrics(InFontInfo, FontScale, OutStrikeLinePos, OutStrikeLineThickness)
```

<a id="sym-1566281"></a>

## FSlateFontCache::GetKerning

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1647 · function

```
int8 FSlateFontCache::GetKerning(const FFontData & InFontData,const float InSize,TCHAR First,TCHAR Second,float Scale) const
```

Возвращает результат FontRenderer->GetKerning с аргументами InFontData, InSize, First, Second, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1647–1650

```
1649 Возвращает FontRenderer->GetKerning(InFontData, InSize, First, Second, Scale)
```

<a id="sym-1566282"></a>

## FSlateFontCache::HasKerning

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1652 · function

```
bool FSlateFontCache::HasKerning(const FFontData & InFontData) const
```

Возвращает результат FontRenderer->HasKerning с аргументами InFontData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1655

```
1654 Возвращает FontRenderer->HasKerning(InFontData)
```

<a id="sym-1566283"></a>

## FSlateFontCache::CanLoadCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1657 · function

```
bool FSlateFontCache::CanLoadCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel) const
```

Возвращает результат FontRenderer->CanLoadCodepoint с аргументами InFontData, InCodepoint, MaxFallbackLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает FontRenderer->CanLoadCodepoint(InFontData, InCodepoint, MaxFallbackLevel)
```

<a id="sym-1566284"></a>

## FSlateFontCache::GetFontAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1662 · function

```
const TSet<FName> & FSlateFontCache::GetFontAttributes(const FFontData & InFontData) const
```

Возвращает результат CompositeFontCache->GetFontAttributes с аргументами InFontData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1662–1665

```
1664 Возвращает CompositeFontCache->GetFontAttributes(InFontData)
```

<a id="sym-1566285"></a>

## FSlateFontCache::GetAvailableFontSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1667 · function

```
TArray<FString> FSlateFontCache::GetAvailableFontSubFaces(FFontFaceDataConstRef InMemory) const
```

AST · строки 1667–1670

```
1669 Возвращает FFreeTypeFace::GetAvailableSubFaces(FTLibrary.Get(), InMemory)
```

<a id="sym-1566286"></a>

## FSlateFontCache::GetAvailableFontSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1672 · function

```
TArray<FString> FSlateFontCache::GetAvailableFontSubFaces(const FString & InFilename) const
```

AST · строки 1672–1675

```
1674 Возвращает FFreeTypeFace::GetAvailableSubFaces(FTLibrary.Get(), InFilename)
```

<a id="sym-1566287"></a>

## FSlateFontCache::RequestFlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1677 · function

```
void FSlateFontCache::RequestFlushCache(const FString & FlushReason)
```

AST · строки 1677–1689

```
1679 Если (!bFlushRequested)
1681   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1682     Вызывает UE_LOGF(LogSlate, Log, "FontCache flush requested. Reason: %ls", *FlushReason)
1683     Ветка препроцессора — #else
1684       Вызывает UE_LOGF(LogSlate, Warning, "FontCache flush requested. Reason: %ls", *FlushReason)
1687   Записывает в bFlushRequested значение true
```

<a id="sym-1566288"></a>

## FSlateFontCache::FlushObject

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1691 · function

```
void FSlateFontCache::FlushObject(const UObject * const InObject)
```

AST · строки 1691–1699

```
1693 Если (InObject)
1696   Объявляет — FScopeLock ScopeLock(&FontObjectsToFlushCS);
1697   Вызывает FontObjectsToFlush.AddUnique(InObject)
```

<a id="sym-1566289"></a>

## FSlateFontCache::FlushCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1701 · function

```
void FSlateFontCache::FlushCompositeFont(const FCompositeFont & InCompositeFont)
```

Передаёт управление CompositeFontCache->FlushCompositeFont с аргументами InCompositeFont. Сам вызов записан как отдельная инструкция.

AST · строки 1701–1704

```
1703 Вызывает CompositeFontCache->FlushCompositeFont(InCompositeFont)
```

<a id="sym-1566290"></a>

## GetTypeHash

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1709 · function

```
uint32 GetTypeHash(const FFontCacheStatsKey & Key)
```

AST · строки 1709–1712

```
1711 Возвращает Key.KeyHash
```

<a id="sym-1566291"></a>

## FFontCacheStatsKey::FFontCacheStatsKey

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1714 · function

```
FFontCacheStatsKey::FFontCacheStatsKey(const FShapedGlyphEntryKey & ShapedGlyphKey)
```

AST · строки 1714–1730

```
1715 Инициализирует — : FontFace(ShapedGlyphKey.FontFace) , FontRenderSize(ShapedGlyphKey.FontRenderSize) , OutlineRenderSize(ShapedGlyphKey.OutlineRenderSize) , OutlineMiteredCorners(ShapedGlyphKey.OutlineMiteredCorners) , OutlineSeparateFillAlpha(ShapedGlyphKey.OutlineSeparateFillAlpha) , KeyHash(0) , FontSkew(ShapedGlyphKey.FontSkew)
1724 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontFace))
1725 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontRenderSize))
1726 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineRenderSize))
1727 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineMiteredCorners))
1728 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineSeparateFillAlpha))
1729 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontSkew))
```

<a id="sym-1566292"></a>

## FFontCacheStatsKey::operator ==

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1732 · function

```
bool FFontCacheStatsKey::operator ==(const FFontCacheStatsKey & Other) const
```

AST · строки 1732–1740

```
1734 Возвращает FontFace == Other.FontFace && FontRenderSize == Other.FontRenderSize && OutlineRenderSize == Other.OutlineRenderSize && OutlineMiteredCorners == Other.OutlineMiteredCorners && OutlineSeparateFillAlpha == Other.OutlineSeparateFillAlpha && FontSkew == Other.FontSkew
```

<a id="sym-1566293"></a>

## FFontCacheStatsKey::operator !=

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1742 · function

```
bool FFontCacheStatsKey::operator !=(const FFontCacheStatsKey & Other) const
```

AST · строки 1742–1745

```
1744 Возвращает !(*this == Other)
```

<a id="sym-1566294"></a>

## FSlateFontCache::ConditionalDumpFontCacheStats

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1763 · function

```
void FSlateFontCache::ConditionalDumpFontCacheStats() const
```

AST · строки 1763–1843

```
1765 Если (bDumpFontCacheStats)
1767   Объявляет — TMap<FFontCacheStatsKey, int> Stats;
1770   Объявляет — int GlyphCount = 0;
1771   Объявляет — int PixelsUsedInAtlasCount = 0;
1772   Перебор — for (const TPair<FShapedGlyphEntryKey, TSharedRef<FShapedGlyphFontAtlasData>>& Kvp : ShapedGlyphToAtlasData)
1774     Объявляет — const FShapedGlyphFontAtlasData& FontAtlasData = Kvp.Value.Get();
1775     Обновляет PixelsUsedInAtlasCount операцией += с (FontAtlasData.USize * FontAtlasData.VSize)
1776     Операция — GlyphCount++
1778     Объявляет — FFontCacheStatsKey Key(Kvp.Key);
1779     Объявляет — FFreeTypeFace* Face = Key.FontFace.Pin().Get();
1780     Объявляет — const bool bIsEntryValid = Face != nullptr && Face->GetFace() != nullptr;
1781     Если (bIsEntryValid)
1783       Объявляет — int& GlyphByFontCount = Stats.FindOrAdd(Key);
1784       Операция — GlyphByFontCount++
1788   Объявляет — int FontAtlasPixelTotalCount = 0;
1789   Перебор — for (const TSharedRef<ISlateFontTexture>& FontTexture : AllFontTextures)
1791     Объявляет — ISlateFontTexture& SlateFontTexture = FontTexture.Get();
1792     Объявляет — const FSlateShaderResource* SlateShaderResource = SlateFontTexture.GetSlateTexture();
1793     Вызывает check(SlateShaderResource)
1795     Обновляет FontAtlasPixelTotalCount операцией += с SlateShaderResource->GetWidth() * SlateShaderResource->GetHeight()
1799   Вызывает UE_LOGF(LogSlate, Log, "%d glyphs in cache, using %d pixels on %d total. Using %f%% of all font textures.", GlyphCount, PixelsUsedInAtlasCount, FontAtlasPixelTotalCount, static_cast<float>(PixelsUsedInAtlasCount) * 100.0f / static_cast<float>(FontAtlasPixelTotalCount))
1800   Вызывает UE_LOGF(LogSlate, Log, "FontFace & Style | Size (72DPI) | OutlineSize | Mitered | Sep. Fill a | Skew || Glyphs Count |")
1802   Вызывает Stats.KeySort([](const FFontCacheStatsKey& A, const FFontCacheStatsKey& B) { if (A.FontFace.Pin().Get() == B.FontFace.Pin().Get()) { if (A.FontRenderSize == B.FontRenderSize) { if (A.OutlineRenderSize == B.OutlineRenderSize) { if (A.OutlineMiteredCorners == B.OutlineMiteredCorners) { if (A.OutlineSeparateFillAlpha == B.OutlineSeparateFillAlpha) { return A.FontSkew < B.FontSkew; } return A.OutlineSeparateFillAlpha < B.OutlineSeparateFillAlpha; } return A.OutlineMiteredCorners < B.OutlineMiteredCorners; } return A.OutlineRenderSize < B.OutlineRenderSize; } return A.FontRenderSize < B.FontRenderSize; } return A.FontFace.Pin().Get()->GetFace()->family_name < B.FontFace.Pin().Get()->GetFace()->family_name; })
1827   Перебор — for (const TPair<FFontCacheStatsKey, int>& Kvp : Stats)
1829     Объявляет — FT_Face FT_face = Kvp.Key.FontFace.Pin().Get()->GetFace();
1830     Вызывает UE_LOGF(LogSlate, Log, "%ls %ls | %d | %d | %ls | %ls | %.2f || %d |", *FString(FT_face->family_name), *FString(FT_face->style_name), Kvp.Key.FontRenderSize, Kvp.Key.OutlineRenderSize, Kvp.Key.OutlineMiteredCorners ? *FString("true") : *FString("false"), Kvp.Key.OutlineSeparateFillAlpha ? *FString("true") : *FString("false"), Kvp.Key.FontSkew, Kvp.Value)
1841   Записывает в bDumpFontCacheStats значение false
```

<a id="sym-1566295"></a>

## FSlateFontCache::ConditionalDumpFontCacheStats::__anonefcfec480c02

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1803 · function

```
FSlateFontCache::ConditionalDumpFontCacheStats::__anonefcfec480c02(const FFontCacheStatsKey& A, const FFontCacheStatsKey& B)
```

Лямбда AST · строки 1803–1825

```
1802 Захват лямбды — []
1804 Если (A.FontFace.Pin().Get() == B.FontFace.Pin().Get())
1806   Если (A.FontRenderSize == B.FontRenderSize)
1808     Если (A.OutlineRenderSize == B.OutlineRenderSize)
1810       Если (A.OutlineMiteredCorners == B.OutlineMiteredCorners)
1812         Если (A.OutlineSeparateFillAlpha == B.OutlineSeparateFillAlpha)
1814           Возвращает A.FontSkew < B.FontSkew
1816         Возвращает A.OutlineSeparateFillAlpha < B.OutlineSeparateFillAlpha
1818       Возвращает A.OutlineMiteredCorners < B.OutlineMiteredCorners
1820     Возвращает A.OutlineRenderSize < B.OutlineRenderSize
1822   Возвращает A.FontRenderSize < B.FontRenderSize
1824 Возвращает A.FontFace.Pin().Get()->GetFace()->family_name < B.FontFace.Pin().Get()->GetFace()->family_name
```

<a id="sym-1566296"></a>

## FSlateFontCache::ConditionalFlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1846 · function

```
bool FSlateFontCache::ConditionalFlushCache()
```

AST с фрагментами · строки 1846–1872

```
1848 Объявляет — bool bFlushed = false;
1849 Если (bFlushRequested #if !UE_BUILD_SHIPPING || bFlushFontCache #endif )
1855   Если (FlushCache())
1857     Записывает в bFlushRequested значение false
1858     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1859       Записывает в bFlushFontCache значение false
1861     Записывает в bFlushed значение true
1865 Если (!bFlushed && IsInGameThread())
1868   Вызывает FlushFontObjects()
1871 Возвращает bFlushed
```

<a id="sym-1566297"></a>

## FSlateFontCache::UpdateCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1874 · function

```
void FSlateFontCache::UpdateCache()
```

AST · строки 1874–1945

```
1876 Объявляет — const bool bSdfEnabled = IsSlateSdfTextFeatureEnabled();
1878 Если (bSdfEnabled)
1880   Вызывает SdfGenerator->Update( [this](const FSlateSdfGenerator::FRequestDescriptor InRequestDescriptor, TArray<uint8> InRawPixels) { ESlateFontAtlasContentType AtlasType = ESlateFontAtlasContentType::Msdf; switch (InRequestDescriptor.SdfType) { case FSlateSdfGenerator::ESdfType::Simple: case FSlateSdfGenerator::ESdfType::Perpendicular: AtlasType = ESlateFontAtlasContentType::Alpha; break; case FSlateSdfGenerator::ESdfType::MultichannelAndSimple: AtlasType = ESlateFontAtlasContentType::Msdf; break; default: checkNoEntry(); } const FSdfGlyphEntryKey GlyphKey(InRequestDescriptor.FontFace, InRequestDescriptor.GlyphIndex, AtlasType, InRequestDescriptor.Ppem, InRequestDescriptor.EmOuterSpread, InRequestDescriptor.EmInnerSpread); const FSdfGlyphTaskKey TaskKey(GlyphKey, InRequestDescriptor.EmOuterSpread, InRequestDescriptor.EmInnerSpread); const TSharedRef<FSdfGlyphFontAtlasData>* FoundAtlasData = SdfTaskToAtlasData.Find(TaskKey); if (FoundAtlasData) { if (FoundAtlasData && (*FoundAtlasData)->bSupportsSdf) { check(AllFontTextures.IsValidIndex((*FoundAtlasData)->TextureIndex) && (InRequestDescriptor.SdfType == FSlateSdfGenerator::ESdfType::MultichannelAndSimple ? MsdfFontAtlasIndices : GrayscaleFontAtlasIndices).Contains((*FoundAtlasData)->TextureIndex)); FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[(*FoundAtlasData)->TextureIndex].Get()); FDeferredCharacterRenderData RenderData; RenderData.StartU = (*FoundAtlasData)->StartU; RenderData.StartV = (*FoundAtlasData)->StartV; RenderData.USize = (*FoundAtlasData)->USize; RenderData.VSize = (*FoundAtlasData)->VSize; RenderData.RawPixels = MoveTemp(InRawPixels); FontAtlas.EndDeferredAddCharacter(RenderData); } SdfTaskToAtlasData.Remove(TaskKey); } } )
1924 Объявляет — auto UpdateFontAtlasTextures = [this](const TArray<uint8>& FontAtlasIndices) { for (const uint8 FontAtlasIndex : FontAtlasIndices) { FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[FontAtlasIndex].Get()); FontAtlas.ConditionalUpdateTexture(); } };
1933 Вызывает UpdateFontAtlasTextures(GrayscaleFontAtlasIndices)
1934 Вызывает UpdateFontAtlasTextures(ColorFontAtlasIndices)
1935 Если (bSdfEnabled)
1937   Вызывает UpdateFontAtlasTextures(MsdfFontAtlasIndices)
1940 Вызывает CompositeFontCache->Update()
1942 Ветка препроцессора — #if (!UE_BUILD_SHIPPING && WITH_FREETYPE)
1943   Вызывает ConditionalDumpFontCacheStats()
```

<a id="sym-1566298"></a>

## FSlateFontCache::UpdateCache::__anonefcfec480d02

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1882 · function

```
FSlateFontCache::UpdateCache::__anonefcfec480d02(const FSlateSdfGenerator::FRequestDescriptor InRequestDescriptor, TArray<uint8> InRawPixels)
```

Лямбда AST · строки 1882–1921

```
1881 Захват лямбды — [this]
1883 Объявляет — ESlateFontAtlasContentType AtlasType = ESlateFontAtlasContentType::Msdf;
1884 Выбор ветви — switch (InRequestDescriptor.SdfType)
1886   Ветка FSlateSdfGenerator::ESdfType::Simple
1887   Ветка FSlateSdfGenerator::ESdfType::Perpendicular
1888     Записывает в AtlasType значение ESlateFontAtlasContentType::Alpha
1889     Выходит из ближайшего цикла или switch — break;
1890   Ветка FSlateSdfGenerator::ESdfType::MultichannelAndSimple
1891     Записывает в AtlasType значение ESlateFontAtlasContentType::Msdf
1892     Выходит из ближайшего цикла или switch — break;
1893   Ветка default
1894     Вызывает checkNoEntry()
1896 Объявляет — const FSdfGlyphEntryKey GlyphKey(InRequestDescriptor.FontFace, InRequestDescriptor.GlyphIndex, AtlasType, InRequestDescriptor.Ppem, InRequestDescriptor.EmOuterSpread, InRequestDescriptor.EmInnerSpread);
1902 Объявляет — const FSdfGlyphTaskKey TaskKey(GlyphKey, InRequestDescriptor.EmOuterSpread, InRequestDescriptor.EmInnerSpread);
1903 Объявляет — const TSharedRef<FSdfGlyphFontAtlasData>* FoundAtlasData = SdfTaskToAtlasData.Find(TaskKey);
1904 Если (FoundAtlasData)
1906   Если (FoundAtlasData && (*FoundAtlasData)->bSupportsSdf)
1908     Вызывает check(AllFontTextures.IsValidIndex((*FoundAtlasData)->TextureIndex) && (InRequestDescriptor.SdfType == FSlateSdfGenerator::ESdfType::MultichannelAndSimple ? MsdfFontAtlasIndices : GrayscaleFontAtlasIndices).Contains((*FoundAtlasData)->TextureIndex))
1910     Объявляет — FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[(*FoundAtlasData)->TextureIndex].Get());
1911     Объявляет — FDeferredCharacterRenderData RenderData;
1912     Записывает в RenderData.StartU значение (*FoundAtlasData)->StartU
1913     Записывает в RenderData.StartV значение (*FoundAtlasData)->StartV
1914     Записывает в RenderData.USize значение (*FoundAtlasData)->USize
1915     Записывает в RenderData.VSize значение (*FoundAtlasData)->VSize
1916     Записывает в RenderData.RawPixels значение MoveTemp(InRawPixels)
1917     Вызывает FontAtlas.EndDeferredAddCharacter(RenderData)
1919   Вызывает SdfTaskToAtlasData.Remove(TaskKey)
```

<a id="sym-1566299"></a>

## FSlateFontCache::UpdateCache::__anonefcfec480e02

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1925 · function

```
FSlateFontCache::UpdateCache::__anonefcfec480e02(const TArray<uint8>& FontAtlasIndices)
```

Лямбда AST · строки 1925–1931

```
1924 Захват лямбды — [this]
1926 Перебор — for (const uint8 FontAtlasIndex : FontAtlasIndices)
1928   Объявляет — FSlateFontAtlas& FontAtlas = static_cast<FSlateFontAtlas&>(AllFontTextures[FontAtlasIndex].Get());
1929   Вызывает FontAtlas.ConditionalUpdateTexture()
```

<a id="sym-1566300"></a>

## FSlateFontCache::ReleaseResources

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1947 · function

```
void FSlateFontCache::ReleaseResources()
```

AST · строки 1947–1955

```
1949 Перебор — for (const TSharedRef<ISlateFontTexture>& FontTexture : AllFontTextures)
1951   Вызывает FontTexture->ReleaseRenderingResources()
1954 Вызывает OnReleaseResourcesDelegate.Broadcast(*this)
```

<a id="sym-1566301"></a>

## FSlateFontCache::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1957 · function

```
bool FSlateFontCache::FlushCache()
```

AST · строки 1957–1988

```
1959 Если ( IsInGameThread() )
1961   Вызывает SCOPED_NAMED_EVENT(Slate_FlushFontCache, FColor::Red)
1963   Вызывает FlushData()
1964   Вызывает ReleaseResources()
1966   Вызывает SET_DWORD_STAT(STAT_SlateNumFontAtlases, 0)
1967   Вызывает SET_DWORD_STAT(STAT_SlateNumFontNonAtlasedTextures, 0)
1969   Вызывает GrayscaleFontAtlasIndices.Empty()
1970   Вызывает ColorFontAtlasIndices.Empty()
1971   Вызывает NonAtlasedTextureIndices.Empty()
1972   Вызывает MsdfFontAtlasIndices.Empty()
1973   Вызывает AllFontTextures.Empty()
1976   Объявляет — FScopeLock ScopeLock(&FontObjectsToFlushCS);
1977   Вызывает FontObjectsToFlush.Empty()
1980   Ветка препроцессора — #if !WITH_EDITOR
1981     Вызывает UE_LOGF(LogSlate, Log, "Slate font cache was flushed")
1984   Возвращает true
1987 Возвращает false
```

<a id="sym-1566302"></a>

## FSlateFontCache::FlushData

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 1990 · function

```
void FSlateFontCache::FlushData()
```

AST · строки 1990–2013

```
1993 Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
1995 Если (IsSlateSdfTextFeatureEnabled())
1997   Вызывает SdfGenerator->Flush()
2000 Вызывает TextShaper->FlushCache()
2002 Если (GIsEditor || UnloadFreeTypeDataOnFlush)
2004   Вызывает FTCacheDirectory->FlushCache()
2005   Вызывает CompositeFontCache->FlushCache()
2008 Вызывает FontToCharacterListCache.Empty()
2010 Вызывает ShapedGlyphToAtlasData.Empty()
2011 Вызывает SdfGlyphToAtlasData.Empty()
2012 Вызывает SdfTaskToAtlasData.Empty()
```

<a id="sym-1566303"></a>

## FSlateFontCache::GetFontDataAssetResidentMemory

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 2015 · function

```
SIZE_T FSlateFontCache::GetFontDataAssetResidentMemory(const UObject * FontDataAsset) const
```

Возвращает результат CompositeFontCache->GetFontDataAssetResidentMemory с аргументами FontDataAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2015–2018

```
2017 Возвращает CompositeFontCache->GetFontDataAssetResidentMemory(FontDataAsset)
```

<a id="sym-1566304"></a>

## FSlateFontCache::EnsurePreprocessedFontGeometry

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 2021 · function

```
bool FSlateFontCache::EnsurePreprocessedFontGeometry(FFontFaceDataRef FontFaceData)
```

AST · строки 2021–2037

```
2023 Если (!IsSlateSdfTextFeatureEnabled() || !FontFaceData->GetPreprocessedFontGeometries().IsEmpty() || !FontFaceData->HasData())
2025   Возвращает false
2027 Объявляет — const TArray<FString> SubFaces = FFreeTypeFace::GetAvailableSubFaces(FTLibrary.Get(), FontFaceData);
2028 Объявляет — TArray<UE::Slate::FPreprocessedFontGeometry> PreprocessedFontGeometries;
2029 Вызывает PreprocessedFontGeometries.SetNum(SubFaces.Num())
2030 Цикл — for (int32 SubFaceIndex = 0; SubFaceIndex < SubFaces.Num(); ++SubFaceIndex)
2032   Объявляет — const FFreeTypeFace FreeTypeFace(FTLibrary.Get(), FontFaceData, SubFaceIndex, EFontLayoutMethod::Metrics);
2033   Вызывает UE::Slate::PreprocessFontGeometry(PreprocessedFontGeometries[SubFaceIndex], FreeTypeFace.GetFace())
2035 Вызывает FontFaceData->SetPreprocessedFontGeometries((TArray<UE::Slate::FPreprocessedFontGeometry> &&) PreprocessedFontGeometries)
2036 Возвращает true
```

<a id="sym-1566305"></a>

## FSlateFontCache::GetAllFontTexturesIndex

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 2040 · function

```
int32 FSlateFontCache::GetAllFontTexturesIndex(const int32 InIndex) const
```

AST · строки 2040–2059

```
2042 Объявляет — int32 Index = InIndex;
2043 Если (Index < GrayscaleFontAtlasIndices.Num())
2045   Возвращает GrayscaleFontAtlasIndices[Index]
2047 Обновляет Index операцией -= с GrayscaleFontAtlasIndices.Num()
2048 Если (Index < ColorFontAtlasIndices.Num())
2050   Возвращает ColorFontAtlasIndices[Index]
2052 Обновляет Index операцией -= с ColorFontAtlasIndices.Num()
2053 Если (Index < MsdfFontAtlasIndices.Num())
2055   Возвращает MsdfFontAtlasIndices[Index]
2057 Вызывает checkNoEntry()
2058 Возвращает 0
```

<a id="sym-1566306"></a>

## FSlateFontCache::FlushFontObjects

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 2061 · function

```
void FSlateFontCache::FlushFontObjects()
```

AST · строки 2061–2088

```
2063 Вызывает check(IsInGameThread())
2065 Объявляет — bool bHasRemovedEntries = false;
2067 Объявляет — FScopeLock ScopeLock(&FontObjectsToFlushCS);
2069 Если (FontObjectsToFlush.Num() > 0)
2071   Цикл — for (auto It = FontToCharacterListCache.CreateIterator(); It; ++It)
2073     Если (FontObjectsToFlush.Contains(It.Key().GetFontInfo().FontObject))
2075       Записывает в bHasRemovedEntries значение true
2076       Вызывает It.RemoveCurrent()
2080   Вызывает FontObjectsToFlush.Empty()
2084 Если (bHasRemovedEntries)
2086   Вызывает FlushData()
```

<a id="sym-1566307"></a>

## FSlateFontCache::HandleCultureChanged

Source/Runtime/SlateCore/Private/Fonts/FontCache.cpp, строка 2090 · function

```
void FSlateFontCache::HandleCultureChanged()
```

AST · строки 2090–2095

```
2094 Вызывает RequestFlushCache(TEXT("Culture for localization was changed"))
```

<a id="sym-1566308"></a>

## UE::Private::FontCacheCompositeFont::IsAsyncFontLoadingAllowed

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 32 · function

```
bool UE::Private::FontCacheCompositeFont::IsAsyncFontLoadingAllowed()
```

AST · строки 32–40

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Возвращает GAsyncFontLazyLoad && !GIsEditor
37   Ветка препроцессора — #else
38     Возвращает GAsyncFontLazyLoad
```

<a id="sym-1566309"></a>

## FAsyncLoadFontFaceData::FAsyncLoadFontFaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 48 · function

```
FAsyncLoadFontFaceData::FAsyncLoadFontFaceData(const FFontData & InFontData)
```

AST · строки 48–51

```
49 Инициализирует — : FontData(InFontData)
50 Пустое тело функции.
```

<a id="sym-1566310"></a>

## FAsyncLoadFontFaceData::GetFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 53 · function

```
const FFontData & FAsyncLoadFontFaceData::GetFontData()
```

Границы Ctags · строки 53–53

```
53 Возвращает FontData
```

<a id="sym-1566311"></a>

## FAsyncLoadFontFaceData::GetFontFaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 54 · function

```
TArray<uint8> & FAsyncLoadFontFaceData::GetFontFaceData()
```

Границы Ctags · строки 54–54

```
54 Возвращает FontFaceData
```

<a id="sym-1566312"></a>

## FAsyncLoadFontFaceData::DoWork

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 56 · function

```
void FAsyncLoadFontFaceData::DoWork()
```

AST · строки 56–66

```
58 Если (!FFileHelper::LoadFileToArray(FontFaceData, *FontData.GetFontFilename()))
60   Вызывает UE_LOGF(LogSlate, Warning, "FAsyncLoadFontFaceData failed to load or process '%ls' with face index %d", *FontData.GetFontFilename(), FontData.GetSubFaceIndex())
62 Иначе
64   Вызывает UE_LOGF(LogSlate, Display, "FAsyncLoadFontFaceData successfully loaded '%ls' with face index %d", *FontData.GetFontFilename(), FontData.GetSubFaceIndex())
```

<a id="sym-1566313"></a>

## FAsyncLoadFontFaceData::GetStatId

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 68 · function

```
TStatId FAsyncLoadFontFaceData::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncLoadFontFaceData, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncLoadFontFaceData, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1566314"></a>

## FCachedTypefaceData::FCachedTypefaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 78 · function

```
FCachedTypefaceData::FCachedTypefaceData()
```

AST · строки 78–83

```
79 Инициализирует — : Typeface(nullptr) , CachedFontData() , ScalingFactor(1.0f)
82 Пустое тело функции.
```

<a id="sym-1566315"></a>

## FCachedTypefaceData::FCachedTypefaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 85 · function

```
FCachedTypefaceData::FCachedTypefaceData(const FTypeface & InTypeface,const float InScalingFactor)
```

AST · строки 85–98

```
86 Инициализирует — : Typeface(&InTypeface) , CachedFontData() , ScalingFactor(InScalingFactor)
91 Перебор — for (const FTypefaceEntry& TypefaceEntry : Typeface->Fonts)
93   Вызывает CachedFontData.Emplace(TypefaceEntry.Name, &TypefaceEntry.Font)
97 Вызывает CachedFontData.Sort(&FCachedFontData::SortPredicate)
```

<a id="sym-1566316"></a>

## FCachedTypefaceData::GetPrimaryFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 100 · function

```
const FFontData * FCachedTypefaceData::GetPrimaryFontData() const
```

AST · строки 100–104

```
102 Вызывает check(Typeface)
103 Возвращает Typeface->Fonts.Num() > 0 ? &Typeface->Fonts[0].Font : nullptr
```

<a id="sym-1566317"></a>

## FCachedTypefaceData::GetFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 106 · function

```
const FFontData * FCachedTypefaceData::GetFontData(const FName & InName) const
```

AST · строки 106–110

```
108 Объявляет — const int32 FoundDataIndex = Algo::BinarySearchBy(CachedFontData, InName, &FCachedFontData::BinarySearchKey, &FCachedFontData::KeySortPredicate);
109 Возвращает FoundDataIndex != INDEX_NONE ? CachedFontData[FoundDataIndex].FontData : nullptr
```

<a id="sym-1566318"></a>

## FCachedTypefaceData::GetCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 112 · function

```
void FCachedTypefaceData::GetCachedFontData(TArray<const FFontData * > & OutFontData) const
```

AST · строки 112–118

```
114 Перебор — for (const FCachedFontData& CachedFontDataEntry : CachedFontData)
116   Вызывает OutFontData.Add(CachedFontDataEntry.FontData)
```

<a id="sym-1566319"></a>

## Private::IsFontFileName

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 122 · function

```
bool Private::IsFontFileName(const FString & Filename)
```

AST · строки 122–125

```
124 Возвращает Filename.EndsWith(".ttf") || Filename.EndsWith(".ttc") || Filename.EndsWith(".otf") || Filename.EndsWith(".otc") || Filename.EndsWith(".woff") || Filename.EndsWith(".woff2")
```

<a id="sym-1566320"></a>

## Private::IsFontFileData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 127 · function

```
bool Private::IsFontFileData(const TArray<uint8> & FontFaceDataArray)
```

AST · строки 127–134

```
129 Возвращает FontFaceDataArray.Num() >= 4 && ((FontFaceDataArray[0] == 0x00 && FontFaceDataArray[1] == 0x01 && FontFaceDataArray[2] == 0x00 && FontFaceDataArray[3] == 0x00) || (FontFaceDataArray[0] == 0x4f && FontFaceDataArray[1] == 0x54 && FontFaceDataArray[2] == 0x54 && FontFaceDataArray[3] == 0x4f) || (FontFaceDataArray[0] == 0x74 && FontFaceDataArray[1] == 0x74 && FontFaceDataArray[2] == 0x63 && FontFaceDataArray[3] == 0x66) || //TTC (FontFaceDataArray[0] == 0x77 && FontFaceDataArray[1] == 0x4f && FontFaceDataArray[2] == 0x46 && FontFaceDataArray[3] == 0x46) || //WOFF1 (FontFaceDataArray[0] == 0x77 && FontFaceDataArray[1] == 0x4f && FontFaceDataArray[2] == 0x46 && FontFaceDataArray[3] == 0x32))
```

<a id="sym-1566321"></a>

## FCachedCompositeFontData::FCachedCompositeFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 137 · function

```
FCachedCompositeFontData::FCachedCompositeFontData()
```

AST · строки 137–143

```
138 Инициализирует — : CompositeFont(nullptr) , CachedTypefaces() , CachedPriorityFontRanges() , CachedFontRanges()
142 Пустое тело функции.
```

<a id="sym-1566322"></a>

## FCachedCompositeFontData::FCachedCompositeFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 145 · function

```
FCachedCompositeFontData::FCachedCompositeFontData(const FCompositeFont & InCompositeFont)
```

AST · строки 145–161

```
146 Инициализирует — : CompositeFont(&InCompositeFont) , CachedTypefaces() , CachedPriorityFontRanges() , CachedFontRanges()
152 Вызывает CachedTypefaces.Add(MakeShared<FCachedTypefaceData>(CompositeFont->DefaultTypeface))
153 Вызывает CachedTypefaces.Add(MakeShared<FCachedTypefaceData>(CompositeFont->FallbackTypeface.Typeface, CompositeFont->FallbackTypeface.ScalingFactor))
154 Перебор — for (const FCompositeSubFont& SubTypeface : CompositeFont->SubTypefaces)
156   Объявляет — TSharedPtr<FCachedTypefaceData> CachedTypeface = MakeShared<FCachedTypefaceData>(SubTypeface.Typeface, SubTypeface.ScalingFactor);
157   Вызывает CachedTypefaces.Add(CachedTypeface)
160 Вызывает RefreshFontRanges()
```

<a id="sym-1566323"></a>

## FCachedCompositeFontData::GetTypefaceForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 163 · function

```
const FCachedTypefaceData * FCachedCompositeFontData::GetTypefaceForCodepoint(const UTF32CHAR InCodepoint) const
```

AST · строки 163–210

```
165 Объявляет — const int32 CharIndex = static_cast<int32>(InCodepoint);
167 Объявляет — auto GetTypefaceFromRange = [CharIndex](const TArray<FCachedFontRange>& InFontRanges) -> const FCachedTypefaceData* { auto GetTypefaceFromRangeIndex = [CharIndex, &InFontRanges](const int32 InRangeIndex) { return (InFontRanges.IsValidIndex(InRangeIndex) && InFontRanges[InRangeIndex].Range.Contains(CharIndex)) ? InFontRanges[InRangeIndex].CachedTypeface.Get() : nullptr; }; // Early out if this character is outside the bounds of any range if (InFontRanges.Num() == 0 || CharIndex < InFontRanges[0].Range.GetLowerBoundValue() || CharIndex > InFontRanges.Last().Range.GetUpperBoundValue()) { return nullptr; } // This is only searching the lower-bound of the range, so it will return either the index of the correct range (if the character searched for // *is* the lower-bound of the range), otherwise it will return the next range - we need to test both ranges to see which one we should use const int32 FoundRangeIndex = Algo::LowerBoundBy(InFontRanges, CharIndex, &FCachedFontRange::BinarySearchKey); if (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRangeIndex(FoundRangeIndex)) { return RangeTypeface; } if (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRangeIndex(FoundRangeIndex - 1)) { return RangeTypeface; } return nullptr; };
199 Если (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRange(CachedPriorityFontRanges))
201   Возвращает RangeTypeface
204 Если (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRange(CachedFontRanges))
206   Возвращает RangeTypeface
209 Возвращает CachedTypefaces[CachedTypeface_DefaultIndex].Get()
```

<a id="sym-1566324"></a>

## FCachedCompositeFontData::GetTypefaceForCodepoint::__anon63bd74720102

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 168 · function

```
const FCachedTypefaceData * FCachedCompositeFontData::GetTypefaceForCodepoint::__anon63bd74720102(const TArray<FCachedFontRange>& InFontRanges)
```

Лямбда AST · строки 168–197

```
167 Захват лямбды — [CharIndex]
169 Объявляет — auto GetTypefaceFromRangeIndex = [CharIndex, &InFontRanges](const int32 InRangeIndex) { return (InFontRanges.IsValidIndex(InRangeIndex) && InFontRanges[InRangeIndex].Range.Contains(CharIndex)) ? InFontRanges[InRangeIndex].CachedTypeface.Get() : nullptr; };
177 Если (InFontRanges.Num() == 0 || CharIndex < InFontRanges[0].Range.GetLowerBoundValue() || CharIndex > InFontRanges.Last().Range.GetUpperBoundValue())
179   Возвращает nullptr
184 Объявляет — const int32 FoundRangeIndex = Algo::LowerBoundBy(InFontRanges, CharIndex, &FCachedFontRange::BinarySearchKey);
186 Если (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRangeIndex(FoundRangeIndex))
188   Возвращает RangeTypeface
191 Если (const FCachedTypefaceData* RangeTypeface = GetTypefaceFromRangeIndex(FoundRangeIndex - 1))
193   Возвращает RangeTypeface
196 Возвращает nullptr
```

<a id="sym-1566325"></a>

## FCachedCompositeFontData::GetTypefaceForCodepoint::__anon63bd74720102::__anon63bd74720202

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 170 · function

```
FCachedCompositeFontData::GetTypefaceForCodepoint::__anon63bd74720102::__anon63bd74720202(const int32 InRangeIndex)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [CharIndex, &InFontRanges]
171 Возвращает (InFontRanges.IsValidIndex(InRangeIndex) && InFontRanges[InRangeIndex].Range.Contains(CharIndex)) ? InFontRanges[InRangeIndex].CachedTypeface.Get() : nullptr
```

<a id="sym-1566326"></a>

## FCachedCompositeFontData::GetCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 212 · function

```
void FCachedCompositeFontData::GetCachedFontData(TArray<const FFontData * > & OutFontData) const
```

AST · строки 212–218

```
214 Перебор — for (const auto& CachedTypeface : CachedTypefaces)
216   Вызывает CachedTypeface->GetCachedFontData(OutFontData)
```

<a id="sym-1566327"></a>

## FCachedCompositeFontData::RefreshFontRanges

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 220 · function

```
void FCachedCompositeFontData::RefreshFontRanges()
```

AST · строки 220–311

```
223 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(FInternationalization::Get().GetCurrentLanguage()->GetName());
224 Объявляет — auto IsPriorityCulture = [&PrioritizedCultureNames](const FString& InCultures) -> bool { TArray<FString> CultureNames; InCultures.ParseIntoArray(CultureNames, TEXT(";")); for (const FString& CultureName : CultureNames) { if (PrioritizedCultureNames.Contains(CultureName)) { return true; } } return false; };
241 Вызывает CachedPriorityFontRanges.Reset()
242 Вызывает CachedFontRanges.Reset()
245 Цикл — for (int32 SubTypefaceIndex = 0; SubTypefaceIndex < CompositeFont->SubTypefaces.Num(); ++SubTypefaceIndex)
247   Объявляет — const int32 CachedTypefaceIndex = CachedTypeface_FirstSubTypefaceIndex + SubTypefaceIndex;
248   Если (!CachedTypefaces.IsValidIndex(CachedTypefaceIndex))
250     Переходит к следующей итерации — continue;
253   Объявляет — const FCompositeSubFont& SubTypeface = CompositeFont->SubTypefaces[SubTypefaceIndex];
254   Объявляет — TSharedPtr<FCachedTypefaceData> CachedTypeface = CachedTypefaces[CachedTypefaceIndex];
256   Объявляет — TArray<FCachedFontRange>* CachedFontRangesPtr = SubTypeface.Cultures.IsEmpty() ? &CachedFontRanges : IsPriorityCulture(SubTypeface.Cultures) ? &CachedPriorityFontRanges : nullptr;
257   Если (CachedFontRangesPtr)
259     Перебор — for (const FInt32Range& Range : SubTypeface.CharacterRanges)
261       Если (!Range.IsEmpty())
266         Объявляет — FInt32Range ClampedRange = Range;
267         Вызывает ClampedRange.SetUpperBoundValue(FMath::Min(Range.GetUpperBoundValue(), TNumericLimits<int32>::Max() - 1))
268         Вызывает CachedFontRangesPtr->Emplace(MoveTemp(ClampedRange), CachedTypeface)
274 Если (GNormalizeCachedFontRanges)
277   Объявляет — TArray<FCachedFontRange> NormalizedCachedPriorityFontRanges = FCachedCompositeFontData::NormalizeFontRanges(CachedPriorityFontRanges);
278   Записывает в CachedPriorityFontRanges значение MoveTemp(NormalizedCachedPriorityFontRanges)
279   Объявляет — TArray<FCachedFontRange> NormalizedCachedFontRanges = FCachedCompositeFontData::NormalizeFontRanges(CachedFontRanges);
280   Записывает в CachedFontRanges значение MoveTemp(NormalizedCachedFontRanges)
281   Завершает вызов без значения
285 Вызывает CachedPriorityFontRanges.Sort(&FCachedFontRange::SortPredicate)
286 Вызывает CachedFontRanges.Sort(&FCachedFontRange::SortPredicate)
289 Объявляет — auto MergeContiguousRanges = [](TArray<FCachedFontRange>& InFontRanges) { for (int32 RangeIndex = 0; RangeIndex < InFontRanges.Num() - 1; ++RangeIndex) { FCachedFontRange& ThisRange = InFontRanges[RangeIndex]; const FCachedFontRange& NextRange = InFontRanges[RangeIndex + 1]; check(!ThisRange.Range.IsEmpty() && !NextRange.Range.IsEmpty()); // Can only merge ranges with the same typeface if (ThisRange.CachedTypeface == NextRange.CachedTypeface && (ThisRange.Range.Overlaps(NextRange.Range) || ThisRange.Range.GetUpperBoundValue() + 1 == NextRange.Range.GetLowerBoundValue())) { ThisRange.Range = FInt32Range( FInt32Range::BoundsType::Inclusive(ThisRange.Range.GetLowerBoundValue()), FInt32Range::BoundsType::Inclusive(FMath::Max(ThisRange.Range.GetUpperBoundValue(), NextRange.Range.GetUpperBoundValue())) ); InFontRanges.RemoveAt(RangeIndex + 1, EAllowShrinking::No); } } };
309 Вызывает MergeContiguousRanges(CachedPriorityFontRanges)
310 Вызывает MergeContiguousRanges(CachedFontRanges)
```

<a id="sym-1566328"></a>

## FCachedCompositeFontData::RefreshFontRanges::__anon63bd74720302

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 225 · function

```
bool FCachedCompositeFontData::RefreshFontRanges::__anon63bd74720302(const FString& InCultures)
```

Лямбда AST · строки 225–238

```
224 Захват лямбды — [&PrioritizedCultureNames]
226 Объявляет — TArray<FString> CultureNames;
227 Вызывает InCultures.ParseIntoArray(CultureNames, TEXT(";"))
229 Перебор — for (const FString& CultureName : CultureNames)
231   Если (PrioritizedCultureNames.Contains(CultureName))
233     Возвращает true
237 Возвращает false
```

<a id="sym-1566329"></a>

## FCachedCompositeFontData::RefreshFontRanges::__anon63bd74720402

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 290 · function

```
FCachedCompositeFontData::RefreshFontRanges::__anon63bd74720402(TArray<FCachedFontRange>& InFontRanges)
```

Лямбда AST · строки 290–308

```
289 Захват лямбды — []
291 Цикл — for (int32 RangeIndex = 0; RangeIndex < InFontRanges.Num() - 1; ++RangeIndex)
293   Объявляет — FCachedFontRange& ThisRange = InFontRanges[RangeIndex];
294   Объявляет — const FCachedFontRange& NextRange = InFontRanges[RangeIndex + 1];
296   Вызывает check(!ThisRange.Range.IsEmpty() && !NextRange.Range.IsEmpty())
299   Если (ThisRange.CachedTypeface == NextRange.CachedTypeface && (ThisRange.Range.Overlaps(NextRange.Range) || ThisRange.Range.GetUpperBoundValue() + 1 == NextRange.Range.GetLowerBoundValue()))
301     Записывает в ThisRange.Range значение FInt32Range( FInt32Range::BoundsType::Inclusive(ThisRange.Range.GetLowerBoundValue()), FInt32Range::BoundsType::Inclusive(FMath::Max(ThisRange.Range.GetUpperBoundValue(), NextRange.Range.GetUpperBoundValue())) )
305     Вызывает InFontRanges.RemoveAt(RangeIndex + 1, EAllowShrinking::No)
```

<a id="sym-1566330"></a>

## FCachedCompositeFontData::NormalizeFontRanges

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 313 · function

```
TArray<FCachedCompositeFontData::FCachedFontRange> FCachedCompositeFontData::NormalizeFontRanges(const TArray<FCachedCompositeFontData::FCachedFontRange> & InFontRanges)
```

AST · строки 313–482

```
315 Объявляет — TArray< FCachedFontRange> OutFontRanges;
316 Если (InFontRanges.IsEmpty())
318   Возвращает OutFontRanges
321 Вызывает OutFontRanges.Reserve(InFontRanges.Num())
330 Операция — struct FSweepEvent { FSweepEvent() = default; FSweepEvent(int32 InPosition, int32 InFontRangeIndex, bool bInStart) : Position(InPosition) , FontRangeIndex(InFontRangeIndex) , bStart(bInStart) { } static bool SortPredicate(const FSweepEvent& A, const FSweepEvent& B) { if (A.Position != B.Position) { return A.Position < B.Position; } else if (A.bStart != B.bStart) { // We will prioritize end events over start events return static_cast<int32>(A.bStart) < static_cast<int32>(B.bStart); } // We use the order we processed the font ranges be the tie breaker if everything else is equal return A.FontRangeIndex < B.FontRangeIndex; } bool IsValid() const { return FontRangeIndex != INDEX_NONE && Position >= 0; } /** The position of this event on the number line*/ int32 Position = INDEX_NONE; /** Index of the font range this event was decomposed from*/ int32 FontRangeIndex = INDEX_NONE; /** If this event at the position of the number line is the start of a range. True if it is the start and false if it is the end of the range*/ bool bStart = false; }
366 Объявляет — TArray<FSweepEvent> SweepEvents;
368 Вызывает SweepEvents.Reserve(InFontRanges.Num() * 2)
369 Цикл — for (int32 Index = 0; Index < InFontRanges.Num(); ++Index)
371   Объявляет — const FCachedFontRange& FontRange = InFontRanges[Index];
373   Вызывает check(!FontRange.Range.IsEmpty())
374   Вызывает SweepEvents.Emplace(FontRange.Range.GetLowerBoundValue(), Index, true)
377   Вызывает check(FontRange.Range.GetUpperBoundValue() != TNumericLimits<int32>::Max())
383   Вызывает SweepEvents.Emplace(FontRange.Range.GetUpperBoundValue() + 1, Index, false)
386 Вызывает check(SweepEvents.Num() == InFontRanges.Num() * 2)
387 Вызывает SweepEvents.Sort(&FSweepEvent::SortPredicate)
392 Объявляет — TArray<int32> ActiveFontRangeIndexHeap;
393 Вызывает ActiveFontRangeIndexHeap.Reserve(InFontRanges.Num())
395 Объявляет — auto FontRangeComparator = [&InFontRanges](const int32 A, const int32 B) { const int32 SizeA = InFontRanges[A].Range.Size<int32>(); const int32 SizeB = InFontRanges[B].Range.Size<int32>(); // We want to prioritize font ranges that are smaller and more specific // E.g We have a range (1, 1000) associated with Font A and (50, 100) associated with Font B. B has the smaller range // so we assume that it takes precedence over FontA if (SizeA != SizeB) { return SizeA < SizeB; } // If the size of the unicode ranges are identical, then we return the range that came first in the user declaration return A < B; };
410 Объявляет — TBitArray<> FontRangeActiveStatus;
411 Вызывает FontRangeActiveStatus.Init(false, InFontRanges.Num())
413 Цикл — for (int32 Index = 0; Index < SweepEvents.Num(); )
415   Объявляет — const int32 CurrentPosition = SweepEvents[Index].Position;
417   Цикл с условием — while (Index < SweepEvents.Num() && SweepEvents[Index].Position == CurrentPosition)
419     Объявляет — const FSweepEvent& CurrentEvent = SweepEvents[Index];
420     Вызывает check(CurrentEvent.IsValid())
421     Если (CurrentEvent.bStart)
423       Записывает в FontRangeActiveStatus[CurrentEvent.FontRangeIndex] значение true
424       Вызывает ActiveFontRangeIndexHeap.HeapPush(CurrentEvent.FontRangeIndex, FontRangeComparator)
426     Иначе
428       Записывает в FontRangeActiveStatus[CurrentEvent.FontRangeIndex] значение false
432     Операция — ++Index
437   Объявляет — int32 ActiveFontRangeIndex = INDEX_NONE;
438   Цикл с условием — while (!ActiveFontRangeIndexHeap.IsEmpty())
440     Объявляет — int32 TopIndex = ActiveFontRangeIndexHeap.HeapTop();
441     Если (FontRangeActiveStatus[TopIndex])
443       Записывает в ActiveFontRangeIndex значение TopIndex
444       Выходит из ближайшего цикла или switch — break;
447     Вызывает ActiveFontRangeIndexHeap.HeapPopDiscard(FontRangeComparator, EAllowShrinking::No)
451   Если (ActiveFontRangeIndex == INDEX_NONE)
453     Переходит к следующей итерации — continue;
456   Вызывает check(Index != SweepEvents.Num())
459   Объявляет — const int32 LowerBound = CurrentPosition;
461   Объявляет — const int32 UpperBound = SweepEvents[Index].Position - 1;
463   Вызывает check(UpperBound >= LowerBound)
464   Объявляет — const TSharedPtr<FCachedTypefaceData>& ActiveFontFace = InFontRanges[ActiveFontRangeIndex].CachedTypeface;
466   Объявляет — FInt32Range NewRange(FInt32Range::BoundsType::Inclusive(LowerBound), FInt32Range::BoundsType::Inclusive(UpperBound));
468   Если (!OutFontRanges.IsEmpty())
470     Объявляет — FCachedFontRange& PreviousFontRange = OutFontRanges.Last();
472     Если (PreviousFontRange.CachedTypeface == ActiveFontFace && PreviousFontRange.Range.Adjoins(NewRange))
474       Вызывает PreviousFontRange.Range.SetUpperBoundValue(UpperBound)
475       Переходит к следующей итерации — continue;
479   Вызывает OutFontRanges.Emplace(MoveTemp(NewRange), ActiveFontFace)
481 Возвращает OutFontRanges
```

<a id="sym-1566331"></a>

## FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::FSweepEvent

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 332 · prototype

```
FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::FSweepEvent()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566332"></a>

## FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::FSweepEvent

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 333 · function

```
FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::FSweepEvent(int32 InPosition,int32 InFontRangeIndex,bool bInStart)
```

AST · строки 333–339

```
334 Инициализирует — : Position(InPosition) , FontRangeIndex(InFontRangeIndex) , bStart(bInStart)
337 Пустое тело функции.
```

<a id="sym-1566333"></a>

## FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::SortPredicate

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 340 · function

```
bool FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::SortPredicate(const FSweepEvent & A,const FSweepEvent & B)
```

AST · строки 340–353

```
342 Если (A.Position != B.Position)
344   Возвращает A.Position < B.Position
346 Иначе
346   Если (A.bStart != B.bStart)
349     Возвращает static_cast<int32>(A.bStart) < static_cast<int32>(B.bStart)
352 Возвращает A.FontRangeIndex < B.FontRangeIndex
```

<a id="sym-1566334"></a>

## FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::IsValid

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 355 · function

```
bool FCachedCompositeFontData::NormalizeFontRanges::FSweepEvent::IsValid() const
```

AST · строки 355–358

```
357 Возвращает FontRangeIndex != INDEX_NONE && Position >= 0
```

<a id="sym-1566335"></a>

## FCachedCompositeFontData::NormalizeFontRanges::__anon63bd74720502

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 396 · function

```
FCachedCompositeFontData::NormalizeFontRanges::__anon63bd74720502(const int32 A, const int32 B)
```

Лямбда AST · строки 396–408

```
395 Захват лямбды — [&InFontRanges]
397 Объявляет — const int32 SizeA = InFontRanges[A].Range.Size<int32>();
398 Объявляет — const int32 SizeB = InFontRanges[B].Range.Size<int32>();
402 Если (SizeA != SizeB)
404   Возвращает SizeA < SizeB
407 Возвращает A < B
```

<a id="sym-1566336"></a>

## FCompositeFontCache::FCompositeFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 484 · function

```
FCompositeFontCache::FCompositeFontCache(const FFreeTypeLibrary * InFTLibrary)
```

AST · строки 484–490

```
485 Инициализирует — : FTLibrary(InFTLibrary)
487 Вызывает check(FTLibrary)
489 Вызывает FInternationalization::Get().OnCultureChanged().AddRaw(this, &FCompositeFontCache::HandleCultureChanged)
```

<a id="sym-1566337"></a>

## FCompositeFontCache::~FCompositeFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 492 · function

```
FCompositeFontCache::~FCompositeFontCache()
```

AST · строки 492–501

```
494 Вызывает FInternationalization::Get().OnCultureChanged().RemoveAll(this)
496 Перебор — for (FAsyncTask<FAsyncLoadFontFaceData>* LoadFontFaceTask : LoadFontFaceTasks)
498   Вызывает LoadFontFaceTask->EnsureCompletion()
499   Операция — delete LoadFontFaceTask
```

<a id="sym-1566338"></a>

## FCompositeFontCache::GetDefaultFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 504 · function

```
const FFontData & FCompositeFontCache::GetDefaultFontData(const FSlateFontInfo & InFontInfo)
```

Границы Ctags · строки 504–528

```
506 Объявляет — static const FFontData DummyFontData;
508 Объявляет — const FCompositeFont* const ResolvedCompositeFont = InFontInfo.GetCompositeFont();
509 Объявляет — const FCachedTypefaceData* const CachedTypefaceData = GetDefaultCachedTypeface(ResolvedCompositeFont);
510 Если (CachedTypefaceData)
513   Объявляет — const FFontData* FoundFontData = CachedTypefaceData->GetFontData(InFontInfo.TypefaceFontName);
514   Если (FoundFontData)
516     Возвращает *FoundFontData
520   Записывает в FoundFontData значение CachedTypefaceData->GetPrimaryFontData()
521   Если (FoundFontData)
523     Возвращает *FoundFontData
527 Возвращает DummyFontData
```

<a id="sym-1566339"></a>

## FCompositeFontCache::HasLoadedFontForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 530 · function

```
bool FCompositeFontCache::HasLoadedFontForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint)
```

AST · строки 530–608

```
532 Объявляет — const FCompositeFont* const ResolvedCompositeFont = InFontInfo.GetCompositeFont();
533 Объявляет — const FCachedTypefaceData* const CachedDefaultTypefaceData = GetDefaultCachedTypeface(ResolvedCompositeFont);
534 Объявляет — const FCachedTypefaceData* const CachedTypefaceData = GetCachedTypefaceForCodepoint(ResolvedCompositeFont, InCodepoint);
535 Если (!CachedTypefaceData)
537   Возвращает false
540 Объявляет — auto IsFontValidAndNotLoading = [this](const FFontData* InFoundFontData) { if (!InFoundFontData) { return false; } // if this font supports the codepoint and it's not in loading state, we are good, no need for further tests TSharedPtr<FFreeTypeFace> FaceAndMemory = FontFaceMap.FindRef(*InFoundFontData); if (FaceAndMemory.IsValid() && FaceAndMemory->IsFaceValid() && !FaceAndMemory->IsFaceLoading()) { return true; } return false; };
557 Объявляет — auto FontDataMightSupportCodepoint = [this, InCodepoint, &IsFontValidAndNotLoading](const FFontData* InFoundFontData) { if (!InFoundFontData) { return false; } if (!IsFontValidAndNotLoading(InFoundFontData)) { // Font not loaded; assume it can render the codepoint return true; } return DoesFontDataSupportCodepoint(*InFoundFontData, InCodepoint); };
574 Объявляет — const FFontData* FoundFontData = CachedTypefaceData->GetFontData(InFontInfo.TypefaceFontName);
575 Если (!FoundFontData)
578   Возвращает false
581 Если (FontDataMightSupportCodepoint(FoundFontData))
583   Возвращает true
587 Если (CachedTypefaceData && CachedTypefaceData != CachedDefaultTypefaceData)
589   Если (const FFontData* const FoundDefaultFontData = CachedDefaultTypefaceData->GetFontData(InFontInfo.TypefaceFontName))
591     Объявляет — const TSet<FName>& DefaultFontAttributes = GetFontAttributes(*FoundDefaultFontData);
592     Записывает в FoundFontData значение GetBestMatchFontForAttributes(CachedTypefaceData, DefaultFontAttributes)
593     Если (FontDataMightSupportCodepoint(FoundFontData))
595       Возвращает true
601 Записывает в FoundFontData значение CachedTypefaceData->GetPrimaryFontData()
602 Если (FontDataMightSupportCodepoint(FoundFontData))
604   Возвращает true
607 Возвращает false
```

<a id="sym-1566340"></a>

## FCompositeFontCache::HasLoadedFontForCodepoint::__anon63bd74720602

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 541 · function

```
FCompositeFontCache::HasLoadedFontForCodepoint::__anon63bd74720602(const FFontData* InFoundFontData)
```

Лямбда AST · строки 541–555

```
540 Захват лямбды — [this]
542 Если (!InFoundFontData)
544   Возвращает false
548 Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = FontFaceMap.FindRef(*InFoundFontData);
549 Если (FaceAndMemory.IsValid() && FaceAndMemory->IsFaceValid() && !FaceAndMemory->IsFaceLoading())
551   Возвращает true
554 Возвращает false
```

<a id="sym-1566341"></a>

## FCompositeFontCache::HasLoadedFontForCodepoint::__anon63bd74720702

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 558 · function

```
FCompositeFontCache::HasLoadedFontForCodepoint::__anon63bd74720702(const FFontData* InFoundFontData)
```

Лямбда AST · строки 558–571

```
557 Захват лямбды — [this, InCodepoint, &IsFontValidAndNotLoading]
559 Если (!InFoundFontData)
561   Возвращает false
564 Если (!IsFontValidAndNotLoading(InFoundFontData))
567   Возвращает true
570 Возвращает DoesFontDataSupportCodepoint(*InFoundFontData, InCodepoint)
```

<a id="sym-1566342"></a>

## FCompositeFontCache::GetFontDataForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 610 · function

```
const FFontData & FCompositeFontCache::GetFontDataForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint,float & OutScalingFactor)
```

Границы Ctags · строки 610–692

```
612 Объявляет — static const FFontData DummyFontData;
614 Объявляет — auto GetFontDataForCharacterInTypeface = [this, InCodepoint, &InFontInfo](const FCachedTypefaceData* InCachedTypefaceData, const FCachedTypefaceData* InCachedDefaultTypefaceData, const bool InSkipCharacterCheck) -> const FFontData* { // Try to find the correct font from the typeface const FFontData* FoundFontData = InCachedTypefaceData->GetFontData(InFontInfo.TypefaceFontName); if (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint))) { return FoundFontData; } // Failing that, try and find a font by the attributes of the default font with the given name if (InCachedDefaultTypefaceData && InCachedTypefaceData != InCachedDefaultTypefaceData) { check(InCachedDefaultTypefaceData); if (const FFontData* const FoundDefaultFontData = InCachedDefaultTypefaceData->GetFontData(InFontInfo.TypefaceFontName)) { const TSet<FName>& DefaultFontAttributes = GetFontAttributes(*FoundDefaultFontData); FoundFontData = GetBestMatchFontForAttributes(InCachedTypefaceData, DefaultFontAttributes); if (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint))) { return FoundFontData; } } } // Failing that, try the primary font FoundFontData = InCachedTypefaceData->GetPrimaryFontData(); if (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint))) { return FoundFontData; } return nullptr; };
649 Объявляет — const FCompositeFont* const ResolvedCompositeFont = InFontInfo.GetCompositeFont();
650 Объявляет — const FCachedTypefaceData* const CachedTypefaceData = GetCachedTypefaceForCodepoint(ResolvedCompositeFont, InCodepoint);
651 Если (CachedTypefaceData)
653   Объявляет — const FCachedTypefaceData* const CachedDefaultTypefaceData = GetDefaultCachedTypeface(ResolvedCompositeFont);
654   Объявляет — const FCachedTypefaceData* const CachedFallbackTypefaceData = GetFallbackCachedTypeface(ResolvedCompositeFont);
655   Вызывает check(CachedDefaultTypefaceData && CachedFallbackTypefaceData)
658   Если (const FFontData* FoundFontData = GetFontDataForCharacterInTypeface(CachedTypefaceData, CachedDefaultTypefaceData, /*InSkipCharacterCheck*/false))
660     Записывает в OutScalingFactor значение CachedTypefaceData->GetScalingFactor()
661     Возвращает *FoundFontData
665   Если (CachedTypefaceData != CachedDefaultTypefaceData)
667     Если (const FFontData* FoundFontData = GetFontDataForCharacterInTypeface(CachedDefaultTypefaceData, nullptr, /*InSkipCharacterCheck*/false))
669       Записывает в OutScalingFactor значение CachedDefaultTypefaceData->GetScalingFactor()
670       Возвращает *FoundFontData
675   Если (const FFontData* FoundFontData = GetFontDataForCharacterInTypeface(CachedFallbackTypefaceData, CachedDefaultTypefaceData, /*InSkipCharacterCheck*/true))
677     Записывает в OutScalingFactor значение CachedFallbackTypefaceData->GetScalingFactor()
678     Вызывает UE_LOGF(LogSlate, Verbose, "Using fallback font %ls for codepoint U+%x, as it was not found in default nor sub typefaces of SlateFontInfo %ls.", *FoundFontData->GetFontFilename(), InCodepoint, *InFontInfo.TypefaceFontName.ToString())
679     Возвращает *FoundFontData
683   Если (const FFontData* FoundFontData = GetFontDataForCharacterInTypeface(CachedDefaultTypefaceData, nullptr, /*InSkipCharacterCheck*/true))
685     Записывает в OutScalingFactor значение CachedDefaultTypefaceData->GetScalingFactor()
686     Возвращает *FoundFontData
690 Записывает в OutScalingFactor значение 1.0f
691 Возвращает DummyFontData
```

<a id="sym-1566343"></a>

## FCompositeFontCache::GetFontDataForCodepoint::__anon63bd74720802

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 615 · function

```
const FFontData * FCompositeFontCache::GetFontDataForCodepoint::__anon63bd74720802(const FCachedTypefaceData* InCachedTypefaceData, const FCachedTypefaceData* InCachedDefaultTypefaceData, const bool InSkipCharacterCheck)
```

Лямбда AST · строки 615–647

```
614 Захват лямбды — [this, InCodepoint, &InFontInfo]
617 Объявляет — const FFontData* FoundFontData = InCachedTypefaceData->GetFontData(InFontInfo.TypefaceFontName);
618 Если (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint)))
620   Возвращает FoundFontData
624 Если (InCachedDefaultTypefaceData && InCachedTypefaceData != InCachedDefaultTypefaceData)
626   Вызывает check(InCachedDefaultTypefaceData)
628   Если (const FFontData* const FoundDefaultFontData = InCachedDefaultTypefaceData->GetFontData(InFontInfo.TypefaceFontName))
630     Объявляет — const TSet<FName>& DefaultFontAttributes = GetFontAttributes(*FoundDefaultFontData);
631     Записывает в FoundFontData значение GetBestMatchFontForAttributes(InCachedTypefaceData, DefaultFontAttributes)
632     Если (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint)))
634       Возвращает FoundFontData
640 Записывает в FoundFontData значение InCachedTypefaceData->GetPrimaryFontData()
641 Если (FoundFontData && (InSkipCharacterCheck || DoesFontDataSupportCodepoint(*FoundFontData, InCodepoint)))
643   Возвращает FoundFontData
646 Возвращает nullptr
```

<a id="sym-1566344"></a>

## FCompositeFontCache::GetFontFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 694 · function

```
TSharedPtr<FFreeTypeFace> FCompositeFontCache::GetFontFace(const FFontData & InFontData)
```

AST · строки 694–794

```
696 Вызывает LLM_SCOPE_BYTAG(UI_Text)
698 Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = FontFaceMap.FindRef(InFontData);
699 Если (!FaceAndMemory.IsValid() && InFontData.HasFont())
701   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateLoadFont)
704   Объявляет — TArray<FString> LogMessages;
705   Объявляет — const FString& FontFilename = InFontData.GetFontFilename();
708   Объявляет — FFontFaceDataConstPtr FontFaceData = InFontData.GetFontFaceData();
709   Если (FontFaceData.IsValid() && FontFaceData->HasData())
711     Записывает в FaceAndMemory значение MakeShared<FFreeTypeFace>(FTLibrary, FontFaceData.ToSharedRef(), InFontData.GetSubFaceIndex(), InFontData.GetLayoutMethod())
716   Если (!FaceAndMemory.IsValid())
718     Выбор ветви — switch (InFontData.GetLoadingPolicy())
720       Ветка EFontLoadingPolicy::LazyLoad
722         Если (UE::Private::FontCacheCompositeFont::IsAsyncFontLoadingAllowed())
724           Вызывает LogMessages.Add(FString::Printf(TEXT("Requested to async lazy load '%s' font file with subface index %d in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
725           Объявляет — FAsyncTask<FAsyncLoadFontFaceData>* AsyncFontLoadTaskPtr = new FAsyncTask<FAsyncLoadFontFaceData>(InFontData);
726           Вызывает LoadFontFaceTasks.Add(AsyncFontLoadTaskPtr)
727           Вызывает AsyncFontLoadTaskPtr->StartBackgroundTask()
729           Записывает в FaceAndMemory значение MakeShared<FFreeTypeFace>(InFontData.GetLayoutMethod())
731         Иначе
733           Вызывает LogMessages.Add(FString::Printf(TEXT("Synchronously lazy loading font file '%s' with subface index %d in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
734           Объявляет — const double FontDataLoadStartTime = FPlatformTime::Seconds();
736           Объявляет — TArray<uint8> FontFaceDataArray;
737           Если (FFileHelper::LoadFileToArray(FontFaceDataArray, *FontFilename))
739             Объявляет — const int32 FontDataSizeKB = (FontFaceDataArray.Num() + 1023) / 1024;
740             Вызывает LogMessages.Add(FString::Printf(TEXT("Took %f seconds to synchronously load lazily loaded font '%s' (%dK) on %s thread."), float(FPlatformTime::Seconds() - FontDataLoadStartTime), *FontFilename, FontDataSizeKB, GetCurrentSlateTextureAtlasThreadIdAsString()))
742             Если (Private::IsFontFileName(FontFilename) || Private::IsFontFileData(FontFaceDataArray))
744               Записывает в FaceAndMemory значение MakeShared<FFreeTypeFace>(FTLibrary, FFontFaceData::MakeFontFaceData(MoveTemp(FontFaceDataArray)), InFontData.GetSubFaceIndex(), InFontData.GetLayoutMethod())
745               Вызывает LogMessages.Add(FString::Printf(TEXT("Freetype font face in memory successfully created with synchronously loaded raw font file '%s' subface %d in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
747             Иначе
749               Объявляет — FFontFaceDataRef FontFaceData = FFontFaceData::MakeFontFaceData();
750               Объявляет — FMemoryReader Ar(FontFaceDataArray, true);
751               Вызывает FontFaceData->Serialize(Ar)
753               Записывает в FaceAndMemory значение MakeShared<FFreeTypeFace>(FTLibrary, FontFaceData, InFontData.GetSubFaceIndex(), InFontData.GetLayoutMethod())
754               Вызывает LogMessages.Add(FString::Printf(TEXT("Freetype font face in memory successfully created with synchronously loaded cooked font file '%s' subface %d in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
759         Выходит из ближайшего цикла или switch — break;
760       Ветка EFontLoadingPolicy::Stream
762         Вызывает LogMessages.Add(FString::Printf(TEXT("Requested to stream font file '%s' with subfontface index %d in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
763         Записывает в FaceAndMemory значение MakeShared<FFreeTypeFace>(FTLibrary, InFontData.GetFontFilename(), InFontData.GetSubFaceIndex(), InFontData.GetLayoutMethod())
765         Выходит из ближайшего цикла или switch — break;
766       Ветка default
767         Выходит из ближайшего цикла или switch — break;
772   Если (FaceAndMemory.IsValid())
774     Вызывает FaceAndMemory->OverrideAscent(InFontData.IsAscendOverridden(), InFontData.GetAscendOverriddenValue())
775     Вызывает FaceAndMemory->OverrideDescent(InFontData.IsDescendOverridden(), InFontData.GetDescendOverriddenValue())
777     Вызывает FontFaceMap.Add(InFontData, FaceAndMemory)
778     Вызывает LogMessages.Add(FString::Printf(TEXT("Font face '%s' subface index %d successfully added to font face map in %s thread."), *FontFilename, InFontData.GetSubFaceIndex(), GetCurrentSlateTextureAtlasThreadIdAsString()))
779     Перебор — for (const FString& LogMessage : LogMessages)
781       Вызывает UE_LOGF(LogSlate, Display, "%ls", *LogMessage)
783     Ветка препроцессора — #if WITH_EDITOR //Triggers texts layout regeneration only in editor, don't want to slow down things in engine.
784       Операция — GSlateLayoutGeneration++
787   Иначе
789     Вызывает FaceAndMemory.Reset()
790     Вызывает UE_LOGF(LogSlate, Warning, "GetFontFace failed to load or process '%ls' with subface index %d", *FontFilename, InFontData.GetSubFaceIndex())
793 Возвращает FaceAndMemory
```

<a id="sym-1566345"></a>

## FCompositeFontCache::GetFontAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 796 · function

```
const TSet<FName> & FCompositeFontCache::GetFontAttributes(const FFontData & InFontData)
```

Границы Ctags · строки 796–802

```
798 Объявляет — static const TSet<FName> DummyAttributes;
800 Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = GetFontFace(InFontData);
801 Возвращает (FaceAndMemory.IsValid()) ? FaceAndMemory->GetAttributes() : DummyAttributes
```

<a id="sym-1566346"></a>

## FCompositeFontCache::FlushCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 804 · function

```
void FCompositeFontCache::FlushCompositeFont(const FCompositeFont & InCompositeFont)
```

Передаёт управление CompositeFontToCachedDataMap.Remove с аргументами &InCompositeFont. Сам вызов записан как отдельная инструкция.

AST · строки 804–807

```
806 Вызывает CompositeFontToCachedDataMap.Remove(&InCompositeFont)
```

<a id="sym-1566347"></a>

## FCompositeFontCache::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 809 · function

```
void FCompositeFontCache::FlushCache()
```

AST · строки 809–814

```
811 Вызывает UE_LOGF(LogSlate, Display, "Flushing composite font cache on %ls thread. Clearing %d entries in composite font map and %d entries in font face map.", GetCurrentSlateTextureAtlasThreadIdAsString(), CompositeFontToCachedDataMap.Num(), FontFaceMap.Num())
812 Вызывает CompositeFontToCachedDataMap.Empty()
813 Вызывает FontFaceMap.Empty()
```

<a id="sym-1566348"></a>

## FCompositeFontCache::Update

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 816 · function

```
void FCompositeFontCache::Update()
```

AST · строки 816–884

```
818 Если (LoadFontFaceTasks.Num() > 0)
820   Объявляет — bool bRefreshNeeded = false;
821   Объявляет — const int32 NumLoadFontFaceTasks = LoadFontFaceTasks.Num();
822   Объявляет — int32 NumCompletedFontFaceTasks = 0;
823   Объявляет — const TCHAR* CurrentThreadString = GetCurrentSlateTextureAtlasThreadIdAsString();
824   Вызывает UE_LOGF(LogSlate, Verbose, "Updating composite font cache on %ls thread. %d font loading tasks need updating.", CurrentThreadString, NumLoadFontFaceTasks)
825   Цикл — for (int32 LoadTaskIndex = 0; LoadTaskIndex < LoadFontFaceTasks.Num(); LoadTaskIndex++)
827     Объявляет — FAsyncTask<FAsyncLoadFontFaceData>* LoadFontFaceTask = LoadFontFaceTasks[LoadTaskIndex];
828     Если (LoadFontFaceTask->IsDone())
830       Объявляет — TArray<uint8>& FontFaceDataArray = LoadFontFaceTask->GetTask().GetFontFaceData();
831       Объявляет — const FString& FontFilename = LoadFontFaceTask->GetTask().GetFontData().GetFontFilename();
833       Объявляет — const FFontData& FontData = LoadFontFaceTask->GetTask().GetFontData();
834       Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = FontFaceMap.FindRef(FontData);
835       Если (FaceAndMemory.IsValid())
837         Если (FontFaceDataArray.Num() > 0)
839           Если (Private::IsFontFileName(FontFilename) || Private::IsFontFileData(FontFaceDataArray))
841             Вызывает FaceAndMemory->CompleteAsyncLoad(FTLibrary, FFontFaceData::MakeFontFaceData(MoveTemp(FontFaceDataArray)), FontData.GetSubFaceIndex())
842             Вызывает UE_LOGF(LogSlate, Display, "Freetype font face in memory successfully updated with async loaded raw font file '%ls' subface %d in %ls thread.", *FontFilename, FontData.GetSubFaceIndex(), CurrentThreadString)
845           Иначе
847             Объявляет — FFontFaceDataRef FontFaceData = FFontFaceData::MakeFontFaceData();
848             Объявляет — FMemoryReader Ar(FontFaceDataArray, true);
849             Вызывает FontFaceData->Serialize(Ar)
851             Вызывает FaceAndMemory->CompleteAsyncLoad(FTLibrary, FontFaceData, FontData.GetSubFaceIndex())
852             Вызывает UE_LOGF(LogSlate, Display, "Freetype font face in memory successfully updated with async loaded cooked font file '%ls' subface %d in %ls thread.", *FontFilename, FontData.GetSubFaceIndex(), CurrentThreadString)
855         Иначе
857           Вызывает FaceAndMemory->FailAsyncLoad()
858           Вызывает UE_LOGF(LogSlate, Warning, "Async loaded font data for '%ls' font file with subface index %d on %ls thread is empty. The font face will not be available.", *FontFilename, FontData.GetSubFaceIndex(), CurrentThreadString)
861         Записывает в bRefreshNeeded значение true
864       Операция — delete LoadFontFaceTask
865       Вызывает LoadFontFaceTasks.RemoveAt(LoadTaskIndex)
866       Операция — LoadTaskIndex--
867       Операция — ++NumCompletedFontFaceTasks
871   Если (bRefreshNeeded)
873     Вызывает AsyncTask(ENamedThreads::GameThread, [NumLoadFontFaceTasks, NumCompletedFontFaceTasks, CurrentThreadString]() { if (FSlateApplicationBase::IsInitialized()) { TRACE_CPUPROFILER_EVENT_SCOPE(FCompositFontCache_InvalidateAfterAsyncLoad); UE_LOGF(LogSlate, Display, "Invalidating all widgets from %d/%d async loading font faces completing loading on %ls thread.", NumCompletedFontFaceTasks, NumLoadFontFaceTasks, CurrentThreadString); FSlateApplicationBase::Get().InvalidateAllWidgets(false); GSlateLayoutGeneration++; } })
```

<a id="sym-1566349"></a>

## FCompositeFontCache::Update::__anon63bd74720902

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 873 · function

```
FCompositeFontCache::Update::__anon63bd74720902()
```

Лямбда AST · строки 873–881

```
873 Захват лямбды — [NumLoadFontFaceTasks, NumCompletedFontFaceTasks, CurrentThreadString]
874 Если (FSlateApplicationBase::IsInitialized())
876   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompositFontCache_InvalidateAfterAsyncLoad)
877   Вызывает UE_LOGF(LogSlate, Display, "Invalidating all widgets from %d/%d async loading font faces completing loading on %ls thread.", NumCompletedFontFaceTasks, NumLoadFontFaceTasks, CurrentThreadString)
878   Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
879   Операция — GSlateLayoutGeneration++
```

<a id="sym-1566350"></a>

## FCompositeFontCache::GetFontDataAssetResidentMemory

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 886 · function

```
SIZE_T FCompositeFontCache::GetFontDataAssetResidentMemory(const UObject * FontDataAsset) const
```

AST · строки 886–899

```
888 Объявляет — SIZE_T TotalAllocatedSize = 0;
889 Перебор — for (const TPair<FFontData, TSharedPtr<FFreeTypeFace>>& FaceAndMemoryData : FontFaceMap)
891   Объявляет — const FFontData& ExistingFontData = FaceAndMemoryData.Key;
892   Если (ExistingFontData.GetFontFaceAsset() == FontDataAsset)
894     Обновляет TotalAllocatedSize операцией += с FaceAndMemoryData.Value->GetAllocatedMemorySize()
898 Возвращает TotalAllocatedSize
```

<a id="sym-1566351"></a>

## FCompositeFontCache::GetCachedCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 901 · function

```
const FCachedCompositeFontData * FCompositeFontCache::GetCachedCompositeFont(const FCompositeFont * const InCompositeFont)
```

AST · строки 901–915

```
903 Если (!InCompositeFont)
905   Возвращает nullptr
908 Объявляет — TSharedPtr<FCachedCompositeFontData>* const FoundCompositeFontData = CompositeFontToCachedDataMap.Find(InCompositeFont);
909 Если (FoundCompositeFontData)
911   Возвращает FoundCompositeFontData->Get()
914 Возвращает CompositeFontToCachedDataMap.Add(InCompositeFont, MakeShared<FCachedCompositeFontData>(*InCompositeFont)).Get()
```

<a id="sym-1566352"></a>

## FCompositeFontCache::GetBestMatchFontForAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 917 · function

```
const FFontData * FCompositeFontCache::GetBestMatchFontForAttributes(const FCachedTypefaceData * const InCachedTypefaceData,const TSet<FName> & InFontAttributes)
```

AST · строки 917–944

```
919 Объявляет — const FFontData* BestMatchFont = nullptr;
920 Объявляет — int32 BestMatchCount = 0;
922 Объявляет — const FTypeface& Typeface = InCachedTypefaceData->GetTypeface();
923 Перебор — for (const FTypefaceEntry& TypefaceEntry : Typeface.Fonts)
925   Объявляет — const TSet<FName>& FontAttributes = GetFontAttributes(TypefaceEntry.Font);
927   Объявляет — int32 MatchCount = 0;
928   Перебор — for (const FName& InAttribute : InFontAttributes)
930     Если (FontAttributes.Contains(InAttribute))
932       Операция — ++MatchCount
936   Если (MatchCount > BestMatchCount || !BestMatchFont)
938     Записывает в BestMatchFont значение &TypefaceEntry.Font
939     Записывает в BestMatchCount значение MatchCount
943 Возвращает BestMatchFont
```

<a id="sym-1566353"></a>

## FCompositeFontCache::DoesFontDataSupportCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 946 · function

```
bool FCompositeFontCache::DoesFontDataSupportCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint)
```

AST · строки 946–963

```
948 Ветка препроцессора — #if WITH_FREETYPE
949   Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = GetFontFace(InFontData);
950   Если (FaceAndMemory.IsValid())
952     Если (!FaceAndMemory->IsFaceLoading())
954       Возвращает FT_Get_Char_Index(FaceAndMemory->GetFace(), InCodepoint) != 0
958     Возвращает true
962 Возвращает false
```

<a id="sym-1566354"></a>

## FCompositeFontCache::HandleCultureChanged

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.cpp, строка 965 · function

```
void FCompositeFontCache::HandleCultureChanged()
```

AST · строки 965–972

```
968 Перебор — for (const auto& CompositeFontToCachedDataPair : CompositeFontToCachedDataMap)
970   Вызывает CompositeFontToCachedDataPair.Value->RefreshFontRanges()
```

<a id="sym-1566355"></a>

## FCachedTypefaceData::FCachedTypefaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 20 · prototype

```
FCachedTypefaceData::FCachedTypefaceData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566314)

Комментарий исходника

```
Default constructor
```

<a id="sym-1566356"></a>

## FCachedTypefaceData::FCachedTypefaceData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 23 · prototype

```
FCachedTypefaceData::FCachedTypefaceData(const FTypeface & InTypeface,const float InScalingFactor=1.0f)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566315)

Комментарий исходника

```
Construct the cache from the given typeface
```

<a id="sym-1566357"></a>

## FCachedTypefaceData::GetTypeface

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 26 · function

```
const FTypeface & FCachedTypefaceData::GetTypeface() const
```

Границы Ctags · строки 26–30

```
28 Вызывает check(Typeface)
29 Возвращает *Typeface
```

<a id="sym-1566358"></a>

## FCachedTypefaceData::GetPrimaryFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 33 · prototype

```
const FFontData * FCachedTypefaceData::GetPrimaryFontData() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566316)

Комментарий исходника

```
Get the font data associated with the primary (first) entry in this typeface
```

<a id="sym-1566359"></a>

## FCachedTypefaceData::GetFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 36 · prototype

```
const FFontData * FCachedTypefaceData::GetFontData(const FName & InName) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566317)

Комментарий исходника

```
Find the font associated with the given name
```

<a id="sym-1566360"></a>

## FCachedTypefaceData::GetScalingFactor

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 39 · function

```
float FCachedTypefaceData::GetScalingFactor() const
```

AST · строки 39–42

```
41 Возвращает ScalingFactor
```

<a id="sym-1566361"></a>

## FCachedTypefaceData::GetCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 45 · prototype

```
void FCachedTypefaceData::GetCachedFontData(TArray<const FFontData * > & OutFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566318)

Комментарий исходника

```
Get all the font data cached by this entry
```

<a id="sym-1566362"></a>

## FCachedTypefaceData::FCachedFontData::FCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 52 · function

```
FCachedTypefaceData::FCachedFontData::FCachedFontData()
```

AST · строки 52–56

```
53 Инициализирует — : Name() , FontData(nullptr)
55 Пустое тело функции.
```

<a id="sym-1566363"></a>

## FCachedTypefaceData::FCachedFontData::FCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 59 · function

```
FCachedTypefaceData::FCachedFontData::FCachedFontData(const FName InName,const FFontData * InFontData)
```

AST · строки 59–63

```
60 Инициализирует — : Name(InName) , FontData(InFontData)
62 Пустое тело функции.
```

<a id="sym-1566364"></a>

## FCachedTypefaceData::FCachedFontData::BinarySearchKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 66 · function

```
FName FCachedTypefaceData::FCachedFontData::BinarySearchKey(const FCachedFontData & InCachedFontData)
```

AST · строки 66–69

```
68 Возвращает InCachedFontData.Name
```

<a id="sym-1566365"></a>

## FCachedTypefaceData::FCachedFontData::KeySortPredicate

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 72 · function

```
bool FCachedTypefaceData::FCachedFontData::KeySortPredicate(const FName & InOne,const FName & InTwo)
```

AST · строки 72–76

```
75 Возвращает InOne.CompareIndexes(InTwo) < 0
```

<a id="sym-1566366"></a>

## FCachedTypefaceData::FCachedFontData::SortPredicate

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 79 · function

```
bool FCachedTypefaceData::FCachedFontData::SortPredicate(const FCachedFontData & InOne,const FCachedFontData & InTwo)
```

Возвращает результат KeySortPredicate с аргументами InOne.Name, InTwo.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает KeySortPredicate(InOne.Name, InTwo.Name)
```

<a id="sym-1566367"></a>

## FCachedCompositeFontData::FCachedCompositeFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 109 · prototype

```
FCachedCompositeFontData::FCachedCompositeFontData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566321)

Комментарий исходника

```
Default constructor
```

<a id="sym-1566368"></a>

## FCachedCompositeFontData::FCachedCompositeFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 112 · prototype

```
FCachedCompositeFontData::FCachedCompositeFontData(const FCompositeFont & InCompositeFont)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566322)

Комментарий исходника

```
Construct the cache from the given composite font
```

<a id="sym-1566369"></a>

## FCachedCompositeFontData::GetCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 115 · function

```
const FCompositeFont & FCachedCompositeFontData::GetCompositeFont() const
```

Границы Ctags · строки 115–119

```
117 Вызывает check(CompositeFont)
118 Возвращает *CompositeFont
```

<a id="sym-1566370"></a>

## FCachedCompositeFontData::GetDefaultTypeface

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 122 · function

```
const FCachedTypefaceData * FCachedCompositeFontData::GetDefaultTypeface() const
```

AST · строки 122–125

```
124 Возвращает CachedTypefaces[CachedTypeface_DefaultIndex].Get()
```

<a id="sym-1566371"></a>

## FCachedCompositeFontData::GetFallbackTypeface

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 128 · function

```
const FCachedTypefaceData * FCachedCompositeFontData::GetFallbackTypeface() const
```

AST · строки 128–131

```
130 Возвращает CachedTypefaces[CachedTypeface_FallbackIndex].Get()
```

<a id="sym-1566372"></a>

## FCachedCompositeFontData::GetTypefaceForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 134 · prototype

```
const FCachedTypefaceData * FCachedCompositeFontData::GetTypefaceForCodepoint(const UTF32CHAR InCodepoint) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566323)

Комментарий исходника

```
Get the typeface that should be used for the given codepoint
```

<a id="sym-1566373"></a>

## FCachedCompositeFontData::GetCachedFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 137 · prototype

```
void FCachedCompositeFontData::GetCachedFontData(TArray<const FFontData * > & OutFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566326)

Комментарий исходника

```
Get all the font data cached by this entry
```

<a id="sym-1566374"></a>

## FCachedCompositeFontData::RefreshFontRanges

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 140 · prototype

```
void FCachedCompositeFontData::RefreshFontRanges()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566327)

Комментарий исходника

```
Refresh the font ranges used by sub-fonts (should be called when the culture is changed)
```

<a id="sym-1566375"></a>

## FCachedCompositeFontData::FCachedFontRange::FCachedFontRange

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 147 · function

```
FCachedCompositeFontData::FCachedFontRange::FCachedFontRange()
```

AST · строки 147–151

```
148 Инициализирует — : Range(FInt32Range::Empty()) , CachedTypeface()
150 Пустое тело функции.
```

<a id="sym-1566376"></a>

## FCachedCompositeFontData::FCachedFontRange::FCachedFontRange

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 154 · function

```
FCachedCompositeFontData::FCachedFontRange::FCachedFontRange(const FInt32Range & InRange,TSharedPtr<FCachedTypefaceData> InCachedTypeface)
```

AST · строки 154–158

```
155 Инициализирует — : Range(InRange) , CachedTypeface(MoveTemp(InCachedTypeface))
157 Пустое тело функции.
```

<a id="sym-1566377"></a>

## FCachedCompositeFontData::FCachedFontRange::BinarySearchKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 161 · function

```
int32 FCachedCompositeFontData::FCachedFontRange::BinarySearchKey(const FCachedFontRange & InCachedFontRange)
```

Возвращает результат InCachedFontRange.Range.GetLowerBoundValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает InCachedFontRange.Range.GetLowerBoundValue()
```

<a id="sym-1566378"></a>

## FCachedCompositeFontData::FCachedFontRange::SortPredicate

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 167 · function

```
bool FCachedCompositeFontData::FCachedFontRange::SortPredicate(const FCachedFontRange & InOne,const FCachedFontRange & InTwo)
```

AST · строки 167–171

```
169 Вызывает check(!InOne.Range.IsEmpty() && !InTwo.Range.IsEmpty())
170 Возвращает InOne.Range.GetLowerBoundValue() < InTwo.Range.GetLowerBoundValue()
```

<a id="sym-1566379"></a>

## FCachedCompositeFontData::NormalizeFontRanges

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 180 · prototype

```
TArray<FCachedCompositeFontData::FCachedFontRange> FCachedCompositeFontData::NormalizeFontRanges(const TArray<FCachedCompositeFontData::FCachedFontRange> & InFontRanges)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566330)

<a id="sym-1566380"></a>

## FCompositeFontCache::FCompositeFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 207 · prototype

```
FCompositeFontCache::FCompositeFontCache(const FFreeTypeLibrary * InFTLibrary)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566336)

Комментарий исходника

```
Constructor
```

<a id="sym-1566381"></a>

## FCompositeFontCache::~FCompositeFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 210 · prototype

```
FCompositeFontCache::~FCompositeFontCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566337)

Комментарий исходника

```
Destructor
```

<a id="sym-1566382"></a>

## FCompositeFontCache::GetDefaultFontData

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 213 · prototype

```
const FFontData & FCompositeFontCache::GetDefaultFontData(const FSlateFontInfo & InFontInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566338)

Комментарий исходника

```
Get the default font data to use for the given font info
```

<a id="sym-1566383"></a>

## FCompositeFontCache::GetFontDataForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 216 · prototype

```
const FFontData & FCompositeFontCache::GetFontDataForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint,float & OutScalingFactor)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566342)

Комментарий исходника

```
Get the font data to use for the given font info and codepoint
```

<a id="sym-1566384"></a>

## FCompositeFontCache::HasLoadedFontForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 219 · prototype

```
bool FCompositeFontCache::HasLoadedFontForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566339)

Комментарий исходника

```
Return true if the font data to use for the given font info and codepoint is already loaded
```

<a id="sym-1566385"></a>

## FCompositeFontCache::GetFontFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 222 · prototype

```
TSharedPtr<FFreeTypeFace> FCompositeFontCache::GetFontFace(const FFontData & InFontData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566344)

Комментарий исходника

```
Gets or loads a FreeType font face
```

<a id="sym-1566386"></a>

## FCompositeFontCache::GetFontAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 225 · prototype

```
const TSet<FName> & FCompositeFontCache::GetFontAttributes(const FFontData & InFontData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566345)

Комментарий исходника

```
Get the attributes associated with the given font data
```

<a id="sym-1566387"></a>

## FCompositeFontCache::FlushCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 228 · prototype

```
void FCompositeFontCache::FlushCompositeFont(const FCompositeFont & InCompositeFont)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566346)

Комментарий исходника

```
Flush a single composite font entry from this cache
```

<a id="sym-1566388"></a>

## FCompositeFontCache::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 231 · prototype

```
void FCompositeFontCache::FlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566347)

Комментарий исходника

```
Flush this cache
```

<a id="sym-1566389"></a>

## FCompositeFontCache::Update

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 234 · prototype

```
void FCompositeFontCache::Update()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566348)

Комментарий исходника

```
Give the composite font cache a chance to perform any tasks it has queued.
```

<a id="sym-1566390"></a>

## FCompositeFontCache::GetFontDataAssetResidentMemory

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 239 · prototype

```
SIZE_T FCompositeFontCache::GetFontDataAssetResidentMemory(const UObject * FontDataAsset) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566350)

Комментарий исходника

```
Gets the allocated font data for a font data asset
```

<a id="sym-1566391"></a>

## FCompositeFontCache::GetCachedCompositeFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 243 · prototype

```
const FCachedCompositeFontData * FCompositeFontCache::GetCachedCompositeFont(const FCompositeFont * const InCompositeFont)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566351)

Комментарий исходника

```
Get the cached composite font data for the given composite font
```

<a id="sym-1566392"></a>

## FCompositeFontCache::GetDefaultCachedTypeface

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 246 · function

```
const FCachedTypefaceData * FCompositeFontCache::GetDefaultCachedTypeface(const FCompositeFont * const InCompositeFont)
```

Границы Ctags · строки 246–250

```
248 Объявляет — const FCachedCompositeFontData* const CachedCompositeFont = GetCachedCompositeFont(InCompositeFont);
249 Возвращает (CachedCompositeFont) ? CachedCompositeFont->GetDefaultTypeface() : nullptr
```

<a id="sym-1566393"></a>

## FCompositeFontCache::GetFallbackCachedTypeface

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 253 · function

```
const FCachedTypefaceData * FCompositeFontCache::GetFallbackCachedTypeface(const FCompositeFont * const InCompositeFont)
```

Границы Ctags · строки 253–257

```
255 Объявляет — const FCachedCompositeFontData* const CachedCompositeFont = GetCachedCompositeFont(InCompositeFont);
256 Возвращает (CachedCompositeFont) ? CachedCompositeFont->GetFallbackTypeface() : nullptr
```

<a id="sym-1566394"></a>

## FCompositeFontCache::GetCachedTypefaceForCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 260 · function

```
const FCachedTypefaceData * FCompositeFontCache::GetCachedTypefaceForCodepoint(const FCompositeFont * const InCompositeFont,const UTF32CHAR InCodepoint)
```

Границы Ctags · строки 260–264

```
262 Объявляет — const FCachedCompositeFontData* const CachedCompositeFont = GetCachedCompositeFont(InCompositeFont);
263 Возвращает (CachedCompositeFont) ? CachedCompositeFont->GetTypefaceForCodepoint(InCodepoint) : nullptr
```

<a id="sym-1566395"></a>

## FCompositeFontCache::GetBestMatchFontForAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 267 · prototype

```
const FFontData * FCompositeFontCache::GetBestMatchFontForAttributes(const FCachedTypefaceData * const InCachedTypefaceData,const TSet<FName> & InFontAttributes)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566352)

Комментарий исходника

```
Try and find some font data that best matches the given attributes
```

<a id="sym-1566396"></a>

## FCompositeFontCache::DoesFontDataSupportCodepoint

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 270 · prototype

```
bool FCompositeFontCache::DoesFontDataSupportCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566353)

Комментарий исходника

```
Check to see whether the given font data supports rendering the given codepoint
```

<a id="sym-1566397"></a>

## FCompositeFontCache::HandleCultureChanged

Source/Runtime/SlateCore/Private/Fonts/FontCacheCompositeFont.h, строка 273 · prototype

```
void FCompositeFontCache::HandleCultureChanged()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566354)

Комментарий исходника

```
Called after the active culture has changed
```

<a id="sym-1566398"></a>

## FreeTypeMemory::Alloc

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 34 · function

```
void * FreeTypeMemory::Alloc(FT_Memory Memory,long Size)
```

AST · строки 34–45

```
36 Вызывает LLM_SCOPE_BYTAG(UI_Text)
37 Объявляет — void* Result = FMemory::Malloc(Size);
39 Ветка препроцессора — #if STATS
40   Объявляет — const SIZE_T ActualSize = FMemory::GetAllocSize( Result );
41   Вызывает INC_DWORD_STAT_BY(STAT_SlateFreetypeAllocatedMemory, ActualSize)
44 Возвращает Result
```

<a id="sym-1566399"></a>

## FreeTypeMemory::Realloc

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 47 · function

```
void * FreeTypeMemory::Realloc(FT_Memory Memory,long CurSize,long NewSize,void * Block)
```

AST · строки 47–57

```
49 Вызывает LLM_SCOPE_BYTAG(UI_Text)
51 Ветка препроцессора — #if STATS
52   Объявляет — long DeltaNewSize = NewSize - CurSize;
53   Вызывает INC_DWORD_STAT_BY(STAT_SlateFreetypeAllocatedMemory, DeltaNewSize)
56 Возвращает FMemory::Realloc(Block, NewSize)
```

<a id="sym-1566400"></a>

## FreeTypeMemory::Free

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 59 · function

```
void FreeTypeMemory::Free(FT_Memory Memory,void * Block)
```

AST · строки 59–66

```
61 Ветка препроцессора — #if STATS
62   Объявляет — const SIZE_T ActualSize = FMemory::GetAllocSize( Block );
63   Вызывает DEC_DWORD_STAT_BY(STAT_SlateFreetypeAllocatedMemory, ActualSize)
65 Возвращает FMemory::Free(Block)
```

<a id="sym-1566401"></a>

## FreeTypeUtils::IsFaceEligibleForSdf

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 78 · function

```
bool FreeTypeUtils::IsFaceEligibleForSdf(FT_Face InFace)
```

AST · строки 78–81

```
80 Возвращает InFace && !FT_IS_TRICKY(InFace) && FT_IS_SCALABLE(InFace) && (!FT_HAS_FIXED_SIZES(InFace) || InFace->num_glyphs > 0)
```

<a id="sym-1566402"></a>

## FreeTypeUtils::IsGlyphEligibleForSdf

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 84 · function

```
bool FreeTypeUtils::IsGlyphEligibleForSdf(FT_GlyphSlot InGlyph)
```

AST · строки 84–87

```
86 Возвращает InGlyph && InGlyph->format == FT_GLYPH_FORMAT_OUTLINE
```

<a id="sym-1566403"></a>

## FreeTypeUtils::Frac26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 89 · function

```
FT_F26Dot6 FreeTypeUtils::Frac26Dot6(const FT_F26Dot6 InValue)
```

AST · строки 89–92

```
91 Возвращает InValue & 63
```

<a id="sym-1566404"></a>

## FreeTypeUtils::Floor26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 94 · function

```
FT_F26Dot6 FreeTypeUtils::Floor26Dot6(const FT_F26Dot6 InValue)
```

AST · строки 94–97

```
96 Возвращает InValue & -64
```

<a id="sym-1566405"></a>

## FreeTypeUtils::Ceil26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 99 · function

```
FT_F26Dot6 FreeTypeUtils::Ceil26Dot6(const FT_F26Dot6 InValue)
```

Возвращает результат Floor26Dot6 с аргументами InValue + 63. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Floor26Dot6(InValue + 63)
```

<a id="sym-1566406"></a>

## FreeTypeUtils::Round26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 104 · function

```
FT_F26Dot6 FreeTypeUtils::Round26Dot6(const FT_F26Dot6 InValue)
```

Возвращает результат Floor26Dot6 с аргументами InValue + 32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Floor26Dot6(InValue + 32)
```

<a id="sym-1566407"></a>

## FreeTypeUtils::DetermineEmScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 109 · function

```
FT_Fixed FreeTypeUtils::DetermineEmScale(const uint16 InEmSize,const FT_F26Dot6 InPpem)
```

AST · строки 109–112

```
111 Возвращает static_cast<FT_Fixed>(::FT_DivFix(InPpem, static_cast<FT_Long>(FMath::Max(uint16{1}, InEmSize))))
```

<a id="sym-1566408"></a>

## FreeTypeUtils::DeterminePpemAndEmScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 114 · function

```
FT_Fixed FreeTypeUtils::DeterminePpemAndEmScale(const uint16 InEmSize,const uint32 InRenderSize)
```

AST · строки 114–117

```
116 Возвращает DetermineEmScale(InEmSize, ConvertPixelTo26Dot6<FT_F26Dot6>(InRenderSize))
```

<a id="sym-1566409"></a>

## FreeTypeUtils::ComputeFontPixelSize

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 119 · function

```
uint32 FreeTypeUtils::ComputeFontPixelSize(float InFontSize,float InFontScale)
```

AST · строки 119–135

```
122 Объявляет — const FT_F26Dot6 FixedFontSize = ConvertPixelTo26Dot6<FT_F26Dot6>(FMath::Max<float>(0.0f, InFontSize));
123 Объявляет — const FT_Long FixedFontScale = ConvertPixelTo16Dot16<FT_Long>(FMath::Max<float>(0.0f, InFontScale));
129 Объявляет — FT_F26Dot6 RequiredFixedFontPixelSize = ((FixedFontSize * (FT_Pos)FontConstants::RenderDPI) + 36) / 72;
132 Записывает в RequiredFixedFontPixelSize значение FT_MulFix(RequiredFixedFontPixelSize, FixedFontScale)
134 Возвращает Convert26Dot6ToRoundedPixel<uint32>(RequiredFixedFontPixelSize)
```

<a id="sym-1566410"></a>

## FreeTypeUtils::ApplySizeAndScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 137 · function

```
void FreeTypeUtils::ApplySizeAndScale(FT_Face InFace,const float InFontSize,const float InFontScale)
```

AST · строки 137–140

```
139 Вызывает ApplySizeAndScale(InFace, ComputeFontPixelSize(InFontSize, InFontScale))
```

<a id="sym-1566411"></a>

## FreeTypeUtils::ApplySizeAndScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 142 · function

```
void FreeTypeUtils::ApplySizeAndScale(FT_Face InFace,const uint32 RequiredFontPixelSize)
```

AST · строки 142–225

```
144 Если (FT_IS_SCALABLE(InFace))
147   Объявляет — FT_Error Error = FT_Set_Pixel_Sizes(InFace, RequiredFontPixelSize, RequiredFontPixelSize);
148   Вызывает check(Error == 0)
150 Иначе
150   Если (FT_HAS_FIXED_SIZES(InFace))
152     Объявляет — FT_F26Dot6 RequiredFixedFontPixelSize = ConvertPixelTo26Dot6<uint32>(RequiredFontPixelSize);
156     Объявляет — int32 BestStrikeIndex = INDEX_NONE;
158     Объявляет — FT_F26Dot6 RunningBestFixedStrikeHeight = 0;
159     Цикл — for (int32 PotentialStrikeIndex = 0; PotentialStrikeIndex < InFace->num_fixed_sizes; ++PotentialStrikeIndex)
161       Объявляет — const FT_F26Dot6 PotentialFixedStrikeHeight = InFace->available_sizes[PotentialStrikeIndex].y_ppem;
164       Если (PotentialFixedStrikeHeight == RequiredFixedFontPixelSize)
166         Записывает в BestStrikeIndex значение PotentialStrikeIndex
167         Выходит из ближайшего цикла или switch — break;
171       Если (BestStrikeIndex == INDEX_NONE)
173         Записывает в BestStrikeIndex значение PotentialStrikeIndex
174         Записывает в RunningBestFixedStrikeHeight значение PotentialFixedStrikeHeight
175         Переходит к следующей итерации — continue;
179       Если (RunningBestFixedStrikeHeight < RequiredFixedFontPixelSize)
182         Если (PotentialFixedStrikeHeight > RunningBestFixedStrikeHeight)
184           Записывает в BestStrikeIndex значение PotentialStrikeIndex
185           Записывает в RunningBestFixedStrikeHeight значение PotentialFixedStrikeHeight
187         Переходит к следующей итерации — continue;
191       Если (RunningBestFixedStrikeHeight > RequiredFixedFontPixelSize)
194         Если (PotentialFixedStrikeHeight < RunningBestFixedStrikeHeight && PotentialFixedStrikeHeight > RequiredFixedFontPixelSize)
196           Записывает в BestStrikeIndex значение PotentialStrikeIndex
197           Записывает в RunningBestFixedStrikeHeight значение PotentialFixedStrikeHeight
199         Переходит к следующей итерации — continue;
205     Вызывает check(BestStrikeIndex != INDEX_NONE)
206     Объявляет — FT_Error Error = FT_Select_Size(InFace, BestStrikeIndex);
207     Вызывает check(Error == 0)
210     Объявляет — FT_Long FixedStrikeScale = 0;
213     Объявляет — const FT_Long RequiredFixedFontPixelSize16Dot16 = RequiredFixedFontPixelSize << 10;
214     Объявляет — const FT_Long BestFixedStrikeHeight16Dot16 = InFace->available_sizes[BestStrikeIndex].y_ppem << 10;
215     Записывает в FixedStrikeScale значение FT_DivFix(RequiredFixedFontPixelSize16Dot16, BestFixedStrikeHeight16Dot16)
222     Записывает в InFace->size->metrics.x_scale значение FixedStrikeScale
223     Записывает в InFace->size->metrics.y_scale значение FixedStrikeScale
```

<a id="sym-1566412"></a>

## FreeTypeUtils::LoadGlyph

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 227 · function

```
FT_Error FreeTypeUtils::LoadGlyph(FT_Face InFace,const uint32 InGlyphIndex,const int32 InLoadFlags,const float InFontSize,const float InFontScale)
```

AST · строки 227–230

```
229 Возвращает LoadGlyph(InFace, InGlyphIndex, InLoadFlags, ComputeFontPixelSize(InFontSize, InFontScale))
```

<a id="sym-1566413"></a>

## FreeTypeUtils::LoadGlyph

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 232 · function

```
FT_Error FreeTypeUtils::LoadGlyph(FT_Face InFace,const uint32 InGlyphIndex,const int32 InLoadFlags,const uint32 RequiredFontPixelSize)
```

AST · строки 232–240

```
234 Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
235   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FreetypeLoadGlyph)
237 Вызывает check(!(InLoadFlags & FT_LOAD_NO_SCALE))
238 Вызывает ApplySizeAndScale(InFace, RequiredFontPixelSize)
239 Возвращает FT_Load_Glyph(InFace, InGlyphIndex, InLoadFlags)
```

<a id="sym-1566414"></a>

## FreeTypeUtils::GetHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 242 · function

```
FT_Pos FreeTypeUtils::GetHeight(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 242–255

```
244 Если (FT_IS_SCALABLE(InFace))
247   Возвращает (InLayoutMethod == EFontLayoutMethod::Metrics) ? (FT_Pos)InFace->height : (InFace->bbox.yMax - InFace->bbox.yMin)
249 Иначе
249   Если (FT_HAS_FIXED_SIZES(InFace))
252     Возвращает InFace->size->metrics.height
254 Возвращает 0
```

<a id="sym-1566415"></a>

## FreeTypeUtils::GetScaledHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 257 · function

```
FT_Pos FreeTypeUtils::GetScaledHeight(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 257–270

```
259 Если (FT_IS_SCALABLE(InFace))
262   Возвращает FT_MulFix((InLayoutMethod == EFontLayoutMethod::Metrics) ? InFace->height : (InFace->bbox.yMax - InFace->bbox.yMin), InFace->size->metrics.y_scale)
264 Иначе
264   Если (FT_HAS_FIXED_SIZES(InFace))
267     Возвращает FT_MulFix(InFace->size->metrics.height, InFace->size->metrics.y_scale)
269 Возвращает 0
```

<a id="sym-1566416"></a>

## FreeTypeUtils::GetAscender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 272 · function

```
FT_Pos FreeTypeUtils::GetAscender(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 272–285

```
274 Если (FT_IS_SCALABLE(InFace))
277   Возвращает FT_MulFix((InLayoutMethod == EFontLayoutMethod::Metrics) ? InFace->ascender : InFace->bbox.yMax, InFace->size->metrics.y_scale)
279 Иначе
279   Если (FT_HAS_FIXED_SIZES(InFace))
282     Возвращает FT_MulFix(InFace->size->metrics.ascender, InFace->size->metrics.y_scale)
284 Возвращает 0
```

<a id="sym-1566417"></a>

## FreeTypeUtils::GetDescender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 287 · function

```
FT_Pos FreeTypeUtils::GetDescender(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 287–300

```
289 Если (FT_IS_SCALABLE(InFace))
292   Возвращает FT_MulFix((InLayoutMethod == EFontLayoutMethod::Metrics) ? InFace->descender : InFace->bbox.yMin, InFace->size->metrics.y_scale)
294 Иначе
294   Если (FT_HAS_FIXED_SIZES(InFace))
297     Возвращает FT_MulFix(InFace->size->metrics.descender, InFace->size->metrics.y_scale)
299 Возвращает 0
```

<a id="sym-1566418"></a>

## FreeTypeUtils::GetBitmapAtlasScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 302 · function

```
float FreeTypeUtils::GetBitmapAtlasScale(FT_Face InFace)
```

AST · строки 302–315

```
304 Если (!FT_IS_SCALABLE(InFace) && FT_HAS_FIXED_SIZES(InFace))
308   Если (InFace->size->metrics.x_scale < ConvertPixelTo16Dot16<FT_Fixed>(1))
311     Возвращает InFace->size->metrics.x_scale / 65536.0f
314 Возвращает 1.0f
```

<a id="sym-1566419"></a>

## FreeTypeUtils::GetBitmapRenderScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 317 · function

```
float FreeTypeUtils::GetBitmapRenderScale(FT_Face InFace)
```

AST · строки 317–330

```
319 Если (!FT_IS_SCALABLE(InFace) && FT_HAS_FIXED_SIZES(InFace))
323   Если (InFace->size->metrics.x_scale > ConvertPixelTo16Dot16<FT_Fixed>(1))
326     Возвращает InFace->size->metrics.x_scale / 65536.0f
329 Возвращает 1.0f
```

<a id="sym-1566420"></a>

## FFreeTypeLibrary::FFreeTypeLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 337 · function

```
FFreeTypeLibrary::FFreeTypeLibrary()
```

AST · строки 337–376

```
339 Ветка препроцессора — #if WITH_FREETYPE
340   Записывает в CustomMemory значение static_cast<FT_Memory>(FMemory::Malloc(sizeof(*CustomMemory)))
343   Записывает в CustomMemory->alloc значение &FreeTypeMemory::Alloc
344   Записывает в CustomMemory->realloc значение &FreeTypeMemory::Realloc
345   Записывает в CustomMemory->free значение &FreeTypeMemory::Free
346   Записывает в CustomMemory->user значение nullptr
348   Объявляет — FT_Error Error = FT_New_Library(CustomMemory, &FTLibrary);
350   Если (Error)
352     Вызывает checkf(0, TEXT("Could not init FreeType. Error code: %d"), Error)
355   Вызывает FT_Add_Default_Modules(FTLibrary)
359   Объявляет — FT_UInt FTInterpreterVersion = GSlateEnableLegacyFontHinting ? TT_INTERPRETER_VERSION_35 : TT_INTERPRETER_VERSION_40;
360   Вызывает FT_Property_Set(FTLibrary, "truetype", "interpreter-version", &FTInterpreterVersion)
363   Объявляет — static bool bLoggedVersion = false;
366   Если (!bLoggedVersion)
368     Записывает в bLoggedVersion значение true
369     Объявляет — FT_Int Major, Minor, Patch;
371     Вызывает FT_Library_Version(FTLibrary, &Major, &Minor, &Patch)
372     Вызывает UE_LOGF(LogSlate, Log, "Using FreeType %d.%d.%d", Major, Minor, Patch)
```

<a id="sym-1566421"></a>

## FFreeTypeLibrary::~FFreeTypeLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 378 · function

```
FFreeTypeLibrary::~FFreeTypeLibrary()
```

AST · строки 378–384

```
380 Ветка препроцессора — #if WITH_FREETYPE
381   Вызывает FT_Done_Library(FTLibrary)
382   Вызывает FMemory::Free(CustomMemory)
```

<a id="sym-1566422"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 386 · function

```
FFreeTypeFace::FFreeTypeFace(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory,const int32 InFaceIndex,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 386–397

```
388 Инициализирует — : FTFace(nullptr) , bPendingAsyncLoad(true) #if WITH_ATLAS_DEBUGGING , OwnerThread(GetCurrentSlateTextureAtlasThreadId())
395 Записывает в LayoutMethod значение InLayoutMethod
396 Вызывает CompleteAsyncLoad(InFTLibrary, InMemory, InFaceIndex)
```

<a id="sym-1566423"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 399 · function

```
FFreeTypeFace::FFreeTypeFace(const EFontLayoutMethod InLayoutMethod)
```

Выполняет присваивание LayoutMethod из InLayoutMethod. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 399–409

```
408 Записывает в LayoutMethod значение InLayoutMethod
```

<a id="sym-1566424"></a>

## FFreeTypeFace::GetAllocatedMemorySize

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 411 · function

```
SIZE_T FFreeTypeFace::GetAllocatedMemorySize() const
```

AST · строки 411–420

```
413 Ветка препроцессора — #if WITH_FREETYPE
414   Если (Memory.IsValid())
416     Возвращает Memory->GetAllocatedSize()
419 Возвращает 0
```

<a id="sym-1566425"></a>

## FFreeTypeFace::GetPreprocessedFontGeometry

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 422 · function

```
const UE::Slate::FPreprocessedFontGeometry * FFreeTypeFace::GetPreprocessedFontGeometry() const
```

AST · строки 422–435

```
424 Ветка препроцессора — #if WITH_FREETYPE
425   Если (Memory.IsValid())
427     Объявляет — const int32 FaceIndex = FTFace->face_index&0x7fff;
428     Если (Memory->GetPreprocessedFontGeometries().IsValidIndex(FaceIndex))
430       Возвращает &Memory->GetPreprocessedFontGeometries()[FaceIndex]
434 Возвращает nullptr
```

<a id="sym-1566426"></a>

## FFreeTypeFace::FailAsyncLoad

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 437 · function

```
void FFreeTypeFace::FailAsyncLoad()
```

AST · строки 437–443

```
439 Ветка препроцессора — #if WITH_FREETYPE
440   Вызывает ensure(bPendingAsyncLoad)
441   Записывает в bPendingAsyncLoad значение false
```

<a id="sym-1566427"></a>

## FFreeTypeFace::CompleteAsyncLoad

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 445 · function

```
void FFreeTypeFace::CompleteAsyncLoad(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory,const int32 InFaceIndex)
```

AST · строки 445–475

```
447 Ветка препроцессора — #if WITH_FREETYPE
448   Вызывает ensure(bPendingAsyncLoad)
449   Записывает в bPendingAsyncLoad значение false
451   Записывает в FTFace значение nullptr
452   Записывает в Memory значение MoveTemp(InMemory)
454   Объявляет — FT_Error Error = FT_New_Memory_Face(InFTLibrary->GetLibrary(), Memory->GetData().GetData(), static_cast<FT_Long>(Memory->GetData().Num()), InFaceIndex, &FTFace);
456   Если (Error)
462     Вызывает ensureAlwaysMsgf(FTFace == nullptr, TEXT("FT_New_Memory_Face failed but also returned a non-null FT_Face. This is unexpected and may leak memory!"))
463     Записывает в FTFace значение nullptr
466   Вызывает ensureAlwaysMsgf(FTFace == nullptr || (FTFace->face_index&0x7fff) == InFaceIndex, TEXT("FTFace->face_index value differs from requested face index! Avoid using the face_index value"))
468   Вызывает ParseAttributes()
470   Если (Memory->HasData())
472     Вызывает INC_DWORD_STAT_BY(STAT_SlateResidentFontCount, 1)
```

<a id="sym-1566428"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 477 · function

```
FFreeTypeFace::FFreeTypeFace(const FFreeTypeLibrary * InFTLibrary,const FString & InFilename,const int32 InFaceIndex,const EFontLayoutMethod InLayoutMethod)
```

AST · строки 477–516

```
479 Инициализирует — : FTFace(nullptr) , FTStreamHandler(InFilename) #if WITH_ATLAS_DEBUGGING , OwnerThread(GetCurrentSlateTextureAtlasThreadId())
486 Записывает в LayoutMethod значение InLayoutMethod
488 Ветка препроцессора — #if WITH_FREETYPE
489   Вызывает ensure(FTStreamHandler.FontSizeBytes >= 0 && FTStreamHandler.FontSizeBytes <= std::numeric_limits<uint32>::max())
490   Вызывает FMemory::Memzero(FTStream)
491   Записывает в FTStream.size значение (uint32)FTStreamHandler.FontSizeBytes
492   Записывает в FTStream.descriptor.pointer значение &FTStreamHandler
493   Записывает в FTStream.close значение &FFTStreamHandler::CloseFile
494   Записывает в FTStream.read значение &FFTStreamHandler::ReadData
496   Вызывает FMemory::Memzero(FTFaceOpenArgs)
497   Записывает в FTFaceOpenArgs.flags значение FT_OPEN_STREAM
498   Записывает в FTFaceOpenArgs.stream значение &FTStream
500   Объявляет — FT_Error Error = FT_Open_Face(InFTLibrary->GetLibrary(), &FTFaceOpenArgs, InFaceIndex, &FTFace);
502   Если (Error)
505     Вызывает ensureAlwaysMsgf(0, TEXT("FT_Open_Face failed with error code 0x%02X, filename '%s'"), Error, *InFilename)
508     Вызывает ensureAlwaysMsgf(FTFace == nullptr, TEXT("FT_Open_Face failed but also returned a non-null FT_Face. This is unexpected and may leak memory!"))
509     Записывает в FTFace значение nullptr
512   Вызывает ParseAttributes()
514   Вызывает INC_DWORD_STAT_BY(STAT_SlateStreamingFontCount, 1)
```

<a id="sym-1566429"></a>

## FFreeTypeFace::~FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 518 · function

```
FFreeTypeFace::~FFreeTypeFace()
```

AST · строки 518–537

```
520 Ветка препроцессора — #if WITH_FREETYPE
521   Если (FTFace)
523     Если (Memory.IsValid() && Memory->HasData())
525       Вызывает DEC_DWORD_STAT_BY(STAT_SlateResidentFontCount, 1)
527     Иначе
529       Вызывает DEC_DWORD_STAT_BY(STAT_SlateStreamingFontCount, 1)
532     Вызывает FT_Done_Face(FTFace)
534     Записывает в FTStreamHandler значение FFTStreamHandler()
```

<a id="sym-1566430"></a>

## FFreeTypeFace::GetAvailableSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 539 · function

```
TArray<FString> FFreeTypeFace::GetAvailableSubFaces(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory)
```

AST · строки 539–567

```
541 Объявляет — TArray<FString> Result;
543 Ветка препроцессора — #if WITH_FREETYPE
544   Объявляет — FT_Face FTFace = nullptr;
545   Вызывает FT_New_Memory_Face(InFTLibrary->GetLibrary(), InMemory->GetData().GetData(), static_cast<FT_Long>(InMemory->GetData().Num()), -1, &FTFace)
546   Если (FTFace)
548     Объявляет — const int32 NumFaces = FTFace->num_faces;
549     Вызывает FT_Done_Face(FTFace)
550     Записывает в FTFace значение nullptr
552     Вызывает Result.Reserve(NumFaces)
553     Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
555       Вызывает FT_New_Memory_Face(InFTLibrary->GetLibrary(), InMemory->GetData().GetData(), static_cast<FT_Long>(InMemory->GetData().Num()), FaceIndex, &FTFace)
556       Если (FTFace)
558         Вызывает Result.Add(FString::Printf(TEXT("%s (%s)"), UTF8_TO_TCHAR(FTFace->family_name), UTF8_TO_TCHAR(FTFace->style_name)))
559         Вызывает FT_Done_Face(FTFace)
560         Записывает в FTFace значение nullptr
566 Возвращает Result
```

<a id="sym-1566431"></a>

## FFreeTypeFace::GetAvailableSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 569 · function

```
TArray<FString> FFreeTypeFace::GetAvailableSubFaces(const FFreeTypeLibrary * InFTLibrary,const FString & InFilename)
```

AST · строки 569–612

```
571 Объявляет — TArray<FString> Result;
573 Ветка препроцессора — #if WITH_FREETYPE
574   Объявляет — FFTStreamHandler FTStreamHandler(InFilename);
576   Вызывает ensure(FTStreamHandler.FontSizeBytes >= 0 && FTStreamHandler.FontSizeBytes <= std::numeric_limits<uint32>::max())
577   Объявляет — FT_StreamRec FTStream;
578   Вызывает FMemory::Memzero(FTStream)
579   Записывает в FTStream.size значение (uint32)FTStreamHandler.FontSizeBytes
580   Записывает в FTStream.descriptor.pointer значение &FTStreamHandler
581   Записывает в FTStream.close значение &FFTStreamHandler::CloseFile
582   Записывает в FTStream.read значение &FFTStreamHandler::ReadData
584   Объявляет — FT_Open_Args FTFaceOpenArgs;
585   Вызывает FMemory::Memzero(FTFaceOpenArgs)
586   Записывает в FTFaceOpenArgs.flags значение FT_OPEN_STREAM
587   Записывает в FTFaceOpenArgs.stream значение &FTStream
589   Объявляет — FT_Face FTFace = nullptr;
590   Вызывает FT_Open_Face(InFTLibrary->GetLibrary(), &FTFaceOpenArgs, -1, &FTFace)
591   Если (FTFace)
593     Объявляет — const int32 NumFaces = FTFace->num_faces;
594     Вызывает FT_Done_Face(FTFace)
595     Записывает в FTFace значение nullptr
597     Вызывает Result.Reserve(NumFaces)
598     Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
600       Вызывает FT_Open_Face(InFTLibrary->GetLibrary(), &FTFaceOpenArgs, FaceIndex, &FTFace)
601       Если (FTFace)
603         Вызывает Result.Add(FString::Printf(TEXT("%s (%s)"), UTF8_TO_TCHAR(FTFace->family_name), UTF8_TO_TCHAR(FTFace->style_name)))
604         Вызывает FT_Done_Face(FTFace)
605         Записывает в FTFace значение nullptr
611 Возвращает Result
```

<a id="sym-1566432"></a>

## FFreeTypeFace::ParseAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 615 · function

```
void FFreeTypeFace::ParseAttributes()
```

AST · строки 615–628

```
617 Если (FTFace)
620   Объявляет — TArray<FString> Styles;
621   Вызывает FString(UTF8_TO_TCHAR(FTFace->style_name)).ParseIntoArray(Styles, TEXT(" "), true)
623   Перебор — for (const FString& Style : Styles)
625     Вызывает Attributes.Add(*Style)
```

<a id="sym-1566433"></a>

## FFreeTypeFace::FFTStreamHandler::FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 630 · function

```
FFreeTypeFace::FFTStreamHandler::FFTStreamHandler()
```

Границы Ctags · строки 630–634

```
633 Пустое тело функции.
```

<a id="sym-1566434"></a>

## FFreeTypeFace::FFTStreamHandler::FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 636 · function

```
FFreeTypeFace::FFTStreamHandler::FFTStreamHandler(const FString & InFilename)
```

Границы Ctags · строки 636–640

```
639 Пустое тело функции.
```

<a id="sym-1566435"></a>

## FFreeTypeFace::FFTStreamHandler::~FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 642 · function

```
FFreeTypeFace::FFTStreamHandler::~FFTStreamHandler()
```

Передаёт управление check с аргументами !FileHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 642–645

```
644 Вызывает check(!FileHandle)
```

<a id="sym-1566436"></a>

## FFreeTypeFace::FFTStreamHandler::CloseFile

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 647 · function

```
void FFreeTypeFace::FFTStreamHandler::CloseFile(FT_Stream InStream)
```

Границы Ctags · строки 647–656

```
649 Объявляет — FFTStreamHandler* MyStream = (FFTStreamHandler*)InStream->descriptor.pointer;
651 Если (MyStream->FileHandle)
653   Операция — delete MyStream->FileHandle
654   Записывает в MyStream->FileHandle значение nullptr
```

<a id="sym-1566437"></a>

## FFreeTypeFace::FFTStreamHandler::ReadData

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 658 · function

```
unsigned long FFreeTypeFace::FFTStreamHandler::ReadData(FT_Stream InStream,unsigned long InOffset,unsigned char * InBuffer,unsigned long InCount)
```

Границы Ctags · строки 658–686

```
660 Объявляет — FFTStreamHandler* MyStream = (FFTStreamHandler*)InStream->descriptor.pointer;
662 Если (MyStream->FileHandle)
664   Если (!MyStream->FileHandle->Seek(InOffset))
666     Возвращает 0
670 Если (InCount > 0)
672   Если (MyStream->FileHandle)
674     Если (!MyStream->FileHandle->Read(InBuffer, InCount))
676       Возвращает 0
679   Иначе
681     Возвращает 0
685 Возвращает InCount
```

<a id="sym-1566438"></a>

## FFreeTypeSizeLock::FFreeTypeSizeLock

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 703 · function

```
FFreeTypeSizeLock::FFreeTypeSizeLock(FT_Size InSize)
```

AST · строки 703–708

```
705 Вызывает check(InSize && InSize->face && InSize->face->size)
706 Записывает в PreviousSize значение InSize->face->size
707 Вызывает ::FT_Activate_Size(InSize)
```

<a id="sym-1566439"></a>

## FFreeTypeSizeLock::~FFreeTypeSizeLock

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 710 · function

```
FFreeTypeSizeLock::~FFreeTypeSizeLock()
```

AST с фрагментами · строки 710–714

```
712 Фрагмент с неоднозначным синтаксисом — check(PreviousSize) ::FT_Activate_Size(PreviousSize)
713 Операция — ;
```

<a id="sym-1566440"></a>

## FFreeTypeGlyphCache::FFreeTypeGlyphCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 720 · function

```
FFreeTypeGlyphCache::FFreeTypeGlyphCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

AST · строки 720–726

```
721 Инициализирует — : Face(InFace) , LoadFlags(InLoadFlags) , FontRenderSize(InFontRenderSize) , GlyphDataMap()
725 Пустое тело функции.
```

<a id="sym-1566441"></a>

## FFreeTypeGlyphCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 728 · function

```
bool FFreeTypeGlyphCache::FindOrCache(const uint32 InGlyphIndex,FCachedGlyphData & OutCachedGlyphData)
```

AST · строки 728–764

```
732 Объявляет — const FCachedGlyphData* FoundCachedGlyphData = GlyphDataMap.Find(InGlyphIndex);
733 Если (FoundCachedGlyphData)
735   Записывает в OutCachedGlyphData значение *FoundCachedGlyphData
736   Возвращает true
741 Объявляет — FT_Error Error = FreeTypeUtils::LoadGlyph(Face, InGlyphIndex, LoadFlags, FontRenderSize);
742 Если (Error == 0)
744   Записывает в OutCachedGlyphData значение FCachedGlyphData()
745   Записывает в OutCachedGlyphData.Height значение Face->height
746   Записывает в OutCachedGlyphData.GlyphMetrics значение Face->glyph->metrics
747   Записывает в OutCachedGlyphData.SizeMetrics значение Face->size->metrics
749   Если (Face->glyph->outline.n_points > 0)
751     Объявляет — const int32 NumPoints = static_cast<int32>(Face->glyph->outline.n_points);
752     Вызывает OutCachedGlyphData.OutlinePoints.Reserve(NumPoints)
753     Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
755       Вызывает OutCachedGlyphData.OutlinePoints.Add(Face->glyph->outline.points[PointIndex])
759   Вызывает GlyphDataMap.Emplace(InGlyphIndex, OutCachedGlyphData)
760   Возвращает true
763 Возвращает false
```

<a id="sym-1566442"></a>

## FFreeTypeAdvanceCache::FFreeTypeAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 766 · function

```
FFreeTypeAdvanceCache::FFreeTypeAdvanceCache()
```

AST · строки 766–773

```
767 Инициализирует — : Face(0) , LoadFlags(0) , FontRenderSize(0) , AdvanceMap()
771 Пустое тело функции.
```

<a id="sym-1566443"></a>

## FFreeTypeAdvanceCache::FFreeTypeAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 775 · function

```
FFreeTypeAdvanceCache::FFreeTypeAdvanceCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

AST · строки 775–784

```
776 Инициализирует — : Face(InFace) , LoadFlags(InLoadFlags) , FontRenderSize((0 != (InLoadFlags & FT_LOAD_NO_SCALE)) ? static_cast<uint32>(FreeTypeUtils::DeterminePpemAndEmScale(InFace->units_per_EM, InFontRenderSize)) : InFontRenderSize) // compute once the EmScale and keep in FontSize when caching unscaled advances , AdvanceMap()
783 Вызывает check(((LoadFlags & FT_LOAD_NO_SCALE) == 0) || FreeTypeUtils::IsFaceEligibleForSdf(Face))
```

<a id="sym-1566444"></a>

## FFreeTypeAdvanceCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 786 · function

```
bool FFreeTypeAdvanceCache::FindOrCache(const uint32 InGlyphIndex,FT_Fixed & OutCachedAdvance)
```

AST · строки 786–832

```
788 Если (!Face)
790   Возвращает false
794 Объявляет — const FT_Fixed* FoundCachedAdvance = AdvanceMap.Find(InGlyphIndex);
795 Если (FoundCachedAdvance)
797   Записывает в OutCachedAdvance значение *FoundCachedAdvance
798   Возвращает true
801 Если (((LoadFlags & FT_LOAD_NO_SCALE) != 0))
803   Объявляет — const FT_Error Error = FT_Get_Advance(Face, InGlyphIndex, LoadFlags, &OutCachedAdvance);
804   Если (Error == 0)
806     Объявляет — FT_Long EmScale = static_cast<FT_Long>(FontRenderSize);
807     Записывает в OutCachedAdvance значение (FT_Fixed)FT_MulDiv((FT_Long)OutCachedAdvance, EmScale, FT_Long{ 64L })
808     Вызывает AdvanceMap.Add(InGlyphIndex, OutCachedAdvance)
809     Возвращает true
812 Иначе
814   Вызывает FreeTypeUtils::ApplySizeAndScale(Face, FontRenderSize)
817   Объявляет — const FT_Error Error = FT_Get_Advance(Face, InGlyphIndex, LoadFlags, &OutCachedAdvance);
818   Если (Error == 0)
820     Если (!FT_IS_SCALABLE(Face) && FT_HAS_FIXED_SIZES(Face))
823       Записывает в OutCachedAdvance значение FT_MulFix(OutCachedAdvance, ((LoadFlags & FT_LOAD_VERTICAL_LAYOUT) ? Face->size->metrics.y_scale : Face->size->metrics.x_scale))
826     Вызывает AdvanceMap.Add(InGlyphIndex, OutCachedAdvance)
827     Возвращает true
831 Возвращает false
```

<a id="sym-1566445"></a>

## FFreeTypeKerningCache::FFreeTypeKerningCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 835 · function

```
FFreeTypeKerningCache::FFreeTypeKerningCache(FT_Face InFace,const int32 InKerningFlags,const uint32 InFontRenderSize)
```

AST · строки 835–846

```
836 Инициализирует — : Face(InFace) , KerningFlags(InKerningFlags) , FontRenderSize(InKerningFlags == FT_KERNING_UNSCALED ? static_cast<uint32>(FreeTypeUtils::DeterminePpemAndEmScale(InFace->units_per_EM, InFontRenderSize)) : InFontRenderSize) // compute once the EmScale and keep in FontSize when caching unscaled advances , KerningMap()
843 Вызывает check(Face)
844 Вызывает check(FT_HAS_KERNING(InFace))
845 Вызывает check(KerningFlags != FT_KERNING_UNSCALED || FreeTypeUtils::IsFaceEligibleForSdf(Face))
```

<a id="sym-1566446"></a>

## FFreeTypeKerningCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 847 · function

```
bool FFreeTypeKerningCache::FindOrCache(const uint32 InFirstGlyphIndex,const uint32 InSecondGlyphIndex,FT_Vector & OutKerning)
```

AST · строки 847–894

```
849 Объявляет — const FKerningPair KerningPair(InFirstGlyphIndex, InSecondGlyphIndex);
853 Объявляет — const FT_Vector* FoundCachedKerning = KerningMap.Find(KerningPair);
854 Если (FoundCachedKerning)
856   Записывает в OutKerning значение *FoundCachedKerning
857   Возвращает true
861 Если (KerningFlags == FT_KERNING_UNSCALED)
863   Объявляет — const FT_Error Error = FT_Get_Kerning(Face, InFirstGlyphIndex, InSecondGlyphIndex, KerningFlags, &OutKerning);
864   Если (Error == 0)
866     Объявляет — FT_Long EmScale = static_cast<FT_Long>(FontRenderSize);
867     Записывает в OutKerning.x значение (FT_Pos)FT_MulFix(OutKerning.x, EmScale)
868     Записывает в OutKerning.y значение (FT_Pos)FT_MulFix(OutKerning.y, EmScale)
869     Вызывает KerningMap.Add(KerningPair, OutKerning)
870     Возвращает true
873 Иначе
875   Вызывает FreeTypeUtils::ApplySizeAndScale(Face, FontRenderSize)
878   Объявляет — const FT_Error Error = FT_Get_Kerning(Face, InFirstGlyphIndex, InSecondGlyphIndex, KerningFlags, &OutKerning);
879   Если (Error == 0)
881     Если (!FT_IS_SCALABLE(Face) && FT_HAS_FIXED_SIZES(Face))
884       Записывает в OutKerning.x значение FT_MulFix(OutKerning.x, Face->size->metrics.x_scale)
885       Записывает в OutKerning.y значение FT_MulFix(OutKerning.y, Face->size->metrics.y_scale)
888     Вызывает KerningMap.Add(KerningPair, OutKerning)
889     Возвращает true
893 Возвращает false
```

<a id="sym-1566447"></a>

## FFreeTypeCacheDirectory::GetGlyphCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 896 · function

```
TSharedRef<FFreeTypeGlyphCache> FFreeTypeCacheDirectory::GetGlyphCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

AST · строки 896–905

```
898 Объявляет — const FFontKey Key(InFace, InLoadFlags, InFontRenderSize);
899 Объявляет — TSharedPtr<FFreeTypeGlyphCache>& Entry = GlyphCacheMap.FindOrAdd(Key);
900 Если (!Entry)
902   Записывает в Entry значение MakeShared<FFreeTypeGlyphCache>(InFace, InLoadFlags, InFontRenderSize)
904 Возвращает Entry.ToSharedRef()
```

<a id="sym-1566448"></a>

## FFreeTypeCacheDirectory::GetAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 907 · function

```
TSharedRef<FFreeTypeAdvanceCache> FFreeTypeCacheDirectory::GetAdvanceCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

AST · строки 907–921

```
909 Если (!InFace || ((InLoadFlags & FT_LOAD_NO_SCALE) != 0 && !FreeTypeUtils::IsFaceEligibleForSdf(InFace)))
911   Вызывает checkNoEntry()
912   Возвращает InvalidAdvanceCache.ToSharedRef()
914 Объявляет — const FFontKey Key(InFace, InLoadFlags, InFontRenderSize);
915 Объявляет — TSharedPtr<FFreeTypeAdvanceCache>& Entry = AdvanceCacheMap.FindOrAdd(Key);
916 Если (!Entry)
918   Записывает в Entry значение MakeShared<FFreeTypeAdvanceCache>(InFace, InLoadFlags, InFontRenderSize)
920 Возвращает Entry.ToSharedRef()
```

<a id="sym-1566449"></a>

## FFreeTypeCacheDirectory::GetKerningCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 923 · function

```
TSharedPtr<FFreeTypeKerningCache> FFreeTypeCacheDirectory::GetKerningCache(FT_Face InFace,const int32 InKerningFlags,const uint32 InFontRenderSize)
```

AST · строки 923–943

```
927 Если (InFace && FT_HAS_KERNING(InFace))
929   Если ((InKerningFlags != FT_KERNING_UNSCALED || FreeTypeUtils::IsFaceEligibleForSdf(InFace)))
931     Объявляет — const FFontKey Key(InFace, InKerningFlags, InFontRenderSize);
932     Объявляет — TSharedPtr<FFreeTypeKerningCache>& Entry = KerningCacheMap.FindOrAdd(Key);
933     Если (!Entry)
935       Записывает в Entry значение MakeShared<FFreeTypeKerningCache>(InFace, InKerningFlags, InFontRenderSize)
937     Возвращает Entry
939   Вызывает checkNoEntry()
942 Возвращает nullptr
```

<a id="sym-1566450"></a>

## FFreeTypeCacheDirectory::FFreeTypeCacheDirectory

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 948 · function

```
FFreeTypeCacheDirectory::FFreeTypeCacheDirectory()
```

Границы Ctags · строки 948–954

```
952 Пустое тело функции.
```

<a id="sym-1566451"></a>

## FFreeTypeCacheDirectory::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.cpp, строка 956 · function

```
void FFreeTypeCacheDirectory::FlushCache()
```

AST · строки 956–963

```
958 Ветка препроцессора — #if WITH_FREETYPE
959   Вызывает GlyphCacheMap.Empty()
960   Вызывает AdvanceCacheMap.Empty()
961   Вызывает KerningCacheMap.Empty()
```

<a id="sym-1566452"></a>

## FreeTypeUtils::IsFaceEligibleForSdf

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 50 · prototype

```
bool FreeTypeUtils::IsFaceEligibleForSdf(FT_Face InFace)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566401)

Комментарий исходника

```
Get the eligibility of this face to generate SDF fonts
```

<a id="sym-1566453"></a>

## FreeTypeUtils::IsGlyphEligibleForSdf

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 55 · prototype

```
bool FreeTypeUtils::IsGlyphEligibleForSdf(FT_GlyphSlot InGlyph)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566402)

Комментарий исходника

```
Get the eligibility of this glyph to generate SDF fonts
```

<a id="sym-1566454"></a>

## FreeTypeUtils::Floor26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 59 · prototype

```
FT_F26Dot6 FreeTypeUtils::Floor26Dot6(const FT_F26Dot6 InValue)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566404)

Комментарий исходника

```
Rounds towards -INF the given value in 26.6 space to the previous multiple of 64.
```

<a id="sym-1566455"></a>

## FreeTypeUtils::Ceil26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 63 · prototype

```
FT_F26Dot6 FreeTypeUtils::Ceil26Dot6(const FT_F26Dot6 InValue)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566405)

Комментарий исходника

```
Rounds towards +INF the given value in 26.6 space to the next multiple of 64
```

<a id="sym-1566456"></a>

## FreeTypeUtils::Round26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 68 · prototype

```
FT_F26Dot6 FreeTypeUtils::Round26Dot6(const FT_F26Dot6 InValue)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566406)

Комментарий исходника

```
Round up to the nearest integer if the fractional part of the 26.6 value
is greater or equal to the half interval of 64th otherwise round down.
```

<a id="sym-1566457"></a>

## FreeTypeUtils::DetermineEmScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 75 · prototype

```
FT_Fixed FreeTypeUtils::DetermineEmScale(const uint16 InEmSize,const FT_F26Dot6 InPpem)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566407)

Комментарий исходника

```
The EmScale maps design space distances relative to the em square (with resolution of InEmSize units),
to absolute 1/64th pixels distances in the device pixel plane (with a resolution of 96 dpi) with 
a character size of InPpem.
```

<a id="sym-1566458"></a>

## FreeTypeUtils::DeterminePpemAndEmScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 80 · prototype

```
FT_Fixed FreeTypeUtils::DeterminePpemAndEmScale(const uint16 InEmSize,const float InFontSize,const float InFontScale)
```

Комментарий исходника

```
Determine the rounded Ppem and then from it determine the EmScale, in one call.
```

<a id="sym-1566459"></a>

## FreeTypeUtils::ComputeFontPixelSize

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 86 · prototype

```
uint32 FreeTypeUtils::ComputeFontPixelSize(float InFontSize,float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566409)

Комментарий исходника

```
Compute the actual size that will be used by Freetype to render or do any process on glyphs.
```

<a id="sym-1566460"></a>

## FreeTypeUtils::ApplySizeAndScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 91 · prototype

```
void FreeTypeUtils::ApplySizeAndScale(FT_Face InFace,const float InFontSize,const float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566410)

Комментарий исходника

```
Apply the given point size and scale to the face.
```

<a id="sym-1566461"></a>

## FreeTypeUtils::ApplySizeAndScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 96 · prototype

```
void FreeTypeUtils::ApplySizeAndScale(FT_Face InFace,const uint32 RequiredFontPixelSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566411)

Комментарий исходника

```
Apply the given size in pixel to the face.
```

<a id="sym-1566462"></a>

## FreeTypeUtils::LoadGlyph

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 101 · prototype

```
FT_Error FreeTypeUtils::LoadGlyph(FT_Face InFace,const uint32 InGlyphIndex,const int32 InLoadFlags,const float InFontSize,const float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566412)

Комментарий исходника

```
Load the given glyph into the active slot of the given face.
```

<a id="sym-1566463"></a>

## FreeTypeUtils::LoadGlyph

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 102 · prototype

```
FT_Error FreeTypeUtils::LoadGlyph(FT_Face InFace,const uint32 InGlyphIndex,const int32 InLoadFlags,const uint32 RequiredFontPixelSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566413)

<a id="sym-1566464"></a>

## FreeTypeUtils::GetHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 108 · prototype

```
FT_Pos FreeTypeUtils::GetHeight(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566414)

Комментарий исходника

```
Get the height of the given face under the given layout method.
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566465"></a>

## FreeTypeUtils::GetScaledHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 114 · prototype

```
FT_Pos FreeTypeUtils::GetScaledHeight(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566415)

Комментарий исходника

```
Get the height of the given face under the given layout method, scaled by the face scale.
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566466"></a>

## FreeTypeUtils::GetAscender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 120 · prototype

```
FT_Pos FreeTypeUtils::GetAscender(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566416)

Комментарий исходника

```
Get the ascender of the given face under the given layout method (ascenders are always scaled by the face scale).
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566467"></a>

## FreeTypeUtils::GetDescender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 126 · prototype

```
FT_Pos FreeTypeUtils::GetDescender(FT_Face InFace,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566417)

Комментарий исходника

```
Get the descender of the given face under the given layout method (descenders are always scaled by the face scale).
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566468"></a>

## FreeTypeUtils::GetBitmapAtlasScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 132 · prototype

```
float FreeTypeUtils::GetBitmapAtlasScale(FT_Face InFace)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566418)

Комментарий исходника

```
Get any additional scale that should be applied when producing the atlas glyphs from this face.
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566469"></a>

## FreeTypeUtils::GetBitmapRenderScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 138 · prototype

```
float FreeTypeUtils::GetBitmapRenderScale(FT_Face InFace)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566419)

Комментарий исходника

```
Get any additional scale that should be applied when rendering glyphs from this face.
@note ApplySizeAndScale must have been called prior to this function to prepare the face.
```

<a id="sym-1566470"></a>

## FreeTypeUtils::Convert26Dot6ToRoundedPixel

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 144 · function

```
TEnableIf<TIsIntegral<TParamType>::Value,TRetType>::Type FreeTypeUtils::Convert26Dot6ToRoundedPixel(TParamType InValue)
```

AST · строки 144–147

```
146 Возвращает static_cast<TRetType>((InValue + (1<<5)) >> 6)
```

<a id="sym-1566471"></a>

## FreeTypeUtils::Convert26Dot6ToRoundedPixel

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 151 · function

```
TEnableIf<TIsFloatingPoint<TParamType>::Value,TRetType>::Type FreeTypeUtils::Convert26Dot6ToRoundedPixel(TParamType InValue)
```

AST · строки 151–154

```
153 Возвращает static_cast<TRetType>(FMath::RoundToInt(InValue / 64.0f))
```

<a id="sym-1566472"></a>

## FreeTypeUtils::ConvertPixelTo26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 158 · function

```
TEnableIf<TIsIntegral<TParamType>::Value,TRetType>::Type FreeTypeUtils::ConvertPixelTo26Dot6(TParamType InValue)
```

AST · строки 158–161

```
160 Возвращает static_cast<TRetType>(InValue << 6)
```

<a id="sym-1566473"></a>

## FreeTypeUtils::ConvertPixelTo26Dot6

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 165 · function

```
TEnableIf<TIsFloatingPoint<TParamType>::Value,TRetType>::Type FreeTypeUtils::ConvertPixelTo26Dot6(TParamType InValue)
```

AST · строки 165–168

```
167 Возвращает static_cast<TRetType>(InValue * 64)
```

<a id="sym-1566474"></a>

## FreeTypeUtils::ConvertPixelTo16Dot16

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 172 · function

```
TEnableIf<TIsIntegral<TParamType>::Value,TRetType>::Type FreeTypeUtils::ConvertPixelTo16Dot16(TParamType InValue)
```

AST · строки 172–175

```
174 Возвращает static_cast<TRetType>(InValue << 16)
```

<a id="sym-1566475"></a>

## FreeTypeUtils::ConvertPixelTo16Dot16

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 179 · function

```
TEnableIf<TIsFloatingPoint<TParamType>::Value,TRetType>::Type FreeTypeUtils::ConvertPixelTo16Dot16(TParamType InValue)
```

AST · строки 179–182

```
181 Возвращает static_cast<TRetType>(InValue * 65536)
```

<a id="sym-1566476"></a>

## FFreeTypeLibrary::FFreeTypeLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 194 · prototype

```
FFreeTypeLibrary::FFreeTypeLibrary()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566420)

<a id="sym-1566477"></a>

## FFreeTypeLibrary::~FFreeTypeLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 195 · prototype

```
FFreeTypeLibrary::~FFreeTypeLibrary()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566421)

<a id="sym-1566478"></a>

## FFreeTypeLibrary::GetLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 198 · function

```
FT_Library FFreeTypeLibrary::GetLibrary() const
```

AST · строки 198–201

```
200 Возвращает FTLibrary
```

<a id="sym-1566479"></a>

## FFreeTypeLibrary::FFreeTypeLibrary

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 206 · prototype

```
FFreeTypeLibrary::FFreeTypeLibrary(const FFreeTypeLibrary &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1566480"></a>

## FFreeTypeLibrary::operator =

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 207 · prototype

```
FFreeTypeLibrary & FFreeTypeLibrary::operator =(const FFreeTypeLibrary &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566481"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 223 · prototype

```
FFreeTypeFace::FFreeTypeFace(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory,const int32 InFaceIndex,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566422)

<a id="sym-1566482"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 224 · prototype

```
FFreeTypeFace::FFreeTypeFace(const FFreeTypeLibrary * InFTLibrary,const FString & InFilename,const int32 InFaceIndex,const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566428)

<a id="sym-1566483"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 225 · prototype

```
FFreeTypeFace::FFreeTypeFace(const EFontLayoutMethod InLayoutMethod)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566423)

<a id="sym-1566484"></a>

## FFreeTypeFace::~FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 226 · prototype

```
FFreeTypeFace::~FFreeTypeFace()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566429)

<a id="sym-1566485"></a>

## FFreeTypeFace::IsFaceValid

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 228 · function

```
bool FFreeTypeFace::IsFaceValid() const
```

AST · строки 228–235

```
230 Ветка препроцессора — #if WITH_FREETYPE
231   Возвращает FTFace != nullptr
232   Ветка препроцессора — #else
233     Возвращает false
```

<a id="sym-1566486"></a>

## FFreeTypeFace::IsFaceLoading

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 237 · function

```
bool FFreeTypeFace::IsFaceLoading() const
```

AST · строки 237–244

```
239 Ветка препроцессора — #if WITH_FREETYPE
240   Возвращает bPendingAsyncLoad
241   Ветка препроцессора — #else
242     Возвращает false
```

<a id="sym-1566487"></a>

## FFreeTypeFace::SupportsSdf

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 246 · function

```
bool FFreeTypeFace::SupportsSdf() const
```

AST · строки 246–253

```
248 Ветка препроцессора — #if WITH_FREETYPE
249   Возвращает FreeTypeUtils::IsFaceEligibleForSdf(FTFace)
250   Ветка препроцессора — #else
251     Возвращает false
```

<a id="sym-1566488"></a>

## FFreeTypeFace::GetFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 256 · function

```
FT_Face FFreeTypeFace::GetFace() const
```

AST · строки 256–262

```
258 Ветка препроцессора — #if WITH_ATLAS_DEBUGGING
259   Вызывает check(OwnerThread == GetCurrentSlateTextureAtlasThreadId())
261 Возвращает FTFace
```

<a id="sym-1566489"></a>

## FFreeTypeFace::GetHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 264 · function

```
FT_Pos FFreeTypeFace::GetHeight() const
```

Возвращает результат FreeTypeUtils::GetHeight с аргументами FTFace, LayoutMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FreeTypeUtils::GetHeight(FTFace, LayoutMethod)
```

<a id="sym-1566490"></a>

## FFreeTypeFace::GetScaledHeight

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 269 · function

```
FT_Pos FFreeTypeFace::GetScaledHeight(bool bAllowOverride) const
```

AST · строки 269–274

```
271 Если (bAllowOverride && (IsAscentOverridden || IsDescentOverridden))
272   Возвращает GetAscender(true) - GetDescender(true)
273 Возвращает FreeTypeUtils::GetScaledHeight(FTFace, LayoutMethod)
```

<a id="sym-1566491"></a>

## FFreeTypeFace::GetAscender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 276 · function

```
FT_Pos FFreeTypeFace::GetAscender(bool bAllowOverride) const
```

AST · строки 276–284

```
278 Если (bAllowOverride && IsAscentOverridden)
280   Объявляет — FT_F26Dot6 ScaledAscender = FT_MulFix(AscentOverrideValue, FTFace->size->metrics.y_scale);
281   Возвращает (ScaledAscender + 0b111111) & ~0b111111
283 Возвращает FreeTypeUtils::GetAscender(FTFace, LayoutMethod)
```

<a id="sym-1566492"></a>

## FFreeTypeFace::GetDescender

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 286 · function

```
FT_Pos FFreeTypeFace::GetDescender(bool bAllowOverride) const
```

AST · строки 286–294

```
288 Если (bAllowOverride && IsDescentOverridden)
290   Объявляет — FT_F26Dot6 ScaledDescender = FT_MulFix(DescentOverrideValue, FTFace->size->metrics.y_scale);
291   Возвращает ScaledDescender & ~0b111111
293 Возвращает FreeTypeUtils::GetDescender(FTFace, LayoutMethod)
```

<a id="sym-1566493"></a>

## FFreeTypeFace::GetBitmapAtlasScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 296 · function

```
float FFreeTypeFace::GetBitmapAtlasScale() const
```

Возвращает результат FreeTypeUtils::GetBitmapAtlasScale с аргументами FTFace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает FreeTypeUtils::GetBitmapAtlasScale(FTFace)
```

<a id="sym-1566494"></a>

## FFreeTypeFace::GetBitmapRenderScale

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 301 · function

```
float FFreeTypeFace::GetBitmapRenderScale() const
```

Возвращает результат FreeTypeUtils::GetBitmapRenderScale с аргументами FTFace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает FreeTypeUtils::GetBitmapRenderScale(FTFace)
```

<a id="sym-1566495"></a>

## FFreeTypeFace::GetAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 307 · function

```
const TSet<FName> & FFreeTypeFace::GetAttributes() const
```

Границы Ctags · строки 307–310

```
309 Возвращает Attributes
```

<a id="sym-1566496"></a>

## FFreeTypeFace::GetLayoutMethod

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 312 · function

```
EFontLayoutMethod FFreeTypeFace::GetLayoutMethod() const
```

AST · строки 312–315

```
314 Возвращает LayoutMethod
```

<a id="sym-1566497"></a>

## FFreeTypeFace::GetAllocatedMemorySize

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 320 · prototype

```
SIZE_T FFreeTypeFace::GetAllocatedMemorySize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566424)

Комментарий исходника

```
Gets the memory size of the loaded font or 0 if the font is streamed
```

<a id="sym-1566498"></a>

## FFreeTypeFace::GetPreprocessedFontGeometry

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 326 · prototype

```
const UE::Slate::FPreprocessedFontGeometry * FFreeTypeFace::GetPreprocessedFontGeometry() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566425)

Комментарий исходника

```
Returns the preprocessed font geometry object associated with the font data if available.
It can only be available if this was initialized with a FontFaceData object.
```

<a id="sym-1566499"></a>

## FFreeTypeFace::OverrideAscent

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 328 · function

```
void FFreeTypeFace::OverrideAscent(bool InOverride,int32 Value=0)
```

AST · строки 328–334

```
330 Ветка препроцессора — #if WITH_FREETYPE
331   Записывает в IsAscentOverridden значение InOverride
332   Записывает в AscentOverrideValue значение FreeTypeUtils::ConvertPixelTo26Dot6<FT_F26Dot6>(Value)
```

<a id="sym-1566500"></a>

## FFreeTypeFace::OverrideDescent

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 336 · function

```
void FFreeTypeFace::OverrideDescent(bool InOverride,int32 Value=0)
```

AST · строки 336–342

```
338 Ветка препроцессора — #if WITH_FREETYPE
339   Записывает в IsDescentOverridden значение InOverride
340   Записывает в DescentOverrideValue значение FreeTypeUtils::ConvertPixelTo26Dot6<FT_F26Dot6>(Value)
```

<a id="sym-1566501"></a>

## FFreeTypeFace::FailAsyncLoad

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 344 · prototype

```
void FFreeTypeFace::FailAsyncLoad()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566426)

<a id="sym-1566502"></a>

## FFreeTypeFace::CompleteAsyncLoad

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 345 · prototype

```
void FFreeTypeFace::CompleteAsyncLoad(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory,const int32 InFaceIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566427)

<a id="sym-1566503"></a>

## FFreeTypeFace::GetAvailableSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 352 · prototype

```
TArray<FString> FFreeTypeFace::GetAvailableSubFaces(const FFreeTypeLibrary * InFTLibrary,FFontFaceDataConstRef InMemory)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566430)

Комментарий исходника

```
Get the available sub-face data from the given font.
Typically there will only be one face unless this is a TTC/OTC font.
The index of the returned entry can be passed as InFaceIndex to the FFreeTypeFace constructor.
```

<a id="sym-1566504"></a>

## FFreeTypeFace::GetAvailableSubFaces

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 353 · prototype

```
TArray<FString> FFreeTypeFace::GetAvailableSubFaces(const FFreeTypeLibrary * InFTLibrary,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566431)

<a id="sym-1566505"></a>

## FFreeTypeFace::ParseAttributes

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 358 · prototype

```
void FFreeTypeFace::ParseAttributes()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566432)

<a id="sym-1566506"></a>

## FFreeTypeFace::FFreeTypeFace

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 362 · prototype

```
FFreeTypeFace::FFreeTypeFace(const FFreeTypeFace &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1566507"></a>

## FFreeTypeFace::operator =

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 363 · prototype

```
FFreeTypeFace & FFreeTypeFace::operator =(const FFreeTypeFace &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566508"></a>

## FFreeTypeFace::FFTStreamHandler::FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 374 · prototype

```
FFreeTypeFace::FFTStreamHandler::FFTStreamHandler()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566433)

<a id="sym-1566509"></a>

## FFreeTypeFace::FFTStreamHandler::FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 375 · prototype

```
FFreeTypeFace::FFTStreamHandler::FFTStreamHandler(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566434)

<a id="sym-1566510"></a>

## FFreeTypeFace::FFTStreamHandler::~FFTStreamHandler

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 376 · prototype

```
FFreeTypeFace::FFTStreamHandler::~FFTStreamHandler()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566435)

<a id="sym-1566511"></a>

## FFreeTypeFace::FFTStreamHandler::CloseFile

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 377 · prototype

```
void FFreeTypeFace::FFTStreamHandler::CloseFile(FT_Stream InStream)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566436)

<a id="sym-1566512"></a>

## FFreeTypeFace::FFTStreamHandler::ReadData

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 378 · prototype

```
unsigned long FFreeTypeFace::FFTStreamHandler::ReadData(FT_Stream InStream,unsigned long InOffset,unsigned char * InBuffer,unsigned long InCount)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566437)

<a id="sym-1566513"></a>

## FFreeTypeGlyphCache::FFreeTypeGlyphCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 414 · prototype

```
FFreeTypeGlyphCache::FFreeTypeGlyphCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566440)

<a id="sym-1566514"></a>

## FFreeTypeGlyphCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 424 · prototype

```
bool FFreeTypeGlyphCache::FindOrCache(const uint32 InGlyphIndex,FCachedGlyphData & OutCachedGlyphData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566441)

<a id="sym-1566515"></a>

## FFreeTypeAdvanceCache::FFreeTypeAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 444 · prototype

```
FFreeTypeAdvanceCache::FFreeTypeAdvanceCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566442)

<a id="sym-1566516"></a>

## FFreeTypeAdvanceCache::FFreeTypeAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 445 · prototype

```
FFreeTypeAdvanceCache::FFreeTypeAdvanceCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566443)

<a id="sym-1566517"></a>

## FFreeTypeAdvanceCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 447 · prototype

```
bool FFreeTypeAdvanceCache::FindOrCache(const uint32 InGlyphIndex,FT_Fixed & OutCachedAdvance)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566444)

<a id="sym-1566518"></a>

## FFreeTypeAdvanceCache::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 450 · prototype

```
void FFreeTypeAdvanceCache::FlushCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1566519"></a>

## FFreeTypeKerningCache::FFreeTypeKerningCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 469 · prototype

```
FFreeTypeKerningCache::FFreeTypeKerningCache(FT_Face InFace,const int32 InKerningFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566445)

<a id="sym-1566520"></a>

## FFreeTypeKerningCache::FindOrCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 478 · prototype

```
bool FFreeTypeKerningCache::FindOrCache(const uint32 InFirstGlyphIndex,const uint32 InSecondGlyphIndex,FT_Vector & OutKerning)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566446)

Комментарий исходника

```
Retrieve the kerning vector for a given pair of glyphs.
@param InFirstGlyphIndex		The first (left) glyph index
@param InSecondGlyphIndex		The second (right) glyph index
@param OutKerning				The vector to fill out with kerning amounts
@return True if the kerning value was found
```

<a id="sym-1566521"></a>

## FFreeTypeKerningCache::FKerningPair::FKerningPair

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 485 · function

```
FFreeTypeKerningCache::FKerningPair::FKerningPair(const uint32 InFirstGlyphIndex,const uint32 InSecondGlyphIndex)
```

AST · строки 485–489

```
486 Инициализирует — : FirstGlyphIndex(InFirstGlyphIndex) , SecondGlyphIndex(InSecondGlyphIndex)
488 Пустое тело функции.
```

<a id="sym-1566522"></a>

## FFreeTypeKerningCache::FKerningPair::operator ==

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 491 · function

```
bool FFreeTypeKerningCache::FKerningPair::operator ==(const FKerningPair & Other) const
```

AST · строки 491–495

```
493 Возвращает FirstGlyphIndex == Other.FirstGlyphIndex && SecondGlyphIndex == Other.SecondGlyphIndex
```

<a id="sym-1566523"></a>

## FFreeTypeKerningCache::FKerningPair::operator !=

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 497 · function

```
bool FFreeTypeKerningCache::FKerningPair::operator !=(const FKerningPair & Other) const
```

AST · строки 497–500

```
499 Возвращает !(*this == Other)
```

<a id="sym-1566524"></a>

## FFreeTypeKerningCache::GetTypeHash

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 502 · function

```
uint32 FFreeTypeKerningCache::GetTypeHash(const FKerningPair & Key)
```

AST · строки 502–508

```
504 Объявляет — uint32 KeyHash = 0;
505 Записывает в KeyHash значение HashCombine(KeyHash, Key.FirstGlyphIndex)
506 Записывает в KeyHash значение HashCombine(KeyHash, Key.SecondGlyphIndex)
507 Возвращает KeyHash
```

<a id="sym-1566525"></a>

## FFreeTypeCacheDirectory::FFreeTypeCacheDirectory

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 528 · prototype

```
FFreeTypeCacheDirectory::FFreeTypeCacheDirectory()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566450)

<a id="sym-1566526"></a>

## FFreeTypeCacheDirectory::GetGlyphCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 534 · prototype

```
TSharedRef<FFreeTypeGlyphCache> FFreeTypeCacheDirectory::GetGlyphCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566447)

Комментарий исходника

```
Retrieve the glyph cache for a given set of font parameters.
@return A reference to the font glyph cache.
```

<a id="sym-1566527"></a>

## FFreeTypeCacheDirectory::GetAdvanceCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 540 · prototype

```
TSharedRef<FFreeTypeAdvanceCache> FFreeTypeCacheDirectory::GetAdvanceCache(FT_Face InFace,const int32 InLoadFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566448)

Комментарий исходника

```
Retrieve the advance cache for a given set of font parameters.
@return A reference to the font advance cache.
```

<a id="sym-1566528"></a>

## FFreeTypeCacheDirectory::GetKerningCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 546 · prototype

```
TSharedPtr<FFreeTypeKerningCache> FFreeTypeCacheDirectory::GetKerningCache(FT_Face InFace,const int32 InKerningFlags,const uint32 InFontRenderSize)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566449)

Комментарий исходника

```
Retrieve the kerning cache for a given set of font parameters.
@return A pointer to the font kerning cache, invalid if the font does not perform kerning.
```

<a id="sym-1566529"></a>

## FFreeTypeCacheDirectory::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 549 · prototype

```
void FFreeTypeCacheDirectory::FlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566451)

<a id="sym-1566530"></a>

## FFreeTypeCacheDirectory::FFontKey::FFontKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 557 · function

```
FFreeTypeCacheDirectory::FFontKey::FFontKey(FT_Face InFace,const int32 InFlags,const uint32 InFontRenderSize)
```

AST · строки 557–566

```
558 Инициализирует — : Face(InFace) , Flags(InFlags) , FontRenderSize(InFontRenderSize) , KeyHash(0)
563 Записывает в KeyHash значение GetTypeHash(Face)
564 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Flags))
565 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FontRenderSize))
```

<a id="sym-1566531"></a>

## FFreeTypeCacheDirectory::FFontKey::operator ==

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 568 · function

```
bool FFreeTypeCacheDirectory::FFontKey::operator ==(const FFontKey & Other) const
```

AST · строки 568–573

```
570 Возвращает Face == Other.Face && Flags == Other.Flags && FontRenderSize == Other.FontRenderSize
```

<a id="sym-1566532"></a>

## FFreeTypeCacheDirectory::FFontKey::operator !=

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 575 · function

```
bool FFreeTypeCacheDirectory::FFontKey::operator !=(const FFontKey & Other) const
```

AST · строки 575–578

```
577 Возвращает !(*this == Other)
```

<a id="sym-1566533"></a>

## FFreeTypeCacheDirectory::GetTypeHash

Source/Runtime/SlateCore/Private/Fonts/FontCacheFreeType.h, строка 580 · function

```
uint32 FFreeTypeCacheDirectory::GetTypeHash(const FFontKey & Key)
```

AST · строки 580–583

```
582 Возвращает Key.KeyHash
```

<a id="sym-1566534"></a>

## HarfBuzzMalloc

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 26 · function

```
void * HarfBuzzMalloc(size_t InSizeBytes)
```

AST · строки 26–30

```
28 Вызывает LLM_SCOPE_BYTAG(UI_Text)
29 Возвращает FMemory::Malloc(InSizeBytes)
```

<a id="sym-1566535"></a>

## HarfBuzzCalloc

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 32 · function

```
void * HarfBuzzCalloc(size_t InNumItems,size_t InItemSizeBytes)
```

AST · строки 32–43

```
34 Вызывает LLM_SCOPE_BYTAG(UI_Text)
35 Объявляет — const size_t AllocSizeBytes = InNumItems * InItemSizeBytes;
36 Если (AllocSizeBytes > 0)
38   Объявляет — void* Ptr = FMemory::Malloc(AllocSizeBytes);
39   Вызывает FMemory::Memzero(Ptr, AllocSizeBytes)
40   Возвращает Ptr
42 Возвращает nullptr
```

<a id="sym-1566536"></a>

## HarfBuzzRealloc

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 45 · function

```
void * HarfBuzzRealloc(void * InPtr,size_t InSizeBytes)
```

AST · строки 45–49

```
47 Вызывает LLM_SCOPE_BYTAG(UI_Text)
48 Возвращает FMemory::Realloc(InPtr, InSizeBytes)
```

<a id="sym-1566537"></a>

## HarfBuzzFree

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 51 · function

```
void HarfBuzzFree(void * InPtr)
```

Передаёт управление FMemory::Free с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FMemory::Free(InPtr)
```

<a id="sym-1566538"></a>

## HarfBuzzUtils::Internal::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 69 · function

```
void HarfBuzzUtils::Internal::AppendStringToBuffer(const FStringView InString,const int32 InStartIndex,const int32 InLength,hb_buffer_t * InHarfBuzzTextBuffer)
```

AST · строки 69–76

```
73 Объявляет — FStringView SubString = InString.Mid(InStartIndex, InLength);
74 Объявляет — FTCHARToUTF8 SubStringUtf8(SubString.GetData(), SubString.Len());
75 Вызывает hb_buffer_add_utf8(InHarfBuzzTextBuffer, (const char*)SubStringUtf8.Get(), SubStringUtf8.Length(), 0, SubStringUtf8.Length())
```

<a id="sym-1566539"></a>

## HarfBuzzUtils::Internal::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 79 · function

```
void HarfBuzzUtils::Internal::AppendStringToBuffer(const FStringView InString,const int32 InStartIndex,const int32 InLength,hb_buffer_t * InHarfBuzzTextBuffer)
```

AST · строки 79–83

```
82 Вызывает hb_buffer_add_utf16(InHarfBuzzTextBuffer, reinterpret_cast<const uint16_t*>(InString.GetData()), InString.Len(), InStartIndex, InLength)
```

<a id="sym-1566540"></a>

## HarfBuzzUtils::Internal::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 86 · function

```
void HarfBuzzUtils::Internal::AppendStringToBuffer(const FStringView InString,const int32 InStartIndex,const int32 InLength,hb_buffer_t * InHarfBuzzTextBuffer)
```

AST · строки 86–90

```
89 Вызывает hb_buffer_add_utf32(InHarfBuzzTextBuffer, reinterpret_cast<const uint32_t*>(InString.GetData()), InString.Len(), InStartIndex, InLength)
```

<a id="sym-1566541"></a>

## HarfBuzzUtils::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 94 · function

```
void HarfBuzzUtils::AppendStringToBuffer(const FStringView InString,hb_buffer_t * InHarfBuzzTextBuffer)
```

AST · строки 94–97

```
96 Возвращает Internal::AppendStringToBuffer<FPlatformString::IsUnicodeEncoded, sizeof(TCHAR)>(InString, 0, InString.Len(), InHarfBuzzTextBuffer)
```

<a id="sym-1566542"></a>

## HarfBuzzUtils::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 99 · function

```
void HarfBuzzUtils::AppendStringToBuffer(const FStringView InString,const int32 InStartIndex,const int32 InLength,hb_buffer_t * InHarfBuzzTextBuffer)
```

AST · строки 99–102

```
101 Возвращает Internal::AppendStringToBuffer<FPlatformString::IsUnicodeEncoded, sizeof(TCHAR)>(InString, InStartIndex, InLength, InHarfBuzzTextBuffer)
```

<a id="sym-1566543"></a>

## HarfBuzzFontFunctions::FUserData::FUserData

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 118 · function

```
HarfBuzzFontFunctions::FUserData::FUserData(uint32 InRenderSize,FFreeTypeCacheDirectory * InFTCacheDirectory,FT_Face InFreeTypeFace,int32 InFreeTypeFlags)
```

AST · строки 118–126

```
119 Инициализирует — : RenderSize(InRenderSize) , FTCacheDirectory(InFTCacheDirectory) , HarfBuzzFontExtents() , FreeTypeFace(InFreeTypeFace) , FreeTypeFlags(InFreeTypeFlags)
125 Вызывает FMemory::Memzero(HarfBuzzFontExtents)
```

<a id="sym-1566544"></a>

## HarfBuzzFontFunctions::CreateUserData

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 135 · function

```
FUserData * HarfBuzzFontFunctions::CreateUserData(uint32 InRenderSize,FFreeTypeCacheDirectory * InFTCacheDirectory,FT_Face InFreeTypeFace,int32 InFreeTypeFlags)
```

AST · строки 135–138

```
137 Возвращает new FUserData(InRenderSize, InFTCacheDirectory, InFreeTypeFace, InFreeTypeFlags)
```

<a id="sym-1566545"></a>

## HarfBuzzFontFunctions::DestroyUserData

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 140 · function

```
void HarfBuzzFontFunctions::DestroyUserData(void * UserData)
```

AST · строки 140–144

```
142 Объявляет — FUserData* UserDataPtr = static_cast<FUserData*>(UserData);
143 Операция — delete UserDataPtr
```

<a id="sym-1566546"></a>

## HarfBuzzFontFunctions::Internal::get_font_h_extents

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 148 · function

```
hb_bool_t HarfBuzzFontFunctions::Internal::get_font_h_extents(hb_font_t * InFont,void * InFontData,hb_font_extents_t * OutMetrics,void * InUserData)
```

AST · строки 148–153

```
150 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
151 Записывает в *OutMetrics значение UserDataPtr->HarfBuzzFontExtents
152 Возвращает true
```

<a id="sym-1566547"></a>

## HarfBuzzFontFunctions::Internal::get_nominal_glyphs

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 155 · function

```
unsigned int HarfBuzzFontFunctions::Internal::get_nominal_glyphs(hb_font_t * InFont,void * InFontData,unsigned int InCount,const hb_codepoint_t * InUnicodeCharBuffer,unsigned int InUnicodeCharBufferStride,hb_codepoint_t * OutGlyphIndexBuffer,unsigned int InGlyphIndexBufferStride,void * InUserData)
```

AST · строки 155–192

```
160 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
161 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
163 Объявляет — const uint8* UnicodeCharRawBuffer = (const uint8*)InUnicodeCharBuffer;
164 Объявляет — uint8* GlyphIndexRawBuffer = (uint8*)OutGlyphIndexBuffer;
166 Цикл — for (unsigned int ItemIndex = 0; ItemIndex < InCount; ++ItemIndex)
168   Объявляет — const hb_codepoint_t* UnicodeCharPtr = (const hb_codepoint_t*)UnicodeCharRawBuffer;
169   Объявляет — hb_codepoint_t* OutGlyphIndexPtr = (hb_codepoint_t*)GlyphIndexRawBuffer;
171   Записывает в *OutGlyphIndexPtr значение FT_Get_Char_Index(FreeTypeFace, *UnicodeCharPtr)
174   Если (*UnicodeCharPtr != 0 && *OutGlyphIndexPtr == 0)
176     Записывает в *OutGlyphIndexPtr значение FT_Get_Char_Index(FreeTypeFace, SlateFontRendererUtils::InvalidSubChar)
180   Если (*UnicodeCharPtr != 0 && *OutGlyphIndexPtr == 0)
182     Возвращает ItemIndex
186   Обновляет UnicodeCharRawBuffer операцией += с InUnicodeCharBufferStride
187   Обновляет GlyphIndexRawBuffer операцией += с InGlyphIndexBufferStride
191 Возвращает InCount
```

<a id="sym-1566548"></a>

## HarfBuzzFontFunctions::Internal::get_nominal_glyph

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 194 · function

```
hb_bool_t HarfBuzzFontFunctions::Internal::get_nominal_glyph(hb_font_t * InFont,void * InFontData,hb_codepoint_t InUnicodeChar,hb_codepoint_t * OutGlyphIndex,void * InUserData)
```

AST · строки 194–197

```
196 Возвращает get_nominal_glyphs(InFont, InFontData, 1, &InUnicodeChar, sizeof(hb_codepoint_t), OutGlyphIndex, sizeof(hb_codepoint_t), InUserData) == 1
```

<a id="sym-1566549"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_h_advances

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 199 · function

```
void HarfBuzzFontFunctions::Internal::get_glyph_h_advances(hb_font_t * InFont,void * InFontData,unsigned int InCount,const hb_codepoint_t * InGlyphIndexBuffer,unsigned int InGlyphIndexBufferStride,hb_position_t * OutAdvanceBuffer,unsigned int InAdvanceBufferStride,void * InUserData)
```

AST · строки 199–243

```
204 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
205 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
206 Объявляет — const int32 FreeTypeFlags = UserDataPtr->FreeTypeFlags;
208 Объявляет — int ScaleMultiplier = 1;
210 Объявляет — int FontXScale = 0;
211 Объявляет — int FontYScale = 0;
212 Вызывает hb_font_get_scale(InFont, &FontXScale, &FontYScale)
214 Если (FontXScale < 0)
216   Записывает в ScaleMultiplier значение -1
220 Объявляет — const uint8* GlyphIndexRawBuffer = (const uint8*)InGlyphIndexBuffer;
221 Объявляет — uint8* AdvanceRawBuffer = (uint8*)OutAdvanceBuffer;
222 Объявляет — TSharedRef<FFreeTypeAdvanceCache> AdvanceCache = UserDataPtr->FTCacheDirectory->GetAdvanceCache(FreeTypeFace, FreeTypeFlags, UserDataPtr->RenderSize);
224 Цикл — for (unsigned int ItemIndex = 0; ItemIndex < InCount; ++ItemIndex)
226   Объявляет — const hb_codepoint_t* GlyphIndexPtr = (const hb_codepoint_t*)GlyphIndexRawBuffer;
227   Объявляет — hb_position_t* OutAdvancePtr = (hb_position_t*)AdvanceRawBuffer;
229   Объявляет — FT_Fixed CachedAdvanceData = 0;
230   Если (AdvanceCache->FindOrCache(*GlyphIndexPtr, CachedAdvanceData))
232     Записывает в *OutAdvancePtr значение ((CachedAdvanceData * ScaleMultiplier) + (1<<9)) >> 10
234   Иначе
236     Записывает в *OutAdvancePtr значение 0
240   Обновляет GlyphIndexRawBuffer операцией += с InGlyphIndexBufferStride
241   Обновляет AdvanceRawBuffer операцией += с InAdvanceBufferStride
```

<a id="sym-1566550"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_h_advance

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 245 · function

```
hb_position_t HarfBuzzFontFunctions::Internal::get_glyph_h_advance(hb_font_t * InFont,void * InFontData,hb_codepoint_t InGlyphIndex,void * InUserData)
```

AST · строки 245–250

```
247 Объявляет — hb_position_t Advance = 0;
248 Вызывает get_glyph_h_advances(InFont, InFontData, 1, &InGlyphIndex, sizeof(hb_codepoint_t), &Advance, sizeof(hb_position_t), InUserData)
249 Возвращает Advance
```

<a id="sym-1566551"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_v_advances

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 252 · function

```
void HarfBuzzFontFunctions::Internal::get_glyph_v_advances(hb_font_t * InFont,void * InFontData,unsigned int InCount,const hb_codepoint_t * InGlyphIndexBuffer,unsigned int InGlyphIndexBufferStride,hb_position_t * OutAdvanceBuffer,unsigned int InAdvanceBufferStride,void * InUserData)
```

AST · строки 252–297

```
257 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
258 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
259 Объявляет — const int32 FreeTypeFlags = UserDataPtr->FreeTypeFlags;
261 Объявляет — int ScaleMultiplier = 1;
263 Объявляет — int FontXScale = 0;
264 Объявляет — int FontYScale = 0;
265 Вызывает hb_font_get_scale(InFont, &FontXScale, &FontYScale)
267 Если (FontYScale < 0)
269   Записывает в ScaleMultiplier значение -1
273 Объявляет — const uint8* GlyphIndexRawBuffer = (const uint8*)InGlyphIndexBuffer;
274 Объявляет — uint8* AdvanceRawBuffer = (uint8*)OutAdvanceBuffer;
275 Объявляет — TSharedRef<FFreeTypeAdvanceCache> AdvanceCache = UserDataPtr->FTCacheDirectory->GetAdvanceCache(FreeTypeFace, FreeTypeFlags | FT_LOAD_VERTICAL_LAYOUT, UserDataPtr->RenderSize);
277 Цикл — for (unsigned int ItemIndex = 0; ItemIndex < InCount; ++ItemIndex)
279   Объявляет — const hb_codepoint_t* GlyphIndexPtr = (const hb_codepoint_t*)GlyphIndexRawBuffer;
280   Объявляет — hb_position_t* OutAdvancePtr = (hb_position_t*)AdvanceRawBuffer;
282   Объявляет — FT_Fixed CachedAdvanceData = 0;
283   Если (AdvanceCache->FindOrCache(*GlyphIndexPtr, CachedAdvanceData))
286     Записывает в *OutAdvancePtr значение ((-CachedAdvanceData * ScaleMultiplier) + (1<<9)) >> 10
288   Иначе
290     Записывает в *OutAdvancePtr значение 0
294   Обновляет GlyphIndexRawBuffer операцией += с InGlyphIndexBufferStride
295   Обновляет AdvanceRawBuffer операцией += с InAdvanceBufferStride
```

<a id="sym-1566552"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_v_advance

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 299 · function

```
hb_position_t HarfBuzzFontFunctions::Internal::get_glyph_v_advance(hb_font_t * InFont,void * InFontData,hb_codepoint_t InGlyphIndex,void * InUserData)
```

AST · строки 299–304

```
301 Объявляет — hb_position_t Advance = 0;
302 Вызывает get_glyph_v_advances(InFont, InFontData, 1, &InGlyphIndex, sizeof(hb_codepoint_t), &Advance, sizeof(hb_position_t), InUserData)
303 Возвращает Advance
```

<a id="sym-1566553"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_v_origin

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 306 · function

```
hb_bool_t HarfBuzzFontFunctions::Internal::get_glyph_v_origin(hb_font_t * InFont,void * InFontData,hb_codepoint_t InGlyphIndex,hb_position_t * OutX,hb_position_t * OutY,void * InUserData)
```

AST · строки 306–341

```
311 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
312 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
313 Объявляет — const int32 FreeTypeFlags = UserDataPtr->FreeTypeFlags;
315 Объявляет — TSharedRef<FFreeTypeGlyphCache> GlyphCache = UserDataPtr->FTCacheDirectory->GetGlyphCache(FreeTypeFace, FreeTypeFlags, UserDataPtr->RenderSize);
316 Объявляет — FFreeTypeGlyphCache::FCachedGlyphData CachedGlyphData;
317 Если (GlyphCache->FindOrCache(InGlyphIndex, CachedGlyphData))
320   Записывает в *OutX значение CachedGlyphData.GlyphMetrics.horiBearingX - CachedGlyphData.GlyphMetrics.vertBearingX
321   Записывает в *OutY значение CachedGlyphData.GlyphMetrics.horiBearingY - (-CachedGlyphData.GlyphMetrics.vertBearingY)
323   Объявляет — int FontXScale = 0;
324   Объявляет — int FontYScale = 0;
325   Вызывает hb_font_get_scale(InFont, &FontXScale, &FontYScale)
327   Если (FontXScale < 0)
329     Записывает в *OutX значение -*OutX
332   Если (FontYScale < 0)
334     Записывает в *OutY значение -*OutY
337   Возвращает true
340 Возвращает false
```

<a id="sym-1566554"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_h_kerning

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 343 · function

```
hb_position_t HarfBuzzFontFunctions::Internal::get_glyph_h_kerning(hb_font_t * InFont,void * InFontData,hb_codepoint_t InLeftGlyphIndex,hb_codepoint_t InRightGlyphIndex,void * InUserData)
```

AST · строки 343–362

```
348 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
349 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
351 Объявляет — TSharedPtr<FFreeTypeKerningCache> KerningCache = UserDataPtr->FTCacheDirectory->GetKerningCache(FreeTypeFace, FT_KERNING_DEFAULT, UserDataPtr->RenderSize);
352 Если (KerningCache)
354   Объявляет — FT_Vector KerningVector;
355   Если (KerningCache->FindOrCache(InLeftGlyphIndex, InRightGlyphIndex, KerningVector))
357     Возвращает KerningVector.x
361 Возвращает 0
```

<a id="sym-1566555"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_extents

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 364 · function

```
hb_bool_t HarfBuzzFontFunctions::Internal::get_glyph_extents(hb_font_t * InFont,void * InFontData,hb_codepoint_t InGlyphIndex,hb_glyph_extents_t * OutExtents,void * InUserData)
```

AST · строки 364–402

```
369 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
370 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
371 Объявляет — const int32 FreeTypeFlags = UserDataPtr->FreeTypeFlags;
373 Объявляет — TSharedRef<FFreeTypeGlyphCache> GlyphCache = UserDataPtr->FTCacheDirectory->GetGlyphCache(FreeTypeFace, FreeTypeFlags, UserDataPtr->RenderSize);
374 Объявляет — FFreeTypeGlyphCache::FCachedGlyphData CachedGlyphData;
375 Если (GlyphCache->FindOrCache(InGlyphIndex, CachedGlyphData))
377   Записывает в OutExtents->x_bearing значение CachedGlyphData.GlyphMetrics.horiBearingX
378   Записывает в OutExtents->y_bearing значение CachedGlyphData.GlyphMetrics.horiBearingY
379   Записывает в OutExtents->width значение CachedGlyphData.GlyphMetrics.width
380   Записывает в OutExtents->height значение -CachedGlyphData.GlyphMetrics.height
382   Объявляет — int FontXScale = 0;
383   Объявляет — int FontYScale = 0;
384   Вызывает hb_font_get_scale(InFont, &FontXScale, &FontYScale)
386   Если (FontXScale < 0)
388     Записывает в OutExtents->x_bearing значение -OutExtents->x_bearing
389     Записывает в OutExtents->width значение -OutExtents->width
392   Если (FontYScale < 0)
394     Записывает в OutExtents->y_bearing значение -OutExtents->y_bearing
395     Записывает в OutExtents->height значение -OutExtents->height
398   Возвращает true
401 Возвращает false
```

<a id="sym-1566556"></a>

## HarfBuzzFontFunctions::Internal::get_glyph_contour_point

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 404 · function

```
hb_bool_t HarfBuzzFontFunctions::Internal::get_glyph_contour_point(hb_font_t * InFont,void * InFontData,hb_codepoint_t InGlyphIndex,unsigned int InPointIndex,hb_position_t * OutX,hb_position_t * OutY,void * InUserData)
```

AST · строки 404–426

```
409 Объявляет — const FUserData* UserDataPtr = static_cast<FUserData*>(hb_font_get_user_data(InFont, &UserDataKey));
410 Объявляет — FT_Face FreeTypeFace = UserDataPtr->FreeTypeFace;
411 Объявляет — const int32 FreeTypeFlags = UserDataPtr->FreeTypeFlags;
413 Объявляет — TSharedRef<FFreeTypeGlyphCache> GlyphCache = UserDataPtr->FTCacheDirectory->GetGlyphCache(FreeTypeFace, FreeTypeFlags, UserDataPtr->RenderSize);
414 Объявляет — FFreeTypeGlyphCache::FCachedGlyphData CachedGlyphData;
415 Если (GlyphCache->FindOrCache(InGlyphIndex, CachedGlyphData))
417   Если (InPointIndex < static_cast<unsigned int>(CachedGlyphData.OutlinePoints.Num()))
419     Записывает в *OutX значение CachedGlyphData.OutlinePoints[InPointIndex].x
420     Записывает в *OutY значение CachedGlyphData.OutlinePoints[InPointIndex].y
421     Возвращает true
425 Возвращает false
```

<a id="sym-1566557"></a>

## FHarfBuzzFontCache::FHarfBuzzFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 434 · function

```
FHarfBuzzFontCache::FHarfBuzzFontCache(FFreeTypeCacheDirectory * InFTCacheDirectory)
```

AST · строки 434–462

```
435 Инициализирует — : FTCacheDirectory(InFTCacheDirectory)
437 Вызывает check(FTCacheDirectory)
439 Ветка препроцессора — #if WITH_HARFBUZZ
440   Записывает в CustomHarfBuzzFuncs значение hb_font_funcs_create()
442   Вызывает hb_font_funcs_set_font_h_extents_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_font_h_extents, nullptr, nullptr)
443   Вызывает hb_font_funcs_set_nominal_glyph_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_nominal_glyph, nullptr, nullptr)
444   Ветка препроцессора — #if WITH_HARFBUZZ_V24
445     Вызывает hb_font_funcs_set_nominal_glyphs_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_nominal_glyphs, nullptr, nullptr)
447   Вызывает hb_font_funcs_set_glyph_h_advance_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_h_advance, nullptr, nullptr)
448   Ветка препроцессора — #if WITH_HARFBUZZ_V24
449     Вызывает hb_font_funcs_set_glyph_h_advances_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_h_advances, nullptr, nullptr)
451   Вызывает hb_font_funcs_set_glyph_v_advance_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_v_advance, nullptr, nullptr)
452   Ветка препроцессора — #if WITH_HARFBUZZ_V24
453     Вызывает hb_font_funcs_set_glyph_v_advances_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_v_advances, nullptr, nullptr)
455   Вызывает hb_font_funcs_set_glyph_v_origin_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_v_origin, nullptr, nullptr)
456   Вызывает hb_font_funcs_set_glyph_h_kerning_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_h_kerning, nullptr, nullptr)
457   Вызывает hb_font_funcs_set_glyph_extents_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_extents, nullptr, nullptr)
458   Вызывает hb_font_funcs_set_glyph_contour_point_func(CustomHarfBuzzFuncs, &HarfBuzzFontFunctions::Internal::get_glyph_contour_point, nullptr, nullptr)
460   Вызывает hb_font_funcs_make_immutable(CustomHarfBuzzFuncs)
```

<a id="sym-1566558"></a>

## FHarfBuzzFontCache::~FHarfBuzzFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 464 · function

```
FHarfBuzzFontCache::~FHarfBuzzFontCache()
```

AST · строки 464–472

```
466 Вызывает Flush()
468 Ветка препроцессора — #if WITH_HARFBUZZ
469   Вызывает hb_font_funcs_destroy(CustomHarfBuzzFuncs)
470   Записывает в CustomHarfBuzzFuncs значение nullptr
```

<a id="sym-1566559"></a>

## FHarfBuzzFontCache::FFontKey::FFontKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 477 · function

```
FHarfBuzzFontCache::FFontKey::FFontKey(FT_Face InFace,const int32 InFlags)
```

Границы Ctags · строки 477–484

```
482 Записывает в KeyHash значение GetTypeHash(Face)
483 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Flags))
```

<a id="sym-1566560"></a>

## FHarfBuzzFontCache::CreateFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 492 · function

```
hb_font_t * FHarfBuzzFontCache::CreateFont(const FFreeTypeFace & InFace,const uint32 InGlyphFlags,const FSlateFontInfo & InFontInfo,const float InFontScale)
```

AST · строки 492–544

```
494 Вызывает check(IsInGameThread())
496 Объявляет — hb_font_t* HarfBuzzFont = nullptr;
498 Ветка препроцессора — #if WITH_FREETYPE
499   Вызывает SCOPE_CYCLE_COUNTER(STAT_HarfBuzzFontCache_ApplyFont)
501   Объявляет — FT_Face FreeTypeFace = InFace.GetFace();
502   Объявляет — const uint32 FontRenderSize = FreeTypeUtils::ComputeFontPixelSize(InFontInfo.Size, InFontScale);
503   Вызывает FreeTypeUtils::ApplySizeAndScale(FreeTypeFace, FontRenderSize)
505   Объявляет — FFontKey FontKey(FreeTypeFace, InGlyphFlags);
506   Объявляет — hb_face_t*& CacheEntry = HarfBuzzFontCacheMap.FindOrAdd(FontKey);
507   Если (CacheEntry == nullptr)
509     Объявляет — hb_face_t* HarfBuzzFace = hb_ft_face_create(FreeTypeFace,nullptr);
510     Записывает в CacheEntry значение HarfBuzzFace
513   Записывает в HarfBuzzFont значение hb_font_create(CacheEntry)
516   Объявляет — const int HarfBuzzFontXScale = (int)(((uint64_t)FreeTypeFace->size->metrics.x_scale * (uint64_t)FreeTypeFace->units_per_EM + (1u << 15)) >> 16);
517   Объявляет — const int HarfBuzzFontYScale = (int)(((uint64_t)FreeTypeFace->size->metrics.y_scale * (uint64_t)FreeTypeFace->units_per_EM + (1u << 15)) >> 16);
518   Вызывает hb_font_set_scale(HarfBuzzFont, HarfBuzzFontXScale, HarfBuzzFontYScale)
520   Вызывает hb_font_set_funcs(HarfBuzzFont, CustomHarfBuzzFuncs, nullptr, nullptr)
522   Объявляет — HarfBuzzFontFunctions::FUserData* UserData = HarfBuzzFontFunctions::CreateUserData(FontRenderSize, FTCacheDirectory, FreeTypeFace, InGlyphFlags);
525   Объявляет — hb_font_extents_t& HarfBuzzFontExtents = UserData->HarfBuzzFontExtents;
528   Объявляет — const bool bIsAscentDescentOverrideEnabled = UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(InFontInfo.FontObject);
529   Записывает в HarfBuzzFontExtents.ascender значение InFace.GetAscender(bIsAscentDescentOverrideEnabled)
530   Записывает в HarfBuzzFontExtents.descender значение InFace.GetDescender(bIsAscentDescentOverrideEnabled)
531   Записывает в HarfBuzzFontExtents.line_gap значение InFace.GetScaledHeight(bIsAscentDescentOverrideEnabled) - (HarfBuzzFontExtents.ascender - HarfBuzzFontExtents.descender)
532   Если (HarfBuzzFontYScale < 0)
534     Записывает в HarfBuzzFontExtents.ascender значение -HarfBuzzFontExtents.ascender
535     Записывает в HarfBuzzFontExtents.descender значение -HarfBuzzFontExtents.descender
536     Записывает в HarfBuzzFontExtents.line_gap значение -HarfBuzzFontExtents.line_gap
539   Вызывает hb_font_set_user_data(HarfBuzzFont, &HarfBuzzFontFunctions::UserDataKey, UserData, &HarfBuzzFontFunctions::DestroyUserData, true)
543 Возвращает HarfBuzzFont
```

<a id="sym-1566561"></a>

## FHarfBuzzFontCache::Flush

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.cpp, строка 548 · function

```
void FHarfBuzzFontCache::Flush()
```

AST · строки 548–557

```
550 Ветка препроцессора — #if WITH_HARFBUZZ
551   Перебор — for (TTuple<FFontKey, hb_face_t*>& Entry : HarfBuzzFontCacheMap)
553     Вызывает hb_face_destroy(Entry.Value)
555   Вызывает HarfBuzzFontCacheMap.Empty()
```

<a id="sym-1566562"></a>

## HarfBuzzUtils::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 41 · prototype

```
void HarfBuzzUtils::AppendStringToBuffer(const FStringView InString,hb_buffer_t * InHarfBuzzTextBuffer)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566541)

Комментарий исходника

```
Utility function to append an FString into a hb_buffer_t in the most efficient way based on the string encoding method of the current platform
```

<a id="sym-1566563"></a>

## HarfBuzzUtils::AppendStringToBuffer

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 44 · prototype

```
void HarfBuzzUtils::AppendStringToBuffer(const FStringView InString,const int32 InStartIndex,const int32 InLength,hb_buffer_t * InHarfBuzzTextBuffer)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566542)

Комментарий исходника

```
Utility function to append an FString into a hb_buffer_t in the most efficient way based on the string encoding method of the current platform
```

<a id="sym-1566564"></a>

## FHarfBuzzFontCache::FHarfBuzzFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 53 · prototype

```
FHarfBuzzFontCache::FHarfBuzzFontCache(FFreeTypeCacheDirectory * InFTCacheDirectory)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566557)

<a id="sym-1566565"></a>

## FHarfBuzzFontCache::~FHarfBuzzFontCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 54 · prototype

```
FHarfBuzzFontCache::~FHarfBuzzFontCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566558)

<a id="sym-1566566"></a>

## FHarfBuzzFontCache::CreateFont

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 58 · prototype

```
hb_font_t * FHarfBuzzFontCache::CreateFont(const FFreeTypeFace & InFace,const uint32 InGlyphFlags,const FSlateFontInfo & InFontInfo,const float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566560)

Комментарий исходника

```
Create a HarfBuzz font from the given face - must be destroyed with hb_font_destroy when done
```

<a id="sym-1566567"></a>

## FHarfBuzzFontCache::Flush

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 62 · prototype

```
void FHarfBuzzFontCache::Flush()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566561)

Комментарий исходника

```
Clear the cache containing all harfbuzz fonts
```

<a id="sym-1566568"></a>

## FHarfBuzzFontCache::FFontKey::FFontKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 71 · prototype

```
FHarfBuzzFontCache::FFontKey::FFontKey(FT_Face InFace,const int32 InFlags)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566559)

<a id="sym-1566569"></a>

## FHarfBuzzFontCache::FFontKey::operator ==

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 73 · function

```
bool FHarfBuzzFontCache::FFontKey::operator ==(const FFontKey & Other) const
```

AST · строки 73–77

```
75 Возвращает Face == Other.Face && Flags == Other.Flags
```

<a id="sym-1566570"></a>

## FHarfBuzzFontCache::FFontKey::operator !=

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 79 · function

```
bool FHarfBuzzFontCache::FFontKey::operator !=(const FFontKey & Other) const
```

AST · строки 79–82

```
81 Возвращает !(*this == Other)
```

<a id="sym-1566571"></a>

## FHarfBuzzFontCache::GetTypeHash

Source/Runtime/SlateCore/Private/Fonts/FontCacheHarfBuzz.h, строка 84 · function

```
uint32 FHarfBuzzFontCache::GetTypeHash(const FFontKey & Key)
```

AST · строки 84–87

```
86 Возвращает Key.KeyHash
```

<a id="sym-1566572"></a>

## FLRUStringCache::FLRUStringCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 17 · function

```
FLRUStringCache::FLRUStringCache(int32 InMaxNumElements)
```

AST · строки 17–22

```
18 Инициализирует — : LookupSet() , MostRecent(nullptr) , LeastRecent(nullptr) , MaxNumElements(InMaxNumElements)
22 Пустое тело функции.
```

<a id="sym-1566573"></a>

## FLRUStringCache::~FLRUStringCache

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 24 · function

```
FLRUStringCache::~FLRUStringCache()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Empty()
```

<a id="sym-1566574"></a>

## FLRUStringCache::AccessItem

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 32 · function

```
const FVector2f * FLRUStringCache::AccessItem(FStringView Key)
```

AST · строки 32–42

```
34 Объявляет — FCacheEntry** Entry = LookupSet.FindByHash(FLookupSet::KeyFuncsType::GetKeyHash(Key), Key);
35 Если ( Entry )
37   Вызывает MarkAsRecent( *Entry )
38   Возвращает &((*Entry)->Value)
41 Возвращает nullptr
```

<a id="sym-1566575"></a>

## FLRUStringCache::Add

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 44 · function

```
void FLRUStringCache::Add(FStringView Key,const FVector2f & Value)
```

AST с фрагментами · строки 44–84

```
46 Объявляет — FCacheEntry** Entry = LookupSet.FindByHash(FLookupSet::KeyFuncsType::GetKeyHash(Key), Key);
49 Если ( !Entry )
51   Если ( LookupSet.Num() == MaxNumElements )
53     Вызывает Eject()
54     Вызывает checkf( LookupSet.Num() < MaxNumElements, TEXT("Could not eject item from the LRU: (%d of %d), %s"), LookupSet.Num(), MaxNumElements, LeastRecent ? *LeastRecent->Key : TEXT("NULL"))
57   Объявляет — FCacheEntry* NewEntry = new FCacheEntry( FString(Key), Value );
60   Вызывает NewEntry->Link(MostRecent)
61   Записывает в MostRecent значение NewEntry
63   Если ( LeastRecent == nullptr )
65     Записывает в LeastRecent значение NewEntry
68   Фрагмент с неоднозначным синтаксисом — STAT( uint32 CurrentMemUsage = LookupSet.GetAllocatedSize() )
68   Операция — ;
69   Вызывает LookupSet.Add( NewEntry )
70   Фрагмент с неоднозначным синтаксисом — STAT( uint32 NewMemUsage = LookupSet.GetAllocatedSize() )
70   Операция — ;
71   Вызывает INC_MEMORY_STAT_BY( STAT_SlateFontMeasureCacheMemory, NewMemUsage - CurrentMemUsage )
73 Иначе
76   Объявляет — FCacheEntry* EntryPtr = *Entry;
79   Записывает в EntryPtr->Value значение Value
80   Вызывает checkSlow(FLookupSet::KeyFuncsType::Matches(EntryPtr->Key, Key))
82   Вызывает MarkAsRecent( EntryPtr )
```

<a id="sym-1566576"></a>

## FLRUStringCache::Empty

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 86 · function

```
void FLRUStringCache::Empty()
```

AST · строки 86–99

```
88 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateFontMeasureCacheMemory, LookupSet.GetAllocatedSize() )
90 Цикл — for( TSet<FCacheEntry*, FCaseSensitiveStringKeyFuncs >::TIterator It(LookupSet); It; ++It )
92   Объявляет — FCacheEntry* Entry = *It;
94   Операция — delete Entry
96 Вызывает LookupSet.Empty()
98 Записывает в MostRecent значение LeastRecent = nullptr
```

<a id="sym-1566577"></a>

## FLRUStringCache::FCacheEntry::FCacheEntry

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 108 · function

```
FLRUStringCache::FCacheEntry::FCacheEntry(FString InKey,const FVector2f & InValue)
```

AST · строки 108–115

```
109 Инициализирует — : Key( MoveTemp(InKey) ) , Value( InValue ) , Next( nullptr ) , Prev( nullptr )
114 Вызывает INC_MEMORY_STAT_BY( STAT_SlateFontMeasureCacheMemory, Key.GetAllocatedSize()+sizeof(Value)+sizeof(Next)+sizeof(Prev) )
```

<a id="sym-1566578"></a>

## FLRUStringCache::FCacheEntry::~FCacheEntry

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 117 · function

```
FLRUStringCache::FCacheEntry::~FCacheEntry()
```

AST · строки 117–120

```
119 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateFontMeasureCacheMemory, Key.GetAllocatedSize()+sizeof(Value)+sizeof(Next)+sizeof(Prev) )
```

<a id="sym-1566579"></a>

## FLRUStringCache::FCacheEntry::Link

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 122 · function

```
void FLRUStringCache::FCacheEntry::Link(FCacheEntry * Before)
```

AST · строки 122–130

```
124 Записывает в Next значение Before
126 Если ( Before )
128   Записывает в Before->Prev значение this
```

<a id="sym-1566580"></a>

## FLRUStringCache::FCacheEntry::Unlink

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 132 · function

```
void FLRUStringCache::FCacheEntry::Unlink()
```

AST · строки 132–146

```
134 Если ( Prev )
136   Записывает в Prev->Next значение Next
139 Если ( Next )
141   Записывает в Next->Prev значение Prev
144 Записывает в Prev значение nullptr
145 Записывает в Next значение nullptr
```

<a id="sym-1566581"></a>

## FLRUStringCache::FCaseSensitiveStringKeyFuncs::GetSetKey

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 151 · function

```
const FString & FLRUStringCache::FCaseSensitiveStringKeyFuncs::GetSetKey(const FCacheEntry * Entry)
```

Границы Ctags · строки 151–154

```
153 Возвращает Entry->Key
```

<a id="sym-1566582"></a>

## FLRUStringCache::FCaseSensitiveStringKeyFuncs::Matches

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 156 · function

```
bool FLRUStringCache::FCaseSensitiveStringKeyFuncs::Matches(const FString & A,const FStringView & B)
```

AST · строки 156–159

```
158 Возвращает FStringView(A).Equals( B, ESearchCase::CaseSensitive )
```

<a id="sym-1566583"></a>

## FLRUStringCache::FCaseSensitiveStringKeyFuncs::GetKeyHash

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 161 · function

```
uint32 FLRUStringCache::FCaseSensitiveStringKeyFuncs::GetKeyHash(FStringView Identifier)
```

AST · строки 161–164

```
163 Возвращает CityHash32(reinterpret_cast<const char*>(Identifier.GetData()), Identifier.Len() * sizeof(TCHAR))
```

<a id="sym-1566584"></a>

## FLRUStringCache::MarkAsRecent

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 173 · function

```
void FLRUStringCache::MarkAsRecent(FCacheEntry * Entry)
```

AST · строки 173–194

```
175 Вызывает checkSlow( LeastRecent && MostRecent )
179 Если ( Entry == LeastRecent && LeastRecent->Prev != nullptr )
181   Записывает в LeastRecent значение LeastRecent->Prev
185 Если ( Entry != MostRecent )
188   Вызывает Entry->Unlink()
191   Вызывает Entry->Link(MostRecent)
192   Записывает в MostRecent значение Entry
```

<a id="sym-1566585"></a>

## FLRUStringCache::Eject

Source/Runtime/SlateCore/Private/Fonts/FontCacheUtils.h, строка 199 · function

```
void FLRUStringCache::Eject()
```

AST с фрагментами · строки 199–215

```
201 Объявляет — FCacheEntry* EntryToRemove = LeastRecent;
203 Вызывает check( EntryToRemove )
204 Фрагмент с неоднозначным синтаксисом — STAT( uint32 CurrentMemUsage = LookupSet.GetAllocatedSize() )
204 Операция — ;
205 Вызывает LookupSet.Remove( EntryToRemove->Key )
206 Фрагмент с неоднозначным синтаксисом — STAT( uint32 NewMemUsage = LookupSet.GetAllocatedSize() )
206 Операция — ;
207 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateFontMeasureCacheMemory, CurrentMemUsage - NewMemUsage )
209 Записывает в LeastRecent значение LeastRecent->Prev
212 Вызывает EntryToRemove->Unlink()
214 Операция — delete EntryToRemove
```

<a id="sym-1566586"></a>

## UFontFaceInterface::UFontFaceInterface

Source/Runtime/SlateCore/Private/Fonts/FontFaceInterface.cpp, строка 7 · function

```
UFontFaceInterface::UFontFaceInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1566587"></a>

## UE::Slate::ScanlineShape

Source/Runtime/SlateCore/Private/Fonts/FontGeometryPreprocessing.cpp, строка 27 · function

```
void UE::Slate::ScanlineShape(const msdfgen::Shape & Shape,double Y,TArray<msdfgen::Scanline::Intersection> & OutIntersections)
```

AST · строки 27–44

```
29 Объявляет — double X[3];
30 Объявляет — int DY[3];
31 Вызывает OutIntersections.Reset()
32 Перебор — for (const msdfgen::Contour& Contour : Shape.contours)
34   Перебор — for (const msdfgen::EdgeHolder& Edge : Contour.edges)
36     Объявляет — int N = Edge->scanlineIntersections(X, DY, Y);
37     Цикл — for (int I = 0; I < N; ++I)
38       Объявляет — msdfgen::Scanline::Intersection Intersection = { X[I], DY[I] };
39       Вызывает OutIntersections.Add(Intersection)
43 Вызывает OutIntersections.Sort([](const msdfgen::Scanline::Intersection& A, const msdfgen::Scanline::Intersection& B) { return A.x < B.x; })
```

<a id="sym-1566588"></a>

## UE::Slate::ScanlineShape::__anon2a4b2c040102

Source/Runtime/SlateCore/Private/Fonts/FontGeometryPreprocessing.cpp, строка 43 · function

```
UE::Slate::ScanlineShape::__anon2a4b2c040102(const msdfgen::Scanline::Intersection& A, const msdfgen::Scanline::Intersection& B)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает A.x < B.x
```

<a id="sym-1566589"></a>

## UE::Slate::ScanlineEquivalence

Source/Runtime/SlateCore/Private/Fonts/FontGeometryPreprocessing.cpp, строка 46 · function

```
bool UE::Slate::ScanlineEquivalence(const msdfgen::Shape & A,const msdfgen::Shape & B)
```

AST · строки 46–87

```
48 Объявляет — constexpr double VertexYEpsilon = .0001;
49 Объявляет — TSet<double> VertY;
50 Перебор — for (const msdfgen::Contour& Contour : A.contours)
52   Перебор — for (const msdfgen::EdgeHolder& Edge : Contour.edges)
54     Вызывает VertY.Add(Edge->controlPoints()[0].y)
57 Перебор — for (const msdfgen::Contour& Contour : B.contours)
59   Перебор — for (const msdfgen::EdgeHolder& Edge : Contour.edges)
61     Вызывает VertY.Add(Edge->controlPoints()[0].y)
64 Объявляет — TArray<msdfgen::Scanline::Intersection> AIntersections, BIntersections;
65 Перебор — for (double BaseY : VertY)
67   Цикл — for (int Sign = -1; Sign <= 1; Sign += 2)
70     Объявляет — const double Y = BaseY+Sign*VertexYEpsilon;
71     Вызывает ScanlineShape(A, Y, AIntersections)
72     Вызывает ScanlineShape(B, Y, BIntersections)
73     Если (AIntersections.Num() != BIntersections.Num())
75       Возвращает false
77     Цикл — for (SIZE_T I = 0; I < AIntersections.Num(); ++I)
79       Если (AIntersections[I].direction != BIntersections[I].direction)
81         Возвращает false
86 Возвращает true
```

<a id="sym-1566590"></a>

## UE::Slate::PreprocessFontGeometry

Source/Runtime/SlateCore/Private/Fonts/FontGeometryPreprocessing.cpp, строка 89 · function

```
bool UE::Slate::PreprocessFontGeometry(FPreprocessedFontGeometry & OutPreprocessedFontGeometry,FT_Face InFreeTypeFace)
```

AST · строки 89–209

```
91 Объявляет — int StatNumFullGeometry = 0;
92 Объявляет — int StatNumWindings = 0;
93 Объявляет — int NumCorrectWindings = 0;
94 Объявляет — int NumReverseWindings = 0;
100 Объявляет — TArray<int8> GlyphWindingDirections;
101 Вызывает GlyphWindingDirections.SetNumZeroed(InFreeTypeFace->num_glyphs)
102 Цикл — for (FT_Long GlyphIndex = 0; GlyphIndex < InFreeTypeFace->num_glyphs; ++GlyphIndex)
105   Если (FT_Load_Glyph(InFreeTypeFace, GlyphIndex, FT_LOAD_NO_SCALE))
107     Переходит к следующей итерации — continue;
109   Объявляет — msdfgen::Shape MsdfgenShape;
110   Если (msdfgen::readFreetypeOutline(MsdfgenShape, &InFreeTypeFace->glyph->outline, 1))
112     Переходит к следующей итерации — continue;
114   Если (MsdfgenShape.contours.empty())
116     Переходит к следующей итерации — continue;
120   Объявляет — bool bPreprocessed = false;
121   Объявляет — bool bReversedWindings = false;
122   Объявляет — FPreprocessedGlyphGeometry PreprocessedGlyphGeometry;
123   Объявляет — FPreprocessedGlyphGeometry::FWindingFingerprint OriginalGlyphWinding(MsdfgenShape);
124   Вызывает MsdfgenShape.orientContours()
125   Объявляет — FPreprocessedGlyphGeometry::FWindingFingerprint ResolvedGlyphWinding(MsdfgenShape);
126   Если (ResolvedGlyphWinding != OriginalGlyphWinding)
128     Записывает в PreprocessedGlyphGeometry значение FPreprocessedGlyphGeometry(OriginalGlyphWinding, ResolvedGlyphWinding)
129     Объявляет — const FPreprocessedGlyphGeometryView PreprocessedGlyphGeometryView = PreprocessedGlyphGeometry.View();
131     Вызывает PreprocessedGlyphGeometryView.UpdateWindings(MsdfgenShape)
133     Если (PreprocessedGlyphGeometryView.HasAllContoursReversedWindings())
135       Записывает в bReversedWindings значение true
137     Иначе
139       Записывает в bPreprocessed значение true
140       Операция — ++StatNumWindings
145   Объявляет — FPreprocessedGlyphGeometry::FGeometryFingerprint OriginalGeometry(MsdfgenShape);
146   Вызывает msdfgen::resolveShapeGeometry(MsdfgenShape)
147   Объявляет — FPreprocessedGlyphGeometry::FGeometryFingerprint ResolvedGeometry(MsdfgenShape);
148   Если (ResolvedGeometry != OriginalGeometry)
155     Объявляет — msdfgen::Shape UnresolvedMsdfgenShape;
156     Вызывает msdfgen::readFreetypeOutline(UnresolvedMsdfgenShape, &InFreeTypeFace->glyph->outline, 1)
158     Вызывает PreprocessedGlyphGeometry.View().UpdateWindings(UnresolvedMsdfgenShape)
160     Если (!ScanlineEquivalence(MsdfgenShape, UnresolvedMsdfgenShape))
162       Вызывает msdfgen::edgeColoringInkTrap(MsdfgenShape, SdfCornerAngleThreshold)
163       Записывает в PreprocessedGlyphGeometry значение FPreprocessedGlyphGeometry(MsdfgenShape)
164       Записывает в bPreprocessed значение true
165       Операция — ++StatNumFullGeometry
169   Если (bPreprocessed)
171     Вызывает OutPreprocessedFontGeometry.AddGlyph((int32) GlyphIndex, PreprocessedGlyphGeometry.View())
173   Иначе
175     Если (bReversedWindings)
177       Операция — ++NumReverseWindings
178       Записывает в GlyphWindingDirections[GlyphIndex] значение -1
180     Иначе
182       Операция — ++NumCorrectWindings
183       Записывает в GlyphWindingDirections[GlyphIndex] значение 1
188 Объявляет — int8 AtypicalWinding = -1;
190 Если (NumReverseWindings > 2*NumCorrectWindings)
192   Вызывает OutPreprocessedFontGeometry.SetGlobalWindingReversal(true)
193   Записывает в AtypicalWinding значение 1
196 Объявляет — const FPreprocessedGlyphGeometryView GlyphWindingReversalView(FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS, 0, nullptr, nullptr, 0, 0);
197 Цикл — for (int32 GlyphIndex = 0; GlyphIndex < GlyphWindingDirections.Num(); ++GlyphIndex)
199   Если (GlyphWindingDirections[GlyphIndex] == AtypicalWinding)
201     Вызывает OutPreprocessedFontGeometry.AddGlyph(GlyphIndex, GlyphWindingReversalView)
202     Операция — ++StatNumWindings
206 Вызывает UE_LOGF(LogSlate, Log, "Preprocessed geometry for font %s is %d bytes, containing %d paths and %d windings out of %d total glyphs.", InFreeTypeFace->family_name, int(OutPreprocessedFontGeometry.GetDataSize()), StatNumFullGeometry, StatNumWindings, int(InFreeTypeFace->num_glyphs))
208 Возвращает true
```

<a id="sym-1566591"></a>

## UE::Slate::PreprocessFontGeometry

Source/Runtime/SlateCore/Private/Fonts/FontGeometryPreprocessing.h, строка 19 · prototype

```
bool UE::Slate::PreprocessFontGeometry(FPreprocessedFontGeometry & OutPreprocessedFontGeometry,FT_Face InFreeTypeFace)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566590)

Комментарий исходника

```
Produces preprocessed font geometry object for the given FreeType font face. Returns true on success.
```

<a id="sym-1566592"></a>

## FSlateFontMeasureCache::FSlateFontMeasureCache

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 17 · function

```
FSlateFontMeasureCache::FSlateFontMeasureCache(const FCompositeFont * const InCompositeFont)
```

AST · строки 17–29

```
18 Инициализирует — : MeasureCache( FontMeasureConstants::MeasureCacheSize ) #if WITH_EDITORONLY_DATA , CompositeFontHistoryRevision( INDEX_NONE )
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Если ( InCompositeFont )
26     Записывает в CompositeFontHistoryRevision значение InCompositeFont->HistoryRevision
```

<a id="sym-1566593"></a>

## FSlateFontMeasureCache::IsStale

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 33 · function

```
bool FSlateFontMeasureCache::IsStale(const FCompositeFont * const InCompositeFont) const
```

AST · строки 33–36

```
35 Возвращает CompositeFontHistoryRevision != (InCompositeFont ? InCompositeFont->HistoryRevision : INDEX_NONE)
```

<a id="sym-1566594"></a>

## FSlateFontMeasure::Create

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 48 · function

```
TSharedRef<FSlateFontMeasure> FSlateFontMeasure::Create(const TSharedRef<class FSlateFontCache> & FontCache)
```

AST · строки 48–51

```
50 Возвращает MakeShareable( new FSlateFontMeasure( FontCache ) )
```

<a id="sym-1566595"></a>

## FSlateFontMeasure::FSlateFontMeasure

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 53 · function

```
FSlateFontMeasure::FSlateFontMeasure(const TSharedRef<class FSlateFontCache> & InFontCache)
```

AST · строки 53–57

```
54 Инициализирует — : FontCache( InFontCache )
55 Пустое тело функции.
```

<a id="sym-1566596"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 59 · function

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(FStringView Text,const FSlateFontInfo & InFontInfo,float FontScale) const
```

AST · строки 59–63

```
61 Объявляет — int32 DummyLastCharacterIndex;
62 Возвращает MeasureStringInternal( Text, 0, Text.Len(), InFontInfo, false, FontScale, INDEX_NONE, ELastCharacterIndexFormat::Unused, DummyLastCharacterIndex)
```

<a id="sym-1566597"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 65 · function

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(const FText & Text,const FSlateFontInfo & InFontInfo,float FontScale) const
```

AST · строки 65–70

```
67 Объявляет — int32 DummyLastCharacterIndex;
68 Объявляет — FStringView String = Text.ToString();
69 Возвращает MeasureStringInternal( String, 0, String.Len(), InFontInfo, false, FontScale, INDEX_NONE, ELastCharacterIndexFormat::Unused, DummyLastCharacterIndex)
```

<a id="sym-1566598"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 72 · function

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,bool IncludeKerningWithPrecedingChar,float FontScale) const
```

AST · строки 72–76

```
74 Объявляет — int32 DummyLastCharacterIndex;
75 Возвращает MeasureStringInternal( Text, StartIndex, EndIndex, InFontInfo, IncludeKerningWithPrecedingChar, FontScale, INDEX_NONE, ELastCharacterIndexFormat::Unused, DummyLastCharacterIndex)
```

<a id="sym-1566599"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 78 · function

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 78–81

```
80 Возвращает FindLastWholeCharacterIndexBeforeOffset( Text, 0, Text.Len(), InFontInfo, HorizontalOffset, false, FontScale )
```

<a id="sym-1566600"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 83 · function

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 83–86

```
85 Возвращает FindLastWholeCharacterIndexBeforeOffset( Text.ToString(), InFontInfo, HorizontalOffset, FontScale )
```

<a id="sym-1566601"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 89 · function

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar,float FontScale) const
```

AST · строки 89–94

```
91 Объявляет — int32 FoundLastCharacterIndex = INDEX_NONE;
92 Вызывает MeasureStringInternal( Text, StartIndex, EndIndex, InFontInfo, IncludeKerningWithPrecedingChar, FontScale, HorizontalOffset, ELastCharacterIndexFormat::LastWholeCharacterBeforeOffset, FoundLastCharacterIndex )
93 Возвращает FoundLastCharacterIndex
```

<a id="sym-1566602"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 97 · function

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 97–100

```
99 Возвращает FindFirstWholeCharacterIndexAfterOffset( Text.ToString(), InFontInfo, HorizontalOffset, FontScale )
```

<a id="sym-1566603"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 102 · function

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 102–105

```
104 Возвращает FindFirstWholeCharacterIndexAfterOffset( Text, 0, Text.Len(), InFontInfo, HorizontalOffset, false, FontScale )
```

<a id="sym-1566604"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 107 · function

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar,float FontScale) const
```

AST · строки 107–121

```
109 Объявляет — int32 FoundLastCharacterIndex = FindCharacterIndexAtOffset( Text, StartIndex, EndIndex, InFontInfo, HorizontalOffset, IncludeKerningWithPrecedingChar, FontScale );
111 Объявляет — float TextWidth = Measure( Text, StartIndex, EndIndex, InFontInfo, IncludeKerningWithPrecedingChar, FontScale ).X;
112 Объявляет — float AvailableWidth = TextWidth - HorizontalOffset;
114 Объявляет — float RightStringWidth = Measure( Text, FoundLastCharacterIndex, EndIndex, InFontInfo, IncludeKerningWithPrecedingChar, FontScale ).X;
115 Если ( AvailableWidth < RightStringWidth )
117   Операция — ++FoundLastCharacterIndex
120 Возвращает FoundLastCharacterIndex
```

<a id="sym-1566605"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 123 · function

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 123–126

```
125 Возвращает FindCharacterIndexAtOffset( Text, 0, Text.Len(), InFontInfo, HorizontalOffset, false, FontScale )
```

<a id="sym-1566606"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 128 · function

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale) const
```

AST · строки 128–131

```
130 Возвращает FindCharacterIndexAtOffset( Text.ToString(), InFontInfo, HorizontalOffset, FontScale )
```

<a id="sym-1566607"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 133 · function

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar,float FontScale) const
```

AST · строки 133–138

```
135 Объявляет — int32 FoundLastCharacterIndex = 0;
136 Вызывает MeasureStringInternal( Text, StartIndex, EndIndex, InFontInfo, IncludeKerningWithPrecedingChar, FontScale, HorizontalOffset, ELastCharacterIndexFormat::CharacterAtOffset, FoundLastCharacterIndex )
137 Возвращает FoundLastCharacterIndex
```

<a id="sym-1566608"></a>

## FSlateFontMeasure::MeasureStringInternal

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 140 · function

```
FVector2f FSlateFontMeasure::MeasureStringInternal(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,bool IncludeKerningWithPrecedingChar,float FontScale,int32 StopAfterHorizontalOffset,ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex) const
```

AST с фрагментами · строки 140–282

```
142 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Slate_MeasureStringInternal)
143 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList( InFontInfo, FontScale );
144 Объявляет — const uint16 MaxHeight = CharacterList.GetMaxHeight();
146 Объявляет — const bool DoesStartAtBeginning = StartIndex == 0;
147 Объявляет — const bool DoesFinishAtEnd = EndIndex == Text.Len();
148 Объявляет — const int32 TextRangeLength = EndIndex - StartIndex;
149 Если ( Text.IsEmpty() || EndIndex - StartIndex <= 0 || EndIndex <= 0 || StartIndex < 0 || EndIndex <= StartIndex )
151   Возвращает FVector2f( 0.f, MaxHeight )
154 Ветка препроцессора — #if USE_MEASURE_CACHING
155   Объявляет — FMeasureCache* CurrentMeasureCache = nullptr;
157   Если ( DoesStartAtBeginning && DoesFinishAtEnd && !IncludeKerningWithPrecedingChar && TextRangeLength > 5 && StopAfterHorizontalOffset == INDEX_NONE )
159     Записывает в CurrentMeasureCache значение FindOrAddMeasureCache(InFontInfo, FontScale)
161     Если ( CurrentMeasureCache )
163       Объявляет — const FVector2f* CachedMeasurement = CurrentMeasureCache->AccessItem( Text );
164       Если ( CachedMeasurement )
166         Возвращает *CachedMeasurement
173 Объявляет — FVector2f Size(0.f,0.f);
175 Объявляет — int32 MaxLineWidth = 0;
177 Объявляет — int32 CurrentX = 0;
179 Объявляет — int32 StringSizeY = MaxHeight;
181 Объявляет — TCHAR PreviousChar = 0;
184 Если ( !DoesStartAtBeginning && IncludeKerningWithPrecedingChar )
186   Записывает в PreviousChar значение Text[ StartIndex - 1 ]
189 Объявляет — int32 FinalPosX = 0;
191 Объявляет — int32 CharIndex;
192 Цикл — for( CharIndex = StartIndex; CharIndex < EndIndex; ++CharIndex )
194   Объявляет — TCHAR CurrentChar = Text[CharIndex];
196   Объявляет — const bool IsNewline = (CurrentChar == '\n');
198   Если (IsNewline)
202     Обновляет StringSizeY операцией += с MaxHeight
204     Записывает в MaxLineWidth значение FMath::Max(CurrentX, MaxLineWidth)
206     Записывает в CurrentX значение 0
208   Иначе
211     Объявляет — const FCharacterEntry Entry = CharacterList.GetCharacter(CurrentChar, InFontInfo.FontFallback);
213     Объявляет — int32 Kerning = 0;
214     Если ( PreviousChar != 0 )
216       Записывает в Kerning значение CharacterList.GetKerning(CharacterList.GetCharacter(PreviousChar, InFontInfo.FontFallback), Entry)
219     Записывает в PreviousChar значение CurrentChar
221     Объявляет — const int32 TotalCharSpacing = Kerning + Entry.HorizontalOffset + // Width is any kerning plus how much to advance the position when drawing a new character Entry.XAdvance;
225     Обновляет CurrentX операцией += с Kerning + Entry.XAdvance
228     Если ( StopAfterHorizontalOffset != INDEX_NONE )
230       Если ( CharIndexFormat == ELastCharacterIndexFormat::CharacterAtOffset )
233         Если ( StopAfterHorizontalOffset < CurrentX - TotalCharSpacing / 2 )
236           Выходит из ближайшего цикла или switch — break;
239       Иначе
239         Если ( CharIndexFormat == ELastCharacterIndexFormat::LastWholeCharacterBeforeOffset )
241           Если ( StopAfterHorizontalOffset < CurrentX )
244             Операция — --CharIndex
245             Если ( CharIndex < StartIndex )
247               Записывает в CharIndex значение INDEX_NONE
251             Выходит из ближайшего цикла или switch — break;
259 Записывает в MaxLineWidth значение FMath::Max(CurrentX, MaxLineWidth)
261 Записывает в Size.X значение (float)MaxLineWidth
262 Записывает в Size.Y значение (float)StringSizeY
264 Если (CharIndexFormat == ELastCharacterIndexFormat::LastWholeCharacterBeforeOffset)
266   Если (CharIndex >= EndIndex)
269     Записывает в CharIndex значение EndIndex - 1
273 Записывает в OutLastCharacterIndex значение CharIndex
275 Ветка препроцессора — #if USE_MEASURE_CACHING
276   Если ( StopAfterHorizontalOffset == INDEX_NONE && CurrentMeasureCache )
278     Вызывает CurrentMeasureCache->Add( Text, Size )
281 Возвращает Size
```

<a id="sym-1566609"></a>

## FSlateFontMeasure::FindOrAddMeasureCache

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 284 · function

```
FMeasureCache * FSlateFontMeasure::FindOrAddMeasureCache(const FSlateFontInfo & InFontInfo,const float InFontScale) const
```

AST с фрагментами · строки 284–313

```
286 Ветка препроцессора — #if USE_MEASURE_CACHING
287   Объявляет — FSlateFontKey FontKey(InFontInfo, FFontOutlineSettings::NoOutline, InFontScale);
288   Объявляет — const FCompositeFont* const CompositeFont = InFontInfo.GetCompositeFont();
290   Объявляет — TSharedPtr< FSlateFontMeasureCache > FoundMeasureCache = FontToMeasureCache.FindRef( FontKey );
291   Если ( FoundMeasureCache.IsValid() )
293     Ветка препроцессора — #if WITH_EDITORONLY_DATA
295       Если ( FoundMeasureCache->IsStale( CompositeFont ) )
297         Вызывает FoundMeasureCache.Reset()
298         Вызывает FontToMeasureCache.Remove( FontKey )
300       Фрагмент с неоднозначным синтаксисом — else
303     Возвращает &FoundMeasureCache->MeasureCache
307   Записывает в FoundMeasureCache значение MakeShareable( new FSlateFontMeasureCache( CompositeFont ) )
308   Вызывает FontToMeasureCache.Add( FontKey, FoundMeasureCache )
309   Возвращает &FoundMeasureCache->MeasureCache
310   Ветка препроцессора — #else
311     Возвращает nullptr
```

<a id="sym-1566610"></a>

## FSlateFontMeasure::GetMaxCharacterHeight

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 315 · function

```
uint16 FSlateFontMeasure::GetMaxCharacterHeight(const FSlateFontInfo & InFontInfo,float FontScale) const
```

AST · строки 315–321

```
317 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList( InFontInfo, FontScale );
319 Объявляет — const uint16 MaxHeight = CharacterList.GetMaxHeight();
320 Возвращает MaxHeight
```

<a id="sym-1566611"></a>

## FSlateFontMeasure::GetKerning

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 323 · function

```
int8 FSlateFontMeasure::GetKerning(const FSlateFontInfo & InFontInfo,float FontScale,TCHAR PreviousCharacter,TCHAR CurrentCharacter) const
```

AST · строки 323–327

```
325 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList( InFontInfo, FontScale );
326 Возвращает CharacterList.GetKerning( PreviousCharacter, CurrentCharacter, InFontInfo.FontFallback )
```

<a id="sym-1566612"></a>

## FSlateFontMeasure::GetBaseline

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 329 · function

```
int16 FSlateFontMeasure::GetBaseline(const FSlateFontInfo & InFontInfo,float FontScale) const
```

AST · строки 329–333

```
331 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList( InFontInfo, FontScale );
332 Возвращает CharacterList.GetBaseline()
```

<a id="sym-1566613"></a>

## FSlateFontMeasure::FlushCache

Source/Runtime/SlateCore/Private/Fonts/FontMeasure.cpp, строка 335 · function

```
void FSlateFontMeasure::FlushCache()
```

Передаёт управление FontToMeasureCache.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает FontToMeasureCache.Empty()
```

<a id="sym-1566614"></a>

## UFontProviderInterface::UFontProviderInterface

Source/Runtime/SlateCore/Private/Fonts/FontProviderInterface.cpp, строка 7 · function

```
UFontProviderInterface::UFontProviderInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1566615"></a>

## FSlateFontAtlas::FSlateFontAtlas

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 6 · function

```
FSlateFontAtlas::FSlateFontAtlas(uint32 InWidth,uint32 InHeight,ESlateFontAtlasContentType InContentType,ESlateTextureAtlasPaddingStyle InPaddingStyle)
```

AST · строки 6–9

```
7 Инициализирует — : FSlateTextureAtlas(InWidth, InHeight, GetSlateFontAtlasContentBytesPerPixel(InContentType), InPaddingStyle, true), ContentType(InContentType)
8 Пустое тело функции.
```

<a id="sym-1566616"></a>

## FSlateFontAtlas::~FSlateFontAtlas

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 11 · function

```
FSlateFontAtlas::~FSlateFontAtlas()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1566617"></a>

## FSlateFontAtlas::GetContentType

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 15 · function

```
ESlateFontAtlasContentType FSlateFontAtlas::GetContentType() const
```

AST · строки 15–18

```
17 Возвращает ContentType
```

<a id="sym-1566618"></a>

## FSlateFontAtlas::GetAtlasDataCopy

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 20 · function

```
void FSlateFontAtlas::GetAtlasDataCopy(TArray<uint8> & OutData) const
```

Выполняет присваивание OutData из AtlasData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в OutData значение AtlasData
```

<a id="sym-1566619"></a>

## FSlateFontAtlas::AddCharacter

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 25 · function

```
const FAtlasedTextureSlot * FSlateFontAtlas::AddCharacter(const FCharacterRenderData & RenderData)
```

AST · строки 25–29

```
27 Вызывает check(RenderData.ContentType == GetContentType())
28 Возвращает AddTexture( RenderData.SizeX, RenderData.SizeY, RenderData.RawPixels )
```

<a id="sym-1566620"></a>

## FSlateFontAtlas::BeginDeferredAddCharacter

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 31 · function

```
bool FSlateFontAtlas::BeginDeferredAddCharacter(const int16 InWidth,const int16 InHeight,FDeferredCharacterRenderData & OutCharInfo)
```

AST · строки 31–45

```
33 Если (InWidth > 0 && InHeight > 0)
35   Если (const FAtlasedTextureSlot* NewSlot = FindSlotForTexture(InWidth, InHeight))
37     Записывает в OutCharInfo.StartU значение NewSlot->X + NewSlot->Padding
38     Записывает в OutCharInfo.StartV значение NewSlot->Y + NewSlot->Padding
39     Записывает в OutCharInfo.USize значение NewSlot->Width - 2 * NewSlot->Padding
40     Записывает в OutCharInfo.VSize значение NewSlot->Height - 2 * NewSlot->Padding
41     Возвращает true
44 Возвращает false
```

<a id="sym-1566621"></a>

## FSlateFontAtlas::EndDeferredAddCharacter

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 47 · function

```
void FSlateFontAtlas::EndDeferredAddCharacter(const FDeferredCharacterRenderData & CharInfo)
```

AST · строки 47–60

```
49 Объявляет — const uint32 Padding = (PaddingStyle == ESlateTextureAtlasPaddingStyle::NoPadding) ? 0 : 1;
50 Если (CharInfo.USize > 0 && CharInfo.VSize > 0 && CharInfo.StartU >= (int16)Padding && CharInfo.StartV >= (int16)Padding && CharInfo.RawPixels.Num() == GetSlateFontAtlasContentBytesPerPixel(ContentType) * CharInfo.USize * CharInfo.VSize)
52   Объявляет — const FAtlasedTextureSlot Subregion(CharInfo.StartU - Padding, CharInfo.StartV - Padding, CharInfo.USize + 2 * Padding, CharInfo.VSize + 2 * Padding, Padding);
57   Вызывает CopyDataIntoSlot(&Subregion, CharInfo.RawPixels)
58   Вызывает MarkTextureDirty()
```

<a id="sym-1566622"></a>

## FSlateFontAtlas::Flush

Source/Runtime/SlateCore/Private/Fonts/FontTypes.cpp, строка 62 · function

```
void FSlateFontAtlas::Flush()
```

AST · строки 62–72

```
65 Вызывает EmptyAtlasData()
68 Вызывает InitAtlasData()
70 Записывает в bNeedsUpdate значение true
71 Вызывает ConditionalUpdateTexture()
```

<a id="sym-1566623"></a>

## UE::Slate::FontUtils::IsAscentDescentOverrideEnabled

Source/Runtime/SlateCore/Private/Fonts/FontUtils.cpp, строка 11 · function

```
bool UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(const TObjectPtr<UObject const> FontObject)
```

AST · строки 11–20

```
13 Объявляет — const IFontProviderInterface* FontProvider = Cast<const IFontProviderInterface>(FontObject);
14 Если (FontProvider && FontProvider->GetCompositeFont())
16   Возвращает FontProvider->GetCompositeFont()->IsAscentDescentOverrideEnabled()
19 Возвращает true
```

<a id="sym-1566624"></a>

## UE::Slate::FontUtils::IsAscentDescentOverrideEnabled

Source/Runtime/SlateCore/Private/Fonts/FontUtils.h, строка 14 · prototype

```
bool UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(const TObjectPtr<UObject const> FontObject)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566623)

<a id="sym-1566625"></a>

## FLegacySlateFontInfoCache::FFallbackContext::ToString

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 11 · function

```
FString FLegacySlateFontInfoCache::FFallbackContext::ToString() const
```

Границы Ctags · строки 11–35

```
13 Объявляет — FString FontName;
14 Если (FontData)
16   Объявляет — const UObject* FontAsset = FontData->GetFontFaceAsset();
17   Записывает в FontName значение (FontAsset) ? FontAsset->GetPathName() : FontData->GetFontFilename()
19 Иначе
21   Записывает в FontName значение TEXT("<unknown>")
24 Объявляет — FString CharacterInfo;
25 Если (Codepoint)
27   Записывает в CharacterInfo значение FString::Printf(TEXT("%c (U+%04x)"), (TCHAR)Codepoint, (int32)Codepoint)
29 Иначе
31   Записывает в CharacterInfo значение TEXT("<unknown>")
34 Возвращает FString::Printf(TEXT("Font: '%s', Character: '%s'"), *FontName, *CharacterInfo)
```

<a id="sym-1566626"></a>

## FLegacySlateFontInfoCache::Get

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 39 · function

```
FLegacySlateFontInfoCache & FLegacySlateFontInfoCache::Get()
```

Границы Ctags · строки 39–46

```
41 Если (!Singleton.IsValid())
43   Записывает в Singleton значение MakeShareable(new FLegacySlateFontInfoCache())
45 Возвращает *Singleton
```

<a id="sym-1566627"></a>

## FLegacySlateFontInfoCache::FLegacySlateFontInfoCache

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 48 · function

```
FLegacySlateFontInfoCache::FLegacySlateFontInfoCache()
```

AST · строки 48–52

```
50 Записывает в LastResortFontPath значение FPaths::EngineContentDir() / TEXT("SlateDebug/Fonts/LastResort.ttf")
51 Записывает в bIsLastResortFontAvailable значение !FPlatformProperties::RequiresCookedData() && FPaths::FileExists(LastResortFontPath)
```

<a id="sym-1566628"></a>

## FLegacySlateFontInfoCache::GetCompositeFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 54 · function

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetCompositeFont(const FName & InLegacyFontName,const EFontHinting InLegacyFontHinting)
```

AST · строки 54–92

```
56 Если (InLegacyFontName.IsNone())
58   Возвращает nullptr
61 Объявляет — FString LegacyFontPath = InLegacyFontName.ToString();
64 Если (!FPaths::FileExists(LegacyFontPath))
67   Записывает в LegacyFontPath значение FPaths::ProjectContentDir() / InLegacyFontName.ToString()
68   Если (!FPaths::FileExists(LegacyFontPath))
70     Записывает в LegacyFontPath значение FPaths::EngineContentDir() / InLegacyFontName.ToString()
71     Если (!FPaths::FileExists(LegacyFontPath))
74       Записывает в LegacyFontPath значение InLegacyFontName.ToString()
79 Объявляет — const FLegacyFontKey LegacyFontKey(*LegacyFontPath, InLegacyFontHinting);
82 Объявляет — TSharedPtr<const FCompositeFont>* const ExistingCompositeFont = LegacyFontNameToCompositeFont.Find(LegacyFontKey);
83 Если (ExistingCompositeFont)
85   Возвращает *ExistingCompositeFont
89 Объявляет — TSharedRef<const FCompositeFont> NewCompositeFont = MakeShared<FStandaloneCompositeFont>(NAME_None, LegacyFontPath, InLegacyFontHinting, EFontLoadingPolicy::LazyLoad);
90 Вызывает LegacyFontNameToCompositeFont.Add(LegacyFontKey, NewCompositeFont)
91 Возвращает NewCompositeFont
```

<a id="sym-1566629"></a>

## FLegacySlateFontInfoCache::GetDefaultFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 94 · function

```
TSharedRef<const FCompositeFont> FLegacySlateFontInfoCache::GetDefaultFont()
```

AST · строки 94–288

```
96 Если (!DefaultFont.IsValid())
98   Операция — #define APPEND_FONT(TYPEFACE, NAME, FILENAME, HINTING) \ (TYPEFACE).AppendFont(TEXT(NAME), FPaths::EngineContentDir() / TEXT("Slate") / TEXT("Fonts") / TEXT(FILENAME), HINTING, EFontLoadingPolicy::LazyLoad)
101   Операция — #define APPEND_EDITOR_FONT(TYPEFACE, NAME, FILENAME, HINTING) \ (TYPEFACE).AppendFont(TEXT(NAME), FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate") / TEXT("Fonts") / TEXT(FILENAME), HINTING, EFontLoadingPolicy::LazyLoad)
104   Операция — #define APPEND_RANGE(SUBFONT, RANGE) \ (SUBFONT).CharacterRanges.Add(FUnicodeBlockRange::GetUnicodeBlockRange(EUnicodeBlockRange::RANGE).GetRange())
107   Объявляет — TSharedRef<FCompositeFont> MutableDefaultFont = MakeShared<FStandaloneCompositeFont>();
111   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Regular", "Roboto-Regular.ttf", EFontHinting::Default)
112   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Italic", "Roboto-Italic.ttf", EFontHinting::Default)
113   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Bold", "Roboto-Bold.ttf", EFontHinting::Default)
114   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "BoldItalic", "Roboto-BoldItalic.ttf", EFontHinting::Default)
115   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "BoldCondensed", "Roboto-BoldCondensed.ttf", EFontHinting::Default)
116   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "BoldCondensedItalic", "Roboto-BoldCondensedItalic.ttf", EFontHinting::Default)
117   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Black", "Roboto-Black.ttf", EFontHinting::Default)
118   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "BlackItalic", "Roboto-BlackItalic.ttf", EFontHinting::Default)
119   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Medium", "Roboto-Medium.ttf", EFontHinting::Default)
120   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Light", "Roboto-Light.ttf", EFontHinting::Default)
121   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "VeryLight", "Roboto-Light.ttf", EFontHinting::Auto)
122   Вызывает APPEND_FONT(MutableDefaultFont->DefaultTypeface, "Mono", "DroidSansMono.ttf", EFontHinting::Default)
127   Вызывает APPEND_FONT(MutableDefaultFont->FallbackTypeface.Typeface, "Regular", "DroidSansFallback.ttf", EFontHinting::Default)
132   Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces[MutableDefaultFont->SubTypefaces.AddDefaulted()];
133   Вызывает APPEND_RANGE(SubFont, BoxDrawing)
134   Вызывает APPEND_RANGE(SubFont, BlockElements)
135   Вызывает APPEND_RANGE(SubFont, HalfwidthAndFullwidthForms)
136   Вызывает APPEND_FONT(SubFont.Typeface, "Regular", "DroidSansFallback.ttf", EFontHinting::Default)
141   Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces[MutableDefaultFont->SubTypefaces.AddDefaulted()];
142   Вызывает APPEND_RANGE(SubFont, Arabic)
143   Вызывает APPEND_RANGE(SubFont, ArabicExtendedA)
144   Вызывает APPEND_RANGE(SubFont, ArabicMathematicalAlphabeticSymbols)
145   Вызывает APPEND_RANGE(SubFont, ArabicPresentationFormsA)
146   Вызывает APPEND_RANGE(SubFont, ArabicPresentationFormsB)
147   Вызывает APPEND_RANGE(SubFont, ArabicSupplement)
148   Вызывает APPEND_FONT(SubFont.Typeface, "Regular", "NotoNaskhArabicUI-Regular.ttf", EFontHinting::Default)
152   Если (GIsEditor)
154     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces[MutableDefaultFont->SubTypefaces.AddDefaulted()];
155     Записывает в SubFont.Cultures значение TEXT("ja")
156     Вызывает APPEND_RANGE(SubFont, CJKCompatibility)
157     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityForms)
158     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityIdeographs)
159     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityIdeographsSupplement)
160     Вызывает APPEND_RANGE(SubFont, CJKRadicalsSupplement)
161     Вызывает APPEND_RANGE(SubFont, CJKStrokes)
162     Вызывает APPEND_RANGE(SubFont, CJKSymbolsAndPunctuation)
163     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographs)
164     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionA)
165     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionB)
166     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionC)
167     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionD)
168     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionE)
169     Вызывает APPEND_RANGE(SubFont, EnclosedCJKLettersAndMonths)
170     Вызывает APPEND_RANGE(SubFont, Hiragana)
171     Вызывает APPEND_RANGE(SubFont, Katakana)
172     Вызывает APPEND_RANGE(SubFont, KatakanaPhoneticExtensions)
173     Вызывает APPEND_RANGE(SubFont, Kanbun)
174     Вызывает APPEND_RANGE(SubFont, HalfwidthAndFullwidthForms)
175     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "GenEiGothicPro-Regular.otf", EFontHinting::AutoLight)
176     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Italic", "GenEiGothicPro-Regular.otf", EFontHinting::AutoLight)
177     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Bold", "GenEiGothicPro-Bold.otf", EFontHinting::AutoLight)
178     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldItalic", "GenEiGothicPro-Bold.otf", EFontHinting::AutoLight)
179     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldCondensed", "GenEiGothicPro-SemiBold.otf", EFontHinting::AutoLight)
180     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldCondensedItalic", "GenEiGothicPro-SemiBold.otf", EFontHinting::AutoLight)
181     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Black", "GenEiGothicPro-Heavy.otf", EFontHinting::AutoLight)
182     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BlackItalic", "GenEiGothicPro-Heavy.otf", EFontHinting::AutoLight)
183     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Light", "GenEiGothicPro-Light.otf", EFontHinting::AutoLight)
184     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "VeryLight", "GenEiGothicPro-Light.otf", EFontHinting::AutoLight)
188   Если (GIsEditor)
190     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces[MutableDefaultFont->SubTypefaces.AddDefaulted()];
191     Записывает в SubFont.Cultures значение TEXT("zh-Hans")
192     Вызывает APPEND_RANGE(SubFont, CJKCompatibility)
193     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityForms)
194     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityIdeographs)
195     Вызывает APPEND_RANGE(SubFont, CJKCompatibilityIdeographsSupplement)
196     Вызывает APPEND_RANGE(SubFont, CJKRadicalsSupplement)
197     Вызывает APPEND_RANGE(SubFont, CJKStrokes)
198     Вызывает APPEND_RANGE(SubFont, CJKSymbolsAndPunctuation)
199     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographs)
200     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionA)
201     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionB)
202     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionC)
203     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionD)
204     Вызывает APPEND_RANGE(SubFont, CJKUnifiedIdeographsExtensionE)
205     Вызывает APPEND_RANGE(SubFont, EnclosedCJKLettersAndMonths)
206     Вызывает APPEND_FONT(SubFont.Typeface, "Regular", "DroidSansFallback.ttf", EFontHinting::Default)
207     Вызывает APPEND_FONT(SubFont.Typeface, "Italic", "DroidSansFallback.ttf", EFontHinting::Default)
208     Вызывает APPEND_FONT(SubFont.Typeface, "Bold", "DroidSansFallback.ttf", EFontHinting::Default)
209     Вызывает APPEND_FONT(SubFont.Typeface, "BoldItalic", "DroidSansFallback.ttf", EFontHinting::Default)
210     Вызывает APPEND_FONT(SubFont.Typeface, "BoldCondensed", "DroidSansFallback.ttf", EFontHinting::Default)
211     Вызывает APPEND_FONT(SubFont.Typeface, "BoldCondensedItalic", "DroidSansFallback.ttf", EFontHinting::Default)
212     Вызывает APPEND_FONT(SubFont.Typeface, "Black", "DroidSansFallback.ttf", EFontHinting::Default)
213     Вызывает APPEND_FONT(SubFont.Typeface, "BlackItalic", "DroidSansFallback.ttf", EFontHinting::Default)
214     Вызывает APPEND_FONT(SubFont.Typeface, "Light", "DroidSansFallback.ttf", EFontHinting::Default)
215     Вызывает APPEND_FONT(SubFont.Typeface, "VeryLight", "DroidSansFallback.ttf", EFontHinting::Default)
219   Если (GIsEditor)
221     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces[MutableDefaultFont->SubTypefaces.AddDefaulted()];
222     Записывает в SubFont.Cultures значение TEXT("ko")
223     Вызывает APPEND_RANGE(SubFont, HangulJamo)
224     Вызывает APPEND_RANGE(SubFont, HangulJamoExtendedA)
225     Вызывает APPEND_RANGE(SubFont, HangulJamoExtendedB)
226     Вызывает APPEND_RANGE(SubFont, HangulCompatibilityJamo)
227     Вызывает APPEND_RANGE(SubFont, HangulSyllables)
228     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "NanumGothic.ttf", EFontHinting::Default)
229     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Italic", "NanumGothic.ttf", EFontHinting::Default)
230     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Bold", "NanumGothicBold.ttf", EFontHinting::Default)
231     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldItalic", "NanumGothicBold.ttf", EFontHinting::Default)
232     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldCondensed", "NanumGothicBold.ttf", EFontHinting::Default)
233     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BoldCondensedItalic", "NanumGothicBold.ttf", EFontHinting::Default)
234     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Black", "NanumGothicExtraBold.ttf", EFontHinting::Default)
235     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "BlackItalic", "NanumGothicExtraBold.ttf", EFontHinting::Default)
236     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Light", "NanumGothic.ttf", EFontHinting::Default)
237     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "VeryLight", "NanumGothic.ttf", EFontHinting::Default)
241   Если (GIsEditor)
243     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces.AddDefaulted_GetRef();
244     Вызывает APPEND_RANGE(SubFont, Devanagari)
245     Вызывает APPEND_RANGE(SubFont, DevanagariExtended)
246     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "NotoSansDevanagari-Regular.ttf", EFontHinting::Default)
250   Если (GIsEditor)
252     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces.AddDefaulted_GetRef();
253     Вызывает APPEND_RANGE(SubFont, Gurmukhi)
254     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "NotoSansGurmukhi-Regular.ttf", EFontHinting::Default)
258   Если (GIsEditor)
260     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces.AddDefaulted_GetRef();
261     Вызывает APPEND_RANGE(SubFont, MathematicalAlphanumericSymbols)
262     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "NotoSansMath-Regular.ttf", EFontHinting::Default)
266   Если (GIsEditor)
268     Объявляет — FCompositeSubFont& SubFont = MutableDefaultFont->SubTypefaces.AddDefaulted_GetRef();
269     Вызывает APPEND_RANGE(SubFont, EmoticonsEmoji)
270     Вызывает APPEND_RANGE(SubFont, MiscellaneousSymbols)
271     Вызывает APPEND_RANGE(SubFont, MiscellaneousSymbolsAndArrows)
272     Вызывает APPEND_RANGE(SubFont, MiscellaneousSymbolsAndPictographs)
273     Вызывает APPEND_RANGE(SubFont, SupplementalSymbolsAndPictographs)
274     Вызывает APPEND_RANGE(SubFont, TransportAndMapSymbols)
275     Вызывает APPEND_RANGE(SubFont, Dingbats)
276     Вызывает APPEND_RANGE(SubFont, EnclosedAlphanumericSupplement)
277     Вызывает APPEND_EDITOR_FONT(SubFont.Typeface, "Regular", "NotoColorEmoji.ttf", EFontHinting::Default)
280   Операция — #undef APPEND_FONT
281   Операция — #undef APPEND_EDITOR_FONT
282   Операция — #undef APPEND_RANGE
284   Записывает в DefaultFont значение MutableDefaultFont
287 Возвращает DefaultFont.ToSharedRef()
```

<a id="sym-1566630"></a>

## FLegacySlateFontInfoCache::GetSystemFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 290 · function

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetSystemFont()
```

AST · строки 290–306

```
292 Если (!SystemFont.IsValid())
294   Объявляет — const TArray<uint8> FontBytes = FPlatformMisc::GetSystemFontBytes();
295   Если (FontBytes.Num() > 0)
297     Объявляет — const FString FontFilename = FPaths::EngineIntermediateDir() / TEXT("DefaultSystemFont.ttf");
298     Если (FFileHelper::SaveArrayToFile(FontBytes, *FontFilename))
300       Записывает в SystemFont значение MakeShared<FStandaloneCompositeFont>(NAME_None, FontFilename, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
305 Возвращает SystemFont
```

<a id="sym-1566631"></a>

## FLegacySlateFontInfoCache::IsLastResortFontAvailable

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 308 · function

```
bool FLegacySlateFontInfoCache::IsLastResortFontAvailable() const
```

AST · строки 308–311

```
310 Возвращает bIsLastResortFontAvailable
```

<a id="sym-1566632"></a>

## FLegacySlateFontInfoCache::GetLastResortFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 313 · function

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetLastResortFont()
```

AST · строки 313–325

```
316 Объявляет — FScopeLock Lock(&LastResortFontCS);
318 Если (!LastResortFont.IsValid() && bIsLastResortFontAvailable)
320   Объявляет — const FFontData& FontData = GetLastResortFontData(FFallbackContext());
321   Записывает в LastResortFont значение MakeShared<FStandaloneCompositeFont>(NAME_None, FontData.GetFontFilename(), FontData.GetHinting(), FontData.GetLoadingPolicy())
324 Возвращает LastResortFont
```

<a id="sym-1566633"></a>

## FLegacySlateFontInfoCache::GetLastResortFontData

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 327 · function

```
const FFontData & FLegacySlateFontInfoCache::GetLastResortFontData(const FFallbackContext & InContext)
```

Границы Ctags · строки 327–339

```
330 Объявляет — FScopeLock Lock(&LastResortFontDataCS);
332 Если (!LastResortFontData.IsValid())
334   Записывает в LastResortFontData значение MakeShared<FFontData>(bIsLastResortFontAvailable ? LastResortFontPath : FString(), EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
335   Вызывает UE_LOGF(LogSlate, Log, "Last resort fallback font was requested. %ls", *InContext.ToString())
338 Возвращает *LastResortFontData
```

<a id="sym-1566634"></a>

## FLegacySlateFontInfoCache::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 341 · function

```
void FLegacySlateFontInfoCache::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 341–352

```
343 Если (LocalizedFallbackFontData.IsValid())
345   Вызывает const_cast<FFontData&>(*LocalizedFallbackFontData).AddReferencedObjects(Collector)
348 Если (LastResortFontData.IsValid())
350   Вызывает const_cast<FFontData&>(*LastResortFontData).AddReferencedObjects(Collector)
```

<a id="sym-1566635"></a>

## FLegacySlateFontInfoCache::GetReferencerName

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.cpp, строка 354 · function

```
FString FLegacySlateFontInfoCache::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLegacySlateFontInfoCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает TEXT("FLegacySlateFontInfoCache")
```

<a id="sym-1566636"></a>

## FLegacySlateFontInfoCache::FFallbackContext::FFallbackContext

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 21 · prototype

```
FLegacySlateFontInfoCache::FFallbackContext::FFallbackContext()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566637"></a>

## FLegacySlateFontInfoCache::FFallbackContext::FFallbackContext

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 23 · function

```
FLegacySlateFontInfoCache::FFallbackContext::FFallbackContext(const FFontData * InFontData,const UTF32CHAR InCodepoint)
```

AST · строки 23–27

```
24 Инициализирует — : FontData(InFontData) , Codepoint(InCodepoint)
26 Пустое тело функции.
```

<a id="sym-1566638"></a>

## FLegacySlateFontInfoCache::FFallbackContext::ToString

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 29 · prototype

```
FString FLegacySlateFontInfoCache::FFallbackContext::ToString() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566625)

<a id="sym-1566639"></a>

## FLegacySlateFontInfoCache::Get

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 39 · prototype

```
FLegacySlateFontInfoCache & FLegacySlateFontInfoCache::Get()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566626)

Комментарий исходника

```
Get (or create) the singleton instance of this cache
```

<a id="sym-1566640"></a>

## FLegacySlateFontInfoCache::GetCompositeFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 44 · prototype

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetCompositeFont(const FName & InLegacyFontName,const EFontHinting InLegacyFontHinting)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566628)

Комментарий исходника

```
Get (or create) an appropriate composite font from the legacy font name
```

<a id="sym-1566641"></a>

## FLegacySlateFontInfoCache::GetDefaultFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 49 · prototype

```
TSharedRef<const FCompositeFont> FLegacySlateFontInfoCache::GetDefaultFont()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566629)

Комментарий исходника

```
Get (or create) the default font based on the current build configuration
```

<a id="sym-1566642"></a>

## FLegacySlateFontInfoCache::GetSystemFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 54 · prototype

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetSystemFont()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566630)

Комментарий исходника

```
Get (or create) the default system font
```

<a id="sym-1566643"></a>

## FLegacySlateFontInfoCache::IsLastResortFontAvailable

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 59 · prototype

```
bool FLegacySlateFontInfoCache::IsLastResortFontAvailable() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566631)

Комментарий исходника

```
Is the last resort fallback font available (not all builds have it).
```

<a id="sym-1566644"></a>

## FLegacySlateFontInfoCache::GetLastResortFont

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 64 · prototype

```
TSharedPtr<const FCompositeFont> FLegacySlateFontInfoCache::GetLastResortFont()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566632)

Комментарий исходника

```
Get (or create) the last resort fallback font
```

<a id="sym-1566645"></a>

## FLegacySlateFontInfoCache::GetLastResortFontData

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 69 · prototype

```
const FFontData & FLegacySlateFontInfoCache::GetLastResortFontData(const FFallbackContext & InContext)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566633)

Комментарий исходника

```
Get (or create) the last resort fallback font
```

<a id="sym-1566646"></a>

## FLegacySlateFontInfoCache::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 72 · prototype

```
void FLegacySlateFontInfoCache::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566634)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1566647"></a>

## FLegacySlateFontInfoCache::GetReferencerName

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 73 · prototype

```
FString FLegacySlateFontInfoCache::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566635)

<a id="sym-1566648"></a>

## FLegacySlateFontInfoCache::FLegacySlateFontInfoCache

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 76 · prototype

```
FLegacySlateFontInfoCache::FLegacySlateFontInfoCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566627)

<a id="sym-1566649"></a>

## FLegacySlateFontInfoCache::FLegacyFontKey::FLegacyFontKey

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 80 · function

```
FLegacySlateFontInfoCache::FLegacyFontKey::FLegacyFontKey()
```

AST · строки 80–84

```
81 Инициализирует — : Name() , Hinting(EFontHinting::Default)
83 Пустое тело функции.
```

<a id="sym-1566650"></a>

## FLegacySlateFontInfoCache::FLegacyFontKey::FLegacyFontKey

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 86 · function

```
FLegacySlateFontInfoCache::FLegacyFontKey::FLegacyFontKey(const FName & InName,const EFontHinting InHinting)
```

AST · строки 86–90

```
87 Инициализирует — : Name(InName) , Hinting(InHinting)
89 Пустое тело функции.
```

<a id="sym-1566651"></a>

## FLegacySlateFontInfoCache::FLegacyFontKey::operator ==

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 92 · function

```
bool FLegacySlateFontInfoCache::FLegacyFontKey::operator ==(const FLegacyFontKey & Other) const
```

AST · строки 92–95

```
94 Возвращает Name == Other.Name && Hinting == Other.Hinting
```

<a id="sym-1566652"></a>

## FLegacySlateFontInfoCache::FLegacyFontKey::operator !=

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 97 · function

```
bool FLegacySlateFontInfoCache::FLegacyFontKey::operator !=(const FLegacyFontKey & Other) const
```

AST · строки 97–100

```
99 Возвращает !(*this == Other)
```

<a id="sym-1566653"></a>

## FLegacySlateFontInfoCache::GetTypeHash

Source/Runtime/SlateCore/Private/Fonts/LegacySlateFontInfoCache.h, строка 102 · function

```
uint32 FLegacySlateFontInfoCache::GetTypeHash(const FLegacyFontKey & Key)
```

AST · строки 102–108

```
104 Объявляет — uint32 Hash = 0;
105 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Name))
106 Записывает в Hash значение HashCombine(Hash, uint32(Key.Hinting))
107 Возвращает Hash
```

<a id="sym-1566654"></a>

## UE::Slate::CompressCoordinate

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 34 · function

```
int16 UE::Slate::CompressCoordinate(double Value)
```

AST · строки 34–37

```
36 Возвращает (int16) FMath::Clamp(FMath::RoundToInt(Value), -0x8000, 0x7fff)
```

<a id="sym-1566655"></a>

## UE::Slate::DecompressCoordinate

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 39 · function

```
double UE::Slate::DecompressCoordinate(int16 CompressedValue)
```

AST · строки 39–42

```
41 Возвращает (double) CompressedValue
```

<a id="sym-1566656"></a>

## UE::Slate::DecompressPoint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 44 · function

```
msdfgen::Point2 UE::Slate::DecompressPoint(const int16 * Coordinates)
```

AST · строки 44–47

```
46 Возвращает msdfgen::Point2(DecompressCoordinate(Coordinates[0]), DecompressCoordinate(Coordinates[1]))
```

<a id="sym-1566657"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 49 · function

```
UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView(uint8 InFlags,int32 InContourCount,const uint8 * InContourDataPtr,const int16 * InCoordinateDataPtr,int32 InContourDataLength,int32 InCoordinateDataLength)
```

AST · строки 49–67

```
57 Инициализирует — : Flags(InFlags) , ContourCount(InContourCount) , ContourDataPtr(InContourDataPtr) , CoordinateDataPtr(InCoordinateDataPtr) , ContourDataLength(InContourDataLength) , CoordinateDataLength(InCoordinateDataLength)
64 Объявляет — uint8 FilteredValue = (Flags & (FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS | FPreprocessedGlyphGeometry::FLAG_CONTOUR_WINDINGS | FPreprocessedGlyphGeometry::FLAG_FULL_GEOMETRY));
65 Объявляет — bool bHasSingleBit = FilteredValue != 0 && (FilteredValue & (FilteredValue - 1)) == 0;
66 Вызывает check(FilteredValue == 0 || bHasSingleBit)
```

<a id="sym-1566658"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::UpdateGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 69 · function

```
bool UE::Slate::FPreprocessedGlyphGeometryView::UpdateGeometry(msdfgen::Shape & OutMsdfgenShape) const
```

AST · строки 69–155

```
71 Объявляет — const bool bIsFullGeometry = (Flags & FPreprocessedGlyphGeometry::FLAG_FULL_GEOMETRY);
72 Если (!bIsFullGeometry)
74   Возвращает false
77 Вызывает check(!(Flags&(FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS|FPreprocessedGlyphGeometry::FLAG_CONTOUR_WINDINGS)))
78 Записывает в OutMsdfgenShape.inverseYAxis значение (Flags&FPreprocessedGlyphGeometry::FLAG_INVERSE_Y_AXIS) != 0
79 Вызывает OutMsdfgenShape.contours.clear()
80 Вызывает OutMsdfgenShape.contours.resize(ContourCount)
81 Объявляет — const uint8* CurEdgePtr = ContourDataPtr;
82 Объявляет — const int16* CurCoordinatePtr = CoordinateDataPtr;
83 Объявляет — const uint8* const EdgeEndPtr = ContourDataPtr+ContourDataLength;
84 Объявляет — const int16* const CoordinateEndPtr = CoordinateDataPtr+CoordinateDataLength;
85 Цикл — for (int32 ContourIndex = 0; ContourIndex < ContourCount; ++ContourIndex)
87   Объявляет — const int16* const InitialContourCoordinate = CurCoordinatePtr;
88   Объявляет — msdfgen::Contour& OutContour = OutMsdfgenShape.contours[ContourIndex];
89   Объявляет — msdfgen::Point2 DummyLastPoint;
90   Объявляет — msdfgen::Point2* LastPointPtr = &DummyLastPoint;
91   Вызывает OutContour.edges.clear()
92   Объявляет — bool ContourEnd = false;
93   Цикл с условием — while (!ContourEnd)
95     Вызывает checkSlow(CurEdgePtr < EdgeEndPtr)
97     Объявляет — msdfgen::EdgeColor edgeColor = msdfgen::EdgeColor(*CurEdgePtr>>4&0x07u);
99     Выбор ветви — switch (*CurEdgePtr&0x03u)
100       Ветка 1u
102         Вызывает checkSlow(CurCoordinatePtr+2 <= CoordinateEndPtr)
104         Объявляет — msdfgen::LinearSegment* edgeSegment = new msdfgen::LinearSegment( *LastPointPtr = DecompressPoint(CurCoordinatePtr), msdfgen::Point2(), edgeColor );
109         Вызывает OutContour.addEdge(edgeSegment)
110         Записывает в LastPointPtr значение &edgeSegment->p[1]
111         Обновляет CurCoordinatePtr операцией += с 2
112         Выходит из ближайшего цикла или switch — break;
114       Ветка 2u
116         Вызывает checkSlow(CurCoordinatePtr+4 <= CoordinateEndPtr)
118         Объявляет — msdfgen::QuadraticSegment* edgeSegment = new msdfgen::QuadraticSegment( *LastPointPtr = DecompressPoint(CurCoordinatePtr), DecompressPoint(CurCoordinatePtr + 2), msdfgen::Point2(), edgeColor );
124         Вызывает OutContour.addEdge(edgeSegment)
125         Записывает в LastPointPtr значение &edgeSegment->p[2]
126         Обновляет CurCoordinatePtr операцией += с 4
127         Выходит из ближайшего цикла или switch — break;
129       Ветка 3u
131         Вызывает checkSlow(CurCoordinatePtr+6 <= CoordinateEndPtr)
133         Объявляет — msdfgen::CubicSegment* edgeSegment = new msdfgen::CubicSegment( *LastPointPtr = DecompressPoint(CurCoordinatePtr), DecompressPoint(CurCoordinatePtr + 2), DecompressPoint(CurCoordinatePtr + 4), msdfgen::Point2(), edgeColor );
140         Вызывает OutContour.addEdge(edgeSegment)
141         Записывает в LastPointPtr значение &edgeSegment->p[3]
142         Обновляет CurCoordinatePtr операцией += с 6
143         Выходит из ближайшего цикла или switch — break;
146     Записывает в ContourEnd значение (*CurEdgePtr&FPreprocessedGlyphGeometry::FLAG_CONTOUR_END) != 0
147     Операция — ++CurEdgePtr
149   Если (InitialContourCoordinate < CurCoordinatePtr)
151     Записывает в *LastPointPtr значение DecompressPoint(InitialContourCoordinate)
154 Возвращает CurEdgePtr == EdgeEndPtr && CurCoordinatePtr == CoordinateEndPtr
```

<a id="sym-1566659"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::UpdateWindings

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 157 · function

```
bool UE::Slate::FPreprocessedGlyphGeometryView::UpdateWindings(msdfgen::Shape & InOutMsdfgenShape) const
```

AST · строки 157–190

```
159 Если (Flags&FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS)
161   Вызывает check(!(Flags&(FPreprocessedGlyphGeometry::FLAG_CONTOUR_WINDINGS|FPreprocessedGlyphGeometry::FLAG_FULL_GEOMETRY)))
162   Перебор — for (msdfgen::Contour& Contour : InOutMsdfgenShape.contours)
164     Вызывает Contour.reverse()
166   Возвращает true
168 Если (!((Flags&FPreprocessedGlyphGeometry::FLAG_CONTOUR_WINDINGS) && InOutMsdfgenShape.contours.size() == ContourCount))
170   Возвращает false
172 Вызывает check(!(Flags&(FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS|FPreprocessedGlyphGeometry::FLAG_FULL_GEOMETRY)))
173 Вызывает check(ContourDataLength == (ContourCount+7)/8)
174 Объявляет — int32 ContourIndex = 0;
175 Объявляет — const uint8* CurContourBits = ContourDataPtr;
176 Объявляет — const uint8* const ContourBitsEnd = ContourDataPtr+ContourDataLength;
177 Цикл с условием — while (ContourIndex < ContourCount && CurContourBits < ContourBitsEnd)
179   Цикл — for (int32 Bit = 0; Bit < 8 && ContourIndex < ContourCount; ++Bit, ++ContourIndex)
181     Если (*CurContourBits&1u<<Bit)
183       Вызывает InOutMsdfgenShape.contours[ContourIndex].reverse()
186   Операция — ++CurContourBits
188 Вызывает check(CurContourBits == ContourBitsEnd)
189 Возвращает ContourIndex == ContourCount
```

<a id="sym-1566660"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::HasAllContoursReversedWindings

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 192 · function

```
bool UE::Slate::FPreprocessedGlyphGeometryView::HasAllContoursReversedWindings() const
```

AST · строки 192–195

```
194 Возвращает (Flags&FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS) != 0
```

<a id="sym-1566661"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::FWindingFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 197 · function

```
UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::FWindingFingerprint(const msdfgen::Shape & MsdfgenShape)
```

Границы Ctags · строки 197–216

```
199 Вызывает Contours.Reserve(MsdfgenShape.contours.size())
200 Перебор — for (const msdfgen::Contour& MsdfgenContour : MsdfgenShape.contours)
202   Если (MsdfgenContour.edges.empty())
204     Вызывает Contours.Add(FContourFingerprint())
206   Иначе
208     Вызывает Contours.Add(FContourFingerprint { (const msdfgen::EdgeSegment*) MsdfgenContour.edges.front(), MsdfgenContour.edges.front()->controlPoints()[1] } )
```

<a id="sym-1566662"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::~FWindingFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 218 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::~FWindingFingerprint()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566663"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator ==

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 220 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator ==(const FWindingFingerprint & Other) const
```

Границы Ctags · строки 220–234

```
222 Если (Contours.Num() != Other.Contours.Num())
224   Возвращает false
226 Цикл — for (int32 Index = 0; Index < Contours.Num(); ++Index)
228   Если (!(Contours[Index].FirstSegment == Other.Contours[Index].FirstSegment && Contours[Index].FirstPoint == Other.Contours[Index].FirstPoint))
230     Возвращает false
233 Возвращает true
```

<a id="sym-1566664"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator !=

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 236 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator !=(const FWindingFingerprint & Other) const
```

Границы Ctags · строки 236–239

```
238 Возвращает !operator==(Other)
```

<a id="sym-1566665"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::Diff

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 241 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::Diff(bool & OutAllDiff,TArray<uint8> & OutDiffVector,const FWindingFingerprint & A,const FWindingFingerprint & B)
```

Границы Ctags · строки 241–261

```
243 Если (A.Contours.Num() != B.Contours.Num())
245   Возвращает false
247 Записывает в OutAllDiff значение true
248 Вызывает OutDiffVector.SetNumZeroed((A.Contours.Num()+7)/8)
249 Цикл — for (int32 Index = 0; Index < A.Contours.Num(); ++Index)
251   Если (!(A.Contours[Index].FirstSegment == B.Contours[Index].FirstSegment && A.Contours[Index].FirstPoint == B.Contours[Index].FirstPoint))
253     Обновляет OutDiffVector[Index/8] операцией |= с 1u<<(Index%8)
255   Иначе
257     Записывает в OutAllDiff значение false
260 Возвращает true
```

<a id="sym-1566666"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::FGeometryFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 263 · function

```
UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::FGeometryFingerprint(const msdfgen::Shape & MsdfgenShape)
```

Границы Ctags · строки 263–291

```
265 Вызывает Contours.SetNum(MsdfgenShape.contours.size())
266 Цикл — for (size_t ContourIndex = 0; ContourIndex < MsdfgenShape.contours.size(); ++ContourIndex)
268   Перебор — for (const msdfgen::EdgeHolder& MsdfgenEdge : MsdfgenShape.contours[ContourIndex].edges)
270     Объявляет — const msdfgen::Point2 MsdfgenPoint = MsdfgenEdge->point(0);
271     Объявляет — const TPair<int32, int32> RoundedPoint( FMath::RoundToInt32(MsdfgenPoint.x), FMath::RoundToInt32(MsdfgenPoint.y) );
275     Объявляет — bool MultiContourPoint = false;
276     Цикл — for (size_t OtherContourIndex = 0; OtherContourIndex < ContourIndex; ++OtherContourIndex)
278       Если (Contours[OtherContourIndex].Contains(RoundedPoint))
280         Вызывает Contours[OtherContourIndex].Remove(RoundedPoint)
281         Записывает в MultiContourPoint значение true
282         Выходит из ближайшего цикла или switch — break;
285     Если (!MultiContourPoint)
287       Вызывает Contours[ContourIndex].Add(RoundedPoint)
```

<a id="sym-1566667"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator ==

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 293 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator ==(const FGeometryFingerprint & Other) const
```

Границы Ctags · строки 293–296

```
295 Возвращает OneWayMatch(*this, Other) && OneWayMatch(Other, *this)
```

<a id="sym-1566668"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator !=

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 298 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator !=(const FGeometryFingerprint & Other) const
```

Границы Ctags · строки 298–301

```
300 Возвращает !operator==(Other)
```

<a id="sym-1566669"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::OneWayMatch

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 303 · function

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::OneWayMatch(const FGeometryFingerprint & A,const FGeometryFingerprint & B)
```

Границы Ctags · строки 303–347

```
305 Если (A.Contours.Num() != B.Contours.Num())
307   Возвращает false
309 Объявляет — TArray<bool, TInlineAllocator<64> > UsedBContours;
310 Вызывает UsedBContours.SetNumZeroed(A.Contours.Num())
311 Перебор — for (const FContourVertices& AContour : A.Contours)
313   Объявляет — int32 MatchedBContourIndex = -1;
314   Перебор — for (const TPair<int32, int32>& AVertex : AContour)
316     Объявляет — bool bVertexMatched = false;
317     Цикл — for (int32 BContourIndex = 0; BContourIndex < B.Contours.Num(); ++BContourIndex)
319       Если (B.Contours[BContourIndex].Contains(AVertex))
321         Записывает в bVertexMatched значение true
322         Если (BContourIndex != MatchedBContourIndex)
324           Если (MatchedBContourIndex < 0)
326             Если (UsedBContours[BContourIndex])
328               Возвращает false
330             Записывает в UsedBContours[BContourIndex] значение true
331             Записывает в MatchedBContourIndex значение BContourIndex
333           Иначе
335             Возвращает false
340     Если (!bVertexMatched)
342       Возвращает false
346 Возвращает true
```

<a id="sym-1566670"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 349 · function

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry()
```

AST · строки 349–352

```
350 Инициализирует — : Flags(0u) , ContourCount(0)
352 Пустое тело функции.
```

<a id="sym-1566671"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 354 · function

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry(const FWindingFingerprint & WindingFingerprintA,const FWindingFingerprint & WindingFingerprintB)
```

AST · строки 354–372

```
355 Инициализирует — : Flags(0u) , ContourCount(0)
358 Объявляет — bool bAllDiff = false;
359 Если (FWindingFingerprint::Diff(bAllDiff, ContourData, WindingFingerprintA, WindingFingerprintB))
361   Если (bAllDiff)
363     Записывает в Flags значение FLAG_REVERSE_WINDINGS
364     Вызывает ContourData.Reset()
366   Иначе
368     Записывает в Flags значение FLAG_CONTOUR_WINDINGS
369     Записывает в ContourCount значение WindingFingerprintA.Contours.Num()
```

<a id="sym-1566672"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 374 · function

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry(const msdfgen::Shape & MsdfgenShape)
```

AST · строки 374–424

```
376 Записывает в Flags значение FLAG_FULL_GEOMETRY
377 Если (MsdfgenShape.inverseYAxis)
379   Обновляет Flags операцией |= с FLAG_INVERSE_Y_AXIS
381 Записывает в ContourCount значение (int32) MsdfgenShape.contours.size()
382 Цикл — for (int32 ContourIndex = 0; ContourIndex < ContourCount; ++ContourIndex)
384   Объявляет — const msdfgen::Contour& MsdfgenContour = MsdfgenShape.contours[ContourIndex];
385   Если (!MsdfgenContour.edges.empty())
387     Перебор — for (const msdfgen::EdgeHolder& srcEdge : MsdfgenContour.edges)
389       Объявляет — const msdfgen::Point2* const MsdfgenPoints = srcEdge->controlPoints();
390       Объявляет — uint8 EdgeFlags = (uint8) ((unsigned) srcEdge->color<<4);
391       Объявляет — int16 Coordinates[6];
392       Выбор ветви — switch (srcEdge->type())
394         Ветка (int) msdfgen::LinearSegment::EDGE_TYPE
395           Записывает в Coordinates[0] значение CompressCoordinate(MsdfgenPoints[0].x)
396           Записывает в Coordinates[1] значение CompressCoordinate(MsdfgenPoints[0].y)
397           Вызывает CoordinateData.Append(Coordinates, 2)
398           Обновляет EdgeFlags операцией |= с 1u
399           Выходит из ближайшего цикла или switch — break;
400         Ветка (int) msdfgen::QuadraticSegment::EDGE_TYPE
401           Записывает в Coordinates[0] значение CompressCoordinate(MsdfgenPoints[0].x)
402           Записывает в Coordinates[1] значение CompressCoordinate(MsdfgenPoints[0].y)
403           Записывает в Coordinates[2] значение CompressCoordinate(MsdfgenPoints[1].x)
404           Записывает в Coordinates[3] значение CompressCoordinate(MsdfgenPoints[1].y)
405           Вызывает CoordinateData.Append(Coordinates, 4)
406           Обновляет EdgeFlags операцией |= с 2u
407           Выходит из ближайшего цикла или switch — break;
408         Ветка (int) msdfgen::CubicSegment::EDGE_TYPE
409           Записывает в Coordinates[0] значение CompressCoordinate(MsdfgenPoints[0].x)
410           Записывает в Coordinates[1] значение CompressCoordinate(MsdfgenPoints[0].y)
411           Записывает в Coordinates[2] значение CompressCoordinate(MsdfgenPoints[1].x)
412           Записывает в Coordinates[3] значение CompressCoordinate(MsdfgenPoints[1].y)
413           Записывает в Coordinates[4] значение CompressCoordinate(MsdfgenPoints[2].x)
414           Записывает в Coordinates[5] значение CompressCoordinate(MsdfgenPoints[2].y)
415           Вызывает CoordinateData.Append(Coordinates, 6)
416           Обновляет EdgeFlags операцией |= с 3u
417           Выходит из ближайшего цикла или switch — break;
419       Вызывает ContourData.Add(EdgeFlags)
421     Обновляет ContourData.Last() операцией |= с FLAG_CONTOUR_END
```

<a id="sym-1566673"></a>

## UE::Slate::FPreprocessedGlyphGeometry::View

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 426 · function

```
FPreprocessedGlyphGeometryView UE::Slate::FPreprocessedGlyphGeometry::View() const
```

AST · строки 426–436

```
428 Возвращает FPreprocessedGlyphGeometryView( Flags, ContourCount, ContourData.GetData(), CoordinateData.GetData(), ContourData.Num(), CoordinateData.Num() )
```

<a id="sym-1566674"></a>

## UE::Slate::FPreprocessedFontGeometry::AddGlyph

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 438 · function

```
void UE::Slate::FPreprocessedFontGeometry::AddGlyph(const int32 GlyphIndex,const FPreprocessedGlyphGeometryView & GlyphView)
```

AST · строки 438–451

```
440 Вызывает check(GlyphView.ContourCount >= 0 && GlyphView.ContourDataLength >= 0 && GlyphView.CoordinateDataLength >= 0)
441 Объявляет — FGlyphHeader GlyphHeader = { };
442 Записывает в GlyphHeader.Flags значение GlyphView.Flags
443 Записывает в GlyphHeader.ContourCount значение GlyphView.ContourCount
444 Записывает в GlyphHeader.ContourDataStart значение ContourData.Num()
445 Записывает в GlyphHeader.ContourDataLength значение GlyphView.ContourDataLength
446 Записывает в GlyphHeader.CoordinateDataStart значение CoordinateData.Num()
447 Записывает в GlyphHeader.CoordinateDataLength значение GlyphView.CoordinateDataLength
448 Вызывает ContourData.Append(GlyphView.ContourDataPtr, GlyphView.ContourDataLength)
449 Вызывает CoordinateData.Append(GlyphView.CoordinateDataPtr, GlyphView.CoordinateDataLength)
450 Вызывает Glyphs.Add(GlyphIndex, GlyphHeader)
```

<a id="sym-1566675"></a>

## UE::Slate::FPreprocessedFontGeometry::ViewGlyph

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 453 · function

```
FPreprocessedGlyphGeometryView UE::Slate::FPreprocessedFontGeometry::ViewGlyph(const int32 GlyphIndex) const
```

AST · строки 453–479

```
455 Если (const FGlyphHeader* GlyphHeader = Glyphs.Find(GlyphIndex))
457   Объявляет — uint8 GlyphFlags = GlyphHeader->Flags;
458   Если (GlobalWindingReversal && !(GlyphFlags&~FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS&0xffu))
460     Обновляет GlyphFlags операцией ^= с FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS
462   Возвращает FPreprocessedGlyphGeometryView( GlyphFlags, GlyphHeader->ContourCount, ContourData.GetData()+GlyphHeader->ContourDataStart, CoordinateData.GetData()+GlyphHeader->CoordinateDataStart, GlyphHeader->ContourDataLength, GlyphHeader->CoordinateDataLength )
471 Возвращает FPreprocessedGlyphGeometryView( GlobalWindingReversal ? FPreprocessedGlyphGeometry::FLAG_REVERSE_WINDINGS : 0, 0, nullptr, nullptr, 0, 0 )
```

<a id="sym-1566676"></a>

## UE::Slate::FPreprocessedFontGeometry::GetAllocatedSize

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 481 · function

```
SIZE_T UE::Slate::FPreprocessedFontGeometry::GetAllocatedSize() const
```

AST · строки 481–484

```
483 Возвращает Glyphs.GetAllocatedSize() + ContourData.GetAllocatedSize() + CoordinateData.GetAllocatedSize()
```

<a id="sym-1566677"></a>

## UE::Slate::FPreprocessedFontGeometry::GetDataSize

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 486 · function

```
SIZE_T UE::Slate::FPreprocessedFontGeometry::GetDataSize() const
```

AST · строки 486–489

```
488 Возвращает sizeof(bool) + (sizeof(int32)+sizeof(FGlyphHeader)) * Glyphs.Num() + ContourData.NumBytes() + CoordinateData.NumBytes()
```

<a id="sym-1566678"></a>

## UE::Slate::operator <<

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.cpp, строка 491 · function

```
FArchive & UE::Slate::operator <<(FArchive & Ar,FPreprocessedFontGeometry & FontGeometry)
```

Границы Ctags · строки 491–498

```
493 Возвращает Ar << FontGeometry.GlobalWindingReversal << FontGeometry.Glyphs << FontGeometry.ContourData << FontGeometry.CoordinateData
```

<a id="sym-1566679"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 31 · function

```
UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView()
```

AST · строки 31–38

```
32 Инициализирует — : Flags(0) , ContourCount(0) , ContourDataPtr(nullptr) , CoordinateDataPtr(nullptr) , ContourDataLength(0) , CoordinateDataLength(0)
38 Пустое тело функции.
```

<a id="sym-1566680"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 40 · prototype

```
UE::Slate::FPreprocessedGlyphGeometryView::FPreprocessedGlyphGeometryView(uint8 InFlags,int32 InContourCount,const uint8 * InContourDataPtr,const int16 * InCoordinateDataPtr,int32 InContourDataLength,int32 InCoordinateDataLength)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566657)

<a id="sym-1566681"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::UpdateGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 50 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometryView::UpdateGeometry(SlateMsdfgen::FShape & OutMsdfgenShape) const
```

Комментарий исходника

```
If full geometry data is available, OutMsdfgenShape will be overwritten with this data. Otherwise, false is returned.
```

<a id="sym-1566682"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::UpdateWindings

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 53 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometryView::UpdateWindings(SlateMsdfgen::FShape & InOutMsdfgenShape) const
```

Комментарий исходника

```
If winding data is available and the provided MSDFgen Shape is compatible, its contours will be reversed based on this data. Otherwise, false is returned.
```

<a id="sym-1566683"></a>

## UE::Slate::FPreprocessedGlyphGeometryView::HasAllContoursReversedWindings

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 56 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometryView::HasAllContoursReversedWindings() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566660)

Комментарий исходника

```
Returns true if all contours have reversed windings.
```

<a id="sym-1566684"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::FWindingFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 100 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::FWindingFingerprint(const SlateMsdfgen::FShape & MsdfgenShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566685"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::~FWindingFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 101 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::~FWindingFingerprint()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566662)

<a id="sym-1566686"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator ==

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 103 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator ==(const FWindingFingerprint & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566663)

<a id="sym-1566687"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator !=

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 104 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::operator !=(const FWindingFingerprint & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566664)

<a id="sym-1566688"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::Diff

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 107 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FWindingFingerprint::Diff(bool & OutAllDiff,TArray<uint8> & OutDiffVector,const FWindingFingerprint & A,const FWindingFingerprint & B)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566665)

Комментарий исходника

```
Compares two fingerprints, outputs the different contours in OutDiffVector, and sets OutAllDiff to whether all are different. Returns false if the fingerprints are incompatible.
```

<a id="sym-1566689"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::FGeometryFingerprint

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 124 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::FGeometryFingerprint(const SlateMsdfgen::FShape & MsdfgenShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566690"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator ==

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 126 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator ==(const FGeometryFingerprint & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566667)

<a id="sym-1566691"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator !=

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 127 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::operator !=(const FGeometryFingerprint & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566668)

<a id="sym-1566692"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::OneWayMatch

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 133 · prototype

```
bool UE::Slate::FPreprocessedGlyphGeometry::FGeometryFingerprint::OneWayMatch(const FGeometryFingerprint & A,const FGeometryFingerprint & B)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566669)

Комментарий исходника

```
Checks that B matches A but not if A matches B.
```

<a id="sym-1566693"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 140 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566670)

<a id="sym-1566694"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 141 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry(const FWindingFingerprint & WindingFingerprintA,const FWindingFingerprint & WindingFingerprintB)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566671)

<a id="sym-1566695"></a>

## UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 142 · prototype

```
UE::Slate::FPreprocessedGlyphGeometry::FPreprocessedGlyphGeometry(const SlateMsdfgen::FShape & MsdfgenShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566696"></a>

## UE::Slate::FPreprocessedGlyphGeometry::View

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 145 · prototype

```
FPreprocessedGlyphGeometryView UE::Slate::FPreprocessedGlyphGeometry::View() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566673)

Комментарий исходника

```
Returns a FPreprocessedGlyphGeometryView object corresponding to this object.
```

<a id="sym-1566697"></a>

## UE::Slate::FPreprocessedFontGeometry::AddGlyph

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 202 · prototype

```
void UE::Slate::FPreprocessedFontGeometry::AddGlyph(const int32 GlyphIndex,const FPreprocessedGlyphGeometryView & GlyphView)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566674)

Комментарий исходника

```
Adds a single preprocessed glyph, identified by the numeric glyph index.
```

<a id="sym-1566698"></a>

## UE::Slate::FPreprocessedFontGeometry::ViewGlyph

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 210 · prototype

```
FPreprocessedGlyphGeometryView UE::Slate::FPreprocessedFontGeometry::ViewGlyph(const int32 GlyphIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566675)

Комментарий исходника

```
Returns the view of the glyph identified by the numeric glyph index.
The view is only valid until this FPreprocessedFontGeometry object is modified.
If the glyph is not present in the preprocessed data, a valid object will be returned,
indicating no preprocessing is required.
```

<a id="sym-1566699"></a>

## UE::Slate::FPreprocessedFontGeometry::SetGlobalWindingReversal

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 213 · function

```
void UE::Slate::FPreprocessedFontGeometry::SetGlobalWindingReversal(bool InGlobalWindingReversal)
```

Выполняет присваивание GlobalWindingReversal из InGlobalWindingReversal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в GlobalWindingReversal значение InGlobalWindingReversal
```

<a id="sym-1566700"></a>

## UE::Slate::FPreprocessedFontGeometry::GetAllocatedSize

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 219 · prototype

```
SIZE_T UE::Slate::FPreprocessedFontGeometry::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566676)

Комментарий исходника

```
Returns the object's total allocated size
```

<a id="sym-1566701"></a>

## UE::Slate::FPreprocessedFontGeometry::GetDataSize

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 222 · prototype

```
SIZE_T UE::Slate::FPreprocessedFontGeometry::GetDataSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566677)

Комментарий исходника

```
Returns the object's actual data size
```

<a id="sym-1566702"></a>

## UE::Slate::operator <<

Source/Runtime/SlateCore/Private/Fonts/PreprocessedFontGeometry.h, строка 246 · function

```
FArchive & UE::Slate::operator <<(FArchive & Ar,FGlyphHeader & GlyphHeader)
```

Границы Ctags · строки 246–254

```
247 Возвращает Ar << GlyphHeader.Flags << GlyphHeader.ContourCount << GlyphHeader.ContourDataStart << GlyphHeader.ContourDataLength << GlyphHeader.CoordinateDataStart << GlyphHeader.CoordinateDataLength
```

<a id="sym-1566703"></a>

## FFontOutlineSettings::Serialize

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 20 · function

```
bool FFontOutlineSettings::Serialize(FArchive & Ar)
```

AST · строки 20–26

```
22 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
25 Возвращает false
```

<a id="sym-1566704"></a>

## FFontOutlineSettings::PostSerialize

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 28 · function

```
void FFontOutlineSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 28–36

```
30 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FontOutlineDropShadowFixup)
34   Записывает в bApplyOutlineToDropShadows значение true
```

<a id="sym-1566705"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 39 · function

```
FSlateFontInfo::FSlateFontInfo()
```

AST · строки 39–50

```
40 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , CompositeFont() , TypefaceFontName() , Size(24) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , Hinting_DEPRECATED(EFontHinting::Default)
49 Пустое тело функции.
```

<a id="sym-1566706"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 53 · function

```
FSlateFontInfo::FSlateFontInfo(TSharedPtr<const FCompositeFont> InCompositeFont,const float InSize,const FName & InTypefaceFontName,const FFontOutlineSettings & InOutlineSettings)
```

AST · строки 53–70

```
54 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , OutlineSettings(InOutlineSettings) , CompositeFont(InCompositeFont) , TypefaceFontName(InTypefaceFontName) , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , Hinting_DEPRECATED(EFontHinting::Default)
65 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
66 Если (!InCompositeFont.IsValid())
68   Вызывает UE_LOGF(LogSlate, Warning, "FSlateFontInfo was constructed with a null FCompositeFont. Slate will be forced to use the fallback font path which may be slower.")
```

<a id="sym-1566707"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 73 · function

```
FSlateFontInfo::FSlateFontInfo(const UObject * InFontObject,const float InSize,const FName & InTypefaceFontName,const FFontOutlineSettings & InOutlineSettings)
```

AST · строки 73–98

```
74 Инициализирует — : FontObject(InFontObject) , FontMaterial(nullptr) , OutlineSettings(InOutlineSettings) , CompositeFont() , TypefaceFontName(InTypefaceFontName) , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , Hinting_DEPRECATED(EFontHinting::Default)
85 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
86 Если (InFontObject)
88   Объявляет — const IFontProviderInterface* FontProvider = Cast<const IFontProviderInterface>(InFontObject);
89   Если (!FontProvider || !FontProvider->GetCompositeFont())
91     Вызывает UE_LOGF(LogSlate, Verbose, "'%ls' does not provide a composite font that can be used with Slate. Slate will be forced to use the fallback font path which may be slower.", *InFontObject->GetName())
94 Иначе
96   Вызывает UE_LOGF(LogSlate, Warning, "FSlateFontInfo was constructed with a null UFont. Slate will be forced to use the fallback font path which may be slower.")
```

<a id="sym-1566708"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 101 · function

```
FSlateFontInfo::FSlateFontInfo(const FString & InFontName,float InSize,EFontHinting InHinting,const FFontOutlineSettings & InOutlineSettings)
```

AST · строки 101–120

```
102 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , OutlineSettings(InOutlineSettings) , CompositeFont() , TypefaceFontName() , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , FontName_DEPRECATED(*InFontName) , Hinting_DEPRECATED(InHinting)
114 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
119 Вызывает UpgradeLegacyFontInfo(FName(*InFontName), InHinting)
```

<a id="sym-1566709"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 123 · function

```
FSlateFontInfo::FSlateFontInfo(const FName & InFontName,float InSize,EFontHinting InHinting)
```

AST · строки 123–141

```
124 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , CompositeFont() , TypefaceFontName() , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , FontName_DEPRECATED(InFontName) , Hinting_DEPRECATED(InHinting)
135 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
140 Вызывает UpgradeLegacyFontInfo(InFontName, InHinting)
```

<a id="sym-1566710"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 144 · function

```
FSlateFontInfo::FSlateFontInfo(const ANSICHAR * InFontName,float InSize,EFontHinting InHinting)
```

AST · строки 144–162

```
145 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , CompositeFont() , TypefaceFontName() , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , FontName_DEPRECATED(InFontName) , Hinting_DEPRECATED(InHinting)
156 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
161 Вызывает UpgradeLegacyFontInfo(FName(InFontName), InHinting)
```

<a id="sym-1566711"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 165 · function

```
FSlateFontInfo::FSlateFontInfo(const WIDECHAR * InFontName,float InSize,EFontHinting InHinting)
```

AST · строки 165–183

```
166 Инициализирует — : FontObject(nullptr) , FontMaterial(nullptr) , CompositeFont() , TypefaceFontName() , Size(FMath::Clamp<float>(InSize, 0.f, std::numeric_limits<uint16>::max())) , FontFallback(EFontFallback::FF_Max) #if WITH_EDITORONLY_DATA , FontName_DEPRECATED(InFontName) , Hinting_DEPRECATED(InHinting)
177 Вызывает ensureMsgf(InSize >= 0.f && InSize <= std::numeric_limits<uint16>::max(), TEXT("The size provided is not supported by the renderer."))
182 Вызывает UpgradeLegacyFontInfo(FName(InFontName), InHinting)
```

<a id="sym-1566712"></a>

## FSlateFontInfo::HasValidFont

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 186 · function

```
bool FSlateFontInfo::HasValidFont() const
```

AST · строки 186–189

```
188 Возвращает CompositeFont.IsValid() || FontObject != nullptr
```

<a id="sym-1566713"></a>

## FSlateFontInfo::GetCompositeFont

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 192 · function

```
const FCompositeFont * FSlateFontInfo::GetCompositeFont() const
```

AST · строки 192–207

```
194 Объявляет — const IFontProviderInterface* FontProvider = Cast<const IFontProviderInterface>(FontObject);
195 Если (FontProvider)
197   Объявляет — const FCompositeFont* const ProvidedCompositeFont = FontProvider->GetCompositeFont();
198   Возвращает (ProvidedCompositeFont) ? ProvidedCompositeFont : FLegacySlateFontInfoCache::Get().GetLastResortFont().Get()
201 Если (CompositeFont.IsValid())
203   Возвращает CompositeFont.Get()
206 Возвращает FLegacySlateFontInfoCache::Get().GetLastResortFont().Get()
```

<a id="sym-1566714"></a>

## FSlateFontInfo::PostSerialize

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 211 · function

```
void FSlateFontInfo::PostSerialize(const FArchive & Ar)
```

AST · строки 211–217

```
213 Если (Ar.UEVer() < VER_UE4_SLATE_COMPOSITE_FONTS && !FontObject)
215   Вызывает UpgradeLegacyFontInfo(FontName_DEPRECATED, Hinting_DEPRECATED)
```

<a id="sym-1566715"></a>

## FSlateFontInfo::AddReferencedObjects

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 220 · function

```
void FSlateFontInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 220–225

```
222 Вызывает Collector.AddReferencedObject(FontObject)
223 Вызывает Collector.AddReferencedObject(FontMaterial)
224 Вызывает Collector.AddReferencedObject(OutlineSettings.OutlineMaterial)
```

<a id="sym-1566716"></a>

## FSlateFontInfo::UpgradeLegacyFontInfo

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 227 · function

```
void FSlateFontInfo::UpgradeLegacyFontInfo(FName LegacyFontName,EFontHinting LegacyHinting)
```

AST · строки 227–235

```
229 Объявляет — static const FName SpecialName_DefaultSystemFont("DefaultSystemFont");
232 Записывает в CompositeFont значение (LegacyFontName == SpecialName_DefaultSystemFont) ? FLegacySlateFontInfoCache::Get().GetSystemFont() : FLegacySlateFontInfoCache::Get().GetCompositeFont(LegacyFontName, LegacyHinting)
```

<a id="sym-1566717"></a>

## FSlateFontInfo::GetClampSize

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 237 · function

```
float FSlateFontInfo::GetClampSize() const
```

AST · строки 237–240

```
239 Возвращает FMath::Clamp<float>(Size, 0.f, std::numeric_limits<uint16>::max())
```

<a id="sym-1566718"></a>

## FSlateFontInfo::GetClampSkew

Source/Runtime/SlateCore/Private/Fonts/SlateFontInfo.cpp, строка 242 · function

```
float FSlateFontInfo::GetClampSkew() const
```

Возвращает результат FMath::Clamp с аргументами SkewAmount, -5.f, 5.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FMath::Clamp(SkewAmount, -5.f, 5.f)
```

<a id="sym-1566719"></a>

## SlateFontRendererUtils::AppendGlyphFlags

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 57 · function

```
void SlateFontRendererUtils::AppendGlyphFlags(const FFreeTypeFace & InFace,const FFontData & InFontData,uint32 & InOutGlyphFlags)
```

AST · строки 57–82

```
60 Обновляет InOutGlyphFlags операцией |= с FT_LOAD_COLOR
61 Если (FT_IS_SCALABLE(InFace.GetFace()))
63   Обновляет InOutGlyphFlags операцией |= с FT_LOAD_NO_BITMAP
66 Если (EnableFontAntiAliasing)
68   Выбор ветви — switch (InFontData.GetHinting())
70     Ветка EFontHinting::Auto
70       Обновляет InOutGlyphFlags операцией |= с FT_LOAD_FORCE_AUTOHINT
70       Выходит из ближайшего цикла или switch — break;
71     Ветка EFontHinting::AutoLight
71       Обновляет InOutGlyphFlags операцией |= с FT_LOAD_TARGET_LIGHT
71       Выходит из ближайшего цикла или switch — break;
72     Ветка EFontHinting::Monochrome
72       Обновляет InOutGlyphFlags операцией |= с FT_LOAD_TARGET_MONO | FT_LOAD_FORCE_AUTOHINT
72       Выходит из ближайшего цикла или switch — break;
73     Ветка EFontHinting::None
73       Обновляет InOutGlyphFlags операцией |= с FT_LOAD_NO_AUTOHINT | FT_LOAD_NO_HINTING
73       Выходит из ближайшего цикла или switch — break;
74     Ветка EFontHinting::Default
75     Ветка default
75       Обновляет InOutGlyphFlags операцией |= с FT_LOAD_TARGET_NORMAL
75       Выходит из ближайшего цикла или switch — break;
78 Иначе
80   Обновляет InOutGlyphFlags операцией |= с FT_LOAD_TARGET_MONO | FT_LOAD_FORCE_AUTOHINT
```

<a id="sym-1566720"></a>

## SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 87 · prototype

```
void SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel(const TArray<uint8> & SrcData,const int32 PixelIndex,FVector4 & OutStepColor)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1567.md#sym-1566721) · [вариант 2](symbols-1567.md#sym-1566722)

<a id="sym-1566721"></a>

## SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 90 · function

```
void SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel(const TArray<uint8> & SrcData,const int32 PixelIndex,FVector4 & OutStepColor)
```

AST · строки 90–93

```
92 Обновляет OutStepColor.X операцией += с (float)SrcData[PixelIndex]
```

<a id="sym-1566722"></a>

## SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 96 · function

```
void SlateFontRendererUtils::ResizeFontBitmap_SampleInputPixel(const TArray<uint8> & SrcData,const int32 PixelIndex,FVector4 & OutStepColor)
```

AST · строки 96–103

```
98 Объявляет — const int32 SrcDataIndex = PixelIndex * 4;
99 Обновляет OutStepColor.X операцией += с (float)SrcData[SrcDataIndex+0]
100 Обновляет OutStepColor.Y операцией += с (float)SrcData[SrcDataIndex+1]
101 Обновляет OutStepColor.Z операцией += с (float)SrcData[SrcDataIndex+2]
102 Обновляет OutStepColor.W операцией += с (float)SrcData[SrcDataIndex+3]
```

<a id="sym-1566723"></a>

## SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 106 · prototype

```
void SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel(TArray<uint8> & DstData,const int32 PixelIndex,const FVector4 & StepColor,const int32 PixelCount)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1567.md#sym-1566724) · [вариант 2](symbols-1567.md#sym-1566725)

<a id="sym-1566724"></a>

## SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 109 · function

```
void SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel(TArray<uint8> & DstData,const int32 PixelIndex,const FVector4 & StepColor,const int32 PixelCount)
```

AST · строки 109–113

```
111 Вызывает ensure(PixelCount > 0)
112 Записывает в DstData[PixelIndex] значение FMath::Clamp<uint8>((uint8)(StepColor.X / (float)PixelCount), 0, 255)
```

<a id="sym-1566725"></a>

## SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 116 · function

```
void SlateFontRendererUtils::ResizeFontBitmap_StoreAverageOutputPixel(TArray<uint8> & DstData,const int32 PixelIndex,const FVector4 & StepColor,const int32 PixelCount)
```

AST · строки 116–124

```
118 Вызывает ensure(PixelCount > 0)
119 Объявляет — const int32 DstDataIndex = PixelIndex * 4;
120 Записывает в DstData[DstDataIndex + 0] значение FMath::Clamp<uint8>((uint8)(StepColor.X / (float)PixelCount), 0, 255)
121 Записывает в DstData[DstDataIndex + 1] значение FMath::Clamp<uint8>((uint8)(StepColor.Y / (float)PixelCount), 0, 255)
122 Записывает в DstData[DstDataIndex + 2] значение FMath::Clamp<uint8>((uint8)(StepColor.Z / (float)PixelCount), 0, 255)
123 Записывает в DstData[DstDataIndex + 3] значение FMath::Clamp<uint8>((uint8)(StepColor.W / (float)PixelCount), 0, 255)
```

<a id="sym-1566726"></a>

## SlateFontRendererUtils::ResizeFontBitmap

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 128 · function

```
void SlateFontRendererUtils::ResizeFontBitmap(const int32 SrcWidth,const int32 SrcHeight,const TArray<uint8> & SrcData,const int32 DstWidth,const int32 DstHeight,TArray<uint8> & DstData)
```

AST · строки 128–185

```
130 Операция — static_assert(BytesPerPixel == 1 || BytesPerPixel == 4, "BytesPerPixel must be 1 or 4!");
132 Вызывает check(SrcData.Num() >= SrcWidth * SrcHeight * BytesPerPixel)
133 Вызывает DstData.SetNumZeroed(DstWidth * DstHeight * BytesPerPixel)
135 Объявляет — float SrcX = 0;
136 Объявляет — float SrcY = 0;
138 Объявляет — const float StepSizeX = SrcWidth / (float)DstWidth;
139 Объявляет — const float StepSizeY = SrcHeight / (float)DstHeight;
141 Цикл — for (int32 Y = 0; Y < DstHeight; ++Y)
143   Объявляет — int32 PixelPos = Y * DstWidth;
144   Записывает в SrcX значение 0.0f
146   Цикл — for (int32 X = 0; X < DstWidth; ++X)
148     Объявляет — float EndX = SrcX + StepSizeX;
149     Объявляет — float EndY = SrcY + StepSizeY;
152     Объявляет — int32 PosY = FMath::TruncToInt(SrcY + 0.5f);
153     Записывает в PosY значение FMath::Clamp<int32>(PosY, 0, (SrcHeight - 1))
155     Объявляет — int32 PosX = FMath::TruncToInt(SrcX + 0.5f);
156     Записывает в PosX значение FMath::Clamp<int32>(PosX, 0, (SrcWidth - 1))
158     Объявляет — int32 EndPosY = FMath::TruncToInt(EndY + 0.5f);
159     Записывает в EndPosY значение FMath::Clamp<int32>(EndPosY, 0, (SrcHeight - 1))
161     Объявляет — int32 EndPosX = FMath::TruncToInt(EndX + 0.5f);
162     Записывает в EndPosX значение FMath::Clamp<int32>(EndPosX, 0, (SrcWidth - 1))
164     Объявляет — int32 PixelCount = 0;
165     Объявляет — FVector4 StepColor(0, 0, 0, 0);
166     Цикл — for (int32 PixelX = PosX; PixelX <= EndPosX; ++PixelX)
168       Цикл — for (int32 PixelY = PosY; PixelY <= EndPosY; ++PixelY)
170         Объявляет — int32 StartPixel = PixelX + PixelY * SrcWidth;
171         Вызывает ResizeFontBitmap_SampleInputPixel<BytesPerPixel>(SrcData, StartPixel, StepColor)
172         Операция — ++PixelCount
177     Вызывает ResizeFontBitmap_StoreAverageOutputPixel<BytesPerPixel>(DstData, PixelPos, StepColor, PixelCount)
179     Записывает в SrcX значение EndX
180     Операция — ++PixelPos
183   Обновляет SrcY операцией += с StepSizeY
```

<a id="sym-1566727"></a>

## FSlateFontRenderer::FSlateFontRenderer

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 190 · function

```
FSlateFontRenderer::FSlateFontRenderer(const FFreeTypeLibrary * InFTLibrary,FFreeTypeCacheDirectory * InFTCacheDirectory,FCompositeFontCache * InCompositeFontCache)
```

AST · строки 190–198

```
191 Инициализирует — : FTLibrary(InFTLibrary) , FTCacheDirectory(InFTCacheDirectory) , CompositeFontCache(InCompositeFontCache)
195 Вызывает check(FTLibrary)
196 Вызывает check(FTCacheDirectory)
197 Вызывает check(CompositeFontCache)
```

<a id="sym-1566728"></a>

## FSlateFontRenderer::GetMaxHeight

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 200 · function

```
uint16 FSlateFontRenderer::GetMaxHeight(const FSlateFontInfo & InFontInfo,const float InScale) const
```

AST · строки 200–221

```
202 Ветка препроцессора — #if WITH_FREETYPE
204   Объявляет — TCHAR Char = 0;
205   Объявляет — const FFontData& FontData = CompositeFontCache->GetDefaultFontData(InFontInfo);
206   Объявляет — const FFreeTypeFaceGlyphData FaceGlyphData = GetFontFaceForCodepoint(FontData, Char, InFontInfo.FontFallback);
208   Если (FaceGlyphData.FaceAndMemory.IsValid() && FaceGlyphData.FaceAndMemory->IsFaceValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading())
210     Вызывает FreeTypeUtils::ApplySizeAndScale(FaceGlyphData.FaceAndMemory->GetFace(), InFontInfo.Size, InScale)
213     Объявляет — const float HeightAdjustment = InFontInfo.OutlineSettings.OutlineSize * InScale;
214     Возвращает static_cast<uint16>(FreeTypeUtils::Convert26Dot6ToRoundedPixel<int32>(FaceGlyphData.FaceAndMemory->GetScaledHeight(UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(InFontInfo.FontObject))) + HeightAdjustment)
217   Возвращает 0
218   Ветка препроцессора — #else
219     Возвращает 0
```

<a id="sym-1566729"></a>

## FSlateFontRenderer::GetBaseline

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 223 · function

```
int16 FSlateFontRenderer::GetBaseline(const FSlateFontInfo & InFontInfo,const float InScale) const
```

AST · строки 223–242

```
225 Ветка препроцессора — #if WITH_FREETYPE
227   Объявляет — TCHAR Char = 0;
228   Объявляет — const FFontData& FontData = CompositeFontCache->GetDefaultFontData(InFontInfo);
229   Объявляет — const FFreeTypeFaceGlyphData FaceGlyphData = GetFontFaceForCodepoint(FontData, Char, InFontInfo.FontFallback);
231   Если (FaceGlyphData.FaceAndMemory.IsValid() && FaceGlyphData.FaceAndMemory->IsFaceValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading())
233     Вызывает FreeTypeUtils::ApplySizeAndScale(FaceGlyphData.FaceAndMemory->GetFace(), InFontInfo.Size, InScale)
235     Возвращает FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FaceGlyphData.FaceAndMemory->GetDescender(UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(InFontInfo.FontObject)))
238   Возвращает 0
239   Ветка препроцессора — #else
240     Возвращает 0
```

<a id="sym-1566730"></a>

## FSlateFontRenderer::GetUnderlineMetrics

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 244 · function

```
void FSlateFontRenderer::GetUnderlineMetrics(const FSlateFontInfo & InFontInfo,const float InScale,int16 & OutUnderlinePos,int16 & OutUnderlineThickness) const
```

AST с фрагментами · строки 244–263

```
246 Ветка препроцессора — #if WITH_FREETYPE
247   Объявляет — const FFontData& FontData = CompositeFontCache->GetDefaultFontData(InFontInfo);
248   Объявляет — FT_Face FontFace = GetFontFace(FontData);
250   Если (FontFace && FT_IS_SCALABLE(FontFace))
252     Вызывает FreeTypeUtils::ApplySizeAndScale(FontFace, InFontInfo.Size, InScale)
254     Записывает в OutUnderlinePos значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FT_MulFix(FontFace->underline_position, FontFace->size->metrics.y_scale))
255     Записывает в OutUnderlineThickness значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FT_MulFix(FontFace->underline_thickness, FontFace->size->metrics.y_scale))
257   Фрагмент с неоднозначным синтаксисом — else
260 Записывает в OutUnderlinePos значение 0
261 Записывает в OutUnderlineThickness значение 0
```

<a id="sym-1566731"></a>

## FSlateFontRenderer::GetStrikeMetrics

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 265 · function

```
void FSlateFontRenderer::GetStrikeMetrics(const FSlateFontInfo & InFontInfo,const float InScale,int16 & OutStrikeLinePos,int16 & OutStrikeLineThickness) const
```

AST с фрагментами · строки 265–285

```
267 Ветка препроцессора — #if WITH_FREETYPE
268   Объявляет — const FFontData& FontData = CompositeFontCache->GetDefaultFontData(InFontInfo);
269   Объявляет — FT_Face FontFace = GetFontFace(FontData);
271   Если (FontFace && FT_IS_SCALABLE(FontFace))
273     Вызывает FreeTypeUtils::ApplySizeAndScale(FontFace, InFontInfo.Size, InScale)
276     Записывает в OutStrikeLinePos значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FT_MulFix(FT_DivFix(FT_MulFix(FreeTypeUtils::GetHeight(FontFace, FontData.GetLayoutMethod()), FontData.GetStrikeBrushHeightPercentage()), 100), FontFace->size->metrics.y_scale))
277     Записывает в OutStrikeLineThickness значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FT_MulFix(FontFace->underline_thickness, FontFace->size->metrics.y_scale))
279   Фрагмент с неоднозначным синтаксисом — else
282 Записывает в OutStrikeLinePos значение 0
283 Записывает в OutStrikeLineThickness значение 0
```

<a id="sym-1566732"></a>

## FSlateFontRenderer::HasKerning

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 287 · function

```
bool FSlateFontRenderer::HasKerning(const FFontData & InFontData) const
```

AST · строки 287–301

```
289 Ветка препроцессора — #if WITH_FREETYPE
290   Объявляет — FT_Face FontFace = GetFontFace(InFontData);
292   Если (!FontFace)
294     Возвращает false
297   Возвращает FT_HAS_KERNING(FontFace) != 0
298   Ветка препроцессора — #else
299     Возвращает false
```

<a id="sym-1566733"></a>

## FSlateFontRenderer::GetKerning

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 303 · function

```
int8 FSlateFontRenderer::GetKerning(const FFontData & InFontData,const float InSize,TCHAR First,TCHAR Second,const float InScale) const
```

AST · строки 303–328

```
305 Ветка препроцессора — #if WITH_FREETYPE
306   Объявляет — FT_Face FontFace = GetFontFace(InFontData);
310   Если (FontFace && FT_HAS_KERNING(FontFace))
312     Объявляет — const FT_UInt FirstIndex = FT_Get_Char_Index(FontFace, First);
313     Объявляет — const FT_UInt SecondIndex = FT_Get_Char_Index(FontFace, Second);
314     Объявляет — const uint32 FontRenderSize = FreeTypeUtils::ComputeFontPixelSize(InSize, InScale);
315     Объявляет — TSharedPtr<FFreeTypeKerningCache> KerningCache = GetKerningCache(InFontData, FontRenderSize);
316     Если (KerningCache)
318       Объявляет — FT_Vector KerningVector;
319       Если (KerningCache->FindOrCache(FirstIndex, SecondIndex, KerningVector))
322         Возвращает FreeTypeUtils::Convert26Dot6ToRoundedPixel<int8>(KerningVector.x)
327 Возвращает 0
```

<a id="sym-1566734"></a>

## FSlateFontRenderer::GetKerningCache

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 330 · function

```
TSharedPtr<FFreeTypeKerningCache> FSlateFontRenderer::GetKerningCache(const FFontData & InFontData,const uint32 FontRenderSize) const
```

AST · строки 330–338

```
332 Ветка препроцессора — #if WITH_FREETYPE
333   Объявляет — FT_Face FontFace = GetFontFace(InFontData);
334   Возвращает FTCacheDirectory->GetKerningCache(FontFace, FT_KERNING_DEFAULT, FontRenderSize)
335   Ветка препроцессора — #else
336     Возвращает nullptr
```

<a id="sym-1566735"></a>

## FSlateFontRenderer::CanLoadCodepoint

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 340 · function

```
bool FSlateFontRenderer::CanLoadCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel) const
```

AST · строки 340–350

```
342 Объявляет — bool bReturnVal = false;
344 Ветка препроцессора — #if WITH_FREETYPE
345   Объявляет — const FFreeTypeFaceGlyphData FaceGlyphData = GetFontFaceForCodepoint(InFontData, InCodepoint, MaxFallbackLevel);
346   Записывает в bReturnVal значение FaceGlyphData.FaceAndMemory.IsValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading() && FaceGlyphData.GlyphIndex != 0
349 Возвращает bReturnVal
```

<a id="sym-1566736"></a>

## FSlateFontRenderer::GetFontFaceForCodepoint

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 354 · function

```
FFreeTypeFaceGlyphData FSlateFontRenderer::GetFontFaceForCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel) const
```

AST · строки 354–417

```
356 Объявляет — FFreeTypeFaceGlyphData ReturnVal;
357 Объявляет — const bool bOverrideFallback = InCodepoint == SlateFontRendererUtils::InvalidSubChar;
360 Записывает в ReturnVal.FaceAndMemory значение CompositeFontCache->GetFontFace(InFontData)
362 Если (ReturnVal.FaceAndMemory.IsValid())
368   Если (ReturnVal.FaceAndMemory->IsFaceLoading())
372     Если (!GDetectAsyncLoadingFontFaces)
374       Вызывает ReturnVal.FaceAndMemory.Reset()
376     Записывает в ReturnVal.GlyphIndex значение 0
377     Записывает в ReturnVal.CharFallbackLevel значение EFontFallback::FF_NoFallback
378     Возвращает ReturnVal
380   Иначе
382     Записывает в ReturnVal.GlyphIndex значение FT_Get_Char_Index(ReturnVal.FaceAndMemory->GetFace(), InCodepoint)
383     Записывает в ReturnVal.CharFallbackLevel значение EFontFallback::FF_NoFallback
388 Если (!ReturnVal.FaceAndMemory.IsValid() || (InCodepoint != 0 && ReturnVal.GlyphIndex == 0))
390   Объявляет — const bool bCanFallback = bOverrideFallback || MaxFallbackLevel >= EFontFallback::FF_LastResortFallback;
392   Если (bCanFallback && FLegacySlateFontInfoCache::Get().IsLastResortFontAvailable())
394     Вызывает UE_LOGF(LogSlate, Warning, "Could not find Glyph Index %u with codepoint U+%x, getting last resort font data %ls", ReturnVal.GlyphIndex, InCodepoint, *InFontData.GetFontFilename())
395     Записывает в ReturnVal.FaceAndMemory значение CompositeFontCache->GetFontFace(FLegacySlateFontInfoCache::Get().GetLastResortFontData(FLegacySlateFontInfoCache::FFallbackContext(&InFontData, InCodepoint)))
397     Если (ReturnVal.FaceAndMemory.IsValid())
399       Записывает в ReturnVal.GlyphIndex значение FT_Get_Char_Index(ReturnVal.FaceAndMemory->GetFace(), InCodepoint)
401       Если (ReturnVal.GlyphIndex != 0)
403         Записывает в ReturnVal.CharFallbackLevel значение EFontFallback::FF_LastResortFallback
404         Обновляет ReturnVal.GlyphFlags операцией |= с FT_LOAD_FORCE_AUTOHINT
411 Если (InCodepoint != 0 && ReturnVal.GlyphIndex == 0)
413   Вызывает ReturnVal.FaceAndMemory.Reset()
416 Возвращает ReturnVal
```

<a id="sym-1566737"></a>

## FSlateFontRenderer::GetRenderData

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 421 · function

```
bool FSlateFontRenderer::GetRenderData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings,FCharacterRenderData & OutRenderData) const
```

AST · строки 421–463

```
423 Ветка препроцессора — #if WITH_FREETYPE
425   Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
426     Вызывает SCOPE_CYCLE_COUNTER(STAT_FreetypeRenderGlyph)
429   Объявляет — FFreeTypeFaceGlyphData FaceGlyphData;
430   Записывает в FaceGlyphData.FaceAndMemory значение InShapedGlyph.FontFaceData->FontFace.Pin()
431   Записывает в FaceGlyphData.GlyphIndex значение InShapedGlyph.GlyphIndex
432   Записывает в FaceGlyphData.GlyphFlags значение InShapedGlyph.FontFaceData->GlyphFlags
434   Если (FaceGlyphData.FaceAndMemory.IsValid())
436     Вызывает ensure(FaceGlyphData.FaceAndMemory->IsFaceValid())
438     Если (FaceGlyphData.FaceAndMemory->IsFaceValid())
440       Если (FMath::IsNearlyEqual(InShapedGlyph.FontFaceData->FontSkew, 0.f))
442         Вызывает FT_Set_Transform(FaceGlyphData.FaceAndMemory->GetFace(), nullptr, nullptr)
444       Иначе
447         Объявляет — FT_Matrix TransformMatrix;
448         Записывает в TransformMatrix.xx значение 0x10000L
449         Записывает в TransformMatrix.xy значение InShapedGlyph.FontFaceData->FontSkew * 0x10000L
450         Записывает в TransformMatrix.yx значение 0
451         Записывает в TransformMatrix.yy значение 0x10000L
452         Вызывает FT_Set_Transform(FaceGlyphData.FaceAndMemory->GetFace(), &TransformMatrix, nullptr)
454       Объявляет — FT_Error Error = FreeTypeUtils::LoadGlyph(FaceGlyphData.FaceAndMemory->GetFace(), FaceGlyphData.GlyphIndex, FaceGlyphData.GlyphFlags, InShapedGlyph.FontFaceData->FontSize, InShapedGlyph.FontFaceData->FontScale);
455       Если (Error == 0)
457         Возвращает GetRenderDataInternal(FaceGlyphData, InShapedGlyph.FontFaceData->FontScale, InOutlineSettings, OutRenderData)
462 Возвращает false
```

<a id="sym-1566738"></a>

## FRasterizerSpan::FRasterizerSpan

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 483 · function

```
FRasterizerSpan::FRasterizerSpan(int32 InX,int32 InY,int32 InWidth,uint8 InCoverage)
```

AST · строки 483–488

```
484 Инициализирует — : X(InX) , Y(InY) , Width(InWidth) , Coverage(InCoverage)
488 Пустое тело функции.
```

<a id="sym-1566739"></a>

## FRasterizerSpanList::FRasterizerSpanList

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 501 · function

```
FRasterizerSpanList::FRasterizerSpanList()
```

AST · строки 501–503

```
502 Инициализирует — : BoundingBox(ForceInit)
503 Пустое тело функции.
```

<a id="sym-1566740"></a>

## RenderOutlineRows

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 510 · function

```
void RenderOutlineRows(FT_Library Library,FT_Outline * Outline,FRasterizerSpanList & OutSpansList)
```

AST · строки 510–545

```
512 Объявляет — auto RasterizerCallback = [](const int Y, const int Count, const FT_Span* const Spans, void* const UserData) { FRasterizerSpanList& UserDataSpanList = *static_cast<FRasterizerSpanList*>(UserData); TArray<FRasterizerSpan>& UserDataSpans = UserDataSpanList.Spans; FBox2D& BoundingBox = UserDataSpanList.BoundingBox; UserDataSpans.Reserve(UserDataSpans.Num() + Count); for(int32 SpanIndex = 0; SpanIndex < Count; ++SpanIndex) { const FT_Span& Span = Spans[SpanIndex]; BoundingBox += FVector2D((float)Span.x, (float)Y); BoundingBox += FVector2D((float)(Span.x + Span.len - 1), (float)Y); UserDataSpans.Add(FRasterizerSpan(Span.x, Y, Span.len, Span.coverage)); } };
531 Объявляет — FT_Raster_Params RasterParams;
532 Вызывает FMemory::Memzero<FT_Raster_Params>(RasterParams)
533 Записывает в RasterParams.flags значение FT_RASTER_FLAG_AA | FT_RASTER_FLAG_DIRECT | FT_RASTER_FLAG_CLIP
534 Записывает в RasterParams.gray_spans значение RasterizerCallback
535 Записывает в RasterParams.user значение &OutSpansList
538 Вызывает FT_Outline_Get_CBox(Outline, &RasterParams.clip_box)
539 Записывает в RasterParams.clip_box.xMin значение RasterParams.clip_box.xMin >> 6
540 Записывает в RasterParams.clip_box.yMin значение RasterParams.clip_box.yMin >> 6
541 Записывает в RasterParams.clip_box.xMax значение (RasterParams.clip_box.xMax + 63) >> 6
542 Записывает в RasterParams.clip_box.yMax значение (RasterParams.clip_box.yMax + 63) >> 6
544 Вызывает FT_Outline_Render(Library, Outline, &RasterParams)
```

<a id="sym-1566741"></a>

## RenderOutlineRows::__anon510bca240102

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 513 · function

```
RenderOutlineRows::__anon510bca240102(const int Y, const int Count, const FT_Span* const Spans, void* const UserData)
```

Лямбда AST · строки 513–529

```
512 Захват лямбды — []
514 Объявляет — FRasterizerSpanList& UserDataSpanList = *static_cast<FRasterizerSpanList*>(UserData);
516 Объявляет — TArray<FRasterizerSpan>& UserDataSpans = UserDataSpanList.Spans;
517 Объявляет — FBox2D& BoundingBox = UserDataSpanList.BoundingBox;
519 Вызывает UserDataSpans.Reserve(UserDataSpans.Num() + Count)
520 Цикл — for(int32 SpanIndex = 0; SpanIndex < Count; ++SpanIndex)
522   Объявляет — const FT_Span& Span = Spans[SpanIndex];
524   Обновляет BoundingBox операцией += с FVector2D((float)Span.x, (float)Y)
525   Обновляет BoundingBox операцией += с FVector2D((float)(Span.x + Span.len - 1), (float)Y)
527   Вызывает UserDataSpans.Add(FRasterizerSpan(Span.x, Y, Span.len, Span.coverage))
```

<a id="sym-1566742"></a>

## FSlateFontRenderer::GetRenderDataInternal

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 547 · function

```
bool FSlateFontRenderer::GetRenderDataInternal(const FFreeTypeFaceGlyphData & InFaceGlyphData,const float InScale,const FFontOutlineSettings & InOutlineSettings,FCharacterRenderData & OutRenderData) const
```

AST · строки 547–787

```
549 Вызывает SCOPE_CYCLE_COUNTER(STAT_FreetypeRenderGlyph)
551 Объявляет — bool bIsMonochromeRendered = !EnableFontAntiAliasing;
553 Объявляет — FT_Face Face = InFaceGlyphData.FaceAndMemory->GetFace();
556 Объявляет — FT_GlyphSlot Slot = Face->glyph;
558 Объявляет — const float BitmapAtlasScale = FreeTypeUtils::GetBitmapAtlasScale(Face);
559 Объявляет — float ScaledOutlineSize = FMath::RoundToFloat(InOutlineSettings.OutlineSize * InScale);
561 Записывает в OutRenderData.ContentType значение ESlateFontAtlasContentType::Alpha
562 Записывает в OutRenderData.bSupportsOutline значение FT_IS_SCALABLE(Face)
564 Объявляет — int32 OutlineXOffset = 0;
565 Объявляет — int32 OutlineYOffset = 0;
567 Если ((ScaledOutlineSize > 0.0f || OutlineFontRenderMethod == 1) && Slot->format == FT_GLYPH_FORMAT_OUTLINE)
570   Объявляет — FRasterizerSpanList FillSpans;
571   Вызывает RenderOutlineRows(FTLibrary->GetLibrary(), &Slot->outline, FillSpans)
573   Объявляет — FRasterizerSpanList OutlineSpans;
576   Если (ScaledOutlineSize > 0)
578     Объявляет — const FT_Stroker_LineCap LineCap = InOutlineSettings.bMiteredCorners ? FT_STROKER_LINECAP_SQUARE : FT_STROKER_LINECAP_ROUND;
579     Объявляет — const FT_Stroker_LineJoin LineJoin = InOutlineSettings.bMiteredCorners ? FT_STROKER_LINEJOIN_MITER : FT_STROKER_LINEJOIN_ROUND;
580     Объявляет — const FT_Fixed MiterLimit = InOutlineSettings.bMiteredCorners ? FMath::TruncToInt(FreeTypeUtils::ConvertPixelTo16Dot16<float>(DEFAULT_MITER_LIMIT)) : 0;
582     Объявляет — FT_Stroker Stroker = nullptr;
583     Вызывает FT_Stroker_New(FTLibrary->GetLibrary(), &Stroker)
584     Вызывает FT_Stroker_Set(Stroker, FMath::TruncToInt(FreeTypeUtils::ConvertPixelTo26Dot6<float>(ScaledOutlineSize)), LineCap, LineJoin, MiterLimit)
586     Объявляет — FT_Glyph Glyph = nullptr;
587     Вызывает FT_Get_Glyph(Slot, &Glyph)
589     Объявляет — FT_Bool bInner = false;
590     Объявляет — FT_Bool bDestroy = true;
591     Вызывает FT_Glyph_StrokeBorder(&Glyph, Stroker, bInner, bDestroy)
593     Объявляет — FT_Outline* Outline = &reinterpret_cast<FT_OutlineGlyph>(Glyph)->outline;
595     Вызывает RenderOutlineRows(FTLibrary->GetLibrary(), Outline, OutlineSpans)
597     Вызывает FT_Stroker_Done(Stroker)
598     Вызывает FT_Done_Glyph(Glyph)
601   Объявляет — const FBox2D BoundingBox = FillSpans.BoundingBox + OutlineSpans.BoundingBox;
603   Объявляет — FVector2D Size = BoundingBox.GetSize();
606   Объявляет — const int32 Width = FMath::TruncToInt(Size.X)+1;
607   Объявляет — const int32 Height = FMath::TruncToInt(Size.Y)+1;
608   Вызывает ensure(Width <= std::numeric_limits<int16>::max())
609   Вызывает ensure(Height <= std::numeric_limits<int16>::max())
610   Записывает в OutRenderData.SizeX значение (int16)Width
611   Записывает в OutRenderData.SizeY значение (int16)Height
613   Вызывает OutRenderData.RawPixels.Reset()
614   Вызывает OutRenderData.RawPixels.AddZeroed(Width*Height)
616   Объявляет — const int32 XMin = FMath::TruncToInt(BoundingBox.Min.X);
617   Объявляет — const int32 YMin = FMath::TruncToInt(BoundingBox.Min.Y);
618   Записывает в OutlineXOffset значение FMath::RoundToInt32(BoundingBox.Min.X-FillSpans.BoundingBox.Min.X)
619   Записывает в OutlineYOffset значение FMath::RoundToInt32(BoundingBox.Max.Y-FillSpans.BoundingBox.Max.Y)
624   Объявляет — const TArray<FRasterizerSpan>& FirstSpanList = OutlineSpans.Spans;
626   Перебор — for(const FRasterizerSpan& Span : FirstSpanList)
628     Цикл — for(int32 W = 0; W < Span.Width; ++W)
630       Записывает в OutRenderData.RawPixels[((int32)((Height - 1 - (Span.Y - YMin)) * Width + Span.X - XMin + W))] значение Span.Coverage
638   Объявляет — const TArray<FRasterizerSpan>& SecondSpanList = FillSpans.Spans;
640   Если (ScaledOutlineSize > 0)
642     Перебор — for (const FRasterizerSpan& Span : SecondSpanList)
644       Цикл — for (int32 W = 0; W < Span.Width; ++W)
646         Объявляет — uint8& Src = OutRenderData.RawPixels[((int32)((Height - 1 - (Span.Y - YMin)) * Width + Span.X - XMin + W))];
648         Если (InOutlineSettings.bSeparateFillAlpha)
651           Записывает в Src значение Span.Coverage ? FMath::Abs<uint8>(Src - Span.Coverage) : 0
653         Иначе
656           Записывает в Src значение Span.Coverage == 255 ? Span.Coverage : Src
661   Иначе
663     Перебор — for (const FRasterizerSpan& Span : SecondSpanList)
665       Цикл — for (int32 w = 0; w < Span.Width; ++w)
667         Записывает в OutRenderData.RawPixels[((int32)((Height - 1 - (Span.Y - YMin)) * Width + Span.X - XMin + w))] значение Span.Coverage
674   Объявляет — FT_Error Error = FT_Render_Glyph(Slot, bIsMonochromeRendered ? FT_RENDER_MODE_MONO : FT_RENDER_MODE_NORMAL);
675   Если (Error != 0)
677     Вызывает UE_LOGF(LogSlate, Warning, "FreeType error %x while trying to render glyph index %u from face %ls %ls (from outline path)", Error, Slot->glyph_index, UTF8_TO_TCHAR(Face->family_name), UTF8_TO_TCHAR(Face->style_name))
678     Возвращает false
681 Иначе
684   Объявляет — FT_Error Error = FT_Render_Glyph(Slot, bIsMonochromeRendered ? FT_RENDER_MODE_MONO : FT_RENDER_MODE_NORMAL);
685   Если (Error != 0)
687     Вызывает UE_LOGF(LogSlate, Warning, "FreeType error %x while trying to render glyph index %u from face %ls %ls (from standard path)", Error, Slot->glyph_index, UTF8_TO_TCHAR(Face->family_name), UTF8_TO_TCHAR(Face->style_name))
688     Возвращает false
691   Объявляет — FT_Bitmap* Bitmap = nullptr;
692   Объявляет — FT_Bitmap TmpBitmap;
694   Если (Slot->bitmap.pixel_mode == FT_PIXEL_MODE_BGRA)
696     Записывает в OutRenderData.ContentType значение ESlateFontAtlasContentType::Color
697     Записывает в Bitmap значение &Slot->bitmap
699   Иначе
699     Если (Slot->bitmap.pixel_mode != FT_PIXEL_MODE_GRAY)
702       Вызывает FT_Bitmap_New(&TmpBitmap)
703       Вызывает FT_Bitmap_Convert(FTLibrary->GetLibrary(), &Slot->bitmap, &TmpBitmap, 4)
704       Записывает в Bitmap значение &TmpBitmap
706     Иначе
708       Записывает в Bitmap значение &Slot->bitmap
711   Вызывает check(Bitmap && ((Bitmap->pixel_mode == FT_PIXEL_MODE_GRAY && OutRenderData.ContentType == ESlateFontAtlasContentType::Alpha) || (Slot->bitmap.pixel_mode == FT_PIXEL_MODE_BGRA && OutRenderData.ContentType == ESlateFontAtlasContentType::Color)))
713   Объявляет — const uint32 BytesPerPixel = GetSlateFontAtlasContentBytesPerPixel(OutRenderData.ContentType);
714   Вызывает OutRenderData.RawPixels.Reset()
715   Вызывает OutRenderData.RawPixels.AddUninitialized(Bitmap->rows * Bitmap->width * BytesPerPixel)
718   Если (OutRenderData.RawPixels.Num())
721     Цикл — for(uint32 Row = 0; Row < (uint32)Bitmap->rows; ++Row)
724       Вызывает FMemory::Memcpy(&OutRenderData.RawPixels[Row*Bitmap->width*BytesPerPixel], &Bitmap->buffer[Row*Bitmap->pitch], Bitmap->width*BytesPerPixel)
728     Если (OutRenderData.ContentType == ESlateFontAtlasContentType::Alpha && Bitmap->num_grays != 256)
730       Объявляет — const int32 GrayBoost = 255 / (Bitmap->num_grays - 1);
731       Перебор — for(uint8& RawPixel : OutRenderData.RawPixels)
733         Обновляет RawPixel операцией *= с GrayBoost
738   Записывает в OutRenderData.SizeX значение (int16)Bitmap->width
739   Записывает в OutRenderData.SizeY значение (int16)Bitmap->rows
741   Если (Bitmap == &TmpBitmap)
743     Вызывает FT_Bitmap_Done(FTLibrary->GetLibrary(), Bitmap)
744     Записывает в Bitmap значение nullptr
748   Если (BitmapAtlasScale < 1.0f)
750     Объявляет — const int32 ScaledWidth = FMath::TruncToInt(OutRenderData.SizeX * BitmapAtlasScale);
751     Объявляет — const int32 ScaledHeight = FMath::TruncToInt(OutRenderData.SizeY * BitmapAtlasScale);
752     Вызывает ensure(ScaledWidth <= std::numeric_limits<int16>::max())
753     Вызывает ensure(ScaledHeight <= std::numeric_limits<int16>::max())
755     Объявляет — TArray<uint8> ScaledRawPixels;
756     Если (OutRenderData.ContentType == ESlateFontAtlasContentType::Alpha)
758       Вызывает check(BytesPerPixel == 1)
759       Вызывает SlateFontRendererUtils::ResizeFontBitmap<1>(OutRenderData.SizeX, OutRenderData.SizeY, OutRenderData.RawPixels, ScaledWidth, ScaledHeight, ScaledRawPixels)
761     Иначе
763       Вызывает check(BytesPerPixel == 4)
764       Вызывает SlateFontRendererUtils::ResizeFontBitmap<4>(OutRenderData.SizeX, OutRenderData.SizeY, OutRenderData.RawPixels, ScaledWidth, ScaledHeight, ScaledRawPixels)
767     Записывает в OutRenderData.SizeX значение (int16)ScaledWidth
768     Записывает в OutRenderData.SizeY значение (int16)ScaledHeight
769     Записывает в OutRenderData.RawPixels значение MoveTemp(ScaledRawPixels)
774   Записывает в ScaledOutlineSize значение 0.0f
775   Записывает в OutlineXOffset значение 0
776   Записывает в OutlineYOffset значение 0
779 Объявляет — const int32 HorizontalOffset = FMath::RoundToInt((Slot->bitmap_left + OutlineXOffset) * BitmapAtlasScale);
780 Объявляет — const int32 VerticalOffset = FMath::TruncToInt((Slot->bitmap_top + OutlineYOffset) * BitmapAtlasScale);
781 Вызывает ensure(HorizontalOffset <= std::numeric_limits<int16>::max())
782 Вызывает ensure(VerticalOffset <= std::numeric_limits<int16>::max())
783 Записывает в OutRenderData.HorizontalOffset значение (int16)HorizontalOffset
784 Записывает в OutRenderData.VerticalOffset значение (int16)VerticalOffset
786 Возвращает true
```

<a id="sym-1566743"></a>

## FSlateFontRenderer::GetFontFace

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.cpp, строка 789 · function

```
FT_Face FSlateFontRenderer::GetFontFace(const FFontData & InFontData) const
```

AST · строки 789–793

```
791 Объявляет — TSharedPtr<FFreeTypeFace> FaceAndMemory = CompositeFontCache->GetFontFace(InFontData);
792 Возвращает (FaceAndMemory.IsValid() && !FaceAndMemory->IsFaceLoading()) ? FaceAndMemory->GetFace() : nullptr
```

<a id="sym-1566744"></a>

## FFreeTypeFaceGlyphData::FFreeTypeFaceGlyphData

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 28 · function

```
FFreeTypeFaceGlyphData::FFreeTypeFaceGlyphData()
```

AST · строки 28–34

```
29 Инициализирует — : FaceAndMemory() , GlyphIndex(0) , GlyphFlags(0) , CharFallbackLevel(EFontFallback::FF_NoFallback)
33 Пустое тело функции.
```

<a id="sym-1566745"></a>

## SlateFontRendererUtils::AppendGlyphFlags

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 46 · prototype

```
void SlateFontRendererUtils::AppendGlyphFlags(const FFreeTypeFace & InFace,const FFontData & InFontData,uint32 & InOutGlyphFlags)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566719)

Комментарий исходника

```
Append the flags needed by the given font data to the given flags variable
```

<a id="sym-1566746"></a>

## FSlateFontRenderer::FSlateFontRenderer

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 60 · prototype

```
FSlateFontRenderer::FSlateFontRenderer(const FFreeTypeLibrary * InFTLibrary,FFreeTypeCacheDirectory * InFTCacheDirectory,FCompositeFontCache * InCompositeFontCache)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566727)

<a id="sym-1566747"></a>

## FSlateFontRenderer::GetMaxHeight

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 65 · prototype

```
uint16 FSlateFontRenderer::GetMaxHeight(const FSlateFontInfo & InFontInfo,const float InScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566728)

Комментарий исходника

```
@return The global max height for any character in the default font
```

<a id="sym-1566748"></a>

## FSlateFontRenderer::GetBaseline

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 70 · prototype

```
int16 FSlateFontRenderer::GetBaseline(const FSlateFontInfo & InFontInfo,const float InScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566729)

Комментарий исходника

```
@return the baseline for any character in the default font
```

<a id="sym-1566749"></a>

## FSlateFontRenderer::GetUnderlineMetrics

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 78 · prototype

```
void FSlateFontRenderer::GetUnderlineMetrics(const FSlateFontInfo & InFontInfo,const float InScale,int16 & OutUnderlinePos,int16 & OutUnderlineThickness) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566730)

Комментарий исходника

```
Get the underline metrics used by any character in the default font

@param OutUnderlinePos		The offset from the baseline to the center of the underline bar
@param OutUnderlineThickness	The thickness of the underline bar
```

<a id="sym-1566750"></a>

## FSlateFontRenderer::GetStrikeMetrics

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 86 · prototype

```
void FSlateFontRenderer::GetStrikeMetrics(const FSlateFontInfo & InFontInfo,const float InScale,int16 & OutStrikeLinePos,int16 & OutStrikeLineThickness) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566731)

Комментарий исходника

```
Get the strike metrics used by any character in the default font

@param OutStrikeLinePos		The offset from the baseline to the center of the strike bar
@param OutStrikeLineThickness The thickness of the strike bar
```

<a id="sym-1566751"></a>

## FSlateFontRenderer::HasKerning

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 91 · prototype

```
bool FSlateFontRenderer::HasKerning(const FFontData & InFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566732)

Комментарий исходника

```
@param Whether or not the font has kerning
```

<a id="sym-1566752"></a>

## FSlateFontRenderer::GetKerning

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 103 · prototype

```
int8 FSlateFontRenderer::GetKerning(const FFontData & InFontData,const float InSize,TCHAR First,TCHAR Second,const float InScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566733)

Комментарий исходника

```
Calculates the kerning amount for a pair of characters

@param InFontData	The font that used to draw the string with the first and second characters
@param InSize		The size of the font to draw
@param First			The first character in the pair
@param Second		The second character in the pair
@param InScale		The scale at which the font is being drawn
@return The kerning amount, 0 if no kerning
```

<a id="sym-1566753"></a>

## FSlateFontRenderer::GetKerningCache

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 112 · prototype

```
TSharedPtr<FFreeTypeKerningCache> FSlateFontRenderer::GetKerningCache(const FFontData & InFontData,const uint32 InFontRenderSize) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566734)

Комментарий исходника

```
Retrieves the kerning cache object used to retrieve kerning amounts between glyphs

@param InFontData		The font that used to draw the string with the first and second characters
@param InFontRenderSize	The final size of the font to render (including scaling)
@return A pointer object referring to the kerning cache matching the given parameters, invalid/null if no kerning is performed
```

<a id="sym-1566754"></a>

## FSlateFontRenderer::CanLoadCodepoint

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 122 · prototype

```
bool FSlateFontRenderer::CanLoadCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566735)

Комментарий исходника

```
Whether or not the specified character, within the specified font, can be loaded with the specified maximum font fallback level

@param InFontData		Information about the font to load
@param InCodepoint		The codepoint being loaded
@param MaxFallbackLevel	The maximum fallback level to try for the font
@return					Whether or not the character can be loaded
```

<a id="sym-1566755"></a>

## FSlateFontRenderer::GetFontFaceForCodepoint

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 133 · prototype

```
FFreeTypeFaceGlyphData FSlateFontRenderer::GetFontFaceForCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566736)

Комментарий исходника

```
Wrapper for GetFontFace, which reverts to fallback or last resort fonts if the face could not be loaded

@param InFontData		Information about the font to load
@param InCodepoint		The codepoint being loaded (required for checking if a fallback font is needed)
@param MaxFallbackLevel	The maximum fallback level to try for the font
@return					Returns the character font face data
```

<a id="sym-1566756"></a>

## FSlateFontRenderer::GetRenderData

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 147 · prototype

```
bool FSlateFontRenderer::GetRenderData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings,FCharacterRenderData & OutRenderData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566737)

Комментарий исходника

```
Creates render data for a specific character 

@param InFontData		Raw font data to render the character with
@param InSize			The size of the font to draw
@param InOutlineSettings	Outline settings to apply when rendering the characer
@param Char				The character to render
@param OutRenderData		Will contain the created render data
@param InScale			The scale of the font
@param OutFallbackLevel	Outputs the fallback level of the font
```

<a id="sym-1566757"></a>

## FSlateFontRenderer::GetRenderDataInternal

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 154 · prototype

```
bool FSlateFontRenderer::GetRenderDataInternal(const FFreeTypeFaceGlyphData & InFaceGlyphData,const float InScale,const FFontOutlineSettings & InOutlineSettings,FCharacterRenderData & OutRenderData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566742)

Комментарий исходника

```
Internal, shared implementation of GetRenderData
```

<a id="sym-1566758"></a>

## FSlateFontRenderer::GetFontFace

Source/Runtime/SlateCore/Private/Fonts/SlateFontRenderer.h, строка 159 · prototype

```
FT_Face FSlateFontRenderer::GetFontFace(const FFontData & InFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566743)

Комментарий исходника

```
Gets or loads a FreeType font face
```

<a id="sym-1566759"></a>

## SdfUtils::FGlyphSdfMapping::WrapNonMitered

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 65 · function

```
void SdfUtils::FGlyphSdfMapping::WrapNonMitered(const msdfgen::Shape::Bounds & InMsdfgenBounds,const uint16 InUnitsPerEm,const int32 InPpem,const float InEmOuterSpread)
```

Передаёт управление Wrap с аргументами nullptr, InMsdfgenBounds, InUnitsPerEm, InPpem, InEmOuterSpread, 0.0. Сам вызов записан как отдельная инструкция.

AST · строки 65–72

```
71 Вызывает Wrap(nullptr, InMsdfgenBounds, InUnitsPerEm, InPpem, InEmOuterSpread, 0.0)
```

<a id="sym-1566760"></a>

## SdfUtils::FGlyphSdfMapping::WrapMitered

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 75 · function

```
void SdfUtils::FGlyphSdfMapping::WrapMitered(const msdfgen::Shape & MsdfgenShape,const msdfgen::Shape::Bounds & InMsdfgenBounds,const uint16 InUnitsPerEm,const int32 InPpem,const float InEmOuterSpread,const double InMiterLimit)
```

Передаёт управление Wrap с аргументами &MsdfgenShape, InMsdfgenBounds, InUnitsPerEm, InPpem, InEmOuterSpread, InMiterLimit. Сам вызов записан как отдельная инструкция.

AST · строки 75–83

```
82 Вызывает Wrap(&MsdfgenShape, InMsdfgenBounds, InUnitsPerEm, InPpem, InEmOuterSpread, InMiterLimit)
```

<a id="sym-1566761"></a>

## SdfUtils::FGlyphSdfMapping::SetSpread

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 85 · prototype

```
void SdfUtils::FGlyphSdfMapping::SetSpread(const uint16 InUnitsPerEm,const float InEmOuterSpread,const float InEmInnerSpread)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566769)

<a id="sym-1566762"></a>

## SdfUtils::FGlyphSdfMapping::GetMsdfgenTransformation

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 90 · function

```
const msdfgen::SDFTransformation & SdfUtils::FGlyphSdfMapping::GetMsdfgenTransformation() const
```

Границы Ctags · строки 90–93

```
92 Возвращает MsdfgenTransformation
```

<a id="sym-1566763"></a>

## SdfUtils::FGlyphSdfMapping::GetSdfWidth

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 95 · function

```
int32 SdfUtils::FGlyphSdfMapping::GetSdfWidth() const
```

Возвращает результат SdfBounds.Width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает SdfBounds.Width()
```

<a id="sym-1566764"></a>

## SdfUtils::FGlyphSdfMapping::GetSdfHeight

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 99 · function

```
int32 SdfUtils::FGlyphSdfMapping::GetSdfHeight() const
```

Возвращает результат SdfBounds.Height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает SdfBounds.Height()
```

<a id="sym-1566765"></a>

## SdfUtils::FGlyphSdfMapping::GetBearingX

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 104 · function

```
int32 SdfUtils::FGlyphSdfMapping::GetBearingX() const
```

AST · строки 104–107

```
106 Возвращает SdfBounds.Min.X
```

<a id="sym-1566766"></a>

## SdfUtils::FGlyphSdfMapping::GetBearingY

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 108 · function

```
int32 SdfUtils::FGlyphSdfMapping::GetBearingY() const
```

AST · строки 108–111

```
110 Возвращает SdfBounds.Max.Y
```

<a id="sym-1566767"></a>

## SdfUtils::FGlyphSdfMapping::Wrap

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 117 · prototype

```
void SdfUtils::FGlyphSdfMapping::Wrap(const msdfgen::Shape * MsdfgenShape,msdfgen::Shape::Bounds MsdfgenBounds,const uint16 InUnitsPerEm,const int32 InPpem,const float InEmOuterSpread,const double InMiterLimit)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566768)

<a id="sym-1566768"></a>

## SdfUtils::FGlyphSdfMapping::Wrap

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 126 · function

```
void SdfUtils::FGlyphSdfMapping::Wrap(const msdfgen::Shape * MsdfgenShape,msdfgen::Shape::Bounds MsdfgenBounds,const uint16 InUnitsPerEm,const int32 InPpem,const float InEmOuterSpread,const double InMiterLimit)
```

AST · строки 126–184

```
133 Объявляет — const float UnitsPerEm = static_cast<float>(InUnitsPerEm);
134 Объявляет — const float UnitScale = static_cast<float>(InPpem)/UnitsPerEm;
137 Объявляет — const float MsdfgenOuterSpread = UnitsPerEm*InEmOuterSpread;
138 Обновляет MsdfgenBounds.l операцией -= с MsdfgenOuterSpread
139 Обновляет MsdfgenBounds.b операцией -= с MsdfgenOuterSpread
140 Обновляет MsdfgenBounds.r операцией += с MsdfgenOuterSpread
141 Обновляет MsdfgenBounds.t операцией += с MsdfgenOuterSpread
144 Если (MsdfgenShape && InMiterLimit > 0)
146   Вызывает MsdfgenShape->boundMiters(MsdfgenBounds.l, MsdfgenBounds.b, MsdfgenBounds.r, MsdfgenBounds.t, MsdfgenOuterSpread, InMiterLimit, 1)
150 Обновляет MsdfgenBounds.l операцией *= с UnitScale
151 Обновляет MsdfgenBounds.b операцией *= с UnitScale
152 Обновляет MsdfgenBounds.r операцией *= с UnitScale
153 Обновляет MsdfgenBounds.t операцией *= с UnitScale
156 Обновляет MsdfgenBounds.l операцией -= с 0.5
157 Обновляет MsdfgenBounds.b операцией -= с 0.5
158 Обновляет MsdfgenBounds.r операцией += с 0.5
159 Обновляет MsdfgenBounds.t операцией += с 0.5
162 Если (MsdfgenBounds.l > MsdfgenBounds.r)
164   Записывает в MsdfgenBounds.l значение 0
165   Записывает в MsdfgenBounds.r значение 0
167 Если (MsdfgenBounds.b > MsdfgenBounds.t)
169   Записывает в MsdfgenBounds.b значение 0
170   Записывает в MsdfgenBounds.t значение 0
174 Записывает в SdfBounds.Min.X значение FMath::FloorToInt32(MsdfgenBounds.l)
175 Записывает в SdfBounds.Min.Y значение FMath::FloorToInt32(MsdfgenBounds.b)
176 Записывает в SdfBounds.Max.X значение FMath::CeilToInt32(MsdfgenBounds.r)
177 Записывает в SdfBounds.Max.Y значение FMath::CeilToInt32(MsdfgenBounds.t)
179 Записывает в MsdfgenTransformation значение msdfgen::SDFTransformation(msdfgen::Projection( msdfgen::Vector2(UnitScale), msdfgen::Vector2(-SdfBounds.Min.X, -SdfBounds.Min.Y)/UnitScale), msdfgen::Range(2) )
```

<a id="sym-1566769"></a>

## SdfUtils::FGlyphSdfMapping::SetSpread

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 186 · function

```
void SdfUtils::FGlyphSdfMapping::SetSpread(const uint16 InUnitsPerEm,const float InEmOuterSpread,const float InEmInnerSpread)
```

AST · строки 186–193

```
191 Объявляет — const float UnitsPerEm = static_cast<float>(InUnitsPerEm);
192 Записывает в MsdfgenTransformation.distanceMapping значение msdfgen::Range(-UnitsPerEm*InEmOuterSpread, UnitsPerEm*InEmInnerSpread)
```

<a id="sym-1566770"></a>

## SdfUtils::FFreeTypeShapeBuilder::FFreeTypeShapeBuilder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 204 · prototype

```
SdfUtils::FFreeTypeShapeBuilder::FFreeTypeShapeBuilder()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566772)

<a id="sym-1566771"></a>

## SdfUtils::FFreeTypeShapeBuilder::Build

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 206 · prototype

```
bool SdfUtils::FFreeTypeShapeBuilder::Build(TSharedPtr<FFreeTypeFace> InFace,uint32 InGlyphIndex,float InEmOuterSpread,float InEmInnerSpread,int32 InPpem,msdfgen::Shape & OutMsdfgenShape,FGlyphSdfMapping & OutGlyphSdfMapping)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566773)

<a id="sym-1566772"></a>

## SdfUtils::FFreeTypeShapeBuilder::FFreeTypeShapeBuilder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 216 · function

```
SdfUtils::FFreeTypeShapeBuilder::FFreeTypeShapeBuilder()
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-1566773"></a>

## SdfUtils::FFreeTypeShapeBuilder::Build

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 221 · function

```
bool SdfUtils::FFreeTypeShapeBuilder::Build(TSharedPtr<FFreeTypeFace> InFace,uint32 InGlyphIndex,float InEmOuterSpread,float InEmInnerSpread,int32 InPpem,msdfgen::Shape & OutMsdfgenShape,FGlyphSdfMapping & OutGlyphSdfMapping)
```

AST · строки 221–297

```
229 Если (!FreeTypeUtils::IsFaceEligibleForSdf(InFace->GetFace()))
230   Возвращает false
233 Объявляет — UE::Slate::FPreprocessedGlyphGeometryView PreprocessedGlyphGeometry;
234 Если (const UE::Slate::FPreprocessedFontGeometry* PreprocessedFontGeometry = InFace->GetPreprocessedFontGeometry())
236   Записывает в PreprocessedGlyphGeometry значение PreprocessedFontGeometry->ViewGlyph(InGlyphIndex)
240 Если (!PreprocessedGlyphGeometry.UpdateGeometry(OutMsdfgenShape))
242   Объявляет — FT_Error Error = ::FT_Load_Glyph(InFace->GetFace(), InGlyphIndex, FT_LOAD_NO_SCALE | FT_LOAD_IGNORE_TRANSFORM | FT_LOAD_NO_HINTING | FT_LOAD_NO_AUTOHINT | FT_LOAD_NO_BITMAP);
249   Если (Error != 0)
251     Возвращает false
253   Если (!FreeTypeUtils::IsGlyphEligibleForSdf(InFace->GetFace()->glyph) || InFace->GetFace()->glyph->metrics.width <= 0 || InFace->GetFace()->glyph->metrics.height <= 0 || InFace->GetFace()->glyph->outline.n_points <= 0)
258     Возвращает false
261   Записывает в Error значение msdfgen::readFreetypeOutline(OutMsdfgenShape, &InFace->GetFace()->glyph->outline, 1)
262   Если (Error != 0 || OutMsdfgenShape.contours.empty())
264     Возвращает false
268   Вызывает PreprocessedGlyphGeometry.UpdateWindings(OutMsdfgenShape)
272 Записывает в OutMsdfgenShape.inverseYAxis значение !OutMsdfgenShape.inverseYAxis
275 Объявляет — msdfgen::Shape::Bounds Bounds = OutMsdfgenShape.getBounds();
278 Объявляет — msdfgen::Point2 OuterPoint(Bounds.l-(Bounds.r-Bounds.l)-1, Bounds.b-(Bounds.t-Bounds.b)-1);
279 Если (msdfgen::SimpleTrueShapeDistanceFinder::oneShotDistance(OutMsdfgenShape, OuterPoint) > 0)
281   Перебор — for (msdfgen::Contour& Contour : OutMsdfgenShape.contours)
282     Вызывает Contour.reverse()
285 Объявляет — const uint16 UnitsPerEm = InFace->GetFace()->units_per_EM;
287 Вызывает OutGlyphSdfMapping.WrapMitered(OutMsdfgenShape, Bounds, UnitsPerEm, InPpem, InEmOuterSpread, SDF_BOUNDS_MITER_LIMIT)
289 Вызывает OutGlyphSdfMapping.SetSpread(UnitsPerEm, InEmOuterSpread, InEmInnerSpread)
291 Если (!(OutGlyphSdfMapping.GetSdfWidth() > 0 && OutGlyphSdfMapping.GetSdfHeight() > 0 && OutGlyphSdfMapping.GetSdfWidth() < MAX_GLYPH_SDF_SIDE && OutGlyphSdfMapping.GetSdfHeight() < MAX_GLYPH_SDF_SIDE))
293   Возвращает false
296 Возвращает true
```

<a id="sym-1566774"></a>

## SdfUtils::FSdfGeneratorTask::FSdfGeneratorTask

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 315 · function

```
SdfUtils::FSdfGeneratorTask::FSdfGeneratorTask()
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-1566775"></a>

## SdfUtils::FSdfGeneratorTask::GetStatId

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 319 · function

```
TStatId SdfUtils::FSdfGeneratorTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSdfGeneratorTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSdfGeneratorTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1566776"></a>

## SdfUtils::FSdfGeneratorTask::DoWork

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 324 · prototype

```
void SdfUtils::FSdfGeneratorTask::DoWork()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566788)

<a id="sym-1566777"></a>

## SdfUtils::FSdfGeneratorTask::CanAbandon

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 325 · function

```
bool SdfUtils::FSdfGeneratorTask::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 325–328

```
327 Возвращает true
```

<a id="sym-1566778"></a>

## SdfUtils::FSdfGeneratorTask::Abandon

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 329 · function

```
void SdfUtils::FSdfGeneratorTask::Abandon()
```

AST · строки 329–331

```
330 Пустое тело функции.
```

<a id="sym-1566779"></a>

## SdfUtils::FSdfGeneratorTask::DoOutlineDecomposition

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 333 · prototype

```
void SdfUtils::FSdfGeneratorTask::DoOutlineDecomposition()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566789)

<a id="sym-1566780"></a>

## SdfUtils::FSdfGeneratorTask::Prepare

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 335 · prototype

```
FSlateSdfGenerator::ERequestResponse SdfUtils::FSdfGeneratorTask::Prepare(const FSlateSdfGenerator::FRequestDescriptor & InDescriptor,FSlateSdfGenerator::FRequestOutputInfo & OutOutputInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566785)

<a id="sym-1566781"></a>

## SdfUtils::FSdfGeneratorTask::End

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 336 · prototype

```
void SdfUtils::FSdfGeneratorTask::End(const FSlateSdfGenerator::FForEachRequestDoneCallback & Callback)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566786)

<a id="sym-1566782"></a>

## SdfUtils::FSdfGeneratorTask::Reset

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 337 · prototype

```
void SdfUtils::FSdfGeneratorTask::Reset()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566787)

<a id="sym-1566783"></a>

## SdfUtils::FSdfGeneratorTask::MakePlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 339 · prototype

```
void SdfUtils::FSdfGeneratorTask::MakePlaceholder(TArray<uint8> & OutRawPixels) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566790)

<a id="sym-1566784"></a>

## SdfUtils::GetNumSdfChannels

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 343 · function

```
int32 SdfUtils::GetNumSdfChannels(FSlateSdfGenerator::ESdfType InSdfType)
```

AST · строки 343–356

```
345 Выбор ветви — switch (InSdfType)
347   Ветка FSlateSdfGenerator::ESdfType::Simple
348   Ветка FSlateSdfGenerator::ESdfType::Perpendicular
349     Возвращает 1
350   Ветка FSlateSdfGenerator::ESdfType::MultichannelAndSimple
351     Возвращает 4
352   Ветка default
353     Вызывает checkNoEntry()
355 Возвращает 0
```

<a id="sym-1566785"></a>

## SdfUtils::FSdfGeneratorTask::Prepare

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 358 · function

```
FSlateSdfGenerator::ERequestResponse SdfUtils::FSdfGeneratorTask::Prepare(const FSlateSdfGenerator::FRequestDescriptor & InDescriptor,FSlateSdfGenerator::FRequestOutputInfo & OutOutputInfo)
```

AST · строки 358–388

```
360 Ветка препроцессора — #if WITH_FREETYPE
361   Объявляет — TSharedPtr<FFreeTypeFace> FontFace = InDescriptor.FontFace.Pin();
362   Если (FontFace && FontFace->IsFaceLoading())
364     Возвращает FSlateSdfGenerator::ERequestResponse::BUSY
366   Если (FontFace && FontFace->IsFaceValid())
368     Если (SdfUtils::FFreeTypeShapeBuilder().Build(FontFace, InDescriptor.GlyphIndex, InDescriptor.EmOuterSpread, InDescriptor.EmInnerSpread, InDescriptor.Ppem, MsdfgenShape, GlyphSdfMapping))
376       Записывает в Descriptor значение InDescriptor
378       Записывает в OutOutputInfo.ImageWidth значение GlyphSdfMapping.GetSdfWidth()
379       Записывает в OutOutputInfo.ImageHeight значение GlyphSdfMapping.GetSdfHeight()
380       Записывает в OutOutputInfo.BearingX значение GlyphSdfMapping.GetBearingX()
381       Записывает в OutOutputInfo.BearingY значение GlyphSdfMapping.GetBearingY()
383       Возвращает FSlateSdfGenerator::ERequestResponse::SUCCESS
387 Возвращает FSlateSdfGenerator::ERequestResponse::SDF_UNAVAILABLE
```

<a id="sym-1566786"></a>

## SdfUtils::FSdfGeneratorTask::End

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 390 · function

```
void SdfUtils::FSdfGeneratorTask::End(const FSlateSdfGenerator::FForEachRequestDoneCallback & Callback)
```

AST · строки 390–395

```
392 Вызывает Callback(Descriptor, MoveTemp(OutputPixels))
393 Записывает в Descriptor значение {}
394 Вызывает MsdfgenShape.contours.clear()
```

<a id="sym-1566787"></a>

## SdfUtils::FSdfGeneratorTask::Reset

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 397 · function

```
void SdfUtils::FSdfGeneratorTask::Reset()
```

AST · строки 397–402

```
399 Записывает в Descriptor значение {}
400 Вызывает MsdfgenShape.contours.clear()
401 Вызывает OutputPixels.Empty()
```

<a id="sym-1566788"></a>

## SdfUtils::FSdfGeneratorTask::DoWork

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 404 · function

```
void SdfUtils::FSdfGeneratorTask::DoWork()
```

AST · строки 404–410

```
406 Ветка препроцессора — #ifdef SLATE_LOG_SDF_GENERATOR_TIME
407   Вызывает SCOPE_LOG_TIME("FSdfGeneratorTask", NULL)
409 Вызывает DoOutlineDecomposition()
```

<a id="sym-1566789"></a>

## SdfUtils::FSdfGeneratorTask::DoOutlineDecomposition

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 412 · function

```
void SdfUtils::FSdfGeneratorTask::DoOutlineDecomposition()
```

AST · строки 412–477

```
414 Объявляет — const bool OverlappedContourSupport = true;
415 Объявляет — const int32 TargetWidth = GlyphSdfMapping.GetSdfWidth();
416 Объявляет — const int32 TargetHeight = GlyphSdfMapping.GetSdfHeight();
417 Объявляет — const int32 TargetChannels = GetNumSdfChannels(Descriptor.SdfType);
418 Объявляет — TArray<float> FloatPixels;
419 Вызывает FloatPixels.SetNumUninitialized(TargetChannels * TargetWidth * TargetHeight)
420 Вызывает OutputPixels.SetNumUninitialized(TargetChannels * TargetWidth * TargetHeight)
422 Выбор ветви — switch (Descriptor.SdfType)
424   Ветка FSlateSdfGenerator::ESdfType::Simple
426     Объявляет — msdfgen::BitmapRef<float, 1> FloatBitmap(FloatPixels.GetData(), TargetWidth, TargetHeight);
427     Вызывает msdfgen::generateSDF( FloatBitmap, MsdfgenShape, GlyphSdfMapping.GetMsdfgenTransformation(), msdfgen::GeneratorConfig(OverlappedContourSupport) )
433     Выходит из ближайшего цикла или switch — break;
435   Ветка FSlateSdfGenerator::ESdfType::Perpendicular
437     Объявляет — msdfgen::BitmapRef<float, 1> FloatBitmap(FloatPixels.GetData(), TargetWidth, TargetHeight);
438     Вызывает msdfgen::generatePSDF( FloatBitmap, MsdfgenShape, GlyphSdfMapping.GetMsdfgenTransformation(), msdfgen::GeneratorConfig(OverlappedContourSupport) )
444     Выходит из ближайшего цикла или switch — break;
446   Ветка FSlateSdfGenerator::ESdfType::MultichannelAndSimple
448     Вызывает msdfgen::edgeColoringInkTrap(MsdfgenShape, SDF_CORNER_ANGLE_THRESHOLD)
450     Объявляет — msdfgen::BitmapRef<float, 4> FloatBitmap(FloatPixels.GetData(), TargetWidth, TargetHeight);
451     Вызывает msdfgen::generateMTSDF( FloatBitmap, MsdfgenShape, GlyphSdfMapping.GetMsdfgenTransformation(), msdfgen::MSDFGeneratorConfig( OverlappedContourSupport, msdfgen::ErrorCorrectionConfig( msdfgen::ErrorCorrectionConfig::EDGE_PRIORITY, msdfgen::ErrorCorrectionConfig::CHECK_DISTANCE_AT_EDGE, msdfgen::ErrorCorrectionConfig::defaultMinDeviationRatio, msdfgen::ErrorCorrectionConfig::defaultMinImproveRatio, OutputPixels.GetData() // Temporarily repurpose output buffer as error correction buffer ) ) )
466     Выходит из ближайшего цикла или switch — break;
468   Ветка default
469     Вызывает checkNoEntry()
472 Объявляет — const float* Src = FloatPixels.GetData();
473 Цикл — for (uint8* Dst = OutputPixels.GetData(), * End = Dst+TargetChannels*TargetWidth*TargetHeight; Dst < End; ++Dst, ++Src)
475   Записывает в *Dst значение msdfgen::pixelFloatToByte(*Src)
```

<a id="sym-1566790"></a>

## SdfUtils::FSdfGeneratorTask::MakePlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 479 · function

```
void SdfUtils::FSdfGeneratorTask::MakePlaceholder(TArray<uint8> & OutRawPixels) const
```

AST · строки 479–520

```
481 Объявляет — const int32 TargetChannels = GetNumSdfChannels(Descriptor.SdfType);
482 Объявляет — const int32 TargetWidth = GlyphSdfMapping.GetSdfWidth();
483 Объявляет — const int32 TargetHeight = GlyphSdfMapping.GetSdfHeight();
484 Объявляет — const int32 TargetArea = TargetWidth * TargetHeight;
485 Объявляет — const int32 TotalSubpixels = TargetChannels * TargetArea;
486 Объявляет — TArray<float> FloatPixels;
487 Вызывает FloatPixels.SetNumUninitialized(TargetArea)
488 Вызывает OutRawPixels.SetNumUninitialized(TotalSubpixels)
489 Объявляет — const msdfgen::BitmapRef<float, 1> FloatBitmap(FloatPixels.GetData(), TargetWidth, TargetHeight);
490 Вызывает msdfgen::approximateSDF( FloatBitmap, MsdfgenShape, GlyphSdfMapping.GetMsdfgenTransformation() )
496 Объявляет — const float* Src = FloatPixels.GetData();
497 Выбор ветви — switch (TargetChannels)
499   Ветка 1
500     Цикл — for (uint8* Dst = OutRawPixels.GetData(), * End = Dst + TotalSubpixels; Dst < End; ++Dst, ++Src)
502       Записывает в *Dst значение msdfgen::pixelFloatToByte(*Src)
504     Выходит из ближайшего цикла или switch — break;
505   Ветка 3
506     Цикл — for (uint8* Dst = OutRawPixels.GetData(), * End = Dst + TotalSubpixels; Dst < End; Dst += 3, ++Src)
508       Записывает в Dst[2] значение Dst[1] = Dst[0] = msdfgen::pixelFloatToByte(*Src)
510     Выходит из ближайшего цикла или switch — break;
511   Ветка 4
512     Цикл — for (uint8* Dst = OutRawPixels.GetData(), * End = Dst + TotalSubpixels; Dst < End; Dst += 4, ++Src)
514       Записывает в Dst[3] значение Dst[2] = Dst[1] = Dst[0] = msdfgen::pixelFloatToByte(*Src)
516     Выходит из ближайшего цикла или switch — break;
517   Ветка default
518     Вызывает checkNoEntry()
```

<a id="sym-1566791"></a>

## FSlateSdfGeneratorImpl::FSlateSdfGeneratorImpl

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 531 · prototype

```
FSlateSdfGeneratorImpl::FSlateSdfGeneratorImpl()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566801)

<a id="sym-1566792"></a>

## FSlateSdfGeneratorImpl::~FSlateSdfGeneratorImpl

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 532 · prototype

```
FSlateSdfGeneratorImpl::~FSlateSdfGeneratorImpl()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566802)

<a id="sym-1566793"></a>

## FSlateSdfGeneratorImpl::Spawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 534 · prototype

```
ERequestResponse FSlateSdfGeneratorImpl::Spawn(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566804)

<a id="sym-1566794"></a>

## FSlateSdfGeneratorImpl::SpawnWithPlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 535 · prototype

```
ERequestResponse FSlateSdfGeneratorImpl::SpawnWithPlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566805)

<a id="sym-1566795"></a>

## FSlateSdfGeneratorImpl::Respawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 536 · prototype

```
ERequestResponse FSlateSdfGeneratorImpl::Respawn(const FRequestDescriptor & InRequest,const FRequestOutputInfo & InCharInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566806)

<a id="sym-1566796"></a>

## FSlateSdfGeneratorImpl::MakePlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 537 · prototype

```
ERequestResponse FSlateSdfGeneratorImpl::MakePlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566807)

<a id="sym-1566797"></a>

## FSlateSdfGeneratorImpl::Update

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 538 · prototype

```
void FSlateSdfGeneratorImpl::Update(const FForEachRequestDoneCallback & InEnumerator)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566808)

<a id="sym-1566798"></a>

## FSlateSdfGeneratorImpl::Flush

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 539 · prototype

```
void FSlateSdfGeneratorImpl::Flush()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566809)

<a id="sym-1566799"></a>

## FSlateSdfGeneratorImpl::UpdatePoolSize

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 547 · prototype

```
bool FSlateSdfGeneratorImpl::UpdatePoolSize()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566803)

Комментарий исходника

```
Enlarges the pool size according to the new value of the SlateSdfText.GeneratorPoolSize CVar. The pool cannot be shrinked and if the new value is lower, this will have no effect and false will be returned.
```

<a id="sym-1566800"></a>

## __anonaaf8a43a0102

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 553 · function

```
__anonaaf8a43a0102()
```

Лямбда AST · строки 553–555

```
552 Захват лямбды — [this]
554 Вызывает UpdatePoolSize()
```

<a id="sym-1566801"></a>

## FSlateSdfGeneratorImpl::FSlateSdfGeneratorImpl

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 551 · function

```
FSlateSdfGeneratorImpl::FSlateSdfGeneratorImpl()
```

AST · строки 551–559

```
551 Инициализирует — : PoolSizeChangeSink(FConsoleCommandDelegate::CreateLambda([this]() { UpdatePoolSize(); } ))
558 Вызывает UpdatePoolSize()
```

<a id="sym-1566802"></a>

## FSlateSdfGeneratorImpl::~FSlateSdfGeneratorImpl

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 561 · function

```
FSlateSdfGeneratorImpl::~FSlateSdfGeneratorImpl()
```

AST · строки 561–566

```
563 Вызывает Flush()
564 Вызывает FreeTasks.Empty()
565 Вызывает TasksPool.Empty()
```

<a id="sym-1566803"></a>

## FSlateSdfGeneratorImpl::UpdatePoolSize

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 568 · function

```
bool FSlateSdfGeneratorImpl::UpdatePoolSize()
```

AST · строки 568–598

```
570 Вызывает check(IsInGameThread())
571 Объявляет — int32 PoolSize = 0;
572 Если (IsSlateSdfTextFeatureEnabled())
574   Записывает в PoolSize значение CVarSlateSdfTextGeneratorPoolSize.GetValueOnGameThread()
575   Если (PoolSize <= 0)
577     Записывает в PoolSize значение FGenericPlatformMisc::NumberOfWorkerThreadsToSpawn()
580 Объявляет — int32 OldPoolSize = TasksPool.Num();
581 Если (PoolSize < OldPoolSize)
583   Возвращает false
585 Если (PoolSize > OldPoolSize)
587   Вызывает FreeTasks.Reserve(PoolSize)
588   Вызывает StartedTasks.Reserve(PoolSize)
589   Вызывает TasksPool.Reserve(PoolSize)
590   Цикл — for (int32 Index = OldPoolSize; Index < PoolSize; ++Index)
592     Объявляет — int32 AddedIndex = TasksPool.Add(MakeUnique<FAsyncTask<SdfUtils::FSdfGeneratorTask>>());
593     Вызывает check(AddedIndex == Index)
594     Вызывает FreeTasks.Push(TasksPool[AddedIndex].Get())
597 Возвращает true
```

<a id="sym-1566804"></a>

## FSlateSdfGeneratorImpl::Spawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 600 · function

```
FSlateSdfGenerator::ERequestResponse FSlateSdfGeneratorImpl::Spawn(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo)
```

AST · строки 600–618

```
602 Если (FreeTasks.IsEmpty())
604   Возвращает ERequestResponse::BUSY
606 Объявляет — FAsyncTask<SdfUtils::FSdfGeneratorTask>* Task = FreeTasks.Pop(EAllowShrinking::No);
607 Объявляет — const ERequestResponse Result = Task->GetTask().Prepare(InRequest, OutCharInfo);
608 Если (Result == ERequestResponse::SUCCESS)
610   Вызывает StartedTasks.Push(Task)
611   Вызывает Task->StartBackgroundTask()
613 Иначе
615   Вызывает FreeTasks.Push(Task)
617 Возвращает Result
```

<a id="sym-1566805"></a>

## FSlateSdfGeneratorImpl::SpawnWithPlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 620 · function

```
FSlateSdfGenerator::ERequestResponse FSlateSdfGeneratorImpl::SpawnWithPlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

AST · строки 620–644

```
622 Если (FreeTasks.IsEmpty())
624   Объявляет — const ERequestResponse Result = MakePlaceholder(InRequest, OutCharInfo, OutRawPixels);
625   Если (Result == ERequestResponse::SUCCESS)
627     Возвращает ERequestResponse::PLACEHOLDER_ONLY
629   Возвращает Result
631 Объявляет — FAsyncTask<SdfUtils::FSdfGeneratorTask>* Task = FreeTasks.Pop(EAllowShrinking::No);
632 Объявляет — const ERequestResponse Result = Task->GetTask().Prepare(InRequest, OutCharInfo);
633 Если (Result == ERequestResponse::SUCCESS)
635   Вызывает Task->GetTask().MakePlaceholder(OutRawPixels)
636   Вызывает StartedTasks.Push(Task)
637   Вызывает Task->StartBackgroundTask()
639 Иначе
641   Вызывает FreeTasks.Push(Task)
643 Возвращает Result
```

<a id="sym-1566806"></a>

## FSlateSdfGeneratorImpl::Respawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 646 · function

```
FSlateSdfGenerator::ERequestResponse FSlateSdfGeneratorImpl::Respawn(const FRequestDescriptor & InRequest,const FRequestOutputInfo & InCharInfo)
```

AST · строки 646–677

```
648 Если (FreeTasks.IsEmpty())
650   Возвращает ERequestResponse::BUSY
652 Объявляет — FRequestOutputInfo OutCharInfo = {};
653 Объявляет — FAsyncTask<SdfUtils::FSdfGeneratorTask>* Task = FreeTasks.Pop(EAllowShrinking::No);
654 Объявляет — ERequestResponse Result = Task->GetTask().Prepare(InRequest, OutCharInfo);
655 Если (Result == ERequestResponse::SUCCESS)
657   Если ( OutCharInfo.ImageWidth == InCharInfo.ImageWidth && OutCharInfo.ImageHeight == InCharInfo.ImageHeight && OutCharInfo.BearingX == InCharInfo.BearingX && OutCharInfo.BearingY == InCharInfo.BearingY )
664     Вызывает StartedTasks.Push(Task)
665     Вызывает Task->StartBackgroundTask()
666     Возвращает ERequestResponse::SUCCESS
668   Иначе
670     Вызывает checkNoEntry()
671     Вызывает Task->GetTask().Reset()
672     Записывает в Result значение ERequestResponse::BAD_REQUEST
675 Вызывает FreeTasks.Push(Task)
676 Возвращает Result
```

<a id="sym-1566807"></a>

## FSlateSdfGeneratorImpl::MakePlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 679 · function

```
FSlateSdfGenerator::ERequestResponse FSlateSdfGeneratorImpl::MakePlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

AST · строки 679–688

```
681 Объявляет — SdfUtils::FSdfGeneratorTask PlaceholderTask;
682 Объявляет — const ERequestResponse Result = PlaceholderTask.Prepare(InRequest, OutCharInfo);
683 Если (Result == ERequestResponse::SUCCESS)
685   Вызывает PlaceholderTask.MakePlaceholder(OutRawPixels)
687 Возвращает Result
```

<a id="sym-1566808"></a>

## FSlateSdfGeneratorImpl::Update

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 690 · function

```
void FSlateSdfGeneratorImpl::Update(const FForEachRequestDoneCallback & InEnumerator)
```

AST · строки 690–701

```
692 Цикл — for (auto It = StartedTasks.CreateIterator(); It; ++It)
694   Если ((*It)->IsDone())
696     Вызывает (*It)->GetTask().End(InEnumerator)
697     Вызывает FreeTasks.Push(*It)
698     Вызывает It.RemoveCurrentSwap()
```

<a id="sym-1566809"></a>

## FSlateSdfGeneratorImpl::Flush

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 703 · function

```
void FSlateSdfGeneratorImpl::Flush()
```

AST · строки 703–722

```
705 Цикл — for (auto It = StartedTasks.CreateIterator(); It; ++It)
707   Если ((*It)->Cancel() || (*It)->IsDone())
709     Вызывает (*It)->GetTask().Reset()
710     Вызывает FreeTasks.Push(*It)
711     Вызывает It.RemoveCurrentSwap()
714 Цикл — for (auto It = StartedTasks.CreateIterator(); It; ++It)
716   Вызывает (*It)->EnsureCompletion(false)
717   Вызывает (*It)->GetTask().Reset()
718   Вызывает FreeTasks.Push(*It)
720 Вызывает StartedTasks.Empty(TasksPool.Num())
721 Вызывает check(FreeTasks.Num() == TasksPool.Num())
```

<a id="sym-1566810"></a>

## FSlateSdfGenerator::FSlateSdfGenerator

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 724 · function

```
FSlateSdfGenerator::FSlateSdfGenerator()
```

AST · строки 724–727

```
725 Пустое тело функции.
```

<a id="sym-1566811"></a>

## FSlateSdfGenerator::~FSlateSdfGenerator

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 729 · function

```
FSlateSdfGenerator::~FSlateSdfGenerator()
```

AST · строки 729–732

```
730 Пустое тело функции.
```

<a id="sym-1566812"></a>

## FSlateSdfGenerator::create

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.cpp, строка 734 · function

```
FSlateSdfGenerator::Ptr FSlateSdfGenerator::create()
```

AST · строки 734–737

```
736 Возвращает MakeUnique<FSlateSdfGeneratorImpl>()
```

<a id="sym-1566813"></a>

## FSlateSdfGenerator::~FSlateSdfGenerator

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 74 · prototype

```
FSlateSdfGenerator::~FSlateSdfGenerator()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566811)

<a id="sym-1566814"></a>

## FSlateSdfGenerator::Spawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 77 · prototype

```
ERequestResponse FSlateSdfGenerator::Spawn(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566815"></a>

## FSlateSdfGenerator::SpawnWithPlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 79 · prototype

```
ERequestResponse FSlateSdfGenerator::SpawnWithPlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566816"></a>

## FSlateSdfGenerator::Respawn

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 81 · prototype

```
ERequestResponse FSlateSdfGenerator::Respawn(const FRequestDescriptor & InRequest,const FRequestOutputInfo & InCharInfo)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566817"></a>

## FSlateSdfGenerator::MakePlaceholder

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 83 · prototype

```
ERequestResponse FSlateSdfGenerator::MakePlaceholder(const FRequestDescriptor & InRequest,FRequestOutputInfo & OutCharInfo,TArray<uint8> & OutRawPixels)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566818"></a>

## FSlateSdfGenerator::Update

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 85 · prototype

```
void FSlateSdfGenerator::Update(const FForEachRequestDoneCallback & InEnumerator)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566819"></a>

## FSlateSdfGenerator::Flush

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 87 · prototype

```
void FSlateSdfGenerator::Flush()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1566820"></a>

## FSlateSdfGenerator::create

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 90 · prototype

```
Ptr FSlateSdfGenerator::create()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566812)

Комментарий исходника

```
Creates an instance of FSlateSdfGenerator.
```

<a id="sym-1566821"></a>

## FSlateSdfGenerator::FSlateSdfGenerator

Source/Runtime/SlateCore/Private/Fonts/SlateSdfGenerator.h, строка 93 · prototype

```
FSlateSdfGenerator::FSlateSdfGenerator()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566810)

<a id="sym-1566822"></a>

## __anon84af157e0111::RenderCodepointAsWhitespace

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 26 · function

```
bool __anon84af157e0111::RenderCodepointAsWhitespace(const TCHAR InCodepoint)
```

AST · строки 26–32

```
28 Возвращает FTextChar::IsWhitespace(InCodepoint) || InCodepoint == TEXT('\u200B') // Zero Width Space || InCodepoint == TEXT('\u2009') // Thin Space || InCodepoint == TEXT('\u202F')
```

<a id="sym-1566823"></a>

## __anon84af157e0111::RenderCodepointAsWhitespace

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 34 · function

```
bool __anon84af157e0111::RenderCodepointAsWhitespace(const UTF32CHAR InCodepoint)
```

AST · строки 34–37

```
36 Возвращает RenderCodepointAsWhitespace((TCHAR)InCodepoint)
```

<a id="sym-1566824"></a>

## __anon84af157e0111::FKerningOnlyTextSequenceEntry::FKerningOnlyTextSequenceEntry

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 47 · function

```
__anon84af157e0111::FKerningOnlyTextSequenceEntry::FKerningOnlyTextSequenceEntry(const int32 InTextStartIndex,const int32 InTextLength,const FFontData * InFontDataPtr,TSharedPtr<FFreeTypeFace> InFaceAndMemory,const float InSubFontScalingFactor)
```

AST · строки 47–54

```
48 Инициализирует — : TextStartIndex(InTextStartIndex) , TextLength(InTextLength) , FontDataPtr(InFontDataPtr) , FaceAndMemory(MoveTemp(InFaceAndMemory)) , SubFontScalingFactor(InSubFontScalingFactor)
53 Пустое тело функции.
```

<a id="sym-1566825"></a>

## __anon84af157e0111::FHarfBuzzTextSequenceEntry::FSubSequenceEntry::FSubSequenceEntry

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 67 · function

```
__anon84af157e0111::FHarfBuzzTextSequenceEntry::FSubSequenceEntry::FSubSequenceEntry(const int32 InStartIndex,const int32 InLength,const hb_script_t InHarfBuzzScript)
```

AST · строки 67–72

```
68 Инициализирует — : StartIndex(InStartIndex) , Length(InLength) , HarfBuzzScript(InHarfBuzzScript)
71 Пустое тело функции.
```

<a id="sym-1566826"></a>

## __anon84af157e0111::FHarfBuzzTextSequenceEntry::FHarfBuzzTextSequenceEntry

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 82 · function

```
__anon84af157e0111::FHarfBuzzTextSequenceEntry::FHarfBuzzTextSequenceEntry(const int32 InTextStartIndex,const int32 InTextLength,const FFontData * InFontDataPtr,TSharedPtr<FFreeTypeFace> InFaceAndMemory,const float InSubFontScalingFactor)
```

AST · строки 82–89

```
83 Инициализирует — : TextStartIndex(InTextStartIndex) , TextLength(InTextLength) , FontDataPtr(InFontDataPtr) , FaceAndMemory(MoveTemp(InFaceAndMemory)) , SubFontScalingFactor(InSubFontScalingFactor)
88 Пустое тело функции.
```

<a id="sym-1566827"></a>

## FSlateTextShaper::FSlateTextShaper

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 97 · function

```
FSlateTextShaper::FSlateTextShaper(FFreeTypeCacheDirectory * InFTCacheDirectory,FCompositeFontCache * InCompositeFontCache,FSlateFontRenderer * InFontRenderer,FSlateFontCache * InFontCache)
```

AST · строки 97–112

```
98 Инициализирует — : FTCacheDirectory(InFTCacheDirectory) , CompositeFontCache(InCompositeFontCache) , FontRenderer(InFontRenderer) , FontCache(InFontCache) , TextBiDiDetection(TextBiDi::CreateTextBiDi()) , GraphemeBreakIterator(GSlateUseSharedBreakIterator ? FBreakIterator::GetCharacterBoundaryIterator() : FBreakIterator::CreateCharacterBoundaryIterator()) #if WITH_HARFBUZZ , HarfBuzzFontCache(FTCacheDirectory)
108 Вызывает check(FTCacheDirectory)
109 Вызывает check(CompositeFontCache)
110 Вызывает check(FontRenderer)
111 Вызывает check(FontCache)
```

<a id="sym-1566828"></a>

## FSlateTextShaper::FlushCache

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 114 · function

```
void FSlateTextShaper::FlushCache()
```

AST · строки 114–119

```
116 Ветка препроцессора — #if WITH_HARFBUZZ
117   Вызывает HarfBuzzFontCache.Flush()
```

<a id="sym-1566829"></a>

## FSlateTextShaper::ShapeBidirectionalText

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 121 · function

```
FShapedGlyphSequenceRef FSlateTextShaper::ShapeBidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod TextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 121–135

```
123 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateShapeBidirectionalText)
125 Объявляет — TArray<TextBiDi::FTextDirectionInfo> TextDirectionInfos;
126 Вызывает TextBiDiDetection->ComputeTextDirection(InText, InTextStart, InTextLen, InBaseDirection, TextDirectionInfos)
128 Объявляет — TArray<FShapedGlyphEntry> GlyphsToRender;
129 Перебор — for (const TextBiDi::FTextDirectionInfo& TextDirectionInfo : TextDirectionInfos)
131   Вызывает PerformTextShaping(InText, TextDirectionInfo.StartIndex, TextDirectionInfo.Length, InFontInfo, InFontScale, TextDirectionInfo.TextDirection, TextShapingMethod, GlyphsToRender, OutLoadingFontFaces)
134 Возвращает FinalizeTextShaping(MoveTemp(GlyphsToRender), InFontInfo, InFontScale, FShapedGlyphSequence::FSourceTextRange(InTextStart, InTextLen))
```

<a id="sym-1566830"></a>

## FSlateTextShaper::ShapeUnidirectionalText

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 137 · function

```
FShapedGlyphSequenceRef FSlateTextShaper::ShapeUnidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod TextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 137–144

```
139 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateShapeUnidirectionalText)
141 Объявляет — TArray<FShapedGlyphEntry> GlyphsToRender;
142 Вызывает PerformTextShaping(InText, InTextStart, InTextLen, InFontInfo, InFontScale, InTextDirection, TextShapingMethod, GlyphsToRender, OutLoadingFontFaces)
143 Возвращает FinalizeTextShaping(MoveTemp(GlyphsToRender), InFontInfo, InFontScale, FShapedGlyphSequence::FSourceTextRange(InTextStart, InTextLen))
```

<a id="sym-1566831"></a>

## FSlateTextShaper::PerformTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 146 · function

```
void FSlateTextShaper::PerformTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod TextShapingMethod,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST с фрагментами · строки 146–284

```
148 Вызывает check(InTextDirection != TextBiDi::ETextDirection::Mixed)
150 Ветка препроцессора — #if WITH_FREETYPE
151   Если (InTextLen > 0)
153     Ветка препроцессора — #if WITH_HARFBUZZ
154       Объявляет — auto TextRequiresFullShaping = [&]() -> bool { // RTL text always requires full shaping if (InTextDirection == TextBiDi::ETextDirection::RightToLeft) { return true; } // LTR text containing certain scripts or surrogate pairs requires full shaping { // Note: We deliberately avoid using HarfBuzz/ICU here as we don't care about the script itself, only that the character is within a shaped script range (and testing that is much faster!)
				auto CharRequiresFullShaping = [](const TCHAR InChar) -> bool
				{
					// Note: This isn't an exhaustive list, as it omits some "dead" or uncommon languages, and ranges outside the BMP #define RETURN_TRUE_IF_CHAR_WITHIN_RANGE(LOWER, UPPER) if (InChar >= (LOWER) && InChar <= (UPPER)) return true // Zero-width joiner if (InChar == TEXT('\u200D')) { return true; } // Combining characters RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0300'), TEXT('\u036F')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1AB0'), TEXT('\u1AFF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1DC0'), TEXT('\u1DFF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u20D0'), TEXT('\u20FF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u3099'), TEXT('\u309A')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u31C0'), TEXT('\u31EF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE00'), TEXT('\uFE0F')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE20'), TEXT('\uFE2F')); // Gurmukhi RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A00'), TEXT('\u0A7F')); // Devanagari RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0900'), TEXT('\u097F')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uA8E0'), TEXT('\uA8FF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1CD0'), TEXT('\u1CFF')); // Bengali RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0980'), TEXT('\u09FF')); // Gujarati RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A80'), TEXT('\u0AFF')); // Odia RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B00'), TEXT('\u0B7F')); // Tamil RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B80'), TEXT('\u0BFF')); // Telugu RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C00'), TEXT('\u0C7F')); // Kannada RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C80'), TEXT('\u0CFF')); // Malayalam RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D00'), TEXT('\u0D7F')); // Thai RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0E00'), TEXT('\u0E7F')); // Tibetan RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0F00'), TEXT('\u0FFF')); // Khmer RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1780'), TEXT('\u17FF')); RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u19E0'), TEXT('\u19FF')); // Sinhala RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D80'), TEXT('\u0DFF')); // Limbu RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1900'), TEXT('\u194F')); // Tai Tham RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1A20'), TEXT('\u1AAF')); // Tai Viet RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uAA80'), TEXT('\uAADF')); // Batak RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1BC0'), TEXT('\u1BFF')); #undef RETURN_TRUE_IF_CHAR_WITHIN_RANGE return false; }; const int32 TextEndIndex = InTextStart + InTextLen; for (int32 RunningTextIndex = InTextStart; RunningTextIndex < TextEndIndex; ++RunningTextIndex) { const TCHAR Char = InText[RunningTextIndex]; if (Char <= TEXT('\u007F')) { continue; } if (CharRequiresFullShaping(Char)) { return true; } { const int32 NextTextIndex = RunningTextIndex + 1; if (NextTextIndex < TextEndIndex && StringConv::IsHighSurrogate(Char) && StringConv::IsLowSurrogate(InText[NextTextIndex])) { return true; } } } } return false; };
273       Если (TextShapingMethod == ETextShapingMethod::FullShaping || (TextShapingMethod == ETextShapingMethod::Auto && TextRequiresFullShaping()))
275         Вызывает PerformHarfBuzzTextShaping(InText, InTextStart, InTextLen, InFontInfo, InFontScale, InTextDirection, OutGlyphsToRender, OutLoadingFontFaces)
277       Фрагмент с неоднозначным синтаксисом — else
280     Вызывает PerformKerningOnlyTextShaping(InText, InTextStart, InTextLen, InFontInfo, InFontScale, OutGlyphsToRender, OutLoadingFontFaces)
```

<a id="sym-1566832"></a>

## FSlateTextShaper::PerformTextShaping::__anon84af157e0202

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 155 · function

```
bool FSlateTextShaper::PerformTextShaping::__anon84af157e0202()
```

Лямбда AST · строки 155–271

```
154 Захват лямбды — [&]
157 Если (InTextDirection == TextBiDi::ETextDirection::RightToLeft)
159   Возвращает true
165 Объявляет — auto CharRequiresFullShaping = [](const TCHAR InChar) -> bool { // Note: This isn't an exhaustive list, as it omits some "dead" or uncommon languages, and ranges outside the BMP
					#define RETURN_TRUE_IF_CHAR_WITHIN_RANGE(LOWER, UPPER) if (InChar >= (LOWER) && InChar <= (UPPER)) return true

					// Zero-width joiner
					if (InChar == TEXT('\u200D'))
					{
						return true;
					}

					// Combining characters
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0300'), TEXT('\u036F'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1AB0'), TEXT('\u1AFF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1DC0'), TEXT('\u1DFF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u20D0'), TEXT('\u20FF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u3099'), TEXT('\u309A'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u31C0'), TEXT('\u31EF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE00'), TEXT('\uFE0F'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE20'), TEXT('\uFE2F'));

					// Gurmukhi
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A00'), TEXT('\u0A7F'));

					// Devanagari
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0900'), TEXT('\u097F'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uA8E0'), TEXT('\uA8FF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1CD0'), TEXT('\u1CFF'));

					// Bengali
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0980'), TEXT('\u09FF'));

					// Gujarati
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A80'), TEXT('\u0AFF'));

					// Odia
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B00'), TEXT('\u0B7F'));

					// Tamil
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B80'), TEXT('\u0BFF'));

					// Telugu
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C00'), TEXT('\u0C7F'));

					// Kannada
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C80'), TEXT('\u0CFF'));

					// Malayalam
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D00'), TEXT('\u0D7F'));

					// Thai
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0E00'), TEXT('\u0E7F'));
					
					// Tibetan
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0F00'), TEXT('\u0FFF'));

					// Khmer
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1780'), TEXT('\u17FF'));
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u19E0'), TEXT('\u19FF'));

					// Sinhala
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D80'), TEXT('\u0DFF'));

					// Limbu
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1900'), TEXT('\u194F'));

					// Tai Tham
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1A20'), TEXT('\u1AAF'));

					// Tai Viet
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uAA80'), TEXT('\uAADF'));

					// Batak
					RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1BC0'), TEXT('\u1BFF')); #undef RETURN_TRUE_IF_CHAR_WITHIN_RANGE return false; };
245 Объявляет — const int32 TextEndIndex = InTextStart + InTextLen;
246 Цикл — for (int32 RunningTextIndex = InTextStart; RunningTextIndex < TextEndIndex; ++RunningTextIndex)
248   Объявляет — const TCHAR Char = InText[RunningTextIndex];
250   Если (Char <= TEXT('\u007F'))
252     Переходит к следующей итерации — continue;
255   Если (CharRequiresFullShaping(Char))
257     Возвращает true
261   Объявляет — const int32 NextTextIndex = RunningTextIndex + 1;
262   Если (NextTextIndex < TextEndIndex && StringConv::IsHighSurrogate(Char) && StringConv::IsLowSurrogate(InText[NextTextIndex]))
264     Возвращает true
270 Возвращает false
```

<a id="sym-1566833"></a>

## FSlateTextShaper::PerformTextShaping::__anon84af157e0202::__anon84af157e0302

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 166 · function

```
bool FSlateTextShaper::PerformTextShaping::__anon84af157e0202::__anon84af157e0302(const TCHAR InChar)
```

Лямбда AST · строки 166–243

```
165 Захват лямбды — []
168 Операция — #define RETURN_TRUE_IF_CHAR_WITHIN_RANGE(LOWER, UPPER) if (InChar >= (LOWER) && InChar <= (UPPER)) return true
171 Если (InChar == TEXT('\u200D'))
173   Возвращает true
177 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0300'), TEXT('\u036F'))
178 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1AB0'), TEXT('\u1AFF'))
179 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1DC0'), TEXT('\u1DFF'))
180 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u20D0'), TEXT('\u20FF'))
181 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u3099'), TEXT('\u309A'))
182 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u31C0'), TEXT('\u31EF'))
183 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE00'), TEXT('\uFE0F'))
184 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uFE20'), TEXT('\uFE2F'))
187 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A00'), TEXT('\u0A7F'))
190 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0900'), TEXT('\u097F'))
191 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uA8E0'), TEXT('\uA8FF'))
192 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1CD0'), TEXT('\u1CFF'))
195 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0980'), TEXT('\u09FF'))
198 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0A80'), TEXT('\u0AFF'))
201 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B00'), TEXT('\u0B7F'))
204 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0B80'), TEXT('\u0BFF'))
207 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C00'), TEXT('\u0C7F'))
210 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0C80'), TEXT('\u0CFF'))
213 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D00'), TEXT('\u0D7F'))
216 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0E00'), TEXT('\u0E7F'))
219 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0F00'), TEXT('\u0FFF'))
222 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1780'), TEXT('\u17FF'))
223 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u19E0'), TEXT('\u19FF'))
226 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u0D80'), TEXT('\u0DFF'))
229 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1900'), TEXT('\u194F'))
232 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1A20'), TEXT('\u1AAF'))
235 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\uAA80'), TEXT('\uAADF'))
238 Вызывает RETURN_TRUE_IF_CHAR_WITHIN_RANGE(TEXT('\u1BC0'), TEXT('\u1BFF'))
240 Операция — #undef RETURN_TRUE_IF_CHAR_WITHIN_RANGE
242 Возвращает false
```

<a id="sym-1566834"></a>

## FSlateTextShaper::FinalizeTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 286 · function

```
FShapedGlyphSequenceRef FSlateTextShaper::FinalizeTextShaping(TArray<FShapedGlyphEntry> InGlyphsToRender,const FSlateFontInfo & InFontInfo,const float InFontScale,const FShapedGlyphSequence::FSourceTextRange & InSourceTextRange) const
```

AST · строки 286–331

```
288 Объявляет — int16 TextBaseline = 0;
289 Объявляет — uint16 MaxHeight = 0;
291 Ветка препроцессора — #if WITH_FREETYPE
294   Объявляет — TCHAR Char = 0;
295   Объявляет — const FFontData& FontData = CompositeFontCache->GetDefaultFontData(InFontInfo);
296   Объявляет — const FFreeTypeFaceGlyphData FaceGlyphData = FontRenderer->GetFontFaceForCodepoint(FontData, Char, InFontInfo.FontFallback);
298   Если (FaceGlyphData.FaceAndMemory.IsValid() && FaceGlyphData.FaceAndMemory->IsFaceValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading())
300     Если (FMath::IsNearlyEqual(InFontInfo.GetClampSkew(), 0.f))
302       Вызывает FT_Set_Transform(FaceGlyphData.FaceAndMemory->GetFace(), nullptr, nullptr)
304     Иначе
307       Объявляет — FT_Matrix TransformMatrix;
308       Записывает в TransformMatrix.xx значение 0x10000L
309       Записывает в TransformMatrix.xy значение InFontInfo.GetClampSkew() * 0x10000L
310       Записывает в TransformMatrix.yx значение 0
311       Записывает в TransformMatrix.yy значение 0x10000L
312       Вызывает FT_Set_Transform(FaceGlyphData.FaceAndMemory->GetFace(), &TransformMatrix, nullptr)
315     Вызывает FreeTypeUtils::ApplySizeAndScale(FaceGlyphData.FaceAndMemory->GetFace(), InFontInfo.Size, InFontScale)
317     Объявляет — const bool IsAscentDescentOverridenEnabled = UE::Slate::FontUtils::IsAscentDescentOverrideEnabled(InFontInfo.FontObject);
318     Записывает в TextBaseline значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(FaceGlyphData.FaceAndMemory->GetDescender(IsAscentDescentOverridenEnabled))
319     Записывает в MaxHeight значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<uint16>(FaceGlyphData.FaceAndMemory->GetScaledHeight(IsAscentDescentOverridenEnabled))
324 Возвращает MakeShared<FShapedGlyphSequence>(MoveTemp(InGlyphsToRender), TextBaseline, MaxHeight, InFontInfo.FontMaterial.Get(), InFontInfo.bMaterialIsStencil, InFontInfo.OutlineSettings, InSourceTextRange)
```

<a id="sym-1566835"></a>

## FSlateTextShaper::PerformKerningOnlyTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 335 · function

```
void FSlateTextShaper::PerformKerningOnlyTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

AST · строки 335–520

```
337 Вызывает SCOPE_CYCLE_COUNTER(STAT_PerformKerningOnlyTextShaping)
340 Объявляет — TArray<FKerningOnlyTextSequenceEntry, TInlineAllocator<4>> KerningOnlyTextSequence;
344 Вызывает SCOPE_CYCLE_COUNTER(STAT_SplitByFontFace)
347 Объявляет — int32 SplitStartIndex = InTextStart;
348 Объявляет — int32 RunningTextIndex = InTextStart;
349 Объявляет — const FFontData* RunningFontDataPtr = nullptr;
350 Объявляет — TSharedPtr<FFreeTypeFace> RunningFaceAndMemory;
351 Объявляет — float RunningSubFontScalingFactor = 1.0f;
353 Объявляет — auto AppendPendingFontDataToSequence = [&]() { if (RunningFontDataPtr) { KerningOnlyTextSequence.Emplace( SplitStartIndex, // InTextStartIndex RunningTextIndex - SplitStartIndex, // InTextLength RunningFontDataPtr, // InFontDataPtr RunningFaceAndMemory, // InFaceAndMemory RunningSubFontScalingFactor // InSubFontScalingFactor ); RunningFontDataPtr = nullptr; RunningFaceAndMemory.Reset(); RunningSubFontScalingFactor = 1.0f; } };
371 Объявляет — const int32 TextEndIndex = InTextStart + InTextLen;
372 Цикл — for (; RunningTextIndex < TextEndIndex; ++RunningTextIndex)
374   Объявляет — const TCHAR CurrentChar = InText[RunningTextIndex];
375   Объявляет — const bool bShouldRenderAsWhitespace = RenderCodepointAsWhitespace(CurrentChar);
378   Объявляет — float SubFontScalingFactor = 1.0f;
379   Объявляет — const FFontData* FontDataPtr = &CompositeFontCache->GetFontDataForCodepoint(InFontInfo, CurrentChar, SubFontScalingFactor);
380   Объявляет — FFreeTypeFaceGlyphData FaceGlyphData = FontRenderer->GetFontFaceForCodepoint(*FontDataPtr, CurrentChar, bShouldRenderAsWhitespace ? EFontFallback::FF_NoFallback : InFontInfo.FontFallback);
381   Если (OutLoadingFontFaces && FaceGlyphData.FaceAndMemory.IsValid() && FaceGlyphData.FaceAndMemory->IsFaceLoading())
383     Вызывает OutLoadingFontFaces->AddUnique(FaceGlyphData.FaceAndMemory)
390   Если (!FaceGlyphData.FaceAndMemory.IsValid() || FaceGlyphData.FaceAndMemory->IsFaceLoading())
392     Объявляет — const TCHAR FallbackChar = bShouldRenderAsWhitespace ? TEXT(' ') : SlateFontRendererUtils::InvalidSubChar;
393     Записывает в FontDataPtr значение &CompositeFontCache->GetFontDataForCodepoint(InFontInfo, FallbackChar, SubFontScalingFactor)
394     Записывает в FaceGlyphData значение FontRenderer->GetFontFaceForCodepoint(*FontDataPtr, FallbackChar, InFontInfo.FontFallback)
398   Если (FaceGlyphData.FaceAndMemory.IsValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading() && !FT_IS_SCALABLE(FaceGlyphData.FaceAndMemory->GetFace()))
400     Записывает в SubFontScalingFactor значение 1.0f
403   Если (!RunningFontDataPtr || RunningFontDataPtr != FontDataPtr || RunningFaceAndMemory != FaceGlyphData.FaceAndMemory || RunningSubFontScalingFactor != SubFontScalingFactor)
405     Вызывает AppendPendingFontDataToSequence()
407     Записывает в SplitStartIndex значение RunningTextIndex
408     Записывает в RunningFontDataPtr значение FontDataPtr
409     Записывает в RunningFaceAndMemory значение FaceGlyphData.FaceAndMemory
410     Записывает в RunningSubFontScalingFactor значение SubFontScalingFactor
414 Вызывает AppendPendingFontDataToSequence()
419 Вызывает SCOPE_CYCLE_COUNTER(STAT_TextSequencesProcessing)
421 Вызывает OutGlyphsToRender.Reserve(OutGlyphsToRender.Num() + InTextLen)
422 Перебор — for (const FKerningOnlyTextSequenceEntry& KerningOnlyTextSequenceEntry : KerningOnlyTextSequence)
424   Если (!KerningOnlyTextSequenceEntry.FaceAndMemory.IsValid() || KerningOnlyTextSequenceEntry.FaceAndMemory->IsFaceLoading())
426     Переходит к следующей итерации — continue;
429   Объявляет — const bool bHasKerning = FT_HAS_KERNING(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace()) != 0 || InFontInfo.LetterSpacing != 0;
431   Объявляет — uint32 GlyphFlags = 0;
432   Вызывает SlateFontRendererUtils::AppendGlyphFlags(*KerningOnlyTextSequenceEntry.FaceAndMemory, *KerningOnlyTextSequenceEntry.FontDataPtr, GlyphFlags)
433   Объявляет — const float FinalFontScale = InFontScale * KerningOnlyTextSequenceEntry.SubFontScalingFactor;
436   Объявляет — const float LetterSpacingScaledAsFloat = InFontInfo.LetterSpacing != 0 ? InFontInfo.LetterSpacing * FinalFontScale * InFontInfo.Size / 1000.f : 0.f;
437   Вызывает ensure(LetterSpacingScaledAsFloat <= std::numeric_limits<int16>::max())
438   Объявляет — const int16 LetterSpacingScaled = (int16)LetterSpacingScaledAsFloat;
441   Объявляет — int16 FixedAdvance = INDEX_NONE;
442   Если (InFontInfo.bForceMonospaced)
444     Объявляет — const float MonospacingScaledAsFloat = InFontInfo.MonospacedWidth != 0 ? InFontInfo.MonospacedWidth * InFontInfo.Size * FinalFontScale : 0.f;
445     Вызывает ensure(MonospacingScaledAsFloat <= std::numeric_limits<int16>::max())
446     Записывает в FixedAdvance значение (int16)MonospacingScaledAsFloat
449   Вызывает FreeTypeUtils::ApplySizeAndScale(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace(), InFontInfo.Size, FinalFontScale)
450   Объявляет — const FFontRasterizationSettings FontRasterizationSettings = KerningOnlyTextSequenceEntry.FontDataPtr->GetFontRasterizationSettings();
451   Объявляет — const uint32 FontRenderSize = FreeTypeUtils::ComputeFontPixelSize(InFontInfo.Size, FinalFontScale);
452   Объявляет — TSharedRef<FShapedGlyphFaceData> ShapedGlyphFaceData = MakeShared<FShapedGlyphFaceData>(KerningOnlyTextSequenceEntry.FaceAndMemory, GlyphFlags, InFontInfo.Size, FinalFontScale, InFontInfo.GetClampSkew(), FontRasterizationSettings.Mode, FontRasterizationSettings.DistanceFieldPpem);
453   Объявляет — TSharedPtr<FFreeTypeKerningCache> KerningCache = FTCacheDirectory->GetKerningCache(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace(), FT_KERNING_DEFAULT, FontRenderSize);
454   Объявляет — TSharedRef<FFreeTypeAdvanceCache> AdvanceCache = FTCacheDirectory->GetAdvanceCache(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace(), GlyphFlags, FontRenderSize);
456   Цикл — for (int32 SequenceCharIndex = 0; SequenceCharIndex < KerningOnlyTextSequenceEntry.TextLength; ++SequenceCharIndex)
458     Объявляет — const int32 CurrentCharIndex = KerningOnlyTextSequenceEntry.TextStartIndex + SequenceCharIndex;
459     Объявляет — const TCHAR CurrentChar = InText[CurrentCharIndex];
461     Если (!InsertSubstituteGlyphs(InText, CurrentCharIndex, ShapedGlyphFaceData, AdvanceCache, OutGlyphsToRender, LetterSpacingScaled))
463       Объявляет — uint32 GlyphIndex = FT_Get_Char_Index(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace(), CurrentChar);
466       Если (CurrentChar != 0 && GlyphIndex == 0)
468         Записывает в GlyphIndex значение FT_Get_Char_Index(KerningOnlyTextSequenceEntry.FaceAndMemory->GetFace(), SlateFontRendererUtils::InvalidSubChar)
471       Объявляет — int16 XAdvance = 0;
473       Объявляет — FT_Fixed CachedAdvanceData = 0;
474       Если (AdvanceCache->FindOrCache(GlyphIndex, CachedAdvanceData))
476         Записывает в XAdvance значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>((CachedAdvanceData + (1<<9)) >> 10)
480       Объявляет — const int32 CurrentGlyphEntryIndex = OutGlyphsToRender.AddDefaulted();
481       Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[CurrentGlyphEntryIndex];
482       Записывает в ShapedGlyphEntry.FontFaceData значение ShapedGlyphFaceData
483       Записывает в ShapedGlyphEntry.GlyphIndex значение GlyphIndex
484       Записывает в ShapedGlyphEntry.SourceIndex значение CurrentCharIndex
485       Записывает в ShapedGlyphEntry.XAdvance значение !InFontInfo.bForceMonospaced ? XAdvance : FixedAdvance
486       Записывает в ShapedGlyphEntry.YAdvance значение 0
487       Записывает в ShapedGlyphEntry.XOffset значение !InFontInfo.bForceMonospaced ? 0 : (FixedAdvance - XAdvance) / 2
488       Записывает в ShapedGlyphEntry.YOffset значение 0
489       Записывает в ShapedGlyphEntry.Kerning значение 0
490       Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 1
491       Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 1
492       Записывает в ShapedGlyphEntry.TextDirection значение TextBiDi::ETextDirection::LeftToRight
493       Записывает в ShapedGlyphEntry.bIsVisible значение !RenderCodepointAsWhitespace(CurrentChar)
496       Если (CurrentGlyphEntryIndex > 0 && bHasKerning)
498         Объявляет — FShapedGlyphEntry& PreviousShapedGlyphEntry = OutGlyphsToRender[CurrentGlyphEntryIndex - 1];
500         Если (LetterSpacingScaled != 0)
502           Обновляет PreviousShapedGlyphEntry.XAdvance операцией += с LetterSpacingScaled
505         Если (ShapedGlyphEntry.bIsVisible && !InFontInfo.bForceMonospaced)
507           Объявляет — FT_Vector KerningVector;
508           Если (KerningCache && KerningCache->FindOrCache(PreviousShapedGlyphEntry.GlyphIndex, ShapedGlyphEntry.GlyphIndex, KerningVector))
510             Объявляет — const int8 Kerning = FreeTypeUtils::Convert26Dot6ToRoundedPixel<int8>(KerningVector.x);
511             Обновляет PreviousShapedGlyphEntry.XAdvance операцией += с Kerning
512             Записывает в PreviousShapedGlyphEntry.Kerning значение Kerning
```

<a id="sym-1566836"></a>

## FSlateTextShaper::PerformKerningOnlyTextShaping::__anon84af157e0402

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 354 · function

```
FSlateTextShaper::PerformKerningOnlyTextShaping::__anon84af157e0402()
```

Лямбда AST · строки 354–369

```
353 Захват лямбды — [&]
355 Если (RunningFontDataPtr)
357   Вызывает KerningOnlyTextSequence.Emplace( SplitStartIndex, // InTextStartIndex RunningTextIndex - SplitStartIndex, // InTextLength RunningFontDataPtr, // InFontDataPtr RunningFaceAndMemory, // InFaceAndMemory RunningSubFontScalingFactor // InSubFontScalingFactor )
365   Записывает в RunningFontDataPtr значение nullptr
366   Вызывает RunningFaceAndMemory.Reset()
367   Записывает в RunningSubFontScalingFactor значение 1.0f
```

<a id="sym-1566837"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 526 · function

```
void FSlateTextShaper::PerformHarfBuzzTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 526–945

```
528 Вызывает SCOPE_CYCLE_COUNTER(STAT_PerformHarfBuzzTextShaping)
531 Объявляет — TArray<FHarfBuzzTextSequenceEntry, TInlineAllocator<12>> HarfBuzzTextSequence;
533 Вызывает GraphemeBreakIterator->SetString(InText + InTextStart, InTextLen)
536 Объявляет — bool bBypassLetterSpacing = false;
540 Вызывает SCOPE_CYCLE_COUNTER(STAT_SplitByFontFace)
543 Объявляет — int32 SplitStartIndex = InTextStart;
544 Объявляет — int32 RunningTextIndex = InTextStart;
545 Объявляет — const FFontData* RunningFontDataPtr = nullptr;
546 Объявляет — TSharedPtr<FFreeTypeFace> RunningFaceAndMemory;
547 Объявляет — float RunningSubFontScalingFactor = 1.0f;
549 Объявляет — auto AppendPendingFontDataToSequence = [&]() { if (RunningFontDataPtr) { HarfBuzzTextSequence.Emplace( SplitStartIndex, // InTextStartIndex RunningTextIndex - SplitStartIndex, // InTextLength RunningFontDataPtr, // InFontDataPtr RunningFaceAndMemory, // InFaceAndMemory RunningSubFontScalingFactor // InSubFontScalingFactor ); RunningFontDataPtr = nullptr; RunningFaceAndMemory.Reset(); RunningSubFontScalingFactor = 1.0f; } };
568 Цикл — for (int32 PreviousBreak = 0, CurrentBreak = 0; (CurrentBreak = GraphemeBreakIterator->MoveToNext()) != INDEX_NONE; PreviousBreak = CurrentBreak)
570   Объявляет — const int32 ClusterSize = CurrentBreak - PreviousBreak;
573   Объявляет — UTF32CHAR CurrentCodepoint = InText[RunningTextIndex];
574   Если (ClusterSize > 1)
576     Объявляет — const int32 NextTextIndex = RunningTextIndex + 1;
577     Если (StringConv::IsHighSurrogate(InText[RunningTextIndex]) && StringConv::IsLowSurrogate(InText[NextTextIndex]))
579       Записывает в CurrentCodepoint значение StringConv::EncodeSurrogate(InText[RunningTextIndex], InText[NextTextIndex])
581     Иначе
583       Записывает в bBypassLetterSpacing значение true
587   Объявляет — const bool bShouldRenderAsWhitespace = RenderCodepointAsWhitespace(CurrentCodepoint);
590   Объявляет — float SubFontScalingFactor = 1.0f;
591   Объявляет — const FFontData* FontDataPtr = &CompositeFontCache->GetFontDataForCodepoint(InFontInfo, CurrentCodepoint, SubFontScalingFactor);
592   Объявляет — FFreeTypeFaceGlyphData FaceGlyphData = FontRenderer->GetFontFaceForCodepoint(*FontDataPtr, CurrentCodepoint, bShouldRenderAsWhitespace ? EFontFallback::FF_NoFallback : InFontInfo.FontFallback);
594   Если (OutLoadingFontFaces && FaceGlyphData.FaceAndMemory.IsValid() && FaceGlyphData.FaceAndMemory->IsFaceLoading())
596     Вызывает OutLoadingFontFaces->AddUnique(FaceGlyphData.FaceAndMemory)
599   Если (!FaceGlyphData.FaceAndMemory.IsValid() || FaceGlyphData.FaceAndMemory->IsFaceLoading())
601     Объявляет — const UTF32CHAR FallbackChar = bShouldRenderAsWhitespace ? TEXT(' ') : SlateFontRendererUtils::InvalidSubChar;
602     Записывает в FontDataPtr значение &CompositeFontCache->GetFontDataForCodepoint(InFontInfo, FallbackChar, SubFontScalingFactor)
603     Записывает в FaceGlyphData значение FontRenderer->GetFontFaceForCodepoint(*FontDataPtr, FallbackChar, InFontInfo.FontFallback)
607   Если (FaceGlyphData.FaceAndMemory.IsValid() && !FaceGlyphData.FaceAndMemory->IsFaceLoading() && !FT_IS_SCALABLE(FaceGlyphData.FaceAndMemory->GetFace()))
609     Записывает в SubFontScalingFactor значение 1.0f
612   Если (!RunningFontDataPtr || RunningFontDataPtr != FontDataPtr || RunningFaceAndMemory != FaceGlyphData.FaceAndMemory || RunningSubFontScalingFactor != SubFontScalingFactor)
614     Вызывает AppendPendingFontDataToSequence()
616     Записывает в SplitStartIndex значение RunningTextIndex
617     Записывает в RunningFontDataPtr значение FontDataPtr
618     Записывает в RunningFaceAndMemory значение FaceGlyphData.FaceAndMemory
619     Записывает в RunningSubFontScalingFactor значение SubFontScalingFactor
622   Обновляет RunningTextIndex операцией += с ClusterSize
625 Вызывает AppendPendingFontDataToSequence()
630 Вызывает SCOPE_CYCLE_COUNTER(STAT_SplitByScript)
631 Объявляет — hb_unicode_funcs_t* HarfBuzzUnicodeFuncs = hb_unicode_funcs_get_default();
633 Перебор — for (FHarfBuzzTextSequenceEntry& HarfBuzzTextSequenceEntry : HarfBuzzTextSequence)
636   Объявляет — int32 SplitStartIndex = HarfBuzzTextSequenceEntry.TextStartIndex;
637   Объявляет — int32 RunningTextIndex = HarfBuzzTextSequenceEntry.TextStartIndex;
638   Объявляет — TOptional<hb_script_t> RunningHarfBuzzScript;
640   Объявляет — auto StartNewPendingTextSequence = [&](const hb_script_t InHarfBuzzScript) { SplitStartIndex = RunningTextIndex; RunningHarfBuzzScript = InHarfBuzzScript; };
646   Объявляет — auto AppendPendingTextToSequence = [&]() { if (RunningHarfBuzzScript.IsSet()) { HarfBuzzTextSequenceEntry.SubSequence.Emplace( SplitStartIndex, // InStartIndex RunningTextIndex - SplitStartIndex, // InLength RunningHarfBuzzScript.GetValue() // InHarfBuzzScript ); RunningHarfBuzzScript.Reset(); } };
660   Объявляет — auto IsSpecialCharacter = [](const hb_script_t InHarfBuzzScript) -> bool { // Characters in the common, inherited, and unknown scripts are allowed (and in the case of inherited, required) to merge with the script // of the character(s) that preceded them. This also helps to minimize shaping batches, as spaces are within the common script. return InHarfBuzzScript == HB_SCRIPT_COMMON || InHarfBuzzScript == HB_SCRIPT_INHERITED || InHarfBuzzScript == HB_SCRIPT_UNKNOWN; };
667   Объявляет — const int32 TextEndIndex = HarfBuzzTextSequenceEntry.TextStartIndex + HarfBuzzTextSequenceEntry.TextLength;
668   Цикл — for (; RunningTextIndex < TextEndIndex; ++RunningTextIndex)
670     Объявляет — const hb_script_t CharHarfBuzzScript = hb_unicode_script(HarfBuzzUnicodeFuncs, InText[RunningTextIndex]);
672     Если (!RunningHarfBuzzScript.IsSet() || RunningHarfBuzzScript.GetValue() != CharHarfBuzzScript)
674       Если (!RunningHarfBuzzScript.IsSet())
677         Вызывает StartNewPendingTextSequence(CharHarfBuzzScript)
679       Иначе
679         Если (!IsSpecialCharacter(CharHarfBuzzScript))
681           Если (IsSpecialCharacter(RunningHarfBuzzScript.GetValue()))
684             Записывает в RunningHarfBuzzScript значение CharHarfBuzzScript
686           Иначе
689             Вызывает AppendPendingTextToSequence()
690             Вызывает StartNewPendingTextSequence(CharHarfBuzzScript)
696   Вызывает AppendPendingTextToSequence()
700 Если (InTextDirection == TextBiDi::ETextDirection::RightToLeft)
703   Вызывает Algo::Reverse(HarfBuzzTextSequence)
704   Записывает в bBypassLetterSpacing значение true
709 Вызывает SCOPE_CYCLE_COUNTER(STAT_TextSequencesProcessing)
711 Объявляет — hb_buffer_t* HarfBuzzTextBuffer = hb_buffer_create();
712 Объявляет — const FStringView InTextView = InText;
713 Объявляет — const bool bUseLetterSpacing = !bBypassLetterSpacing && InFontInfo.LetterSpacing != 0;
715 Перебор — for (const FHarfBuzzTextSequenceEntry& HarfBuzzTextSequenceEntry : HarfBuzzTextSequence)
717   Если (!HarfBuzzTextSequenceEntry.FaceAndMemory.IsValid())
719     Переходит к следующей итерации — continue;
722   Ветка препроцессора — #if WITH_FREETYPE
723     Объявляет — const bool bHasKerning = FT_HAS_KERNING(HarfBuzzTextSequenceEntry.FaceAndMemory->GetFace()) != 0 || bUseLetterSpacing;
724     Ветка препроцессора — #else // WITH_FREETYPE
725       Объявляет — const bool bHasKerning = false;
729   Объявляет — const int32 LetterSpacingScaledAsInt = bUseLetterSpacing ? InFontInfo.LetterSpacing * InFontInfo.Size / 1000 : 0;
730   Вызывает ensure(LetterSpacingScaledAsInt <= std::numeric_limits<int16>::max())
731   Объявляет — const int16 LetterSpacingScaled = bUseLetterSpacing ? (int16)(LetterSpacingScaledAsInt) : 0;
733   Объявляет — const hb_feature_t HarfBuzzFeatures[] = { { HB_TAG('k','e','r','n'), bHasKerning, 0, uint32(-1) }, { HB_TAG('l','i','g','a'), LetterSpacingScaled == 0, 0, uint32(-1) } // Disable standard ligatures if we have non-zero letter spacing to allow the individual characters to flow freely };
737   Объявляет — const int32 HarfBuzzFeaturesCount = UE_ARRAY_COUNT(HarfBuzzFeatures);
739   Объявляет — uint32 GlyphFlags = 0;
740   Вызывает SlateFontRendererUtils::AppendGlyphFlags(*HarfBuzzTextSequenceEntry.FaceAndMemory, *HarfBuzzTextSequenceEntry.FontDataPtr, GlyphFlags)
741   Объявляет — const float FinalFontScale = InFontScale * HarfBuzzTextSequenceEntry.SubFontScalingFactor;
743   Объявляет — hb_font_t* HarfBuzzFont = HarfBuzzFontCache.CreateFont(*HarfBuzzTextSequenceEntry.FaceAndMemory, GlyphFlags, InFontInfo, FinalFontScale);
744   Если (!HarfBuzzFont)
746     Переходит к следующей итерации — continue;
748   Объявляет — const FFontRasterizationSettings FontRasterizationSettings = HarfBuzzTextSequenceEntry.FontDataPtr->GetFontRasterizationSettings();
749   Объявляет — TSharedRef<FShapedGlyphFaceData> ShapedGlyphFaceData = MakeShared<FShapedGlyphFaceData>(HarfBuzzTextSequenceEntry.FaceAndMemory, GlyphFlags, InFontInfo.Size, FinalFontScale, InFontInfo.GetClampSkew(), FontRasterizationSettings.Mode, FontRasterizationSettings.DistanceFieldPpem);
756   Объявляет — const uint32 FontRenderSize = FreeTypeUtils::ComputeFontPixelSize(InFontInfo.Size, FinalFontScale);
757   Объявляет — TSharedPtr<FFreeTypeKerningCache> KerningCache = FTCacheDirectory->GetKerningCache(HarfBuzzTextSequenceEntry.FaceAndMemory->GetFace(), FT_KERNING_DEFAULT, FontRenderSize);
760   Объявляет — TSharedRef<FFreeTypeAdvanceCache> AdvanceCache = FTCacheDirectory->GetAdvanceCache(HarfBuzzTextSequenceEntry.FaceAndMemory->GetFace(), GlyphFlags, FontRenderSize);
764   Перебор — for (const FHarfBuzzTextSequenceEntry::FSubSequenceEntry& HarfBuzzTextSubSequenceEntry : HarfBuzzTextSequenceEntry.SubSequence)
766     Объявляет — const int32 InitialNumGlyphsToRender = OutGlyphsToRender.Num();
768     Вызывает hb_buffer_set_cluster_level(HarfBuzzTextBuffer, HB_BUFFER_CLUSTER_LEVEL_MONOTONE_GRAPHEMES)
769     Вызывает hb_buffer_set_direction(HarfBuzzTextBuffer, (InTextDirection == TextBiDi::ETextDirection::LeftToRight) ? HB_DIRECTION_LTR : HB_DIRECTION_RTL)
770     Вызывает hb_buffer_set_script(HarfBuzzTextBuffer, HarfBuzzTextSubSequenceEntry.HarfBuzzScript)
772     Вызывает HarfBuzzUtils::AppendStringToBuffer(InTextView, HarfBuzzTextSubSequenceEntry.StartIndex, HarfBuzzTextSubSequenceEntry.Length, HarfBuzzTextBuffer)
774     Вызывает SCOPE_CYCLE_COUNTER(STAT_HarfBuzzNativeShape)
775     Вызывает hb_shape(HarfBuzzFont, HarfBuzzTextBuffer, HarfBuzzFeatures, HarfBuzzFeaturesCount)
778     Объявляет — uint32 HarfBuzzGlyphCount = 0;
779     Объявляет — hb_glyph_info_t* HarfBuzzGlyphInfos = hb_buffer_get_glyph_infos(HarfBuzzTextBuffer, &HarfBuzzGlyphCount);
780     Объявляет — hb_glyph_position_t* HarfBuzzGlyphPositions = hb_buffer_get_glyph_positions(HarfBuzzTextBuffer, &HarfBuzzGlyphCount);
782     Вызывает OutGlyphsToRender.Reserve(OutGlyphsToRender.Num() + static_cast<int32>(HarfBuzzGlyphCount))
783     Цикл — for (uint32 HarfBuzzGlyphIndex = 0; HarfBuzzGlyphIndex < HarfBuzzGlyphCount; ++HarfBuzzGlyphIndex)
785       Объявляет — const hb_glyph_info_t& HarfBuzzGlyphInfo = HarfBuzzGlyphInfos[HarfBuzzGlyphIndex];
786       Объявляет — const hb_glyph_position_t& HarfBuzzGlyphPosition = HarfBuzzGlyphPositions[HarfBuzzGlyphIndex];
788       Объявляет — const int32 CurrentCharIndex = static_cast<int32>(HarfBuzzGlyphInfo.cluster);
789       Объявляет — const TCHAR CurrentChar = InText[CurrentCharIndex];
790       Если (!InsertSubstituteGlyphs(InText, CurrentCharIndex, ShapedGlyphFaceData, AdvanceCache, OutGlyphsToRender, LetterSpacingScaled))
792         Объявляет — const int32 CurrentGlyphEntryIndex = OutGlyphsToRender.AddDefaulted();
793         Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[CurrentGlyphEntryIndex];
794         Записывает в ShapedGlyphEntry.FontFaceData значение ShapedGlyphFaceData
795         Записывает в ShapedGlyphEntry.GlyphIndex значение HarfBuzzGlyphInfo.codepoint
796         Записывает в ShapedGlyphEntry.SourceIndex значение CurrentCharIndex
797         Записывает в ShapedGlyphEntry.XAdvance значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(HarfBuzzGlyphPosition.x_advance)
798         Записывает в ShapedGlyphEntry.YAdvance значение -FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(HarfBuzzGlyphPosition.y_advance)
799         Записывает в ShapedGlyphEntry.XOffset значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(HarfBuzzGlyphPosition.x_offset)
800         Записывает в ShapedGlyphEntry.YOffset значение -FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>(HarfBuzzGlyphPosition.y_offset)
801         Записывает в ShapedGlyphEntry.Kerning значение 0
802         Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 0
803         Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 0
804         Записывает в ShapedGlyphEntry.TextDirection значение InTextDirection
805         Записывает в ShapedGlyphEntry.bIsVisible значение !RenderCodepointAsWhitespace(CurrentChar)
808         Если (CurrentGlyphEntryIndex > 0 && bHasKerning)
810           Объявляет — FShapedGlyphEntry& PreviousShapedGlyphEntry = OutGlyphsToRender[CurrentGlyphEntryIndex - 1];
812           Если (LetterSpacingScaled != 0)
814             Обновляет PreviousShapedGlyphEntry.XAdvance операцией += с LetterSpacingScaled
816           Ветка препроцессора — #if WITH_FREETYPE
817             Если (ShapedGlyphEntry.bIsVisible)
819               Объявляет — FT_Vector KerningVector;
820               Если (KerningCache && KerningCache->FindOrCache(PreviousShapedGlyphEntry.GlyphIndex, ShapedGlyphEntry.GlyphIndex, KerningVector))
822                 Записывает в PreviousShapedGlyphEntry.Kerning значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int8>(KerningVector.x)
830     Вызывает hb_buffer_clear_contents(HarfBuzzTextBuffer)
834     Объявляет — const int32 NumGlyphsRendered = OutGlyphsToRender.Num() - InitialNumGlyphsToRender;
835     Если (NumGlyphsRendered > 0)
837       Объявляет — auto ConditionalUpdateGlyphCountsForRange = [this, InTextStart](FShapedGlyphEntry& ShapedGlyphEntry, const int32 TextStartIndex, const int32 TextEndIndex) { check(TextStartIndex <= TextEndIndex); if (ShapedGlyphEntry.NumCharactersInGlyph == 0 && ShapedGlyphEntry.NumGraphemeClustersInGlyph == 0) { ensure(TextEndIndex - TextStartIndex <= std::numeric_limits<uint8>::max()); ShapedGlyphEntry.NumCharactersInGlyph = (uint8)(TextEndIndex - TextStartIndex); if (ShapedGlyphEntry.NumCharactersInGlyph > 0) { const int32 FirstCharacterIndex = TextStartIndex - InTextStart; const int32 LastCharacterIndex = TextEndIndex - InTextStart; // Only count grapheme clusters if this glyph starts on a grapheme boundary int32 PreviousBreak = FirstCharacterIndex; { GraphemeBreakIterator->MoveToCandidateAfter(FirstCharacterIndex); PreviousBreak = GraphemeBreakIterator->MoveToPrevious(); } if (PreviousBreak == FirstCharacterIndex) { int32 CurrentBreak = LastCharacterIndex; for (CurrentBreak = GraphemeBreakIterator->MoveToCandidateAfter(FirstCharacterIndex); CurrentBreak != INDEX_NONE; CurrentBreak = GraphemeBreakIterator->MoveToNext() ) { ++ShapedGlyphEntry.NumGraphemeClustersInGlyph; if (CurrentBreak >= LastCharacterIndex) { break; } } // Only count grapheme clusters if this glyph ends on a grapheme boundary if (CurrentBreak != LastCharacterIndex) { ShapedGlyphEntry.NumGraphemeClustersInGlyph = 0; } } } } };
883       Объявляет — auto GetNextGlyphToRenderIndex = [&OutGlyphsToRender](const int32 GlyphToRenderIndex) -> int32 { FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[GlyphToRenderIndex]; int32 NextGlyphToRenderIndex = GlyphToRenderIndex + 1; // Walk forward to find the first glyph in the next cluster; the number of characters in this glyph is the difference between their two source indices for (; NextGlyphToRenderIndex < OutGlyphsToRender.Num(); ++NextGlyphToRenderIndex) { const FShapedGlyphEntry& NextShapedGlyphEntry = OutGlyphsToRender[NextGlyphToRenderIndex]; if (ShapedGlyphEntry.SourceIndex != NextShapedGlyphEntry.SourceIndex) { break; } } return NextGlyphToRenderIndex; };
902       Если (InTextDirection == TextBiDi::ETextDirection::LeftToRight)
904         Цикл — for (int32 GlyphToRenderIndex = InitialNumGlyphsToRender; GlyphToRenderIndex < OutGlyphsToRender.Num();)
906           Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[GlyphToRenderIndex];
908           Объявляет — const int32 NextGlyphToRenderIndex = GetNextGlyphToRenderIndex(GlyphToRenderIndex);
909           Если (NextGlyphToRenderIndex < OutGlyphsToRender.Num())
911             Объявляет — const FShapedGlyphEntry& NextShapedGlyphEntry = OutGlyphsToRender[NextGlyphToRenderIndex];
912             Вызывает ConditionalUpdateGlyphCountsForRange(ShapedGlyphEntry, ShapedGlyphEntry.SourceIndex, NextShapedGlyphEntry.SourceIndex)
914           Иначе
916             Вызывает ConditionalUpdateGlyphCountsForRange(ShapedGlyphEntry, ShapedGlyphEntry.SourceIndex, HarfBuzzTextSubSequenceEntry.StartIndex + HarfBuzzTextSubSequenceEntry.Length)
919           Записывает в GlyphToRenderIndex значение NextGlyphToRenderIndex
922       Иначе
924         Объявляет — int32 PreviousSourceIndex = HarfBuzzTextSubSequenceEntry.StartIndex + HarfBuzzTextSubSequenceEntry.Length;
925         Цикл — for (int32 GlyphToRenderIndex = InitialNumGlyphsToRender; GlyphToRenderIndex < OutGlyphsToRender.Num();)
927           Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[GlyphToRenderIndex];
929           Вызывает ConditionalUpdateGlyphCountsForRange(ShapedGlyphEntry, ShapedGlyphEntry.SourceIndex, PreviousSourceIndex)
930           Записывает в GlyphToRenderIndex значение GetNextGlyphToRenderIndex(GlyphToRenderIndex)
931           Записывает в PreviousSourceIndex значение ShapedGlyphEntry.SourceIndex
938   Вызывает hb_font_destroy(HarfBuzzFont)
941 Вызывает hb_buffer_destroy(HarfBuzzTextBuffer)
944 Вызывает GraphemeBreakIterator->ClearString()
```

<a id="sym-1566838"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0502

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 550 · function

```
FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0502()
```

Лямбда AST · строки 550–565

```
549 Захват лямбды — [&]
551 Если (RunningFontDataPtr)
553   Вызывает HarfBuzzTextSequence.Emplace( SplitStartIndex, // InTextStartIndex RunningTextIndex - SplitStartIndex, // InTextLength RunningFontDataPtr, // InFontDataPtr RunningFaceAndMemory, // InFaceAndMemory RunningSubFontScalingFactor // InSubFontScalingFactor )
561   Записывает в RunningFontDataPtr значение nullptr
562   Вызывает RunningFaceAndMemory.Reset()
563   Записывает в RunningSubFontScalingFactor значение 1.0f
```

<a id="sym-1566839"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0602

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 641 · function

```
FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0602(const hb_script_t InHarfBuzzScript)
```

Лямбда AST · строки 641–644

```
640 Захват лямбды — [&]
642 Записывает в SplitStartIndex значение RunningTextIndex
643 Записывает в RunningHarfBuzzScript значение InHarfBuzzScript
```

<a id="sym-1566840"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0702

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 647 · function

```
FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0702()
```

Лямбда AST · строки 647–658

```
646 Захват лямбды — [&]
648 Если (RunningHarfBuzzScript.IsSet())
650   Вызывает HarfBuzzTextSequenceEntry.SubSequence.Emplace( SplitStartIndex, // InStartIndex RunningTextIndex - SplitStartIndex, // InLength RunningHarfBuzzScript.GetValue() // InHarfBuzzScript )
656   Вызывает RunningHarfBuzzScript.Reset()
```

<a id="sym-1566841"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0802

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 661 · function

```
bool FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0802(const hb_script_t InHarfBuzzScript)
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — []
664 Возвращает InHarfBuzzScript == HB_SCRIPT_COMMON || InHarfBuzzScript == HB_SCRIPT_INHERITED || InHarfBuzzScript == HB_SCRIPT_UNKNOWN
```

<a id="sym-1566842"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0902

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 838 · function

```
FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0902(FShapedGlyphEntry& ShapedGlyphEntry, const int32 TextStartIndex, const int32 TextEndIndex)
```

Лямбда AST · строки 838–881

```
837 Захват лямбды — [this, InTextStart]
839 Вызывает check(TextStartIndex <= TextEndIndex)
841 Если (ShapedGlyphEntry.NumCharactersInGlyph == 0 && ShapedGlyphEntry.NumGraphemeClustersInGlyph == 0)
843   Вызывает ensure(TextEndIndex - TextStartIndex <= std::numeric_limits<uint8>::max())
844   Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение (uint8)(TextEndIndex - TextStartIndex)
846   Если (ShapedGlyphEntry.NumCharactersInGlyph > 0)
848     Объявляет — const int32 FirstCharacterIndex = TextStartIndex - InTextStart;
849     Объявляет — const int32 LastCharacterIndex = TextEndIndex - InTextStart;
852     Объявляет — int32 PreviousBreak = FirstCharacterIndex;
854     Вызывает GraphemeBreakIterator->MoveToCandidateAfter(FirstCharacterIndex)
855     Записывает в PreviousBreak значение GraphemeBreakIterator->MoveToPrevious()
858     Если (PreviousBreak == FirstCharacterIndex)
860       Объявляет — int32 CurrentBreak = LastCharacterIndex;
861       Цикл — for (CurrentBreak = GraphemeBreakIterator->MoveToCandidateAfter(FirstCharacterIndex); CurrentBreak != INDEX_NONE; CurrentBreak = GraphemeBreakIterator->MoveToNext() )
866         Операция — ++ShapedGlyphEntry.NumGraphemeClustersInGlyph
867         Если (CurrentBreak >= LastCharacterIndex)
869           Выходит из ближайшего цикла или switch — break;
874       Если (CurrentBreak != LastCharacterIndex)
876         Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 0
```

<a id="sym-1566843"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0a02

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 884 · function

```
int32 FSlateTextShaper::PerformHarfBuzzTextShaping::__anon84af157e0a02(const int32 GlyphToRenderIndex)
```

Лямбда AST · строки 884–899

```
883 Захват лямбды — [&OutGlyphsToRender]
885 Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender[GlyphToRenderIndex];
886 Объявляет — int32 NextGlyphToRenderIndex = GlyphToRenderIndex + 1;
889 Цикл — for (; NextGlyphToRenderIndex < OutGlyphsToRender.Num(); ++NextGlyphToRenderIndex)
891   Объявляет — const FShapedGlyphEntry& NextShapedGlyphEntry = OutGlyphsToRender[NextGlyphToRenderIndex];
892   Если (ShapedGlyphEntry.SourceIndex != NextShapedGlyphEntry.SourceIndex)
894     Выходит из ближайшего цикла или switch — break;
898 Возвращает NextGlyphToRenderIndex
```

<a id="sym-1566844"></a>

## FSlateTextShaper::InsertSubstituteGlyphs

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 949 · function

```
bool FSlateTextShaper::InsertSubstituteGlyphs(const TCHAR * InText,const int32 InCharIndex,const TSharedRef<FShapedGlyphFaceData> & InShapedGlyphFaceData,const TSharedRef<FFreeTypeAdvanceCache> & AdvanceCache,TArray<FShapedGlyphEntry> & OutGlyphsToRender,const int16 InLetterSpacingScaled)
```

AST · строки 949–1102

```
951 Объявляет — auto GetSpecifiedGlyphIndexAndAdvance = [&InShapedGlyphFaceData, &AdvanceCache](TCHAR Char, uint32& OutSpaceGlyphIndex, int16& OutSpaceXAdvance) { OutSpaceGlyphIndex = 0; OutSpaceXAdvance = 0; #if WITH_FREETYPE { TSharedPtr<FFreeTypeFace> FTFace = InShapedGlyphFaceData->FontFace.Pin(); if (FTFace.IsValid()) { OutSpaceGlyphIndex = FT_Get_Char_Index(FTFace->GetFace(), Char); FT_Fixed CachedAdvanceData = 0; if (AdvanceCache->FindOrCache(OutSpaceGlyphIndex, CachedAdvanceData)) { OutSpaceXAdvance = FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>((CachedAdvanceData + (1<<9)) >> 10); } } } #endif // WITH_FREETYPE };
972 Объявляет — const TCHAR Char = InText[InCharIndex];
974 Если (TextBiDi::IsControlCharacter(Char) || Char == TEXT('\u200B'))
977   Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender.AddDefaulted_GetRef();
978   Записывает в ShapedGlyphEntry.FontFaceData значение InShapedGlyphFaceData
979   Записывает в ShapedGlyphEntry.GlyphIndex значение 0
980   Записывает в ShapedGlyphEntry.SourceIndex значение InCharIndex
981   Записывает в ShapedGlyphEntry.XAdvance значение 0
982   Записывает в ShapedGlyphEntry.YAdvance значение 0
983   Записывает в ShapedGlyphEntry.XOffset значение 0
984   Записывает в ShapedGlyphEntry.YOffset значение 0
985   Записывает в ShapedGlyphEntry.Kerning значение 0
986   Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 1
987   Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 1
988   Записывает в ShapedGlyphEntry.TextDirection значение TextBiDi::ETextDirection::LeftToRight
989   Записывает в ShapedGlyphEntry.bIsVisible значение false
990   Возвращает true
993 Если (Char == TEXT('\t'))
995   Объявляет — uint32 SpaceGlyphIndex = 0;
996   Объявляет — int16 SpaceXAdvance = 0;
997   Вызывает GetSpecifiedGlyphIndexAndAdvance(TEXT(' '), SpaceGlyphIndex, SpaceXAdvance)
1002   Объявляет — static const int16 TabWidthInSpaces = 4;
1003   Объявляет — int16 NumSpacesToIgnore = 0;
1004   Цикл — for (int32 Idx = FMath::Max(0, InCharIndex - TabWidthInSpaces); Idx < InCharIndex; ++Idx)
1006     Записывает в NumSpacesToIgnore значение InText[Idx] == TEXT('\t') ? 0 : (NumSpacesToIgnore + 1) % TabWidthInSpaces
1009   Объявляет — const int16 NumSpacesToInsert = TabWidthInSpaces - NumSpacesToIgnore;
1010   Если (NumSpacesToInsert > 0)
1012     Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender.AddDefaulted_GetRef();
1013     Записывает в ShapedGlyphEntry.FontFaceData значение InShapedGlyphFaceData
1014     Записывает в ShapedGlyphEntry.GlyphIndex значение SpaceGlyphIndex
1015     Записывает в ShapedGlyphEntry.SourceIndex значение InCharIndex
1016     Объявляет — int32 XAdvance = (SpaceXAdvance + InLetterSpacingScaled) * NumSpacesToInsert;
1017     Вызывает ensure(XAdvance <= std::numeric_limits<int16>::max())
1018     Записывает в ShapedGlyphEntry.XAdvance значение (int16)XAdvance
1019     Записывает в ShapedGlyphEntry.YAdvance значение 0
1020     Записывает в ShapedGlyphEntry.XOffset значение 0
1021     Записывает в ShapedGlyphEntry.YOffset значение 0
1022     Записывает в ShapedGlyphEntry.Kerning значение 0
1023     Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 1
1024     Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 1
1025     Записывает в ShapedGlyphEntry.TextDirection значение TextBiDi::ETextDirection::LeftToRight
1026     Записывает в ShapedGlyphEntry.bIsVisible значение false
1029   Возвращает true
1032 Если (Char == TEXT('\u2009') || // Thin Space Char == TEXT('\u202F') || // Narrow No-Break Space Char == TEXT('\u2026'))
1037   Ветка препроцессора — #if WITH_FREETYPE
1039     Объявляет — TSharedPtr<FFreeTypeFace> FTFace = InShapedGlyphFaceData->FontFace.Pin();
1040     Если (FTFace.IsValid())
1042       Объявляет — const uint32 GlyphIndex = FT_Get_Char_Index(FTFace->GetFace(), Char);
1043       Если (GlyphIndex != 0)
1046         Возвращает false
1052   Если (Char == TEXT('\u2026'))
1055     Объявляет — uint32 DotGlyphIndex = 0;
1056     Объявляет — int16 DotXAdvance = 0;
1057     Вызывает GetSpecifiedGlyphIndexAndAdvance(TEXT('.'), DotGlyphIndex, DotXAdvance)
1060     Цикл — for (int32 Dot = 0; Dot < 3; ++Dot)
1062       Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender.AddDefaulted_GetRef();
1063       Записывает в ShapedGlyphEntry.FontFaceData значение InShapedGlyphFaceData
1064       Записывает в ShapedGlyphEntry.GlyphIndex значение DotGlyphIndex
1065       Записывает в ShapedGlyphEntry.SourceIndex значение InCharIndex
1066       Записывает в ShapedGlyphEntry.XAdvance значение DotXAdvance + InLetterSpacingScaled
1067       Записывает в ShapedGlyphEntry.YAdvance значение 0
1068       Записывает в ShapedGlyphEntry.XOffset значение 0
1069       Записывает в ShapedGlyphEntry.YOffset значение 0
1070       Записывает в ShapedGlyphEntry.Kerning значение 0
1071       Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 1
1072       Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 1
1073       Записывает в ShapedGlyphEntry.TextDirection значение TextBiDi::ETextDirection::LeftToRight
1074       Записывает в ShapedGlyphEntry.bIsVisible значение true
1077   Иначе
1080     Объявляет — uint32 SpaceGlyphIndex = 0;
1081     Объявляет — int16 SpaceXAdvance = 0;
1082     Вызывает GetSpecifiedGlyphIndexAndAdvance(TEXT(' '), SpaceGlyphIndex, SpaceXAdvance)
1084     Объявляет — FShapedGlyphEntry& ShapedGlyphEntry = OutGlyphsToRender.AddDefaulted_GetRef();
1085     Записывает в ShapedGlyphEntry.FontFaceData значение InShapedGlyphFaceData
1086     Записывает в ShapedGlyphEntry.GlyphIndex значение SpaceGlyphIndex
1087     Записывает в ShapedGlyphEntry.SourceIndex значение InCharIndex
1088     Записывает в ShapedGlyphEntry.XAdvance значение ((SpaceXAdvance + InLetterSpacingScaled) * 2) / 3
1089     Записывает в ShapedGlyphEntry.YAdvance значение 0
1090     Записывает в ShapedGlyphEntry.XOffset значение 0
1091     Записывает в ShapedGlyphEntry.YOffset значение 0
1092     Записывает в ShapedGlyphEntry.Kerning значение 0
1093     Записывает в ShapedGlyphEntry.NumCharactersInGlyph значение 1
1094     Записывает в ShapedGlyphEntry.NumGraphemeClustersInGlyph значение 1
1095     Записывает в ShapedGlyphEntry.TextDirection значение TextBiDi::ETextDirection::LeftToRight
1096     Записывает в ShapedGlyphEntry.bIsVisible значение false
1098   Возвращает true
1101 Возвращает false
```

<a id="sym-1566845"></a>

## FSlateTextShaper::InsertSubstituteGlyphs::__anon84af157e0b02

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.cpp, строка 952 · function

```
FSlateTextShaper::InsertSubstituteGlyphs::__anon84af157e0b02(TCHAR Char, uint32& OutSpaceGlyphIndex, int16& OutSpaceXAdvance)
```

Лямбда AST · строки 952–970

```
951 Захват лямбды — [&InShapedGlyphFaceData, &AdvanceCache]
953 Записывает в OutSpaceGlyphIndex значение 0
954 Записывает в OutSpaceXAdvance значение 0
955 Ветка препроцессора — #if WITH_FREETYPE
957   Объявляет — TSharedPtr<FFreeTypeFace> FTFace = InShapedGlyphFaceData->FontFace.Pin();
958   Если (FTFace.IsValid())
960     Записывает в OutSpaceGlyphIndex значение FT_Get_Char_Index(FTFace->GetFace(), Char)
962     Объявляет — FT_Fixed CachedAdvanceData = 0;
963     Если (AdvanceCache->FindOrCache(OutSpaceGlyphIndex, CachedAdvanceData))
965       Записывает в OutSpaceXAdvance значение FreeTypeUtils::Convert26Dot6ToRoundedPixel<int16>((CachedAdvanceData + (1<<9)) >> 10)
```

<a id="sym-1566846"></a>

## FShapedGlyphFaceData::FShapedGlyphFaceData

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 21 · function

```
FShapedGlyphFaceData::FShapedGlyphFaceData(TWeakPtr<FFreeTypeFace> InFontFace,const uint32 InGlyphFlags,const float InFontSize,const float InFontScale,const float InFontSkew,const EFontRasterizationMode InRasterizationMode,const int16 InSdfPpem)
```

AST · строки 21–37

```
22 Инициализирует — : FontFace(MoveTemp(InFontFace)) , GlyphFlags(InGlyphFlags) , FontSize(InFontSize) , FontScale(InFontScale) , BitmapRenderScale(1.0f) , FontSkew(InFontSkew) , RasterizationMode(InRasterizationMode) , SdfPpem(InSdfPpem)
31 Ветка препроцессора — #if WITH_FREETYPE
32   Если (TSharedPtr<FFreeTypeFace> FontFacePin = FontFace.Pin())
34     Записывает в BitmapRenderScale значение FontFacePin->GetBitmapRenderScale()
```

<a id="sym-1566847"></a>

## FSlateTextShaper::FSlateTextShaper

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 66 · prototype

```
FSlateTextShaper::FSlateTextShaper(FFreeTypeCacheDirectory * InFTCacheDirectory,FCompositeFontCache * InCompositeFontCache,FSlateFontRenderer * InFontRenderer,FSlateFontCache * InFontCache)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566827)

<a id="sym-1566848"></a>

## FSlateTextShaper::ShapeBidirectionalText

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 68 · prototype

```
FShapedGlyphSequenceRef FSlateTextShaper::ShapeBidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod TextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566829)

<a id="sym-1566849"></a>

## FSlateTextShaper::ShapeUnidirectionalText

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 70 · prototype

```
FShapedGlyphSequenceRef FSlateTextShaper::ShapeUnidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod TextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566830)

<a id="sym-1566850"></a>

## FSlateTextShaper::FlushCache

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 73 · prototype

```
void FSlateTextShaper::FlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566828)

Комментарий исходника

```
Get rid of the harfbuzz font cache, wich store the harfbuzz fonts.
```

<a id="sym-1566851"></a>

## FSlateTextShaper::PerformTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 76 · prototype

```
void FSlateTextShaper::PerformTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod TextShapingMethod,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566831)

<a id="sym-1566852"></a>

## FSlateTextShaper::FinalizeTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 78 · prototype

```
FShapedGlyphSequenceRef FSlateTextShaper::FinalizeTextShaping(TArray<FShapedGlyphEntry> InGlyphsToRender,const FSlateFontInfo & InFontInfo,const float InFontScale,const FShapedGlyphSequence::FSourceTextRange & InSourceTextRange) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566834)

<a id="sym-1566853"></a>

## FSlateTextShaper::PerformKerningOnlyTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 81 · prototype

```
void FSlateTextShaper::PerformKerningOnlyTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566835)

<a id="sym-1566854"></a>

## FSlateTextShaper::PerformHarfBuzzTextShaping

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 85 · prototype

```
void FSlateTextShaper::PerformHarfBuzzTextShaping(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,TArray<FShapedGlyphEntry> & OutGlyphsToRender,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566837)

<a id="sym-1566855"></a>

## FSlateTextShaper::InsertSubstituteGlyphs

Source/Runtime/SlateCore/Private/Fonts/SlateTextShaper.h, строка 88 · prototype

```
bool FSlateTextShaper::InsertSubstituteGlyphs(const TCHAR * InText,const int32 InCharIndex,const TSharedRef<FShapedGlyphFaceData> & InShapedGlyphFaceData,const TSharedRef<FFreeTypeAdvanceCache> & AdvanceCache,TArray<FShapedGlyphEntry> & OutGlyphsToRender,const int16 InLetterSpacingScaled=0)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566844)

<a id="sym-1566856"></a>

## FUnicodeBlockRange::GetUnicodeBlockRanges

Source/Runtime/SlateCore/Private/Fonts/UnicodeBlockRange.cpp, строка 5 · function

```
TArrayView<const FUnicodeBlockRange> FUnicodeBlockRange::GetUnicodeBlockRanges()
```

AST с фрагментами · строки 5–14

```
7 Объявляет — static const FUnicodeBlockRange UnicodeBlockRanges[] = { #define REGISTER_UNICODE_BLOCK_RANGE(LOWERBOUND, UPPERBOUND, SYMBOLNAME, LOCTEXT_KEY, LOCTEXT_LITERAL) { EUnicodeBlockRange::SYMBOLNAME, TEXT(LOCTEXT_KEY), TEXT(LOCTEXT_LITERAL), LOWERBOUND, UPPERBOUND }, #include "Fonts/UnicodeBlockRange.inl" #undef REGISTER_UNICODE_BLOCK_RANGE };
13 Возвращает UnicodeBlockRanges
```

<a id="sym-1566857"></a>

## FUnicodeBlockRange::GetUnicodeBlockRange

Source/Runtime/SlateCore/Private/Fonts/UnicodeBlockRange.cpp, строка 16 · function

```
FUnicodeBlockRange FUnicodeBlockRange::GetUnicodeBlockRange(const EUnicodeBlockRange InBlockIndex)
```

AST · строки 16–20

```
18 Объявляет — TArrayView<const FUnicodeBlockRange> UnicodeBlockRanges = GetUnicodeBlockRanges();
19 Возвращает UnicodeBlockRanges[(int32)InBlockIndex]
```

<a id="sym-1566858"></a>

## FDragDropOperation::FDragDropOperation

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 12 · function

```
FDragDropOperation::FDragDropOperation()
```

AST · строки 12–15

```
13 Инициализирует — : bCreateNewWindow(true)
14 Пустое тело функции.
```

<a id="sym-1566859"></a>

## FDragDropOperation::~FDragDropOperation

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 17 · function

```
FDragDropOperation::~FDragDropOperation()
```

Передаёт управление DestroyCursorDecoratorWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает DestroyCursorDecoratorWindow()
```

<a id="sym-1566860"></a>

## FDragDropOperation::OnDrop

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 26 · function

```
void FDragDropOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

Передаёт управление DestroyCursorDecoratorWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает DestroyCursorDecoratorWindow()
```

<a id="sym-1566861"></a>

## FDragDropOperation::OnDragged

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 31 · function

```
void FDragDropOperation::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 31–47

```
33 Если (CursorDecoratorWindow.IsValid())
35   Объявляет — FSlateApplicationBase& SlateApplication = FSlateApplicationBase::Get();
37   Объявляет — FVector2f Position = DragDropEvent.GetScreenSpacePosition() + FSlateApplicationBase::Get().GetCursorSize();
39   Если (Position != CursorDecoratorWindow->GetPositionInScreen())
41     Объявляет — FSlateRect Anchor(Position.X, Position.Y, Position.X, Position.Y);
42     Записывает в Position значение SlateApplication.CalculateTooltipWindowPosition(Anchor, CursorDecoratorWindow->GetDesiredSizeDesktopPixels(), false)
45   Вызывает CursorDecoratorWindow->MoveWindowTo(Position)
```

<a id="sym-1566862"></a>

## FDragDropOperation::OnCursorQuery

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 49 · function

```
FCursorReply FDragDropOperation::OnCursorQuery()
```

AST · строки 49–62

```
51 Если ( MouseCursorOverride.IsSet() )
53   Возвращает FCursorReply::Cursor( MouseCursorOverride.GetValue() )
56 Если ( MouseCursor.IsSet() )
58   Возвращает FCursorReply::Cursor(MouseCursor.GetValue())
61 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1566863"></a>

## FDragDropOperation::SetDecoratorVisibility

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 64 · function

```
void FDragDropOperation::SetDecoratorVisibility(bool bVisible)
```

AST · строки 64–93

```
66 Если (CursorDecoratorWindow.IsValid())
68   Если (bVisible)
70     Вызывает CursorDecoratorWindow->ShowWindow()
72   Иначе
74     Вызывает CursorDecoratorWindow->HideWindow()
77 Иначе
77   Если ( bCreateNewWindow == false )
79     Объявляет — TSharedPtr<SWidget> DecoratorToUse = GetDefaultDecorator();
81     Если ( DecoratorToUse.IsValid() )
83       Если ( bVisible )
85         Вызывает DecoratorToUse->SetVisibility(EVisibility::HitTestInvisible)
87       Иначе
89         Вызывает DecoratorToUse->SetVisibility(EVisibility::Hidden)
```

<a id="sym-1566864"></a>

## FDragDropOperation::SetCursorOverride

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 95 · function

```
void FDragDropOperation::SetCursorOverride(TOptional<EMouseCursor::Type> CursorType)
```

Выполняет присваивание MouseCursorOverride из CursorType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в MouseCursorOverride значение CursorType
```

<a id="sym-1566865"></a>

## FDragDropOperation::Construct

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 104 · function

```
void FDragDropOperation::Construct()
```

AST · строки 104–110

```
106 Если ( bCreateNewWindow )
108   Вызывает CreateCursorDecoratorWindow()
```

<a id="sym-1566866"></a>

## FDragDropOperation::CreateCursorDecoratorWindow

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 112 · function

```
void FDragDropOperation::CreateCursorDecoratorWindow()
```

AST · строки 112–123

```
114 Объявляет — TSharedPtr<SWidget> DecoratorToUse = GetDefaultDecorator();
116 Если ( DecoratorToUse.IsValid() )
118   Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
119   Вызывает CursorDecoratorWindow->SetContent(DecoratorToUse.ToSharedRef())
121   Вызывает FSlateApplicationBase::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), true)
```

<a id="sym-1566867"></a>

## FDragDropOperation::DestroyCursorDecoratorWindow

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 125 · function

```
void FDragDropOperation::DestroyCursorDecoratorWindow()
```

AST · строки 125–132

```
127 Если (CursorDecoratorWindow.IsValid())
129   Вызывает CursorDecoratorWindow->RequestDestroyWindow()
130   Вызывает CursorDecoratorWindow.Reset()
```

<a id="sym-1566868"></a>

## FExternalDragOperation::NewText

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 138 · function

```
TSharedRef<FExternalDragOperation> FExternalDragOperation::NewText(FString InText)
```

AST · строки 138–145

```
140 Объявляет — TSharedRef<FExternalDragOperation> Operation = MakeShareable(new FExternalDragOperation);
141 Записывает в Operation->DragType значение DragText
142 Записывает в Operation->DraggedText значение MoveTemp(InText)
143 Вызывает Operation->Construct()
144 Возвращает Operation
```

<a id="sym-1566869"></a>

## FExternalDragOperation::NewFiles

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 147 · function

```
TSharedRef<FExternalDragOperation> FExternalDragOperation::NewFiles(TArray<FString> InFileNames)
```

AST · строки 147–154

```
149 Объявляет — TSharedRef<FExternalDragOperation> Operation = MakeShareable(new FExternalDragOperation);
150 Записывает в Operation->DragType значение DragFiles
151 Записывает в Operation->DraggedFileNames значение MoveTemp(InFileNames)
152 Вызывает Operation->Construct()
153 Возвращает Operation
```

<a id="sym-1566870"></a>

## FExternalDragOperation::NewOperation

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 156 · function

```
TSharedRef<FExternalDragOperation> FExternalDragOperation::NewOperation(FString InText,TArray<FString> InFileNames)
```

AST · строки 156–164

```
158 Объявляет — TSharedRef<FExternalDragOperation> Operation = MakeShareable(new FExternalDragOperation);
159 Записывает в Operation->DragType значение 0 | (InText.IsEmpty() ? 0 : DragText) | (InFileNames.Num() == 0 ? 0 : DragFiles)
160 Записывает в Operation->DraggedText значение MoveTemp(InText)
161 Записывает в Operation->DraggedFileNames значение MoveTemp(InFileNames)
162 Вызывает Operation->Construct()
163 Возвращает Operation
```

<a id="sym-1566871"></a>

## FGameDragDropOperation::FGameDragDropOperation

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 170 · function

```
FGameDragDropOperation::FGameDragDropOperation()
```

AST · строки 170–174

```
171 Инициализирует — : DecoratorPosition(0,0)
173 Записывает в bCreateNewWindow значение false
```

<a id="sym-1566872"></a>

## FGameDragDropOperation::GetDecoratorPosition

Source/Runtime/SlateCore/Private/Input/DragAndDrop.cpp, строка 176 · function

```
FVector2D FGameDragDropOperation::GetDecoratorPosition() const
```

AST · строки 176–179

```
178 Возвращает DecoratorPosition
```

<a id="sym-1566873"></a>

## FTouchKeySet::StandardSet

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 15 · prototype

```
const FTouchKeySet FTouchKeySet::StandardSet(EKeys::LeftMouseButton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566874"></a>

## FTouchKeySet::EmptySet

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 16 · prototype

```
const FTouchKeySet FTouchKeySet::EmptySet(EKeys::Invalid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1566875"></a>

## FInputEvent::~FInputEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 18 · prototype

```
FInputEvent::~FInputEvent()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566876"></a>

## FInputEvent::FindGeometry

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 20 · function

```
FGeometry FInputEvent::FindGeometry(const TSharedRef<SWidget> & WidgetToFind) const
```

AST · строки 20–23

```
22 Возвращает EventPath->FindArrangedWidget(WidgetToFind).Get(FArrangedWidget::GetNullWidget()).Geometry
```

<a id="sym-1566877"></a>

## FInputEvent::GetWindow

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 25 · function

```
TSharedRef<SWindow> FInputEvent::GetWindow() const
```

Возвращает результат EventPath->GetWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает EventPath->GetWindow()
```

<a id="sym-1566878"></a>

## FInputEvent::ToText

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 30 · function

```
FText FInputEvent::ToText() const
```

Возвращает результат NSLOCTEXT с аргументами "Events", "Unimplemented", "Unimplemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает NSLOCTEXT("Events", "Unimplemented", "Unimplemented")
```

<a id="sym-1566879"></a>

## FInputEvent::IsPointerEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 35 · function

```
bool FInputEvent::IsPointerEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-1566880"></a>

## FInputEvent::IsKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 40 · function

```
bool FInputEvent::IsKeyEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-1566881"></a>

## FCharacterEvent::~FCharacterEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 45 · prototype

```
FCharacterEvent::~FCharacterEvent()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566882"></a>

## FCharacterEvent::ToText

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 47 · function

```
FText FCharacterEvent::ToText() const
```

AST · строки 47–50

```
49 Возвращает FText::Format( NSLOCTEXT("Events", "Char", "Char({0})"), FText::FromString(FString::ConstructFromPtrSize(&Character, 1)) )
```

<a id="sym-1566883"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 52 · function

```
FKeyEvent::FKeyEvent()
```

AST · строки 52–58

```
53 Инициализирует — : FInputEvent(FModifierKeysState(), 0, false) , Key() , CharacterCode(0) , KeyCode(0)
57 Пустое тело функции.
```

<a id="sym-1566884"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 60 · function

```
FKeyEvent::FKeyEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const uint32 InUserIndex,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode)
```

AST · строки 60–72

```
67 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, bInIsRepeat) , Key(InKey) , CharacterCode(InCharacterCode) , KeyCode(InKeyCode)
71 Пустое тело функции.
```

<a id="sym-1566885"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 74 · function

```
FKeyEvent::FKeyEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode,const TOptional<int32> InOptionalSlateUserIndex)
```

AST · строки 74–91

```
82 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, bInIsRepeat) , Key(InKey) , CharacterCode(InCharacterCode) , KeyCode(InKeyCode)
87 Если (InOptionalSlateUserIndex.IsSet())
89   Записывает в UserIndex значение InOptionalSlateUserIndex.GetValue()
```

<a id="sym-1566886"></a>

## FKeyEvent::~FKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 93 · prototype

```
FKeyEvent::~FKeyEvent()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566887"></a>

## FKeyEvent::ToText

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 95 · function

```
FText FKeyEvent::ToText() const
```

AST · строки 95–98

```
97 Возвращает FText::Format( NSLOCTEXT("Events", "Key", "Key({0})"), Key.GetDisplayName() )
```

<a id="sym-1566888"></a>

## FKeyEvent::IsKeyEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 100 · function

```
bool FKeyEvent::IsKeyEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-1566889"></a>

## FAnalogInputEvent::~FAnalogInputEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 105 · prototype

```
FAnalogInputEvent::~FAnalogInputEvent()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566890"></a>

## FAnalogInputEvent::ToText

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 107 · function

```
FText FAnalogInputEvent::ToText() const
```

AST · строки 107–110

```
109 Возвращает FText::Format(NSLOCTEXT("Events", "AnalogInput", "AnalogInput(key:{0}, value:{1}"), GetKey().GetDisplayName(), AnalogValue)
```

<a id="sym-1566891"></a>

## FPointerEvent::~FPointerEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 112 · prototype

```
FPointerEvent::~FPointerEvent()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1566892"></a>

## FPointerEvent::ToText

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 114 · function

```
FText FPointerEvent::ToText() const
```

AST · строки 114–117

```
116 Возвращает FText::Format( NSLOCTEXT("Events", "Pointer", "Pointer(key:{0}, pos:{1}x{2}, delta:{3}x{4})"), EffectingButton.GetDisplayName(), ScreenSpacePosition.X, ScreenSpacePosition.Y, CursorDelta.X, CursorDelta.Y)
```

<a id="sym-1566893"></a>

## FPointerEvent::IsPointerEvent

Source/Runtime/SlateCore/Private/Input/Events.cpp, строка 119 · function

```
bool FPointerEvent::IsPointerEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–122

```
121 Возвращает true
```

<a id="sym-1566894"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHittestDebug,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1566895"></a>

## ClosestPointOnSlateRotatedRect

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 49 · function

```
FVector2f ClosestPointOnSlateRotatedRect(const FVector2f & Point,const FSlateRotatedRect & RotatedRect)
```

AST · строки 49–83

```
52 Если (RotatedRect.IsUnderLocation(Point))
54   Возвращает Point
57 Объявляет — const static int32 NumOfCorners = 4;
58 Объявляет — FVector2f Corners[NumOfCorners];
59 Записывает в Corners[0] значение RotatedRect.TopLeft
60 Записывает в Corners[1] значение Corners[0] + RotatedRect.ExtentX
61 Записывает в Corners[2] значение Corners[1] + RotatedRect.ExtentY
62 Записывает в Corners[3] значение Corners[0] + RotatedRect.ExtentY
64 Объявляет — FVector2f RetPoint = FVector2f::ZeroVector;
65 Объявляет — float ClosestDistSq = FLT_MAX;
66 Цикл — for (int32 i = 0; i < NumOfCorners; ++i)
69   Объявляет — const FVector2f ClosestPoint = FMath::ClosestPointOnSegment2D(Point, Corners[i], Corners[(i + 1) % NumOfCorners]);
72   Объявляет — const float TestDist = FVector2f::DistSquared(Point, ClosestPoint);
75   Если (TestDist < ClosestDistSq)
77     Записывает в RetPoint значение FVector2f(UE_REAL_TO_FLOAT(ClosestPoint.X), UE_REAL_TO_FLOAT(ClosestPoint.Y))
78     Записывает в ClosestDistSq значение TestDist
82 Возвращает RetPoint
```

<a id="sym-1566896"></a>

## DistanceSqToSlateRotatedRect

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 85 · function

```
float DistanceSqToSlateRotatedRect(const FVector2f & Point,const FSlateRotatedRect & RotatedRect)
```

AST · строки 85–88

```
87 Возвращает FVector2f::DistSquared(ClosestPointOnSlateRotatedRect(Point, RotatedRect), Point)
```

<a id="sym-1566897"></a>

## IsOverlappingSlateRotatedRect

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 90 · function

```
bool IsOverlappingSlateRotatedRect(const FVector2f & Point,const float Radius,const FSlateRotatedRect & RotatedRect)
```

AST · строки 90–93

```
92 Возвращает DistanceSqToSlateRotatedRect( Point, RotatedRect ) <= (Radius * Radius)
```

<a id="sym-1566898"></a>

## ContainsInteractableWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 95 · function

```
bool ContainsInteractableWidget(const TArray<FWidgetAndPointer> & PathToTest)
```

AST · строки 95–106

```
97 Цикл — for (int32 i = PathToTest.Num() - 1; i >= 0; --i)
99   Объявляет — const FWidgetAndPointer& WidgetAndPointer = PathToTest[i];
100   Если (WidgetAndPointer.Widget->IsInteractable())
102     Возвращает true
105 Возвращает false
```

<a id="sym-1566899"></a>

## FHittestGrid::FWidgetIndex::GetWidgetData

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 114 · function

```
const FHittestGrid::FWidgetData & FHittestGrid::FWidgetIndex::GetWidgetData() const
```

Границы Ctags · строки 114–118

```
116 Вызывает check(Grid->WidgetArray.IsValidIndex(WidgetIndex))
117 Возвращает Grid->WidgetArray[WidgetIndex]
```

<a id="sym-1566900"></a>

## FHittestGrid::FGridTestingParams::FGridTestingParams

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 126 · function

```
FHittestGrid::FGridTestingParams::FGridTestingParams()
```

AST · строки 126–131

```
127 Инициализирует — : CellCoord(-1, -1) , CursorPositionInGrid(FVector2f::ZeroVector) , Radius(-1.0f) , bTestWidgetIsInteractive(false)
131 Пустое тело функции.
```

<a id="sym-1566901"></a>

## FHittestGrid::FCell::AddIndex

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 143 · function

```
void FHittestGrid::FCell::AddIndex(int32 WidgetIndex)
```

Границы Ctags · строки 143–147

```
145 Вызывает check(!WidgetIndexes.Contains(WidgetIndex))
146 Вызывает WidgetIndexes.Add(WidgetIndex)
```

<a id="sym-1566902"></a>

## FHittestGrid::FCell::RemoveIndex

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 149 · function

```
void FHittestGrid::FCell::RemoveIndex(int32 WidgetIndex)
```

Передаёт управление WidgetIndexes.RemoveSingleSwap с аргументами WidgetIndex. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 149–152

```
151 Вызывает WidgetIndexes.RemoveSingleSwap(WidgetIndex)
```

<a id="sym-1566903"></a>

## FHittestGrid::FCell::Reset

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 154 · function

```
void FHittestGrid::FCell::Reset()
```

Передаёт управление WidgetIndexes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 154–157

```
156 Вызывает WidgetIndexes.Reset()
```

<a id="sym-1566904"></a>

## FHittestGrid::FHittestGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 163 · function

```
FHittestGrid::FHittestGrid()
```

AST · строки 163–179

```
164 Инициализирует — : WidgetMap() , WidgetArray() , Cells() , AppendedGridArray() , Owner(nullptr) , CullingRect() , NumCells(0, 0) , GridOrigin(0, 0) , GridSize(0, 0) , CurrentUserIndex(INDEX_NONE) , PaintToHitTestTransform() // Default identity #if WITH_SLATE_DEBUGGING , LastNavigationMethod()
178 Пустое тело функции.
```

<a id="sym-1566905"></a>

## FHittestGrid::IsWidgetDataInLayerRange

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 181 · function

```
bool FHittestGrid::IsWidgetDataInLayerRange(const FWidgetData & WidgetData,const TInterval<int32> & LayerRange)
```

AST · строки 181–187

```
184 Объявляет — int32 WidgetLayer = static_cast<int32>(WidgetData.PrimarySort);
186 Возвращает LayerRange.Min <= WidgetLayer && LayerRange.Max > WidgetLayer
```

<a id="sym-1566906"></a>

## FHittestGrid::GetBubblePath

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 189 · function

```
TArray<FWidgetAndPointer> FHittestGrid::GetBubblePath(UE::Slate::FDeprecateVector2DParameter DesktopSpaceCoordinate,float CursorRadius,bool bIgnoreEnabledStatus,int32 UserIndex,TInterval<int32> LayerRange)
```

AST · строки 189–265

```
191 Вызывает checkSlow(IsInGameThread())
193 Объявляет — const FVector2f CursorPositionInGrid = DesktopSpaceCoordinate - GridOrigin;
195 Если (WidgetArray.Num() > 0 && Cells.Num() > 0)
197   Объявляет — FGridTestingParams TestingParams;
198   Записывает в TestingParams.CursorPositionInGrid значение CursorPositionInGrid
199   Записывает в TestingParams.CellCoord значение GetCellCoordinate(CursorPositionInGrid)
200   Записывает в TestingParams.Radius значение 0.0f
201   Записывает в TestingParams.bTestWidgetIsInteractive значение false
204   Объявляет — const FIndexAndDistance BestHit = GetHitIndexFromCellIndex(TestingParams);
205   Если (BestHit.IsValid())
207     Объявляет — const FWidgetData& BestHitWidgetData = BestHit.GetWidgetData();
208     Объявляет — const TSharedPtr<SWidget> FirstHitWidget = BestHitWidgetData.GetWidget();
210     Если (FirstHitWidget.IsValid() && IsCompatibleUserIndex(UserIndex, BestHitWidgetData.UserIndex))
212       Объявляет — TArray<FWidgetAndPointer> Path;
214       Объявляет — TSharedPtr<SWidget> CurWidget = FirstHitWidget;
215       Цикл с условием — while (CurWidget.IsValid())
217         Объявляет — FGeometry DesktopSpaceGeometry = CurWidget->GetPaintSpaceGeometry();
218         Вызывает DesktopSpaceGeometry.AppendTransform(FSlateLayoutTransform(GridOrigin - GridWindowOrigin))
220         Если (IsWidgetDataInLayerRange(BestHitWidgetData, LayerRange))
222           Вызывает Path.Emplace(FArrangedWidget(CurWidget.ToSharedRef(), DesktopSpaceGeometry))
225         Записывает в CurWidget значение CurWidget->Advanced_GetPaintParentWidget()
228       Если (Path.IsEmpty() || !Path.Last().Widget->Advanced_IsWindow())
230         Возвращает TArray<FWidgetAndPointer>()
233       Вызывает Algo::Reverse(Path)
235       Объявляет — bool bRemovedDisabledWidgets = false;
236       Если (!bIgnoreEnabledStatus)
241         Объявляет — const int32 DisabledWidgetIndex = Path.IndexOfByPredicate([](const FArrangedWidget& SomeWidget) { return !SomeWidget.Widget->IsEnabled(); });
242         Если (DisabledWidgetIndex != INDEX_NONE)
244           Записывает в bRemovedDisabledWidgets значение true
245           Вызывает Path.RemoveAt(DisabledWidgetIndex, Path.Num() - DisabledWidgetIndex)
249       Если (!bRemovedDisabledWidgets && Path.Num() > 0)
251         Если (BestHitWidgetData.CustomPath.IsValid())
253           Объявляет — FVector2d DesktopSpaceCoordinate2d(DesktopSpaceCoordinate.X, DesktopSpaceCoordinate.Y);
254           Объявляет — TArray<FWidgetAndPointer> BubblePathExtension = BestHitWidgetData.CustomPath.Pin()->GetBubblePathAndVirtualCursors(FirstHitWidget->GetTickSpaceGeometry(), DesktopSpaceCoordinate2d, bIgnoreEnabledStatus);
255           Вызывает Path.Append(MoveTemp(BubblePathExtension))
259       Возвращает Path
264 Возвращает TArray<FWidgetAndPointer>()
```

<a id="sym-1566907"></a>

## FHittestGrid::GetBubblePath::__anona580f3ce0102

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 241 · function

```
FHittestGrid::GetBubblePath::__anona580f3ce0102(const FArrangedWidget& SomeWidget)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Возвращает !SomeWidget.Widget->IsEnabled()
```

<a id="sym-1566908"></a>

## FHittestGrid::SetHittestArea

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 267 · function

```
bool FHittestGrid::SetHittestArea(const UE::Slate::FDeprecateVector2DParameter & HittestPositionInDesktop,const UE::Slate::FDeprecateVector2DParameter & HittestDimensions,const UE::Slate::FDeprecateVector2DParameter & HitestOffsetInWindow)
```

AST · строки 267–297

```
269 Объявляет — bool bWasCleared = false;
272 Если (GridSize != HittestDimensions)
274   Записывает в GridSize значение HittestDimensions
275   Записывает в NumCells значение FIntPoint(FMath::CeilToInt(GridSize.X / CellSize.X), FMath::CeilToInt(GridSize.Y / CellSize.Y))
277   Объявляет — const int32 NewTotalCells = NumCells.X * NumCells.Y;
278   Если (NewTotalCells < 0)
280     Вызывает ensureMsgf(false, TEXT("The gridsize is invalid. (%f, %f) (%d, %d)"), GridSize.X, GridSize.Y, NumCells.X, NumCells.Y)
281     Записывает в GridSize значение FVector2f(0.f, 0.f)
282     Записывает в NumCells значение 0
283     Вызывает ClearInternal(0)
285   Иначе
287     Вызывает ClearInternal(NewTotalCells)
290   Записывает в bWasCleared значение true
293 Записывает в GridOrigin значение HittestPositionInDesktop
294 Записывает в GridWindowOrigin значение HitestOffsetInWindow
296 Возвращает bWasCleared
```

<a id="sym-1566909"></a>

## FHittestGrid::Clear

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 299 · function

```
void FHittestGrid::Clear()
```

AST · строки 299–303

```
301 Объявляет — const int32 TotalCells = Cells.Num();
302 Вызывает ClearInternal(TotalCells)
```

<a id="sym-1566910"></a>

## FHittestGrid::ClearInternal

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 305 · function

```
void FHittestGrid::ClearInternal(int32 TotalCells)
```

AST · строки 305–317

```
307 Ветка препроцессора — #if UE_SLATE_ENABLE_HITTEST_STATS
308   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateHTG_Clear)
310 Перебор — for (FCell& Cell : Cells)
311   Вызывает Cell.Reset()
312 Вызывает Cells.SetNumZeroed(TotalCells)
314 Вызывает WidgetMap.Reset()
315 Вызывает WidgetArray.Reset()
316 Вызывает AppendedGridArray.Reset()
```

<a id="sym-1566911"></a>

## FHittestGrid::FindNextFocusableWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 319 · function

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

AST · строки 319–326

```
321 Если (GEnableNavigationExperimental)
323   Возвращает FindNextFocusableWidgetExperimental(StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex)
325 Возвращает FindNextFocusableWidgetDefault(StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex)
```

<a id="sym-1566912"></a>

## UE::Slate::Private::IsParentsEnabled

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 334 · function

```
bool UE::Slate::Private::IsParentsEnabled(const SWidget * Widget)
```

AST · строки 334–345

```
336 Цикл с условием — while (Widget)
338   Если (!Widget->IsEnabled())
340     Возвращает false
342   Записывает в Widget значение Widget->Advanced_GetPaintParentWidget().Get()
344 Возвращает true
```

<a id="sym-1566913"></a>

## FHittestGrid::FindFocusableWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 366 · function

```
TSharedPtr<SWidget> FHittestGrid::FindFocusableWidget(FSlateRect WidgetRect,const FSlateRect SweptRect,int32 AxisIndex,int32 Increment,const EUINavigation Direction,const FNavigationReply & NavigationReply,TCompareFunc CompareFunc,TSourceSideFunc SourceSideFunc,TDestSideFunc DestSideFunc,int32 UserIndex,TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult> * IntermediateResultsPtr,TSet<TSharedPtr<SWidget>> * DisabledDestinations) const
```

AST · строки 366–571

```
368 Объявляет — FIntPoint CurrentCellPoint = GetCellCoordinate(WidgetRect.GetCenter());
370 Объявляет — int32 StartingIndex = CurrentCellPoint[AxisIndex];
372 Объявляет — float CurrentSourceSide = SourceSideFunc(WidgetRect);
374 Объявляет — int32 StrideAxis, StrideAxisMin, StrideAxisMax;
377 Если (NumCells.X < 1 || NumCells.Y < 1)
379   Возвращает TSharedPtr<SWidget>()
382 Если (AxisIndex == 0)
384   Записывает в StrideAxis значение 1
385   Записывает в StrideAxisMin значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Top / CellSize.Y), 0), NumCells.Y - 1)
386   Записывает в StrideAxisMax значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Bottom / CellSize.Y), 0), NumCells.Y - 1)
388 Иначе
390   Записывает в StrideAxis значение 0
391   Записывает в StrideAxisMin значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Left / CellSize.X), 0), NumCells.X - 1)
392   Записывает в StrideAxisMax значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Right / CellSize.X), 0), NumCells.X - 1)
395 Объявляет — bool bWrapped = false;
396 Цикл с условием — while (CurrentCellPoint[AxisIndex] >= 0 && CurrentCellPoint[AxisIndex] < NumCells[AxisIndex])
398   Объявляет — FIntPoint StrideCellPoint = CurrentCellPoint;
399   Объявляет — int32 CurrentCellProcessed = CurrentCellPoint[AxisIndex];
402   Обновляет CurrentCellPoint[AxisIndex] операцией += с Increment
404   Объявляет — FSlateRect BestWidgetRect;
405   Объявляет — TSharedPtr<SWidget> BestWidget = TSharedPtr<SWidget>();
407   Цикл — for (StrideCellPoint[StrideAxis] = StrideAxisMin; StrideCellPoint[StrideAxis] <= StrideAxisMax; ++StrideCellPoint[StrideAxis])
409     Объявляет — FCollapsedWidgetsArray WidgetIndexes;
410     Вызывает GetCollapsedWidgets(WidgetIndexes, StrideCellPoint.X, StrideCellPoint.Y)
412     Цикл — for (int32 i = WidgetIndexes.Num() - 1; i >= 0; --i)
414       Объявляет — const FWidgetData& TestCandidate = WidgetIndexes[i].GetWidgetData();
415       Объявляет — const TSharedPtr<SWidget> TestWidget = TestCandidate.GetWidget();
416       Если (!TestWidget.IsValid())
418         Переходит к следующей итерации — continue;
421       Если (!IsCompatibleUserIndex(UserIndex, TestCandidate.UserIndex))
423         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::NotCompatibleWithUserIndex)
424         Переходит к следующей итерации — continue;
427       Объявляет — FGeometry TestCandidateGeo = TestWidget->GetPaintSpaceGeometry();
428       Вызывает TestCandidateGeo.AppendTransform(FSlateLayoutTransform(-GridWindowOrigin))
429       Объявляет — const FSlateRect TestCandidateRect = TestCandidateGeo.GetRenderBoundingRect();
430       Если (!(CompareFunc(DestSideFunc(TestCandidateRect), CurrentSourceSide) && FSlateRect::DoRectanglesIntersect(SweptRect, TestCandidateRect)))
432         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::DoesNotIntersect)
433         Переходит к следующей итерации — continue;
436       Если (BestWidget.IsValid())
438         Объявляет — const float BestDestSide = DestSideFunc(BestWidgetRect);
439         Объявляет — const float TestDestSide = DestSideFunc(TestCandidateRect);
442         Если (!CompareFunc(BestDestSide, TestDestSide))
444           Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::PreviousWidgetIsBetter)
445           Переходит к следующей итерации — continue;
450         Если (CompareFunc(TestDestSide, BestDestSide))
452           Объявляет — const float BestDistSq = FVector2f::DistSquared(WidgetRect.GetCenter(), BestWidgetRect.GetCenter());
453           Объявляет — const float TestDistSq = FVector2f::DistSquared(WidgetRect.GetCenter(), TestCandidateRect.GetCenter());
454           Если (TestDistSq >= BestDistSq)
456             Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::PreviousWidgetIsBetter)
457             Переходит к следующей итерации — continue;
463       Если (NavigationReply.GetBoundaryRule() != EUINavigationRule::Escape && NavigationReply.GetHandler().IsValid() && !IsDescendantOf(NavigationReply.GetHandler().Get(), TestCandidate))
467         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::NotADescendant)
468         Переходит к следующей итерации — continue;
471       Если (!TestWidget->IsEnabled())
473         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::Disabled)
474         Переходит к следующей итерации — continue;
477       Если (!TestWidget->SupportsKeyboardFocus())
479         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::DoesNotSuportKeyboardFocus)
480         Переходит к следующей итерации — continue;
483       Если (DisabledDestinations->Contains(TestWidget))
485         Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::ParentDisabled)
486         Переходит к следующей итерации — continue;
489       Записывает в BestWidgetRect значение TestCandidateRect
490       Записывает в BestWidget значение TestWidget
491       Вызывает AddToNextFocusableWidgetCondidateDebugResults(TestWidget, HittestGridDebuggingText::Valid)
495   Если (BestWidget.IsValid())
498     Если (CompareFunc(DestSideFunc(BestWidgetRect), SourceSideFunc(SweptRect)))
500       Выбор ветви — switch (NavigationReply.GetBoundaryRule())
502         Ветка EUINavigationRule::Explicit
503           Возвращает NavigationReply.GetFocusRecipient()
504         Ветка EUINavigationRule::Custom
505         Ветка EUINavigationRule::CustomBoundary
507           Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
508           Если (FocusDelegate.IsBound())
510             Возвращает FocusDelegate.Execute(Direction)
512           Возвращает TSharedPtr<SWidget>()
514         Ветка EUINavigationRule::Stop
515           Возвращает TSharedPtr<SWidget>()
516         Ветка EUINavigationRule::Wrap
517           Записывает в CurrentSourceSide значение DestSideFunc(SweptRect)
518           Объявляет — FVector2f SampleSpot = WidgetRect.GetCenter();
519           Записывает в SampleSpot[AxisIndex] значение CurrentSourceSide
520           Записывает в CurrentCellPoint значение GetCellCoordinate(SampleSpot)
521           Записывает в bWrapped значение true
522           Выходит из ближайшего цикла или switch — break;
528     Если (!UE::Slate::Private::IsParentsEnabled(BestWidget.Get()))
531       Вызывает DisabledDestinations->Add(BestWidget)
532       Возвращает FindFocusableWidget(WidgetRect, SweptRect, AxisIndex, Increment, Direction, NavigationReply, CompareFunc, SourceSideFunc, DestSideFunc, UserIndex, IntermediateResultsPtr, DisabledDestinations)
534     Иначе
536       Возвращает BestWidget
541   Если (bWrapped && StartingIndex == CurrentCellProcessed)
541     Выходит из ближайшего цикла или switch — break;
544   Если (!(CurrentCellPoint[AxisIndex] >= 0 && CurrentCellPoint[AxisIndex] < NumCells[AxisIndex]))
546     Если (NavigationReply.GetBoundaryRule() == EUINavigationRule::Wrap)
548       Если (bWrapped)
551         Выходит из ближайшего цикла или switch — break;
553       Записывает в CurrentSourceSide значение DestSideFunc(SweptRect)
554       Объявляет — FVector2f SampleSpot = WidgetRect.GetCenter();
555       Записывает в SampleSpot[AxisIndex] значение CurrentSourceSide
556       Записывает в CurrentCellPoint значение GetCellCoordinate(SampleSpot)
557       Записывает в bWrapped значение true
559     Иначе
559       Если (NavigationReply.GetBoundaryRule() == EUINavigationRule::CustomBoundary)
561         Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
562         Если (FocusDelegate.IsBound())
564           Возвращает FocusDelegate.Execute(Direction)
570 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1566914"></a>

## FHittestGrid::FindNextFocusableWidgetDefault

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 575 · function

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidgetDefault(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

AST · строки 575–658

```
577 Объявляет — FGeometry StartingWidgetGeo = StartingWidget.Widget->GetPaintSpaceGeometry();
578 Вызывает StartingWidgetGeo.AppendTransform(FSlateLayoutTransform(-GridWindowOrigin))
579 Объявляет — FSlateRect WidgetRect = StartingWidgetGeo.GetRenderBoundingRect();
581 Объявляет — FGeometry BoundingRuleWidgetGeo = RuleWidget.Widget->GetPaintSpaceGeometry();
582 Вызывает BoundingRuleWidgetGeo.AppendTransform(FSlateLayoutTransform(-GridWindowOrigin))
583 Объявляет — FSlateRect BoundingRuleRect = BoundingRuleWidgetGeo.GetRenderBoundingRect();
585 Объявляет — FSlateRect SweptWidgetRect = WidgetRect;
587 Объявляет — TSharedPtr<SWidget> Widget = TSharedPtr<SWidget>();
589 Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
590   Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult> IntermediateResults;
591   Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult>* IntermediateResultsPtr = OnFindNextFocusableWidgetExecuted.IsBound() ? &IntermediateResults : nullptr;
592   Ветка препроцессора — #else
593     Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult>* IntermediateResultsPtr = nullptr;
596 Объявляет — TSet<TSharedPtr<SWidget>> DisabledDestinations = TSet<TSharedPtr<SWidget>>();
598 Выбор ветви — switch (Direction)
600   Ветка EUINavigation::Left
601     Записывает в SweptWidgetRect.Left значение BoundingRuleRect.Left
602     Записывает в SweptWidgetRect.Right значение BoundingRuleRect.Right
603     Обновляет SweptWidgetRect.Top операцией += с 0.5f
604     Обновляет SweptWidgetRect.Bottom операцией -= с 0.5f
605     Записывает в Widget значение FindFocusableWidget(WidgetRect, SweptWidgetRect, 0, -1, Direction, NavigationReply, [](float A, float B) { return A - 0.1f < B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Left; }, // Source side function [](FSlateRect DestRect) { return DestRect.Right; }, // Dest side function UserIndex, IntermediateResultsPtr, &DisabledDestinations)
610     Выходит из ближайшего цикла или switch — break;
611   Ветка EUINavigation::Right
612     Записывает в SweptWidgetRect.Left значение BoundingRuleRect.Left
613     Записывает в SweptWidgetRect.Right значение BoundingRuleRect.Right
614     Обновляет SweptWidgetRect.Top операцией += с 0.5f
615     Обновляет SweptWidgetRect.Bottom операцией -= с 0.5f
616     Записывает в Widget значение FindFocusableWidget(WidgetRect, SweptWidgetRect, 0, 1, Direction, NavigationReply, [](float A, float B) { return A + 0.1f > B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Right; }, // Source side function [](FSlateRect DestRect) { return DestRect.Left; }, // Dest side function UserIndex, IntermediateResultsPtr, &DisabledDestinations)
621     Выходит из ближайшего цикла или switch — break;
622   Ветка EUINavigation::Up
623     Записывает в SweptWidgetRect.Top значение BoundingRuleRect.Top
624     Записывает в SweptWidgetRect.Bottom значение BoundingRuleRect.Bottom
625     Обновляет SweptWidgetRect.Left операцией += с 0.5f
626     Обновляет SweptWidgetRect.Right операцией -= с 0.5f
627     Записывает в Widget значение FindFocusableWidget(WidgetRect, SweptWidgetRect, 1, -1, Direction, NavigationReply, [](float A, float B) { return A - 0.1f < B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Top; }, // Source side function [](FSlateRect DestRect) { return DestRect.Bottom; }, // Dest side function UserIndex, IntermediateResultsPtr, &DisabledDestinations)
632     Выходит из ближайшего цикла или switch — break;
633   Ветка EUINavigation::Down
634     Записывает в SweptWidgetRect.Top значение BoundingRuleRect.Top
635     Записывает в SweptWidgetRect.Bottom значение BoundingRuleRect.Bottom
636     Обновляет SweptWidgetRect.Left операцией += с 0.5f
637     Обновляет SweptWidgetRect.Right операцией -= с 0.5f
638     Записывает в Widget значение FindFocusableWidget(WidgetRect, SweptWidgetRect, 1, 1, Direction, NavigationReply, [](float A, float B) { return A + 0.1f > B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Bottom; }, // Source side function [](FSlateRect DestRect) { return DestRect.Top; }, // Dest side function UserIndex, IntermediateResultsPtr, &DisabledDestinations)
643     Выходит из ближайшего цикла или switch — break;
645   Ветка default
646     Выходит из ближайшего цикла или switch — break;
649 Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
650   Если (IntermediateResultsPtr)
652     Объявляет — FDebuggingFindNextFocusableWidgetArgs Args{ StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex, Widget , MoveTemp(*IntermediateResultsPtr) };
653     Вызывает OnFindNextFocusableWidgetExecuted.Broadcast(this, Args)
657 Возвращает Widget
```

<a id="sym-1566915"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0202

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 606 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0202(float A, float B)
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — []
606 Возвращает A - 0.1f < B
```

<a id="sym-1566916"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0302

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 607 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0302(FSlateRect SourceRect)
```

Лямбда AST · строки 607–607

```
607 Захват лямбды — []
607 Возвращает SourceRect.Left
```

<a id="sym-1566917"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0402

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 608 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0402(FSlateRect DestRect)
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — []
608 Возвращает DestRect.Right
```

<a id="sym-1566918"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0502

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 617 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0502(float A, float B)
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — []
617 Возвращает A + 0.1f > B
```

<a id="sym-1566919"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0602

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 618 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0602(FSlateRect SourceRect)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Возвращает SourceRect.Right
```

<a id="sym-1566920"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0702

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 619 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0702(FSlateRect DestRect)
```

Лямбда AST · строки 619–619

```
619 Захват лямбды — []
619 Возвращает DestRect.Left
```

<a id="sym-1566921"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0802

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 628 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0802(float A, float B)
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — []
628 Возвращает A - 0.1f < B
```

<a id="sym-1566922"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0902

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 629 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0902(FSlateRect SourceRect)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — []
629 Возвращает SourceRect.Top
```

<a id="sym-1566923"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0a02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 630 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0a02(FSlateRect DestRect)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — []
630 Возвращает DestRect.Bottom
```

<a id="sym-1566924"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0b02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 639 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0b02(float A, float B)
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — []
639 Возвращает A + 0.1f > B
```

<a id="sym-1566925"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0c02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 640 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0c02(FSlateRect SourceRect)
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — []
640 Возвращает SourceRect.Bottom
```

<a id="sym-1566926"></a>

## FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0d02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 641 · function

```
FHittestGrid::FindNextFocusableWidgetDefault::__anona580f3ce0d02(FSlateRect DestRect)
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — []
641 Возвращает DestRect.Top
```

<a id="sym-1566927"></a>

## FHittestGrid::IsDescendantOf

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 660 · function

```
bool FHittestGrid::IsDescendantOf(const SWidget * ParentWidget,const FWidgetData & ChildData) const
```

AST · строки 660–679

```
662 Объявляет — const TSharedPtr<SWidget> ChildWidgetPtr = ChildData.GetWidget();
663 Объявляет — const SWidget* CurWidget = ChildWidgetPtr.Get();
664 Если (CurWidget == ParentWidget)
666   Возвращает false
669 Цикл с условием — while (CurWidget)
671   Если (ParentWidget == CurWidget)
673     Возвращает true
675   Записывает в CurWidget значение CurWidget->Advanced_GetPaintParentWidget().Get()
678 Возвращает false
```

<a id="sym-1566928"></a>

## FHittestGrid::FindNextFocusableWidgetExperimental

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 681 · function

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidgetExperimental(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

AST · строки 681–737

```
684 Если (NumCells.X < 1 || NumCells.Y < 1)
686   Возвращает TSharedPtr<SWidget>()
689 Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
690   Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult> IntermediateResults;
691   Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult>* IntermediateResultsPtr = OnFindNextFocusableWidgetExecuted.IsBound() ? &IntermediateResults : nullptr;
692   Ветка препроцессора — #else
693     Объявляет — TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult>* IntermediateResultsPtr = nullptr;
696 Объявляет — TSharedPtr<SWidget> NextFocusedWidget;
697 Объявляет — TInstancedStruct<FNavigationMethod> NavigationMethod = GetNavigationMethod(StartingWidget);
698 Если (NavigationMethod.IsValid())
700   Объявляет — FNavigationMethod* NavigationMethodPtr = NavigationMethod.GetMutablePtr();
702   Вызывает NavigationMethodPtr->Initialize(this, IntermediateResultsPtr)
703   Записывает в NextFocusedWidget значение NavigationMethodPtr->FindNextFocusableWidget(StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex)
705 Иначе
708   Записывает в NextFocusedWidget значение FindNextFocusableWidgetDefault(StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex)
711 Объявляет — FNavigationRoutingParams RoutingParams(StartingWidget.Widget, NextFocusedWidget, this, NavigationReply, UserIndex);
712 Записывает в NextFocusedWidget значение FNavigationRouting::RouteNavigationFocus(RoutingParams)
714 Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
715   Если (IntermediateResultsPtr)
717     Объявляет — FDebuggingFindNextFocusableWidgetArgs Args{ StartingWidget, Direction, NavigationReply, RuleWidget, UserIndex, NextFocusedWidget, MoveTemp(*IntermediateResultsPtr) };
718     Вызывает OnFindNextFocusableWidgetExecuted.Broadcast(this, Args)
724 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
726   Если (GSlateNavigationDebugging && NavigationMethod.IsValid())
729     Записывает в LastNavigationMethod значение NavigationMethod
732   Вызывает NavigationMethod.Reset()
736 Возвращает NextFocusedWidget
```

<a id="sym-1566929"></a>

## FHittestGrid::GetWidgetRenderBoundingRect

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 739 · function

```
FSlateRect FHittestGrid::GetWidgetRenderBoundingRect(const TSharedPtr<SWidget> & Widget) const
```

AST · строки 739–747

```
741 Если (!Widget.IsValid())
743   Возвращает FSlateRect()
746 Возвращает Widget->GetHitTestBoundingRect().OffsetBy(-GridWindowOrigin)
```

<a id="sym-1566930"></a>

## FHittestGrid::GetCellCoordinate

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 749 · function

```
FIntPoint FHittestGrid::GetCellCoordinate(UE::Slate::FDeprecateVector2DParameter Position) const
```

AST · строки 749–754

```
751 Возвращает FIntPoint( FMath::Min(FMath::Max(FMath::FloorToInt(Position.X / CellSize.X), 0), NumCells.X - 1), FMath::Min(FMath::Max(FMath::FloorToInt(Position.Y / CellSize.Y), 0), NumCells.Y - 1))
```

<a id="sym-1566931"></a>

## FHittestGrid::IsValidCellCoord

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 756 · function

```
bool FHittestGrid::IsValidCellCoord(const FIntPoint & CellCoord) const
```

Возвращает результат IsValidCellCoord с аргументами CellCoord.X, CellCoord.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает IsValidCellCoord(CellCoord.X, CellCoord.Y)
```

<a id="sym-1566932"></a>

## FHittestGrid::IsValidCellCoord

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 761 · function

```
bool FHittestGrid::IsValidCellCoord(const int32 XCoord,const int32 YCoord) const
```

AST · строки 761–764

```
763 Возвращает XCoord >= 0 && XCoord < NumCells.X && YCoord >= 0 && YCoord < NumCells.Y
```

<a id="sym-1566933"></a>

## FHittestGrid::AddGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 766 · function

```
void FHittestGrid::AddGrid(const TSharedRef<const FHittestGrid> & OtherGrid)
```

AST · строки 766–805

```
768 Объявляет — auto GetCollapsedHittestGrid_NoTests = [](const FHittestGrid* HittestGrid, FCollapsedHittestGridArray& OutResult) { OutResult.Add(HittestGrid); for (int32 Index = 0; Index < OutResult.Num(); ++Index) { for (const FAppendedGridData& AppendedGridData : OutResult[Index]->AppendedGridArray) { if (const TSharedPtr<const FHittestGrid> Grid = AppendedGridData.Grid.Pin()) { OutResult.Add(Grid.Get()); } } } };
783 Объявляет — const bool bIsContains = AppendedGridArray.ContainsByPredicate([OtherGrid](const FAppendedGridData& Other) { return Other.Grid == OtherGrid; });
784 Если (ensure(CanBeAppended(&OtherGrid.Get())))
786   Если (!bIsContains)
789     Объявляет — FCollapsedHittestGridArray AllHittestGrid;
790     Вызывает GetCollapsedHittestGrid_NoTests(this, AllHittestGrid)
791     Объявляет — const bool bIsInCollapsed = AllHittestGrid.ContainsByPredicate([OtherGrid](const FHittestGrid* Other) { return &*OtherGrid == Other; });
792     Вызывает ensure(!bIsInCollapsed)
793     Если (bIsInCollapsed)
795       Завершает вызов без значения
798     Вызывает AppendedGridArray.Emplace(OtherGrid->Owner, OtherGrid)
801 Иначе
803   Вызывает RemoveGrid(OtherGrid)
```

<a id="sym-1566934"></a>

## FHittestGrid::AddGrid::__anona580f3ce0e02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 769 · function

```
FHittestGrid::AddGrid::__anona580f3ce0e02(const FHittestGrid* HittestGrid, FCollapsedHittestGridArray& OutResult)
```

Лямбда AST · строки 769–781

```
768 Захват лямбды — []
770 Вызывает OutResult.Add(HittestGrid)
771 Цикл — for (int32 Index = 0; Index < OutResult.Num(); ++Index)
773   Перебор — for (const FAppendedGridData& AppendedGridData : OutResult[Index]->AppendedGridArray)
775     Если (const TSharedPtr<const FHittestGrid> Grid = AppendedGridData.Grid.Pin())
777       Вызывает OutResult.Add(Grid.Get())
```

<a id="sym-1566935"></a>

## FHittestGrid::AddGrid::__anona580f3ce0f02

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 783 · function

```
FHittestGrid::AddGrid::__anona580f3ce0f02(const FAppendedGridData& Other)
```

Лямбда AST · строки 783–783

```
783 Захват лямбды — [OtherGrid]
783 Возвращает Other.Grid == OtherGrid
```

<a id="sym-1566936"></a>

## FHittestGrid::AddGrid::__anona580f3ce1002

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 791 · function

```
FHittestGrid::AddGrid::__anona580f3ce1002(const FHittestGrid* Other)
```

Лямбда AST · строки 791–791

```
791 Захват лямбды — [OtherGrid]
791 Возвращает &*OtherGrid == Other
```

<a id="sym-1566937"></a>

## FHittestGrid::RemoveGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 807 · function

```
void FHittestGrid::RemoveGrid(const TSharedRef<const FHittestGrid> & OtherGrid)
```

AST · строки 807–818

```
809 Объявляет — const int32 AppendedGridIndex = AppendedGridArray.IndexOfByPredicate( [OtherGrid](const FAppendedGridData& Other) { return Other.Grid == OtherGrid; });
814 Если (AppendedGridIndex != INDEX_NONE)
816   Вызывает AppendedGridArray.RemoveAtSwap(AppendedGridIndex)
```

<a id="sym-1566938"></a>

## FHittestGrid::RemoveGrid::__anona580f3ce1102

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 811 · function

```
FHittestGrid::RemoveGrid::__anona580f3ce1102(const FAppendedGridData& Other)
```

Лямбда AST · строки 811–813

```
810 Захват лямбды — [OtherGrid]
812 Возвращает Other.Grid == OtherGrid
```

<a id="sym-1566939"></a>

## FHittestGrid::RemoveGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 820 · function

```
void FHittestGrid::RemoveGrid(const SWidget * OtherGridOwner)
```

AST · строки 820–838

```
822 Объявляет — const int32 AppendedGridIndex = AppendedGridArray.IndexOfByPredicate( [OtherGridOwner](const FAppendedGridData& Other) { return Other.CachedOwner == OtherGridOwner; });
827 Если (AppendedGridIndex != INDEX_NONE)
829   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
831     Если (const TSharedPtr<const FHittestGrid> Pin = AppendedGridArray[AppendedGridIndex].Grid.Pin())
833       Вызывает ensure(Pin->Owner == OtherGridOwner)
836   Вызывает AppendedGridArray.RemoveAtSwap(AppendedGridIndex)
```

<a id="sym-1566940"></a>

## FHittestGrid::RemoveGrid::__anona580f3ce1202

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 824 · function

```
FHittestGrid::RemoveGrid::__anona580f3ce1202(const FAppendedGridData& Other)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — [OtherGridOwner]
825 Возвращает Other.CachedOwner == OtherGridOwner
```

<a id="sym-1566941"></a>

## FHittestGrid::SetPaintToHitTestTransform

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 840 · function

```
void FHittestGrid::SetPaintToHitTestTransform(const FSlateRenderTransform & InTransform)
```

AST · строки 840–847

```
842 Записывает в PaintToHitTestTransform значение InTransform
843 Если (PaintToHitTestTransform.IsSet() && PaintToHitTestTransform.GetValue().IsIdentity())
845   Записывает в PaintToHitTestTransform значение TOptional<FSlateRenderTransform>()
```

<a id="sym-1566942"></a>

## FHittestGrid::CanBeAppended

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 849 · function

```
bool FHittestGrid::CanBeAppended(const FHittestGrid * OtherGrid) const
```

AST · строки 849–852

```
851 Возвращает OtherGrid && OtherGrid->Owner && this != OtherGrid && SameSize(OtherGrid)
```

<a id="sym-1566943"></a>

## FHittestGrid::SameSize

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 854 · function

```
bool FHittestGrid::SameSize(const FHittestGrid * OtherGrid) const
```

AST · строки 854–857

```
856 Возвращает GridOrigin == OtherGrid->GridOrigin && GridWindowOrigin == OtherGrid->GridWindowOrigin && GridSize == OtherGrid->GridSize
```

<a id="sym-1566944"></a>

## FHittestGrid::AddWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 859 · function

```
void FHittestGrid::AddWidget(const SWidget * InWidget,int32 InBatchPriorityGroup,int32 InLayerId,FSlateInvalidationWidgetSortOrder InSecondarySort)
```

AST · строки 859–930

```
861 Вызывает check(InWidget)
862 Если (!InWidget->GetVisibility().IsHitTestVisible())
864   Завершает вызов без значения
867 Ветка препроцессора — #if UE_SLATE_ENABLE_HITTEST_STATS
868   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateHTG_AddWidget)
872 Объявляет — FGeometry GridSpaceGeometry = InWidget->GetPaintSpaceGeometry();
873 Вызывает GridSpaceGeometry.AppendTransform(FSlateLayoutTransform(-GridWindowOrigin))
876 Объявляет — FSlateRect BoundingRect = GridSpaceGeometry.GetRenderBoundingRect();
878 Если (PaintToHitTestTransform.IsSet())
881   Объявляет — const FSlateRotatedRect WindowOrientedClipRect = TransformRect( Concatenate( Inverse(GridSpaceGeometry.GetAccumulatedLayoutTransform()), Concatenate(GridSpaceGeometry.GetAccumulatedRenderTransform(), PaintToHitTestTransform.GetValue())), FSlateRotatedRect(GridSpaceGeometry.GetLayoutBoundingRect()) );
887   Записывает в BoundingRect значение WindowOrientedClipRect.ToBoundingRect()
891 Объявляет — const FIntPoint UpperLeftCell = GetCellCoordinate(BoundingRect.GetTopLeft());
892 Объявляет — const FIntPoint LowerRightCell = GetCellCoordinate(BoundingRect.GetBottomRight());
894 Объявляет — const int64 PrimarySort = (((int64)InBatchPriorityGroup << 32) | InLayerId);
896 Объявляет — bool bAddWidget = true;
897 Если (int32* FoundIndex = WidgetMap.Find(InWidget))
899   Объявляет — FWidgetData& WidgetData = WidgetArray[*FoundIndex];
900   Если (WidgetData.UpperLeftCell != UpperLeftCell || WidgetData.LowerRightCell != LowerRightCell)
903     Вызывает RemoveWidget(InWidget)
905   Иначе
908     Записывает в bAddWidget значение false
909     Записывает в WidgetData.PrimarySort значение PrimarySort
910     Записывает в WidgetData.SecondarySort значение InSecondarySort
911     Записывает в WidgetData.UserIndex значение CurrentUserIndex
915 Если (bAddWidget)
917   Объявляет — int32& WidgetIndex = WidgetMap.Add(InWidget);
918   Записывает в WidgetIndex значение WidgetArray.Emplace(const_cast<SWidget*>(InWidget)->AsShared(), UpperLeftCell, LowerRightCell, PrimarySort, InSecondarySort, CurrentUserIndex)
919   Цикл — for (int32 XIndex = UpperLeftCell.X; XIndex <= LowerRightCell.X; ++XIndex)
921     Цикл — for (int32 YIndex = UpperLeftCell.Y; YIndex <= LowerRightCell.Y; ++YIndex)
923       Если (IsValidCellCoord(XIndex, YIndex))
925         Вызывает CellAt(XIndex, YIndex).AddIndex(WidgetIndex)
```

<a id="sym-1566945"></a>

## FHittestGrid::RemoveWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 932 · function

```
void FHittestGrid::RemoveWidget(const SWidget * InWidget)
```

AST · строки 932–960

```
934 Ветка препроцессора — #if UE_SLATE_ENABLE_HITTEST_STATS
935   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateHTG_RemoveWidget)
938 Объявляет — int32 WidgetIndex = INDEX_NONE;
939 Если (WidgetMap.RemoveAndCopyValue(InWidget, WidgetIndex))
941   Объявляет — const FWidgetData& WidgetData = WidgetArray[WidgetIndex];
944   Объявляет — const FIntPoint& UpperLeftCell = WidgetData.UpperLeftCell;
945   Объявляет — const FIntPoint& LowerRightCell = WidgetData.LowerRightCell;
947   Цикл — for (int32 XIndex = UpperLeftCell.X; XIndex <= LowerRightCell.X; ++XIndex)
949     Цикл — for (int32 YIndex = UpperLeftCell.Y; YIndex <= LowerRightCell.Y; ++YIndex)
951       Вызывает checkSlow(IsValidCellCoord(XIndex, YIndex))
952       Вызывает CellAt(XIndex, YIndex).RemoveIndex(WidgetIndex)
956   Вызывает WidgetArray.RemoveAt(WidgetIndex)
959 Вызывает RemoveGrid(InWidget)
```

<a id="sym-1566946"></a>

## FHittestGrid::UpdateWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 962 · function

```
void FHittestGrid::UpdateWidget(const SWidget * InWidget,FSlateInvalidationWidgetSortOrder InSecondarySort)
```

AST · строки 962–969

```
964 Вызывает check(InWidget)
965 Если (int32* FoundWidgetIndex = WidgetMap.Find(InWidget))
967   Записывает в WidgetArray[*FoundWidgetIndex].SecondarySort значение InSecondarySort
```

<a id="sym-1566947"></a>

## FHittestGrid::ContainsWidget

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 971 · function

```
bool FHittestGrid::ContainsWidget(const SWidget * InWidget) const
```

Возвращает результат WidgetMap.Contains с аргументами InWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает WidgetMap.Contains(InWidget)
```

<a id="sym-1566948"></a>

## FHittestGrid::InsertCustomHitTestPath

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 976 · function

```
void FHittestGrid::InsertCustomHitTestPath(const SWidget * InWidget,const TSharedRef<ICustomHitTestPath> & CustomHitTestPath)
```

AST · строки 976–984

```
978 Объявляет — int32* WidgetIndex = WidgetMap.Find(InWidget);
979 Если (ensureMsgf(WidgetIndex, TEXT("The widget is not in the hittest grid.")))
981   Объявляет — FWidgetData& WidgetData = WidgetArray[*WidgetIndex];
982   Записывает в WidgetData.CustomPath значение CustomHitTestPath
```

<a id="sym-1566949"></a>

## FHittestGrid::GetHitIndexFromCellIndex

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 986 · function

```
FHittestGrid::FIndexAndDistance FHittestGrid::GetHitIndexFromCellIndex(const FGridTestingParams & Params) const
```

AST · строки 986–1086

```
989 Если (IsValidCellCoord(Params.CellCoord))
992   Объявляет — FCollapsedWidgetsArray WidgetIndexes;
993   Вызывает GetCollapsedWidgets(WidgetIndexes, Params.CellCoord.X, Params.CellCoord.Y)
995   Ветка препроцессора — #if 0 //Unroll some data for debugging if necessary
996     Операция — struct FDebugData { FWidgetData WidgetData; FName WidgetType; FName WidgetLoc; TSharedPtr<SWidget> Widget; }
1004     Объявляет — TArray<FDebugData> DebugData;
1005     Цикл — for (int32 i = 0; i < WidgetIndexes.Num(); ++i)
1007       Объявляет — FDebugData& Cur = DebugData.AddDefaulted_GetRef();
1008       Записывает в Cur.WidgetData значение WidgetIndexes[i].GetWidgetData()
1009       Записывает в Cur.Widget значение Cur.WidgetData.GetWidget()
1010       Записывает в Cur.WidgetType значение Cur.Widget.IsValid() ? Cur.Widget->GetType() : NAME_None
1011       Записывает в Cur.WidgetLoc значение Cur.Widget.IsValid() ? Cur.Widget->GetCreatedInLocation() : NAME_None
1016   Цикл — for (int32 i = WidgetIndexes.Num() - 1; i >= 0; --i)
1018     Вызывает check(WidgetIndexes[i].IsValid())
1019     Объявляет — const FWidgetData& TestCandidate = WidgetIndexes[i].GetWidgetData();
1020     Объявляет — const TSharedPtr<SWidget> TestWidget = TestCandidate.GetWidget();
1024     Объявляет — const bool bIsValidWidget = TestWidget.IsValid() && (!Params.bTestWidgetIsInteractive || TestWidget->IsInteractable());
1025     Если (bIsValidWidget)
1027       Объявляет — const FVector2f WindowSpaceCoordinate = Params.CursorPositionInGrid + GridWindowOrigin;
1029       Объявляет — const FGeometry& TestGeometry = TestWidget->GetPaintSpaceGeometry();
1031       Объявляет — bool bPointInsideClipMasks = true;
1033       Если (WidgetIndexes[i].GetCullingRect().IsValid())
1035         Записывает в bPointInsideClipMasks значение WidgetIndexes[i].GetCullingRect().ContainsPoint(WindowSpaceCoordinate)
1038       Если (bPointInsideClipMasks)
1040         Объявляет — const TOptional<FSlateClippingState>& WidgetClippingState = TestWidget->GetCurrentClippingState();
1041         Если (WidgetClippingState.IsSet())
1044           Записывает в bPointInsideClipMasks значение WidgetClippingState->IsPointInside(WindowSpaceCoordinate)
1048       Если (bPointInsideClipMasks)
1051         Объявляет — FSlateRotatedRect WindowOrientedClipRect;
1052         Если (WidgetIndexes[i].GetGrid()->PaintToHitTestTransform.IsSet())
1055           Объявляет — const FTransform2D GridPaintToHitTestTransform = WidgetIndexes[i].GetGrid()->PaintToHitTestTransform.GetValue();
1056           Записывает в WindowOrientedClipRect значение TransformRect( Concatenate( Inverse(TestGeometry.GetAccumulatedLayoutTransform()), Concatenate(TestGeometry.GetAccumulatedRenderTransform(), GridPaintToHitTestTransform)), FSlateRotatedRect(TestGeometry.GetLayoutBoundingRect()) )
1063         Иначе
1065           Записывает в WindowOrientedClipRect значение TransformRect( Concatenate( Inverse(TestGeometry.GetAccumulatedLayoutTransform()), TestGeometry.GetAccumulatedRenderTransform()), FSlateRotatedRect(TestGeometry.GetLayoutBoundingRect()) )
1073         Если (IsOverlappingSlateRotatedRect(WindowSpaceCoordinate, Params.Radius, WindowOrientedClipRect))
1076           Объявляет — const bool bNeedsDistanceSearch = Params.Radius > 0.0f;
1077           Объявляет — const float DistSq = (bNeedsDistanceSearch) ? DistanceSqToSlateRotatedRect(WindowSpaceCoordinate, WindowOrientedClipRect) : 0.0f;
1078           Возвращает FIndexAndDistance(WidgetIndexes[i], DistSq)
1085 Возвращает FIndexAndDistance()
```

<a id="sym-1566950"></a>

## FHittestGrid::GetCollapsedHittestGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1088 · function

```
void FHittestGrid::GetCollapsedHittestGrid(FCollapsedHittestGridArray & OutResult) const
```

AST · строки 1088–1108

```
1090 Вызывает OutResult.Add(this)
1091 Перебор — for (const FAppendedGridData& AppendedGridData : AppendedGridArray)
1093   Если (const TSharedPtr<const FHittestGrid>& AppendedGrid = AppendedGridData.Grid.Pin())
1095     Если (ensure(!OutResult.Contains(AppendedGrid.Get())))
1097       Если (ensure(SameSize(AppendedGrid.Get())))
1099         Вызывает AppendedGrid->GetCollapsedHittestGrid(OutResult)
1105 Ветка препроцессора — #if UE_SLATE_HITTESTGRID_ARRAYSIZEMAX
1106   Записывает в HittestGrid_CollapsedHittestGridArraySizeMax значение FMath::Max(OutResult.Num(), HittestGrid_CollapsedHittestGridArraySizeMax)
```

<a id="sym-1566951"></a>

## FHittestGrid::GetCollapsedWidgets

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1111 · function

```
void FHittestGrid::GetCollapsedWidgets(FCollapsedWidgetsArray & OutResult,const int32 X,const int32 Y) const
```

AST · строки 1111–1149

```
1113 Ветка препроцессора — #if UE_SLATE_ENABLE_HITTEST_STATS
1114   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateHTG_GetCollapsedWidgets)
1116 Объявляет — const int32 CellIndex = Y * NumCells.X + X;
1117 Вызывает check(Cells.IsValidIndex(CellIndex))
1119 Объявляет — FCollapsedHittestGridArray AllHitTestGrids;
1120 Вызывает GetCollapsedHittestGrid(AllHitTestGrids)
1126 Перебор — for (const FHittestGrid* HittestGrid : AllHitTestGrids)
1128   Объявляет — const TArray<int32>& WidgetsIndexes = HittestGrid->CellAt(X, Y).GetWidgetIndexes();
1129   Перебор — for (int32 WidgetIndex : WidgetsIndexes)
1131     Ветка препроцессора — #if UE_VERIFY_WIDGET_VALIDITE
1132       Вызывает ensureAlways(HittestGrid->WidgetArray.IsValidIndex(WidgetIndex))
1134     Вызывает OutResult.Emplace(HittestGrid, WidgetIndex)
1138 Вызывает OutResult.StableSort([](const FWidgetIndex& A, const FWidgetIndex& B) { const FWidgetData& WidgetDataA = A.GetWidgetData(); const FWidgetData& WidgetDataB = B.GetWidgetData(); return WidgetDataA.PrimarySort < WidgetDataB.PrimarySort || (WidgetDataA.PrimarySort == WidgetDataB.PrimarySort && WidgetDataA.SecondarySort < WidgetDataB.SecondarySort); })
1146 Ветка препроцессора — #if UE_SLATE_HITTESTGRID_ARRAYSIZEMAX
1147   Записывает в HittestGrid_CollapsedWidgetsArraySizeMax значение FMath::Max(OutResult.Num(), HittestGrid_CollapsedWidgetsArraySizeMax)
```

<a id="sym-1566952"></a>

## FHittestGrid::GetCollapsedWidgets::__anona580f3ce1302

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1139 · function

```
FHittestGrid::GetCollapsedWidgets::__anona580f3ce1302(const FWidgetIndex& A, const FWidgetIndex& B)
```

Лямбда AST · строки 1139–1143

```
1138 Захват лямбды — []
1140 Объявляет — const FWidgetData& WidgetDataA = A.GetWidgetData();
1141 Объявляет — const FWidgetData& WidgetDataB = B.GetWidgetData();
1142 Возвращает WidgetDataA.PrimarySort < WidgetDataB.PrimarySort || (WidgetDataA.PrimarySort == WidgetDataB.PrimarySort && WidgetDataA.SecondarySort < WidgetDataB.SecondarySort)
```

<a id="sym-1566953"></a>

## FHittestGrid::RemoveStaleAppendedHittestGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1152 · function

```
void FHittestGrid::RemoveStaleAppendedHittestGrid()
```

AST · строки 1152–1177

```
1154 Цикл — for (int32 AppendedGridIndex = AppendedGridArray.Num() - 1; AppendedGridIndex >= 0; --AppendedGridIndex)
1156   Объявляет — bool bToRemove = false;
1157   Объявляет — const TWeakPtr<const FHittestGrid>& WeakAppendedGrid = AppendedGridArray[AppendedGridIndex].Grid;
1158   Если (const TSharedPtr<const FHittestGrid>& AppendedGrid = WeakAppendedGrid.Pin())
1160     Если (!SameSize(AppendedGrid.Get()))
1162       Записывает в bToRemove значение true
1165   Иначе
1169     Записывает в bToRemove значение true
1172   Если (bToRemove)
1174     Вызывает AppendedGridArray.RemoveAtSwap(AppendedGridIndex)
```

<a id="sym-1566954"></a>

## FHittestGrid::GetNavigationMethod

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1179 · function

```
TInstancedStruct<FNavigationMethod> FHittestGrid::GetNavigationMethod(const FArrangedWidget & StartingWidget)
```

AST · строки 1179–1194

```
1181 Объявляет — TInstancedStruct<FNavigationMethod> NavigationMethodStruct;
1182 Объявляет — TSharedPtr<SWidget> Parent = StartingWidget.Widget;
1183 Цикл с условием — while (!NavigationMethodStruct.IsValid() && Parent != nullptr)
1185   Объявляет — TSharedPtr<FNavigationMetaData> NavigationMetaData = Parent->GetMetaData<FNavigationMetaData>();
1186   Если (NavigationMetaData.IsValid())
1188     Записывает в NavigationMethodStruct значение NavigationMetaData->GetNavigationMethodStruct()
1190   Записывает в Parent значение Parent->GetParentWidget()
1193 Возвращает NavigationMethodStruct
```

<a id="sym-1566955"></a>

## FHittestGrid::LogGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1197 · function

```
void FHittestGrid::LogGrid() const
```

AST · строки 1197–1229

```
1199 Объявляет — FString TempString;
1200 Цикл — for (int32 y = 0; y < NumCells.Y; ++y)
1202   Цикл — for (int x = 0; x < NumCells.X; ++x)
1204     Обновляет TempString операцией += с "\t"
1205     Обновляет TempString операцией += с "["
1206     Перебор — for (int32 i : CellAt(x, y).GetWidgetIndexes())
1208       Обновляет TempString операцией += с FString::Printf(TEXT("%d,"), i)
1210     Обновляет TempString операцией += с "]"
1212   Обновляет TempString операцией += с "\n"
1215 Обновляет TempString операцией += с "\n"
1217 Вызывает UE_LOGF(LogHittestDebug, Warning, "\n%ls", *TempString)
1219 Цикл — for (TSparseArray<FWidgetData>::TConstIterator It(WidgetArray); It; ++It)
1221   Объявляет — const FWidgetData& CurWidgetData = *It;
1222   Объявляет — const TSharedPtr<SWidget> CachedWidget = CurWidgetData.GetWidget();
1223   Вызывает UE_LOGF(LogHittestDebug, Warning, "  [%d][%lld] => %ls @ %ls", It.GetIndex(), CurWidgetData.PrimarySort, CachedWidget.IsValid() ? *CachedWidget->ToString() : TEXT("Invalid Widget"), CachedWidget.IsValid() ? *CachedWidget->GetPaintSpaceGeometry().ToString() : TEXT("Invalid Widget"))
```

<a id="sym-1566956"></a>

## GetUserColorFromIndex

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1231 · function

```
FLinearColor GetUserColorFromIndex(int32 Index)
```

AST · строки 1231–1246

```
1233 Выбор ветви — switch (Index)
1235   Ветка 0
1236     Возвращает FLinearColor::Red
1237   Ветка 1
1238     Возвращает FLinearColor::Green
1239   Ветка 2
1240     Возвращает FLinearColor::Blue
1241   Ветка 3
1242     Возвращает FLinearColor::Yellow
1243   Ветка default
1244     Возвращает FLinearColor::Transparent
```

<a id="sym-1566957"></a>

## FHittestGrid::DisplayGrid

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1249 · function

```
void FHittestGrid::DisplayGrid(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList,EDisplayGridFlags DisplayFlags) const
```

AST · строки 1249–1307

```
1251 Объявляет — static const FSlateBrush* FocusRectangleBrush = FCoreStyle::Get().GetBrush(TEXT("FocusRectangle"));
1252 Объявляет — static const FSlateBrush* BorderBrush = FCoreStyle::Get().GetBrush(TEXT("Border"));
1254 Объявляет — const FSlateBrush* Brush = EnumHasAnyFlags(DisplayFlags, EDisplayGridFlags::UseFocusBrush) ? FocusRectangleBrush : BorderBrush;
1256 Объявляет — auto DisplayGrid = [&] (const FHittestGrid* HittestGrid) { for (TSparseArray<FWidgetData>::TConstIterator It(HittestGrid->WidgetArray); It; ++It) { const FWidgetData& CurWidgetData = *It; const TSharedPtr<SWidget> CachedWidget = CurWidgetData.GetWidget(); if (ensure(CachedWidget.IsValid())) // Widget should always be valid { if (EnumHasAnyFlags(DisplayFlags, EDisplayGridFlags::HideDisabledWidgets) && !CachedWidget->IsEnabled()) { continue; } if (EnumHasAnyFlags(DisplayFlags, EDisplayGridFlags::HideUnsupportedKeyboardFocusWidgets) && !CachedWidget->SupportsKeyboardFocus()) { continue; } FSlateDrawElement::MakeBox( WindowElementList, InLayer, CachedWidget->GetPaintSpaceGeometry().ToPaintGeometry(), Brush, ESlateDrawEffect::None, GetUserColorFromIndex(CurWidgetData.UserIndex).CopyWithNewOpacity(.005f) ); } } };
1285 Объявляет — FCollapsedHittestGridArray AllHitTestGrids;
1286 Вызывает GetCollapsedHittestGrid(AllHitTestGrids)
1287 Перебор — for(const FHittestGrid* HittestGrid : AllHitTestGrids)
1289   Вызывает DisplayGrid(HittestGrid)
1293 Объявляет — FCollapsedHittestGridArray TestHitTestGrids;
1294 Вызывает TestHitTestGrids.Add(this)
1295 Цикл — for (int32 Index = 0; Index < TestHitTestGrids.Num(); ++Index)
1297   Объявляет — const FHittestGrid* Grid = TestHitTestGrids[Index];
1298   Перебор — for (const FAppendedGridData& OtherGridData : Grid->AppendedGridArray)
1300     Объявляет — const TSharedPtr<const FHittestGrid> OtherGridPin = OtherGridData.Grid.Pin();
1301     Если (ensureAlways(OtherGridPin.IsValid()))
1303       Вызывает TestHitTestGrids.Add(&*OtherGridPin)
```

<a id="sym-1566958"></a>

## FHittestGrid::DisplayGrid::__anona580f3ce1402

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1257 · function

```
FHittestGrid::DisplayGrid::__anona580f3ce1402(const FHittestGrid* HittestGrid)
```

Лямбда AST · строки 1257–1283

```
1256 Захват лямбды — [&]
1258 Цикл — for (TSparseArray<FWidgetData>::TConstIterator It(HittestGrid->WidgetArray); It; ++It)
1260   Объявляет — const FWidgetData& CurWidgetData = *It;
1261   Объявляет — const TSharedPtr<SWidget> CachedWidget = CurWidgetData.GetWidget();
1262   Если (ensure(CachedWidget.IsValid()))
1264     Если (EnumHasAnyFlags(DisplayFlags, EDisplayGridFlags::HideDisabledWidgets) && !CachedWidget->IsEnabled())
1266       Переходит к следующей итерации — continue;
1268     Если (EnumHasAnyFlags(DisplayFlags, EDisplayGridFlags::HideUnsupportedKeyboardFocusWidgets) && !CachedWidget->SupportsKeyboardFocus())
1270       Переходит к следующей итерации — continue;
1273     Вызывает FSlateDrawElement::MakeBox( WindowElementList, InLayer, CachedWidget->GetPaintSpaceGeometry().ToPaintGeometry(), Brush, ESlateDrawEffect::None, GetUserColorFromIndex(CurWidgetData.UserIndex).CopyWithNewOpacity(.005f) )
```

<a id="sym-1566959"></a>

## FHittestGrid::DisplayNavigation

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1309 · function

```
void FHittestGrid::DisplayNavigation(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList)
```

AST · строки 1309–1316

```
1311 Если (GSlateNavigationDebugging && LastNavigationMethod.IsValid())
1313   Объявляет — FNavigationMethod* NavigationMethodPtr = LastNavigationMethod.GetMutablePtr();
1314   Вызывает NavigationMethodPtr->DrawDebug(InLayer, AllottedGeometry, WindowElementList)
```

<a id="sym-1566960"></a>

## FHittestGrid::GetAllWidgetSortDatas

Source/Runtime/SlateCore/Private/Input/HittestGrid.cpp, строка 1318 · function

```
TArray<FHittestGrid::FWidgetSortData> FHittestGrid::GetAllWidgetSortDatas() const
```

AST · строки 1318–1328

```
1320 Объявляет — TArray<FWidgetSortData> Result;
1321 Вызывает Result.Reserve(WidgetArray.Num())
1322 Перебор — for (const FWidgetData& WidgetData : WidgetArray)
1324   Объявляет — FWidgetSortData WidgetSortData = { WidgetData.WeakWidget, WidgetData.PrimarySort, WidgetData.SecondarySort };
1325   Вызывает Result.Add(MoveTemp(WidgetSortData))
1327 Возвращает Result
```

<a id="sym-1566961"></a>

## FNavigationMethod::Initialize

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 9 · function

```
void FNavigationMethod::Initialize(const FHittestGrid * InHittestGrid,TArray<FDebugWidgetResult> * InIntermediateResultsPtr)
```

AST · строки 9–14

```
11 Записывает в HittestGrid значение InHittestGrid
12 Записывает в IntermediateResultsPtr значение InIntermediateResultsPtr
13 Вызывает DisabledDestinations.Empty()
```

<a id="sym-1566962"></a>

## FNavigationMethod::FindNextFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 16 · function

```
TSharedPtr<SWidget> FNavigationMethod::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 InUserIndex)
```

AST · строки 16–19

```
18 Возвращает StartingWidget.Widget
```

<a id="sym-1566963"></a>

## FNavigationMethod::GetCellCoordinate

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 21 · function

```
FIntPoint FNavigationMethod::GetCellCoordinate(FVector2f Position) const
```

AST · строки 21–25

```
23 Вызывает check(HittestGrid)
24 Возвращает HittestGrid->GetCellCoordinate(Position)
```

<a id="sym-1566964"></a>

## FNavigationMethod::IsValidCellCoordinate

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 27 · function

```
bool FNavigationMethod::IsValidCellCoordinate(int32 X,int32 Y) const
```

AST · строки 27–31

```
29 Вызывает check(HittestGrid)
30 Возвращает HittestGrid->IsValidCellCoord(X, Y)
```

<a id="sym-1566965"></a>

## FNavigationMethod::IsParentsEnabled

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 33 · function

```
bool FNavigationMethod::IsParentsEnabled(const SWidget * Widget)
```

AST · строки 33–44

```
35 Цикл с условием — while (Widget)
37   Если (!Widget->IsEnabled())
39     Возвращает false
41   Записывает в Widget значение Widget->Advanced_GetPaintParentWidget().Get()
43 Возвращает true
```

<a id="sym-1566966"></a>

## FNavigationMethod::ForEachFocusableWidgetsInCell

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 46 · function

```
void FNavigationMethod::ForEachFocusableWidgetsInCell(int32 X,int32 Y,const FNavigationReply & NavigationReply,int32 UserIndex,FWidgetFunc WidgetFunc)
```

AST · строки 46–113

```
48 Вызывает check(HittestGrid)
50 Объявляет — FHittestGrid::FCollapsedWidgetsArray WidgetIndexes;
51 Вызывает HittestGrid->GetCollapsedWidgets(WidgetIndexes, X, Y)
53 Цикл — for (int32 WidgetIndex = WidgetIndexes.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
55   Объявляет — const FHittestGrid::FWidgetData& WidgetData = WidgetIndexes[WidgetIndex].GetWidgetData();
56   Объявляет — const TSharedPtr<SWidget> Widget = WidgetData.GetWidget();
57   Если (!Widget.IsValid())
59     Переходит к следующей итерации — continue;
62   Если (!HittestGrid->IsCompatibleUserIndex(UserIndex, WidgetData.UserIndex))
64     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
65       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::NotCompatibleWithUserIndex)
67     Переходит к следующей итерации — continue;
71   Если (NavigationReply.GetBoundaryRule() != EUINavigationRule::Escape && NavigationReply.GetHandler().IsValid() && !HittestGrid->IsDescendantOf(NavigationReply.GetHandler().Get(), WidgetData))
75     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
76       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::NotADescendant)
78     Переходит к следующей итерации — continue;
81   Если (!Widget->IsEnabled())
83     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
84       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::Disabled)
86     Переходит к следующей итерации — continue;
89   Если (!Widget->SupportsKeyboardFocus())
91     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
92       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::DoesNotSuportKeyboardFocus)
94     Переходит к следующей итерации — continue;
97   Если (DisabledDestinations.Contains(Widget))
99     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
100       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::ParentDisabled)
102     Переходит к следующей итерации — continue;
105   Объявляет — bool bValid = WidgetFunc(Widget);
106   Если (bValid)
108     Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
109       Вызывает AddDebugIntermediateResult(Widget, HittestGridDebuggingText::Valid)
```

<a id="sym-1566967"></a>

## FNavigationMethod::DrawDebug

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 117 · function

```
void FNavigationMethod::DrawDebug(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList)
```

AST · строки 117–122

```
119 Операция — (void)InLayer
120 Операция — (void)AllottedGeometry
121 Операция — (void)WindowElementList
```

<a id="sym-1566968"></a>

## FNavigationMethod::AddDebugIntermediateResult

Source/Runtime/SlateCore/Private/Input/NavigationMethod.cpp, строка 126 · function

```
void FNavigationMethod::AddDebugIntermediateResult(const TSharedPtr<const SWidget> & InWidget,const FText Result)
```

AST · строки 126–132

```
128 Если (IntermediateResultsPtr)
130   Вызывает IntermediateResultsPtr->Emplace(InWidget, Result)
```

<a id="sym-1566969"></a>

## FNavigationMethodOrthogonal::FindFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 10 · function

```
TSharedPtr<SWidget> FNavigationMethodOrthogonal::FindFocusableWidget(const FSlateRect WidgetRect,const FSlateRect SweptRect,int32 AxisIndex,int32 Increment,const EUINavigation Direction,const FNavigationReply & NavigationReply,TCompareFunc CompareFunc,TSourceSideFunc SourceSideFunc,TDestSideFunc DestSideFunc,int32 UserIndex)
```

AST · строки 10–214

```
12 Объявляет — const FIntPoint NumCells = HittestGrid->NumCells;
13 Объявляет — const FVector2f CellSize = HittestGrid->CellSize;
15 Объявляет — FIntPoint CurrentCellPoint = HittestGrid->GetCellCoordinate(WidgetRect.GetCenter());
17 Объявляет — int32 StartingIndex = CurrentCellPoint[AxisIndex];
19 Объявляет — float CurrentSourceSide = SourceSideFunc(WidgetRect);
21 Объявляет — int32 StrideAxis, StrideAxisMin, StrideAxisMax;
24 Если (NumCells.X < 1 || NumCells.Y < 1)
26   Возвращает TSharedPtr<SWidget>()
29 Если (AxisIndex == 0)
31   Записывает в StrideAxis значение 1
32   Записывает в StrideAxisMin значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Top / CellSize.Y), 0), NumCells.Y - 1)
33   Записывает в StrideAxisMax значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Bottom / CellSize.Y), 0), NumCells.Y - 1)
35 Иначе
37   Записывает в StrideAxis значение 0
38   Записывает в StrideAxisMin значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Left / CellSize.X), 0), NumCells.X - 1)
39   Записывает в StrideAxisMax значение FMath::Min(FMath::Max(FMath::FloorToInt(SweptRect.Right / CellSize.X), 0), NumCells.X - 1)
42 Объявляет — bool bWrapped = false;
43 Цикл с условием — while (CurrentCellPoint[AxisIndex] >= 0 && CurrentCellPoint[AxisIndex] < NumCells[AxisIndex])
45   Объявляет — FIntPoint StrideCellPoint = CurrentCellPoint;
46   Объявляет — int32 CurrentCellProcessed = CurrentCellPoint[AxisIndex];
49   Обновляет CurrentCellPoint[AxisIndex] операцией += с Increment
51   Объявляет — FSlateRect BestWidgetRect;
52   Объявляет — TSharedPtr<SWidget> BestWidget = TSharedPtr<SWidget>();
54   Цикл — for (StrideCellPoint[StrideAxis] = StrideAxisMin; StrideCellPoint[StrideAxis] <= StrideAxisMax; ++StrideCellPoint[StrideAxis])
56     Объявляет — FHittestGrid::FCollapsedWidgetsArray WidgetIndexes;
57     Вызывает HittestGrid->GetCollapsedWidgets(WidgetIndexes, StrideCellPoint.X, StrideCellPoint.Y)
59     Цикл — for (int32 i = WidgetIndexes.Num() - 1; i >= 0; --i)
61       Объявляет — const FHittestGrid::FWidgetData& TestCandidate = WidgetIndexes[i].GetWidgetData();
62       Объявляет — const TSharedPtr<SWidget> TestWidget = TestCandidate.GetWidget();
63       Если (!TestWidget.IsValid())
65         Переходит к следующей итерации — continue;
68       Если (!HittestGrid->IsCompatibleUserIndex(UserIndex, TestCandidate.UserIndex))
70         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
71           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::NotCompatibleWithUserIndex)
73         Переходит к следующей итерации — continue;
76       Объявляет — const FSlateRect TestCandidateRect = HittestGrid->GetWidgetRenderBoundingRect(TestWidget);
77       Если (!(CompareFunc(DestSideFunc(TestCandidateRect), CurrentSourceSide) && FSlateRect::DoRectanglesIntersect(SweptRect, TestCandidateRect)))
79         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
80           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::DoesNotIntersect)
82         Переходит к следующей итерации — continue;
86       Если (BestWidget.IsValid() && !CompareFunc(DestSideFunc(BestWidgetRect), DestSideFunc(TestCandidateRect)))
88         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
89           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::PreviousWidgetIsBetter)
91         Переходит к следующей итерации — continue;
95       Если (NavigationReply.GetBoundaryRule() != EUINavigationRule::Escape && NavigationReply.GetHandler().IsValid() && !HittestGrid->IsDescendantOf(NavigationReply.GetHandler().Get(), TestCandidate))
99         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
100           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::NotADescendant)
102         Переходит к следующей итерации — continue;
105       Если (!TestWidget->IsEnabled())
107         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
108           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::Disabled)
110         Переходит к следующей итерации — continue;
113       Если (!TestWidget->SupportsKeyboardFocus())
115         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
116           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::DoesNotSuportKeyboardFocus)
118         Переходит к следующей итерации — continue;
121       Если (DisabledDestinations.Contains(TestWidget))
123         Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
124           Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::ParentDisabled)
126         Переходит к следующей итерации — continue;
129       Записывает в BestWidgetRect значение TestCandidateRect
130       Записывает в BestWidget значение TestWidget
132       Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
133         Вызывает AddDebugIntermediateResult(TestWidget, HittestGridDebuggingText::Valid)
138   Если (BestWidget.IsValid())
141     Если (CompareFunc(DestSideFunc(BestWidgetRect), SourceSideFunc(SweptRect)))
143       Выбор ветви — switch (NavigationReply.GetBoundaryRule())
145         Ветка EUINavigationRule::Explicit
146           Возвращает NavigationReply.GetFocusRecipient()
147         Ветка EUINavigationRule::Custom
148         Ветка EUINavigationRule::CustomBoundary
150           Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
151           Если (FocusDelegate.IsBound())
153             Возвращает FocusDelegate.Execute(Direction)
155           Возвращает TSharedPtr<SWidget>()
157         Ветка EUINavigationRule::Stop
158           Возвращает TSharedPtr<SWidget>()
159         Ветка EUINavigationRule::Wrap
160           Записывает в CurrentSourceSide значение DestSideFunc(SweptRect)
161           Объявляет — FVector2f SampleSpot = WidgetRect.GetCenter();
162           Записывает в SampleSpot[AxisIndex] значение CurrentSourceSide
163           Записывает в CurrentCellPoint значение HittestGrid->GetCellCoordinate(SampleSpot)
164           Записывает в bWrapped значение true
165           Выходит из ближайшего цикла или switch — break;
171     Если (!IsParentsEnabled(BestWidget.Get()))
174       Вызывает DisabledDestinations.Add(BestWidget)
175       Возвращает FindFocusableWidget(WidgetRect, SweptRect, AxisIndex, Increment, Direction, NavigationReply, CompareFunc, SourceSideFunc, DestSideFunc, UserIndex)
177     Иначе
179       Возвращает BestWidget
184   Если (bWrapped && StartingIndex == CurrentCellProcessed)
184     Выходит из ближайшего цикла или switch — break;
187   Если (!(CurrentCellPoint[AxisIndex] >= 0 && CurrentCellPoint[AxisIndex] < NumCells[AxisIndex]))
189     Если (NavigationReply.GetBoundaryRule() == EUINavigationRule::Wrap)
191       Если (bWrapped)
194         Выходит из ближайшего цикла или switch — break;
196       Записывает в CurrentSourceSide значение DestSideFunc(SweptRect)
197       Объявляет — FVector2f SampleSpot = WidgetRect.GetCenter();
198       Записывает в SampleSpot[AxisIndex] значение CurrentSourceSide
199       Записывает в CurrentCellPoint значение HittestGrid->GetCellCoordinate(SampleSpot)
200       Записывает в bWrapped значение true
202     Иначе
202       Если (NavigationReply.GetBoundaryRule() == EUINavigationRule::CustomBoundary)
204         Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
205         Если (FocusDelegate.IsBound())
207           Возвращает FocusDelegate.Execute(Direction)
213 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1566970"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 216 · function

```
TSharedPtr<SWidget> FNavigationMethodOrthogonal::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

AST · строки 216–270

```
218 Объявляет — FSlateRect WidgetRect = HittestGrid->GetWidgetRenderBoundingRect(StartingWidget.Widget);
219 Объявляет — FSlateRect BoundingRuleRect = HittestGrid->GetWidgetRenderBoundingRect(RuleWidget.Widget);
220 Объявляет — FSlateRect SweptWidgetRect = WidgetRect;
222 Выбор ветви — switch (Direction)
224   Ветка EUINavigation::Left
225     Записывает в SweptWidgetRect.Left значение BoundingRuleRect.Left
226     Записывает в SweptWidgetRect.Right значение BoundingRuleRect.Right
227     Обновляет SweptWidgetRect.Top операцией += с 0.5f
228     Обновляет SweptWidgetRect.Bottom операцией -= с 0.5f
229     Возвращает FindFocusableWidget(WidgetRect, SweptWidgetRect, 0, -1, Direction, NavigationReply, [](float A, float B) { return A - 0.1f < B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Left; }, // Source side function [](FSlateRect DestRect) { return DestRect.Right; }, // Dest side function UserIndex)
234   Ветка EUINavigation::Right
235     Записывает в SweptWidgetRect.Left значение BoundingRuleRect.Left
236     Записывает в SweptWidgetRect.Right значение BoundingRuleRect.Right
237     Обновляет SweptWidgetRect.Top операцией += с 0.5f
238     Обновляет SweptWidgetRect.Bottom операцией -= с 0.5f
239     Возвращает FindFocusableWidget(WidgetRect, SweptWidgetRect, 0, 1, Direction, NavigationReply, [](float A, float B) { return A + 0.1f > B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Right; }, // Source side function [](FSlateRect DestRect) { return DestRect.Left; }, // Dest side function UserIndex)
244   Ветка EUINavigation::Up
245     Записывает в SweptWidgetRect.Top значение BoundingRuleRect.Top
246     Записывает в SweptWidgetRect.Bottom значение BoundingRuleRect.Bottom
247     Обновляет SweptWidgetRect.Left операцией += с 0.5f
248     Обновляет SweptWidgetRect.Right операцией -= с 0.5f
249     Возвращает FindFocusableWidget(WidgetRect, SweptWidgetRect, 1, -1, Direction, NavigationReply, [](float A, float B) { return A - 0.1f < B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Top; }, // Source side function [](FSlateRect DestRect) { return DestRect.Bottom; }, // Dest side function UserIndex)
254   Ветка EUINavigation::Down
255     Записывает в SweptWidgetRect.Top значение BoundingRuleRect.Top
256     Записывает в SweptWidgetRect.Bottom значение BoundingRuleRect.Bottom
257     Обновляет SweptWidgetRect.Left операцией += с 0.5f
258     Обновляет SweptWidgetRect.Right операцией -= с 0.5f
259     Возвращает FindFocusableWidget(WidgetRect, SweptWidgetRect, 1, 1, Direction, NavigationReply, [](float A, float B) { return A + 0.1f > B; }, // Compare function [](FSlateRect SourceRect) { return SourceRect.Bottom; }, // Source side function [](FSlateRect DestRect) { return DestRect.Top; }, // Dest side function UserIndex)
265   Ветка default
266     Выходит из ближайшего цикла или switch — break;
269 Возвращает TSharedPtr<SWidget>(nullptr)
```

<a id="sym-1566971"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10102

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 230 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10102(float A, float B)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает A - 0.1f < B
```

<a id="sym-1566972"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10202

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 231 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10202(FSlateRect SourceRect)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает SourceRect.Left
```

<a id="sym-1566973"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10302

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 232 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10302(FSlateRect DestRect)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает DestRect.Right
```

<a id="sym-1566974"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10402

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 240 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10402(float A, float B)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Возвращает A + 0.1f > B
```

<a id="sym-1566975"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10502

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 241 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10502(FSlateRect SourceRect)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Возвращает SourceRect.Right
```

<a id="sym-1566976"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10602

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 242 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10602(FSlateRect DestRect)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Возвращает DestRect.Left
```

<a id="sym-1566977"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10702

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 250 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10702(float A, float B)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Возвращает A - 0.1f < B
```

<a id="sym-1566978"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10802

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 251 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10802(FSlateRect SourceRect)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — []
251 Возвращает SourceRect.Top
```

<a id="sym-1566979"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10902

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 252 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10902(FSlateRect DestRect)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — []
252 Возвращает DestRect.Bottom
```

<a id="sym-1566980"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10a02

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 260 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10a02(float A, float B)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает A + 0.1f > B
```

<a id="sym-1566981"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10b02

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 261 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10b02(FSlateRect SourceRect)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — []
261 Возвращает SourceRect.Bottom
```

<a id="sym-1566982"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10c02

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.cpp, строка 262 · function

```
FNavigationMethodOrthogonal::FindNextFocusableWidget::__anon116fa8b10c02(FSlateRect DestRect)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — []
262 Возвращает DestRect.Top
```

<a id="sym-1566983"></a>

## FNavigationMethodOrthogonal::FindNextFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.h, строка 15 · prototype

```
TSharedPtr<SWidget> FNavigationMethodOrthogonal::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 InUserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566970)

<a id="sym-1566984"></a>

## FNavigationMethodOrthogonal::FindFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethodOrthogonal.h, строка 20 · prototype

```
TSharedPtr<SWidget> FNavigationMethodOrthogonal::FindFocusableWidget(const FSlateRect WidgetRect,const FSlateRect SweptRect,int32 AxisIndex,int32 Increment,const EUINavigation Direction,const FNavigationReply & NavigationReply,TCompareFunc CompareFunc,TSourceSideFunc SourceSideFunc,TDestSideFunc DestSideFunc,int32 UserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566969)

Комментарий исходника

```
Default Navigation Behavior. Sweeps hittestgrid cells orthogonal to direction of movement. Finds widget whoe edge is nearest starting widget opposing edge *
```

<a id="sym-1566985"></a>

## UE::Slate::Private::MinkowskiDistance

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 24 · function

```
float UE::Slate::Private::MinkowskiDistance(const FVector2f & A,const FVector2f & B,float P)
```

AST · строки 24–32

```
26 Если (P <= 0.0f)
26   Записывает в P значение FLT_MIN
28 Объявляет — float sum = 0.0f;
29 Обновляет sum операцией += с FMath::Pow(FMath::Abs(A.X - B.X), P)
30 Обновляет sum операцией += с FMath::Pow(FMath::Abs(A.Y - B.Y), P)
31 Возвращает FMath::Pow(sum, 1.0f / P)
```

<a id="sym-1566986"></a>

## FNavigationMethodProximity::Initialize

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 35 · function

```
void FNavigationMethodProximity::Initialize(const FHittestGrid * InHittestGrid,TArray<FDebugWidgetResult> * InIntermediateResultsPtr)
```

AST · строки 35–43

```
37 Вызывает FNavigationMethod::Initialize(InHittestGrid, InIntermediateResultsPtr)
38 Вызывает VisitedWidgets.Empty()
40 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
41   Записывает в DrawDebugData значение {}
```

<a id="sym-1566987"></a>

## FNavigationMethodProximity::FindNextFocusableWidget

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 45 · function

```
TSharedPtr<SWidget> FNavigationMethodProximity::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

AST · строки 45–58

```
48 Вызывает DisabledDestinations.Add(StartingWidget.Widget)
50 Объявляет — const FSlateRect WidgetRect = HittestGrid->GetWidgetRenderBoundingRect(StartingWidget.Widget);
51 Объявляет — const FSlateRect BoundaryRect = HittestGrid->GetWidgetRenderBoundingRect(RuleWidget.Widget);
53 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
54   Вызывает PrepareDrawDebugData(WidgetRect, Direction)
57 Возвращает FindFocusableWidgetFromRect(WidgetRect, BoundaryRect, Direction, NavigationReply, UserIndex)
```

<a id="sym-1566988"></a>

## FNavigationMethodProximity::FindFocusableWidgetFromRect

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 60 · function

```
TSharedPtr<SWidget> FNavigationMethodProximity::FindFocusableWidgetFromRect(const FSlateRect WidgetRect,const FSlateRect BoundaryRect,const EUINavigation Direction,const FNavigationReply & NavigationReply,int32 UserIndex)
```

AST · строки 60–144

```
63 Объявляет — const float SearchDirectionRadians = GetSearchDirectionRadians(Direction);
64 Объявляет — FIntPoint CellDelta(FMath::RoundToInt32(FMath::Cos(SearchDirectionRadians)), FMath::RoundToInt32(FMath::Sin(SearchDirectionRadians)));
66 Объявляет — TArray<FCellSearchInfo> CellsToSearch;
67 Вызывает PopulateCellsToSearch(WidgetRect, Direction, false, CellsToSearch)
69 Объявляет — TSharedPtr<SWidget> BestWidget;
70 Объявляет — float BestWidgetDistance = FLT_MAX;
72 Объявляет — TSharedPtr<SWidget> BestBoundaryWidget;
73 Объявляет — float BestBoundaryWidgetDistance = FLT_MAX;
75 Цикл с условием — while (CellsToSearch.Num())
78   Цикл — for (int32 CellsToSearchIndex = CellsToSearch.Num() - 1; CellsToSearchIndex >= 0; --CellsToSearchIndex )
80     Объявляет — FCellSearchInfo& SearchInfo = CellsToSearch[CellsToSearchIndex];
81     Объявляет — FCellSearchResult CellResult = FindBestWidgetInCell(SearchInfo, BoundaryRect, Direction, NavigationReply, UserIndex);
82     Обновляет SearchInfo.CurrentCellPoint операцией += с CellDelta
84     Если (CellResult.Widget.IsValid())
88       Если (!IsParentsEnabled(CellResult.Widget.Get()))
91         Вызывает DisabledDestinations.Add(CellResult.Widget)
92         Возвращает FindFocusableWidgetFromRect(WidgetRect, BoundaryRect, Direction, NavigationReply, UserIndex)
96     Выбор ветви — switch(CellResult.Action)
98       Ветка ECellSearchResultAction::EndSearch
100         Вызывает CellsToSearch.RemoveAt(CellsToSearchIndex)
101         Выходит из ближайшего цикла или switch — break;
103       Ветка ECellSearchResultAction::ApplyBoundaryRule
105         Вызывает CellsToSearch.RemoveAt(CellsToSearchIndex)
106         Вызывает HandleBoundaryRule(WidgetRect, BoundaryRect, Direction, NavigationReply, CellResult, SearchInfo, CellsToSearch)
107         Выходит из ближайшего цикла или switch — break;
109       Ветка ECellSearchResultAction::ContinueSearch
110         Выходит из ближайшего цикла или switch — break;
113     Если (CellResult.Widget.IsValid())
116       Если (!SearchInfo.bWrapped && CellResult.Action != ECellSearchResultAction::ApplyBoundaryRule)
118         Если (CellResult.Distance < BestWidgetDistance)
120           Записывает в BestWidget значение CellResult.Widget
121           Записывает в BestWidgetDistance значение CellResult.Distance
124       Иначе
126         Если (CellResult.Distance < BestBoundaryWidgetDistance)
128           Записывает в BestBoundaryWidget значение CellResult.Widget
129           Записывает в BestBoundaryWidgetDistance значение CellResult.Distance
138 Если (BestWidget == nullptr)
140   Возвращает BestBoundaryWidget
143 Возвращает BestWidget
```

<a id="sym-1566989"></a>

## FNavigationMethodProximity::FindBestWidgetInCell

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 146 · function

```
FNavigationMethodProximity::FCellSearchResult FNavigationMethodProximity::FindBestWidgetInCell(const FCellSearchInfo & SearchInfo,const FSlateRect BoundaryRect,const EUINavigation Direction,const FNavigationReply & NavigationReply,int32 UserIndex)
```

AST · строки 146–219

```
148 Объявляет — FCellSearchResult CellResult;
149 Записывает в CellResult.Action значение ECellSearchResultAction::ContinueSearch
152 Если (!HittestGrid->IsValidCellCoord(SearchInfo.CurrentCellPoint))
154   Записывает в CellResult.Action значение ECellSearchResultAction::ApplyBoundaryRule
155   Возвращает CellResult
158 Объявляет — auto WidgetFunc = [&](TSharedPtr<SWidget> Candidate) { if (VisitedWidgets.Contains(Candidate.Get())) { return false; } VisitedWidgets.Add(Candidate.Get()); const FSlateRect CandidateRect = HittestGrid->GetWidgetRenderBoundingRect(Candidate); if (!IsOutsideNavigationEdge(Direction, SearchInfo.CurrentSearchRect, CandidateRect)) { #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::DoesNotIntersect); #endif return false; } float Distance = CalculateDistance(Direction, SearchInfo.CurrentSearchRect, CandidateRect); #if WITH_SLATE_DEBUGGING DebugCandidateDistance(Direction, SearchInfo.CurrentSearchRect, CandidateRect, Distance); #endif // If this found widget isn't closer then the previously found widget then keep looking. if (CellResult.Widget.IsValid() && Distance >= CellResult.Distance) { #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::PreviousWidgetIsBetter); #endif return false; } // If the candidate is better, ensure its hierarchy is valid if (!IsParentsEnabled(Candidate.Get())) { DisabledDestinations.Add(Candidate); #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::ParentDisabled); #endif return false; } CellResult.Widget = Candidate; CellResult.WidgetRect = CandidateRect; CellResult.Distance = Distance; CellResult.SearchRect = SearchInfo.CurrentSearchRect; CellResult.Action = ECellSearchResultAction::EndSearch; return true; };
209 Объявляет — const FIntPoint CurrentCellPoint = SearchInfo.CurrentCellPoint;
210 Вызывает ForEachFocusableWidgetsInCell(CurrentCellPoint.X, CurrentCellPoint.Y, NavigationReply, UserIndex, WidgetFunc)
213 Если (CellResult.Widget.IsValid() && !FSlateRect::DoRectanglesIntersect(BoundaryRect, CellResult.WidgetRect))
215   Записывает в CellResult.Action значение ECellSearchResultAction::ApplyBoundaryRule
218 Возвращает CellResult
```

<a id="sym-1566990"></a>

## FNavigationMethodProximity::FindBestWidgetInCell::__anon1596c3a90102

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 159 · function

```
FNavigationMethodProximity::FindBestWidgetInCell::__anon1596c3a90102(TSharedPtr<SWidget> Candidate)
```

Лямбда AST · строки 159–207

```
158 Захват лямбды — [&]
160 Если (VisitedWidgets.Contains(Candidate.Get()))
162   Возвращает false
164 Вызывает VisitedWidgets.Add(Candidate.Get())
166 Объявляет — const FSlateRect CandidateRect = HittestGrid->GetWidgetRenderBoundingRect(Candidate);
168 Если (!IsOutsideNavigationEdge(Direction, SearchInfo.CurrentSearchRect, CandidateRect))
170   Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
171     Вызывает AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::DoesNotIntersect)
173   Возвращает false
176 Объявляет — float Distance = CalculateDistance(Direction, SearchInfo.CurrentSearchRect, CandidateRect);
178 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
179   Вызывает DebugCandidateDistance(Direction, SearchInfo.CurrentSearchRect, CandidateRect, Distance)
183 Если (CellResult.Widget.IsValid() && Distance >= CellResult.Distance)
185   Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
186     Вызывает AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::PreviousWidgetIsBetter)
188   Возвращает false
192 Если (!IsParentsEnabled(Candidate.Get()))
194   Вызывает DisabledDestinations.Add(Candidate)
195   Ветка препроцессора — #if WITH_SLATE_DEBUGGING || WITH_SLATE_NAVIGATION_DEBUGGING
196     Вызывает AddDebugIntermediateResult(Candidate, HittestGridDebuggingText::ParentDisabled)
198   Возвращает false
201 Записывает в CellResult.Widget значение Candidate
202 Записывает в CellResult.WidgetRect значение CandidateRect
203 Записывает в CellResult.Distance значение Distance
204 Записывает в CellResult.SearchRect значение SearchInfo.CurrentSearchRect
205 Записывает в CellResult.Action значение ECellSearchResultAction::EndSearch
206 Возвращает true
```

<a id="sym-1566991"></a>

## FNavigationMethodProximity::HandleBoundaryRule

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 221 · function

```
void FNavigationMethodProximity::HandleBoundaryRule(const FSlateRect SourceRect,const FSlateRect BoundaryRect,const EUINavigation Direction,const FNavigationReply & NavigationReply,FCellSearchResult & OutCellResult,FCellSearchInfo & OutSearchInfo,TArray<FCellSearchInfo> & OutCellsToSearch)
```

AST · строки 221–289

```
223 Выбор ветви — switch (NavigationReply.GetBoundaryRule())
225   Ветка EUINavigationRule::Explicit
227     Если (GNavigationIgnoreCustomRules)
229       Выходит из ближайшего цикла или switch — break;
232     Записывает в OutCellResult.Widget значение NavigationReply.GetFocusRecipient()
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EUINavigationRule::Custom
236   Ветка EUINavigationRule::CustomBoundary
238     Если (GNavigationIgnoreCustomRules)
240       Выходит из ближайшего цикла или switch — break;
243     Объявляет — const FNavigationDelegate& FocusDelegate = NavigationReply.GetFocusDelegate();
244     Если (FocusDelegate.IsBound())
246       Записывает в OutCellResult.Widget значение FocusDelegate.Execute(Direction)
248     Выходит из ближайшего цикла или switch — break;
250   Ветка EUINavigationRule::Wrap
252     Если (!OutSearchInfo.bWrapped)
255       Объявляет — const FSlateRect WrappedRect = WrapRectWithinBoundary(Direction, BoundaryRect, SourceRect);
256       Вызывает PopulateCellsToSearch(WrappedRect, Direction, true, OutCellsToSearch)
258       Записывает в OutSearchInfo.bWrapped значение true
261       Записывает в OutCellResult.Widget значение nullptr
263     Выходит из ближайшего цикла или switch — break;
265   Ветка EUINavigationRule::Stop
267     Записывает в OutCellResult.Widget значение nullptr
268     Выходит из ближайшего цикла или switch — break;
270   Ветка EUINavigationRule::Escape
272     Выходит из ближайшего цикла или switch — break;
274   Ветка default
276     Выходит из ближайшего цикла или switch — break;
280 Если (OutCellResult.Widget.IsValid())
282   Записывает в OutCellResult.WidgetRect значение HittestGrid->GetWidgetRenderBoundingRect(OutCellResult.Widget)
283   Записывает в OutCellResult.Distance значение CalculateDistance(Direction, OutCellResult.SearchRect, OutCellResult.WidgetRect)
285 Иначе
287   Записывает в OutCellResult.Distance значение FLT_MAX
```

<a id="sym-1566992"></a>

## FNavigationMethodProximity::CalculateSamplePoints

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 291 · function

```
void FNavigationMethodProximity::CalculateSamplePoints(EUINavigation Direction,const FSlateRect & SourceRect,const FSlateRect & DestinationRect,FVector2f & OutSourcePoint,FVector2f & OutDestinationPoint) const
```

AST · строки 291–301

```
297 Объявляет — const FVector2f SearchDirection = GetSearchDirection(Direction);
299 Записывает в OutSourcePoint значение SourceRect.GetCenter() + SourceRect.GetSize() * 0.5f * SearchDirection
300 Записывает в OutDestinationPoint значение DestinationRect.GetCenter() + DestinationRect.GetSize() * -0.5f * SearchDirection
```

<a id="sym-1566993"></a>

## FNavigationMethodProximity::CalculateDistance

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 303 · function

```
float FNavigationMethodProximity::CalculateDistance(EUINavigation Direction,const FSlateRect & SourceRect,const FSlateRect & DestinationRect) const
```

AST · строки 303–309

```
305 Объявляет — FVector2f SourcePoint;
306 Объявляет — FVector2f DestinationPoint;
307 Вызывает CalculateSamplePoints(Direction, SourceRect, DestinationRect, SourcePoint, DestinationPoint)
308 Возвращает UE::Slate::Private::MinkowskiDistance(SourcePoint, DestinationPoint, AlignmentFactor)
```

<a id="sym-1566994"></a>

## FNavigationMethodProximity::PopulateCellsToSearch

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 311 · function

```
void FNavigationMethodProximity::PopulateCellsToSearch(const FSlateRect & SourceRect,EUINavigation Direction,bool bWrapped,TArray<FCellSearchInfo> & OutCellsToSearch)
```

AST · строки 311–370

```
314 Объявляет — const float SearchDirectionRadians = GetSearchDirectionRadians(Direction);
316 Объявляет — FVector2f SearchPointMin, SearchPointMax;
317 Вызывает GetSearchPoints(Direction, SourceRect, SearchPointMin, SearchPointMax)
319 Объявляет — FVector2f CellPointMin = GetCellCoordinate(SearchPointMin);
320 Объявляет — FVector2f CellPointMax = GetCellCoordinate(SearchPointMax);
323 Объявляет — FVector2f EdgeDelta = (CellPointMax - CellPointMin);
324 Вызывает EdgeDelta.Normalize()
325 Цикл — for (float Y = CellPointMin.Y; Y < CellPointMin.Y + EdgeDelta.Y; ++Y)
327   Цикл — for (float X = CellPointMin.X; X < CellPointMin.X + EdgeDelta.X; ++X)
329     Объявляет — const FVector2f EdgePoint(X, Y);
330     Объявляет — FCellSearchInfo SearchInfo(this, SourceRect, EdgePoint, bWrapped);
332     Вызывает OutCellsToSearch.Add(SearchInfo)
337 Объявляет — const float SearchAngleRadians = FMath::DegreesToRadians(SearchAngleDegrees);
338 Объявляет — const FVector2f DeltaMin = FVector2f(FMath::Cos(SearchDirectionRadians + SearchAngleRadians), FMath::Sin(SearchDirectionRadians + SearchAngleRadians));
339 Объявляет — const FVector2f DeltaMax = FVector2f(FMath::Cos(SearchDirectionRadians - SearchAngleRadians), FMath::Sin(SearchDirectionRadians - SearchAngleRadians));
341 Объявляет — bool CheckCellPointMin = true;
342 Объявляет — bool CheckCellPointMax = true;
343 Цикл с условием — while (CheckCellPointMin || CheckCellPointMax)
345   Записывает в CheckCellPointMin значение IsValidCellCoordinate(CellPointMin.X, CellPointMin.Y)
346   Записывает в CheckCellPointMax значение IsValidCellCoordinate(CellPointMax.X, CellPointMax.Y)
348   Если (CheckCellPointMin)
350     Объявляет — FCellSearchInfo SearchInfo(this, SourceRect, CellPointMin, bWrapped);
351     Вызывает OutCellsToSearch.Add(SearchInfo)
353     Обновляет CellPointMin операцией += с DeltaMin
355   Если (CheckCellPointMax)
357     Объявляет — FCellSearchInfo SearchInfo(this, SourceRect, CellPointMax, bWrapped);
359     Вызывает OutCellsToSearch.Add(SearchInfo)
360     Обновляет CellPointMax операцией += с DeltaMax
364 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
365   Перебор — for (const FCellSearchInfo& Cell : OutCellsToSearch)
367     Вызывает DebugSearchCell(Cell)
```

<a id="sym-1566995"></a>

## FNavigationMethodProximity::GetSearchDirection

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 372 · function

```
FVector2f FNavigationMethodProximity::GetSearchDirection(const EUINavigation Direction) const
```

AST · строки 372–388

```
374 Выбор ветви — switch (Direction)
376   Ветка EUINavigation::Left
377     Возвращает FVector2f(-1.0f, 0.0f)
378   Ветка EUINavigation::Right
379     Возвращает FVector2f(1.0f, 0.0f)
380   Ветка EUINavigation::Up
381     Возвращает FVector2f(0.0f, -1.0f)
382   Ветка EUINavigation::Down
383     Возвращает FVector2f(0.0f, 1.0f)
384   Ветка default
385     Вызывает check(false)
387 Возвращает FVector2f()
```

<a id="sym-1566996"></a>

## FNavigationMethodProximity::GetSearchPoints

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 390 · function

```
void FNavigationMethodProximity::GetSearchPoints(const EUINavigation Direction,const FSlateRect & SourceRect,FVector2f & OutCellSearchPointMin,FVector2f & OutCellSearchPointMax) const
```

AST · строки 390–419

```
392 Если (!GNavigationSearchFromCorners)
395   Записывает в OutCellSearchPointMin значение SourceRect.GetCenter() + SourceRect.GetSize() * 0.5f * GetSearchDirection(Direction)
396   Записывает в OutCellSearchPointMax значение OutCellSearchPointMin
397   Завершает вызов без значения
400 Выбор ветви — switch (Direction)
402   Ветка EUINavigation::Left
403     Записывает в OutCellSearchPointMin значение FVector2f(SourceRect.Left, SourceRect.Top)
404     Записывает в OutCellSearchPointMax значение FVector2f(SourceRect.Left, SourceRect.Bottom)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка EUINavigation::Right
407     Записывает в OutCellSearchPointMin значение FVector2f(SourceRect.Right, SourceRect.Top)
408     Записывает в OutCellSearchPointMax значение FVector2f(SourceRect.Right, SourceRect.Bottom)
409     Выходит из ближайшего цикла или switch — break;
410   Ветка EUINavigation::Up
411     Записывает в OutCellSearchPointMin значение FVector2f(SourceRect.Left, SourceRect.Top)
412     Записывает в OutCellSearchPointMax значение FVector2f(SourceRect.Right, SourceRect.Top)
413     Выходит из ближайшего цикла или switch — break;
414   Ветка EUINavigation::Down
415     Записывает в OutCellSearchPointMin значение FVector2f(SourceRect.Left, SourceRect.Bottom)
416     Записывает в OutCellSearchPointMax значение FVector2f(SourceRect.Right, SourceRect.Bottom)
417     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1566997"></a>

## FNavigationMethodProximity::GetSearchDirectionRadians

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 421 · function

```
float FNavigationMethodProximity::GetSearchDirectionRadians(const EUINavigation Direction) const
```

AST · строки 421–437

```
423 Выбор ветви — switch (Direction)
425   Ветка EUINavigation::Left
426     Возвращает static_cast<float>(PI)
427   Ветка EUINavigation::Right
428     Возвращает 0.0f
429   Ветка EUINavigation::Up
430     Возвращает static_cast<float>(-PI) / 2.0f
431   Ветка EUINavigation::Down
432     Возвращает static_cast<float>(PI) / 2.0f
433   Ветка default
434     Вызывает check(false)
436 Возвращает 0
```

<a id="sym-1566998"></a>

## FNavigationMethodProximity::IsOutsideNavigationEdge

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 439 · function

```
bool FNavigationMethodProximity::IsOutsideNavigationEdge(const EUINavigation Direction,const FSlateRect & SourceRect,const FSlateRect & DestinationRect) const
```

AST · строки 439–455

```
441 Выбор ветви — switch (Direction)
443   Ветка EUINavigation::Left
444     Возвращает DestinationRect.Right - OverlapThreshold < SourceRect.Left
445   Ветка EUINavigation::Right
446     Возвращает DestinationRect.Left + OverlapThreshold > SourceRect.Right
447   Ветка EUINavigation::Up
448     Возвращает DestinationRect.Bottom - OverlapThreshold < SourceRect.Top
449   Ветка EUINavigation::Down
450     Возвращает DestinationRect.Top + OverlapThreshold > SourceRect.Bottom
451   Ветка default
452     Вызывает check(false)
454 Возвращает 0
```

<a id="sym-1566999"></a>

## FNavigationMethodProximity::WrapRectWithinBoundary

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 457 · function

```
FSlateRect FNavigationMethodProximity::WrapRectWithinBoundary(const EUINavigation Direction,const FSlateRect & BoundaryRect,const FSlateRect & SourceRect) const
```

AST · строки 457–498

```
459 Выбор ветви — switch (Direction)
461   Ветка EUINavigation::Left
463     Объявляет — FSlateRect OutRect = SourceRect;
464     Объявляет — float Width = OutRect.GetSize().X;
465     Записывает в OutRect.Left значение BoundaryRect.Right
466     Записывает в OutRect.Right значение OutRect.Left + Width
467     Возвращает OutRect
469   Ветка EUINavigation::Right
471     Объявляет — FSlateRect OutRect = SourceRect;
472     Объявляет — float Width = OutRect.GetSize().X;
473     Записывает в OutRect.Right значение BoundaryRect.Left
474     Записывает в OutRect.Left значение OutRect.Right - Width
475     Возвращает OutRect
477   Ветка EUINavigation::Up
479     Объявляет — FSlateRect OutRect = SourceRect;
480     Объявляет — float Height = OutRect.GetSize().Y;
481     Записывает в OutRect.Top значение BoundaryRect.Bottom
482     Записывает в OutRect.Bottom значение OutRect.Top + Height
483     Возвращает OutRect
485   Ветка EUINavigation::Down
487     Объявляет — FSlateRect OutRect = SourceRect;
488     Объявляет — float Height = OutRect.GetSize().Y;
489     Записывает в OutRect.Bottom значение BoundaryRect.Top
490     Записывает в OutRect.Top значение OutRect.Bottom - Height
491     Возвращает OutRect
493   Ветка default
494     Вызывает check(false)
497 Возвращает FSlateRect()
```

<a id="sym-1567000"></a>

## FNavigationMethodProximity::PrepareDrawDebugData

Source/Runtime/SlateCore/Private/Input/NavigationMethodProximity.cpp, строка 502 · function

```
void FNavigationMethodProximity::PrepareDrawDebugData(const FSlateRect & SourceRect,EUINavigation Direction)
```

AST · строки 502–545

```
505 Вызывает DrawDebugData.Points.Add(SourceRect.GetTopLeft())
506 Вызывает DrawDebugData.Points.Add(SourceRect.GetTopRight())
507 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
508 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
510 Вызывает DrawDebugData.Points.Add(SourceRect.GetTopRight())
511 Вызывает DrawDebugData.Points.Add(SourceRect.GetBottomRight())
512 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
513 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
515 Вызывает DrawDebugData.Points.Add(SourceRect.GetBottomRight())
516 Вызывает DrawDebugData.Points.Add(SourceRect.GetBottomLeft())
517 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
518 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
520 Вызывает DrawDebugData.Points.Add(SourceRect.GetTopLeft())
521 Вызывает DrawDebugData.Points.Add(SourceRect.GetBottomLeft())
522 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
523 Вызывает DrawDebugData.Colors.Add(FLinearColor::Green)
526 Объявляет — FVector2f SearchPointMin, SearchPointMax;
527 Вызывает GetSearchPoints(Direction, SourceRect, SearchPointMin, SearchPointMax)
529 Объявляет — const float SearchDirectionRadians = GetSearchDirectionRadians(Direction);
530 Объявляет — const float SearchAngleRadians = FMath::DegreesToRadians(SearchAngleDegrees);
531 Объявляет — const FVector2f DirectionMin = FVector2f(FMath::Cos(SearchDirectionRadians + SearchAngleRadians), FMath::Sin(SearchDirectionRadians + SearchAngleRadians));
532 Объявляет — const FVector2f DirectionMax = FVector2f(FMath::Cos(SearchDirectionRadians - SearchAngleRadians), FMath::Sin(SearchDirectionRadians - SearchAngleRadians));
534 Объявляет — const float RayLength = 500;
535 Вызывает DrawDebugData.Points.Add(SearchPointMin)
536 Вызывает DrawDebugData.Points.Add(SearchPointMin + DirectionMin * RayLength)
537 Вызывает DrawDebugData.Colors.Add(FLinearColor::Blue)
538 Вызывает DrawDebugData.Colors.Add(FLinearColor::Blue)
540 Вызывает DrawDebugData.Points.Add(SearchPointMax)
541 Вызывает DrawDebugData.Points.Add(SearchPointMax + DirectionMax * RayLength)
542 Вызывает DrawDebugData.Colors.Add(FLinearColor::Blue)
543 Вызывает DrawDebugData.Colors.Add(FLinearColor::Blue)
```

