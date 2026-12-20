# Записи 1120001–1121000

[По модулям](README.md) · [Предыдущий том](symbols-1120.md) · [Следующий том](symbols-1122.md)

<a id="sym-1120001"></a>

## FEDLCookChecker::FindOrAddNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 569 · function

```
FEDLCookChecker::FEDLNodeID FEDLCookChecker::FindOrAddNode(const FEDLNodeHash & NodeHash)
```

AST · строки 569–585

```
571 Объявляет — uint32 TypeHash = GetTypeHash(NodeHash);
572 Объявляет — FEDLNodeID* NodeIDPtr = NodeHashToNodeID.FindByHash(TypeHash, NodeHash);
573 Если (NodeIDPtr)
575   Возвращает *NodeIDPtr
578 Объявляет — FName Name = NodeHash.GetName();
579 Объявляет — FEDLNodeHash ParentHash;
580 Объявляет — FEDLNodeID ParentID = NodeHash.TryGetParent(ParentHash) ? FindOrAddNode(ParentHash) : NodeIDInvalid;
581 Объявляет — FEDLNodeID NodeID = Nodes.Num();
582 Объявляет — FEDLNodeData& NewNodeData = Nodes.Emplace_GetRef(NodeID, ParentID, Name, NodeHash.GetObjectEvent());
583 Вызывает NodeHashToNodeID.AddByHash(TypeHash, NewNodeData.GetNodeHash(*this), NodeID)
584 Возвращает NodeID
```

<a id="sym-1120002"></a>

## FEDLCookChecker::FindOrAddNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 587 · function

```
FEDLCookChecker::FEDLNodeID FEDLCookChecker::FindOrAddNode(FEDLNodeData && NodeData,const FEDLCookChecker & OldOwnerOfNode,FEDLNodeID ParentIDInThis,bool & bNew)
```

AST · строки 587–605

```
591 Объявляет — FEDLNodeHash NodeHash = NodeData.GetNodeHash(OldOwnerOfNode);
592 Объявляет — uint32 TypeHash = GetTypeHash(NodeHash);
593 Объявляет — FEDLNodeID* NodeIDPtr = NodeHashToNodeID.FindByHash(TypeHash, NodeHash);
594 Если (NodeIDPtr)
596   Записывает в bNew значение false
597   Возвращает *NodeIDPtr
600 Объявляет — FEDLNodeID NodeID = Nodes.Num();
601 Объявляет — FEDLNodeData& NewNodeData = Nodes.Emplace_GetRef(NodeID, ParentIDInThis, NodeData.Name, MoveTemp(NodeData));
602 Вызывает NodeHashToNodeID.AddByHash(TypeHash, NewNodeData.GetNodeHash(*this), NodeID)
603 Записывает в bNew значение true
604 Возвращает NodeID
```

<a id="sym-1120003"></a>

## FEDLCookChecker::FindNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 607 · function

```
FEDLCookChecker::FEDLNodeID FEDLCookChecker::FindNode(const FEDLNodeHash & NodeHash)
```

AST · строки 607–611

```
609 Объявляет — const FEDLNodeID* NodeIDPtr = NodeHashToNodeID.Find(NodeHash);
610 Возвращает NodeIDPtr ? *NodeIDPtr : NodeIDInvalid
```

<a id="sym-1120004"></a>

## FEDLCookChecker::Merge

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 613 · function

```
void FEDLCookChecker::Merge(FEDLCookChecker && Other)
```

AST · строки 613–688

```
615 Если (Nodes.Num() == 0)
617   Вызывает Swap(Nodes, Other.Nodes)
618   Вызывает Swap(NodeHashToNodeID, Other.NodeHashToNodeID)
619   Вызывает Swap(NodePrereqs, Other.NodePrereqs)
622   Перебор — for (TPair<FEDLNodeHash, FEDLNodeID>& KVPair : NodeHashToNodeID)
624     Объявляет — FEDLNodeHash& NodeHash = KVPair.Key;
625     Вызывает NodeHash.SetNodes(&Nodes)
628 Иначе
630   Вызывает Other.NodeHashToNodeID.Empty()
632   Объявляет — TArray<FEDLNodeID> RemapIDs;
633   Вызывает RemapIDs.Reserve(Other.Nodes.Num())
634   Перебор — for (FEDLNodeData& NodeData : Other.Nodes)
636     Объявляет — FEDLNodeID ParentID;
637     Если (NodeData.ParentID == NodeIDInvalid)
639       Записывает в ParentID значение NodeIDInvalid
641     Иначе
645       Вызывает check(NodeData.ParentID < NodeData.ID)
646       Записывает в ParentID значение RemapIDs[NodeData.ParentID]
649     Объявляет — bool bNew;
650     Объявляет — FEDLNodeID NodeID = FindOrAddNode(MoveTemp(NodeData), Other, ParentID, bNew);
651     Если (!bNew)
653       Вызывает Nodes[NodeID].Merge(MoveTemp(NodeData))
655     Вызывает RemapIDs.Add(NodeID)
658   Перебор — for (const TPair<FEDLNodeID, TArray<FEDLNodeID>>& Prereq : Other.NodePrereqs)
662     Объявляет — FEDLNodeID SourceID = RemapIDs[Prereq.Key];
663     Объявляет — TArray<FEDLNodeID>& EdgeList = NodePrereqs.FindOrAdd(SourceID);
664     Перебор — for (FEDLNodeID OtherTargetID : Prereq.Value)
666       Объявляет — FEDLNodeID TargetID = RemapIDs[OtherTargetID];
667       Вызывает EdgeList.Add(TargetID)
671   Вызывает Other.NodePrereqs.Empty()
672   Вызывает Other.Nodes.Empty()
675 Если (PackagesWithUnknownExports.Num() == 0)
677   Вызывает Swap(PackagesWithUnknownExports, Other.PackagesWithUnknownExports)
679 Иначе
681   Вызывает PackagesWithUnknownExports.Reserve(Other.PackagesWithUnknownExports.Num())
682   Перебор — for (FName PackageName : Other.PackagesWithUnknownExports)
684     Вызывает PackagesWithUnknownExports.Add(PackageName)
686   Вызывает Other.PackagesWithUnknownExports.Empty()
```

<a id="sym-1120005"></a>

## FEDLCookChecker::AccumulateAndClear

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 690 · function

```
FEDLCookChecker FEDLCookChecker::AccumulateAndClear()
```

AST · строки 690–706

```
692 Объявляет — FEDLCookChecker Accumulator;
694 Объявляет — FScopeLock CookCheckerInstanceLock(&CookCheckerInstanceCritical);
695 Перебор — for (FEDLCookChecker* Checker : CookCheckerInstances)
697   Если (Checker->bIsActive)
699     Записывает в Accumulator.bIsActive значение true
700     Вызывает Accumulator.Merge(MoveTemp(*Checker))
701     Вызывает Checker->Reset()
702     Записывает в Checker->bIsActive значение true
705 Возвращает Accumulator
```

<a id="sym-1120006"></a>

## FEDLCookChecker::Verify

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 708 · function

```
void FEDLCookChecker::Verify(const TFunction<void (UE::FLogRecord && Record)> & MessageCallback,const TFunction<FString (FName PackageName)> & GetInstigatorChain,bool bFullReferencesExpected)
```

AST с фрагментами · строки 708–830

```
712 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
714 Вызывает check(!UE::IsSavingPackage())
715 Объявляет — FEDLCookChecker Accumulator = AccumulateAndClear();
717 Объявляет — FString SeverityStr;
718 Вызывает GConfig->GetString(TEXT("CookSettings"), TEXT("CookContentMissingSeverity"), SeverityStr, GEditorIni)
719 Объявляет — ELogVerbosity::Type MissingContentSeverity = ParseLogVerbosityFromString(SeverityStr);
721 Если (Accumulator.bIsActive)
723   Объявляет — double StartTime = FPlatformTime::Seconds();
725   Если (bFullReferencesExpected)
728     Перебор — for (const FEDLNodeData& NodeData : Accumulator.Nodes)
730       Если (NodeData.bIsExport)
733         Переходит к следующей итерации — continue;
736       Если (Accumulator.PackagesWithUnknownExports.Contains(NodeData.GetPackageName(Accumulator)))
740         Переходит к следующей итерации — continue;
744       Если (NodeData.ImportingPackagesSorted.IsEmpty())
746         Переходит к следующей итерации — continue;
749       Объявляет — const FEDLNodeData* NodeDataOfExportPackage = &NodeData;
750       Цикл с условием — while (NodeDataOfExportPackage->ParentID != NodeIDInvalid)
752         Объявляет — int32 ParentNodeIndex = static_cast<int32>(NodeDataOfExportPackage->ParentID);
753         Вызывает check(Accumulator.Nodes.IsValidIndex(ParentNodeIndex))
754         Записывает в NodeDataOfExportPackage значение &Accumulator.Nodes[ParentNodeIndex]
757       Объявляет — const TCHAR* ReasonExportIsMissing = TEXT("");
758       Если (NodeDataOfExportPackage->bIsExport)
760         Записывает в ReasonExportIsMissing значение TEXT("the object was stripped out of the target package when saved")
762       Иначе
764         Записывает в ReasonExportIsMissing значение TEXT("the target package was marked NeverCook or is not cookable for the target platform")
767       Перебор — for (FName PackageName : NodeData.ImportingPackagesSorted)
769         Объявляет — UE::FLogRecord Record;
770         Ветка препроцессора — #if !NO_LOGGING
771           Вызывает Record.SetCategory(LogSavePackage.GetCategoryName())
773         Вызывает Record.SetVerbosity(MissingContentSeverity)
774         Вызывает Record.SetTime(UE::FLogTime::Now())
775         Вызывает Record.SetUtf8Format(UTF8TEXT("Content is missing from cook. Source package referenced an object in target package but {Reason}.") UTF8TEXT("\n\tSource package: {Source}") UTF8TEXT("\n\tTarget package: {Target}") UTF8TEXT("\n\tReferenced object: {ReferencedObject}") UTF8TEXT("\n\tSourceInstigator: {SourceInstigator}") )
782         Объявляет — FCbWriter Writer;
783         Вызывает Writer.BeginObject()
784         Операция — Writer << "Reason" << ReasonExportIsMissing
785         Операция — Writer << "Source" << WriteToUtf8String<256>(PackageName)
786         Операция — Writer << "Target" << WriteToUtf8String<256>(NodeDataOfExportPackage->Name)
788         Объявляет — TStringBuilder<256> ReferencedObjectStr;
789         Вызывает NodeData.AppendPathName(Accumulator, ReferencedObjectStr)
790         Операция — Writer << "ReferencedObject" << ReferencedObjectStr
792         Операция — Writer << "SourceInstigator" << GetInstigatorChain(PackageName)
793         Вызывает Writer.EndObject()
794         Вызывает Record.SetFields(Writer.Save().AsObject())
796         Вызывает Record.SetFile(__FILE__)
797         Вызывает Record.SetLine(__LINE__)
798         Вызывает MessageCallback(MoveTemp(Record))
804   Объявляет — TSet<FEDLNodeID> Visited;
805   Объявляет — TSet<FEDLNodeID> Stack;
806   Объявляет — bool bHadCycle = false;
807   Перебор — for (TPair<FEDLNodeID, TArray<FEDLNodeID>>& NodePreqsPair : Accumulator.NodePrereqs)
809     Вызывает UniquifyNodePrereqsEdgeList(NodePreqsPair.Value)
811   Перебор — for (const FEDLNodeData& NodeData : Accumulator.Nodes)
813     Если (!NodeData.bIsExport)
815       Переходит к следующей итерации — continue;
817     Объявляет — FEDLNodeID FailNode;
818     Если (Accumulator.CheckForCyclesInner(Visited, Stack, NodeData.ID, FailNode))
820       Вызывает UE_LOGF(LogSavePackage, Error, "----- %ls contained a cycle (listed above).", *Accumulator.Nodes[FailNode].ToString(Accumulator))
821       Записывает в bHadCycle значение true
824   Если (bHadCycle)
826     Вызывает UE_LOGF(LogSavePackage, Fatal, "EDL dep graph contained a cycle (see errors, above). This is fatal at runtime so it is fatal at cook time.")
828   Вызывает UE_LOGF(LogSavePackage, Display, "Took %fs to verify the EDL loading graph.", float(FPlatformTime::Seconds() - StartTime))
```

<a id="sym-1120007"></a>

## FEDLCookChecker::MoveToCompactBinaryAndClear

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 832 · function

```
void FEDLCookChecker::MoveToCompactBinaryAndClear(FCbWriter & Writer,bool & bOutHasData)
```

AST · строки 832–849

```
834 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
836 Записывает в bOutHasData значение false
837 Объявляет — FEDLCookChecker Accumulator = AccumulateAndClear();
838 Если (!Accumulator.bIsActive)
840   Завершает вызов без значения
842 Если (Accumulator.Nodes.IsEmpty() && Accumulator.NodePrereqs.IsEmpty() && Accumulator.PackagesWithUnknownExports.IsEmpty())
844   Завершает вызов без значения
846 Записывает в bOutHasData значение true
848 Вызывает Accumulator.WriteToCompactBinary(Writer)
```

<a id="sym-1120008"></a>

## FEDLCookChecker::AppendFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 851 · function

```
bool FEDLCookChecker::AppendFromCompactBinary(FCbFieldView Field)
```

AST · строки 851–862

```
853 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
854 Объявляет — FEDLCookChecker Instance;
855 Если (!Instance.ReadFromCompactBinary(Field))
857   Возвращает false
859 Объявляет — FEDLCookChecker& CurrentChecker = FEDLCookCheckerThreadState::Get().Checker;
860 Вызывает CurrentChecker.Merge(MoveTemp(Instance))
861 Возвращает true
```

<a id="sym-1120009"></a>

## FEDLCookChecker::WriteToCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 864 · function

```
void FEDLCookChecker::WriteToCompactBinary(FCbWriter & Writer)
```

AST · строки 864–905

```
866 Вызывает Writer.BeginObject()
868 Вызывает Writer.BeginArray("Nodes")
869 Перебор — for (const FEDLNodeData& Node : Nodes)
871   Операция — Writer << Node.Name
872   Операция — Writer << Node.ImportingPackagesSorted
873   Операция — Writer << Node.ParentID
874   Операция — Writer << static_cast<uint8>(Node.ObjectEvent)
875   Операция — Writer << Node.bIsExport
877 Вызывает Writer.EndArray()
878 Вызывает Writer.BeginArray("NodePrereqs")
880 Объявляет — uint32 NumSources = static_cast<uint32>(NodePrereqs.Num());
881 Операция — Writer << NumSources
884 Перебор — for (TPair<FEDLNodeID, TArray<FEDLNodeID>>& Pair : NodePrereqs)
886   Операция — Writer << static_cast<uint32>(Pair.Key)
887   Объявляет — TArray<FEDLNodeID>& EdgeList = Pair.Value;
888   Вызывает UniquifyNodePrereqsEdgeList(EdgeList)
889   Объявляет — uint32 NumDests = static_cast<uint32>(EdgeList.Num());
890   Операция — Writer << NumDests
891   Перебор — for (FEDLNodeID Dest : EdgeList)
893     Операция — Writer << static_cast<uint32>(Dest)
896 Вызывает Writer.EndArray()
897 Вызывает Writer.BeginArray("PackagesWithUnknownExports")
898 Перебор — for (FName PackageName : PackagesWithUnknownExports)
900   Операция — Writer << PackageName
902 Вызывает Writer.EndArray()
904 Вызывает Writer.EndObject()
```

<a id="sym-1120010"></a>

## FEDLCookChecker::ReadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 907 · function

```
bool FEDLCookChecker::ReadFromCompactBinary(FCbFieldView Field)
```

AST с фрагментами · строки 907–1002

```
909 Вызывает Reset()
911 Объявляет — bool bSuccess = false;
912 Операция — ON_SCOPE_EXIT { if (!bSuccess) { Reset(); } }
920 Объявляет — FCbFieldView NodesField = Field["Nodes"];
921 Объявляет — const uint64 NumNodes = NodesField.AsArrayView().Num() / 5;
922 Если (NumNodes > MAX_int32)
924   Возвращает false
926 Вызывает Nodes.Reserve(static_cast<int32>(NumNodes))
927 Если (NodesField.HasError())
929   Возвращает false
931 Объявляет — FCbFieldViewIterator NodeIter = NodesField.CreateViewIterator();
932 Цикл с условием — while (NodeIter)
934   Объявляет — FEDLNodeID NodeID = Nodes.Num();
935   Объявляет — FEDLNodeData& Node = Nodes.Emplace_GetRef();
936   Записывает в Node.ID значение NodeID
937   Если (!LoadFromCompactBinary(NodeIter, Node.Name))
937     Возвращает false
938   Операция — ++NodeIter
939   Если (!LoadFromCompactBinary(NodeIter, Node.ImportingPackagesSorted))
939     Возвращает false
940   Операция — ++NodeIter
941   Если (!LoadFromCompactBinary(NodeIter, Node.ParentID))
941     Возвращает false
942   Операция — ++NodeIter
943   Объявляет — uint8 LocalObjectEvent;
944   Если (!LoadFromCompactBinary(NodeIter, LocalObjectEvent))
944     Возвращает false
945   Если (LocalObjectEvent > static_cast<uint8>(EObjectEvent::Max))
945     Возвращает false
946   Записывает в Node.ObjectEvent значение static_cast<EObjectEvent>(LocalObjectEvent)
947   Операция — ++NodeIter
948   Если (!LoadFromCompactBinary(NodeIter, Node.bIsExport))
948     Возвращает false
949   Операция — ++NodeIter
952 Объявляет — FCbFieldView PrereqsField = Field["NodePrereqs"];
953 Объявляет — FCbFieldViewIterator PrereqsIter = PrereqsField.CreateViewIterator();
954 Объявляет — uint32 NumSources = 0;
955 Если (!LoadFromCompactBinary(PrereqsIter++, NumSources))
955   Возвращает false
956 Вызывает NodePrereqs.Reserve(static_cast<int32>(NumSources))
957 Цикл с условием — while (PrereqsIter)
959   Объявляет — uint32 SourceAsInt;
960   Если (!LoadFromCompactBinary(PrereqsIter++, SourceAsInt))
960     Возвращает false
961   Объявляет — uint32 NumDests;
962   Если (!LoadFromCompactBinary(PrereqsIter++, NumDests))
962     Возвращает false
963   Объявляет — TArray<FEDLNodeID>& EdgeList = NodePrereqs.FindOrAdd(static_cast<FEDLNodeID>(SourceAsInt));
964   Вызывает EdgeList.Reserve(NumDests)
965   Цикл — for (uint32 DestIndex = 0; DestIndex < NumDests; ++DestIndex)
967     Объявляет — uint32 DestAsInt;
968     Если (!LoadFromCompactBinary(PrereqsIter++, DestAsInt))
968       Возвращает false
969     Вызывает EdgeList.Add(DestAsInt)
973 Объявляет — FCbFieldView PackagesWithUnknownExportsField = Field["PackagesWithUnknownExports"];
974 Объявляет — const int64 NumPackagesWithUnknownExports = PackagesWithUnknownExportsField.AsArrayView().Num();
975 Если (NumPackagesWithUnknownExports > MAX_int32)
977   Возвращает false
979 Вызывает PackagesWithUnknownExports.Reserve(static_cast<int32>(NumPackagesWithUnknownExports))
980 Если (PackagesWithUnknownExportsField.HasError())
982   Возвращает false
984 Перебор — for (FCbFieldView PackageNameField : PackagesWithUnknownExportsField)
986   Объявляет — FName PackageName;
987   Если (!LoadFromCompactBinary(PackageNameField, PackageName))
989     Возвращает false
991   Вызывает PackagesWithUnknownExports.Add(PackageName)
994 Перебор — for (const FEDLNodeData& Node : Nodes)
996   Вызывает NodeHashToNodeID.Add(Node.GetNodeHash(*this), Node.ID)
998 Записывает в bIsActive значение !Nodes.IsEmpty() || !NodePrereqs.IsEmpty() || !PackagesWithUnknownExports.IsEmpty()
1000 Записывает в bSuccess значение true
1001 Возвращает true
```

<a id="sym-1120011"></a>

## UE::Cook::FImportExportNode::Save

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1010 · function

```
void UE::Cook::FImportExportNode::Save(FCbWriter & Writer) const
```

AST · строки 1010–1016

```
1012 Вызывает Writer.BeginArray()
1013 Операция — Writer << ObjectName
1014 Операция — Writer << ParentId
1015 Вызывает Writer.EndArray()
```

<a id="sym-1120012"></a>

## UE::Cook::FImportExportNode::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1018 · function

```
bool UE::Cook::FImportExportNode::TryLoad(const FCbFieldView & Field)
```

AST · строки 1018–1030

```
1020 Объявляет — FCbFieldViewIterator ElementView(Field.CreateViewIterator());
1021 Если (!LoadFromCompactBinary(ElementView++, ObjectName))
1023   Возвращает false
1025 Если (!LoadFromCompactBinary(ElementView++, ParentId))
1027   Возвращает false
1029 Возвращает true
```

<a id="sym-1120013"></a>

## UE::Cook::FImportsCheckerData::Save

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1032 · function

```
void UE::Cook::FImportsCheckerData::Save(FCbWriter & Writer) const
```

AST · строки 1032–1038

```
1034 Вызывает Writer.BeginObject()
1035 Операция — Writer << "Imports" << Imports
1036 Операция — Writer << "Exports" << Exports
1037 Вызывает Writer.EndObject()
```

<a id="sym-1120014"></a>

## UE::Cook::FImportsCheckerData::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1040 · function

```
bool UE::Cook::FImportsCheckerData::TryLoad(const FCbFieldView & Field)
```

AST · строки 1040–1069

```
1042 Объявляет — bool bImports = false;
1043 Объявляет — bool bExports = false;
1044 Цикл — for (FCbFieldViewIterator ElementView(Field.CreateViewIterator()); ElementView; )
1046   Объявляет — const FCbFieldViewIterator Last = ElementView;
1047   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("Imports")))
1049     Записывает в bImports значение true
1050     Если (!LoadFromCompactBinary(ElementView++, Imports))
1052       Возвращает false
1055   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("Exports")))
1057     Записывает в bExports значение true
1058     Если (!LoadFromCompactBinary(ElementView++, Exports))
1060       Возвращает false
1063   Если (ElementView == Last)
1065     Операция — ++ElementView
1068 Возвращает bImports && bExports
```

<a id="sym-1120015"></a>

## UE::Cook::FImportsCheckerData::FromObjectLists

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1071 · function

```
FImportsCheckerData UE::Cook::FImportsCheckerData::FromObjectLists(TConstArrayView<UObject * > Imports,TConstArrayView<UObject * > Exports)
```

AST · строки 1071–1087

```
1074 Объявляет — FImportsCheckerData Result;
1075 Объявляет — TArray<UObject*> FilteredImports;
1076 Вызывает FilteredImports.Reserve(Imports.Num())
1077 Перебор — for (UObject* Import : Imports)
1079   Если (!Import->GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn))
1081     Вызывает FilteredImports.Add(Import)
1084 Записывает в Result.Imports значение ObjectListToNodeList(FilteredImports)
1085 Записывает в Result.Exports значение ObjectListToNodeList(Exports)
1086 Возвращает Result
```

<a id="sym-1120016"></a>

## UE::Cook::FImportsCheckerData::ObjectListToNodeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 1089 · function

```
TArray<FImportExportNode> UE::Cook::FImportsCheckerData::ObjectListToNodeList(TConstArrayView<UObject * > Objects)
```

AST · строки 1089–1141

```
1091 Объявляет — TArray<FImportExportNode> Result;
1100 Объявляет — TArray<UObject*, TInlineAllocator<10>> Stack;
1101 Объявляет — TMap<UObject*, int32> Map;
1102 Вызывает Map.Reserve(Objects.Num())
1103 Перебор — for (UObject* LeafObject : Objects)
1105   Вызывает check(Stack.IsEmpty())
1106   Объявляет — int32 ParentIndex = -1;
1107   Объявляет — UObject* Current = LeafObject;
1108   Цикл с условием — while (Current)
1110     Объявляет — int32 CurrentIndex = -1;
1111     Объявляет — int32* CurrentIndexPtr = Map.Find(Current);
1112     Если (CurrentIndexPtr)
1114       Записывает в CurrentIndex значение *CurrentIndexPtr
1116     Иначе
1118       Объявляет — UObject* Outer = Current->GetOuter();
1119       Если (Outer && ParentIndex == -1)
1121         Вызывает Stack.Push(Current)
1122         Записывает в Current значение Outer
1123         Переходит к следующей итерации — continue;
1126       Записывает в CurrentIndex значение Result.Num()
1127       Объявляет — FImportExportNode& CurrentNode = Result.Emplace_GetRef();
1128       Вызывает check(Current)
1129       Записывает в CurrentNode.ObjectName значение Current->GetFName()
1130       Записывает в CurrentNode.ParentId значение ParentIndex
1131       Вызывает Map.Add(Current, CurrentIndex)
1134     Вызывает check(0 <= CurrentIndex && CurrentIndex < Result.Num())
1135     Записывает в ParentIndex значение CurrentIndex
1136     Записывает в Current значение !Stack.IsEmpty() ? Stack.Pop(EAllowShrinking::No) : nullptr
1140 Возвращает Result
```

<a id="sym-1120017"></a>

## UE::Cook::FImportExportNode::Save

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 35 · prototype

```
void UE::Cook::FImportExportNode::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120011)

<a id="sym-1120018"></a>

## UE::Cook::FImportExportNode::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 36 · prototype

```
bool UE::Cook::FImportExportNode::TryLoad(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120012)

<a id="sym-1120019"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 38 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FImportExportNode & Node)
```

Границы Ctags · строки 38–42

```
40 Вызывает Node.Save(Writer)
41 Возвращает Writer
```

<a id="sym-1120020"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 43 · function

```
bool UE::Cook::LoadFromCompactBinary(const FCbFieldView & Field,FImportExportNode & Node)
```

Возвращает результат Node.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Node.TryLoad(Field)
```

<a id="sym-1120021"></a>

## UE::Cook::FImportsCheckerData::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 59 · prototype

```
bool UE::Cook::FImportsCheckerData::IsEmpty() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120081)

<a id="sym-1120022"></a>

## UE::Cook::FImportsCheckerData::Save

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 60 · prototype

```
void UE::Cook::FImportsCheckerData::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120013)

<a id="sym-1120023"></a>

## UE::Cook::FImportsCheckerData::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 61 · prototype

```
bool UE::Cook::FImportsCheckerData::TryLoad(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120014)

<a id="sym-1120024"></a>

## UE::Cook::FImportsCheckerData::FromObjectLists

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 63 · prototype

```
FImportsCheckerData UE::Cook::FImportsCheckerData::FromObjectLists(TConstArrayView<UObject * > Imports,TConstArrayView<UObject * > Exports)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120015)

<a id="sym-1120025"></a>

## UE::Cook::FImportsCheckerData::ObjectListToNodeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 65 · prototype

```
TArray<FImportExportNode> UE::Cook::FImportsCheckerData::ObjectListToNodeList(TConstArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120016)

<a id="sym-1120026"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 68 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FImportsCheckerData & Data)
```

Границы Ctags · строки 68–72

```
70 Вызывает Data.Save(Writer)
71 Возвращает Writer
```

<a id="sym-1120027"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 73 · function

```
bool UE::Cook::LoadFromCompactBinary(const FCbFieldView & Field,FImportsCheckerData & Data)
```

Возвращает результат Data.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Data.TryLoad(Field)
```

<a id="sym-1120028"></a>

## FEDLCookChecker::SetActiveIfNeeded

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 86 · prototype

```
void FEDLCookChecker::SetActiveIfNeeded()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119984)

<a id="sym-1120029"></a>

## FEDLCookChecker::Reset

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 88 · prototype

```
void FEDLCookChecker::Reset()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119985)

<a id="sym-1120030"></a>

## FEDLCookChecker::AddImport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 90 · prototype

```
void FEDLCookChecker::AddImport(TObjectPtr<UObject> Import,UPackage * ImportingPackage)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119986)

<a id="sym-1120031"></a>

## FEDLCookChecker::AddImports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 91 · prototype

```
void FEDLCookChecker::AddImports(TConstArrayView<UE::Cook::FImportExportNode> Imports,FName ImportingPackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119989)

<a id="sym-1120032"></a>

## FEDLCookChecker::AddExport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 92 · prototype

```
void FEDLCookChecker::AddExport(UObject * Export)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119991)

<a id="sym-1120033"></a>

## FEDLCookChecker::AddExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 93 · prototype

```
void FEDLCookChecker::AddExports(TConstArrayView<UE::Cook::FImportExportNode> Exports)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119992)

<a id="sym-1120034"></a>

## FEDLCookChecker::Add

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 94 · prototype

```
void FEDLCookChecker::Add(UE::Cook::FImportsCheckerData & ImportsCheckerData,FName PackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119994)

<a id="sym-1120035"></a>

## FEDLCookChecker::AddArc

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 95 · prototype

```
void FEDLCookChecker::AddArc(UObject * DepObject,bool bDepIsSerialize,UObject * Export,bool bExportIsSerialize)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119995)

<a id="sym-1120036"></a>

## FEDLCookChecker::AddPackageWithUnknownExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 96 · prototype

```
void FEDLCookChecker::AddPackageWithUnknownExports(FName LongPackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119996)

<a id="sym-1120037"></a>

## FEDLCookChecker::StartSavingEDLCookInfoForVerification

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 98 · prototype

```
void FEDLCookChecker::StartSavingEDLCookInfoForVerification()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119998)

<a id="sym-1120038"></a>

## FEDLCookChecker::Verify

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 99 · prototype

```
void FEDLCookChecker::Verify(const TFunction<void (UE::FLogRecord && Record)> & MessageCallback,const TFunction<FString (FName PackageName)> & GetInstigatorChain,bool bFullReferencesExpected)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120006)

<a id="sym-1120039"></a>

## FEDLCookChecker::MoveToCompactBinaryAndClear

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 102 · prototype

```
void FEDLCookChecker::MoveToCompactBinaryAndClear(FCbWriter & Writer,bool & bOutHasData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120007)

<a id="sym-1120040"></a>

## FEDLCookChecker::AppendFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 103 · prototype

```
bool FEDLCookChecker::AppendFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120008)

<a id="sym-1120041"></a>

## FEDLCookChecker::AccumulateAndClear

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 106 · prototype

```
FEDLCookChecker FEDLCookChecker::AccumulateAndClear()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120005)

<a id="sym-1120042"></a>

## FEDLCookChecker::WriteToCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 107 · prototype

```
void FEDLCookChecker::WriteToCompactBinary(FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120009)

<a id="sym-1120043"></a>

## FEDLCookChecker::ReadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 108 · prototype

```
bool FEDLCookChecker::ReadFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120010)

<a id="sym-1120044"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 128 · prototype

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119962)

<a id="sym-1120045"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 129 · prototype

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const TArray<FEDLNodeData> * InNodes,FEDLNodeID InNodeID,EObjectEvent InObjectEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119964)

<a id="sym-1120046"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 130 · prototype

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const TArray<FEDLNodeData> * InNodes,FEDLNodeID InParentNodeID,FName InObjectName,EObjectEvent InObjectEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119965)

<a id="sym-1120047"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 131 · prototype

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(TObjectPtr<UObject> InObject,EObjectEvent InObjectEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119966)

<a id="sym-1120048"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 132 · prototype

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const FEDLNodeHash & Other)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119963)

<a id="sym-1120049"></a>

## FEDLCookChecker::FEDLNodeHash::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 133 · prototype

```
bool FEDLCookChecker::FEDLNodeHash::operator ==(const FEDLNodeHash & Other) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119967)

<a id="sym-1120050"></a>

## FEDLCookChecker::FEDLNodeHash::operator =

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 134 · prototype

```
FEDLNodeHash & FEDLCookChecker::FEDLNodeHash::operator =(const FEDLNodeHash & Other)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119968)

<a id="sym-1120051"></a>

## FEDLCookChecker::FEDLNodeHash::GetName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 137 · prototype

```
FName FEDLCookChecker::FEDLNodeHash::GetName() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119972)

<a id="sym-1120052"></a>

## FEDLCookChecker::FEDLNodeHash::TryGetParent

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 138 · prototype

```
bool FEDLCookChecker::FEDLNodeHash::TryGetParent(FEDLNodeHash & Parent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1120053"></a>

## FEDLCookChecker::FEDLNodeHash::GetObjectEvent

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 139 · prototype

```
EObjectEvent FEDLCookChecker::FEDLNodeHash::GetObjectEvent() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119974)

<a id="sym-1120054"></a>

## FEDLCookChecker::FEDLNodeHash::SetNodes

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 140 · prototype

```
void FEDLCookChecker::FEDLNodeHash::SetNodes(const TArray<FEDLNodeData> * InNodes)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119975)

<a id="sym-1120055"></a>

## FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 143 · prototype

```
uint32 FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal(const FEDLNodeHash & A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1120.md#sym-1119969)

<a id="sym-1120056"></a>

## FEDLCookChecker::FEDLNodeData::FEDLNodeData

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 216 · function

```
FEDLCookChecker::FEDLNodeData::FEDLNodeData()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1120057"></a>

## FEDLCookChecker::FEDLNodeData::FEDLNodeData

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 217 · prototype

```
FEDLCookChecker::FEDLNodeData::FEDLNodeData(FEDLNodeID InID,FEDLNodeID InParentID,FName InName,EObjectEvent InObjectEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119976)

<a id="sym-1120058"></a>

## FEDLCookChecker::FEDLNodeData::FEDLNodeData

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 218 · prototype

```
FEDLCookChecker::FEDLNodeData::FEDLNodeData(FEDLNodeID InID,FEDLNodeID InParentID,FName InName,FEDLNodeData && Other)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119977)

<a id="sym-1120059"></a>

## FEDLCookChecker::FEDLNodeData::GetNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 219 · prototype

```
FEDLNodeHash FEDLCookChecker::FEDLNodeData::GetNodeHash(const FEDLCookChecker & Owner) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119978)

<a id="sym-1120060"></a>

## FEDLCookChecker::FEDLNodeData::ToString

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 221 · prototype

```
FString FEDLCookChecker::FEDLNodeData::ToString(const FEDLCookChecker & Owner) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119979)

<a id="sym-1120061"></a>

## FEDLCookChecker::FEDLNodeData::AppendPathName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 222 · prototype

```
void FEDLCookChecker::FEDLNodeData::AppendPathName(const FEDLCookChecker & Owner,FStringBuilderBase & Result) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119980)

<a id="sym-1120062"></a>

## FEDLCookChecker::FEDLNodeData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 223 · prototype

```
FName FEDLCookChecker::FEDLNodeData::GetPackageName(const FEDLCookChecker & Owner) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119981)

<a id="sym-1120063"></a>

## FEDLCookChecker::FEDLNodeData::Merge

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 224 · prototype

```
void FEDLCookChecker::FEDLNodeData::Merge(FEDLNodeData && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1120064"></a>

## FEDLCookChecker::FindOrAddNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 227 · prototype

```
FEDLNodeID FEDLCookChecker::FindOrAddNode(const FEDLNodeHash & NodeLookup)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120001)

<a id="sym-1120065"></a>

## FEDLCookChecker::FindOrAddNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 228 · prototype

```
FEDLNodeID FEDLCookChecker::FindOrAddNode(FEDLNodeData && NodeData,const FEDLCookChecker & OldOwnerOfNode,FEDLNodeID ParentIDInThis,bool & bNew)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120002)

<a id="sym-1120066"></a>

## FEDLCookChecker::FindNode

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 229 · prototype

```
FEDLNodeID FEDLCookChecker::FindNode(const FEDLNodeHash & NodeHash)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120003)

<a id="sym-1120067"></a>

## FEDLCookChecker::AddImportExportNodeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 231 · prototype

```
void FEDLCookChecker::AddImportExportNodeList(TConstArrayView<UE::Cook::FImportExportNode> NodeList,AddNodeType && AddNode)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119988)

<a id="sym-1120068"></a>

## FEDLCookChecker::RecordImportFromPackage

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 232 · prototype

```
void FEDLCookChecker::RecordImportFromPackage(FEDLNodeID NodeId,FName ImportingPackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119987)

<a id="sym-1120069"></a>

## FEDLCookChecker::Merge

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 233 · prototype

```
void FEDLCookChecker::Merge(FEDLCookChecker && Other)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120004)

<a id="sym-1120070"></a>

## FEDLCookChecker::CheckForCyclesInner

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 234 · prototype

```
bool FEDLCookChecker::CheckForCyclesInner(TSet<FEDLNodeID> & Visited,TSet<FEDLNodeID> & Stack,const FEDLNodeID & Visit,FEDLNodeID & FailNode)
```

[Разбор связанной реализации](symbols-1120.md#sym-1120000)

<a id="sym-1120071"></a>

## FEDLCookChecker::AddDependency

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 235 · prototype

```
void FEDLCookChecker::AddDependency(FEDLNodeID SourceID,FEDLNodeID TargetID)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119997)

<a id="sym-1120072"></a>

## FEDLCookChecker::UniquifyNodePrereqsEdgeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 236 · prototype

```
void FEDLCookChecker::UniquifyNodePrereqsEdgeList(TArray<FEDLNodeID> & EdgeList)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119999)

<a id="sym-1120073"></a>

## FEDLCookCheckerThreadState::FEDLCookCheckerThreadState

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 272 · prototype

```
FEDLCookCheckerThreadState::FEDLCookCheckerThreadState()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119983)

<a id="sym-1120074"></a>

## FEDLCookCheckerThreadState::AddImport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 274 · function

```
void FEDLCookCheckerThreadState::AddImport(TObjectPtr<UObject> Import,UPackage * ImportingPackage)
```

Передаёт управление Checker.AddImport с аргументами Import, ImportingPackage. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает Checker.AddImport(Import, ImportingPackage)
```

<a id="sym-1120075"></a>

## FEDLCookCheckerThreadState::AddImports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 278 · function

```
void FEDLCookCheckerThreadState::AddImports(TConstArrayView<UE::Cook::FImportExportNode> Imports,FName ImportingPackageName)
```

Передаёт управление Checker.AddImports с аргументами Imports, ImportingPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Checker.AddImports(Imports, ImportingPackageName)
```

<a id="sym-1120076"></a>

## FEDLCookCheckerThreadState::AddExport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 282 · function

```
void FEDLCookCheckerThreadState::AddExport(UObject * Export)
```

Передаёт управление Checker.AddExport с аргументами Export. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Checker.AddExport(Export)
```

<a id="sym-1120077"></a>

## FEDLCookCheckerThreadState::AddExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 286 · function

```
void FEDLCookCheckerThreadState::AddExports(TConstArrayView<UE::Cook::FImportExportNode> Exports)
```

Передаёт управление Checker.AddExports с аргументами Exports. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает Checker.AddExports(Exports)
```

<a id="sym-1120078"></a>

## FEDLCookCheckerThreadState::Add

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 290 · function

```
void FEDLCookCheckerThreadState::Add(UE::Cook::FImportsCheckerData & ImportsCheckerData,FName PackageName)
```

Передаёт управление Checker.Add с аргументами ImportsCheckerData, PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Checker.Add(ImportsCheckerData, PackageName)
```

<a id="sym-1120079"></a>

## FEDLCookCheckerThreadState::AddArc

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 294 · function

```
void FEDLCookCheckerThreadState::AddArc(UObject * DepObject,bool bDepIsSerialize,UObject * Export,bool bExportIsSerialize)
```

Передаёт управление Checker.AddArc с аргументами DepObject, bDepIsSerialize, Export, bExportIsSerialize. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает Checker.AddArc(DepObject, bDepIsSerialize, Export, bExportIsSerialize)
```

<a id="sym-1120080"></a>

## FEDLCookCheckerThreadState::AddPackageWithUnknownExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 298 · function

```
void FEDLCookCheckerThreadState::AddPackageWithUnknownExports(FName LongPackageName)
```

Передаёт управление Checker.AddPackageWithUnknownExports с аргументами LongPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает Checker.AddPackageWithUnknownExports(LongPackageName)
```

<a id="sym-1120081"></a>

## UE::Cook::FImportsCheckerData::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.h, строка 318 · function

```
bool UE::Cook::FImportsCheckerData::IsEmpty() const
```

AST · строки 318–321

```
320 Возвращает Imports.IsEmpty() && Exports.IsEmpty()
```

<a id="sym-1120082"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogCook)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1120083"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogCookStats)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1120084"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogCookStatus)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1120085"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogCookList)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1120086"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 36 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FReplicatedLogData & LogData)
```

Границы Ctags · строки 36–59

```
40 Вызывает Writer.BeginArray()
41 Если (LogData.LogDataVariant.IsType<FReplicatedLogData::FUnstructuredLogData>())
43   Объявляет — const FReplicatedLogData::FUnstructuredLogData& UnstructuredLogData = LogData.LogDataVariant.Get<FReplicatedLogData::FUnstructuredLogData>();
44   Операция — Writer << UnstructuredLogData.Category
45   Объявляет — uint8 Verbosity = static_cast<uint8>(UnstructuredLogData.Verbosity);
46   Операция — Writer << Verbosity
47   Операция — Writer << UnstructuredLogData.Message
49 Иначе
49   Если (LogData.LogDataVariant.IsType<FCbObject>())
51     Операция — Writer << LogData.LogDataVariant.Get<FCbObject>()
53   Иначе
55     Вызывает checkNoEntry()
57 Вызывает Writer.EndArray()
58 Возвращает Writer
```

<a id="sym-1120087"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 61 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FReplicatedLogData & OutLogData)
```

AST · строки 61–105

```
63 Объявляет — bool bOk = true;
64 Объявляет — FCbArrayView ArrayView = Field.AsArrayView();
65 Выбор ветви — switch (ArrayView.Num())
67   Ветка 3
69     Вызывает OutLogData.LogDataVariant.Emplace<FReplicatedLogData::FUnstructuredLogData>()
70     Объявляет — FReplicatedLogData::FUnstructuredLogData& UnstructuredLogData = OutLogData.LogDataVariant.Get<FReplicatedLogData::FUnstructuredLogData>();
71     Объявляет — FCbFieldViewIterator It = ArrayView.CreateViewIterator();
72     Записывает в bOk значение LoadFromCompactBinary(*It++, UnstructuredLogData.Category) & bOk
73     Объявляет — uint8 Verbosity;
74     Если (LoadFromCompactBinary(*It++, Verbosity))
76       Записывает в UnstructuredLogData.Verbosity значение static_cast<ELogVerbosity::Type>(Verbosity)
78     Иначе
80       Записывает в bOk значение false
81       Записывает в UnstructuredLogData.Verbosity значение static_cast<ELogVerbosity::Type>(0)
83     Записывает в bOk значение LoadFromCompactBinary(*It++, UnstructuredLogData.Message) & bOk
84     Выходит из ближайшего цикла или switch — break;
86   Ветка 1
88     Вызывает OutLogData.LogDataVariant.Emplace<FCbObject>()
89     Объявляет — FCbObject& StructuredLogData = OutLogData.LogDataVariant.Get<FCbObject>();
90     Объявляет — FCbFieldViewIterator It = ArrayView.CreateViewIterator();
91     Если (It->IsObject())
93       Записывает в StructuredLogData значение FCbObject::Clone(It->AsObjectView())
95     Иначе
97       Записывает в bOk значение false
99     Выходит из ближайшего цикла или switch — break;
101   Ветка default
102     Записывает в bOk значение false
104 Возвращает bOk
```

<a id="sym-1120088"></a>

## UE::Cook::FLogHandler::FLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 110 · prototype

```
UE::Cook::FLogHandler::FLogHandler(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120108)

<a id="sym-1120089"></a>

## UE::Cook::FLogHandler::~FLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 111 · prototype

```
UE::Cook::FLogHandler::~FLogHandler()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120109)

<a id="sym-1120090"></a>

## UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 113 · prototype

```
void UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped(FName PackageName,TConstArrayView<FReplicatedLogData> LogMessages)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120111)

<a id="sym-1120091"></a>

## UE::Cook::FLogHandler::ReplayLogFromCookWorker

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 115 · prototype

```
void UE::Cook::FLogHandler::ReplayLogFromCookWorker(FReplicatedLogData && LogData,int32 CookWorkerProfileId)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120114)

<a id="sym-1120092"></a>

## UE::Cook::FLogHandler::ConditionalPruneReplay

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 116 · prototype

```
void UE::Cook::FLogHandler::ConditionalPruneReplay()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120117)

<a id="sym-1120093"></a>

## UE::Cook::FLogHandler::FlushIncrementalCookLogs

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 117 · prototype

```
void UE::Cook::FLogHandler::FlushIncrementalCookLogs()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120110)

<a id="sym-1120094"></a>

## UE::Cook::FLogHandler::Serialize

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 120 · prototype

```
void UE::Cook::FLogHandler::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120119)

Комментарий исходника

```
FOutputDevice
```

<a id="sym-1120095"></a>

## UE::Cook::FLogHandler::Serialize

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 121 · prototype

```
void UE::Cook::FLogHandler::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120120)

<a id="sym-1120096"></a>

## UE::Cook::FLogHandler::SerializeRecord

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 123 · prototype

```
void UE::Cook::FLogHandler::SerializeRecord(const FLogRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1120097"></a>

## UE::Cook::FLogHandler::Flush

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 124 · prototype

```
void UE::Cook::FLogHandler::Flush()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120122)

<a id="sym-1120098"></a>

## UE::Cook::FLogHandler::CanBeUsedOnAnyThread

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 125 · prototype

```
bool UE::Cook::FLogHandler::CanBeUsedOnAnyThread() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120123)

<a id="sym-1120099"></a>

## UE::Cook::FLogHandler::CanBeUsedOnMultipleThreads

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 126 · prototype

```
bool UE::Cook::FLogHandler::CanBeUsedOnMultipleThreads() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120124)

<a id="sym-1120100"></a>

## UE::Cook::FLogHandler::Marshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 135 · prototype

```
void UE::Cook::FLogHandler::Marshal(FReplicatedLogData & OutData,FStringView Message,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120125)

<a id="sym-1120101"></a>

## UE::Cook::FLogHandler::Marshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 137 · prototype

```
void UE::Cook::FLogHandler::Marshal(FReplicatedLogData & OutData,const FLogRecord & LogRecord)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120126)

<a id="sym-1120102"></a>

## UE::Cook::FLogHandler::UnMarshalAndLog

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 138 · prototype

```
void UE::Cook::FLogHandler::UnMarshalAndLog(const FReplicatedLogData & LogData,TFunctionRef<bool (FName,const FString &)> MessagePassesFilter,TFunctionRef<bool (const FString &,FString &)> TryTransformMessage)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120127)

<a id="sym-1120103"></a>

## UE::Cook::FLogHandler::UnMarshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 141 · prototype

```
bool UE::Cook::FLogHandler::UnMarshal(FCbFieldView Field,FLogRecord & OutLogRecord,TFunctionRef<bool (FName,const FString &)> MessagePassesFilter,TFunctionRef<bool (const FString &,FString &)> TryTransformMessage)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120128)

<a id="sym-1120104"></a>

## UE::Cook::FLogHandler::ReportActiveLog

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 146 · prototype

```
void UE::Cook::FLogHandler::ReportActiveLog(FReplicatedLogData && LogData,TStringView<CharType> FormatMessage,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120129)

<a id="sym-1120105"></a>

## UE::Cook::FLogHandler::RecordLogForIncrementalCook

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 147 · prototype

```
void UE::Cook::FLogHandler::RecordLogForIncrementalCook(FReplicatedLogData && LogData,ELogVerbosity::Type Verbosity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 550](symbols-1121.md#sym-1120129)

<a id="sym-1120106"></a>

## UE::Cook::FLogHandler::RecordLogForIncrementalCookGameThreadPortion

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 148 · prototype

```
void UE::Cook::FLogHandler::RecordLogForIncrementalCookGameThreadPortion(FName PackageName,FReplicatedLogData && LogData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120131)

<a id="sym-1120107"></a>

## UE::Cook::FLogHandler::PruneReplay

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 150 · prototype

```
void UE::Cook::FLogHandler::PruneReplay()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120118)

<a id="sym-1120108"></a>

## UE::Cook::FLogHandler::FLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 165 · function

```
UE::Cook::FLogHandler::FLogHandler(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 165–172

```
166 Инициализирует — : COTFS(InCOTFS)
168 Вызывает check(!bRegistered)
169 Вызывает check(GLog)
170 Вызывает GLog->AddOutputDevice(this)
171 Записывает в bRegistered значение true
```

<a id="sym-1120109"></a>

## UE::Cook::FLogHandler::~FLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 174 · function

```
UE::Cook::FLogHandler::~FLogHandler()
```

AST · строки 174–186

```
176 Вызывает PruneReplay()
178 Если (bRegistered)
180   Если (GLog)
182     Вызывает GLog->RemoveOutputDevice(this)
184   Записывает в bRegistered значение false
```

<a id="sym-1120110"></a>

## UE::Cook::FLogHandler::FlushIncrementalCookLogs

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 188 · function

```
void UE::Cook::FLogHandler::FlushIncrementalCookLogs()
```

AST · строки 188–200

```
190 Объявляет — TArray<FQueuedLog> LocalQueuedLogs;
192 Объявляет — FScopeLock ScopeLock(&QueuedLogsForIncrementalCookLock);
193 Записывает в LocalQueuedLogs значение MoveTemp(QueuedLogsForIncrementalCook)
196 Перебор — for (FQueuedLog& QueuedLog : LocalQueuedLogs)
198   Вызывает RecordLogForIncrementalCookGameThreadPortion(QueuedLog.ActivePackage, MoveTemp(QueuedLog.LogData))
```

<a id="sym-1120111"></a>

## UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 202 · function

```
void UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped(FName PackageName,TConstArrayView<FReplicatedLogData> LogMessages)
```

AST с фрагментами · строки 202–230

```
209 Вызывает check(!COTFS.CookWorkerClient)
211 Если (LogMessages.IsEmpty())
213   Завершает вызов без значения
216 Объявляет — auto MessagePassesFilter = [](FName Category, const FString& Message) { return true; };
220 Объявляет — auto TryTransformMessage = [](const FString& In, FString& Out) { Out = FString::Printf(TEXT("[IncrementalReplay]: %s"), *In); return true; };
225 Вызывает UE_LOGF(LogCook, Display, "IncrementalReplay of messages for %ls", *WriteToString<256>(PackageName))
226 Перебор — for (const FReplicatedLogData& LogMessage : LogMessages)
228   Вызывает UnMarshalAndLog(LogMessage, MessagePassesFilter, TryTransformMessage)
```

<a id="sym-1120112"></a>

## UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped::__anona75465350102

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 217 · function

```
UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped::__anona75465350102(FName Category, const FString& Message)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — []
218 Возвращает true
```

<a id="sym-1120113"></a>

## UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped::__anona75465350202

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 221 · function

```
UE::Cook::FLogHandler::ReplayLogsFromIncrementallySkipped::__anona75465350202(const FString& In, FString& Out)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — []
222 Записывает в Out значение FString::Printf(TEXT("[IncrementalReplay]: %s"), *In)
223 Возвращает true
```

<a id="sym-1120114"></a>

## UE::Cook::FLogHandler::ReplayLogFromCookWorker

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 232 · function

```
void UE::Cook::FLogHandler::ReplayLogFromCookWorker(FReplicatedLogData && LogData,int32 CookWorkerProfileId)
```

AST · строки 232–245

```
234 Объявляет — auto MessagePassesFilter = [](FName Category, const FString& Message) { // Do not spam heartbeat messages into the CookDirector log return Category != LogCookName || !Message.Contains(HeartbeatCategoryText); };
239 Объявляет — auto TryTransformMessage = [CookWorkerProfileId](const FString& In, FString& Out) { Out = FString::Printf(TEXT("[CookWorker %d]: %s"), CookWorkerProfileId, *In); return true; };
244 Вызывает UnMarshalAndLog(LogData, MessagePassesFilter, TryTransformMessage)
```

<a id="sym-1120115"></a>

## UE::Cook::FLogHandler::ReplayLogFromCookWorker::__anona75465350302

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 235 · function

```
UE::Cook::FLogHandler::ReplayLogFromCookWorker::__anona75465350302(FName Category, const FString& Message)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — []
237 Возвращает Category != LogCookName || !Message.Contains(HeartbeatCategoryText)
```

<a id="sym-1120116"></a>

## UE::Cook::FLogHandler::ReplayLogFromCookWorker::__anona75465350402

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 240 · function

```
UE::Cook::FLogHandler::ReplayLogFromCookWorker::__anona75465350402(const FString& In, FString& Out)
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — [CookWorkerProfileId]
241 Записывает в Out значение FString::Printf(TEXT("[CookWorker %d]: %s"), CookWorkerProfileId, *In)
242 Возвращает true
```

<a id="sym-1120117"></a>

## UE::Cook::FLogHandler::ConditionalPruneReplay

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 247 · function

```
void UE::Cook::FLogHandler::ConditionalPruneReplay()
```

AST · строки 247–257

```
250 Объявляет — const int32 TableSizeToFlushAt = 100;
251 Если ((StringTable.Num() > TableSizeToFlushAt) || (Utf8StringTable.Num() > TableSizeToFlushAt) || (TemplateTable.Num() > TableSizeToFlushAt))
255   Вызывает PruneReplay()
```

<a id="sym-1120118"></a>

## UE::Cook::FLogHandler::PruneReplay

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 259 · function

```
void UE::Cook::FLogHandler::PruneReplay()
```

AST · строки 259–274

```
263 Если (!StringTable.IsEmpty() || !Utf8StringTable.IsEmpty() || !TemplateTable.IsEmpty())
268   Вызывает GLog->FlushThreadedLogs()
271 Вызывает StringTable.Empty()
272 Вызывает Utf8StringTable.Empty()
273 Вызывает TemplateTable.Empty()
```

<a id="sym-1120119"></a>

## UE::Cook::FLogHandler::Serialize

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 276 · function

```
void UE::Cook::FLogHandler::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 276–283

```
279 Объявляет — FReplicatedLogData SerializedData;
280 Объявляет — FStringView FormatString(V);
281 Вызывает Marshal(SerializedData, V, Verbosity, Category)
282 Вызывает ReportActiveLog(MoveTemp(SerializedData), FormatString, Verbosity)
```

<a id="sym-1120120"></a>

## UE::Cook::FLogHandler::Serialize

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 285 · function

```
void UE::Cook::FLogHandler::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

Передаёт управление Serialize с аргументами V, Verbosity, Category. Сам вызов записан как отдельная инструкция.

AST · строки 285–289

```
288 Вызывает Serialize(V, Verbosity, Category)
```

<a id="sym-1120121"></a>

## UE::Cook::FLogHandler::SerializeRecord

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 291 · function

```
void UE::Cook::FLogHandler::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 291–305

```
293 Объявляет — FReplicatedLogData SerializedData;
294 Вызывает Marshal(SerializedData, Record)
295 Если (const UTF8CHAR* Utf8Format = Record.GetUtf8Format())
297   Вызывает ReportActiveLog<UTF8CHAR>(MoveTemp(SerializedData), Utf8Format, Record.GetVerbosity())
299 Иначе
301   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
302   Вызывает ReportActiveLog<TCHAR>(MoveTemp(SerializedData), Record.GetFormat(), Record.GetVerbosity())
303   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1120122"></a>

## UE::Cook::FLogHandler::Flush

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 307 · function

```
void UE::Cook::FLogHandler::Flush()
```

Передаёт управление PruneReplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает PruneReplay()
```

<a id="sym-1120123"></a>

## UE::Cook::FLogHandler::CanBeUsedOnAnyThread

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 312 · function

```
bool UE::Cook::FLogHandler::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 312–315

```
314 Возвращает true
```

<a id="sym-1120124"></a>

## UE::Cook::FLogHandler::CanBeUsedOnMultipleThreads

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 317 · function

```
bool UE::Cook::FLogHandler::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–320

```
319 Возвращает true
```

<a id="sym-1120125"></a>

## UE::Cook::FLogHandler::Marshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 322 · function

```
void UE::Cook::FLogHandler::Marshal(FReplicatedLogData & OutData,FStringView Message,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 322–331

```
325 Вызывает OutData.LogDataVariant.Emplace<FReplicatedLogData::FUnstructuredLogData>()
326 Объявляет — FReplicatedLogData::FUnstructuredLogData& OutVal = OutData.LogDataVariant.Get<FReplicatedLogData::FUnstructuredLogData>();
328 Записывает в OutVal.Message значение Message
329 Записывает в OutVal.Category значение Category
330 Записывает в OutVal.Verbosity значение Verbosity
```

<a id="sym-1120126"></a>

## UE::Cook::FLogHandler::Marshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 333 · function

```
void UE::Cook::FLogHandler::Marshal(FReplicatedLogData & OutData,const FLogRecord & LogRecord)
```

AST · строки 333–361

```
335 Объявляет — FCbWriter Writer;
336 Вызывает Writer.BeginObject()
337 Операция — Writer << "S"
338 Вызывает Writer.BeginArray()
339 Операция — Writer << LogRecord.GetCategory()
340 Операция — Writer << static_cast<uint8>(LogRecord.GetVerbosity())
341 Операция — Writer << LogRecord.GetTime().GetUtcTime()
342 Если (const UTF8CHAR* Utf8Format = LogRecord.GetUtf8Format())
344   Операция — Writer << Utf8Format
346 Иначе
348   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
349   Операция — Writer << LogRecord.GetFormat()
350   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
352 Операция — Writer << LogRecord.GetFields()
353 Операция — Writer << LogRecord.GetFile()
354 Операция — Writer << LogRecord.GetLine()
355 Операция — Writer << LogRecord.GetTextNamespace()
356 Операция — Writer << LogRecord.GetTextKey()
357 Вызывает Writer.EndArray()
358 Вызывает Writer.EndObject()
359 Объявляет — FCbObject Object = Writer.Save().AsObject();
360 Вызывает OutData.LogDataVariant.Emplace<FCbObject>(MoveTemp(Object))
```

<a id="sym-1120127"></a>

## UE::Cook::FLogHandler::UnMarshalAndLog

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 363 · function

```
void UE::Cook::FLogHandler::UnMarshalAndLog(const FReplicatedLogData & LogData,TFunctionRef<bool (FName,const FString &)> MessagePassesFilter,TFunctionRef<bool (const FString &,FString &)> TryTransformMessage)
```

AST · строки 363–415

```
367 Если (const FReplicatedLogData::FUnstructuredLogData* UnStructuredLogData = LogData.LogDataVariant.TryGet<FReplicatedLogData::FUnstructuredLogData>())
370   Если (!MessagePassesFilter(UnStructuredLogData->Category, UnStructuredLogData->Message))
372     Завершает вызов без значения
374   Объявляет — const FString* SerializedString = &UnStructuredLogData->Message;
375   Объявляет — FString TransformedString;
376   Если (TryTransformMessage(*SerializedString, TransformedString))
378     Записывает в SerializedString значение &TransformedString
381   Вызывает FMsg::Logf(__FILE__, __LINE__, UE_FNAME_TO_LOG_CATEGORY_NAME(UnStructuredLogData->Category), UnStructuredLogData->Verbosity, TEXT("%s"), **SerializedString)
384 Иначе
384   Если (const FCbObject* StructuredLogObject = LogData.LogDataVariant.TryGet<FCbObject>())
386     Объявляет — FLogRecord LogRecord;
387     Если (UnMarshal((*StructuredLogObject)["S"], LogRecord, MessagePassesFilter, TryTransformMessage))
389       Объявляет — FOutputDevice* LogOverride = nullptr;
390       Выбор ветви — switch (LogRecord.GetVerbosity())
392         Ветка ELogVerbosity::Error
393         Ветка ELogVerbosity::Warning
394         Ветка ELogVerbosity::Display
395         Ветка ELogVerbosity::SetColor
396           Записывает в LogOverride значение GWarn
397           Выходит из ближайшего цикла или switch — break;
398         Ветка default
399           Выходит из ближайшего цикла или switch — break;
401       Если (LogOverride)
403         Вызывает LogOverride->SerializeRecord(LogRecord)
405       Иначе
407         Вызывает GLog->SerializeRecord(LogRecord)
411   Иначе
413     Вызывает checkNoEntry()
```

<a id="sym-1120128"></a>

## UE::Cook::FLogHandler::UnMarshal

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 417 · function

```
bool UE::Cook::FLogHandler::UnMarshal(FCbFieldView Field,FLogRecord & OutLogRecord,TFunctionRef<bool (FName,const FString &)> MessagePassesFilter,TFunctionRef<bool (const FString &,FString &)> TryTransformMessage)
```

AST · строки 417–532

```
421 Объявляет — bool bOk = true;
422 Объявляет — FCbFieldViewIterator It = Field.CreateViewIterator();
423 Объявляет — FName Category;
424 Если (LoadFromCompactBinary(*It++, Category))
426   Вызывает OutLogRecord.SetCategory(Category)
428 Иначе
430   Записывает в bOk значение false
432 Если (uint8 Verbosity; LoadFromCompactBinary(*It++, Verbosity) && Verbosity < ELogVerbosity::NumVerbosity)
434   Вызывает OutLogRecord.SetVerbosity(static_cast<ELogVerbosity::Type>(Verbosity))
436 Иначе
438   Записывает в bOk значение false
440 Если (FDateTime Time; LoadFromCompactBinary(*It++, Time))
442   Вызывает OutLogRecord.SetTime(FLogTime::FromUtcTime(Time))
444 Иначе
446   Записывает в bOk значение false
448 Если (FString SerializedString; LoadFromCompactBinary(*It++, SerializedString) && MessagePassesFilter(Category, SerializedString))
451   Объявляет — FString TransformedString;
452   Если (TryTransformMessage(SerializedString, TransformedString))
454     Записывает в SerializedString значение MoveTemp(TransformedString)
456   Объявляет — FUtf8String& FormatString = Utf8StringTable.Emplace_GetRef(SerializedString);
457   Вызывает OutLogRecord.SetUtf8Format(*FormatString)
459 Иначе
461   Записывает в bOk значение false
464 Объявляет — FCbObject Object(FCbObject::Clone(It->AsObjectView()));
465 Вызывает OutLogRecord.SetFields(MoveTemp(Object))
466 Записывает в bOk значение !It->HasError() && bOk
467 Операция — It++
469 Если (TUtf8StringBuilder<64> FileStringBuilder; LoadFromCompactBinary(*It++, FileStringBuilder))
471   Объявляет — FUtf8String& FileString = Utf8StringTable.AddDefaulted_GetRef();
472   Записывает в FileString значение FileStringBuilder.ToString()
473   Вызывает OutLogRecord.SetFile((const ANSICHAR*)*FileString)
475 Иначе
477   Записывает в bOk значение false
479 Если (int32 Line; LoadFromCompactBinary(*It++, Line))
481   Вызывает OutLogRecord.SetLine(Line)
483 Иначе
485   Записывает в bOk значение false
487 Если (FString TextNamespaceString; LoadFromCompactBinary(*It++, TextNamespaceString))
489   Если (!TextNamespaceString.IsEmpty())
491     Вызывает OutLogRecord.SetTextNamespace(*StringTable.Emplace_GetRef(MoveTemp(TextNamespaceString)))
493   Иначе
495     Вызывает OutLogRecord.SetTextNamespace(nullptr)
498 Иначе
500   Записывает в bOk значение false
502 Объявляет — bool bHasTextKey = false;
503 Если (FString TextKeyString; LoadFromCompactBinary(*It++, TextKeyString))
505   Если (!TextKeyString.IsEmpty())
507     Записывает в bHasTextKey значение true
508     Вызывает OutLogRecord.SetTextKey(*StringTable.Emplace_GetRef(MoveTemp(TextKeyString)))
510   Иначе
512     Вызывает OutLogRecord.SetTextKey(nullptr)
515 Иначе
517   Записывает в bOk значение false
520 Если (bHasTextKey)
522   Объявляет — FLogTemplate* LogTemplate = TemplateTable.Emplace_GetRef(OutLogRecord.GetTextNamespace(), OutLogRecord.GetTextKey(), OutLogRecord.GetUtf8Format()).Get();
523   Вызывает OutLogRecord.SetTemplate(LogTemplate)
525 Иначе
527   Объявляет — FLogTemplate* LogTemplate = TemplateTable.Emplace_GetRef(OutLogRecord.GetUtf8Format()).Get();
528   Вызывает OutLogRecord.SetTemplate(LogTemplate)
531 Возвращает bOk
```

<a id="sym-1120129"></a>

## UE::Cook::FLogHandler::ReportActiveLog

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 535 · function

```
void UE::Cook::FLogHandler::ReportActiveLog(FReplicatedLogData && LogData,TStringView<CharType> FormatMessage,ELogVerbosity::Type Verbosity)
```

AST · строки 535–551

```
538 Если (COTFS.CookWorkerClient)
540   Вызывает COTFS.CookWorkerClient->ReportLogMessage(LogData)
542 Иначе
542   Если (COTFS.CookDirector)
544     Если (FormatMessage.StartsWith(LITERAL(CharType, "[CookWorker")))
547       Завершает вызов без значения
550 Вызывает RecordLogForIncrementalCook(MoveTemp(LogData), Verbosity)
```

<a id="sym-1120130"></a>

## UE::Cook::FLogHandler::RecordLogForIncrementalCook

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 553 · function

```
void UE::Cook::FLogHandler::RecordLogForIncrementalCook(UE::Cook::FReplicatedLogData && LogData,ELogVerbosity::Type LogVerbosity)
```

AST · строки 553–586

```
556 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
558   Если (LogVerbosity > ELogVerbosity::Warning)
561     Завершает вызов без значения
563   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
565   Если (!AccumulatedScopeData)
567     Завершает вызов без значения
569   Объявляет — FName ActivePackage = AccumulatedScopeData->PackageName;
570   Если (ActivePackage.IsNone())
572     Завершает вызов без значения
575   Если (!IsInGameThread())
578     Объявляет — FScopeLock ScopeLock(&QueuedLogsForIncrementalCookLock);
579     Вызывает QueuedLogsForIncrementalCook.Emplace(ActivePackage, MoveTemp(LogData))
581   Иначе
583     Вызывает RecordLogForIncrementalCookGameThreadPortion(ActivePackage, MoveTemp(LogData))
```

<a id="sym-1120131"></a>

## UE::Cook::FLogHandler::RecordLogForIncrementalCookGameThreadPortion

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 588 · function

```
void UE::Cook::FLogHandler::RecordLogForIncrementalCookGameThreadPortion(FName ActivePackage,FReplicatedLogData && LogData)
```

AST · строки 588–611

```
590 Если (!COTFS.IsInSession())
595   Завершает вызов без значения
597 Объявляет — FPackageData* PackageData = COTFS.PackageDatas->TryAddPackageDataByPackageName(ActivePackage);
598 Если (!PackageData)
600   Завершает вызов без значения
605 Если (PackageData->HasAllCommittedPlatforms(COTFS.PlatformManager->GetSessionPlatforms()))
607   Завершает вызов без значения
610 Вызывает PackageData->AddLogMessage(MoveTemp(LogData))
```

<a id="sym-1120132"></a>

## UE::Cook::CreateLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLog.cpp, строка 613 · function

```
ILogHandler * UE::Cook::CreateLogHandler(UCookOnTheFlyServer & COTFS)
```

AST · строки 613–616

```
615 Возвращает new FLogHandler(COTFS)
```

<a id="sym-1120133"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookList,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1120134"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 34 · prototype

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FReplicatedLogData & LogData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120086)

<a id="sym-1120135"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 35 · prototype

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FReplicatedLogData & OutLogData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120087)

<a id="sym-1120136"></a>

## UE::Cook::ILogHandler::~ILogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 44 · prototype

```
UE::Cook::ILogHandler::~ILogHandler()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1120137"></a>

## UE::Cook::ILogHandler::ReplayLogsFromIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 46 · prototype

```
void UE::Cook::ILogHandler::ReplayLogsFromIncrementallySkipped(FName PackageName,TConstArrayView<FReplicatedLogData> LogMessages)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120138"></a>

## UE::Cook::ILogHandler::ReplayLogFromCookWorker

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 48 · prototype

```
void UE::Cook::ILogHandler::ReplayLogFromCookWorker(FReplicatedLogData && LogData,int32 CookWorkerProfileId)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120139"></a>

## UE::Cook::ILogHandler::ConditionalPruneReplay

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 49 · prototype

```
void UE::Cook::ILogHandler::ConditionalPruneReplay()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120140"></a>

## UE::Cook::ILogHandler::FlushIncrementalCookLogs

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 50 · prototype

```
void UE::Cook::ILogHandler::FlushIncrementalCookLogs()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120141"></a>

## UE::Cook::CreateLogHandler

Source/Editor/UnrealEd/Private/Cooker/CookLogPrivate.h, строка 53 · prototype

```
ILogHandler * UE::Cook::CreateLogHandler(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120132)

<a id="sym-1120142"></a>

## UE::Cook::ICookOnTheFlyServer::~ICookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 50 · prototype

```
UE::Cook::ICookOnTheFlyServer::~ICookOnTheFlyServer()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1120143"></a>

## UE::Cook::ICookOnTheFlyServer::GetSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 53 · prototype

```
FString UE::Cook::ICookOnTheFlyServer::GetSandboxDirectory() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120144"></a>

## UE::Cook::ICookOnTheFlyServer::AddPlatform

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 56 · prototype

```
const ITargetPlatform * UE::Cook::ICookOnTheFlyServer::AddPlatform(FName PlatformName,bool & bOutAlreadyInitialized)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120145"></a>

## UE::Cook::ICookOnTheFlyServer::RemovePlatform

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 59 · prototype

```
void UE::Cook::ICookOnTheFlyServer::RemovePlatform(FName PlatformName)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120146"></a>

## UE::Cook::ICookOnTheFlyServer::IsSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 62 · prototype

```
bool UE::Cook::ICookOnTheFlyServer::IsSchedulerThread() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120147"></a>

## UE::Cook::ICookOnTheFlyServer::GetUnsolicitedFiles

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 72 · prototype

```
void UE::Cook::ICookOnTheFlyServer::GetUnsolicitedFiles(const FName & PlatformName,const FString & Filename,const bool bIsCookable,TArray<FString> & OutUnsolicitedFiles)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120148"></a>

## UE::Cook::ICookOnTheFlyServer::EnqueueCookRequest

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 83 · prototype

```
bool UE::Cook::ICookOnTheFlyServer::EnqueueCookRequest(FCookPackageRequest CookPackageRequest)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120149"></a>

## UE::Cook::ICookOnTheFlyServer::MarkPackageDirty

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 85 · prototype

```
void UE::Cook::ICookOnTheFlyServer::MarkPackageDirty(const FName & PackageName)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120150"></a>

## UE::Cook::ICookOnTheFlyServer::GetPackageWriter

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 90 · prototype

```
ICookedPackageWriter & UE::Cook::ICookOnTheFlyServer::GetPackageWriter(const ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120151"></a>

## UE::Cook::ICookOnTheFlyRequestManager::~ICookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 101 · prototype

```
UE::Cook::ICookOnTheFlyRequestManager::~ICookOnTheFlyRequestManager()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1120152"></a>

## UE::Cook::ICookOnTheFlyRequestManager::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 104 · prototype

```
bool UE::Cook::ICookOnTheFlyRequestManager::Initialize()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120153"></a>

## UE::Cook::ICookOnTheFlyRequestManager::Tick

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 106 · prototype

```
void UE::Cook::ICookOnTheFlyRequestManager::Tick()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120154"></a>

## UE::Cook::ICookOnTheFlyRequestManager::Shutdown

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 109 · prototype

```
void UE::Cook::ICookOnTheFlyRequestManager::Shutdown()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120155"></a>

## UE::Cook::ICookOnTheFlyRequestManager::OnSessionStarted

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 112 · function

```
void UE::Cook::ICookOnTheFlyRequestManager::OnSessionStarted(FName PlatformName,bool bFirstSessionInThisProcess)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1120156"></a>

## UE::Cook::ICookOnTheFlyRequestManager::OnPackageGenerated

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 115 · prototype

```
void UE::Cook::ICookOnTheFlyRequestManager::OnPackageGenerated(const FName & PackageName)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120157"></a>

## UE::Cook::ICookOnTheFlyRequestManager::ShouldUseLegacyScheduling

Source/Editor/UnrealEd/Private/Cooker/CookOnTheFlyServerInterface.h, строка 118 · prototype

```
bool UE::Cook::ICookOnTheFlyRequestManager::ShouldUseLegacyScheduling()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1120158"></a>

## UE::Cook::FBuildDependencySet::HasKeyMatch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 51 · function

```
bool UE::Cook::FBuildDependencySet::HasKeyMatch(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper)
```

AST · строки 51–73

```
54 Если (!bValid)
56   Возвращает false
58 Если (StoredKey.IsZero())
60   Возвращает false
62 Если (CurrentKey.IsZero())
64   Объявляет — ECurrentKeyResult Result = TryCalculateCurrentKey(PackageName, TargetPlatform, GenerationHelper, false /* bUpdateValues */);
66   Если (Result != ECurrentKeyResult::Success)
68     Вызывает CurrentKey.Reset()
69     Возвращает false
72 Возвращает CurrentKey == StoredKey
```

<a id="sym-1120159"></a>

## UE::Cook::FBuildDependencySet::TryCalculateCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 75 · function

```
FBuildDependencySet::ECurrentKeyResult UE::Cook::FBuildDependencySet::TryCalculateCurrentKey(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,bool bUpdateValues,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

AST · строки 75–260

```
79 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
80 Если (PackageName.IsNone())
82   Если (OutMessages)
82     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("PackageName is not set."))
83   Возвращает ECurrentKeyResult::Error
85 Если (!AssetRegistry)
87   Если (OutMessages)
87     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("AssetRegistry is unavailable."))
88   Возвращает ECurrentKeyResult::Error
90 Объявляет — FEditorDomain* EditorDomain = FEditorDomain::Get();
91 Если (!EditorDomain)
93   Если (OutMessages)
93     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("EditorDomain is unavailable."))
94   Возвращает ECurrentKeyResult::Error
97 Объявляет — FBlake3 KeyBuilder;
99 Объявляет — FBlake3Hash GlobalDependencies = GetGlobalDependenciesHash(TargetPlatform);
100 Вызывает KeyBuilder.Update(&GlobalDependencies, sizeof(GlobalDependencies))
102 Объявляет — ECurrentKeyResult Result = ECurrentKeyResult::Success;
103 Объявляет — FCookDependencyContext Context(&KeyBuilder, [&Result, OutMessages](ELogVerbosity::Type Verbosity, FString&& Message, bool bInvalidated) { if (OutMessages) { OutMessages->Emplace(Verbosity, MoveTemp(Message)); } if (bInvalidated) { ECurrentKeyResult NewResult = Verbosity <= ELogVerbosity::Error ? ECurrentKeyResult::Error : ECurrentKeyResult::Invalidated; Result = FMath::Max(Result, NewResult); } }, PackageName);
124 Объявляет — int32 NumDependencies = Dependencies.Num();
125 Цикл — for (int32 BatchStart = 0; BatchStart < NumDependencies; )
127   Объявляет — ECookDependency BatchCategory = Dependencies[BatchStart].GetType();
128   Объявляет — int32 BatchEnd = BatchStart + 1;
129   Цикл с условием — while (BatchEnd < NumDependencies && Dependencies[BatchEnd].GetType() == BatchCategory)
131     Операция — ++BatchEnd
133   Объявляет — TArrayView<FCookDependency> Batch(Dependencies.GetData() + BatchStart, BatchEnd - BatchStart);
134   Обновляет BatchStart операцией += с Batch.Num()
138   Выбор ветви — switch (BatchCategory)
140     Ветка ECookDependency::Package
142       Перебор — for (FCookDependency& PackageDependency : Batch)
144         Объявляет — FName DependencyPackageName = PackageDependency.GetPackageName();
145         Объявляет — UE::EditorDomain::FPackageDigest PackageDigest = EditorDomain->GetPackageDigest(DependencyPackageName);
146         Если (!PackageDigest.IsSuccessful() && GenerationHelper)
148           Записывает в PackageDigest значение GenerationHelper->GetPackageDigest(DependencyPackageName, TargetPlatform)
150         Если (PackageDigest.IsSuccessful())
152           Объявляет — FBlake3Hash ConvertedHash = FCookDependency::ConvertToHash(PackageDigest.Hash);
153           Если (bUpdateValues)
155             Вызывает PackageDependency.SetValue(ConvertedHash)
157           Вызывает KeyBuilder.Update(&ConvertedHash.GetBytes(), sizeof(ConvertedHash.GetBytes()))
159           Переходит к следующей итерации — continue;
161         Иначе
161           Если (PackageDigest.Status == UE::EditorDomain::FPackageDigest::EStatus::DoesNotExistInAssetRegistry)
163             Объявляет — FBlake3Hash Hash = FBlake3Hash::Zero;
164             Если (bUpdateValues)
166               Вызывает PackageDependency.SetValue(Hash)
169             Вызывает KeyBuilder.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
170             Переходит к следующей итерации — continue;
173         Вызывает Context.LogError(FString::Printf( TEXT("PackageDependency failed: Could not create PackageDigest for %s: %s"), *DependencyPackageName.ToString(), *PackageDigest.GetStatusString()))
177       Выходит из ближайшего цикла или switch — break;
180     Ветка ECookDependency::Config
182       Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
183         Объявляет — using namespace UE::ConfigAccessTracking;
184         Объявляет — FCookConfigAccessTracker& ConfigTracker = FCookConfigAccessTracker::Get();
186       Перебор — for (FCookDependency& ConfigDependency : Batch)
188         Объявляет — FString Value;
189         Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
190           Записывает в Value значение ConfigTracker.GetValue(ConfigDependency.GetConfigAccessData())
192         Объявляет — uint8 Marker = 0;
193         Вызывает KeyBuilder.Update(&Marker, sizeof(Marker))
194         Если (!Value.IsEmpty())
196           Объявляет — FBlake3Hash ConvertedHash = FCookDependency::ConvertToHash(FUtf8String(Value));
197           Если (bUpdateValues)
199             Вызывает ConfigDependency.SetValue(ConvertedHash)
201           Вызывает KeyBuilder.Update(&ConvertedHash.GetBytes(), sizeof(ConvertedHash.GetBytes()))
204       Выходит из ближайшего цикла или switch — break;
207     Ветка ECookDependency::NativeClass
209       Вызывает UE::EditorDomain::TryAppendClassDigests(Batch, KeyBuilder, Context, bUpdateValues)
210       Выходит из ближайшего цикла или switch — break;
213     Ветка ECookDependency::RedirectionTarget
215       Объявляет — TArray<FName, TInlineAllocator<10>> PackageNames;
216       Вызывает PackageNames.Reserve(Batch.Num())
217       Перебор — for (const FCookDependency& RedirectionDependency : Batch)
219         Вызывает PackageNames.Add(RedirectionDependency.GetPackageName())
222       Объявляет — TArray<FBlake3Hash> Hashes;
223       Вызывает Hashes.SetNum(PackageNames.Num())
224       Вызывает FCoreRedirects::GetHashOfRedirectsAffectingPackages(PackageNames, Hashes)
226       Цикл — for (int Index = 0; Index < Hashes.Num(); ++Index)
228         Объявляет — const FBlake3Hash& Hash = Hashes[Index];
229         Объявляет — FCookDependency& RedirectionDependency = Batch[Index];
231         Если (bUpdateValues)
233           Вызывает RedirectionDependency.SetValue(Hash)
235         Вызывает KeyBuilder.Update(&Hash, sizeof(Hash))
238       Выходит из ближайшего цикла или switch — break;
241     Ветка default
242       Перебор — for (FCookDependency& BatchDependency : Batch)
244         Объявляет — FBlake3Hash Hash;
245         Вызывает BatchDependency.UpdateHash(Context, &Hash)
246         Если (bUpdateValues)
248           Вызывает BatchDependency.SetValue(Hash)
251       Выходит из ближайшего цикла или switch — break;
255 Если (Result != ECurrentKeyResult::Error)
257   Записывает в CurrentKey значение KeyBuilder.Finalize()
259 Возвращает Result
```

<a id="sym-1120160"></a>

## UE::Cook::FBuildDependencySet::TryCalculateCurrentKey::__anonc76173200102

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 105 · function

```
UE::Cook::FBuildDependencySet::TryCalculateCurrentKey::__anonc76173200102(ELogVerbosity::Type Verbosity, FString&& Message, bool bInvalidated)
```

Лямбда AST · строки 105–117

```
104 Захват лямбды — [&Result, OutMessages]
106 Если (OutMessages)
108   Вызывает OutMessages->Emplace(Verbosity, MoveTemp(Message))
111 Если (bInvalidated)
113   Объявляет — ECurrentKeyResult NewResult = Verbosity <= ELogVerbosity::Error ? ECurrentKeyResult::Error : ECurrentKeyResult::Invalidated;
115   Записывает в Result значение FMath::Max(Result, NewResult)
```

<a id="sym-1120161"></a>

## UE::Cook::FBuildDependencySet::TryGetModifiedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 262 · function

```
bool UE::Cook::FBuildDependencySet::TryGetModifiedDependencies(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,TArray<FString> & OutModifiedDependencies) const
```

AST · строки 262–400

```
265 Если (!bValid)
267   Возвращает false
269 Если (StoredKey.IsZero())
271   Возвращает false
273 Если (PackageName.IsNone())
275   Возвращает false
277 Объявляет — FEditorDomain* EditorDomain = FEditorDomain::Get();
278 Если (!EditorDomain)
280   Возвращает false
283 Перебор — for (const FCookDependency& Dependency : Dependencies)
287   Выбор ветви — switch (Dependency.GetType())
289     Ветка ECookDependency::Package
291       Объявляет — FName DependencyPackageName = Dependency.GetPackageName();
292       Объявляет — UE::EditorDomain::FPackageDigest PackageDigest = EditorDomain->GetPackageDigest(DependencyPackageName);
293       Если (!PackageDigest.IsSuccessful() && GenerationHelper)
295         Записывает в PackageDigest значение GenerationHelper->GetPackageDigest(DependencyPackageName, TargetPlatform)
297       Если (!PackageDigest.IsSuccessful())
299         Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: Could not get current PackageDigest"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier()))
302       Иначе
304         Объявляет — FBlake3Hash CurrentValue = FCookDependency::ConvertToHash(PackageDigest.Hash);
305         Если (CurrentValue != Dependency.GetHashValue())
307           Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: %s -> %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *LexToString(Dependency.GetHashValue()), *LexToString(CurrentValue)))
312       Выходит из ближайшего цикла или switch — break;
315     Ветка ECookDependency::Config
317       Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
318         Объявляет — using namespace UE::ConfigAccessTracking;
319         Объявляет — FCookConfigAccessTracker& ConfigTracker = FCookConfigAccessTracker::Get();
321       Объявляет — FString Value;
322       Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
323         Записывает в Value значение ConfigTracker.GetValue(Dependency.GetConfigAccessData())
325       Объявляет — FBlake3Hash CurrentValue = FCookDependency::ConvertToHash(FUtf8String(Value));
326       Если (CurrentValue != Dependency.GetHashValue())
328         Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: %s -> %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *LexToString(Dependency.GetHashValue()), *LexToString(CurrentValue)))
332       Выходит из ближайшего цикла или switch — break;
335     Ветка ECookDependency::NativeClass
337       Объявляет — FStringView ClassPath = Dependency.GetClassPath();
338       Объявляет — TOptional<FBlake3Hash> CurrentValue = UE::EditorDomain::TryGetClassDigest(FTopLevelAssetPath(ClassPath));
339       Если (!CurrentValue)
341         Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: Could not get current ClassDigest"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier()))
344       Иначе
344         Если (*CurrentValue != Dependency.GetHashValue())
346           Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: %s -> %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *LexToString(Dependency.GetHashValue()), *LexToString(*CurrentValue)))
350       Выходит из ближайшего цикла или switch — break;
353     Ветка ECookDependency::RedirectionTarget
355       Объявляет — FName DependencyPackageName = Dependency.GetPackageName();
357       Объявляет — TArray<FName, TInlineAllocator<1>> PackageNames;
358       Вызывает PackageNames.Add(DependencyPackageName)
359       Объявляет — TArray<FBlake3Hash> Hashes;
360       Вызывает Hashes.SetNum(PackageNames.Num())
361       Вызывает FCoreRedirects::GetHashOfRedirectsAffectingPackages(PackageNames, Hashes)
363       Объявляет — FBlake3Hash& CurrentValue = Hashes[0];
364       Если (CurrentValue != Dependency.GetHashValue())
366         Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: %s -> %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *LexToString(Dependency.GetHashValue()), *LexToString(CurrentValue)))
370       Выходит из ближайшего цикла или switch — break;
373     Ветка default
375       Объявляет — FBlake3 KeyBuilder;
376       Объявляет — FCookDependencyContext Context(&KeyBuilder, [&OutModifiedDependencies, &Dependency](ELogVerbosity::Type Verbosity, FString&& Message, bool bInvalidated) { if (bInvalidated) { OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: ReportInvalidated was called : %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *Message)); } }, PackageName);
387       Объявляет — FBlake3Hash CurrentValue;
388       Вызывает Dependency.UpdateHash(Context, &CurrentValue)
389       Если (CurrentValue != Dependency.GetHashValue())
391         Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: %s -> %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *LexToString(Dependency.GetHashValue()), *LexToString(CurrentValue)))
395       Выходит из ближайшего цикла или switch — break;
399 Возвращает true
```

<a id="sym-1120162"></a>

## UE::Cook::FBuildDependencySet::TryGetModifiedDependencies::__anonc76173200202

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 378 · function

```
UE::Cook::FBuildDependencySet::TryGetModifiedDependencies::__anonc76173200202(ELogVerbosity::Type Verbosity, FString&& Message, bool bInvalidated)
```

Лямбда AST · строки 378–384

```
377 Захват лямбды — [&OutModifiedDependencies, &Dependency]
379 Если (bInvalidated)
381   Вызывает OutModifiedDependencies.Add(FString::Printf(TEXT("%s: %s: ReportInvalidated was called : %s"), LexToString(Dependency.GetType()), *Dependency.GetDebugIdentifier(), *Message))
```

<a id="sym-1120163"></a>

## UE::Cook::FBuildDependencySet::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 402 · function

```
void UE::Cook::FBuildDependencySet::Empty()
```

AST · строки 402–408

```
404 Вызывает Dependencies.Empty()
405 Записывает в StoredKey значение FIoHash::Zero
406 Записывает в CurrentKey значение FIoHash::Zero
407 Записывает в bValid значение false
```

<a id="sym-1120164"></a>

## UE::Cook::FBuildDependencySet::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 410 · function

```
bool UE::Cook::FBuildDependencySet::TryLoad(FCbFieldView InFieldView)
```

AST · строки 410–445

```
412 Вызывает Empty()
414 Цикл — for (FCbFieldViewIterator FieldView(InFieldView.CreateViewIterator()); FieldView; )
416   Объявляет — const FCbFieldViewIterator Last = FieldView;
417   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("Name")))
419     Если (!LoadFromCompactBinary(FieldView++, Name))
421       Возвращает false
424   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("StoredKey")))
426     Если (!LoadFromCompactBinary(FieldView++, StoredKey))
428       Возвращает false
431   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("Dependencies")))
433     Если (!LoadFromCompactBinary(FieldView++, Dependencies))
435       Возвращает false
438   Если (FieldView == Last)
440     Операция — ++FieldView
443 Записывает в bValid значение true
444 Возвращает true
```

<a id="sym-1120165"></a>

## UE::Cook::FBuildDependencySet::Save

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 447 · function

```
void UE::Cook::FBuildDependencySet::Save(FCbWriter & Writer) const
```

AST · строки 447–457

```
449 Вызывает Writer.BeginObject()
450 Операция — Writer << "Name" << Name
451 Операция — Writer << "StoredKey" << StoredKey
452 Если (!Dependencies.IsEmpty())
454   Операция — Writer << "Dependencies" << Dependencies
456 Вызывает Writer.EndObject()
```

<a id="sym-1120166"></a>

## UE::Cook::FBuildDependencySet::CollectLoadedPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 459 · function

```
FBuildResultDependenciesMap UE::Cook::FBuildDependencySet::CollectLoadedPackage(const UPackage * Package,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

AST · строки 459–479

```
462 Объявляет — FBuildResultDependenciesMap ResultDependencies;
463 Объявляет — TArray<FName> UnusedRuntimeDependencies;
464 Если (!TryCollectInternal(ResultDependencies, UnusedRuntimeDependencies, OutMessages, BuildResult::NAME_Load, Package, nullptr /* TargetPlatform */, TConstArrayView<FName>() /* UntrackedSoftPackageReferences */, nullptr /* GenerationHelper */, false /* bGenerated */))
469   Возвращает FBuildResultDependenciesMap()
473 Перебор — for (TPair<FName, TArray<FCookDependency>>& ResultPair : ResultDependencies)
475   Вызывает Algo::Sort(ResultPair.Value)
476   Вызывает ResultPair.Value.SetNum(Algo::Unique(ResultPair.Value), EAllowShrinking::Yes)
478 Возвращает ResultDependencies
```

<a id="sym-1120167"></a>

## UE::Cook::GetPackageMountPoint

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 488 · function

```
EPackageMountPoint UE::Cook::GetPackageMountPoint(FName PackageName)
```

AST · строки 488–513

```
490 Объявляет — TStringBuilder<256> StringBuffer;
491 Вызывает PackageName.ToString(StringBuffer)
492 Если ( // Some packages get renamed to "TrashedPackage" during blueprint compilation and are no longer valid for // saving but might have been dereferenced by TObjectPtr during PostLoad/PreSave. We need to discard these // packages, which we can do by requiring a valid package name; all valid packages start with /MountPoint/. !StringBuffer.ToView().StartsWith('/') || // Ignore /Memory and /Temp packages FPackageName::IsMemoryPackage(StringBuffer) || FPackageName::IsTempPackage(StringBuffer) || FPackageName::IsInEngineTransientPackages(StringBuffer))
502   Возвращает EPackageMountPoint::Transient
504 Если (FPackageName::IsScriptPackage(StringBuffer))
506   Возвращает EPackageMountPoint::Script
508 Если (ICookPackageSplitter::IsUnderGeneratedPackageSubPath(StringBuffer))
510   Возвращает EPackageMountPoint::GeneratedContent
512 Возвращает EPackageMountPoint::Content
```

<a id="sym-1120168"></a>

## UE::Cook::JoinMessagesIntoErrorReason

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 515 · function

```
void UE::Cook::JoinMessagesIntoErrorReason(FStringBuilderBase & OutText,TArray<TPair<ELogVerbosity::Type,FString>> & Messages)
```

AST · строки 515–530

```
518 Если (Messages.IsEmpty())
520   Операция — OutText << TEXT(".")
522 Иначе
524   Операция — OutText << TEXT(":")
525   Перебор — for (TPair<ELogVerbosity::Type, FString>& MessagePair : Messages)
527     Операция — OutText << TEXT("\n\t") << MessagePair.Value
```

<a id="sym-1120169"></a>

## UE::Cook::CollectObjectRedirectDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 544 · function

```
void UE::Cook::CollectObjectRedirectDependencies(const UPackage * Package,TArray<FCookDependency> & Dependencies)
```

AST · строки 544–592

```
546 Объявляет — const FLinkerLoad* LinkerLoad = Package->GetLinker();
547 Если (!LinkerLoad)
549   Завершает вызов без значения
552 Объявляет — TSet<FName> UniqueImportNames;
553 Цикл — for(int ArrayIndex = 0; ArrayIndex < LinkerLoad->ImportMap.Num(); ++ArrayIndex)
555   Объявляет — FPackageIndex Index = FPackageIndex::FromImport(ArrayIndex);
557   Объявляет — FString PathName;
558   Вызывает LinkerLoad->BuildPathName(PathName, Index)
560   Объявляет — FSoftObjectPath ObjectPath(PathName);
561   Объявляет — FName ImportPackageName = ObjectPath.GetLongPackageFName();
563   Если (ImportPackageName.IsNone())
565     Переходит к следующей итерации — continue;
568   Объявляет — bool bAlreadyInSet = false;
569   Вызывает UniqueImportNames.Add(ImportPackageName, &bAlreadyInSet)
571   Если (bAlreadyInSet)
573     Переходит к следующей итерации — continue;
576   Объявляет — EPackageMountPoint MountPoint = GetPackageMountPoint(ImportPackageName);
577   Выбор ветви — switch (MountPoint)
580     Ветка EPackageMountPoint::Content
581       Вызывает Dependencies.Add(UE::Cook::CreateObjectRedirectDependency(ImportPackageName))
582       Выходит из ближайшего цикла или switch — break;
585     Ветка EPackageMountPoint::Transient
586     Ветка EPackageMountPoint::Script
587     Ветка EPackageMountPoint::GeneratedContent
588     Ветка default
589       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1120170"></a>

## UE::Cook::FBuildDependencySet::TryCollectInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 594 · function

```
bool UE::Cook::FBuildDependencySet::TryCollectInternal(FBuildResultDependenciesMap & InOutResultDependencies,TArray<FName> & InOutRuntimeDependencies,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages,FName DefaultBuildResult,const UPackage * Package,const ITargetPlatform * TargetPlatform,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated)
```

AST с фрагментами · строки 594–952

```
599 Если (!Package)
601   Если (OutMessages)
601     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("Invalid null package."))
602   Возвращает false
604 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
605 Если (!AssetRegistry)
607   Если (OutMessages)
607     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("AssetRegistry is unavailable."))
608   Возвращает false
610 Объявляет — FEditorDomain* EditorDomain = FEditorDomain::Get();
611 Если (!EditorDomain)
613   Если (OutMessages)
613     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("EditorDomain is unavailable."))
614   Возвращает false
617 Объявляет — TArray<FCookDependency> DefaultResultDependencies;
620 Вызывает DefaultResultDependencies.Empty(128)
622 Объявляет — FName PackageName = Package->GetFName();
623 Вызывает DefaultResultDependencies.Add(FCookDependency::Package(PackageName))
625 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
626   Объявляет — FPackageBuildDependencyTracker& Tracker = FPackageBuildDependencyTracker::Get();
628   Если (Tracker.IsEnabled())
630     Объявляет — TArray<TPair<FBuildDependencyAccessData, FResultProjectionList>> AccessDatas = Tracker.GetAccessDatas(PackageName);
633     Перебор — for (TPair<FBuildDependencyAccessData, FResultProjectionList>& Pair : AccessDatas)
635       Объявляет — FBuildDependencyAccessData& AccessData = Pair.Key;
636       Если (AccessData.TargetPlatform == TargetPlatform || AccessData.TargetPlatform == nullptr)
638         Объявляет — FResultProjectionList& ProjectionList = Pair.Value;
639         Объявляет — constexpr bool bAutoTransitiveDependenciesEnabled = false;
640         Если (!bAutoTransitiveDependenciesEnabled)
645           Вызывает DefaultResultDependencies.Add(FCookDependency::Package(AccessData.ReferencedPackage))
647         Иначе
647           Если (ProjectionList.bHasAll)
652             Вызывает DefaultResultDependencies.Add(FCookDependency::TransitiveBuild(AccessData.ReferencedPackage))
654           Иначе
656             Перебор — for (FTopLevelAssetPath ClassPath : ProjectionList.Classes)
658               Вызывает DefaultResultDependencies.Add(FCookDependency::NativeClass(WriteToString<256>(ClassPath)))
661             Перебор — for (FName ResultProjection : ProjectionList.ResultProjections)
663               Если (ResultProjection == UE::Cook::ResultProjection::PackageAndClass)
665                 Вызывает DefaultResultDependencies.Add(FCookDependency::Package(AccessData.ReferencedPackage))
667               Иначе
669                 Если (OutMessages)
671                   Вызывает OutMessages->Emplace(ELogVerbosity::Error, FString::Printf( TEXT("When saving %s, found ResultProjection %s, which is a system-specific ResultProjection, and this is not yet implemented. ") TEXT("Find the call to UE_COOK_RESULTPROJECTION_SCOPED passing in this name and remove it."), *PackageName.ToString(), *ResultProjection.ToString()))
676                 Возвращает false
683   Фрагмент с неоднозначным синтаксисом — else
688 Объявляет — TArray<FName> AssetDependencies;
689 Если (!bGenerated)
691   Вызывает AssetRegistry->GetDependencies(PackageName, AssetDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Game)
693   Перебор — for (FName AssetDependency : AssetDependencies)
695     Вызывает DefaultResultDependencies.Add(FCookDependency::TransitiveBuild(AssetDependency))
702 Объявляет — TArray<FName> AssetDependencies;
703 Вызывает AssetRegistry->GetDependencies(PackageName, AssetDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
704 Вызывает AssetRegistry->GetDependencies(PackageName, AssetDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Soft)
706 Перебор — for (FName AssetDependency : AssetDependencies)
708   Объявляет — FString DependencyName = AssetDependency.ToString();
709   Если (!FPackageName::IsScriptPackage(DependencyName) && !AssetRegistry->DoesPackageExistOnDisk(AssetDependency))
711     Вызывает DefaultResultDependencies.Add(FCookDependency::Package(AssetDependency))
715 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
717   Объявляет — using namespace UE::ConfigAccessTracking;
718   Объявляет — FCookConfigAccessTracker& ConfigTracker = FCookConfigAccessTracker::Get();
719   Если (ConfigTracker.IsEnabled())
721     Объявляет — TArray<FConfigAccessData> ConfigKeys = ConfigTracker.GetPackageRecords(PackageName, TargetPlatform);
722     Перебор — for (const FConfigAccessData& ConfigKey : ConfigKeys)
724       Вызывает DefaultResultDependencies.Add(FCookDependency::Config(ConfigKey))
731 Объявляет — UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker& AssetRegistryTracker = UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Get();
732 Объявляет — TArray<UE::CookAssetRegistryAccessTracker::FRecord> Records = AssetRegistryTracker.GetRecords(PackageName, TargetPlatform);
733 Перебор — for (const UE::CookAssetRegistryAccessTracker::FRecord& Record : Records)
735   Вызывает DefaultResultDependencies.Add(FCookDependency::AssetRegistryQuery(Record.Filter))
737   Если (Record.bAddPackageDependencies)
740     Объявляет — TSet<FName> ResultPackageNames;
741     Вызывает AssetRegistry->EnumerateAssets(Record.Filter, [&ResultPackageNames](const FAssetData& AssetData) { ResultPackageNames.Add(AssetData.PackageName); return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::None)
747     Перебор — for (const FName& ResultPackageName : ResultPackageNames)
749       Вызывает DefaultResultDependencies.Add(FCookDependency::Package(ResultPackageName))
755 Если (!UntrackedSoftPackageReferences.IsEmpty())
757   Объявляет — TArray<FCookDependency>& SaveDependencies = InOutResultDependencies.FindOrAdd(BuildResult::NAME_Save);
758   Перебор — for (FName SoftPackageReference : UntrackedSoftPackageReferences)
760     Вызывает SaveDependencies.Add(FCookDependency::RedirectionTarget(SoftPackageReference))
764 Вызывает CollectObjectRedirectDependencies(Package, DefaultResultDependencies)
767 Вызывает InOutResultDependencies.FindOrAdd(DefaultBuildResult).Append(MoveTemp(DefaultResultDependencies))
771 Если (!InOutRuntimeDependencies.IsEmpty())
773   Вызывает InOutResultDependencies.FindOrAdd(BuildResult::NAME_Save)
778 Перебор — for (TPair<FName, TArray<FCookDependency>>& ResultPair : InOutResultDependencies)
780   Объявляет — TArray<FCookDependency>& ResultDependencies = ResultPair.Value;
783   Объявляет — TSet<const UObject*> SettingsDependencies;
784   Вызывает ResultDependencies.RemoveAllSwap([&SettingsDependencies](const FCookDependency& Dependency) { if (Dependency.GetType() == ECookDependency::SettingsObject) { SettingsDependencies.Add(Dependency.GetSettingsObject()); return true; } return false; }, EAllowShrinking::No)
794   Перебор — for (const UObject* SettingsObject : SettingsDependencies)
800     Вызывает check(SettingsObject->IsRooted())
801     Объявляет — FCookDependencyGroups::FRecordedDependencies& IncludeDependencies = FCookDependencyGroups::Get().FindOrCreate(reinterpret_cast<UPTRINT>(SettingsObject));
803     Если (!IncludeDependencies.bInitialized)
805       Записывает в IncludeDependencies.Dependencies значение CollectSettingsObject(SettingsObject, &IncludeDependencies.Messages)
807       Записывает в IncludeDependencies.bInitialized значение true
809     Если (!IncludeDependencies.Dependencies.IsValid())
811       Если (OutMessages)
813         Объявляет — TStringBuilder<256> ErrorText;
814         Операция — ErrorText << TEXT("Dependencies for SettingsObject ") << SettingsObject->GetPathName() << TEXT(" are unavailable")
816         Вызывает JoinMessagesIntoErrorReason(ErrorText, IncludeDependencies.Messages)
817         Вызывает OutMessages->Emplace(ELogVerbosity::Error, FString(*ErrorText))
819       Возвращает false
822     Перебор — for (const FCookDependency& IncludeDependency : IncludeDependencies.Dependencies.GetDependencies())
826       Если (IncludeDependency.GetType() == ECookDependency::SettingsObject)
828         Если (OutMessages)
830           Вызывает OutMessages->Emplace(ELogVerbosity::Error, FString::Printf( TEXT("Settings dependency on object %s, but that object has a recursive Settings dependency on %s, and recursive Settings dependencies are not supported."), *SettingsObject->GetPathName(), *IncludeDependency.GetSettingsObject()->GetPathName()))
834         Возвращает false
836       Вызывает ResultDependencies.Add(IncludeDependency)
841   Объявляет — TSet<FName> RedirectionTargets;
842   Цикл — for (TArray<FCookDependency>::TIterator Iter(ResultDependencies); Iter; ++Iter)
844     Объявляет — FCookDependency& Dependency = *Iter;
845     Если (Dependency.GetType() == ECookDependency::TransitiveBuild || Dependency.GetType() == ECookDependency::Package)
848       Объявляет — FName DependencyName = Dependency.GetPackageName();
851       Если (Dependency.GetType() == ECookDependency::TransitiveBuild && DependencyName == PackageName)
853         Вызывает Iter.RemoveCurrentSwap()
854         Переходит к следующей итерации — continue;
859       Объявляет — EPackageMountPoint MountPoint = GetPackageMountPoint(DependencyName);
860       Если (MountPoint != EPackageMountPoint::Content && MountPoint != EPackageMountPoint::GeneratedContent)
862         Вызывает Iter.RemoveCurrentSwap()
863         Переходит к следующей итерации — continue;
871       Если (MountPoint == EPackageMountPoint::GeneratedContent && DependencyName != PackageName)
873         Вызывает Iter.RemoveCurrentSwap()
874         Переходит к следующей итерации — continue;
877       Объявляет — bool bPackageExistOnDisk = AssetRegistry->DoesPackageExistOnDisk(DependencyName);
878       Если (!bPackageExistOnDisk)
880         Объявляет — TStringBuilder<256> DependencyNameStr(InPlace, DependencyName);
881         Объявляет — UPackage* DependencyPackage = FindPackage(nullptr, *DependencyNameStr);
883         Если (DependencyPackage && DependencyPackage->HasAnyPackageFlags(PKG_NewlyCreated))
887           Вызывает Iter.RemoveCurrentSwap()
888           Переходит к следующей итерации — continue;
897       Вызывает RedirectionTargets.Add(DependencyName)
901       Если (Dependency.GetType() == ECookDependency::TransitiveBuild && ResultPair.Key == BuildResult::NAME_Save)
903         Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
904         Если (Dependency.IsAlsoAddRuntimeDependency())
906           Вызывает InOutRuntimeDependencies.Add(DependencyName)
908           Записывает в Dependency значение FCookDependency::TransitiveBuild(DependencyName)
910         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
915   Если (ResultPair.Key == BuildResult::NAME_Save)
920     Цикл — for (TArray<FName>::TIterator Iter(InOutRuntimeDependencies); Iter; ++Iter)
922       Объявляет — FName DependencyPackageName = *Iter;
923       Объявляет — EPackageMountPoint MountPoint = GetPackageMountPoint(DependencyPackageName);
924       Выбор ветви — switch (MountPoint)
926         Ветка EPackageMountPoint::GeneratedContent
927         Ветка EPackageMountPoint::Content
929           Вызывает RedirectionTargets.Add(DependencyPackageName)
930           Выходит из ближайшего цикла или switch — break;
934         Ветка EPackageMountPoint::Script
935           Выходит из ближайшего цикла или switch — break;
937         Ветка default
938           Вызывает Iter.RemoveCurrentSwap()
939           Выходит из ближайшего цикла или switch — break;
945   Перебор — for (FName RedirectionTarget : RedirectionTargets)
947     Вызывает ResultDependencies.Add(FCookDependency::RedirectionTarget(RedirectionTarget))
948     Вызывает ResultDependencies.Add(UE::Cook::CreateObjectRedirectDependency(RedirectionTarget))
951 Возвращает true
```

<a id="sym-1120171"></a>

## UE::Cook::FBuildDependencySet::TryCollectInternal::__anonc76173200302

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 742 · function

```
UE::Cook::FBuildDependencySet::TryCollectInternal::__anonc76173200302(const FAssetData& AssetData)
```

Лямбда AST · строки 742–745

```
741 Захват лямбды — [&ResultPackageNames]
743 Вызывает ResultPackageNames.Add(AssetData.PackageName)
744 Возвращает true
```

<a id="sym-1120172"></a>

## UE::Cook::FBuildDependencySet::TryCollectInternal::__anonc76173200402

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 785 · function

```
UE::Cook::FBuildDependencySet::TryCollectInternal::__anonc76173200402(const FCookDependency& Dependency)
```

Лямбда AST · строки 785–792

```
784 Захват лямбды — [&SettingsDependencies]
786 Если (Dependency.GetType() == ECookDependency::SettingsObject)
788   Вызывает SettingsDependencies.Add(Dependency.GetSettingsObject())
789   Возвращает true
791 Возвращает false
```

<a id="sym-1120173"></a>

## UE::Cook::FBuildDependencySet::CollectSettingsObject

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 954 · function

```
FBuildDependencySet UE::Cook::FBuildDependencySet::CollectSettingsObject(const UObject * Object,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

AST · строки 954–1015

```
957 Если (!Object)
959   Если (OutMessages)
961     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("Invalid null Object."))
963   Возвращает FBuildDependencySet()
966 Объявляет — UClass* Class = Object->GetClass();
967 Если (!Class->HasAnyClassFlags(CLASS_Config | CLASS_PerObjectConfig))
969   Если (OutMessages)
971     Вызывает OutMessages->Emplace(ELogVerbosity::Error, FString::Printf( TEXT("Class %s is not a config class."), *Class->GetPathName()))
974   Возвращает FBuildDependencySet()
976 Если (!Class->HasAnyClassFlags(CLASS_PerObjectConfig) && Object != Class->GetDefaultObject())
978   Если (OutMessages)
980     Вызывает OutMessages->Emplace(ELogVerbosity::Error, FString::Printf( TEXT("Class %s is not a per-object-config class."), *Class->GetPathName()))
983   Возвращает FBuildDependencySet()
986 Объявляет — TArray<FCookDependency> BuildDependencies;
987 Объявляет — TArray<UE::ConfigAccessTracking::FConfigAccessData> ConfigDatas;
988 Вызывает const_cast<UObject*>(Object)->LoadConfig(nullptr /* ConfigClass */, nullptr /* Filename */, UE::LCPF_None /* PropagationFlags */, nullptr /* PropertyToLoad */, &ConfigDatas)
990 Вызывает BuildDependencies.Reserve(ConfigDatas.Num() + 1)
991 Перебор — for (const UE::ConfigAccessTracking::FConfigAccessData& ConfigData : ConfigDatas)
993   Вызывает BuildDependencies.Add(UE::Cook::FCookDependency::Config(ConfigData))
999 Объявляет — UClass* NativeClass = Class;
1000 Цикл с условием — while (NativeClass && !NativeClass->IsNative())
1002   Записывает в NativeClass значение NativeClass->GetSuperClass()
1004 Если (NativeClass)
1006   Вызывает BuildDependencies.Add(UE::Cook::FCookDependency::NativeClass(NativeClass))
1009 Вызывает Algo::Sort(BuildDependencies)
1010 Вызывает BuildDependencies.SetNum(Algo::Unique(BuildDependencies))
1011 Объявляет — FBuildDependencySet Result;
1012 Вызывает Result.SetNormalizedDependencies(MoveTemp(BuildDependencies))
1013 Вызывает Result.SetValid(true)
1014 Возвращает Result
```

<a id="sym-1120174"></a>

## UE::Cook::FPackageArtifacts::FPackageArtifacts

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1017 · function

```
UE::Cook::FPackageArtifacts::FPackageArtifacts()
```

AST · строки 1017–1021

```
1019 Вызывает LoadBuildDependencies.SetName(BuildResult::NAME_Load)
1020 Вызывает SaveBuildDependencies.SetName(BuildResult::NAME_Save)
```

<a id="sym-1120175"></a>

## UE::Cook::FPackageArtifacts::FindOrAddBuildDependencySet

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1023 · function

```
FBuildDependencySet & UE::Cook::FPackageArtifacts::FindOrAddBuildDependencySet(FName ResultName)
```

Границы Ctags · строки 1023–1039

```
1025 Если (ResultName == BuildResult::NAME_Save)
1027   Возвращает SaveBuildDependencies
1029 Иначе
1029   Если (ResultName == BuildResult::NAME_Load)
1031     Возвращает LoadBuildDependencies
1033   Иначе
1036     Вызывает check(false)
1037     Возвращает SaveBuildDependencies
```

<a id="sym-1120176"></a>

## UE::Cook::FPackageArtifacts::FindBuildDependencySet

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1041 · function

```
FBuildDependencySet * UE::Cook::FPackageArtifacts::FindBuildDependencySet(FName ResultName)
```

AST · строки 1041–1055

```
1043 Если (ResultName == BuildResult::NAME_Save)
1045   Возвращает &SaveBuildDependencies
1047 Иначе
1047   Если (ResultName == BuildResult::NAME_Load)
1049     Возвращает &LoadBuildDependencies
1051   Иначе
1053     Возвращает nullptr
```

<a id="sym-1120177"></a>

## UE::Cook::FPackageArtifacts::HasSaveResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1057 · function

```
bool UE::Cook::FPackageArtifacts::HasSaveResults() const
```

AST · строки 1057–1060

```
1059 Возвращает bHasSaveResults
```

<a id="sym-1120178"></a>

## UE::Cook::FPackageArtifacts::HasKeyMatch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1062 · function

```
bool UE::Cook::FPackageArtifacts::HasKeyMatch(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper)
```

AST · строки 1062–1065

```
1064 Возвращает bValid && SaveBuildDependencies.HasKeyMatch(PackageName, TargetPlatform, GenerationHelper)
```

<a id="sym-1120179"></a>

## UE::Cook::FPackageArtifacts::TryGetModifiedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1067 · function

```
bool UE::Cook::FPackageArtifacts::TryGetModifiedDependencies(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,TArray<FString> & OutModifiedDependencies) const
```

AST · строки 1067–1076

```
1070 Если (!bValid)
1072   Возвращает false
1074 Возвращает SaveBuildDependencies.TryGetModifiedDependencies(PackageName, TargetPlatform, GenerationHelper, OutModifiedDependencies)
```

<a id="sym-1120180"></a>

## UE::Cook::FPackageArtifacts::GetIsPackageModified

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1078 · function

```
TOptional<bool> UE::Cook::FPackageArtifacts::GetIsPackageModified() const
```

AST · строки 1078–1096

```
1080 Если (!bValid)
1082   Возвращает TOptional<bool>()
1084 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
1085 Если (!AssetRegistry)
1087   Возвращает TOptional<bool>()
1090 Объявляет — TOptional<FAssetPackageData> CurrentValue = AssetRegistry->GetAssetPackageDataCopy(PackageName);
1091 Если (!CurrentValue)
1093   Возвращает TOptional<bool>()
1095 Возвращает TOptional<bool>(CurrentValue->GetPackageSavedHash() != StoredPackageSavedHash)
```

<a id="sym-1120181"></a>

## UE::Cook::FPackageArtifacts::TryCalculateCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1098 · function

```
FBuildDependencySet::ECurrentKeyResult UE::Cook::FPackageArtifacts::TryCalculateCurrentKey(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,bool bUpdateValues,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

Возвращает результат SaveBuildDependencies.TryCalculateCurrentKey с аргументами PackageName, TargetPlatform, GenerationHelper, bUpdateValues, OutMessages. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1103

```
1101 Возвращает SaveBuildDependencies.TryCalculateCurrentKey(PackageName, TargetPlatform, GenerationHelper, bUpdateValues, OutMessages)
```

<a id="sym-1120182"></a>

## UE::Cook::FPackageArtifacts::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1105 · function

```
void UE::Cook::FPackageArtifacts::Empty()
```

AST · строки 1105–1113

```
1107 Вызывает SaveBuildDependencies.Empty()
1108 Вызывает LoadBuildDependencies.Empty()
1109 Вызывает RuntimeDependencies.Empty()
1110 Записывает в PackageName значение FName()
1111 Записывает в bHasSaveResults значение false
1112 Записывает в bValid значение false
```

<a id="sym-1120183"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1117 · function

```
bool LoadFromCompactBinary(FCbObjectView ObjectView,UE::Cook::FPackageArtifacts & Artifacts)
```

AST · строки 1117–1188

```
1119 Объявляет — using namespace UE::Cook;
1121 Вызывает Artifacts.Empty()
1122 Объявляет — int32 Version = -1;
1124 Цикл — for (FCbFieldViewIterator FieldView(ObjectView.CreateViewIterator()); FieldView; )
1126   Объявляет — const FCbFieldViewIterator Last = FieldView;
1127   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("Version")))
1129     Записывает в Version значение FieldView.AsInt32()
1130     Если ((FieldView++).HasError() || Version != PackageArtifactsVersion)
1132       Возвращает false
1135   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("HasSaveResults")))
1137     Если (!LoadFromCompactBinary(FieldView++, Artifacts.bHasSaveResults))
1139       Возвращает false
1142   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("SaveBuildDependencies")))
1144     Если (!LoadFromCompactBinary(FieldView++, Artifacts.SaveBuildDependencies))
1146       Возвращает false
1149   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("LoadBuildDependencies")))
1151     Если (!LoadFromCompactBinary(FieldView++, Artifacts.LoadBuildDependencies))
1153       Возвращает false
1156   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("RuntimeDependencies")))
1158     Если (!LoadFromCompactBinary(FieldView++, Artifacts.RuntimeDependencies))
1160       Возвращает false
1163   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("PackageSavedHash")))
1165     Если (!LoadFromCompactBinary(FieldView++, Artifacts.StoredPackageSavedHash))
1167       Возвращает false
1170   Если (FieldView.GetName().Equals(UTF8TEXTVIEW("IoStoreChunkId")))
1172     Если (!LoadFromCompactBinary(FieldView++, Artifacts.IoStoreChunkId))
1174       Возвращает false
1177   Если (FieldView == Last)
1179     Операция — ++FieldView
1182 Если (Version == -1)
1184   Возвращает false
1186 Записывает в Artifacts.bValid значение true
1187 Возвращает true
```

<a id="sym-1120184"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1190 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FPackageArtifacts & Artifacts)
```

Границы Ctags · строки 1190–1214

```
1192 Объявляет — using namespace UE::Cook;
1194 Вызывает Writer.BeginObject()
1195 Операция — Writer << "Version" << PackageArtifactsVersion
1196 Операция — Writer << "HasSaveResults" << Artifacts.bHasSaveResults
1197 Если (Artifacts.SaveBuildDependencies.IsValid())
1199   Операция — Writer << "SaveBuildDependencies" << Artifacts.SaveBuildDependencies
1201 Если (Artifacts.LoadBuildDependencies.IsValid())
1203   Операция — Writer << "LoadBuildDependencies" << Artifacts.LoadBuildDependencies
1205 Если (!Artifacts.RuntimeDependencies.IsEmpty())
1207   Операция — Writer << "RuntimeDependencies" << Artifacts.RuntimeDependencies
1209 Операция — Writer << "PackageSavedHash" << Artifacts.StoredPackageSavedHash
1210 Операция — Writer << "IoStoreChunkId" << Artifacts.IoStoreChunkId
1212 Вызывает Writer.EndObject()
1213 Возвращает Writer
```

<a id="sym-1120185"></a>

## UE::Cook::FCookDependencyGroups::Get

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1219 · function

```
FCookDependencyGroups & UE::Cook::FCookDependencyGroups::Get()
```

Границы Ctags · строки 1219–1223

```
1221 Объявляет — static FCookDependencyGroups Singleton;
1222 Возвращает Singleton
```

<a id="sym-1120186"></a>

## UE::Cook::FCookDependencyGroups::FindOrCreate

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1225 · function

```
FCookDependencyGroups::FRecordedDependencies & UE::Cook::FCookDependencyGroups::FindOrCreate(UPTRINT Key)
```

Возвращает результат Groups.FindOrAdd с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1225–1228

```
1227 Возвращает Groups.FindOrAdd(Key)
```

<a id="sym-1120187"></a>

## UE::Cook::FBuildDefinitionList::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1230 · function

```
FBuildDefinitionList UE::Cook::FBuildDefinitionList::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

AST · строки 1230–1251

```
1233 Объявляет — using namespace UE::DerivedData;
1235 Объявляет — FBuildDefinitionList Result;
1238 Если (Result.Definitions.IsEmpty())
1240   Если (OutMessages)
1240     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("Not yet implemented"))
1241   Возвращает FBuildDefinitionList()
1244 Объявляет — TArray<FBuildDefinition>& Defs = Result.Definitions;
1245 Вызывает Algo::Sort(Defs, [](const FBuildDefinition& A, const FBuildDefinition& B) { return A.GetKey().Hash < B.GetKey().Hash; })
1250 Возвращает Result
```

<a id="sym-1120188"></a>

## UE::Cook::FBuildDefinitionList::Collect::__anonc76173200502

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1246 · function

```
UE::Cook::FBuildDefinitionList::Collect::__anonc76173200502(const FBuildDefinition& A, const FBuildDefinition& B)
```

Лямбда AST · строки 1246–1248

```
1245 Захват лямбды — []
1247 Возвращает A.GetKey().Hash < B.GetKey().Hash
```

<a id="sym-1120189"></a>

## UE::Cook::FBuildDefinitionList::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1253 · function

```
void UE::Cook::FBuildDefinitionList::Empty()
```

Передаёт управление Definitions.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1256

```
1255 Вызывает Definitions.Empty()
```

<a id="sym-1120190"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1260 · function

```
bool LoadFromCompactBinary(FCbObject && Object,UE::Cook::FBuildDefinitionList & Definitions)
```

AST · строки 1260–1285

```
1262 Объявляет — using namespace UE::DerivedData;
1264 Объявляет — FCbField DefinitionsField = Object["BuildDefinitions"];
1265 Объявляет — FCbArray DefinitionsArrayField = DefinitionsField.AsArray();
1266 Если (DefinitionsField.HasError())
1268   Возвращает false
1270 Объявляет — TArray<FBuildDefinition>& Defs = Definitions.Definitions;
1271 Вызывает Defs.Empty(DefinitionsArrayField.Num())
1272 Перебор — for (FCbField& BuildDefinitionObj : DefinitionsArrayField)
1274   Объявляет — FOptionalBuildDefinition BuildDefinition = FBuildDefinition::Load(TEXTVIEW("TargetDomainBuildDefinitionList"), BuildDefinitionObj.AsObject());
1276   Если (!BuildDefinition)
1278     Вызывает Defs.Empty()
1279     Возвращает false
1281   Вызывает Defs.Add(MoveTemp(BuildDefinition).Get())
1284 Возвращает true
```

<a id="sym-1120191"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1287 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FBuildDefinitionList & Definitions)
```

Границы Ctags · строки 1287–1299

```
1289 Объявляет — using namespace UE::DerivedData;
1291 Вызывает Writer.BeginObject()
1292 Вызывает Writer.BeginArray("BuildDefinitions")
1293 Перебор — for (const FBuildDefinition& BuildDefinition : Definitions.Definitions)
1295   Вызывает BuildDefinition.Save(Writer)
1297 Вызывает Writer.EndArray()
1298 Возвращает Writer
```

<a id="sym-1120192"></a>

## UE::Cook::FLogMessagesArray::FLogMessagesArray

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1311 · function

```
UE::Cook::FLogMessagesArray::FLogMessagesArray(TArray<FReplicatedLogData> & InLogMessages)
```

AST · строки 1311–1314

```
1312 Инициализирует — : Array(InLogMessages)
1313 Пустое тело функции.
```

<a id="sym-1120193"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1317 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView FieldView,UE::Cook::FLogMessagesArray & LogMessages)
```

Возвращает результат LoadFromCompactBinary с аргументами FieldView["Logs"], LogMessages.Array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает LoadFromCompactBinary(FieldView["Logs"], LogMessages.Array)
```

<a id="sym-1120194"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1321 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const UE::Cook::FLogMessagesArray & LogMessages)
```

Границы Ctags · строки 1321–1327

```
1323 Вызывает Writer.BeginObject()
1324 Операция — Writer << "Logs" << const_cast<FLogMessagesArray&>(LogMessages).Array
1325 Вызывает Writer.EndObject()
1326 Возвращает Writer
```

<a id="sym-1120195"></a>

## UE::Cook::FIncrementalCookAttachments::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1330 · function

```
void UE::Cook::FIncrementalCookAttachments::Empty()
```

AST · строки 1330–1334

```
1332 Вызывает Artifacts.Empty()
1333 Вызывает BuildDefinitions.Empty()
```

<a id="sym-1120196"></a>

## UE::Cook::AddAttachment

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1337 · function

```
void UE::Cook::AddAttachment(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context,WritableType && Writable,FUtf8StringView AttachmentKey)
```

AST · строки 1337–1343

```
1340 Объявляет — FCbWriter Writer;
1341 Операция — Writer << Writable
1342 Вызывает Context.SetAttachment(FName(AttachmentKey), Writer.Save().AsObject(), Artifact::Attachment)
```

<a id="sym-1120197"></a>

## UE::Cook::FIncrementalCookAttachments::AppendCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1345 · function

```
void UE::Cook::FIncrementalCookAttachments::AppendCommitAttachments(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

AST · строки 1345–1363

```
1347 Если (Artifacts.IsValid())
1349   Вызывает AddAttachment(Context, Artifacts, PackageArtifactsAttachmentKey)
1351 Если (!BuildDefinitions.Definitions.IsEmpty())
1353   Вызывает AddAttachment(Context, BuildDefinitions, BuildDefinitionsAttachmentKey)
1355 Если (!ImportsCheckerData.IsEmpty())
1357   Вызывает AddAttachment(Context, ImportsCheckerData, ImportsCheckerAttachmentKey)
1359 Если (!LogMessages.IsEmpty())
1361   Вызывает AddAttachment(Context, FLogMessagesArray(LogMessages), LogMessagesAttachmentKey)
```

<a id="sym-1120198"></a>

## UE::Cook::FIncrementalCookAttachments::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1365 · function

```
FIncrementalCookAttachments UE::Cook::FIncrementalCookAttachments::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,FBuildResultDependenciesMap && InResultDependencies,bool bHasSaveResult,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated,TArray<FName> && RuntimeDependencies,TConstArrayView<UObject * > Imports,TConstArrayView<UObject * > Exports,TConstArrayView<UE::SavePackageUtilities::FPreloadDependency> PreloadDependencies,TConstArrayView<FReplicatedLogData> InLogMessages)
```

AST · строки 1365–1397

```
1373 Объявляет — FIncrementalCookAttachments Result;
1375 Записывает в Result.CommitStatus значение IPackageWriter::ECommitStatus::NotCommitted
1377 Объявляет — TArray<TPair<ELogVerbosity::Type, FString>> Messages;
1378 Записывает в Result.Artifacts значение FPackageArtifacts::Collect(Package, TargetPlatform, MoveTemp(InResultDependencies), bHasSaveResult, UntrackedSoftPackageReferences, GenerationHelper, bGenerated, MoveTemp(RuntimeDependencies), &Messages)
1381 Если (!Result.Artifacts.IsValid())
1383   Объявляет — TStringBuilder<256> LogText;
1384   Операция — LogText << TEXT("Could not collect PackageArtifacts for package '") << Package->GetFName() << TEXT("'")
1385   Вызывает JoinMessagesIntoErrorReason(LogText, Messages)
1389   Вызывает UE_LOGF(LogCook, Verbose, "%ls", *LogText)
1392 Записывает в Result.BuildDefinitions значение FBuildDefinitionList::Collect(Package, TargetPlatform)
1393 Записывает в Result.ImportsCheckerData значение UE::Cook::FImportsCheckerData::FromObjectLists(Imports, Exports)
1394 Записывает в Result.LogMessages значение InLogMessages
1396 Возвращает Result
```

<a id="sym-1120199"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1399 · function

```
void UE::Cook::FIncrementalCookAttachments::Fetch(TArrayView<FPackageIncrementalCookId> PackageIds,const ITargetPlatform * TargetPlatform,ICookedPackageWriter * PackageWriter,TFunction<void (FName PackageName,FIncrementalCookAttachments && Result)> && Callback)
```

AST · строки 1399–1558

```
1403 Объявляет — using namespace UE::TargetDomain;
1405 Если (!TargetPlatform && !GEditorDomainOplog)
1407   Перебор — for (const FPackageIncrementalCookId& Id : PackageIds)
1409     Вызывает Callback(Id.PackageName, FIncrementalCookAttachments())
1411   Завершает вызов без значения
1414 Операция — struct FInProgressResult { FIncrementalCookAttachments Result; EWhereCooked WhereCooked = EWhereCooked::ThisSession; int ReceivedAttachmentCount = 0; }
1420 Объявляет — TMap<FName, FInProgressResult> InProgressResults;
1421 Вызывает InProgressResults.Reserve(PackageIds.Num())
1423 Объявляет — TArray<FName> SessionOplogNames;
1424 Объявляет — TArray<FName> BaseGameOplogNames;
1425 Объявляет — TArray<FName> EditorDomainNames;
1426 Если (TargetPlatform)
1428   Вызывает check(PackageWriter)
1429   Перебор — for (const FPackageIncrementalCookId& Id : PackageIds)
1431     Записывает в InProgressResults.FindOrAdd(Id.PackageName).WhereCooked значение Id.WhereCooked
1432     Выбор ветви — switch (Id.WhereCooked)
1434       Ветка EWhereCooked::ThisSession
1435         Вызывает SessionOplogNames.Add(Id.PackageName)
1436         Выходит из ближайшего цикла или switch — break;
1437       Ветка EWhereCooked::BaseGame
1438         Вызывает BaseGameOplogNames.Add(Id.PackageName)
1439         Выходит из ближайшего цикла или switch — break;
1440       Ветка EWhereCooked::ExtraReleaseVersionAssets
1441         Вызывает UE_CALL_ONCE([&] { UE_LOGF(LogCook, Warning, "CookDependency fetch was requested for package %ls with EWhereCooked::ExtraReleaseVersionAssets, which is not handled. " "TransitiveBuildDepencies will be missing and false positive incremental skips could result.", *Id.PackageName.ToString()); })
1448         Вызывает Callback(Id.PackageName, FIncrementalCookAttachments())
1449         Выходит из ближайшего цикла или switch — break;
1450       Ветка default
1451         Вызывает UE_CALL_ONCE([&] { UE_LOGF(LogCook, Warning, "CookDependency fetch was requested for package %ls with EWhereCooked value %d, which is not handled. " "TransitiveBuildDepencies will be missing and false positive incremental skips could result.", *Id.PackageName.ToString(), EnumToUnderlyingType(Id.WhereCooked)); })
1458         Вызывает Callback(Id.PackageName, FIncrementalCookAttachments())
1459         Выходит из ближайшего цикла или switch — break;
1463 Иначе
1465   Перебор — for (const FPackageIncrementalCookId& Id : PackageIds)
1468     Вызывает check(Id.WhereCooked == EWhereCooked::ThisSession)
1469     Записывает в InProgressResults.FindOrAdd(Id.PackageName).WhereCooked значение EWhereCooked::ThisSession
1470     Вызывает EditorDomainNames.Add(Id.PackageName)
1474 Объявляет — FUtf8StringView AttachmentsForIncrementalSkipAndBuildDependenciesArray[] = { PackageArtifactsAttachmentKey, ImportsCheckerAttachmentKey, BuildDefinitionsAttachmentKey, LogMessagesAttachmentKey };
1477 Объявляет — TArrayView<FUtf8StringView> AttachmentsForIncrementalSkipAndBuildDependencies( AttachmentsForIncrementalSkipAndBuildDependenciesArray);
1479 Объявляет — FUtf8StringView AttachmentsForBuildDependenciesArray[] = { PackageArtifactsAttachmentKey, ImportsCheckerAttachmentKey };
1481 Объявляет — TArrayView<FUtf8StringView> AttachmentsForBuildDependencies(AttachmentsForBuildDependenciesArray);
1483 Объявляет — TFunction<void(FName , FUtf8StringView, FCbObject&&)> OnOplogAttachment = [PackageWriter, Callback = MoveTemp(Callback), AttachmentsForIncrementalSkipAndBuildDependenciesNum = AttachmentsForIncrementalSkipAndBuildDependencies.Num(), AttachmentsForBuildDependenciesNum = AttachmentsForBuildDependencies.Num(), InProgressResults = MoveTemp(InProgressResults)] (FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment) mutable { FInProgressResult& InProgressResult = InProgressResults.FindOrAdd(PackageName); InProgressResult.ReceivedAttachmentCount++; if (AttachmentKey == PackageArtifactsAttachmentKey) { if (PackageWriter && InProgressResult.WhereCooked == EWhereCooked::ThisSession) { InProgressResult.Result.CommitStatus = PackageWriter->GetCommitStatus(PackageName); } else { InProgressResult.Result.CommitStatus = Attachment ? IPackageWriter::ECommitStatus::Success : IPackageWriter::ECommitStatus::NotCommitted; } if (LoadFromCompactBinary(MoveTemp(Attachment), InProgressResult.Result.Artifacts)) { InProgressResult.Result.Artifacts.PackageName = PackageName; } } else if (AttachmentKey == BuildDefinitionsAttachmentKey) { LoadFromCompactBinary(MoveTemp(Attachment), InProgressResult.Result.BuildDefinitions); } else if (AttachmentKey == ImportsCheckerAttachmentKey) { LoadFromCompactBinary(Attachment.AsFieldView(), InProgressResult.Result.ImportsCheckerData); } else if (AttachmentKey == LogMessagesAttachmentKey) { FLogMessagesArray LogMessagesArray(InProgressResult.Result.LogMessages); LoadFromCompactBinary(Attachment.AsFieldView(), LogMessagesArray); } int32 RequestedAttachmentNum = InProgressResult.WhereCooked == EWhereCooked::ThisSession ? AttachmentsForIncrementalSkipAndBuildDependenciesNum : AttachmentsForBuildDependenciesNum; if (InProgressResult.ReceivedAttachmentCount == RequestedAttachmentNum) { Callback(PackageName, MoveTemp(InProgressResult.Result)); } };
1531 Если (!SessionOplogNames.IsEmpty())
1533   Объявляет — auto UniqueCallback = [OnOplogAttachment](FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment) { OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment)); };
1537   Вызывает PackageWriter->GetOplogAttachments(SessionOplogNames, AttachmentsForIncrementalSkipAndBuildDependencies, MoveTemp(UniqueCallback))
1540 Если (!BaseGameOplogNames.IsEmpty())
1542   Объявляет — auto UniqueCallback = [OnOplogAttachment](FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment) { OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment)); };
1546   Вызывает PackageWriter->GetBaseGameOplogAttachments(BaseGameOplogNames, AttachmentsForBuildDependencies, MoveTemp(UniqueCallback))
1549 Если (!EditorDomainNames.IsEmpty())
1551   Объявляет — auto UniqueCallback = [OnOplogAttachment](FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment) { OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment)); };
1555   Вызывает GEditorDomainOplog->GetOplogAttachments(EditorDomainNames, AttachmentsForIncrementalSkipAndBuildDependencies, MoveTemp(UniqueCallback))
```

<a id="sym-1120200"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200602

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1442 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200602
```

Лямбда AST · строки 1442–1447

```
1441 Захват лямбды — [&]
1443 Вызывает UE_LOGF(LogCook, Warning, "CookDependency fetch was requested for package %ls with EWhereCooked::ExtraReleaseVersionAssets, which is not handled. " "TransitiveBuildDepencies will be missing and false positive incremental skips could result.", *Id.PackageName.ToString())
```

<a id="sym-1120201"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200702

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1452 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200702
```

Лямбда AST · строки 1452–1457

```
1451 Захват лямбды — [&]
1453 Вызывает UE_LOGF(LogCook, Warning, "CookDependency fetch was requested for package %ls with EWhereCooked value %d, which is not handled. " "TransitiveBuildDepencies will be missing and false positive incremental skips could result.", *Id.PackageName.ToString(), EnumToUnderlyingType(Id.WhereCooked))
```

<a id="sym-1120202"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200802

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1488 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200802(FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment)
```

Лямбда AST · строки 1488–1528

```
1484 Захват лямбды — [PackageWriter, Callback = MoveTemp(Callback), AttachmentsForIncrementalSkipAndBuildDependenciesNum = AttachmentsForIncrementalSkipAndBuildDependencies.Num(), AttachmentsForBuildDependenciesNum = AttachmentsForBuildDependencies.Num(), InProgressResults = MoveTemp(InProgressResults)]
1489 Объявляет — FInProgressResult& InProgressResult = InProgressResults.FindOrAdd(PackageName);
1490 Операция — InProgressResult.ReceivedAttachmentCount++
1491 Если (AttachmentKey == PackageArtifactsAttachmentKey)
1493   Если (PackageWriter && InProgressResult.WhereCooked == EWhereCooked::ThisSession)
1495     Записывает в InProgressResult.Result.CommitStatus значение PackageWriter->GetCommitStatus(PackageName)
1497   Иначе
1499     Записывает в InProgressResult.Result.CommitStatus значение Attachment ? IPackageWriter::ECommitStatus::Success : IPackageWriter::ECommitStatus::NotCommitted
1503   Если (LoadFromCompactBinary(MoveTemp(Attachment), InProgressResult.Result.Artifacts))
1505     Записывает в InProgressResult.Result.Artifacts.PackageName значение PackageName
1508 Иначе
1508   Если (AttachmentKey == BuildDefinitionsAttachmentKey)
1510     Вызывает LoadFromCompactBinary(MoveTemp(Attachment), InProgressResult.Result.BuildDefinitions)
1512   Иначе
1512     Если (AttachmentKey == ImportsCheckerAttachmentKey)
1514       Вызывает LoadFromCompactBinary(Attachment.AsFieldView(), InProgressResult.Result.ImportsCheckerData)
1516     Иначе
1516       Если (AttachmentKey == LogMessagesAttachmentKey)
1518         Объявляет — FLogMessagesArray LogMessagesArray(InProgressResult.Result.LogMessages);
1519         Вызывает LoadFromCompactBinary(Attachment.AsFieldView(), LogMessagesArray)
1522 Объявляет — int32 RequestedAttachmentNum = InProgressResult.WhereCooked == EWhereCooked::ThisSession ? AttachmentsForIncrementalSkipAndBuildDependenciesNum : AttachmentsForBuildDependenciesNum;
1524 Если (InProgressResult.ReceivedAttachmentCount == RequestedAttachmentNum)
1526   Вызывает Callback(PackageName, MoveTemp(InProgressResult.Result))
```

<a id="sym-1120203"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200902

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1534 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200902(FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment)
```

Лямбда AST · строки 1534–1536

```
1533 Захват лямбды — [OnOplogAttachment]
1535 Вызывает OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment))
```

<a id="sym-1120204"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200a02

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1543 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200a02(FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment)
```

Лямбда AST · строки 1543–1545

```
1542 Захват лямбды — [OnOplogAttachment]
1544 Вызывает OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment))
```

<a id="sym-1120205"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200b02

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1552 · function

```
UE::Cook::FIncrementalCookAttachments::Fetch::__anonc76173200b02(FName PackageName, FUtf8StringView AttachmentKey, FCbObject&& Attachment)
```

Лямбда AST · строки 1552–1554

```
1551 Захват лямбды — [OnOplogAttachment]
1553 Вызывает OnOplogAttachment(PackageName, AttachmentKey, MoveTemp(Attachment))
```

<a id="sym-1120206"></a>

## UE::Cook::FPackageArtifacts::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.cpp, строка 1560 · function

```
FPackageArtifacts UE::Cook::FPackageArtifacts::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,FBuildResultDependenciesMap && InResultDependencies,bool bHasSaveResult,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated,TArray<FName> && InRuntimeDependencies,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

AST · строки 1560–1645

```
1565 Если (!Package)
1567   Если (OutMessages)
1567     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("Invalid null package."))
1568   Возвращает FPackageArtifacts()
1570 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
1571 Если (!AssetRegistry)
1573   Если (OutMessages)
1573     Вызывает OutMessages->Emplace(ELogVerbosity::Error, TEXT("AssetRegistry is unavailable."))
1574   Возвращает FPackageArtifacts()
1576 Объявляет — FName PackageName = Package->GetFName();
1581 Если (!bGenerated)
1583   Объявляет — TArray<FName> AssetDependencies;
1584   Вызывает AssetRegistry->GetDependencies(PackageName, AssetDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Game)
1586   Вызывает InRuntimeDependencies.Append(MoveTemp(AssetDependencies))
1590 Если (!FBuildDependencySet::TryCollectInternal(InResultDependencies, InRuntimeDependencies, OutMessages, BuildResult::NAME_Save, Package, TargetPlatform, UntrackedSoftPackageReferences, GenerationHelper, bGenerated))
1593   Возвращает FPackageArtifacts()
1596 Перебор — for (TPair<FName, TArray<FCookDependency>>& BuildResultPair : InResultDependencies)
1598   Объявляет — TArray<FCookDependency>& ResultDependencies = BuildResultPair.Value;
1599   Вызывает Algo::Sort(ResultDependencies)
1600   Вызывает ResultDependencies.SetNum(Algo::Unique(ResultDependencies))
1603 Объявляет — FPackageArtifacts Result;
1604 Записывает в Result.PackageName значение PackageName
1605 Записывает в Result.bHasSaveResults значение bHasSaveResult
1606 Объявляет — TOptional<FAssetPackageData> AssetPackageData = AssetRegistry->GetAssetPackageDataCopy(PackageName);
1607 Записывает в Result.StoredPackageSavedHash значение AssetPackageData ? AssetPackageData->GetPackageSavedHash() : FIoHash()
1608 Записывает в Result.IoStoreChunkId значение CreatePackageDataChunkId(FPackageId::FromName(PackageName))
1611 Вызывает Algo::Sort(InRuntimeDependencies, FNameLexicalLess())
1612 Вызывает InRuntimeDependencies.SetNum(Algo::Unique(InRuntimeDependencies), EAllowShrinking::Yes)
1613 Записывает в Result.RuntimeDependencies значение MoveTemp(InRuntimeDependencies)
1616 Объявляет — TArray<FCookDependency>& LoadDependencies = InResultDependencies.FindOrAdd(BuildResult::NAME_Load);
1617 Вызывает Result.LoadBuildDependencies.SetName(BuildResult::NAME_Load)
1618 Вызывает Result.LoadBuildDependencies.SetNormalizedDependencies(MoveTemp(LoadDependencies))
1619 Вызывает Result.LoadBuildDependencies.TryCalculateCurrentKey(PackageName, TargetPlatform, nullptr /* GenerationHelper */, true /* bUpdateValues */, nullptr /* OutMessages */)
1621 Вызывает Result.LoadBuildDependencies.StoreCurrentKey()
1622 Вызывает Result.LoadBuildDependencies.SetValid(true)
1626 Объявляет — TArray<FCookDependency>& SaveDependencies = InResultDependencies.FindOrAdd(BuildResult::NAME_Save);
1627 Вызывает SaveDependencies.Append(Result.LoadBuildDependencies.GetDependencies())
1628 Вызывает Algo::Sort(SaveDependencies)
1629 Вызывает SaveDependencies.SetNum(Algo::Unique(SaveDependencies), EAllowShrinking::Yes)
1632 Вызывает Result.SaveBuildDependencies.SetName(BuildResult::NAME_Save)
1633 Вызывает Result.SaveBuildDependencies.SetNormalizedDependencies(MoveTemp(SaveDependencies))
1634 Объявляет — FBuildDependencySet::ECurrentKeyResult CurrentKeyResult = Result.SaveBuildDependencies.TryCalculateCurrentKey( PackageName, TargetPlatform, GenerationHelper, true /* bUpdateValues */, OutMessages);
1636 Если (CurrentKeyResult == FBuildDependencySet::ECurrentKeyResult::Error)
1638   Возвращает FPackageArtifacts()
1640 Вызывает Result.SaveBuildDependencies.StoreCurrentKey()
1641 Вызывает Result.SaveBuildDependencies.SetValid(true)
1642 Записывает в Result.bValid значение true
1644 Возвращает Result
```

<a id="sym-1120207"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 40 · prototype

```
bool LoadFromCompactBinary(FCbObjectView ObjectView,UE::Cook::FPackageArtifacts & CookAttachments)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120183)

<a id="sym-1120208"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 41 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FPackageArtifacts & CookAttachments)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120184)

<a id="sym-1120209"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 42 · prototype

```
bool LoadFromCompactBinary(FCbObject && Object,UE::Cook::FBuildDefinitionList & Definitions)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120190)

<a id="sym-1120210"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 43 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FBuildDefinitionList & Definitions)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120191)

<a id="sym-1120211"></a>

## UE::Cook::FBuildDependencySet::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 78 · prototype

```
bool UE::Cook::FBuildDependencySet::IsValid() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120258)

Комментарий исходника

```
True if the structure has been calculated or Set since last reset. False if the stucture is default or has
been reset.
```

<a id="sym-1120212"></a>

## UE::Cook::FBuildDependencySet::GetName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 81 · prototype

```
FName UE::Cook::FBuildDependencySet::GetName() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120259)

Комментарий исходника

```
Name of the build result owning the DependencySet, used for lookup by transitive build dependencies.
```

<a id="sym-1120213"></a>

## UE::Cook::FBuildDependencySet::SetName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 82 · prototype

```
void UE::Cook::FBuildDependencySet::SetName(FName InName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120260)

<a id="sym-1120214"></a>

## UE::Cook::FBuildDependencySet::GetDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 85 · prototype

```
const TArray<FCookDependency> & UE::Cook::FBuildDependencySet::GetDependencies() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120261)

Комментарий исходника

```
The list of dependencies in the BuildDependencySet.
```

<a id="sym-1120215"></a>

## UE::Cook::FBuildDependencySet::SetNormalizedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 90 · prototype

```
void UE::Cook::FBuildDependencySet::SetNormalizedDependencies(TArray<FCookDependency> InDependencies)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120262)

Комментарий исходника

```
When constructing the set, the dependencies must be normalized - rules processed, sorted, made unique
by the caller before being set into the BuildDependencySet.
```

<a id="sym-1120216"></a>

## UE::Cook::FBuildDependencySet::StoreCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 92 · prototype

```
void UE::Cook::FBuildDependencySet::StoreCurrentKey()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120263)

Комментарий исходника

```
Copy CurrentKey into StoredKey, called after SetNormalizedDependencies before Save.
```

<a id="sym-1120217"></a>

## UE::Cook::FBuildDependencySet::SetValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 94 · prototype

```
void UE::Cook::FBuildDependencySet::SetValid(bool bInValid)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120264)

Комментарий исходника

```
Sets IsValid to the given argument, called after all values have been written by the Caller before Save
```

<a id="sym-1120218"></a>

## UE::Cook::FBuildDependencySet::GetTransitiveDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 98 · prototype

```
void UE::Cook::FBuildDependencySet::GetTransitiveDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120265)

Комментарий исходника

```
Helper function to filter GetDependencies for the transitive build dependencies.
```

<a id="sym-1120219"></a>

## UE::Cook::FBuildDependencySet::GetStoredKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 101 · prototype

```
const FIoHash & UE::Cook::FBuildDependencySet::GetStoredKey() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120266)

Комментарий исходника

```
Return the Key that was hashed from the BuildDependencySet in the cookprocess that created it.
```

<a id="sym-1120220"></a>

## UE::Cook::FBuildDependencySet::GetCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 106 · prototype

```
const FIoHash & UE::Cook::FBuildDependencySet::GetCurrentKey() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120267)

Комментарий исходника

```
Return the Key that was hashed from the BuildDependencySet in the current cookprocess.
Will be the zero-hash if not yet calculated.
```

<a id="sym-1120221"></a>

## UE::Cook::FBuildDependencySet::HasKeyMatch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 108 · prototype

```
bool UE::Cook::FBuildDependencySet::HasKeyMatch(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120158)

Комментарий исходника

```
Call TryCalculateCurrentKey if not yet called, and return whether StoredKey == CurrentKey.
```

<a id="sym-1120222"></a>

## UE::Cook::FBuildDependencySet::TryGetModifiedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 116 · prototype

```
bool UE::Cook::FBuildDependencySet::TryGetModifiedDependencies(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,TArray<FString> & OutModifiedDependencies) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120161)

Комментарий исходника

```
Report a StringDescriptor for each dependency that was found to be modified, for writing log output
about why the BuildDependencySet's current key is different than its stored key.

@return True if data is valid and modified dependencies can be calculated, else false. Will return
        true but with an empty list if not modified.
```

<a id="sym-1120223"></a>

## UE::Cook::FBuildDependencySet::TryCalculateCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 131 · prototype

```
ECurrentKeyResult UE::Cook::FBuildDependencySet::TryCalculateCurrentKey(FName PackageName,const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,bool bUpdateValues,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120159)

Комментарий исходника

```
Calculate the current key(s) from the Dependencies and store it in GetCurrentKey().

@param GenerationHelper - If non-null, provides the lookup for the AssetPackageData of generated packages.
                          Must be provided if any generated packages are in the dependencies.
@param bUpdateValues - If true, also updates the stored value on each CookDependency.
```

<a id="sym-1120224"></a>

## UE::Cook::FBuildDependencySet::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 136 · prototype

```
void UE::Cook::FBuildDependencySet::Empty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120163)

Комментарий исходника

```
Clear data (except Name) and free memory.
```

<a id="sym-1120225"></a>

## UE::Cook::FBuildDependencySet::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 138 · prototype

```
bool UE::Cook::FBuildDependencySet::TryLoad(FCbFieldView FieldView)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120164)

<a id="sym-1120226"></a>

## UE::Cook::FBuildDependencySet::Save

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 139 · prototype

```
void UE::Cook::FBuildDependencySet::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120165)

<a id="sym-1120227"></a>

## UE::Cook::FBuildDependencySet::CollectLoadedPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 145 · prototype

```
FBuildResultDependenciesMap UE::Cook::FBuildDependencySet::CollectLoadedPackage(const UPackage * Package,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120166)

Комментарий исходника

```
Read dependencies for the given targetplatform of the given package out of global dependency trackers
that have recorded its data during the package's load operations in the current cook session.
```

<a id="sym-1120228"></a>

## UE::Cook::FBuildDependencySet::TryCollectInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 161 · prototype

```
bool UE::Cook::FBuildDependencySet::TryCollectInternal(FBuildResultDependenciesMap & InOutResultDependencies,TArray<FName> & InOutRuntimeDependencies,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages,FName DefaultBuildResult,const UPackage * Package,const ITargetPlatform * TargetPlatform,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120170)

Комментарий исходника

```
Internal helper for FBuildDependencySet::Collect and FPackageArtifacts::Collect. Handles all arguments
used by either of them, and returns a map of BuildResultDependencies. Each returned map entry contains the
dependencies for a BuildResult (e.g. NAME_Save); those dependencies are not yet sorted or unique.

@param DefaultBuildResult - into which build result (NAME_Load or NAME_Save) detected dependencies should be
                            added onto, for each dependency that does not already have a buildresult specified.
@param TargetPlatform - If null, collects dependencies reported by all platforms. If non-null, only collects
                        dependencies reported for the given platform or reported as platform-agnostic.
@param SaveResult - If non-null, contains data reported from the SavePackage call.
@param GenerationHelper - If non-null, provides the lookup for the AssetPackageData of generated packages.
                          Must be provided if any generated packages are in the dependencies.
```

<a id="sym-1120229"></a>

## UE::Cook::FBuildDependencySet::CollectSettingsObject

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 170 · prototype

```
FBuildDependencySet UE::Cook::FBuildDependencySet::CollectSettingsObject(const UObject * Object,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120173)

Комментарий исходника

```
Collect the dependencies referenced by a given settingsobject from e.g. config. Globally cached for the current
process.
```

<a id="sym-1120230"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 175 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView FieldView,UE::Cook::FBuildDependencySet & DependencySet)
```

Возвращает результат DependencySet.TryLoad с аргументами FieldView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает DependencySet.TryLoad(FieldView)
```

<a id="sym-1120231"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 179 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const UE::Cook::FBuildDependencySet & DependencySet)
```

Границы Ctags · строки 179–183

```
181 Вызывает DependencySet.Save(Writer)
182 Возвращает Writer
```

<a id="sym-1120232"></a>

## UE::Cook::FPackageArtifacts::FPackageArtifacts

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 216 · prototype

```
UE::Cook::FPackageArtifacts::FPackageArtifacts()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120174)

<a id="sym-1120233"></a>

## UE::Cook::FPackageArtifacts::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 222 · prototype

```
bool UE::Cook::FPackageArtifacts::IsValid() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120268)

Комментарий исходника

```
True if the structure has been calculated or fetched and accurately reports dependencies and
key for the package. False if the stucture is default, has been reset, or was marked invalid.
```

<a id="sym-1120234"></a>

## UE::Cook::FPackageArtifacts::FindOrAddBuildDependencySet

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 224 · prototype

```
FBuildDependencySet & UE::Cook::FPackageArtifacts::FindOrAddBuildDependencySet(FName ResultName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120175)

<a id="sym-1120235"></a>

## UE::Cook::FPackageArtifacts::FindBuildDependencySet

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 225 · prototype

```
FBuildDependencySet * UE::Cook::FPackageArtifacts::FindBuildDependencySet(FName ResultName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120176)

<a id="sym-1120236"></a>

## UE::Cook::FPackageArtifacts::GetRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 228 · prototype

```
const TArray<FName> & UE::Cook::FPackageArtifacts::GetRuntimeDependencies() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120269)

Комментарий исходника

```
Get all of the runtime dependencies reported by the package, both script and content.
```

<a id="sym-1120237"></a>

## UE::Cook::FPackageArtifacts::GetRuntimeContentDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 231 · prototype

```
void UE::Cook::FPackageArtifacts::GetRuntimeContentDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120270)

Комментарий исходника

```
Return runtime dependencies reported by the package that are content packages; script packages are removed.
```

<a id="sym-1120238"></a>

## UE::Cook::FPackageArtifacts::HasSaveResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 233 · prototype

```
bool UE::Cook::FPackageArtifacts::HasSaveResults() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120177)

<a id="sym-1120239"></a>

## UE::Cook::FPackageArtifacts::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 234 · prototype

```
FName UE::Cook::FPackageArtifacts::GetPackageName() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120271)

<a id="sym-1120240"></a>

## UE::Cook::FPackageArtifacts::TryCalculateCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 245 · prototype

```
FBuildDependencySet::ECurrentKeyResult UE::Cook::FPackageArtifacts::TryCalculateCurrentKey(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,bool bUpdateValues,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120181)

Комментарий исходника

```
Calculate the current key(s) from the BuildDependencies stored on this PackageArtifacts, and store it in
GetCurrentKey().

@param TargetPlatform - Which targetplatform we are collecting for.
@param GenerationHelper - If non-null, provides the lookup for the AssetPackageData of generated packages.
                          Must be provided if any generated packages are in the dependencies.
@param bUpdateValues - If true, also updates the stored value on each CookDependency.
```

<a id="sym-1120241"></a>

## UE::Cook::FPackageArtifacts::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 248 · prototype

```
void UE::Cook::FPackageArtifacts::Empty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120182)

<a id="sym-1120242"></a>

## UE::Cook::FPackageArtifacts::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 260 · prototype

```
FPackageArtifacts UE::Cook::FPackageArtifacts::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,FBuildResultDependenciesMap && InResultDependencies,bool bHasSaveResult,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated,TArray<FName> && InRuntimeDependencies,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120206)

Комментарий исходника

```
Read dependencies for the given targetplatform of the given package out of global dependency trackers that have
recorded its data for the package's save operations, and combine those with the given previously recorded
LoadDependencies to create the complete PackageArtifacts.

@param LoadDependencies - If non-null, will be copied into LoadDependencies on the result.
@param GenerationHelper - If non-null, provides the lookup for the AssetPackageData of generated packages.
                          Must be provided if any generated packages are in the dependencies.
```

<a id="sym-1120243"></a>

## UE::Cook::FPackageArtifacts::GetBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 269 · prototype

```
const TArray<FCookDependency> & UE::Cook::FPackageArtifacts::GetBuildDependencies() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120272)

Комментарий исходника

```
Read dependencies for the given targetplatform of the given package out of global dependency trackers that have
recorded its data for the package's save operations, and combine those with the given previously recorded
LoadDependencies to create the complete PackageArtifacts.

@param LoadDependencies - If non-null, will be copied into LoadDependencies on the result.
@param GenerationHelper - If non-null, provides the lookup for the AssetPackageData of generated packages.
                          Must be provided if any generated packages are in the dependencies.
/
static FPackageArtifacts Collect(const UPackage* Package, const ITargetPlatform* TargetPlatform,
FBuildResultDependenciesMap&& InResultDependencies, bool bHasSaveResult,
TConstArrayView<FName> UntrackedSoftPackageReferences, FGenerationHelper* GenerationHelper, bool bGenerated,
TArray<FName>&& InRuntimeDependencies, TArray<TPair<ELogVerbosity::Type, FString>>* OutMessages = nullptr);

// Fetch function to load the dependencies from a PackageStore is not yet implemented independently for
// this structure. Use FIncrementalCookAttachments instead.

// Legacy API before FBuildDependencySet. TODO: Change callers to use FindBuildResult.
```

<a id="sym-1120244"></a>

## UE::Cook::FPackageArtifacts::GetTransitiveBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 271 · prototype

```
void UE::Cook::FPackageArtifacts::GetTransitiveBuildDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120273)

<a id="sym-1120245"></a>

## UE::Cook::FPackageArtifacts::GetStoredKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 272 · prototype

```
const FIoHash & UE::Cook::FPackageArtifacts::GetStoredKey() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120274)

<a id="sym-1120246"></a>

## UE::Cook::FPackageArtifacts::GetCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 273 · prototype

```
const FIoHash & UE::Cook::FPackageArtifacts::GetCurrentKey() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120275)

<a id="sym-1120247"></a>

## UE::Cook::FPackageArtifacts::HasKeyMatch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 274 · prototype

```
bool UE::Cook::FPackageArtifacts::HasKeyMatch(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120178)

<a id="sym-1120248"></a>

## UE::Cook::FPackageArtifacts::TryGetModifiedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 283 · prototype

```
bool UE::Cook::FPackageArtifacts::TryGetModifiedDependencies(const ITargetPlatform * TargetPlatform,FGenerationHelper * GenerationHelper,TArray<FString> & OutModifiedDependencies) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120179)

Комментарий исходника

```
Report a StringDescriptor for each dependency that was found to be modified, for writing log output
about why the HasKeyMatch returned false.

@return True if data is valid and modified dependencies can be calculated, else false. Will return
        true but with an empty list if not modified.
```

<a id="sym-1120249"></a>

## UE::Cook::FPackageArtifacts::GetIsPackageModified

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 293 · prototype

```
TOptional<bool> UE::Cook::FPackageArtifacts::GetIsPackageModified() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120180)

Комментарий исходника

```
Return whether the current Package's PackageSavedHash (from its package header on disk) is different than
it was during the previous cook that recorded the PackageArtifacts.

@return An optional with true if modified, false if unmodified, and unset if data is invalid and whether
        it is modified is therefore unknown.
```

<a id="sym-1120250"></a>

## UE::Cook::FCookDependencyGroups::Get

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 328 · prototype

```
FCookDependencyGroups & UE::Cook::FCookDependencyGroups::Get()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120185)

<a id="sym-1120251"></a>

## UE::Cook::FCookDependencyGroups::FindOrCreate

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 329 · prototype

```
FRecordedDependencies & UE::Cook::FCookDependencyGroups::FindOrCreate(UPTRINT Key)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120186)

<a id="sym-1120252"></a>

## UE::Cook::FBuildDefinitionList::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 341 · prototype

```
void UE::Cook::FBuildDefinitionList::Empty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120189)

<a id="sym-1120253"></a>

## UE::Cook::FBuildDefinitionList::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 344 · prototype

```
FBuildDefinitionList UE::Cook::FBuildDefinitionList::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,TArray<TPair<ELogVerbosity::Type,FString>> * OutMessages=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120187)

Комментарий исходника

```
Collect DDC BuildDefinitions that were issued from the load/save of the given package and platform.
```

<a id="sym-1120254"></a>

## UE::Cook::FIncrementalCookAttachments::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 361 · prototype

```
void UE::Cook::FIncrementalCookAttachments::Empty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120195)

<a id="sym-1120255"></a>

## UE::Cook::FIncrementalCookAttachments::AppendCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 362 · prototype

```
void UE::Cook::FIncrementalCookAttachments::AppendCommitAttachments(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120197)

<a id="sym-1120256"></a>

## UE::Cook::FIncrementalCookAttachments::Fetch

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 364 · prototype

```
void UE::Cook::FIncrementalCookAttachments::Fetch(TArrayView<FPackageIncrementalCookId> PackageIds,const ITargetPlatform * TargetPlatform,ICookedPackageWriter * PackageWriter,TFunction<void (FName PackageName,FIncrementalCookAttachments && Result)> && Callback)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120199)

<a id="sym-1120257"></a>

## UE::Cook::FIncrementalCookAttachments::Collect

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 367 · prototype

```
FIncrementalCookAttachments UE::Cook::FIncrementalCookAttachments::Collect(const UPackage * Package,const ITargetPlatform * TargetPlatform,FBuildResultDependenciesMap && InResultDependencies,bool bHasSaveResult,TConstArrayView<FName> UntrackedSoftPackageReferences,FGenerationHelper * GenerationHelper,bool bGenerated,TArray<FName> && RuntimeDependencies,TConstArrayView<UObject * > Imports,TConstArrayView<UObject * > Exports,TConstArrayView<UE::SavePackageUtilities::FPreloadDependency> PreloadDependencies,TConstArrayView<FReplicatedLogData> LogMessages)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120198)

<a id="sym-1120258"></a>

## UE::Cook::FBuildDependencySet::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 386 · function

```
bool UE::Cook::FBuildDependencySet::IsValid() const
```

AST · строки 386–389

```
388 Возвращает bValid
```

<a id="sym-1120259"></a>

## UE::Cook::FBuildDependencySet::GetName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 391 · function

```
FName UE::Cook::FBuildDependencySet::GetName() const
```

AST · строки 391–394

```
393 Возвращает Name
```

<a id="sym-1120260"></a>

## UE::Cook::FBuildDependencySet::SetName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 396 · function

```
void UE::Cook::FBuildDependencySet::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–399

```
398 Записывает в Name значение InName
```

<a id="sym-1120261"></a>

## UE::Cook::FBuildDependencySet::GetDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 401 · function

```
const TArray<FCookDependency> & UE::Cook::FBuildDependencySet::GetDependencies() const
```

Границы Ctags · строки 401–404

```
403 Возвращает Dependencies
```

<a id="sym-1120262"></a>

## UE::Cook::FBuildDependencySet::SetNormalizedDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 406 · function

```
void UE::Cook::FBuildDependencySet::SetNormalizedDependencies(TArray<FCookDependency> InDependencies)
```

AST · строки 406–409

```
408 Записывает в Dependencies значение MoveTemp(InDependencies)
```

<a id="sym-1120263"></a>

## UE::Cook::FBuildDependencySet::StoreCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 411 · function

```
void UE::Cook::FBuildDependencySet::StoreCurrentKey()
```

Выполняет присваивание StoredKey из CurrentKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–414

```
413 Записывает в StoredKey значение CurrentKey
```

<a id="sym-1120264"></a>

## UE::Cook::FBuildDependencySet::SetValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 416 · function

```
void UE::Cook::FBuildDependencySet::SetValid(bool bInValid)
```

Выполняет присваивание bValid из bInValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в bValid значение bInValid
```

<a id="sym-1120265"></a>

## UE::Cook::FBuildDependencySet::GetTransitiveDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 422 · function

```
void UE::Cook::FBuildDependencySet::GetTransitiveDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

AST · строки 422–431

```
424 Перебор — for (const FCookDependency& BuildDependency : Dependencies)
426   Если (BuildDependency.GetType() == ECookDependency::TransitiveBuild)
428     Вызывает OutDependencies.Add(BuildDependency.GetPackageName())
```

<a id="sym-1120266"></a>

## UE::Cook::FBuildDependencySet::GetStoredKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 433 · function

```
const FIoHash & UE::Cook::FBuildDependencySet::GetStoredKey() const
```

Границы Ctags · строки 433–436

```
435 Возвращает StoredKey
```

<a id="sym-1120267"></a>

## UE::Cook::FBuildDependencySet::GetCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 438 · function

```
const FIoHash & UE::Cook::FBuildDependencySet::GetCurrentKey() const
```

Границы Ctags · строки 438–441

```
440 Возвращает CurrentKey
```

<a id="sym-1120268"></a>

## UE::Cook::FPackageArtifacts::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 443 · function

```
bool UE::Cook::FPackageArtifacts::IsValid() const
```

AST · строки 443–446

```
445 Возвращает bValid
```

<a id="sym-1120269"></a>

## UE::Cook::FPackageArtifacts::GetRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 448 · function

```
const TArray<FName> & UE::Cook::FPackageArtifacts::GetRuntimeDependencies() const
```

Границы Ctags · строки 448–451

```
450 Возвращает RuntimeDependencies
```

<a id="sym-1120270"></a>

## UE::Cook::FPackageArtifacts::GetRuntimeContentDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 454 · function

```
void UE::Cook::FPackageArtifacts::GetRuntimeContentDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

AST · строки 454–464

```
456 Вызывает OutDependencies.Reserve(OutDependencies.Num() + RuntimeDependencies.Num())
457 Перебор — for (FName RuntimeDependency : RuntimeDependencies)
459   Если (!FPackageName::IsScriptPackage(WriteToString<256>(RuntimeDependency)))
461     Вызывает OutDependencies.Add(RuntimeDependency)
```

<a id="sym-1120271"></a>

## UE::Cook::FPackageArtifacts::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 466 · function

```
FName UE::Cook::FPackageArtifacts::GetPackageName() const
```

AST · строки 466–469

```
468 Возвращает PackageName
```

<a id="sym-1120272"></a>

## UE::Cook::FPackageArtifacts::GetBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 471 · function

```
const TArray<FCookDependency> & UE::Cook::FPackageArtifacts::GetBuildDependencies() const
```

Возвращает результат SaveBuildDependencies.GetDependencies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–474

```
473 Возвращает SaveBuildDependencies.GetDependencies()
```

<a id="sym-1120273"></a>

## UE::Cook::FPackageArtifacts::GetTransitiveBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 477 · function

```
void UE::Cook::FPackageArtifacts::GetTransitiveBuildDependencies(TArray<FName,AllocatorType> & OutDependencies) const
```

Возвращает результат SaveBuildDependencies.GetTransitiveDependencies с аргументами OutDependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает SaveBuildDependencies.GetTransitiveDependencies(OutDependencies)
```

<a id="sym-1120274"></a>

## UE::Cook::FPackageArtifacts::GetStoredKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 482 · function

```
const FIoHash & UE::Cook::FPackageArtifacts::GetStoredKey() const
```

Возвращает результат SaveBuildDependencies.GetStoredKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает SaveBuildDependencies.GetStoredKey()
```

<a id="sym-1120275"></a>

## UE::Cook::FPackageArtifacts::GetCurrentKey

Source/Editor/UnrealEd/Private/Cooker/CookPackageArtifacts.h, строка 487 · function

```
const FIoHash & UE::Cook::FPackageArtifacts::GetCurrentKey() const
```

Возвращает результат SaveBuildDependencies.GetCurrentKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 487–490

```
489 Возвращает SaveBuildDependencies.GetCurrentKey()
```

<a id="sym-1120276"></a>

## UE::Cook::FPackagePlatformData::FPackagePlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 63 · function

```
UE::Cook::FPackagePlatformData::FPackagePlatformData()
```

AST · строки 63–69

```
64 Инициализирует — : Reachability((uint8)EReachability::None), ReachabilityVisitedByCluster((uint8)EReachability::None) , bSaveTimedOut(0), bCookable(1), bExplorable(1), bExplorableOverride(0) , IncrementallyUnmodified(0) , bIncrementallySkipped(0), WhereCooked((uint8)EWhereCooked::ThisSession), bRegisteredForCachedObjectsInOuter(0), bCommitted(0) , CookResults((uint8)ECookResult::NotAttempted)
68 Пустое тело функции.
```

<a id="sym-1120277"></a>

## UE::Cook::FPackagePlatformData::ResetReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 71 · function

```
void UE::Cook::FPackagePlatformData::ResetReachable(EReachability InReachability)
```

AST · строки 71–80

```
73 Вызывает ClearReachability(InReachability)
74 Вызывает ClearVisitedByCluster(InReachability)
75 Если (EnumHasAnyFlags(InReachability, EReachability::Runtime))
77   Вызывает SetCookable(true)
78   Вызывает SetExplorable(true)
```

<a id="sym-1120278"></a>

## UE::Cook::FPackagePlatformData::MarkAsExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 82 · function

```
void UE::Cook::FPackagePlatformData::MarkAsExplorable()
```

AST · строки 82–86

```
84 Вызывает ResetReachable(EReachability::Runtime)
85 Вызывает SetExplorableOverride(true)
```

<a id="sym-1120279"></a>

## UE::Cook::FPackagePlatformData::MarkCommittableForWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 88 · function

```
void UE::Cook::FPackagePlatformData::MarkCommittableForWorker(EReachability InReachability,FCookWorkerClient & CookWorkerClient)
```

AST · строки 88–99

```
90 Вызывает AddReachability(InReachability)
91 Вызывает AddVisitedByCluster(InReachability)
92 Если (EnumHasAnyFlags(InReachability, EReachability::Runtime))
94   Вызывает SetExplorable(true)
95   Вызывает SetCookable(true)
97 Вызывает SetCommitted(false)
98 Вызывает SetCookResults(ECookResult::NotAttempted)
```

<a id="sym-1120280"></a>

## UE::Cook::FPackagePlatformData::NeedsCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 101 · function

```
bool UE::Cook::FPackagePlatformData::NeedsCommit(const ITargetPlatform * PlatformItBelongsTo,EReachability InReachability) const
```

AST · строки 101–107

```
103 Возвращает !IsCommitted() && PlatformItBelongsTo != CookerLoadingPlatformKey && IsReachable(InReachability) && !(InReachability == EReachability::Runtime && !IsCookable())
```

<a id="sym-1120281"></a>

## UE::Cook::FPackageData::FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 109 · function

```
UE::Cook::FPackageData::FPackageData(FPackageDatas & PackageDatas,const FName & InPackageName,const FName & InFileName)
```

AST · строки 109–126

```
110 Инициализирует — : ParentGenerationHelper(nullptr), PackageName(InPackageName), FileName(InFileName), PackageDatas(PackageDatas) , Instigator(EInstigator::NotYetRequested), BuildInstigator(EInstigator::NotYetRequested) , Urgency(static_cast<uint32>(EUrgency::Normal)), bIsCookLast(0) , bIsVisited(0) , bHasSaveCache(0), bPrepareSaveFailed(0), bPrepareSaveRequiresGC(0) , MonitorCookResult((uint8)ECookResult::NotAttempted) , bGenerated(0), bKeepReferencedDuringGC(0) , bWasCookedThisSession(0) , DoesGeneratedRequireGeneratorValue(static_cast<uint32>(ICookPackageSplitter::EGeneratedRequiresGenerator::None)) , bHasReplayedLogMessages(0), bHasBeenLoadedForCooking(0)
121 Вызывает SetState(EPackageState::Idle)
122 Вызывает SetSaveSubState(ESaveSubState::StartSave)
123 Вызывает SetSuppressCookReason(ESuppressCookReason::NotSuppressed)
125 Вызывает SendToState(EPackageState::Idle, ESendFlags::QueueAdd, EStateChangeReason::Discovered)
```

<a id="sym-1120282"></a>

## UE::Cook::FPackageData::~FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 128 · function

```
UE::Cook::FPackageData::~FPackageData()
```

AST · строки 128–145

```
131 Вызывает ClearReferences()
133 Вызывает ClearCookResults()
135 Вызывает SendToState(EPackageState::Idle, ESendFlags::QueueNone, EStateChangeReason::CookerShutdown)
140 Вызывает check(GenerationHelper == nullptr)
144 Вызывает check(PackagePreloader == nullptr)
```

<a id="sym-1120283"></a>

## UE::Cook::FPackageData::ClearReferences

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 147 · function

```
void UE::Cook::FPackageData::ClearReferences()
```

AST · строки 147–159

```
149 Если (GenerationHelper)
151   Вызывает GenerationHelper->ClearSelfReferences()
153 Вызывает SetParentGenerationHelper(nullptr, EStateChangeReason::CookerShutdown)
154 Если (PackagePreloader)
156   Вызывает PackagePreloader->Shutdown()
158 Вызывает ClearDiscoveredDependencies()
```

<a id="sym-1120284"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommitNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 161 · function

```
int32 UE::Cook::FPackageData::GetPlatformsNeedingCommitNum(EReachability Reachability) const
```

AST · строки 161–172

```
163 Объявляет — int32 Result = 0;
164 Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
166   Если (Pair.Value.NeedsCommit(Pair.Key, Reachability))
168     Операция — ++Result
171 Возвращает Result
```

<a id="sym-1120285"></a>

## UE::Cook::FPackageData::IsPlatformVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 174 · function

```
bool UE::Cook::FPackageData::IsPlatformVisitedByCluster(const ITargetPlatform * Platform,EReachability InReachability) const
```

AST · строки 174–178

```
176 Объявляет — const FPackagePlatformData* PlatformData = FindPlatformData(Platform);
177 Возвращает PlatformData && PlatformData->IsVisitedByCluster(InReachability)
```

<a id="sym-1120286"></a>

## UE::Cook::FPackageData::HasReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 180 · function

```
bool UE::Cook::FPackageData::HasReachablePlatforms(EReachability InReachability,const TArrayView<const ITargetPlatform * const> & Platforms) const
```

AST · строки 180–201

```
183 Если (Platforms.Num() == 0)
185   Возвращает true
187 Если (PlatformDatas.Num() == 0)
189   Возвращает false
192 Перебор — for (const ITargetPlatform* QueryPlatform : Platforms)
194   Объявляет — const FPackagePlatformData* PlatformData = PlatformDatas.Find(QueryPlatform);
195   Если (!PlatformData || !PlatformData->IsReachable(InReachability))
197     Возвращает false
200 Возвращает true
```

<a id="sym-1120287"></a>

## UE::Cook::FPackageData::AreAllReachablePlatformsVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 203 · function

```
bool UE::Cook::FPackageData::AreAllReachablePlatformsVisitedByCluster(EReachability InReachability) const
```

AST · строки 203–213

```
205 Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
207   Если (EnumHasAllFlags(Pair.Value.GetReachability(), InReachability) && !Pair.Value.IsVisitedByCluster(InReachability))
209     Возвращает false
212 Возвращает true
```

<a id="sym-1120288"></a>

## UE::Cook::FPackageData::GetSessionPlatformsInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 215 · function

```
const TArray<const ITargetPlatform * > & UE::Cook::FPackageData::GetSessionPlatformsInternal(UCookOnTheFlyServer & COTFS)
```

Возвращает результат COTFS.PlatformManager->GetSessionPlatforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает COTFS.PlatformManager->GetSessionPlatforms()
```

<a id="sym-1120289"></a>

## UE::Cook::FPackageData::AddReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 220 · function

```
void UE::Cook::FPackageData::AddReachablePlatforms(FRequestCluster & RequestCluster,EReachability InReachability,TConstArrayView<const ITargetPlatform * > Platforms,FInstigator && InInstigator)
```

AST · строки 220–224

```
223 Вызывает AddReachablePlatformsInternal(*this, InReachability, Platforms, MoveTemp(InInstigator))
```

<a id="sym-1120290"></a>

## UE::Cook::FPackageData::AddReachablePlatformsInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 226 · function

```
void UE::Cook::FPackageData::AddReachablePlatformsInternal(FPackageData & PackageData,EReachability InReachability,TConstArrayView<const ITargetPlatform * > Platforms,FInstigator && InInstigator)
```

AST · строки 226–242

```
231 Объявляет — bool bSessionPlatformModified = false;
232 Перебор — for (const ITargetPlatform* Platform : Platforms)
234   Объявляет — FPackagePlatformData& PlatformData = PackageData.FindOrAddPlatformData(Platform);
235   Обновляет bSessionPlatformModified операцией |= с (Platform != CookerLoadingPlatformKey && !PlatformData.IsReachable(InReachability))
236   Вызывает PlatformData.AddReachability(InReachability)
238 Если (bSessionPlatformModified)
240   Вызывает PackageData.SetInstigatorInternal(InReachability, MoveTemp(InInstigator))
```

<a id="sym-1120291"></a>

## UE::Cook::FPackageData::QueueAsDiscovered

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 244 · function

```
void UE::Cook::FPackageData::QueueAsDiscovered(FInstigator && InInstigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency InUrgency)
```

AST · строки 244–248

```
247 Вызывает QueueAsDiscoveredInternal(*this, MoveTemp(InInstigator), MoveTemp(ReachablePlatforms), InUrgency)
```

<a id="sym-1120292"></a>

## UE::Cook::FPackageData::QueueAsDiscoveredInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 250 · function

```
void UE::Cook::FPackageData::QueueAsDiscoveredInternal(FPackageData & PackageData,FInstigator && InInstigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency InUrgency)
```

AST · строки 250–298

```
255 Объявляет — FPackageDatas& LocalPackageDatas = PackageData.PackageDatas;
256 Объявляет — FRequestQueue& RequestQueue = LocalPackageDatas.GetRequestQueue();
257 Объявляет — UCookOnTheFlyServer& COTFS = LocalPackageDatas.GetCookOnTheFlyServer();
258 Если (InInstigator.Category != EInstigator::BuildDependency)
260   Объявляет — TRingBuffer<FDiscoveryQueueElement>& Queue = RequestQueue.GetDiscoveryQueue();
261   Если (COTFS.GetCookPhase() == ECookPhase::BuildDependencies)
263     Вызывает UE_LOGF(LogCook, Warning, "Package was added to the runtime discovery queue after starting BuildDependencies phase." "\n\tPackage: %ls", *PackageData.GetPackageName().ToString())
266     Объявляет — constexpr int32 MaxCount = 5;
267     Объявляет — static int32 Count = 0;
268     Если (Count++ < MaxCount)
270       Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
273   Вызывает Queue.Add(FDiscoveryQueueElement{ &PackageData, MoveTemp(InInstigator), MoveTemp(ReachablePlatforms), InUrgency })
275 Иначе
280   Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> BufferPlatforms;
281   Объявляет — TConstArrayView<const ITargetPlatform*> PlatformArray = ReachablePlatforms.GetPlatforms(COTFS, &InInstigator, TConstArrayView<const ITargetPlatform*>(), EReachability::Build, BufferPlatforms);
284   Объявляет — bool bHasNewPlatforms = !PackageData.HasAllCommittedPlatforms(PlatformArray);
285   Если (bHasNewPlatforms)
287     Вызывает AddReachablePlatformsInternal(PackageData, EReachability::Build, PlatformArray, MoveTemp(InInstigator))
291     Если (COTFS.GetCookPhase() == ECookPhase::BuildDependencies)
293       Объявляет — TRingBuffer<FPackageData*>& Queue = RequestQueue.GetBuildDependencyDiscoveryQueue();
294       Вызывает Queue.Add(&PackageData)
```

<a id="sym-1120293"></a>

## UE::Cook::FPackageData::SetUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 300 · function

```
void UE::Cook::FPackageData::SetUrgency(EUrgency NewUrgency,ESendFlags SendFlags,bool bAllowUrgencyInIdle)
```

AST · строки 300–320

```
302 Если (GetUrgency() == NewUrgency)
304   Завершает вызов без значения
309 Вызывает check(bAllowUrgencyInIdle || IsInProgress() || NewUrgency == EUrgency::Normal)
311 Вызывает check(SendFlags == ESendFlags::QueueAddAndRemove || SendFlags == ESendFlags::QueueNone)
313 Объявляет — EUrgency OldUrgency = GetUrgency();
314 Записывает в Urgency значение static_cast<uint32>(NewUrgency)
315 Если (SendFlags == ESendFlags::QueueAddAndRemove)
317   Вызывает UpdateContainerUrgency(OldUrgency, NewUrgency)
319 Вызывает PackageDatas.GetMonitor().OnUrgencyChanged(*this, OldUrgency, NewUrgency)
```

<a id="sym-1120294"></a>

## UE::Cook::FPackageData::SetIsCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 322 · function

```
void UE::Cook::FPackageData::SetIsCookLast(bool bValue)
```

AST · строки 322–330

```
324 Объявляет — bool bWasCookLast = GetIsCookLast();
325 Если (bWasCookLast != bValue)
327   Записывает в bIsCookLast значение static_cast<uint32>(bValue)
328   Вызывает PackageDatas.GetMonitor().OnCookLastChanged(*this)
```

<a id="sym-1120295"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 332 · function

```
void UE::Cook::FPackageData::SetInstigator(FRequestCluster & Cluster,EReachability InReachability,FInstigator && InInstigator)
```

AST · строки 332–335

```
334 Вызывает SetInstigatorInternal(InReachability, MoveTemp(InInstigator))
```

<a id="sym-1120296"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 337 · function

```
void UE::Cook::FPackageData::SetInstigator(FCookWorkerClient & Client,EReachability InReachability,FInstigator && InInstigator)
```

AST · строки 337–340

```
339 Вызывает SetInstigatorInternal(InReachability, MoveTemp(InInstigator))
```

<a id="sym-1120297"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 342 · function

```
void UE::Cook::FPackageData::SetInstigator(FGenerationHelper & InHelper,EReachability InReachability,FInstigator && InInstigator)
```

AST · строки 342–345

```
344 Вызывает SetInstigatorInternal(InReachability, MoveTemp(InInstigator))
```

<a id="sym-1120298"></a>

## UE::Cook::FPackageData::SetInstigatorInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 347 · function

```
void UE::Cook::FPackageData::SetInstigatorInternal(EReachability InReachability,FInstigator && InInstigator)
```

AST · строки 347–354

```
349 Если ((InReachability == EReachability::Runtime && this->Instigator.Category == EInstigator::NotYetRequested) || (InReachability == EReachability::Build && this->BuildInstigator.Category == EInstigator::NotYetRequested))
352   Вызывает OnPackageDataFirstMarkedReachable(InReachability, MoveTemp(InInstigator))
```

<a id="sym-1120299"></a>

## UE::Cook::FPackageData::ClearInProgressData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 356 · function

```
void UE::Cook::FPackageData::ClearInProgressData(EStateChangeReason StateChangeReason)
```

AST · строки 356–379

```
358 Вызывает SetUrgency(EUrgency::Normal, ESendFlags::QueueNone)
359 Записывает в CompletionCallback значение FCompletionCallback()
360 Если (GenerationHelper)
365   Объявляет — TRefCountPtr<FGenerationHelper> KeepReferenced = GenerationHelper;
370   Вызывает GenerationHelper->ClearKeepForGeneratorSaveAllPlatforms()
372 Вызывает SetParentGenerationHelper(nullptr, StateChangeReason)
375 Если (HasAllCommittedPlatforms(PackageDatas.GetCookOnTheFlyServer().PlatformManager->GetSessionPlatforms()))
377   Вызывает ClearLogMessages()
```

<a id="sym-1120300"></a>

## UE::Cook::FPackageData::SetPlatformsCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 381 · function

```
void UE::Cook::FPackageData::SetPlatformsCooked(const TConstArrayView<const ITargetPlatform * > TargetPlatforms,const TConstArrayView<ECookResult> Result,const bool bInWasCookedThisSession)
```

AST · строки 381–391

```
386 Вызывает check(TargetPlatforms.Num() == Result.Num())
387 Цикл — for (int32 n = 0; n < TargetPlatforms.Num(); ++n)
389   Вызывает SetPlatformCooked(TargetPlatforms[n], Result[n], bInWasCookedThisSession)
```

<a id="sym-1120301"></a>

## UE::Cook::FPackageData::SetPlatformsCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 393 · function

```
void UE::Cook::FPackageData::SetPlatformsCooked(const TConstArrayView<const ITargetPlatform * > TargetPlatforms,ECookResult Result,const bool bInWasCookedThisSession)
```

AST · строки 393–402

```
398 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
400   Вызывает SetPlatformCooked(TargetPlatform, Result, bInWasCookedThisSession)
```

<a id="sym-1120302"></a>

## UE::Cook::FPackageData::SetPlatformCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 404 · function

```
void UE::Cook::FPackageData::SetPlatformCooked(const ITargetPlatform * TargetPlatform,ECookResult CookResult,const bool bInWasCookedThisSession)
```

AST · строки 404–452

```
409 Вызывает check(TargetPlatform != nullptr)
410 Обновляет bWasCookedThisSession операцией |= с bInWasCookedThisSession && (CookResult == ECookResult::Succeeded)
412 Объявляет — bool bNewCookAttemptedValue = (CookResult != ECookResult::NotAttempted);
413 Объявляет — bool bModifiedCookAttempted = false;
414 Объявляет — bool bHasAnyOtherCookAttempted = false;
415 Объявляет — bool bExists = false;
416 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
418   Если (Pair.Key == TargetPlatform)
420     Записывает в bExists значение true
421     Записывает в bModifiedCookAttempted значение bModifiedCookAttempted | (Pair.Value.IsCookAttempted() != bNewCookAttemptedValue)
422     Вызывает Pair.Value.SetCookResults(CookResult)
424     Вызывает Pair.Value.SetSaveTimedOut(false)
426   Иначе
428     Записывает в bHasAnyOtherCookAttempted значение bHasAnyOtherCookAttempted | Pair.Value.IsCookAttempted()
432 Если (!bExists && bNewCookAttemptedValue)
434   Объявляет — FPackagePlatformData& Value = PlatformDatas.FindOrAdd(TargetPlatform);
435   Вызывает Value.SetCookResults(CookResult)
436   Вызывает Value.SetSaveTimedOut(false)
437   Записывает в bModifiedCookAttempted значение true
440 Если (bModifiedCookAttempted && !bHasAnyOtherCookAttempted)
442   Если (bNewCookAttemptedValue)
444     Вызывает PackageDatas.GetMonitor().OnFirstCookedPlatformAdded(*this, CookResult)
446   Иначе
448     Записывает в bWasCookedThisSession значение false
449     Вызывает PackageDatas.GetMonitor().OnLastCookedPlatformRemoved(*this)
```

<a id="sym-1120303"></a>

## UE::Cook::FPackageData::SetPlatformCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 454 · function

```
void UE::Cook::FPackageData::SetPlatformCommitted(const ITargetPlatform * TargetPlatform)
```

AST · строки 454–459

```
456 Вызывает check(TargetPlatform != nullptr)
457 Объявляет — FPackagePlatformData& Value = PlatformDatas.FindOrAdd(TargetPlatform);
458 Вызывает Value.SetCommitted(true)
```

<a id="sym-1120304"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 461 · function

```
void UE::Cook::FPackageData::ClearCookResults(const TConstArrayView<const ITargetPlatform * > TargetPlatforms)
```

AST · строки 461–467

```
463 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
465   Вызывает ClearCookResults(TargetPlatform)
```

<a id="sym-1120305"></a>

## UE::Cook::FPackageData::ResetReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 469 · function

```
void UE::Cook::FPackageData::ResetReachable(EReachability InReachability)
```

AST · строки 469–475

```
471 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
473   Вызывает Pair.Value.ResetReachable(InReachability)
```

<a id="sym-1120306"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 477 · function

```
void UE::Cook::FPackageData::ClearCookResults()
```

AST · строки 477–495

```
479 Объявляет — bool bModifiedCookAttempted = false;
480 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
482   Записывает в bModifiedCookAttempted значение bModifiedCookAttempted | Pair.Value.IsCookAttempted()
483   Вызывает Pair.Value.SetCookResults(ECookResult::NotAttempted)
484   Вызывает Pair.Value.SetCommitted(false)
485   Вызывает Pair.Value.SetSaveTimedOut(false)
487 Если (bModifiedCookAttempted)
489   Записывает в bWasCookedThisSession значение false
490   Вызывает PackageDatas.GetMonitor().OnLastCookedPlatformRemoved(*this)
492 Вызывает SetSuppressCookReason(ESuppressCookReason::NotSuppressed)
493 Записывает в bHasReplayedLogMessages значение false
494 Записывает в bHasBeenLoadedForCooking значение false
```

<a id="sym-1120307"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 497 · function

```
void UE::Cook::FPackageData::ClearCookResults(const ITargetPlatform * TargetPlatform)
```

AST · строки 497–522

```
499 Объявляет — bool bHasAnyOthers = false;
500 Объявляет — bool bModifiedCookAttempted = false;
501 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
503   Если (Pair.Key == TargetPlatform)
505     Записывает в bModifiedCookAttempted значение bModifiedCookAttempted | Pair.Value.IsCookAttempted()
506     Вызывает Pair.Value.SetCookResults(ECookResult::NotAttempted)
507     Вызывает Pair.Value.SetCommitted(false)
508     Вызывает Pair.Value.SetSaveTimedOut(false)
510   Иначе
512     Записывает в bHasAnyOthers значение bHasAnyOthers | Pair.Value.IsCookAttempted()
515 Если (bModifiedCookAttempted && !bHasAnyOthers)
517   Записывает в bWasCookedThisSession значение false
518   Вызывает PackageDatas.GetMonitor().OnLastCookedPlatformRemoved(*this)
519   Записывает в bHasReplayedLogMessages значение false
520   Записывает в bHasBeenLoadedForCooking значение false
```

<a id="sym-1120308"></a>

## UE::Cook::FPackageData::GetPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 525 · function

```
const TSortedMap<const ITargetPlatform *,FPackagePlatformData,TInlineAllocator<1>> & UE::Cook::FPackageData::GetPlatformDatas() const
```

AST · строки 525–528

```
527 Возвращает PlatformDatas
```

<a id="sym-1120309"></a>

## UE::Cook::FPackageData::GetPlatformDatasConstKeysMutableValues

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 531 · function

```
TSortedMap<const ITargetPlatform *,FPackagePlatformData,TInlineAllocator<1>> & UE::Cook::FPackageData::GetPlatformDatasConstKeysMutableValues()
```

AST · строки 531–534

```
533 Возвращает PlatformDatas
```

<a id="sym-1120310"></a>

## UE::Cook::FPackageData::FindOrAddPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 536 · function

```
FPackagePlatformData & UE::Cook::FPackageData::FindOrAddPlatformData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 536–540

```
538 Вызывает check(TargetPlatform != nullptr)
539 Возвращает PlatformDatas.FindOrAdd(TargetPlatform)
```

<a id="sym-1120311"></a>

## UE::Cook::FPackageData::FindPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 542 · function

```
FPackagePlatformData * UE::Cook::FPackageData::FindPlatformData(const ITargetPlatform * TargetPlatform)
```

Возвращает результат PlatformDatas.Find с аргументами TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает PlatformDatas.Find(TargetPlatform)
```

<a id="sym-1120312"></a>

## UE::Cook::FPackageData::FindPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 547 · function

```
const FPackagePlatformData * UE::Cook::FPackageData::FindPlatformData(const ITargetPlatform * TargetPlatform) const
```

Возвращает результат PlatformDatas.Find с аргументами TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает PlatformDatas.Find(TargetPlatform)
```

<a id="sym-1120313"></a>

## UE::Cook::FPackageData::HasAnyCookedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 552 · function

```
bool UE::Cook::FPackageData::HasAnyCookedPlatform() const
```

AST · строки 552–559

```
554 Возвращает Algo::AnyOf(PlatformDatas, [](const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair) { return Pair.Key != CookerLoadingPlatformKey && Pair.Value.IsCookAttempted(); })
```

<a id="sym-1120314"></a>

## UE::Cook::FPackageData::HasAnyCookedPlatform::__anon7f3144f90102

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 556 · function

```
UE::Cook::FPackageData::HasAnyCookedPlatform::__anon7f3144f90102(const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — []
557 Возвращает Pair.Key != CookerLoadingPlatformKey && Pair.Value.IsCookAttempted()
```

<a id="sym-1120315"></a>

## UE::Cook::FPackageData::HasAnyCommittedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 561 · function

```
bool UE::Cook::FPackageData::HasAnyCommittedPlatforms() const
```

AST · строки 561–568

```
563 Возвращает Algo::AnyOf(PlatformDatas, [](const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair) { return Pair.Key != CookerLoadingPlatformKey && Pair.Value.IsCommitted(); })
```

<a id="sym-1120316"></a>

## UE::Cook::FPackageData::HasAnyCommittedPlatforms::__anon7f3144f90202

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 565 · function

```
UE::Cook::FPackageData::HasAnyCommittedPlatforms::__anon7f3144f90202(const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает Pair.Key != CookerLoadingPlatformKey && Pair.Value.IsCommitted()
```

<a id="sym-1120317"></a>

## UE::Cook::FPackageData::HasAnyCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 570 · function

```
bool UE::Cook::FPackageData::HasAnyCookedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms,bool bIncludeFailed) const
```

AST · строки 570–586

```
573 Если (PlatformDatas.Num() == 0)
575   Возвращает false
578 Перебор — for (const ITargetPlatform* QueryPlatform : Platforms)
580   Если (HasCookedPlatform(QueryPlatform, bIncludeFailed))
582     Возвращает true
585 Возвращает false
```

<a id="sym-1120318"></a>

## UE::Cook::FPackageData::HasAllCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 588 · function

```
bool UE::Cook::FPackageData::HasAllCookedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms,bool bIncludeFailed) const
```

AST · строки 588–608

```
591 Если (Platforms.Num() == 0)
593   Возвращает true
595 Если (PlatformDatas.Num() == 0)
597   Возвращает false
600 Перебор — for (const ITargetPlatform* QueryPlatform : Platforms)
602   Если (!HasCookedPlatform(QueryPlatform, bIncludeFailed))
604     Возвращает false
607 Возвращает true
```

<a id="sym-1120319"></a>

## UE::Cook::FPackageData::HasCookedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 610 · function

```
bool UE::Cook::FPackageData::HasCookedPlatform(const ITargetPlatform * Platform,bool bIncludeFailed) const
```

AST · строки 610–614

```
612 Объявляет — ECookResult Result = GetCookResults(Platform);
613 Возвращает (Result == ECookResult::Succeeded) | ((Result != ECookResult::NotAttempted) & (bIncludeFailed != 0))
```

<a id="sym-1120320"></a>

## UE::Cook::FPackageData::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 616 · function

```
ECookResult UE::Cook::FPackageData::GetCookResults(const ITargetPlatform * Platform) const
```

AST · строки 616–624

```
618 Объявляет — const FPackagePlatformData* PlatformData = PlatformDatas.Find(Platform);
619 Если (PlatformData)
621   Возвращает PlatformData->GetCookResults()
623 Возвращает ECookResult::NotAttempted
```

<a id="sym-1120321"></a>

## UE::Cook::FPackageData::HasAllCommittedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 626 · function

```
bool UE::Cook::FPackageData::HasAllCommittedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms) const
```

AST · строки 626–645

```
628 Если (Platforms.Num() == 0)
630   Возвращает true
632 Если (PlatformDatas.Num() == 0)
634   Возвращает false
637 Перебор — for (const ITargetPlatform* QueryPlatform : Platforms)
639   Если (!HasCommittedPlatform(QueryPlatform))
641     Возвращает false
644 Возвращает true
```

<a id="sym-1120322"></a>

## UE::Cook::FPackageData::HasCommittedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 647 · function

```
bool UE::Cook::FPackageData::HasCommittedPlatform(const ITargetPlatform * Platform) const
```

AST · строки 647–655

```
649 Объявляет — const FPackagePlatformData* PlatformData = PlatformDatas.Find(Platform);
650 Если (PlatformData)
652   Возвращает PlatformData->IsCommitted()
654 Возвращает false
```

<a id="sym-1120323"></a>

## UE::Cook::FPackageData::GetPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 657 · function

```
UPackage * UE::Cook::FPackageData::GetPackage() const
```

Возвращает результат Package.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает Package.Get()
```

<a id="sym-1120324"></a>

## UE::Cook::FPackageData::SetPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 662 · function

```
void UE::Cook::FPackageData::SetPackage(UPackage * InPackage)
```

Выполняет присваивание Package из InPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 662–665

```
664 Записывает в Package значение InPackage
```

<a id="sym-1120325"></a>

## UE::Cook::FPackageData::GetState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 667 · function

```
EPackageState UE::Cook::FPackageData::GetState() const
```

AST · строки 667–670

```
669 Возвращает static_cast<EPackageState>(State)
```

<a id="sym-1120326"></a>

## UE::Cook::FStateProperties::FStateProperties

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 676 · function

```
UE::Cook::FStateProperties::FStateProperties(EPackageState InState)
```

AST · строки 676–707

```
678 Выбор ветви — switch (InState)
680   Ветка EPackageState::Idle
681     Записывает в Properties значение EPackageStateProperty::None
682     Выходит из ближайшего цикла или switch — break;
683   Ветка EPackageState::Request
684     Записывает в Properties значение EPackageStateProperty::InProgress
685     Выходит из ближайшего цикла или switch — break;
686   Ветка EPackageState::AssignedToWorker
687     Записывает в Properties значение EPackageStateProperty::InProgress | EPackageStateProperty::AssignedToWorkerProperty
688     Выходит из ближайшего цикла или switch — break;
689   Ветка EPackageState::Load
690     Записывает в Properties значение EPackageStateProperty::InProgress
691     Выходит из ближайшего цикла или switch — break;
692   Ветка EPackageState::SaveActive
693     Записывает в Properties значение EPackageStateProperty::InProgress | EPackageStateProperty::Saving
694     Выходит из ближайшего цикла или switch — break;
695   Ветка EPackageState::SaveStalledRetracted
696     Записывает в Properties значение EPackageStateProperty::InProgress | EPackageStateProperty::Saving
697     Выходит из ближайшего цикла или switch — break;
698   Ветка EPackageState::SaveStalledAssignedToWorker
699     Записывает в Properties значение EPackageStateProperty::InProgress | EPackageStateProperty::Saving | EPackageStateProperty::AssignedToWorkerProperty
701     Выходит из ближайшего цикла или switch — break;
702   Ветка default
703     Вызывает check(false)
704     Записывает в Properties значение EPackageStateProperty::None
705     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1120327"></a>

## UE::Cook::FPackageData::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 710 · function

```
void UE::Cook::FPackageData::SendToState(EPackageState NextState,ESendFlags SendFlags,EStateChangeReason ReleaseSaveReason)
```

AST · строки 710–919

```
712 Объявляет — EPackageState OldState = GetState();
713 Выбор ветви — switch (OldState)
715   Ветка EPackageState::Idle
716     Вызывает OnExitIdle()
717     Выходит из ближайшего цикла или switch — break;
718   Ветка EPackageState::Request
719     Если (!!(SendFlags & ESendFlags::QueueRemove))
721       Вызывает ensure(PackageDatas.GetRequestQueue().Remove(this) == 1)
723     Вызывает OnExitRequest()
724     Выходит из ближайшего цикла или switch — break;
725   Ветка EPackageState::AssignedToWorker
726     Если (!!(SendFlags & ESendFlags::QueueRemove))
728       Вызывает ensure(PackageDatas.GetAssignedToWorkerSet().Remove(this) == 1)
730     Вызывает OnExitAssignedToWorker()
731     Выходит из ближайшего цикла или switch — break;
732   Ветка EPackageState::Load
733     Если (!!(SendFlags & ESendFlags::QueueRemove))
735       Вызывает ensure(PackageDatas.GetLoadQueue().Remove(this) == 1)
737     Вызывает OnExitLoad()
738     Выходит из ближайшего цикла или switch — break;
739   Ветка EPackageState::SaveActive
740     Если (!!(SendFlags & ESendFlags::QueueRemove))
742       Вызывает ensure(PackageDatas.GetSaveQueue().Remove(this) == 1)
744     Вызывает OnExitSaveActive()
745     Выходит из ближайшего цикла или switch — break;
746   Ветка EPackageState::SaveStalledRetracted
747     Если (!!(SendFlags & ESendFlags::QueueRemove))
749       Вызывает ensure(PackageDatas.GetSaveStalledSet().Remove(this) == 1)
751     Вызывает OnExitSaveStalledRetracted()
752     Выходит из ближайшего цикла или switch — break;
753   Ветка EPackageState::SaveStalledAssignedToWorker
754     Если (!!(SendFlags & ESendFlags::QueueRemove))
756       Вызывает ensure(PackageDatas.GetSaveStalledSet().Remove(this) == 1)
758     Вызывает OnExitSaveStalledAssignedToWorker()
759     Выходит из ближайшего цикла или switch — break;
760   Ветка default
761     Вызывает check(false)
762     Выходит из ближайшего цикла или switch — break;
765 Объявляет — FStateProperties OldProperties(OldState);
766 Объявляет — FStateProperties NewProperties(NextState);
770 Цикл — for (EPackageStateProperty Iterator = EPackageStateProperty::Max; Iterator >= EPackageStateProperty::Min; Iterator = static_cast<EPackageStateProperty>(static_cast<uint32>(Iterator) >> 1))
774   Если (((OldProperties.Properties & Iterator) != EPackageStateProperty::None) & ((NewProperties.Properties & Iterator) == EPackageStateProperty::None))
777     Выбор ветви — switch (Iterator)
779       Ветка EPackageStateProperty::InProgress
780         Вызывает OnExitInProgress(ReleaseSaveReason)
781         Выходит из ближайшего цикла или switch — break;
782       Ветка EPackageStateProperty::Saving
783         Вызывает OnExitSaving(ReleaseSaveReason, NextState)
784         Выходит из ближайшего цикла или switch — break;
785       Ветка EPackageStateProperty::AssignedToWorkerProperty
786         Вызывает OnExitAssignedToWorkerProperty()
787         Выходит из ближайшего цикла или switch — break;
788       Ветка default
789         Вызывает check(false)
790         Выходит из ближайшего цикла или switch — break;
794 Цикл — for (EPackageStateProperty Iterator = EPackageStateProperty::Min; Iterator <= EPackageStateProperty::Max; Iterator = static_cast<EPackageStateProperty>(static_cast<uint32>(Iterator) << 1))
798   Если (((OldProperties.Properties & Iterator) == EPackageStateProperty::None) & ((NewProperties.Properties & Iterator) != EPackageStateProperty::None))
801     Выбор ветви — switch (Iterator)
803       Ветка EPackageStateProperty::InProgress
804         Вызывает OnEnterInProgress()
805         Выходит из ближайшего цикла или switch — break;
806       Ветка EPackageStateProperty::Saving
807         Вызывает OnEnterSaving()
808         Выходит из ближайшего цикла или switch — break;
809       Ветка EPackageStateProperty::AssignedToWorkerProperty
810         Вызывает OnEnterAssignedToWorkerProperty()
811         Выходит из ближайшего цикла или switch — break;
812       Ветка default
813         Вызывает check(false)
814         Выходит из ближайшего цикла или switch — break;
819 Если (NextState != EPackageState::Idle && NextState != EPackageState::Request)
824   Объявляет — int32 NumNeedCommitPlatforms = 0;
825   Объявляет — ECookPhase CookPhase = PackageDatas.GetCookOnTheFlyServer().GetCookPhase();
826   Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& PlatformPair : GetPlatformDatas())
828     Если (PlatformPair.Key == CookerLoadingPlatformKey)
830       Переходит к следующей итерации — continue;
832     Если (PlatformPair.Value.NeedsCommit(PlatformPair.Key, CookPhase))
834       Операция — ++NumNeedCommitPlatforms
837   Если (NumNeedCommitPlatforms == 0)
839     Объявляет — TStringBuilder<256> PlatformDataText;
840     Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& PlatformPair : GetPlatformDatas())
842       Вызывает PlatformDataText.Appendf(TEXT("{ %s: Reachable=%s, Committed=%s }, "), PlatformPair.Key == CookerLoadingPlatformKey ? TEXT("CookerLoadingPlatform") : *PlatformPair.Key->PlatformName(), PlatformPair.Value.IsReachable(CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build) ? TEXT("true") : TEXT("false"), PlatformPair.Value.IsCommitted() ? TEXT("true") : TEXT("false"))
848     Вызывает UE_LOGF(LogCook, Warning, "InternalCookerError: Package %ls is entering InProgress state %ls, but already has no platforms needing commit. CookPhase = %ls. [ %ls ]", *GetPackageName().ToString(), LexToString(NextState), LexToString(CookPhase), *PlatformDataText)
851     Вызывает UE_CALL_ONCE([]() { FDebug::DumpStackTraceToLog(ELogVerbosity::Display); })
858 Вызывает SetState(NextState)
859 Выбор ветви — switch (NextState)
861   Ветка EPackageState::Idle
862     Вызывает OnEnterIdle()
863     Выходит из ближайшего цикла или switch — break;
864   Ветка EPackageState::Request
865     Вызывает OnEnterRequest()
866     Если (((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone))
868       Вызывает PackageDatas.GetRequestQueue().AddRequest(this)
870     Выходит из ближайшего цикла или switch — break;
871   Ветка EPackageState::AssignedToWorker
872     Вызывает OnEnterAssignedToWorker()
873     Если (((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone))
875       Вызывает PackageDatas.GetAssignedToWorkerSet().Add(this)
877     Выходит из ближайшего цикла или switch — break;
878   Ветка EPackageState::Load
879     Вызывает OnEnterLoad()
880     Если ((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone)
882       Вызывает PackageDatas.GetLoadQueue().Add(this)
884     Выходит из ближайшего цикла или switch — break;
885   Ветка EPackageState::SaveActive
886     Вызывает OnEnterSaveActive()
887     Если (((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone))
889       Если (GetUrgency() > EUrgency::Normal)
891         Вызывает PackageDatas.GetSaveQueue().AddFront(this)
893       Иначе
895         Вызывает PackageDatas.GetSaveQueue().Add(this)
898     Выходит из ближайшего цикла или switch — break;
899   Ветка EPackageState::SaveStalledRetracted
900     Вызывает OnEnterSaveStalledRetracted()
901     Если (((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone))
903       Вызывает PackageDatas.GetSaveStalledSet().Add(this)
905     Выходит из ближайшего цикла или switch — break;
906   Ветка EPackageState::SaveStalledAssignedToWorker
907     Вызывает OnEnterSaveStalledAssignedToWorker()
908     Если (((SendFlags & ESendFlags::QueueAdd) != ESendFlags::QueueNone))
910       Вызывает PackageDatas.GetSaveStalledSet().Add(this)
912     Выходит из ближайшего цикла или switch — break;
913   Ветка default
914     Вызывает check(false)
915     Выходит из ближайшего цикла или switch — break;
918 Вызывает PackageDatas.GetMonitor().OnStateChanged(*this, OldState)
```

<a id="sym-1120328"></a>

## UE::Cook::FPackageData::SendToState::__anon7f3144f90302

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 852 · function

```
UE::Cook::FPackageData::SendToState::__anon7f3144f90302()
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — []
853 Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
```

<a id="sym-1120329"></a>

## UE::Cook::FPackageData::UpdateContainerUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 921 · function

```
void UE::Cook::FPackageData::UpdateContainerUrgency(EUrgency OldUrgency,EUrgency NewUrgency)
```

AST · строки 921–964

```
923 Выбор ветви — switch (GetState())
925   Ветка EPackageState::Idle
927     Выходит из ближайшего цикла или switch — break;
928   Ветка EPackageState::Request
929     Вызывает PackageDatas.GetRequestQueue().UpdateUrgency(this, OldUrgency, NewUrgency)
930     Выходит из ближайшего цикла или switch — break;
931   Ветка EPackageState::AssignedToWorker
933     Выходит из ближайшего цикла или switch — break;
934   Ветка EPackageState::Load
935     Вызывает PackageDatas.GetLoadQueue().UpdateUrgency(this, OldUrgency, NewUrgency)
936     Выходит из ближайшего цикла или switch — break;
937   Ветка EPackageState::SaveActive
938     Если (NewUrgency > EUrgency::Normal)
940       Объявляет — FPackageDataQueue& Queue = PackageDatas.GetSaveQueue();
941       Если (Queue.Remove(this) > 0)
943         Вызывает Queue.AddFront(this)
946     Выходит из ближайшего цикла или switch — break;
947   Ветка EPackageState::SaveStalledRetracted
949     Выходит из ближайшего цикла или switch — break;
950   Ветка EPackageState::SaveStalledAssignedToWorker
952     Выходит из ближайшего цикла или switch — break;
953   Ветка default
954     Вызывает check(false)
955     Выходит из ближайшего цикла или switch — break;
960 Если (GetState() != EPackageState::Load && GetPackagePreloader())
962   Вызывает PackageDatas.GetLoadQueue().UpdateUrgency(this, OldUrgency, NewUrgency)
```

<a id="sym-1120330"></a>

## UE::Cook::FPackageData::Stall

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 966 · function

```
void UE::Cook::FPackageData::Stall(EPackageState TargetState,ESendFlags SendFlags)
```

AST · строки 966–982

```
968 Выбор ветви — switch (TargetState)
970   Ветка EPackageState::SaveStalledAssignedToWorker
971   Ветка EPackageState::SaveStalledRetracted
972     Если (GetState() != EPackageState::SaveActive)
974       Завершает вызов без значения
976     Выходит из ближайшего цикла или switch — break;
977   Ветка default
978     Завершает вызов без значения
981 Вызывает SendToState(TargetState, SendFlags, EStateChangeReason::Retraction)
```

<a id="sym-1120331"></a>

## UE::Cook::FPackageData::UnStall

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 984 · function

```
void UE::Cook::FPackageData::UnStall(ESendFlags SendFlags)
```

AST · строки 984–1001

```
986 Объявляет — EPackageState TargetState = EPackageState::Idle;
988 Выбор ветви — switch (GetState())
990   Ветка EPackageState::SaveStalledAssignedToWorker
991   Ветка EPackageState::SaveStalledRetracted
992     Записывает в TargetState значение EPackageState::SaveActive
993     Выходит из ближайшего цикла или switch — break;
994   Ветка default
995     Завершает вызов без значения
998 Вызывает UE_LOGF(LogCook, Display, "Unstalling package %ls; it will resume saving from the point at which it was retracted.", *WriteToString<256>(GetPackageName()))
1000 Вызывает SendToState(TargetState, SendFlags, EStateChangeReason::Retraction)
```

<a id="sym-1120332"></a>

## UE::Cook::FPackageData::IsStalled

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1003 · function

```
bool UE::Cook::FPackageData::IsStalled() const
```

AST · строки 1003–1013

```
1005 Выбор ветви — switch (GetState())
1007   Ветка EPackageState::SaveStalledAssignedToWorker
1008   Ветка EPackageState::SaveStalledRetracted
1009     Возвращает true
1010   Ветка default
1011     Возвращает false
```

<a id="sym-1120333"></a>

## UE::Cook::FPackageData::CheckInContainer

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1015 · function

```
void UE::Cook::FPackageData::CheckInContainer() const
```

AST · строки 1015–1045

```
1017 Выбор ветви — switch (GetState())
1019   Ветка EPackageState::Idle
1020     Выходит из ближайшего цикла или switch — break;
1021   Ветка EPackageState::Request
1022     Вызывает check(PackageDatas.GetRequestQueue().Contains(this))
1023     Выходит из ближайшего цикла или switch — break;
1024   Ветка EPackageState::AssignedToWorker
1025     Вызывает check(PackageDatas.GetAssignedToWorkerSet().Contains(this))
1026     Выходит из ближайшего цикла или switch — break;
1027   Ветка EPackageState::Load
1028     Вызывает check(PackageDatas.GetLoadQueue().Contains(this))
1029     Выходит из ближайшего цикла или switch — break;
1030   Ветка EPackageState::SaveActive
1032     Вызывает check(PackageDatas.GetSaveQueue().Num() && (PackageDatas.GetSaveQueue().Last() == this || Algo::Find(PackageDatas.GetSaveQueue(), this)))
1034     Выходит из ближайшего цикла или switch — break;
1035   Ветка EPackageState::SaveStalledRetracted
1036     Вызывает check(PackageDatas.GetSaveStalledSet().Contains(this))
1037     Выходит из ближайшего цикла или switch — break;
1038   Ветка EPackageState::SaveStalledAssignedToWorker
1039     Вызывает check(PackageDatas.GetSaveStalledSet().Contains(this))
1040     Выходит из ближайшего цикла или switch — break;
1041   Ветка default
1042     Вызывает check(false)
1043     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1120334"></a>

## UE::Cook::FPackageData::IsInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1047 · function

```
bool UE::Cook::FPackageData::IsInProgress() const
```

Возвращает результат IsInStateProperty с аргументами EPackageStateProperty::InProgress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает IsInStateProperty(EPackageStateProperty::InProgress)
```

<a id="sym-1120335"></a>

## UE::Cook::FPackageData::IsInStateProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1052 · function

```
bool UE::Cook::FPackageData::IsInStateProperty(EPackageStateProperty Property) const
```

AST · строки 1052–1055

```
1054 Возвращает (FStateProperties(GetState()).Properties & Property) != EPackageStateProperty::None
```

<a id="sym-1120336"></a>

## UE::Cook::FPackageData::OnEnterIdle

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1057 · function

```
void UE::Cook::FPackageData::OnEnterIdle()
```

AST · строки 1057–1060

```
1058 Пустое тело функции.
```

<a id="sym-1120337"></a>

## UE::Cook::FPackageData::OnExitIdle

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1062 · function

```
void UE::Cook::FPackageData::OnExitIdle()
```

AST · строки 1062–1064

```
1063 Пустое тело функции.
```

<a id="sym-1120338"></a>

## UE::Cook::FPackageData::OnEnterRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1066 · function

```
void UE::Cook::FPackageData::OnEnterRequest()
```

AST · строки 1066–1068

```
1067 Пустое тело функции.
```

<a id="sym-1120339"></a>

## UE::Cook::FPackageData::OnExitRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1070 · function

```
void UE::Cook::FPackageData::OnExitRequest()
```

AST · строки 1070–1072

```
1071 Пустое тело функции.
```

<a id="sym-1120340"></a>

## UE::Cook::FPackageData::OnEnterAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1074 · function

```
void UE::Cook::FPackageData::OnEnterAssignedToWorker()
```

AST · строки 1074–1086

```
1076 Если (IsGenerated())
1084   Вызывает SetParentGenerationHelper(nullptr, EStateChangeReason::Retraction)
```

<a id="sym-1120341"></a>

## UE::Cook::FPackageData::SetWorkerAssignment

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1088 · function

```
void UE::Cook::FPackageData::SetWorkerAssignment(FWorkerId InWorkerAssignment,ESendFlags SendFlags)
```

AST · строки 1088–1111

```
1090 Если (WorkerAssignment.IsValid())
1092   Вызывает checkf(InWorkerAssignment.IsInvalid(), TEXT("Package %s is being assigned to worker %d while it is already assigned to worker %d."), *GetPackageName().ToString(), WorkerAssignment.GetRemoteIndex(), WorkerAssignment.GetRemoteIndex())
1095   Если (EnumHasAnyFlags(SendFlags, ESendFlags::QueueRemove))
1097     Вызывает PackageDatas.GetCookOnTheFlyServer().NotifyRemovedFromWorker(*this)
1099   Записывает в WorkerAssignment значение FWorkerId::Invalid()
1101 Иначе
1103   Если (InWorkerAssignment.IsValid())
1105     Вызывает checkf(IsInStateProperty(EPackageStateProperty::AssignedToWorkerProperty), TEXT("Package %s is being assigned to worker %d while in state %s, which is not an AssignedToWorker state. This is invalid."), *GetPackageName().ToString(), GetWorkerAssignment().GetRemoteIndex(), LexToString(GetState()))
1109   Записывает в WorkerAssignment значение InWorkerAssignment
```

<a id="sym-1120342"></a>

## UE::Cook::FPackageData::OnExitAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1113 · function

```
void UE::Cook::FPackageData::OnExitAssignedToWorker()
```

AST · строки 1113–1115

```
1114 Пустое тело функции.
```

<a id="sym-1120343"></a>

## UE::Cook::FPackageData::OnEnterLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1117 · function

```
void UE::Cook::FPackageData::OnEnterLoad()
```

AST · строки 1117–1122

```
1119 Объявляет — TRefCountPtr<FPackagePreloader> Local = CreatePackagePreloader();
1120 Вызывает Local->SetSelfReference()
1121 Вызывает check(PackagePreloader)
```

<a id="sym-1120344"></a>

## UE::Cook::FPackageData::OnExitLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1124 · function

```
void UE::Cook::FPackageData::OnExitLoad()
```

AST · строки 1124–1130

```
1126 Вызывает check(PackagePreloader)
1127 Вызывает PackagePreloader->OnPackageLeaveLoadState()
1128 Вызывает PackagePreloader->ClearSelfReference()
```

<a id="sym-1120345"></a>

## UE::Cook::FPackageData::OnEnterSaveActive

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1132 · function

```
void UE::Cook::FPackageData::OnEnterSaveActive()
```

AST · строки 1132–1134

```
1133 Пустое тело функции.
```

<a id="sym-1120346"></a>

## UE::Cook::FPackageData::OnExitSaveActive

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1136 · function

```
void UE::Cook::FPackageData::OnExitSaveActive()
```

AST · строки 1136–1138

```
1137 Пустое тело функции.
```

<a id="sym-1120347"></a>

## UE::Cook::FPackageData::OnEnterSaveStalledRetracted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1140 · function

```
void UE::Cook::FPackageData::OnEnterSaveStalledRetracted()
```

AST · строки 1140–1142

```
1141 Пустое тело функции.
```

<a id="sym-1120348"></a>

## UE::Cook::FPackageData::OnExitSaveStalledRetracted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1144 · function

```
void UE::Cook::FPackageData::OnExitSaveStalledRetracted()
```

AST · строки 1144–1146

```
1145 Пустое тело функции.
```

<a id="sym-1120349"></a>

## UE::Cook::FPackageData::OnEnterSaveStalledAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1148 · function

```
void UE::Cook::FPackageData::OnEnterSaveStalledAssignedToWorker()
```

AST · строки 1148–1150

```
1149 Пустое тело функции.
```

<a id="sym-1120350"></a>

## UE::Cook::FPackageData::OnExitSaveStalledAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1152 · function

```
void UE::Cook::FPackageData::OnExitSaveStalledAssignedToWorker()
```

AST · строки 1152–1154

```
1153 Пустое тело функции.
```

<a id="sym-1120351"></a>

## UE::Cook::FPackageData::OnEnterInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1156 · function

```
void UE::Cook::FPackageData::OnEnterInProgress()
```

AST · строки 1156–1165

```
1158 Вызывает PackageDatas.GetMonitor().OnInProgressChanged(*this, true)
1159 Если (IsGenerated())
1163   Вызывает GetOrFindParentGenerationHelper()
```

<a id="sym-1120352"></a>

## UE::Cook::FPackageData::OnExitInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1167 · function

```
void UE::Cook::FPackageData::OnExitInProgress(EStateChangeReason StateChangeReason)
```

AST · строки 1167–1176

```
1169 Вызывает PackageDatas.GetMonitor().OnInProgressChanged(*this, false)
1170 Объявляет — UE::Cook::FCompletionCallback LocalCompletionCallback(MoveTemp(GetCompletionCallback()));
1171 Если (LocalCompletionCallback)
1173   Вызывает LocalCompletionCallback(this)
1175 Вызывает ClearInProgressData(StateChangeReason)
```

<a id="sym-1120353"></a>

## UE::Cook::FPackageData::OnEnterSaving

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1178 · function

```
void UE::Cook::FPackageData::OnEnterSaving()
```

AST · строки 1178–1186

```
1180 Вызывает check(GetPackage() != nullptr && GetPackage()->IsFullyLoaded())
1181 Вызывает check(GetLoadDependencies() != nullptr)
1183 Вызывает check(!HasPrepareSaveFailed())
1184 Вызывает CheckObjectCacheEmpty()
1185 Вызывает CheckCookedPlatformDataEmpty()
```

<a id="sym-1120354"></a>

## UE::Cook::FPackageData::OnExitSaving

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1188 · function

```
void UE::Cook::FPackageData::OnExitSaving(EStateChangeReason ReleaseSaveReason,EPackageState NewState)
```

AST · строки 1188–1195

```
1190 Вызывает PackageDatas.GetCookOnTheFlyServer().ReleaseCookedPlatformData(*this, ReleaseSaveReason, NewState)
1191 Вызывает ClearObjectCache()
1192 Вызывает SetHasPrepareSaveFailed(false)
1193 Вызывает SetIsPrepareSaveRequiresGC(false)
1194 Вызывает SetPackage(nullptr)
```

<a id="sym-1120355"></a>

## UE::Cook::FPackageData::OnPackageDataFirstMarkedReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1197 · function

```
void UE::Cook::FPackageData::OnPackageDataFirstMarkedReachable(EReachability InReachability,FInstigator && InInstigator)
```

AST · строки 1197–1211

```
1199 Если (InReachability == EReachability::Runtime)
1201   Вызывает TracePackage(GetPackageName().ToUnstableInt(), GetPackageName().ToString())
1202   Записывает в Instigator значение MoveTemp(InInstigator)
1203   Вызывает PackageDatas.DebugInstigator(*this)
1204   Вызывает PackageDatas.UpdateThreadsafePackageData(*this)
1206 Иначе
1208   Вызывает check(InReachability == EReachability::Build)
1209   Записывает в BuildInstigator значение MoveTemp(InInstigator)
```

<a id="sym-1120356"></a>

## UE::Cook::FPackageData::OnEnterAssignedToWorkerProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1213 · function

```
void UE::Cook::FPackageData::OnEnterAssignedToWorkerProperty()
```

AST · строки 1213–1215

```
1214 Пустое тело функции.
```

<a id="sym-1120357"></a>

## UE::Cook::FPackageData::OnExitAssignedToWorkerProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1217 · function

```
void UE::Cook::FPackageData::OnExitAssignedToWorkerProperty()
```

AST · строки 1217–1220

```
1219 Вызывает SetWorkerAssignment(FWorkerId::Invalid())
```

<a id="sym-1120358"></a>

## UE::Cook::FPackageData::SetState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1222 · function

```
void UE::Cook::FPackageData::SetState(EPackageState NextState)
```

AST · строки 1222–1225

```
1224 Записывает в State значение static_cast<uint32>(NextState)
```

<a id="sym-1120359"></a>

## UE::Cook::FPackageData::GetCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1227 · function

```
FCompletionCallback & UE::Cook::FPackageData::GetCompletionCallback()
```

Границы Ctags · строки 1227–1230

```
1229 Возвращает CompletionCallback
```

<a id="sym-1120360"></a>

## UE::Cook::FPackageData::AddCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1232 · function

```
void UE::Cook::FPackageData::AddCompletionCallback(TConstArrayView<const ITargetPlatform * > TargetPlatforms,FCompletionCallback && InCompletionCallback)
```

AST · строки 1232–1264

```
1235 Если (!InCompletionCallback)
1237   Завершает вызов без значения
1240 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
1242   Объявляет — FPackagePlatformData* PlatformData = FindPlatformData(TargetPlatform);
1244   Вызывает check(PlatformData)
1245   Вызывает check(PlatformData->IsReachable(EReachability::Runtime))
1248   Вызывает check(IsInProgress() || PlatformData->IsCookAttempted() || !PlatformData->IsCookable())
1251 Если (IsInProgress())
1256   Вызывает check(!CompletionCallback)
1257   Записывает в CompletionCallback значение MoveTemp(InCompletionCallback)
1259 Иначе
1262   Вызывает InCompletionCallback(this)
```

<a id="sym-1120361"></a>

## UE::Cook::FPackageData::GetPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1266 · function

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackageData::GetPackagePreloader() const
```

AST · строки 1266–1269

```
1268 Возвращает TRefCountPtr<FPackagePreloader>(PackagePreloader)
```

<a id="sym-1120362"></a>

## UE::Cook::FPackageData::CreatePackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1271 · function

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackageData::CreatePackagePreloader()
```

AST · строки 1271–1280

```
1273 Если (PackagePreloader)
1275   Возвращает TRefCountPtr<FPackagePreloader>(PackagePreloader)
1277 Объявляет — TRefCountPtr<FPackagePreloader> Result(new FPackagePreloader(*this));
1278 Записывает в PackagePreloader значение Result.GetReference()
1279 Возвращает Result
```

<a id="sym-1120363"></a>

## UE::Cook::FPackageData::OnPackagePreloaderDestroyed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1282 · function

```
void UE::Cook::FPackageData::OnPackagePreloaderDestroyed(FPackagePreloader & InPackagePreloader)
```

AST · строки 1282–1286

```
1284 Вызывает check(PackagePreloader == &InPackagePreloader)
1285 Записывает в PackagePreloader значение nullptr
```

<a id="sym-1120364"></a>

## UE::Cook::FPackageData::GetLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1288 · function

```
const FBuildResultDependenciesMap * UE::Cook::FPackageData::GetLoadDependencies() const
```

Возвращает результат LoadDependencies.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает LoadDependencies.Get()
```

<a id="sym-1120365"></a>

## UE::Cook::FPackageData::CreateLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1293 · function

```
void UE::Cook::FPackageData::CreateLoadDependencies()
```

AST · строки 1293–1303

```
1295 Если (!LoadDependencies)
1297   Объявляет — UPackage* LocalPackage = Package.Get();
1298   Вызывает checkf(LocalPackage != nullptr, TEXT("CreateLoadDependencies failed for package %s because this->Package == nullptr. It can only be called after the Package has been set."), *GetPackageName().ToString())
1301   Вызывает LoadDependencies.Reset(new FBuildResultDependenciesMap(FBuildDependencySet::CollectLoadedPackage(LocalPackage)))
```

<a id="sym-1120366"></a>

## UE::Cook::FPackageData::ClearLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1305 · function

```
void UE::Cook::FPackageData::ClearLoadDependencies()
```

Передаёт управление LoadDependencies.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает LoadDependencies.Reset()
```

<a id="sym-1120367"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1310 · function

```
TArray<FCachedObjectInOuter> & UE::Cook::FPackageData::GetCachedObjectsInOuter()
```

Границы Ctags · строки 1310–1313

```
1312 Возвращает CachedObjectsInOuter
```

<a id="sym-1120368"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1315 · function

```
const TArray<FCachedObjectInOuter> & UE::Cook::FPackageData::GetCachedObjectsInOuter() const
```

Границы Ctags · строки 1315–1318

```
1317 Возвращает CachedObjectsInOuter
```

<a id="sym-1120369"></a>

## UE::Cook::FPackageData::CheckObjectCacheEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1320 · function

```
void UE::Cook::FPackageData::CheckObjectCacheEmpty() const
```

AST · строки 1320–1324

```
1322 Вызывает check(CachedObjectsInOuter.Num() == 0)
1323 Вызывает check(!GetHasSaveCache())
```

<a id="sym-1120370"></a>

## UE::Cook::FPackageData::CreateObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1326 · function

```
void UE::Cook::FPackageData::CreateObjectCache()
```

AST · строки 1326–1354

```
1328 Если (GetHasSaveCache())
1330   Завершает вызов без значения
1333 Объявляет — UPackage* LocalPackage = GetPackage();
1334 Если (LocalPackage && LocalPackage->IsFullyLoaded())
1336   Вызывает CreateObjectCache(CachedObjectsInOuter, LocalPackage)
1338   Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
1340     Объявляет — FPackagePlatformData& PlatformData = Pair.Value;
1341     Вызывает check(!PlatformData.IsRegisteredForCachedObjectsInOuter())
1342     Если (PlatformData.NeedsCooking(Pair.Key))
1344       Вызывает PlatformData.SetRegisteredForCachedObjectsInOuter(true)
1348   Вызывает SetHasSaveCache(true)
1350 Иначе
1352   Вызывает check(false)
```

<a id="sym-1120371"></a>

## UE::Cook::FPackageData::CreateObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1356 · function

```
void UE::Cook::FPackageData::CreateObjectCache(TArray<FCachedObjectInOuter> & OutBuffer,UPackage * InPackage)
```

AST · строки 1356–1371

```
1358 Объявляет — TArray<UObject*> ObjectsInOuter;
1361 Вызывает GetObjectsWithOuter(InPackage, ObjectsInOuter, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
1363 Вызывает OutBuffer.Reset(ObjectsInOuter.Num())
1364 Перебор — for (UObject* Object : ObjectsInOuter)
1366   Объявляет — FWeakObjectPtr ObjectWeakPointer(Object);
1368   Вызывает check(ObjectWeakPointer.Get())
1369   Вызывает OutBuffer.Emplace(ObjectWeakPointer)
```

<a id="sym-1120372"></a>

## UE::Cook::SetDifference

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1373 · function

```
TArray<UObject * > UE::Cook::SetDifference(TArray<UObject * > & A,TArray<UObject * > & B)
```

AST · строки 1373–1411

```
1375 Вызывает Algo::Sort(A)
1376 Вызывает Algo::Sort(B)
1377 Объявляет — int32 ANum = A.Num();
1378 Объявляет — int32 BNum = B.Num();
1379 Объявляет — UObject** AData = A.GetData();
1380 Объявляет — UObject** BData = B.GetData();
1384 Объявляет — int32 AIndex = 0;
1385 Объявляет — int32 BIndex = 0;
1386 Объявляет — TArray<UObject*> AMinusB;
1387 Цикл с условием — while (AIndex < ANum && BIndex < BNum)
1389   Если (AData[AIndex] == BData[BIndex])
1391     Операция — ++AIndex
1392     Операция — ++BIndex
1393     Переходит к следующей итерации — continue;
1395   Если (AData[AIndex] < BData[BIndex])
1397     Вызывает AMinusB.Add(AData[AIndex++])
1399   Иначе
1401     Операция — ++BIndex
1406 Цикл с условием — while (AIndex < ANum)
1408   Вызывает AMinusB.Add(AData[AIndex++])
1410 Возвращает AMinusB
```

<a id="sym-1120373"></a>

## UE::Cook::FPackageData::RefreshObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1413 · function

```
EPollStatus UE::Cook::FPackageData::RefreshObjectCache(bool & bOutFoundNewObjects)
```

AST · строки 1413–1460

```
1415 Вызывает check(Package.Get() != nullptr)
1417 Объявляет — TArray<UObject*> OldObjects;
1418 Вызывает OldObjects.Reserve(CachedObjectsInOuter.Num())
1419 Перебор — for (FCachedObjectInOuter& Object : CachedObjectsInOuter)
1421   Объявляет — UObject* ObjectPtr = Object.Object.Get();
1422   Если (ObjectPtr)
1424     Вызывает OldObjects.Add(ObjectPtr)
1427 Объявляет — TArray<UObject*> CurrentObjects;
1428 Вызывает GetObjectsWithOuter(Package.Get(), CurrentObjects, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
1436 Объявляет — TArray<UObject*> NewObjects = SetDifference(CurrentObjects, OldObjects);
1437 Записывает в bOutFoundNewObjects значение NewObjects.Num() > 0
1438 Если (bOutFoundNewObjects)
1440   Вызывает CachedObjectsInOuter.Reserve(CachedObjectsInOuter.Num() + NewObjects.Num())
1441   Перебор — for (UObject* Object : NewObjects)
1443     Объявляет — FWeakObjectPtr ObjectWeakPointer(Object);
1445     Вызывает check(ObjectWeakPointer.Get())
1446     Вызывает CachedObjectsInOuter.Emplace(MoveTemp(ObjectWeakPointer))
1451   Если (++GetNumRetriesBeginCacheOnObjects() > FPackageData::GetMaxNumRetriesBeginCacheOnObjects())
1453     Вызывает UE_LOGF(LogCook, Error, "Cooker has repeatedly tried to call BeginCacheForCookedPlatformData on all objects in the package, but keeps finding new objects.\n" "Aborting the save of the package; programmer needs to debug why objects keep getting added to the package.\n" "Package: %ls. Most recent created object: %ls.", *GetPackageName().ToString(), *NewObjects[0]->GetFullName())
1456     Возвращает EPollStatus::Error
1459 Возвращает EPollStatus::Success
```

<a id="sym-1120374"></a>

## UE::Cook::FPackageData::ClearObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1462 · function

```
void UE::Cook::FPackageData::ClearObjectCache()
```

AST · строки 1462–1473

```
1467 Вызывает CachedObjectsInOuter.Empty()
1468 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
1470   Вызывает Pair.Value.SetRegisteredForCachedObjectsInOuter(false)
1472 Вызывает SetHasSaveCache(false)
```

<a id="sym-1120375"></a>

## UE::Cook::FPackageData::GetNumPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1475 · function

```
const int32 & UE::Cook::FPackageData::GetNumPendingCookedPlatformData() const
```

Границы Ctags · строки 1475–1478

```
1477 Возвращает NumPendingCookedPlatformData
```

<a id="sym-1120376"></a>

## UE::Cook::FPackageData::GetNumPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1480 · function

```
int32 & UE::Cook::FPackageData::GetNumPendingCookedPlatformData()
```

Границы Ctags · строки 1480–1483

```
1482 Возвращает NumPendingCookedPlatformData
```

<a id="sym-1120377"></a>

## UE::Cook::FPackageData::GetCookedPlatformDataNextIndex

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1485 · function

```
const int32 & UE::Cook::FPackageData::GetCookedPlatformDataNextIndex() const
```

Границы Ctags · строки 1485–1488

```
1487 Возвращает CookedPlatformDataNextIndex
```

<a id="sym-1120378"></a>

## UE::Cook::FPackageData::GetCookedPlatformDataNextIndex

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1490 · function

```
int32 & UE::Cook::FPackageData::GetCookedPlatformDataNextIndex()
```

Границы Ctags · строки 1490–1493

```
1492 Возвращает CookedPlatformDataNextIndex
```

<a id="sym-1120379"></a>

## UE::Cook::FPackageData::GetNumRetriesBeginCacheOnObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1495 · function

```
int32 & UE::Cook::FPackageData::GetNumRetriesBeginCacheOnObjects()
```

Границы Ctags · строки 1495–1498

```
1497 Возвращает NumRetriesBeginCacheOnObject
```

<a id="sym-1120380"></a>

## UE::Cook::FPackageData::GetMaxNumRetriesBeginCacheOnObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1500 · function

```
int32 UE::Cook::FPackageData::GetMaxNumRetriesBeginCacheOnObjects()
```

AST · строки 1500–1503

```
1502 Возвращает 10
```

<a id="sym-1120381"></a>

## UE::Cook::FPackageData::SetSaveSubState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1505 · function

```
void UE::Cook::FPackageData::SetSaveSubState(ESaveSubState Value)
```

AST · строки 1505–1515

```
1507 Если (Value != ESaveSubState::StartSave && !IsInStateProperty(EPackageStateProperty::Saving))
1509   Вызывает UE_LOGF(LogCook, Error, "SetSaveSubState(%ls) called from invalid PackageState %ls. The call will be ignored", LexToString(Value), LexToString(GetState()))
1511   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
1512   Завершает вызов без значения
1514 Записывает в SaveSubState значение static_cast<uint32>(Value)
```

<a id="sym-1120382"></a>

## UE::Cook::FPackageData::SetSaveSubStateComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1517 · function

```
void UE::Cook::FPackageData::SetSaveSubStateComplete(ESaveSubState Value)
```

AST · строки 1517–1524

```
1519 Если (Value < ESaveSubState::Last)
1521   Записывает в Value значение static_cast<ESaveSubState>(static_cast<uint32>(Value) + 1)
1523 Вызывает SetSaveSubState(Value)
```

<a id="sym-1120383"></a>

## UE::Cook::FPackageData::CheckCookedPlatformDataEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1526 · function

```
void UE::Cook::FPackageData::CheckCookedPlatformDataEmpty() const
```

AST · строки 1526–1530

```
1528 Вызывает check(GetCookedPlatformDataNextIndex() <= 0)
1529 Вызывает check(GetSaveSubState() <= ESaveSubState::StartSave)
```

<a id="sym-1120384"></a>

## UE::Cook::FPackageData::ClearCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1532 · function

```
void UE::Cook::FPackageData::ClearCookedPlatformData()
```

AST · строки 1532–1538

```
1534 Записывает в CookedPlatformDataNextIndex значение -1
1535 Записывает в NumRetriesBeginCacheOnObject значение 0
```

<a id="sym-1120385"></a>

## UE::Cook::FPackageData::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1540 · function

```
void UE::Cook::FPackageData::OnRemoveSessionPlatform(const ITargetPlatform * Platform)
```

AST · строки 1540–1547

```
1542 Вызывает PlatformDatas.Remove(Platform)
1543 Если (DiscoveredDependencies)
1545   Вызывает DiscoveredDependencies->Remove(Platform)
```

<a id="sym-1120386"></a>

## UE::Cook::FPackageData::HasReferencedObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1549 · function

```
bool UE::Cook::FPackageData::HasReferencedObjects() const
```

AST · строки 1549–1552

```
1551 Возвращает Package != nullptr || CachedObjectsInOuter.Num() > 0
```

<a id="sym-1120387"></a>

## UE::Cook::FPackageData::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1554 · function

```
void UE::Cook::FPackageData::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 1554–1598

```
1556 Операция — typedef TSortedMap<const ITargetPlatform*, FPackagePlatformData, TInlineAllocator<1>> MapType;
1557 Объявляет — MapType NewPlatformDatas;
1558 Вызывает NewPlatformDatas.Reserve(PlatformDatas.Num())
1559 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& ExistingPair : PlatformDatas)
1561   Объявляет — ITargetPlatform*const* NewKeyPtr = Remap.Find(ExistingPair.Key);
1562   Объявляет — ITargetPlatform* NewKey = NewKeyPtr ? *NewKeyPtr : const_cast<ITargetPlatform*>(ExistingPair.Key);
1563   Вызывает check(NewKey)
1564   Записывает в NewPlatformDatas.FindOrAdd(NewKey) значение MoveTemp(ExistingPair.Value)
1566   Если (DiscoveredDependencies)
1568     Объявляет — TMap<FPackageData*, EInstigator>* OldValue = DiscoveredDependencies->Find(ExistingPair.Key);
1569     Если (OldValue)
1571       Объявляет — TMap<FPackageData*, EInstigator> MovedValue = MoveTemp(*OldValue);
1572       Вызывает DiscoveredDependencies->Remove(ExistingPair.Key)
1573       Вызывает DiscoveredDependencies->Add(NewKey, MoveTemp(MovedValue))
1580 Если (IsInProgress() && GetState() != EPackageState::Request)
1582   Объявляет — bool bDemote = false;
1583   Объявляет — MapType::TConstIterator OldIter = PlatformDatas.CreateConstIterator();
1584   Объявляет — MapType::TConstIterator NewIter = NewPlatformDatas.CreateConstIterator();
1585   Цикл — for (; OldIter; ++OldIter, ++NewIter)
1587     Если (OldIter.Key() != NewIter.Key())
1589       Записывает в bDemote значение true
1592   Если (bDemote)
1594     Вызывает SendToState(EPackageState::Request, ESendFlags::QueueAddAndRemove, EStateChangeReason::ForceRecook)
1597 Записывает в PlatformDatas значение MoveTemp(NewPlatformDatas)
```

<a id="sym-1120388"></a>

## UE::Cook::FPackageData::UpdateSaveAfterGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1600 · function

```
void UE::Cook::FPackageData::UpdateSaveAfterGarbageCollect(bool & bOutDemote)
```

AST · строки 1600–1648

```
1602 Записывает в bOutDemote значение false
1603 Если (!IsInStateProperty(EPackageStateProperty::Saving))
1605   Завершает вызов без значения
1610 Если (GetSaveSubState() >= ESaveSubState::LastCookedPlatformData_WaitingForIsLoaded)
1612   Вызывает SetSaveSubState(ESaveSubState::LastCookedPlatformData_WaitingForIsLoaded)
1615 Если (GetPackage() == nullptr || !GetPackage()->IsFullyLoaded())
1617   Записывает в bOutDemote значение true
1619 Иначе
1621   Перебор — for (FCachedObjectInOuter& CachedObjectInOuter : CachedObjectsInOuter)
1623     Если (CachedObjectInOuter.Object.Get() == nullptr)
1627       Объявляет — bool bPublicDeleted = !!(CachedObjectInOuter.ObjectFlags & RF_Public);
1628       Обновляет bOutDemote операцией |= с bPublicDeleted
1633 Если (GenerationHelper)
1635   Вызывает GenerationHelper->UpdateSaveAfterGarbageCollect(*this, bOutDemote)
1637 Иначе
1637   Если (IsGenerated())
1639     Если (!ParentGenerationHelper)
1641       Записывает в bOutDemote значение true
1643     Иначе
1645       Вызывает ParentGenerationHelper->UpdateSaveAfterGarbageCollect(*this, bOutDemote)
```

<a id="sym-1120389"></a>

## UE::Cook::FPackageData::GetGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1650 · function

```
TRefCountPtr<UE::Cook::FGenerationHelper> UE::Cook::FPackageData::GetGenerationHelper() const
```

AST · строки 1650–1653

```
1652 Возвращает GenerationHelper
```

<a id="sym-1120390"></a>

## UE::Cook::FPackageData::SetGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1655 · function

```
void UE::Cook::FPackageData::SetGenerated(FName InParentGenerator)
```

AST · строки 1655–1659

```
1657 Записывает в bGenerated значение true
1658 Записывает в ParentGenerator значение InParentGenerator
```

<a id="sym-1120391"></a>

## UE::Cook::FPackageData::GetParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1661 · function

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetParentGenerationHelper() const
```

AST · строки 1661–1664

```
1663 Возвращает ParentGenerationHelper
```

<a id="sym-1120392"></a>

## UE::Cook::FPackageData::SetParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1666 · function

```
void UE::Cook::FPackageData::SetParentGenerationHelper(FGenerationHelper * InGenerationHelper,EStateChangeReason StateChangeReason,FCookGenerationInfo * InfoOfPackageInGenerator)
```

AST · строки 1666–1678

```
1669 Вызывает check(InGenerationHelper == nullptr || IsGenerated())
1670 Вызывает check(!(ParentGenerationHelper && InGenerationHelper) || ParentGenerationHelper == InGenerationHelper)
1672 Если (ParentGenerationHelper && !InGenerationHelper && IsTerminalStateChange(StateChangeReason))
1675   Вызывает ParentGenerationHelper->SetAllPlatformsSaved(*this, InfoOfPackageInGenerator)
1677 Записывает в ParentGenerationHelper значение InGenerationHelper
```

<a id="sym-1120393"></a>

## UE::Cook::FPackageData::GetOrFindParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1680 · function

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetOrFindParentGenerationHelper()
```

AST · строки 1680–1699

```
1682 Если (ParentGenerationHelper)
1684   Возвращает ParentGenerationHelper
1686 Если (!IsGenerated())
1688   Возвращает nullptr
1691 Объявляет — FPackageData* OwnerPackageData = PackageDatas.FindPackageDataByPackageName(GetParentGenerator());
1692 Если (!OwnerPackageData)
1694   Возвращает nullptr
1697 Вызывает SetParentGenerationHelper(OwnerPackageData->GetGenerationHelper(), EStateChangeReason::Requested)
1698 Возвращает ParentGenerationHelper
```

<a id="sym-1120394"></a>

## UE::Cook::FPackageData::GetOrFindParentGenerationHelperNoCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1701 · function

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetOrFindParentGenerationHelperNoCache()
```

AST · строки 1701–1719

```
1703 Если (ParentGenerationHelper)
1705   Возвращает ParentGenerationHelper
1707 Если (!IsGenerated())
1709   Возвращает nullptr
1712 Объявляет — FPackageData* OwnerPackageData = PackageDatas.FindPackageDataByPackageName(GetParentGenerator());
1713 Если (!OwnerPackageData)
1715   Возвращает nullptr
1718 Возвращает OwnerPackageData->GetGenerationHelper()
```

<a id="sym-1120395"></a>

## UE::Cook::FPackageData::TryCreateValidParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1721 · function

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::TryCreateValidParentGenerationHelper()
```

AST · строки 1721–1753

```
1723 Если (ParentGenerationHelper)
1725   Если (!ParentGenerationHelper->IsValid())
1727     Вызывает SetParentGenerationHelper(nullptr, EStateChangeReason::Requested)
1729   Возвращает ParentGenerationHelper
1731 Если (!IsGenerated())
1733   Возвращает nullptr
1736 Объявляет — FPackageData* OwnerPackageData = PackageDatas.FindPackageDataByPackageName(GetParentGenerator());
1737 Если (!OwnerPackageData)
1739   Возвращает nullptr
1746 Объявляет — constexpr bool bCookedPlatformDataIsLoaded = true;
1747 Объявляет — bool bNeedWaitForIsLoaded;
1748 Записывает в ParentGenerationHelper значение OwnerPackageData->TryCreateValidGenerationHelper(bCookedPlatformDataIsLoaded, bNeedWaitForIsLoaded)
1750 Вызывает check(ParentGenerationHelper.IsValid() || !bNeedWaitForIsLoaded)
1752 Возвращает ParentGenerationHelper
```

<a id="sym-1120396"></a>

## UE::Cook::FPackageData::CreateUninitializedGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1755 · function

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::CreateUninitializedGenerationHelper()
```

AST · строки 1755–1764

```
1757 Если (GenerationHelper)
1759   Возвращает GenerationHelper
1761 Объявляет — TRefCountPtr<UE::Cook::FGenerationHelper> Result = new UE::Cook::FGenerationHelper(*this);
1762 Записывает в GenerationHelper значение Result.GetReference()
1763 Возвращает Result
```

<a id="sym-1120397"></a>

## UE::Cook::FPackageData::TryCreateValidGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1766 · function

```
TRefCountPtr<UE::Cook::FGenerationHelper> UE::Cook::FPackageData::TryCreateValidGenerationHelper(bool bCookedPlatformDataIsLoaded,bool & bOutNeedWaitForIsLoaded)
```

AST · строки 1766–1830

```
1769 Записывает в bOutNeedWaitForIsLoaded значение false
1771 Если (GenerationHelper && GenerationHelper->IsInitialized())
1773   Если (!GenerationHelper->IsValid())
1778     Вызывает GenerationHelper->ClearSelfReferences()
1783     Возвращает nullptr
1785   Возвращает GenerationHelper
1788 Объявляет — UCookOnTheFlyServer& COTFS = PackageDatas.GetCookOnTheFlyServer();
1789 Объявляет — UE::Cook::Private::FRegisteredCookPackageSplitter* RegisteredSplitterType = nullptr;
1790 Объявляет — TUniquePtr<ICookPackageSplitter> CookPackageSplitterInstance;
1791 Объявляет — UObject* SplitDataObject = nullptr;
1792 Объявляет — UPackage* LocalPackage = GetPackage();
1793 Если (!LocalPackage)
1795   Записывает в LocalPackage значение FGenerationHelper::FindOrLoadPackage(COTFS, *this)
1797 Если (LocalPackage)
1799   Объявляет — TOptional<TConstArrayView<FCachedObjectInOuter>> LocalCachedObjectsInOuter;
1800   Если (GetHasSaveCache())
1802     Вызывает LocalCachedObjectsInOuter.Emplace(GetCachedObjectsInOuter())
1804   Вызывает FGenerationHelper::SearchForRegisteredSplitDataObject(COTFS, GetPackageName(), LocalPackage, LocalCachedObjectsInOuter, SplitDataObject, RegisteredSplitterType, CookPackageSplitterInstance, bCookedPlatformDataIsLoaded, bOutNeedWaitForIsLoaded)
1808 Объявляет — TRefCountPtr<UE::Cook::FGenerationHelper> Result = GenerationHelper;
1809 Если (!SplitDataObject || !CookPackageSplitterInstance)
1811   Если (Result)
1814     Вызывает Result->InitializeAsInvalid()
1815     Вызывает Result->ClearSelfReferences()
1817   Возвращает nullptr
1819 Иначе
1821   Если (!Result)
1823     Записывает в Result значение new UE::Cook::FGenerationHelper(*this)
1824     Записывает в GenerationHelper значение Result.GetReference()
1827   Вызывает Result->Initialize(SplitDataObject, RegisteredSplitterType, MoveTemp(CookPackageSplitterInstance))
1828   Возвращает Result
```

<a id="sym-1120398"></a>

## UE::Cook::FPackageData::GetGenerationHelperIfValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1832 · function

```
TRefCountPtr<UE::Cook::FGenerationHelper> UE::Cook::FPackageData::GetGenerationHelperIfValid()
```

AST · строки 1832–1839

```
1834 Если (GenerationHelper && GenerationHelper->IsValid())
1836   Возвращает GenerationHelper
1838 Возвращает nullptr
```

<a id="sym-1120399"></a>

## UE::Cook::FPackageData::OnGenerationHelperDestroyed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1841 · function

```
void UE::Cook::FPackageData::OnGenerationHelperDestroyed(FGenerationHelper & InGenerationHelper)
```

AST · строки 1841–1845

```
1843 Вызывает check(GenerationHelper == &InGenerationHelper)
1844 Записывает в GenerationHelper значение nullptr
```

<a id="sym-1120400"></a>

## UE::Cook::FPackageData::CreateConstructData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1847 · function

```
FConstructPackageData UE::Cook::FPackageData::CreateConstructData()
```

AST · строки 1847–1853

```
1849 Объявляет — FConstructPackageData ConstructData;
1850 Записывает в ConstructData.PackageName значение PackageName
1851 Записывает в ConstructData.NormalizedFileName значение FileName
1852 Возвращает ConstructData
```

<a id="sym-1120401"></a>

## UE::Cook::FPackageData::AddDiscoveredDependency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1855 · function

```
void UE::Cook::FPackageData::AddDiscoveredDependency(const FDiscoveredPlatformSet & Platforms,FPackageData * Dependency,EInstigator Category)
```

AST · строки 1855–1895

```
1858 Объявляет — TConstArrayView<const ITargetPlatform*> PlatformArray;
1859 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> BufferPlatforms;
1861 Если (Platforms.GetSource() == EDiscoveredPlatformSet::CopyFromInstigator)
1863   Вызывает BufferPlatforms.Add(nullptr)
1864   Записывает в PlatformArray значение BufferPlatforms
1866 Иначе
1868   Объявляет — UCookOnTheFlyServer& COTFS = PackageDatas.GetCookOnTheFlyServer();
1869   Записывает в PlatformArray значение Platforms.GetPlatforms(COTFS, nullptr, TConstArrayView<const ITargetPlatform*>(), EReachability::Runtime, BufferPlatforms)
1871   Если (PlatformArray.Num() == COTFS.PlatformManager->GetSessionPlatforms().Num())
1873     Вызывает BufferPlatforms.SetNum(1, EAllowShrinking::No)
1874     Записывает в BufferPlatforms[0] значение nullptr
1875     Записывает в PlatformArray значение BufferPlatforms
1879 Если (!DiscoveredDependencies)
1881   Записывает в DiscoveredDependencies значение MakeUnique<TMap<const ITargetPlatform*, TMap<FPackageData*, EInstigator>>>()
1884 Перебор — for (const ITargetPlatform* TargetPlatform : PlatformArray)
1886   Объявляет — TMap<FPackageData*, EInstigator>& PlatformDependencies = DiscoveredDependencies->FindOrAdd(TargetPlatform);
1887   Объявляет — EInstigator& ExistingEdgeType = PlatformDependencies.FindOrAdd(Dependency, Category);
1890   Если (Category == EInstigator::ForceExplorableSaveTimeSoftDependency)
1892     Записывает в ExistingEdgeType значение Category
```

<a id="sym-1120402"></a>

## UE::Cook::FPackageData::ClearDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1897 · function

```
void UE::Cook::FPackageData::ClearDiscoveredDependencies()
```

Передаёт управление DiscoveredDependencies.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1897–1900

```
1899 Вызывает DiscoveredDependencies.Reset()
```

<a id="sym-1120403"></a>

## UE::Cook::FPackageData::CreateOrGetDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1902 · function

```
TMap<FPackageData *,EInstigator> & UE::Cook::FPackageData::CreateOrGetDiscoveredDependencies(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1902–1909

```
1904 Если (!DiscoveredDependencies)
1906   Записывает в DiscoveredDependencies значение MakeUnique<TMap<const ITargetPlatform*, TMap<FPackageData*, EInstigator>>>()
1908 Возвращает DiscoveredDependencies->FindOrAdd(TargetPlatform)
```

<a id="sym-1120404"></a>

## UE::Cook::FPackageData::GetDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1911 · function

```
TMap<FPackageData *,EInstigator> * UE::Cook::FPackageData::GetDiscoveredDependencies(const ITargetPlatform * TargetPlatform)
```

AST · строки 1911–1918

```
1913 Если (!DiscoveredDependencies)
1915   Возвращает nullptr
1917 Возвращает DiscoveredDependencies->Find(TargetPlatform)
```

<a id="sym-1120405"></a>

## UE::Cook::FPackageData::AddLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1920 · function

```
void UE::Cook::FPackageData::AddLogMessage(FReplicatedLogData && LogData)
```

AST · строки 1920–1927

```
1922 Если (!LogMessages)
1924   Вызывает LogMessages.Reset(new TArray<FReplicatedLogData>())
1926 Вызывает LogMessages->Add(MoveTemp(LogData))
```

<a id="sym-1120406"></a>

## UE::Cook::FPackageData::GetLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1929 · function

```
TConstArrayView<FReplicatedLogData> UE::Cook::FPackageData::GetLogMessages() const
```

AST · строки 1929–1936

```
1931 Если (!LogMessages)
1933   Возвращает TConstArrayView<FReplicatedLogData>()
1935 Возвращает *LogMessages
```

<a id="sym-1120407"></a>

## UE::Cook::FPackageData::ClearLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1938 · function

```
void UE::Cook::FPackageData::ClearLogMessages()
```

Передаёт управление LogMessages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1938–1941

```
1940 Вызывает LogMessages.Reset()
```

<a id="sym-1120408"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1945 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FConstructPackageData & PackageData)
```

Границы Ctags · строки 1945–1952

```
1947 Вызывает Writer.BeginObject()
1948 Операция — Writer << "P" << PackageData.PackageName
1949 Операция — Writer << "F" << PackageData.NormalizedFileName
1950 Вызывает Writer.EndObject()
1951 Возвращает Writer
```

<a id="sym-1120409"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1954 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FConstructPackageData & PackageData)
```

AST · строки 1954–1959

```
1956 Вызывает LoadFromCompactBinary(Field["P"], PackageData.PackageName)
1957 Вызывает LoadFromCompactBinary(Field["F"], PackageData.NormalizedFileName)
1958 Возвращает !PackageData.PackageName.IsNone() && !PackageData.NormalizedFileName.IsNone()
```

<a id="sym-1120410"></a>

## UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1968 · function

```
UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData(UObject * InObject,const ITargetPlatform * InTargetPlatform,FPackageData & InPackageData,bool bInNeedsResourceRelease,UCookOnTheFlyServer & InCookOnTheFlyServer)
```

AST · строки 1968–1976

```
1970 Инициализирует — : Object(InObject), TargetPlatform(InTargetPlatform), PackageData(InPackageData) , CookOnTheFlyServer(InCookOnTheFlyServer), CancelManager(nullptr), ClassName(InObject->GetClass()->GetFName()) , bHasReleased(false), bNeedsResourceRelease(bInNeedsResourceRelease)
1974 Вызывает check(InObject)
1975 Обновляет PackageData.GetNumPendingCookedPlatformData() операцией += с 1
```

<a id="sym-1120411"></a>

## UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1978 · function

```
UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData(FPendingCookedPlatformData && Other)
```

AST · строки 1978–1986

```
1979 Инициализирует — : Object(Other.Object), TargetPlatform(Other.TargetPlatform), PackageData(Other.PackageData) , CookOnTheFlyServer(Other.CookOnTheFlyServer), CancelManager(Other.CancelManager), ClassName(Other.ClassName) , UpdatePeriodMultiplier(Other.UpdatePeriodMultiplier), bHasReleased(Other.bHasReleased) , bNeedsResourceRelease(Other.bNeedsResourceRelease)
1984 Записывает в Other.Object значение nullptr
1985 Записывает в Other.bHasReleased значение true
```

<a id="sym-1120412"></a>

## UE::Cook::FPendingCookedPlatformData::~FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1988 · function

```
UE::Cook::FPendingCookedPlatformData::~FPendingCookedPlatformData()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1988–1991

```
1990 Вызывает Release()
```

<a id="sym-1120413"></a>

## UE::Cook::FPendingCookedPlatformData::PollIsComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 1993 · function

```
bool UE::Cook::FPendingCookedPlatformData::PollIsComplete()
```

AST · строки 1993–2055

```
1995 Если (bHasReleased)
1997   Возвращает true
2000 Объявляет — UObject* LocalObject = Object.Get();
2001 Если (!LocalObject)
2003   Вызывает Release()
2004   Возвращает true
2006 Объявляет — UCookOnTheFlyServer& COTFS = PackageData.GetPackageDatas().GetCookOnTheFlyServer();
2007 Если (COTFS.RouteIsCachedCookedPlatformDataLoaded(PackageData, LocalObject, TargetPlatform, nullptr /* ExistingEvent */))
2010   Вызывает Release()
2011   Возвращает true
2018 Объявляет — FName CurrentPackageName = LocalObject->GetPackage()->GetFName();
2019 Если (CurrentPackageName != PackageData.GetPackageName())
2022   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData.GetGenerationHelper();
2023   Если (!GenerationHelper || !GenerationHelper->ShouldKeepWaitingOnMovedPendingCookedPlatformData(*this, PackageData, LocalObject))
2026     Вызывает UE_LOGF(LogCook, Display, "We were waiting for IsCachedCookedPlatformData to return true for %ls in package %ls, but that object has been moved out of the package. We will stop waiting on it.", *LocalObject->GetFullName(), *PackageData.GetPackageName().ToString())
2029     Вызывает Release()
2030     Возвращает true
2033 Если (LocalObject->HasAnyFlags(EObjectFlags::RF_MirroredGarbage))
2035   Вызывает UE_LOGF(LogCook, Display, "We were waiting for IsCachedCookedPlatformData to return true for %ls, but that object is now marked for garbage. We will stop waiting on it.", *LocalObject->GetFullName())
2038   Вызывает Release()
2039   Возвращает true
2042 Ветка препроцессора — #if DEBUG_COOKONTHEFLY
2043   Вызывает UE_LOGF(LogCook, Display, "%ls isn't cached yet", *LocalObject->GetFullName())
2054 Возвращает false
```

<a id="sym-1120414"></a>

## UE::Cook::FPendingCookedPlatformData::Release

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2057 · function

```
void UE::Cook::FPendingCookedPlatformData::Release()
```

AST · строки 2057–2082

```
2059 Если (bHasReleased)
2061   Завершает вызов без значения
2064 Если (bNeedsResourceRelease)
2066   Объявляет — int32* CurrentAsyncCache = CookOnTheFlyServer.CurrentAsyncCacheForType.Find(ClassName);
2068   Вызывает check(CurrentAsyncCache != nullptr)
2069   Обновляет *CurrentAsyncCache операцией += с 1
2072 Обновляет PackageData.GetNumPendingCookedPlatformData() операцией -= с 1
2073 Вызывает check(PackageData.GetNumPendingCookedPlatformData() >= 0)
2074 Если (CancelManager)
2076   Вызывает CancelManager->Release(*this)
2077   Записывает в CancelManager значение nullptr
2080 Записывает в Object значение nullptr
2081 Записывает в bHasReleased значение true
```

<a id="sym-1120415"></a>

## UE::Cook::FPendingCookedPlatformData::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2084 · function

```
void UE::Cook::FPendingCookedPlatformData::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 2084–2087

```
2086 Записывает в TargetPlatform значение Remap[TargetPlatform]
```

<a id="sym-1120416"></a>

## UE::Cook::FPendingCookedPlatformData::ClearCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2089 · function

```
void UE::Cook::FPendingCookedPlatformData::ClearCachedCookedPlatformData(UObject * Object,FPackageData & PackageData,bool bCompletedSuccesfully)
```

AST · строки 2089–2124

```
2092 Объявляет — FPackageDatas& PackageDatas = PackageData.GetPackageDatas();
2093 Объявляет — UCookOnTheFlyServer& COTFS = PackageDatas.GetCookOnTheFlyServer();
2094 Объявляет — FMapOfCachedCookedPlatformDataState& CCPDs = PackageDatas.GetCachedCookedPlatformDataObjects();
2096 Объявляет — uint32 ObjectKeyHash = FMapOfCachedCookedPlatformDataState::KeyFuncsType::GetKeyHash(Object);
2097 Объявляет — FCachedCookedPlatformDataState* CCPDState = CCPDs.FindByHash(ObjectKeyHash, Object);
2098 Если (!CCPDState)
2100   Завершает вызов без значения
2103 Вызывает CCPDState->ReleaseFrom(&PackageData)
2104 Если (!CCPDState->IsReferenced())
2106   Перебор — for (const TPair<const ITargetPlatform*, ECachedCookedPlatformDataEvent>& PlatformPair : CCPDState->PlatformStates)
2109     Вызывает Object->ClearCachedCookedPlatformData(PlatformPair.Key)
2113   Если (!COTFS.IsCookingInEditor())
2115     Вызывает Object->ClearAllCachedCookedPlatformData()
2116     Если (bCompletedSuccesfully && COTFS.IsDirectorCookByTheBook())
2118       Вызывает Object->WillNeverCacheCookedPlatformDataAgain()
2122   Вызывает CCPDs.RemoveByHash(ObjectKeyHash, Object)
```

<a id="sym-1120417"></a>

## UE::Cook::FPendingCookedPlatformDataCancelManager::Release

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2131 · function

```
void UE::Cook::FPendingCookedPlatformDataCancelManager::Release(FPendingCookedPlatformData & Data)
```

AST · строки 2131–2145

```
2133 Операция — --NumPendingPlatforms
2134 Если (NumPendingPlatforms <= 0)
2136   Вызывает check(NumPendingPlatforms == 0)
2137   Объявляет — UObject* LocalObject = Data.Object.Get();
2138   Если (LocalObject)
2140     Вызывает FPendingCookedPlatformData::ClearCachedCookedPlatformData(LocalObject, Data.PackageData, false /* bCompletedSuccesfully */)
2143   Операция — delete this
```

<a id="sym-1120418"></a>

## UE::Cook::FPackageDataMonitor::FPackageDataMonitor

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2150 · function

```
UE::Cook::FPackageDataMonitor::FPackageDataMonitor()
```

AST · строки 2150–2154

```
2152 Вызывает FMemory::Memset(NumUrgentInState, 0)
2153 Вызывает FMemory::Memset(NumCookLastInState, 0)
```

<a id="sym-1120419"></a>

## UE::Cook::FPackageDataMonitor::GetNumUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2156 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumUrgent(EUrgency UrgencyLevel) const
```

AST · строки 2156–2169

```
2158 Вызывает check(EUrgency::Min <= UrgencyLevel && UrgencyLevel <= EUrgency::Max)
2159 Объявляет — int32 UrgencyIndex = static_cast<uint32>(UrgencyLevel) - static_cast<uint32>(EUrgency::Min);
2160 Объявляет — int32 NumUrgent = 0;
2161 Цикл — for (EPackageState State = EPackageState::Min; State <= EPackageState::Max; State = static_cast<EPackageState>(static_cast<uint32>(State) + 1))
2165   Объявляет — int32 StateIndex = static_cast<uint32>(State) - static_cast<uint32>(EPackageState::Min);
2166   Обновляет NumUrgent операцией += с NumUrgentInState[StateIndex][UrgencyIndex]
2168 Возвращает NumUrgent
```

<a id="sym-1120420"></a>

## UE::Cook::FPackageDataMonitor::GetNumCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2171 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumCookLast() const
```

AST · строки 2171–2181

```
2173 Объявляет — int32 Num = 0;
2174 Цикл — for (EPackageState State = EPackageState::Min; State <= EPackageState::Max; State = static_cast<EPackageState>(static_cast<uint32>(State) + 1))
2178   Обновляет Num операцией += с NumCookLastInState[static_cast<uint32>(State) - static_cast<uint32>(EPackageState::Min)]
2180 Возвращает Num
```

<a id="sym-1120421"></a>

## UE::Cook::FPackageDataMonitor::GetNumUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2183 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumUrgent(EPackageState InState,EUrgency UrgencyLevel) const
```

AST · строки 2183–2190

```
2185 Вызывает check(EUrgency::Min <= UrgencyLevel && UrgencyLevel <= EUrgency::Max)
2186 Объявляет — int32 UrgencyIndex = static_cast<uint32>(UrgencyLevel) - static_cast<uint32>(EUrgency::Min);
2187 Вызывает check(EPackageState::Min <= InState && InState <= EPackageState::Max)
2188 Объявляет — int32 StateIndex = static_cast<uint32>(InState) - static_cast<uint32>(EPackageState::Min);
2189 Возвращает NumUrgentInState[StateIndex][UrgencyIndex]
```

<a id="sym-1120422"></a>

## UE::Cook::FPackageDataMonitor::GetNumCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2192 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumCookLast(EPackageState InState) const
```

AST · строки 2192–2197

```
2194 Вызывает check(EPackageState::Min <= InState && InState <= EPackageState::Max)
2195 Объявляет — int32 StateIndex = static_cast<uint32>(InState) - static_cast<uint32>(EPackageState::Min);
2196 Возвращает NumCookLastInState[StateIndex]
```

<a id="sym-1120423"></a>

## UE::Cook::FPackageDataMonitor::GetNumPreloadAllocated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2199 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumPreloadAllocated() const
```

AST · строки 2199–2202

```
2201 Возвращает NumPreloadAllocated
```

<a id="sym-1120424"></a>

## UE::Cook::FPackageDataMonitor::GetNumInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2204 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumInProgress() const
```

AST · строки 2204–2207

```
2206 Возвращает NumInProgress
```

<a id="sym-1120425"></a>

## UE::Cook::FPackageDataMonitor::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2209 · function

```
int32 UE::Cook::FPackageDataMonitor::GetNumCooked(ECookResult Result) const
```

AST · строки 2209–2212

```
2211 Возвращает NumCooked[(uint8)Result]
```

<a id="sym-1120426"></a>

## UE::Cook::FPackageDataMonitor::OnInProgressChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2214 · function

```
void UE::Cook::FPackageDataMonitor::OnInProgressChanged(FPackageData & PackageData,bool bInProgress)
```

AST · строки 2214–2218

```
2216 Обновляет NumInProgress операцией += с bInProgress ? 1 : -1
2217 Вызывает check(NumInProgress >= 0)
```

<a id="sym-1120427"></a>

## UE::Cook::FPackageDataMonitor::OnPreloadAllocatedChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2220 · function

```
void UE::Cook::FPackageDataMonitor::OnPreloadAllocatedChanged(FPackageData & PackageData,bool bPreloadAllocated)
```

AST · строки 2220–2224

```
2222 Обновляет NumPreloadAllocated операцией += с bPreloadAllocated ? 1 : -1
2223 Вызывает check(NumPreloadAllocated >= 0)
```

<a id="sym-1120428"></a>

## UE::Cook::FPackageDataMonitor::OnFirstCookedPlatformAdded

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2226 · function

```
void UE::Cook::FPackageDataMonitor::OnFirstCookedPlatformAdded(FPackageData & PackageData,ECookResult CookResult)
```

AST · строки 2226–2234

```
2228 Вызывает check(CookResult != ECookResult::NotAttempted)
2229 Если (PackageData.GetMonitorCookResult() == ECookResult::NotAttempted)
2231   Вызывает PackageData.SetMonitorCookResult(CookResult)
2232   Операция — ++NumCooked[(uint8)CookResult]
```

<a id="sym-1120429"></a>

## UE::Cook::FPackageDataMonitor::OnLastCookedPlatformRemoved

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2236 · function

```
void UE::Cook::FPackageDataMonitor::OnLastCookedPlatformRemoved(FPackageData & PackageData)
```

AST · строки 2236–2244

```
2238 Объявляет — ECookResult CookResult = PackageData.GetMonitorCookResult();
2239 Если (CookResult != ECookResult::NotAttempted)
2241   Операция — --NumCooked[(uint8)CookResult]
2242   Вызывает PackageData.SetMonitorCookResult(ECookResult::NotAttempted)
```

<a id="sym-1120430"></a>

## UE::Cook::FPackageDataMonitor::OnUrgencyChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2246 · function

```
void UE::Cook::FPackageDataMonitor::OnUrgencyChanged(FPackageData & PackageData,EUrgency OldUrgency,EUrgency NewUrgency)
```

AST · строки 2246–2250

```
2248 Вызывает TrackUrgentRequests(PackageData.GetState(), OldUrgency, -1)
2249 Вызывает TrackUrgentRequests(PackageData.GetState(), NewUrgency, 1)
```

<a id="sym-1120431"></a>

## UE::Cook::FPackageDataMonitor::OnCookLastChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2252 · function

```
void UE::Cook::FPackageDataMonitor::OnCookLastChanged(FPackageData & PackageData)
```

AST · строки 2252–2256

```
2254 Объявляет — int32 Delta = PackageData.GetIsCookLast() ? 1 : -1;
2255 Вызывает TrackCookLastRequests(PackageData.GetState(), Delta)
```

<a id="sym-1120432"></a>

## UE::Cook::FPackageDataMonitor::OnStateChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2258 · function

```
void UE::Cook::FPackageDataMonitor::OnStateChanged(FPackageData & PackageData,EPackageState OldState)
```

AST · строки 2258–2280

```
2260 Объявляет — EPackageState NewState = PackageData.GetState();
2261 Объявляет — EUrgency Urgency = PackageData.GetUrgency();
2262 Если (Urgency > EUrgency::Normal)
2264   Вызывает TrackUrgentRequests(OldState, Urgency, -1)
2265   Вызывает TrackUrgentRequests(NewState, Urgency, 1)
2267 Если (PackageData.GetIsCookLast())
2269   Вызывает TrackCookLastRequests(OldState, -1)
2270   Вызывает TrackCookLastRequests(NewState, 1)
2272 Объявляет — bool bOldStateAssignedToLocal = OldState != EPackageState::Idle && !EnumHasAnyFlags(FStateProperties(OldState).Properties, EPackageStateProperty::AssignedToWorkerProperty);
2274 Объявляет — bool bNewStateAssignedToLocal = NewState != EPackageState::Idle && !EnumHasAnyFlags(FStateProperties(NewState).Properties, EPackageStateProperty::AssignedToWorkerProperty);
2276 Если (bOldStateAssignedToLocal != bNewStateAssignedToLocal)
2278   Операция — ++(bNewStateAssignedToLocal ? MPCookAssignedFenceMarker : MPCookRetiredFenceMarker)
```

<a id="sym-1120433"></a>

## UE::Cook::FPackageDataMonitor::TrackUrgentRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2282 · function

```
void UE::Cook::FPackageDataMonitor::TrackUrgentRequests(EPackageState State,EUrgency Urgency,int32 Delta)
```

AST · строки 2282–2296

```
2284 Если (State == EPackageState::Idle || Urgency == EUrgency::Normal)
2287   Завершает вызов без значения
2289 Вызывает check(EPackageState::Min <= State && State <= EPackageState::Max)
2290 Вызывает check(EUrgency::Min <= Urgency && Urgency <= EUrgency::Max)
2292 Объявляет — int32 StateIndex = static_cast<uint32>(State) - static_cast<uint32>(EPackageState::Min);
2293 Объявляет — int32 UrgencyIndex = static_cast<uint32>(Urgency) - static_cast<uint32>(EUrgency::Min);
2294 Обновляет NumUrgentInState[StateIndex][UrgencyIndex] операцией += с Delta
2295 Вызывает check(NumUrgentInState[StateIndex][UrgencyIndex] >= 0)
```

<a id="sym-1120434"></a>

## UE::Cook::FPackageDataMonitor::TrackCookLastRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2298 · function

```
void UE::Cook::FPackageDataMonitor::TrackCookLastRequests(EPackageState State,int32 Delta)
```

AST · строки 2298–2306

```
2300 Вызывает check(EPackageState::Min <= State && State <= EPackageState::Max)
2301 Если (State != EPackageState::Idle)
2303   Обновляет NumCookLastInState[static_cast<uint32>(State) - static_cast<uint32>(EPackageState::Min)] операцией += с Delta
2304   Вызывает check(NumCookLastInState[static_cast<uint32>(State) - static_cast<uint32>(EPackageState::Min)] >= 0)
```

<a id="sym-1120435"></a>

## UE::Cook::FPackageDataMonitor::GetMPCookAssignedFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2308 · function

```
int32 UE::Cook::FPackageDataMonitor::GetMPCookAssignedFenceMarker() const
```

AST · строки 2308–2311

```
2310 Возвращает MPCookAssignedFenceMarker
```

<a id="sym-1120436"></a>

## UE::Cook::FPackageDataMonitor::GetMPCookRetiredFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2313 · function

```
int32 UE::Cook::FPackageDataMonitor::GetMPCookRetiredFenceMarker() const
```

AST · строки 2313–2316

```
2315 Возвращает MPCookRetiredFenceMarker
```

<a id="sym-1120437"></a>

## UE::Cook::FPackageDatas::FPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2323 · function

```
UE::Cook::FPackageDatas::FPackageDatas(UCookOnTheFlyServer & InCookOnTheFlyServer)
```

AST · строки 2323–2329

```
2324 Инициализирует — : CookOnTheFlyServer(InCookOnTheFlyServer) , LastPollAsyncTime(0)
2327 Вызывает Allocator.SetMinBlockSize(1024)
2328 Вызывает Allocator.SetMaxBlockSize(65536)
```

<a id="sym-1120438"></a>

## UE::Cook::FPackageDatas::SetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2331 · function

```
void UE::Cook::FPackageDatas::SetBeginCookConfigSettings(FStringView CookShowInstigator)
```

AST · строки 2331–2355

```
2333 Записывает в ShowInstigatorPackageData значение nullptr
2334 Если (!CookShowInstigator.IsEmpty())
2336   Объявляет — FString LocalPath;
2337   Объявляет — FString PackageName;
2338   Если (!FPackageName::TryConvertToMountedPath(CookShowInstigator, &LocalPath, &PackageName, nullptr, nullptr, nullptr))
2341     Вызывает UE_LOGF(LogCook, Fatal, "-CookShowInstigator argument %.*ls is not a mounted filename or packagename", CookShowInstigator.Len(), CookShowInstigator.GetData())
2344   Иначе
2346     Объявляет — FName PackageFName(*PackageName);
2347     Записывает в ShowInstigatorPackageData значение TryAddPackageDataByPackageName(PackageFName)
2348     Если (!ShowInstigatorPackageData)
2350       Вызывает UE_LOGF(LogCook, Fatal, "-CookShowInstigator argument %.*ls could not be found on disk", CookShowInstigator.Len(), CookShowInstigator.GetData())
```

<a id="sym-1120439"></a>

## UE::Cook::FPackageDatas::~FPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2357 · function

```
UE::Cook::FPackageDatas::~FPackageDatas()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2357–2360

```
2359 Вызывает Clear()
```

<a id="sym-1120440"></a>

## UE::Cook::FPackageDatas::OnAssetRegistryGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2362 · function

```
void UE::Cook::FPackageDatas::OnAssetRegistryGenerated(IAssetRegistry & InAssetRegistry)
```

AST · строки 2362–2365

```
2364 Записывает в AssetRegistry значение &InAssetRegistry
```

<a id="sym-1120441"></a>

## UE::Cook::FPackageDatas::GetReferencerName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2367 · function

```
FString UE::Cook::FPackageDatas::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "CookOnTheFlyServer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2367–2370

```
2369 Возвращает TEXT("CookOnTheFlyServer")
```

<a id="sym-1120442"></a>

## UE::Cook::FPackageDatas::AddReferencedObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2372 · function

```
void UE::Cook::FPackageDatas::AddReferencedObjects(FReferenceCollector & Collector)
```

Возвращает результат CookOnTheFlyServer.CookerAddReferencedObjects с аргументами Collector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2372–2375

```
2374 Возвращает CookOnTheFlyServer.CookerAddReferencedObjects(Collector)
```

<a id="sym-1120443"></a>

## UE::Cook::FPackageDatas::FindOrAddPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2377 · function

```
FPackageData & UE::Cook::FPackageDatas::FindOrAddPackageData(const FName & PackageName,const FName & NormalizedFileName)
```

Границы Ctags с фрагментами · строки 2377–2453

```
2380 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2381 Объявляет — FPackageData** PackageDataMapAddr = PackageNameToPackageData.Find(PackageName);
2382 Если (PackageDataMapAddr != nullptr)
2384   Объявляет — FPackageData& ExistingPackageData = **PackageDataMapAddr;
2385   Объявляет — FPackageData** FileNameMapAddr = FileNameToPackageData.Find(NormalizedFileName);
2386   Если (FileNameMapAddr == nullptr)
2390     Объявляет — FString ExistingFileNameStr = ExistingPackageData.GetFileName().ToString();
2391     Объявляет — FString NewFileNameStr = NormalizedFileName.ToString();
2392     Записывает в FileNameMapAddr значение FileNameToPackageData.Find(ExistingPackageData.GetFileName())
2393     Вызывает checkf(ExistingPackageData.GetFileName() != NormalizedFileName, TEXT("InternalCookerError: FindOrAddPackageData found existing package at PackageName, and NormalizedFileName is not registered, and so we expected ExistingPackage.FileName != NormalizedFileName, but it is equal.") TEXT("\n\tPackageName = %s, NormalizedFileName = %s"), *PackageName.ToString(), *NormalizedFileName.ToString())
2396     Вызывает checkf(FileNameMapAddr != nullptr, TEXT("InternalCookerError: FindOrAddPackageData found existing package at PackageName with a different FileName, but that existing package's FileName is not registered.") TEXT("\n\tPackageName = %s, NormalizedFileName = %s, ExistingFileName = %s"), *PackageName.ToString(), *NewFileNameStr, *ExistingFileNameStr)
2401     Если (FPaths::GetBaseFilename(ExistingFileNameStr, false /* bRemovePath */) != FPaths::GetBaseFilename(NewFileNameStr, false /* bRemovePath */))
2405       Вызывает checkf(ExistingFileNameStr == NewFileNameStr, TEXT("Package %s is being added with filename %s, but it already exists with filename with different path %s, ") TEXT("and it is not present in FileNameToPackageData map under the new name."), *PackageName.ToString(), *NewFileNameStr, *ExistingFileNameStr)
2410     Иначе
2414       Объявляет — bool bAllPreviouslyCooked = true;
2415       Перебор — for (const ITargetPlatform* TargetPlatform : GetCookOnTheFlyServer().PlatformManager->GetSessionPlatforms())
2418         Если (ExistingPackageData.FindOrAddPlatformData(TargetPlatform).GetWhereCooked() == EWhereCooked::ThisSession)
2421           Записывает в bAllPreviouslyCooked значение false
2424       Если (bAllPreviouslyCooked)
2428       Иначе
2432         Вызывает UE_LOGF(LogCook, Error, "Package %ls is being added with filename %ls, but it already exists with filename with different extension %ls. Keeping the old extension. This is unexpected and the output of the cook might be invalid.", *PackageName.ToString(), *NewFileNameStr, *ExistingFileNameStr)
2435         Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
2440   Вызывает checkf(*FileNameMapAddr == &ExistingPackageData, TEXT("Package %s is being added with filename %s, but that filename maps to a different package %s."), *PackageName.ToString(), *NormalizedFileName.ToString(), *(*FileNameMapAddr)->GetPackageName().ToString())
2444   Возвращает ExistingPackageData
2447 Вызывает checkf(FileNameToPackageData.Find(NormalizedFileName) == nullptr, TEXT("Package \"%s\" and package \"%s\" share the same filename \"%s\"."), *PackageName.ToString(), *(*FileNameToPackageData.Find(NormalizedFileName))->GetPackageName().ToString(), *NormalizedFileName.ToString())
2452 Возвращает CreatePackageData(PackageName, NormalizedFileName)
```

<a id="sym-1120444"></a>

## UE::Cook::FPackageDatas::FindPackageDataByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2455 · function

```
FPackageData * UE::Cook::FPackageDatas::FindPackageDataByPackageName(const FName & PackageName)
```

AST · строки 2455–2465

```
2457 Если (PackageName.IsNone())
2459   Возвращает nullptr
2462 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2463 Объявляет — FPackageData** PackageDataMapAddr = PackageNameToPackageData.Find(PackageName);
2464 Возвращает PackageDataMapAddr ? *PackageDataMapAddr : nullptr
```

<a id="sym-1120445"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2467 · function

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByPackageName(const FName & PackageName,bool bRequireExists,bool bCreateAsMap)
```

AST · строки 2467–2498

```
2470 Если (PackageName.IsNone())
2472   Возвращает nullptr
2476 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2477 Объявляет — FPackageData** PackageDataMapAddr = PackageNameToPackageData.Find(PackageName);
2478 Если (PackageDataMapAddr != nullptr)
2480   Возвращает *PackageDataMapAddr
2484 Объявляет — FName FileName = LookupFileNameOnDisk(PackageName, bRequireExists, bCreateAsMap);
2485 Если (FileName.IsNone())
2488   Возвращает nullptr
2491 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2492 Вызывает checkf(FileNameToPackageData.Find(FileName) == nullptr, TEXT("Package \"%s\" and package \"%s\" share the same filename \"%s\"."), *PackageName.ToString(), *(*FileNameToPackageData.Find(FileName))->GetPackageName().ToString(), *FileName.ToString())
2497 Возвращает &CreatePackageData(PackageName, FileName)
```

<a id="sym-1120446"></a>

## UE::Cook::FPackageDatas::AddPackageDataByPackageNameChecked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2500 · function

```
FPackageData & UE::Cook::FPackageDatas::AddPackageDataByPackageNameChecked(const FName & PackageName,bool bRequireExists,bool bCreateAsMap)
```

Границы Ctags · строки 2500–2506

```
2503 Объявляет — FPackageData* PackageData = TryAddPackageDataByPackageName(PackageName, bRequireExists, bCreateAsMap);
2504 Вызывает check(PackageData)
2505 Возвращает *PackageData
```

<a id="sym-1120447"></a>

## UE::Cook::FPackageDatas::FindPackageDataByFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2508 · function

```
FPackageData * UE::Cook::FPackageDatas::FindPackageDataByFileName(const FName & InFileName)
```

AST · строки 2508–2519

```
2510 Объявляет — FName FileName(GetStandardFileName(InFileName));
2511 Если (FileName.IsNone())
2513   Возвращает nullptr
2516 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2517 Объявляет — FPackageData** PackageDataMapAddr = FileNameToPackageData.Find(FileName);
2518 Возвращает PackageDataMapAddr ? *PackageDataMapAddr : nullptr
```

<a id="sym-1120448"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2521 · function

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByFileName(const FName & InFileName)
```

AST · строки 2521–2524

```
2523 Возвращает TryAddPackageDataByStandardFileName(GetStandardFileName(InFileName))
```

<a id="sym-1120449"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2526 · function

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByStandardFileName(const FName & FileName,bool bExactMatchRequired,FName * OutFoundFileName)
```

AST с фрагментами · строки 2526–2570

```
2529 Объявляет — FName FoundFileName = FileName;
2530 Операция — ON_SCOPE_EXIT{ if (OutFoundFileName) { *OutFoundFileName = FoundFileName; }
2531 Если (FileName.IsNone())
2533   Возвращает nullptr
2537 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2538 Объявляет — FPackageData** PackageDataMapAddr = FileNameToPackageData.Find(FileName);
2539 Если (PackageDataMapAddr != nullptr)
2541   Возвращает *PackageDataMapAddr
2545 Объявляет — FName ExistingFileName;
2546 Объявляет — FName PackageName = LookupPackageNameOnDisk(FileName, bExactMatchRequired, ExistingFileName);
2547 Если (PackageName.IsNone())
2549   Возвращает nullptr
2551 Если (ExistingFileName.IsNone())
2553   Если (!bExactMatchRequired)
2555     Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2556     Объявляет — FPackageData** PackageDataMapAddr = PackageNameToPackageData.Find(PackageName);
2557     Если (PackageDataMapAddr != nullptr)
2559       Записывает в FoundFileName значение (*PackageDataMapAddr)->GetFileName()
2560       Возвращает *PackageDataMapAddr
2563   Вызывает UE_LOGF(LogCook, Warning, "Unexpected failure to cook filename '%ls'. It is mapped to PackageName '%ls', but does not exist on disk and we cannot verify the extension.", *FileName.ToString(), *PackageName.ToString())
2566   Возвращает nullptr
2568 Записывает в FoundFileName значение ExistingFileName
2569 Возвращает &CreatePackageData(PackageName, ExistingFileName)
```

<a id="sym-1120450"></a>

## UE::Cook::FPackageDatas::CreatePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2572 · function

```
FPackageData & UE::Cook::FPackageDatas::CreatePackageData(FName PackageName,FName FileName)
```

Границы Ctags · строки 2572–2593

```
2574 Вызывает check(!PackageName.IsNone())
2575 Вызывает check(!FileName.IsNone())
2577 Объявляет — FWriteScopeLock ExistenceWriteLock(ExistenceLock);
2578 Объявляет — FPackageData*& ExistingByPackageName = PackageNameToPackageData.FindOrAdd(PackageName);
2579 Объявляет — FPackageData*& ExistingByFileName = FileNameToPackageData.FindOrAdd(FileName);
2580 Если (ExistingByPackageName)
2583   Вызывает check(ExistingByFileName == ExistingByPackageName)
2584   Возвращает *ExistingByPackageName
2588 Вызывает check(!ExistingByFileName)
2589 Объявляет — FPackageData* PackageData = Allocator.NewElement(*this, PackageName, FileName);
2590 Записывает в ExistingByPackageName значение PackageData
2591 Записывает в ExistingByFileName значение PackageData
2592 Возвращает *PackageData
```

<a id="sym-1120451"></a>

## UE::Cook::FPackageDatas::AddPackageDataByFileNameChecked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2595 · function

```
FPackageData & UE::Cook::FPackageDatas::AddPackageDataByFileNameChecked(const FName & FileName)
```

Границы Ctags · строки 2595–2600

```
2597 Объявляет — FPackageData* PackageData = TryAddPackageDataByFileName(FileName);
2598 Вызывает check(PackageData)
2599 Возвращает *PackageData
```

<a id="sym-1120452"></a>

## UE::Cook::FPackageDatas::GetFileNameByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2602 · function

```
FName UE::Cook::FPackageDatas::GetFileNameByPackageName(FName PackageName,bool bRequireExists,bool bCreateAsMap)
```

AST · строки 2602–2606

```
2604 Объявляет — FPackageData* PackageData = TryAddPackageDataByPackageName(PackageName, bRequireExists, bCreateAsMap);
2605 Возвращает PackageData ? PackageData->GetFileName() : NAME_None
```

<a id="sym-1120453"></a>

## UE::Cook::FPackageDatas::TryGetNamesByFlexName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2608 · function

```
bool UE::Cook::FPackageDatas::TryGetNamesByFlexName(FName PackageOrFileName,FName * OutPackageName,FName * OutFileName,bool bRequireExists,bool bCreateAsMap)
```

AST · строки 2608–2631

```
2611 Объявляет — FString Buffer = PackageOrFileName.ToString();
2612 Если (!FPackageName::TryConvertFilenameToLongPackageName(Buffer, Buffer))
2614   Возвращает false
2616 Объявляет — FName PackageName = FName(Buffer);
2617 Объявляет — FName FileName = GetFileNameByPackageName(PackageName, bRequireExists, bCreateAsMap);
2618 Если (FileName.IsNone())
2620   Возвращает false
2622 Если (OutPackageName)
2624   Записывает в *OutPackageName значение PackageName
2626 Если (OutFileName)
2628   Записывает в *OutFileName значение FileName
2630 Возвращает true
```

<a id="sym-1120454"></a>

## UE::Cook::FPackageDatas::LookupFileNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2633 · function

```
FName UE::Cook::FPackageDatas::LookupFileNameOnDisk(FName PackageName,bool bRequireExists,bool bCreateAsMap)
```

AST · строки 2633–2655

```
2635 Объявляет — FString FilenameOnDisk;
2636 Если (TryLookupFileNameOnDisk(PackageName, FilenameOnDisk))
2639 Иначе
2639   Если (!bRequireExists)
2641     Объявляет — FString Extension = bCreateAsMap ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
2643     Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), FilenameOnDisk, Extension))
2645       Возвращает NAME_None
2648   Иначе
2650     Возвращает NAME_None
2652 Записывает в FilenameOnDisk значение FPaths::ConvertRelativePathToFull(FilenameOnDisk)
2653 Вызывает FPaths::MakeStandardFilename(FilenameOnDisk)
2654 Возвращает FName(FilenameOnDisk)
```

<a id="sym-1120455"></a>

## UE::Cook::FPackageDatas::TryLookupFileNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2657 · function

```
bool UE::Cook::FPackageDatas::TryLookupFileNameOnDisk(FName PackageName,FString & OutFileName)
```

AST · строки 2657–2698

```
2659 Объявляет — FString PackageNameStr = PackageName.ToString();
2664 Если (FPackageName::IsVersePackage(PackageNameStr))
2666   Если (FindPackage(/*Outer =*/nullptr, *PackageNameStr))
2668     Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageNameStr, OutFileName, FPackageName::GetAssetPackageExtension()))
2671       Вызывает UE_LOGF(LogCook, Warning, "Package %ls exists in memory but its PackageRoot is not mounted. It will not be cooked.", *PackageNameStr)
2674       Возвращает false
2676     Возвращает true
2684 Если (!AssetRegistry)
2686   Возвращает FPackageName::DoesPackageExist(PackageNameStr, &OutFileName, false /* InAllowTextFormats */)
2688 Иначе
2690   Объявляет — FString PackageExtension;
2691   Если (!AssetRegistry->DoesPackageExistOnDisk(PackageName, nullptr, &PackageExtension))
2693     Возвращает false
2696   Возвращает FPackageName::TryConvertLongPackageNameToFilename(PackageNameStr, OutFileName, PackageExtension)
```

<a id="sym-1120456"></a>

## UE::Cook::FPackageDatas::LookupPackageNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2700 · function

```
FName UE::Cook::FPackageDatas::LookupPackageNameOnDisk(FName NormalizedFileName,bool bExactMatchRequired,FName & FoundFileName)
```

AST · строки 2700–2725

```
2702 Записывает в FoundFileName значение NormalizedFileName
2703 Если (NormalizedFileName.IsNone())
2705   Возвращает NAME_None
2707 Объявляет — FString Buffer = NormalizedFileName.ToString();
2708 Если (!FPackageName::TryConvertFilenameToLongPackageName(Buffer, Buffer))
2710   Возвращает NAME_None
2712 Объявляет — FName PackageName = FName(*Buffer);
2714 Объявляет — FName DiscoveredFileName = LookupFileNameOnDisk(PackageName, true /* bRequireExists */, false /* bCreateAsMap */);
2715 Если (DiscoveredFileName == NormalizedFileName || !bExactMatchRequired)
2717   Записывает в FoundFileName значение DiscoveredFileName
2718   Возвращает PackageName
2720 Иначе
2723   Возвращает NAME_None
```

<a id="sym-1120457"></a>

## UE::Cook::FPackageDatas::GetStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2727 · function

```
FName UE::Cook::FPackageDatas::GetStandardFileName(FName FileName)
```

AST · строки 2727–2732

```
2729 Объявляет — FString FileNameString(FileName.ToString());
2730 Вызывает FPaths::MakeStandardFilename(FileNameString)
2731 Возвращает FName(FileNameString)
```

<a id="sym-1120458"></a>

## UE::Cook::FPackageDatas::GetStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2734 · function

```
FName UE::Cook::FPackageDatas::GetStandardFileName(FStringView InFileName)
```

AST · строки 2734–2739

```
2736 Объявляет — FString FileName(InFileName);
2737 Вызывает FPaths::MakeStandardFilename(FileName)
2738 Возвращает FName(FileName)
```

<a id="sym-1120459"></a>

## UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2741 · function

```
void UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform(TConstArrayView<FConstructPackageData> ExistingPackages,const ITargetPlatform * TargetPlatform,bool bExpectPackageDatasAreNew,int32 & OutPackageDataFromBaseGameNum)
```

AST · строки 2741–2795

```
2744 Объявляет — int32 NumPackages = ExistingPackages.Num();
2745 Если (NumPackages == 0)
2747   Завершает вызов без значения
2751 Объявляет — TArray<FConstructPackageData> UniqueArray(ExistingPackages);
2752 Вызывает Algo::Sort(UniqueArray, [](const FConstructPackageData& A, const FConstructPackageData& B) { return A.PackageName.FastLess(B.PackageName); })
2756 Вызывает UniqueArray.SetNum(Algo::Unique(UniqueArray, [](const FConstructPackageData& A, const FConstructPackageData& B) { return A.PackageName == B.PackageName; }))
2760 Записывает в ExistingPackages значение UniqueArray
2762 Объявляет — FWriteScopeLock ExistenceWriteLock(ExistenceLock);
2763 Если (bExpectPackageDatasAreNew)
2765   Вызывает Allocator.ReserveDelta(NumPackages)
2766   Вызывает FileNameToPackageData.Reserve(FileNameToPackageData.Num() + NumPackages)
2767   Вызывает PackageNameToPackageData.Reserve(PackageNameToPackageData.Num() + NumPackages)
2771 Перебор — for (const FConstructPackageData& ConstructData : ExistingPackages)
2773   Объявляет — FName PackageName = ConstructData.PackageName;
2774   Объявляет — FName NormalizedFileName = ConstructData.NormalizedFileName;
2775   Вызывает check(!PackageName.IsNone())
2776   Вызывает check(!NormalizedFileName.IsNone())
2778   Объявляет — FPackageData*& PackageData = FileNameToPackageData.FindOrAdd(NormalizedFileName, nullptr);
2779   Если (!PackageData)
2782     Объявляет — FPackageData* NewPackageData = Allocator.NewElement(*this, PackageName, NormalizedFileName);
2783     Объявляет — FPackageData* ExistingByPackageName = PackageNameToPackageData.FindOrAdd(PackageName, NewPackageData);
2786     Вызывает check(ExistingByPackageName == NewPackageData)
2788     Записывает в PackageData значение NewPackageData
2790   Вызывает PackageData->SetPlatformCooked(TargetPlatform, ECookResult::Succeeded, /*bWasCookedThisSession=*/false)
2791   Объявляет — FPackagePlatformData& PlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
2792   Вызывает PlatformData.SetWhereCooked(EWhereCooked::BaseGame)
2794 Обновляет OutPackageDataFromBaseGameNum операцией += с ExistingPackages.Num()
```

<a id="sym-1120460"></a>

## UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform::__anon7f3144f90402

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2753 · function

```
UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform::__anon7f3144f90402(const FConstructPackageData& A, const FConstructPackageData& B)
```

Лямбда AST · строки 2753–2755

```
2752 Захват лямбды — []
2754 Возвращает A.PackageName.FastLess(B.PackageName)
```

<a id="sym-1120461"></a>

## UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform::__anon7f3144f90502

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2757 · function

```
UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform::__anon7f3144f90502(const FConstructPackageData& A, const FConstructPackageData& B)
```

Лямбда AST · строки 2757–2759

```
2756 Захват лямбды — []
2758 Возвращает A.PackageName == B.PackageName
```

<a id="sym-1120462"></a>

## UE::Cook::FPackageDatas::UpdateFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2797 · function

```
FPackageData * UE::Cook::FPackageDatas::UpdateFileName(FName PackageName)
```

AST с фрагментами · строки 2797–2833

```
2799 Объявляет — FWriteScopeLock ExistenceWriteLock(ExistenceLock);
2801 Объявляет — FPackageData** PackageDataAddr = PackageNameToPackageData.Find(PackageName);
2802 Если (!PackageDataAddr)
2804   Объявляет — FName NewFileName = LookupFileNameOnDisk(PackageName);
2805   Вызывает check(NewFileName.IsNone() || !FileNameToPackageData.Find(NewFileName))
2806   Возвращает nullptr
2808 Объявляет — FPackageData* PackageData = *PackageDataAddr;
2809 Объявляет — FName OldFileName = PackageData->GetFileName();
2810 Объявляет — bool bIsMap = FPackageName::IsMapPackageExtension(*FPaths::GetExtension(OldFileName.ToString()));
2811 Объявляет — FName NewFileName = LookupFileNameOnDisk(PackageName, false /* bRequireExists */, bIsMap);
2812 Если (OldFileName == NewFileName)
2814   Возвращает PackageData
2816 Если (NewFileName.IsNone())
2818   Вызывает UE_LOGF(LogCook, Error, "Cannot update FileName for package %ls because the package is no longer mounted.", *PackageName.ToString())
2820   Возвращает PackageData
2823 Вызывает check(!OldFileName.IsNone())
2824 Объявляет — FPackageData* ExistingByFileName;
2825 Вызывает ensure(FileNameToPackageData.RemoveAndCopyValue(OldFileName, ExistingByFileName))
2826 Вызывает check(ExistingByFileName == PackageData)
2828 Вызывает PackageData->SetFileName(NewFileName)
2829 Объявляет — FPackageData* AddedByFileName = FileNameToPackageData.FindOrAdd(NewFileName, PackageData);
2830 Вызывает check(AddedByFileName == PackageData)
2832 Возвращает PackageData
```

<a id="sym-1120463"></a>

## UE::Cook::FThreadsafePackageData::FThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2835 · function

```
UE::Cook::FThreadsafePackageData::FThreadsafePackageData()
```

AST · строки 2835–2840

```
2836 Инициализирует — : bInitialized(false) , bHasLoggedDiscoveryWarning(false) , bHasLoggedDependencyWarning(false)
2839 Пустое тело функции.
```

<a id="sym-1120464"></a>

## UE::Cook::FPackageDatas::UpdateThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2842 · function

```
void UE::Cook::FPackageDatas::UpdateThreadsafePackageData(const FPackageData & PackageData)
```

AST · строки 2842–2850

```
2844 Вызывает UpdateThreadsafePackageData(PackageData.GetPackageName(), [&PackageData](FThreadsafePackageData& ThreadsafeData, bool bNew) { ThreadsafeData.Instigator = PackageData.GetInstigator(EReachability::Runtime); ThreadsafeData.Generator = PackageData.GetParentGenerator(); })
```

<a id="sym-1120465"></a>

## UE::Cook::FPackageDatas::UpdateThreadsafePackageData::__anon7f3144f90602

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2846 · function

```
UE::Cook::FPackageDatas::UpdateThreadsafePackageData::__anon7f3144f90602(FThreadsafePackageData& ThreadsafeData, bool bNew)
```

Лямбда AST · строки 2846–2849

```
2845 Захват лямбды — [&PackageData]
2847 Записывает в ThreadsafeData.Instigator значение PackageData.GetInstigator(EReachability::Runtime)
2848 Записывает в ThreadsafeData.Generator значение PackageData.GetParentGenerator()
```

<a id="sym-1120466"></a>

## UE::Cook::FPackageDatas::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2852 · function

```
int32 UE::Cook::FPackageDatas::GetNumCooked()
```

AST · строки 2852–2860

```
2854 Объявляет — int32 Count = 0;
2855 Цикл — for (uint8 CookResult = 0; CookResult < (uint8)ECookResult::Count; ++CookResult)
2857   Обновляет Count операцией += с Monitor.GetNumCooked((ECookResult)CookResult)
2859 Возвращает Count
```

<a id="sym-1120467"></a>

## UE::Cook::FPackageDatas::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2862 · function

```
int32 UE::Cook::FPackageDatas::GetNumCooked(ECookResult CookResult)
```

Возвращает результат Monitor.GetNumCooked с аргументами CookResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2862–2865

```
2864 Возвращает Monitor.GetNumCooked(CookResult)
```

<a id="sym-1120468"></a>

## UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2867 · function

```
void UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform(const ITargetPlatform * Platform,TArray<FPackageData * > & SucceededPackages,TArray<FPackageData * > & FailedPackages)
```

AST · строки 2867–2881

```
2871 Вызывает LockAndEnumeratePackageDatas( [Platform, &SucceededPackages, &FailedPackages](FPackageData* PackageData) { FPackagePlatformData* PlatformData = PackageData->FindPlatformData(Platform); if (PlatformData && PlatformData->IsCommitted()) { ECookResult CookResults = PackageData->GetCookResults(Platform); (CookResults == ECookResult::Succeeded ? SucceededPackages : FailedPackages).Add(PackageData); } })
```

<a id="sym-1120469"></a>

## UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform::__anon7f3144f90702

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2873 · function

```
UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform::__anon7f3144f90702(FPackageData* PackageData)
```

Лямбда AST · строки 2873–2880

```
2872 Захват лямбды — [Platform, &SucceededPackages, &FailedPackages]
2874 Объявляет — FPackagePlatformData* PlatformData = PackageData->FindPlatformData(Platform);
2875 Если (PlatformData && PlatformData->IsCommitted())
2877   Объявляет — ECookResult CookResults = PackageData->GetCookResults(Platform);
2878   Вызывает (CookResults == ECookResult::Succeeded ? SucceededPackages : FailedPackages).Add(PackageData)
```

<a id="sym-1120470"></a>

## UE::Cook::FPackageDatas::Clear

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2883 · function

```
void UE::Cook::FPackageDatas::Clear()
```

AST · строки 2883–2908

```
2885 Объявляет — FWriteScopeLock ExistenceWriteLock(ExistenceLock);
2886 Вызывает PendingCookedPlatformDataLists.Empty()
2887 Вызывает RequestQueue.Empty()
2888 Вызывает SaveQueue.Empty()
2889 Вызывает AssignedToWorkerSet.Empty()
2890 Вызывает SaveStalledSet.Empty()
2891 Вызывает PackageNameToPackageData.Empty()
2892 Вызывает FileNameToPackageData.Empty()
2893 Вызывает CachedCookedPlatformDataObjects.Empty()
2896 Вызывает EnumeratePackageDatasWithinLock([](FPackageData* PackageData) { PackageData->ClearReferences(); })
2900 Вызывает EnumeratePackageDatasWithinLock([](FPackageData* PackageData) { PackageData->~FPackageData(); })
2904 Вызывает Allocator.Empty()
2907 Записывает в ShowInstigatorPackageData значение nullptr
```

<a id="sym-1120471"></a>

## UE::Cook::FPackageDatas::Clear::__anon7f3144f90802

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2897 · function

```
UE::Cook::FPackageDatas::Clear::__anon7f3144f90802(FPackageData* PackageData)
```

Лямбда AST · строки 2897–2899

```
2896 Захват лямбды — []
2898 Вызывает PackageData->ClearReferences()
```

<a id="sym-1120472"></a>

## UE::Cook::FPackageDatas::Clear::__anon7f3144f90902

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2901 · function

```
UE::Cook::FPackageDatas::Clear::__anon7f3144f90902(FPackageData* PackageData)
```

Лямбда AST · строки 2901–2903

```
2900 Захват лямбды — []
2902 Вызывает PackageData->~FPackageData()
```

<a id="sym-1120473"></a>

## UE::Cook::FPackageDatas::ClearCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2910 · function

```
void UE::Cook::FPackageDatas::ClearCookedPlatforms()
```

AST · строки 2910–2917

```
2912 Вызывает LockAndEnumeratePackageDatas([](FPackageData* PackageData) { PackageData->ResetReachable(EReachability::All); PackageData->ClearCookResults(); })
```

<a id="sym-1120474"></a>

## UE::Cook::FPackageDatas::ClearCookedPlatforms::__anon7f3144f90a02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2913 · function

```
UE::Cook::FPackageDatas::ClearCookedPlatforms::__anon7f3144f90a02(FPackageData* PackageData)
```

Лямбда AST · строки 2913–2916

```
2912 Захват лямбды — []
2914 Вызывает PackageData->ResetReachable(EReachability::All)
2915 Вызывает PackageData->ClearCookResults()
```

<a id="sym-1120475"></a>

## UE::Cook::FPackageDatas::ClearCookResultsForPackages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2919 · function

```
void UE::Cook::FPackageDatas::ClearCookResultsForPackages(const TSet<FName> & InPackages,const ITargetPlatform * TargetPlatform,int32 & InOutNumBaseGamePackages)
```

AST · строки 2919–2946

```
2922 Объявляет — int32 AffectedPackagesCount = 0;
2923 Вызывает LockAndEnumeratePackageDatas([InPackages, &AffectedPackagesCount, TargetPlatform](FPackageData* PackageData) { const FName& PackageName = PackageData->GetPackageName(); if (InPackages.Contains(PackageName)) { bool bCookAttempted; { FPackagePlatformData& PlatformData = PackageData->FindOrAddPlatformData(TargetPlatform); PlatformData.SetWhereCooked(EWhereCooked::ThisSession); bCookAttempted = PlatformData.IsCookAttempted(); } if (bCookAttempted) { PackageData->ClearCookResults(TargetPlatform); AffectedPackagesCount++; } } })
2942 Вызывает UE_LOGF(LogCook, Display, "Cleared the cook results of %d packages because ClearCookResultsForPackages requested them to be recooked.", AffectedPackagesCount)
2945 Обновляет InOutNumBaseGamePackages операцией -= с AffectedPackagesCount
```

<a id="sym-1120476"></a>

## UE::Cook::FPackageDatas::ClearCookResultsForPackages::__anon7f3144f90b02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2924 · function

```
UE::Cook::FPackageDatas::ClearCookResultsForPackages::__anon7f3144f90b02(FPackageData* PackageData)
```

Лямбда AST · строки 2924–2940

```
2923 Захват лямбды — [InPackages, &AffectedPackagesCount, TargetPlatform]
2925 Объявляет — const FName& PackageName = PackageData->GetPackageName();
2926 Если (InPackages.Contains(PackageName))
2928   Объявляет — bool bCookAttempted;
2930   Объявляет — FPackagePlatformData& PlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
2931   Вызывает PlatformData.SetWhereCooked(EWhereCooked::ThisSession)
2932   Записывает в bCookAttempted значение PlatformData.IsCookAttempted()
2934   Если (bCookAttempted)
2936     Вызывает PackageData->ClearCookResults(TargetPlatform)
2937     Операция — AffectedPackagesCount++
```

<a id="sym-1120477"></a>

## UE::Cook::FPackageDatas::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2948 · function

```
void UE::Cook::FPackageDatas::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 2948–2954

```
2950 Вызывает LockAndEnumeratePackageDatas([TargetPlatform](FPackageData* PackageData) { PackageData->OnRemoveSessionPlatform(TargetPlatform); })
```

<a id="sym-1120478"></a>

## UE::Cook::FPackageDatas::OnRemoveSessionPlatform::__anon7f3144f90c02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2951 · function

```
UE::Cook::FPackageDatas::OnRemoveSessionPlatform::__anon7f3144f90c02(FPackageData* PackageData)
```

Лямбда AST · строки 2951–2953

```
2950 Захват лямбды — [TargetPlatform]
2952 Вызывает PackageData->OnRemoveSessionPlatform(TargetPlatform)
```

<a id="sym-1120479"></a>

## UE::Cook::FPackageDatas::AddPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2959 · function

```
void UE::Cook::FPackageDatas::AddPendingCookedPlatformData(FPendingCookedPlatformData && Data)
```

AST · строки 2959–2968

```
2961 Если (PendingCookedPlatformDataLists.IsEmpty())
2963   Вызывает PendingCookedPlatformDataLists.Emplace()
2964   Вызывает PendingCookedPlatformDataLists.Last().Reserve(PendingPlatformDataReservationSize )
2966 Вызывает PendingCookedPlatformDataLists.First().Add(MoveTemp(Data))
2967 Операция — ++PendingCookedPlatformDataNum
```

<a id="sym-1120480"></a>

## UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2970 · function

```
TArray<FPendingCookedPlatformData * > UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas(UObject * Object)
```

AST · строки 2970–2983

```
2972 Вызывает check(Object)
2974 Объявляет — TArray<FPendingCookedPlatformData*> Results;
2975 Вызывает ForEachPendingCookedPlatformData([&Results, Object](FPendingCookedPlatformData& Data) { if (Data.Object.GetEvenIfUnreachable() == Object) { Results.Add(&Data); } })
2982 Возвращает Results
```

<a id="sym-1120481"></a>

## UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas::__anon7f3144f90d02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2976 · function

```
UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas::__anon7f3144f90d02(FPendingCookedPlatformData& Data)
```

Лямбда AST · строки 2976–2981

```
2975 Захват лямбды — [&Results, Object]
2977 Если (Data.Object.GetEvenIfUnreachable() == Object)
2979   Вызывает Results.Add(&Data)
```

<a id="sym-1120482"></a>

## UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 2985 · function

```
void UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas(bool bForce,double & LastCookableObjectTickTime,int32 & OutNumRetired)
```

AST с фрагментами · строки 2985–3120

```
2988 Записывает в OutNumRetired значение 0
2989 Если (PendingCookedPlatformDataNum == 0)
2991   Завершает вызов без значения
2994 Объявляет — double CurrentTime = FPlatformTime::Seconds();
2995 Если (!bForce)
3001   Если (CurrentTime < LastPollAsyncTime + GPollAsyncPeriod)
3003     Завершает вызов без значения
3006 Записывает в LastPollAsyncTime значение CurrentTime
3017 Объявляет — FPendingCookedPlatformDataContainer List = PendingCookedPlatformDataLists.PopFrontValue();
3018 Если (!bForce && List.IsEmpty())
3020   Завершает вызов без значения
3023 Если (bForce)
3027   Объявляет — constexpr float TimeSlice = 0.01f;
3028   Вызывает GShaderCompilingManager->ProcessAsyncResults(TimeSlice, false /* bBlockOnGlobalShaderCompletion */)
3035 Объявляет — static thread_local TOptional<UE::Cook::FScopedCookActivePackage> ActivePackageScope;
3036 Объявляет — std::atomic<int32> OpenScopeCount{ 0 };
3037 Объявляет — FDelegateHandle EventHandle = FAssetCompilingManager::Get().OnPackageScopeEvent().AddLambda( [&OpenScopeCount](UPackage* Package, bool bEntering) { if (bEntering) { // We need the scope to always be properly balanced check(!ActivePackageScope.IsSet()); ActivePackageScope.Emplace(Package->GetFName(), #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif ); OpenScopeCount.fetch_add(1, std::memory_order_relaxed); } else { ActivePackageScope.Reset(); OpenScopeCount.fetch_sub(1, std::memory_order_relaxed); } });
3059 Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(true)
3060 Вызывает FAssetCompilingManager::Get().OnPackageScopeEvent().Remove(EventHandle)
3062 Вызывает check(OpenScopeCount.load(std::memory_order_relaxed) == 0)
3064 Если (LastCookableObjectTickTime + TickCookableObjectsFrameTime <= CurrentTime)
3066   Вызывает UE_SCOPED_COOKTIMER(TickCookableObjects)
3067   Вызывает FTickableCookObject::TickObjects(static_cast<float>(CurrentTime - LastCookableObjectTickTime), false /* bTickComplete */)
3069   Записывает в LastCookableObjectTickTime значение CurrentTime
3072 Если (!bForce)
3074   Перебор — for (FPendingCookedPlatformData& Data : List)
3076     Если (Data.PollIsComplete())
3080       Операция — --PendingCookedPlatformDataNum
3081       Операция — ++OutNumRetired
3083     Иначе
3085       Записывает в Data.UpdatePeriodMultiplier значение FMath::Clamp(Data.UpdatePeriodMultiplier*2, 1, PendingPlatformDataMaxUpdatePeriod)
3087       Объявляет — int32 ContainerIndex = Data.UpdatePeriodMultiplier - 1;
3088       Цикл с условием — while (PendingCookedPlatformDataLists.Num() <= ContainerIndex)
3090         Вызывает PendingCookedPlatformDataLists.Emplace()
3091         Вызывает PendingCookedPlatformDataLists.Last().Reserve(PendingPlatformDataReservationSize)
3093       Вызывает PendingCookedPlatformDataLists[ContainerIndex].Add(MoveTemp(Data))
3097 Иначе
3101   Вызывает PendingCookedPlatformDataLists.AddFront(MoveTemp(List))
3102   Перебор — for (FPendingCookedPlatformDataContainer& ForceList : PendingCookedPlatformDataLists)
3104     Цикл — for (int32 Index = 0; Index < ForceList.Num(); )
3106       Объявляет — FPendingCookedPlatformData& Data = ForceList[Index];
3107       Если (Data.PollIsComplete())
3109         Вызывает ForceList.RemoveAtSwap(Index, EAllowShrinking::No)
3110         Операция — --PendingCookedPlatformDataNum
3111         Операция — ++OutNumRetired
3113       Иначе
3115         Операция — ++Index
```

<a id="sym-1120483"></a>

## UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas::__anon7f3144f90e02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3039 · function

```
UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas::__anon7f3144f90e02(UPackage* Package, bool bEntering)
```

Лямбда AST с фрагментами · строки 3039–3058

```
3038 Захват лямбды — [&OpenScopeCount]
3040 Если (bEntering)
3043   Вызывает check(!ActivePackageScope.IsSet())
3044   Фрагмент с неоднозначным синтаксисом — ActivePackageScope.Emplace(Package->GetFName(),
3045   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
3046     Объявляет — PackageAccessTrackingOps::NAME_CookerBuildObject #else FName()
3050   Фрагмент с неоднозначным синтаксисом — )
3050   Операция — ;
3051   Вызывает OpenScopeCount.fetch_add(1, std::memory_order_relaxed)
3053 Иначе
3055   Вызывает ActivePackageScope.Reset()
3056   Вызывает OpenScopeCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1120484"></a>

## UE::Cook::FPackageDatas::ClearCancelManager

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3122 · function

```
void UE::Cook::FPackageDatas::ClearCancelManager(FPackageData & PackageData)
```

AST · строки 3122–3136

```
3124 Вызывает ForEachPendingCookedPlatformData( [&PackageData](FPendingCookedPlatformData& PendingCookedPlatformData) { if (&PendingCookedPlatformData.PackageData == &PackageData) { if (!PendingCookedPlatformData.PollIsComplete()) { // Abandon it PendingCookedPlatformData.Release(); } } })
```

<a id="sym-1120485"></a>

## UE::Cook::FPackageDatas::ClearCancelManager::__anon7f3144f90f02

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3126 · function

```
UE::Cook::FPackageDatas::ClearCancelManager::__anon7f3144f90f02(FPendingCookedPlatformData& PendingCookedPlatformData)
```

Лямбда AST · строки 3126–3135

```
3125 Захват лямбды — [&PackageData]
3127 Если (&PendingCookedPlatformData.PackageData == &PackageData)
3129   Если (!PendingCookedPlatformData.PollIsComplete())
3132     Вызывает PendingCookedPlatformData.Release()
```

<a id="sym-1120486"></a>

## UE::Cook::FPackageDatas::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3138 · function

```
void UE::Cook::FPackageDatas::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 3138–3148

```
3140 Вызывает LockAndEnumeratePackageDatas([&Remap](FPackageData* PackageData) { PackageData->RemapTargetPlatforms(Remap); })
3144 Вызывает ForEachPendingCookedPlatformData([&Remap](FPendingCookedPlatformData& CookedPlatformData) { CookedPlatformData.RemapTargetPlatforms(Remap); })
```

<a id="sym-1120487"></a>

## UE::Cook::FPackageDatas::RemapTargetPlatforms::__anon7f3144f91002

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3141 · function

```
UE::Cook::FPackageDatas::RemapTargetPlatforms::__anon7f3144f91002(FPackageData* PackageData)
```

Лямбда AST · строки 3141–3143

```
3140 Захват лямбды — [&Remap]
3142 Вызывает PackageData->RemapTargetPlatforms(Remap)
```

<a id="sym-1120488"></a>

## UE::Cook::FPackageDatas::RemapTargetPlatforms::__anon7f3144f91102

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3145 · function

```
UE::Cook::FPackageDatas::RemapTargetPlatforms::__anon7f3144f91102(FPendingCookedPlatformData& CookedPlatformData)
```

Лямбда AST · строки 3145–3147

```
3144 Захват лямбды — [&Remap]
3146 Вызывает CookedPlatformData.RemapTargetPlatforms(Remap)
```

<a id="sym-1120489"></a>

## UE::Cook::FPackageDatas::DebugInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3150 · function

```
void UE::Cook::FPackageDatas::DebugInstigator(FPackageData & PackageData)
```

AST · строки 3150–3159

```
3152 Если (ShowInstigatorPackageData == &PackageData)
3154   Объявляет — TArray<FInstigator> Chain = CookOnTheFlyServer.GetInstigatorChain(PackageData.GetPackageName());
3155   Вызывает UE_LOGF(LogCook, Display, "Instigator chain of %ls: %ls", *PackageData.GetPackageName().ToString(), *UE::Cook::InstigatorChainToString(Chain))
3158 Вызывает UpdateThreadsafePackageData(PackageData)
```

<a id="sym-1120490"></a>

## UE::Cook::FRequestQueue::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3161 · function

```
void UE::Cook::FRequestQueue::Empty()
```

AST · строки 3161–3170

```
3163 Вызывает RestartedRequests.Empty()
3164 Вызывает DiscoveryQueue.Empty()
3165 Вызывает BuildDependencyDiscoveryQueue.Empty()
3166 Вызывает RequestClusters.Empty()
3167 Вызывает RequestFencePackageListeners.Empty()
3168 Вызывает NormalRequests.Empty()
3169 Вызывает UrgentRequests.Empty()
```

<a id="sym-1120491"></a>

## UE::Cook::FRequestQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3172 · function

```
bool UE::Cook::FRequestQueue::IsEmpty() const
```

AST · строки 3172–3175

```
3174 Возвращает Num() == 0
```

<a id="sym-1120492"></a>

## UE::Cook::FRequestQueue::Num

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3177 · function

```
uint32 UE::Cook::FRequestQueue::Num() const
```

AST · строки 3177–3185

```
3179 Объявляет — uint32 Count = RestartedRequests.Num() + ReadyRequestsNum();
3180 Перебор — for (const TUniquePtr<FRequestCluster>& RequestCluster : RequestClusters)
3182   Обновляет Count операцией += с RequestCluster->NumPackageDatas()
3184 Возвращает Count
```

<a id="sym-1120493"></a>

## UE::Cook::FRequestQueue::Contains

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3187 · function

```
bool UE::Cook::FRequestQueue::Contains(const FPackageData * InPackageData) const
```

AST · строки 3187–3203

```
3189 Объявляет — FPackageData* PackageData = const_cast<FPackageData*>(InPackageData);
3190 Если (RestartedRequests.Contains(PackageData) || NormalRequests.Contains(PackageData) || UrgentRequests.Contains(PackageData))
3193   Возвращает true
3195 Перебор — for (const TUniquePtr<FRequestCluster>& RequestCluster : RequestClusters)
3197   Если (RequestCluster->Contains(PackageData))
3199     Возвращает true
3202 Возвращает false
```

<a id="sym-1120494"></a>

## UE::Cook::FRequestQueue::RemoveRequestExceptFromCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3205 · function

```
uint32 UE::Cook::FRequestQueue::RemoveRequestExceptFromCluster(FPackageData * PackageData,FRequestCluster * ExceptFromCluster)
```

AST · строки 3205–3221

```
3207 Объявляет — uint32 OriginalNum = Num();
3208 Вызывает RestartedRequests.Remove(PackageData)
3209 Вызывает NormalRequests.Remove(PackageData)
3210 Вызывает UrgentRequests.Remove(PackageData)
3211 Перебор — for (TUniquePtr<FRequestCluster>& RequestCluster : RequestClusters)
3213   Если (RequestCluster.Get() != ExceptFromCluster)
3215     Вызывает RequestCluster->RemovePackageData(PackageData)
3218 Объявляет — uint32 Result = OriginalNum - Num();
3219 Вызывает check(Result == 0 || Result == 1)
3220 Возвращает Result
```

<a id="sym-1120495"></a>

## UE::Cook::FRequestQueue::RemoveRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3223 · function

```
uint32 UE::Cook::FRequestQueue::RemoveRequest(FPackageData * PackageData)
```

Возвращает результат RemoveRequestExceptFromCluster с аргументами PackageData, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3223–3226

```
3225 Возвращает RemoveRequestExceptFromCluster(PackageData, nullptr)
```

<a id="sym-1120496"></a>

## UE::Cook::FRequestQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3228 · function

```
uint32 UE::Cook::FRequestQueue::Remove(FPackageData * PackageData)
```

Возвращает результат RemoveRequest с аргументами PackageData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3228–3231

```
3230 Возвращает RemoveRequest(PackageData)
```

<a id="sym-1120497"></a>

## UE::Cook::FRequestQueue::IsReadyRequestsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3233 · function

```
bool UE::Cook::FRequestQueue::IsReadyRequestsEmpty() const
```

AST · строки 3233–3236

```
3235 Возвращает ReadyRequestsNum() == 0
```

<a id="sym-1120498"></a>

## UE::Cook::FRequestQueue::HasRequestsToExplore

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3238 · function

```
bool UE::Cook::FRequestQueue::HasRequestsToExplore() const
```

AST · строки 3238–3242

```
3240 Возвращает !RequestClusters.IsEmpty() | !RestartedRequests.IsEmpty() | !DiscoveryQueue.IsEmpty() | !BuildDependencyDiscoveryQueue.IsEmpty() | !RequestFencePackageListeners.IsEmpty()
```

<a id="sym-1120499"></a>

## UE::Cook::FRequestQueue::ReadyRequestsNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3244 · function

```
uint32 UE::Cook::FRequestQueue::ReadyRequestsNum() const
```

AST · строки 3244–3247

```
3246 Возвращает UrgentRequests.Num() + NormalRequests.Num()
```

<a id="sym-1120500"></a>

## UE::Cook::FRequestQueue::PopReadyRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3249 · function

```
FPackageData * UE::Cook::FRequestQueue::PopReadyRequest()
```

AST · строки 3249–3262

```
3251 Объявляет — FPackageData* PackageData = UrgentRequests.Pop();
3252 Если (PackageData)
3254   Возвращает PackageData
3256 Записывает в PackageData значение NormalRequests.Pop()
3257 Если (PackageData)
3259   Возвращает PackageData
3261 Возвращает nullptr
```

<a id="sym-1120501"></a>

## UE::Cook::FRequestQueue::AddRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3264 · function

```
void UE::Cook::FRequestQueue::AddRequest(FPackageData * PackageData,bool bForceUrgent)
```

Передаёт управление RestartedRequests.Add с аргументами PackageData. Сам вызов записан как отдельная инструкция.

AST · строки 3264–3267

```
3266 Вызывает RestartedRequests.Add(PackageData)
```

<a id="sym-1120502"></a>

## UE::Cook::FRequestQueue::AddReadyRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3269 · function

```
void UE::Cook::FRequestQueue::AddReadyRequest(FPackageData * PackageData,bool bForceUrgent)
```

AST · строки 3269–3279

```
3271 Если (bForceUrgent || PackageData->GetUrgency() > EUrgency::Normal)
3273   Вызывает UrgentRequests.Add(PackageData)
3275 Иначе
3277   Вызывает NormalRequests.Add(PackageData)
```

<a id="sym-1120503"></a>

## UE::Cook::FRequestQueue::UpdateUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3281 · function

```
void UE::Cook::FRequestQueue::UpdateUrgency(FPackageData * PackageData,EUrgency OldUrgency,EUrgency NewUrgency)
```

AST · строки 3281–3298

```
3283 Если (OldUrgency == EUrgency::Normal)
3285   Если (NormalRequests.Remove(PackageData) > 0)
3287     Вызывает UrgentRequests.Add(PackageData)
3290 Иначе
3292   Если (UrgentRequests.Remove(PackageData) > 0)
3294     Вызывает NormalRequests.Add(PackageData)
```

<a id="sym-1120504"></a>

## UE::Cook::FRequestQueue::AddRequestFenceListener

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3300 · function

```
void UE::Cook::FRequestQueue::AddRequestFenceListener(FName PackageName)
```

Передаёт управление RequestFencePackageListeners.Add с аргументами PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 3300–3303

```
3302 Вызывает RequestFencePackageListeners.Add(PackageName)
```

<a id="sym-1120505"></a>

## UE::Cook::FRequestQueue::NotifyRequestFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3305 · function

```
void UE::Cook::FRequestQueue::NotifyRequestFencePassed(FPackageDatas & PackageDatas)
```

AST · строки 3305–3320

```
3307 Перебор — for (FName PackageName : RequestFencePackageListeners)
3309   Объявляет — FPackageData* PackageData = PackageDatas.FindPackageDataByPackageName(PackageName);
3310   Если (PackageData)
3312     Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
3313     Если (GenerationHelper)
3315       Вызывает GenerationHelper->OnRequestFencePassed(PackageDatas.GetCookOnTheFlyServer())
3319 Вызывает RequestFencePackageListeners.Empty()
```

<a id="sym-1120506"></a>

## UE::Cook::FPoppedPackageDataScope::FPoppedPackageDataScope

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3322 · function

```
UE::Cook::FPoppedPackageDataScope::FPoppedPackageDataScope(FPackageData & InPackageData)
```

Границы Ctags · строки 3322–3327

```
3326 Пустое тело функции.
```

<a id="sym-1120507"></a>

## UE::Cook::FPoppedPackageDataScope::~FPoppedPackageDataScope

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3330 · function

```
UE::Cook::FPoppedPackageDataScope::~FPoppedPackageDataScope()
```

Передаёт управление PackageData.CheckInContainer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3330–3333

```
3332 Вызывает PackageData.CheckInContainer()
```

<a id="sym-1120508"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3336 · function

```
const TCHAR * UE::Cook::LexToString(ECachedCookedPlatformDataEvent Value)
```

AST · строки 3336–3354

```
3338 Выбор ветви — switch (Value)
3340   Ветка ECachedCookedPlatformDataEvent::None
3341     Возвращает TEXT("None")
3342   Ветка ECachedCookedPlatformDataEvent::BeginCacheForCookedPlatformDataCalled
3343     Возвращает TEXT("BeginCacheForCookedPlatformDataCalled")
3344   Ветка ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedCalled
3345     Возвращает TEXT("IsCachedCookedPlatformDataLoadedCalled")
3346   Ветка ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedReturnedTrue
3347     Возвращает TEXT("IsCachedCookedPlatformDataLoadedReturnedTrue")
3348   Ветка ECachedCookedPlatformDataEvent::ClearCachedCookedPlatformDataCalled
3349     Возвращает TEXT("ClearCachedCookedPlatformDataCalled")
3350   Ветка ECachedCookedPlatformDataEvent::ClearAllCachedCookedPlatformDataCalled
3351     Возвращает TEXT("ClearAllCachedCookedPlatformDataCalled")
3352   Ветка default
3352     Возвращает TEXT("Invalid")
```

<a id="sym-1120509"></a>

## UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsPostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3356 · function

```
void UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsPostGarbageCollect(const TSet<UObject * > & SaveQueueObjectsThatStillExist)
```

AST · строки 3356–3367

```
3359 Цикл — for (TMap<UObject*, FCachedCookedPlatformDataState>::TIterator Iter(this->CachedCookedPlatformDataObjects); Iter; ++Iter)
3362   Если (!SaveQueueObjectsThatStillExist.Contains(Iter->Key))
3364     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1120510"></a>

## UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsOnDestroyedOutsideOfGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3369 · function

```
void UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsOnDestroyedOutsideOfGC(const UObject * DestroyedObject)
```

Передаёт управление CachedCookedPlatformDataObjects.Remove с аргументами DestroyedObject. Сам вызов записан как отдельная инструкция.

AST · строки 3369–3372

```
3371 Вызывает CachedCookedPlatformDataObjects.Remove(DestroyedObject)
```

<a id="sym-1120511"></a>

## UE::Cook::FCachedCookedPlatformDataState::AddRefFrom

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3374 · function

```
void UE::Cook::FCachedCookedPlatformDataState::AddRefFrom(FPackageData * PackageData)
```

Передаёт управление PackageDatas.AddUnique с аргументами PackageData. Сам вызов записан как отдельная инструкция.

AST · строки 3374–3384

```
3383 Вызывает PackageDatas.AddUnique(PackageData)
```

<a id="sym-1120512"></a>

## UE::Cook::FCachedCookedPlatformDataState::ReleaseFrom

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3386 · function

```
void UE::Cook::FCachedCookedPlatformDataState::ReleaseFrom(FPackageData * PackageData)
```

Передаёт управление PackageDatas.Remove с аргументами PackageData. Сам вызов записан как отдельная инструкция.

AST · строки 3386–3389

```
3388 Вызывает PackageDatas.Remove(PackageData)
```

<a id="sym-1120513"></a>

## UE::Cook::FCachedCookedPlatformDataState::IsReferenced

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3391 · function

```
bool UE::Cook::FCachedCookedPlatformDataState::IsReferenced() const
```

AST · строки 3391–3394

```
3393 Возвращает !PackageDatas.IsEmpty()
```

<a id="sym-1120514"></a>

## UE::Cook::FCachedCookedPlatformDataState::Construct

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3396 · function

```
void UE::Cook::FCachedCookedPlatformDataState::Construct(UObject * Object)
```

AST · строки 3396–3400

```
3398 Записывает в WeakPtr значение Object
3399 Записывает в bInitialized значение true
```

<a id="sym-1120515"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3402 · function

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::Add(UObject * Object,const FCachedCookedPlatformDataState & Value)
```

Границы Ctags · строки 3402–3412

```
3405 Объявляет — FCachedCookedPlatformDataState* Existing = &Super::FindOrAdd(Object);
3406 Записывает в *Existing значение Value
3407 Если (!Existing->bInitialized)
3409   Вызывает Existing->Construct(Object)
3411 Возвращает *Existing
```

<a id="sym-1120516"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAdd

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3414 · function

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAdd(UObject * Object)
```

Границы Ctags · строки 3414–3427

```
3416 Объявляет — FCachedCookedPlatformDataState* Existing = &Super::FindOrAdd(Object);
3417 Если (!Existing->bInitialized)
3419   Вызывает Existing->Construct(Object)
3421 Если (!Existing->WeakPtr.Get())
3423   Вызывает Remove(Object)
3424   Записывает в Existing значение &Super::FindOrAdd(Object)
3426 Возвращает *Existing
```

<a id="sym-1120517"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::Find

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3429 · function

```
FCachedCookedPlatformDataState * UE::Cook::FMapOfCachedCookedPlatformDataState::Find(UObject * Object)
```

AST · строки 3429–3442

```
3431 Объявляет — FCachedCookedPlatformDataState* Existing = Super::Find(Object);
3432 Если (!Existing)
3434   Возвращает nullptr
3436 Если (!Existing->WeakPtr.Get())
3438   Вызывает Remove(Object)
3439   Возвращает nullptr
3441 Возвращает Existing
```

<a id="sym-1120518"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAddByHash

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3444 · function

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAddByHash(uint32 KeyHash,UObject * Object)
```

Границы Ctags · строки 3444–3457

```
3446 Объявляет — FCachedCookedPlatformDataState* Existing = &Super::FindOrAddByHash(KeyHash, Object);
3447 Если (!Existing->bInitialized)
3449   Вызывает Existing->Construct(Object)
3451 Если (!Existing->WeakPtr.Get())
3453   Вызывает Remove(Object)
3454   Записывает в Existing значение &Super::FindOrAddByHash(KeyHash, Object)
3456 Возвращает *Existing
```

<a id="sym-1120519"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindByHash

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.cpp, строка 3459 · function

```
FCachedCookedPlatformDataState * UE::Cook::FMapOfCachedCookedPlatformDataState::FindByHash(uint32 KeyHash,UObject * Object)
```

AST · строки 3459–3472

```
3461 Объявляет — FCachedCookedPlatformDataState* Existing = Super::FindByHash(KeyHash, Object);
3462 Если (!Existing)
3464   Возвращает nullptr
3466 Если (!Existing->WeakPtr.Get())
3468   Вызывает Remove(Object)
3469   Возвращает nullptr
3471 Возвращает Existing
```

<a id="sym-1120520"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 47 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FConstructPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120408)

<a id="sym-1120521"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 48 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FConstructPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120409)

<a id="sym-1120522"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 73 · prototype

```
const TCHAR * UE::Cook::LexToString(ECachedCookedPlatformDataEvent)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120508)

<a id="sym-1120523"></a>

## UE::Cook::FCachedCookedPlatformDataState::Construct

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 80 · prototype

```
void UE::Cook::FCachedCookedPlatformDataState::Construct(UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120514)

<a id="sym-1120524"></a>

## UE::Cook::FCachedCookedPlatformDataState::AddRefFrom

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 81 · prototype

```
void UE::Cook::FCachedCookedPlatformDataState::AddRefFrom(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120511)

<a id="sym-1120525"></a>

## UE::Cook::FCachedCookedPlatformDataState::ReleaseFrom

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 82 · prototype

```
void UE::Cook::FCachedCookedPlatformDataState::ReleaseFrom(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120512)

<a id="sym-1120526"></a>

## UE::Cook::FCachedCookedPlatformDataState::IsReferenced

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 83 · prototype

```
bool UE::Cook::FCachedCookedPlatformDataState::IsReferenced() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120513)

<a id="sym-1120527"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 108 · prototype

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::Add(UObject * Object,const FCachedCookedPlatformDataState & Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120515)

<a id="sym-1120528"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAdd

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 109 · prototype

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAdd(UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120516)

<a id="sym-1120529"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::Find

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 110 · prototype

```
FCachedCookedPlatformDataState * UE::Cook::FMapOfCachedCookedPlatformDataState::Find(UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120517)

<a id="sym-1120530"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAddByHash

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 111 · prototype

```
FCachedCookedPlatformDataState & UE::Cook::FMapOfCachedCookedPlatformDataState::FindOrAddByHash(uint32 TypeHash,UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120518)

<a id="sym-1120531"></a>

## UE::Cook::FMapOfCachedCookedPlatformDataState::FindByHash

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 112 · prototype

```
FCachedCookedPlatformDataState * UE::Cook::FMapOfCachedCookedPlatformDataState::FindByHash(uint32 TypeHash,UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120519)

<a id="sym-1120532"></a>

## UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 126 · function

```
UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter(UObject * InObject=nullptr)
```

AST · строки 126–130

```
128 Записывает в Object значение InObject
129 Записывает в ObjectFlags значение InObject ? InObject->GetFlags() : RF_NoFlags
```

<a id="sym-1120533"></a>

## UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 131 · function

```
UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter(FWeakObjectPtr && InObject)
```

AST · строки 131–136

```
133 Записывает в Object значение MoveTemp(InObject)
134 Объявляет — UObject* Ptr = Object.Get(true /* bEvenIfPendingKill */);
135 Записывает в ObjectFlags значение Ptr ? Ptr->GetFlags() : RF_NoFlags
```

<a id="sym-1120534"></a>

## UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 137 · function

```
UE::Cook::FCachedObjectInOuter::FCachedObjectInOuter(const FWeakObjectPtr & InObject)
```

AST · строки 137–142

```
139 Записывает в Object значение InObject
140 Объявляет — UObject* Ptr = Object.Get(true /* bEvenIfPendingKill */);
141 Записывает в ObjectFlags значение Ptr ? Ptr->GetFlags() : RF_NoFlags
```

<a id="sym-1120535"></a>

## UE::Cook::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 169 · prototype

```
UE::Cook::ENUM_CLASS_FLAGS(ESendFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1120536"></a>

## UE::Cook::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 193 · prototype

```
UE::Cook::ENUM_CLASS_FLAGS(EReachability)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1120537"></a>

## UE::Cook::FPackagePlatformData::FPackagePlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 211 · prototype

```
UE::Cook::FPackagePlatformData::FPackagePlatformData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120276)

<a id="sym-1120538"></a>

## UE::Cook::FPackagePlatformData::GetReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 216 · prototype

```
EReachability UE::Cook::FPackagePlatformData::GetReachability() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120877)

Комментарий исходника

```
Get or modify the Reachability for specified reachability bits. @see UE::Cook::EReachability.
```

<a id="sym-1120539"></a>

## UE::Cook::FPackagePlatformData::IsReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 217 · prototype

```
bool UE::Cook::FPackagePlatformData::IsReachable(EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120878)

<a id="sym-1120540"></a>

## UE::Cook::FPackagePlatformData::AddReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 218 · prototype

```
void UE::Cook::FPackagePlatformData::AddReachability(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120879)

<a id="sym-1120541"></a>

## UE::Cook::FPackagePlatformData::ClearReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 219 · prototype

```
void UE::Cook::FPackagePlatformData::ClearReachability(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120880)

<a id="sym-1120542"></a>

## UE::Cook::FPackagePlatformData::IsVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 222 · prototype

```
bool UE::Cook::FPackagePlatformData::IsVisitedByCluster(EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120881)

Комментарий исходника

```
Query/Modify whether the package has passed through a RequestCluster for all of the given Reachability bits.
```

<a id="sym-1120543"></a>

## UE::Cook::FPackagePlatformData::AddVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 223 · prototype

```
void UE::Cook::FPackagePlatformData::AddVisitedByCluster(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120882)

<a id="sym-1120544"></a>

## UE::Cook::FPackagePlatformData::ClearVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 224 · prototype

```
void UE::Cook::FPackagePlatformData::ClearVisitedByCluster(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120883)

<a id="sym-1120545"></a>

## UE::Cook::FPackagePlatformData::IsSaveTimedOut

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 227 · prototype

```
bool UE::Cook::FPackagePlatformData::IsSaveTimedOut() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120884)

Комментарий исходника

```
UPackage::Save was called on the package, but timedout and needs to be retried.
```

<a id="sym-1120546"></a>

## UE::Cook::FPackagePlatformData::SetSaveTimedOut

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 228 · prototype

```
void UE::Cook::FPackagePlatformData::SetSaveTimedOut(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120885)

<a id="sym-1120547"></a>

## UE::Cook::FPackagePlatformData::IsCookable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 231 · prototype

```
bool UE::Cook::FPackagePlatformData::IsCookable() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120886)

Комментарий исходника

```
Whether the package is allowed to cook. Initially true, may be set false during Cluster search.
```

<a id="sym-1120548"></a>

## UE::Cook::FPackagePlatformData::SetCookable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 232 · prototype

```
void UE::Cook::FPackagePlatformData::SetCookable(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120887)

<a id="sym-1120549"></a>

## UE::Cook::FPackagePlatformData::IsExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 238 · prototype

```
bool UE::Cook::FPackagePlatformData::IsExplorable() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120888)

Комментарий исходника

```
Whether the package is searchable for transitive dependencies during Cluster evaluation.
This can be true even if the package is not cookable. Initially true, may be set false during Cluster search
```

<a id="sym-1120550"></a>

## UE::Cook::FPackagePlatformData::SetExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 239 · prototype

```
void UE::Cook::FPackagePlatformData::SetExplorable(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120889)

<a id="sym-1120551"></a>

## UE::Cook::FPackagePlatformData::IsExplorableOverride

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 245 · prototype

```
bool UE::Cook::FPackagePlatformData::IsExplorableOverride() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120890)

Комментарий исходника

```
Whether the package, which might be set as not explorable from IsRequestCookable, is set to explorable
based on conditions discovered during the cook.
```

<a id="sym-1120552"></a>

## UE::Cook::FPackagePlatformData::SetExplorableOverride

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 246 · prototype

```
void UE::Cook::FPackagePlatformData::SetExplorableOverride(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120891)

<a id="sym-1120553"></a>

## UE::Cook::FPackagePlatformData::ResetReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 249 · prototype

```
void UE::Cook::FPackagePlatformData::ResetReachable(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120277)

Комментарий исходника

```
All flags modified by reachability calculations for the given Reachability bits are returned to default.
```

<a id="sym-1120554"></a>

## UE::Cook::FPackagePlatformData::MarkAsExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 254 · prototype

```
void UE::Cook::FPackagePlatformData::MarkAsExplorable()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120278)

Комментарий исходника

```
Mark platform as ExplorableOverride=true and reset all data necessary to reexplore it, including reachability.
Caller is responsible for marking it again as reachable.
```

<a id="sym-1120555"></a>

## UE::Cook::FPackagePlatformData::MarkCommittableForWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 257 · prototype

```
void UE::Cook::FPackagePlatformData::MarkCommittableForWorker(EReachability InReachability,FCookWorkerClient & CookWorkerClient)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120279)

Комментарий исходника

```
Called on CookWorkers to indicate reachable,cookable,etc for packages sent from Director.
```

<a id="sym-1120556"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallyUnmodifiedSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 263 · prototype

```
bool UE::Cook::FPackagePlatformData::IsIncrementallyUnmodifiedSet() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120892)

Комментарий исходника

```
Returns whether SetIncrementallyUnmodified has been called in the current cook session.
IncrementallyUnmodified like a TOptional tracks an unset state in addition to its value if set.
```

<a id="sym-1120557"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 268 · prototype

```
bool UE::Cook::FPackagePlatformData::IsIncrementallyUnmodified() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120893)

Комментарий исходника

```
The package was found to be unmodified in the current incremental cook.
Returns false if !IsIncrementallyUnmodifiedSet().
```

<a id="sym-1120558"></a>

## UE::Cook::FPackagePlatformData::SetIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 269 · prototype

```
void UE::Cook::FPackagePlatformData::SetIncrementallyUnmodified(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120894)

<a id="sym-1120559"></a>

## UE::Cook::FPackagePlatformData::ClearIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 271 · prototype

```
void UE::Cook::FPackagePlatformData::ClearIncrementallyUnmodified()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120895)

Комментарий исходника

```
Restore the value to its unset state (e.g. beginning a new cook session).
```

<a id="sym-1120560"></a>

## UE::Cook::FPackagePlatformData::GetWhereCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 279 · prototype

```
EWhereCooked UE::Cook::FPackagePlatformData::GetWhereCooked() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120898)

Комментарий исходника

```
Report which session cooked this package, if it was cooked. For packages cooked in the current session, or
or for packages not yet cooked, this is EWhereCooked::CurrentSession. For packages encountered during DLC
cooks but cooked in a different session, this result gives the category of that other session's relationship
to the current session, e.g. the BaseGame cook.
```

<a id="sym-1120561"></a>

## UE::Cook::FPackagePlatformData::SetWhereCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 280 · prototype

```
void UE::Cook::FPackagePlatformData::SetWhereCooked(EWhereCooked Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120899)

<a id="sym-1120562"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 286 · prototype

```
bool UE::Cook::FPackagePlatformData::IsIncrementallySkipped() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120896)

Комментарий исходника

```
The package was skipped in the current incremental cook. This might not be equal to IncrementallyUnmodified,
depending on packagewriter).
```

<a id="sym-1120563"></a>

## UE::Cook::FPackagePlatformData::SetIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 287 · prototype

```
void UE::Cook::FPackagePlatformData::SetIncrementallySkipped(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120897)

<a id="sym-1120564"></a>

## UE::Cook::FPackagePlatformData::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 289 · prototype

```
ECookResult UE::Cook::FPackagePlatformData::GetCookResults() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120900)

<a id="sym-1120565"></a>

## UE::Cook::FPackagePlatformData::IsCookAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 290 · prototype

```
bool UE::Cook::FPackagePlatformData::IsCookAttempted() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120901)

<a id="sym-1120566"></a>

## UE::Cook::FPackagePlatformData::IsCookSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 291 · prototype

```
bool UE::Cook::FPackagePlatformData::IsCookSucceeded() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120902)

<a id="sym-1120567"></a>

## UE::Cook::FPackagePlatformData::SetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 292 · prototype

```
void UE::Cook::FPackagePlatformData::SetCookResults(ECookResult Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120903)

<a id="sym-1120568"></a>

## UE::Cook::FPackagePlatformData::IsCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 294 · prototype

```
bool UE::Cook::FPackagePlatformData::IsCommitted() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120904)

<a id="sym-1120569"></a>

## UE::Cook::FPackagePlatformData::SetCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 295 · prototype

```
void UE::Cook::FPackagePlatformData::SetCommitted(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120905)

<a id="sym-1120570"></a>

## UE::Cook::FPackagePlatformData::NeedsCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 298 · prototype

```
bool UE::Cook::FPackagePlatformData::NeedsCommit(const ITargetPlatform * PlatformItBelongsTo,EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120280)

Комментарий исходника

```
Return if we need to commit for the given reachability - reachable but not yet cooked/committed.
```

<a id="sym-1120571"></a>

## UE::Cook::FPackagePlatformData::NeedsCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 299 · prototype

```
bool UE::Cook::FPackagePlatformData::NeedsCommit(const ITargetPlatform * PlatformItBelongsTo,ECookPhase CookPhase) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120907)

<a id="sym-1120572"></a>

## UE::Cook::FPackagePlatformData::NeedsCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 302 · prototype

```
bool UE::Cook::FPackagePlatformData::NeedsCooking(const ITargetPlatform * PlatformItBelongsTo) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120906)

Комментарий исходника

```
Return if we need to cook the package (Reachable for Runtime and not yet cooked), aka NeedsCommit(Runtime).
```

<a id="sym-1120573"></a>

## UE::Cook::FPackagePlatformData::IsRegisteredForCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 304 · prototype

```
bool UE::Cook::FPackagePlatformData::IsRegisteredForCachedObjectsInOuter() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120908)

<a id="sym-1120574"></a>

## UE::Cook::FPackagePlatformData::SetRegisteredForCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 305 · prototype

```
void UE::Cook::FPackagePlatformData::SetRegisteredForCachedObjectsInOuter(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120909)

<a id="sym-1120575"></a>

## UE::Cook::FPackagePlatformData::IsReportedToDirector

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 308 · prototype

```
bool UE::Cook::FPackagePlatformData::IsReportedToDirector()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120910)

Комментарий исходника

```
Only read/written on CookWorkers
```

<a id="sym-1120576"></a>

## UE::Cook::FPackagePlatformData::SetReportedToDirector

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 309 · prototype

```
void UE::Cook::FPackagePlatformData::SetReportedToDirector(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120911)

<a id="sym-1120577"></a>

## UE::Cook::FPackageData::FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 373 · prototype

```
UE::Cook::FPackageData::FPackageData(FPackageDatas & PackageDatas,const FName & InPackageName,const FName & InFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120281)

<a id="sym-1120578"></a>

## UE::Cook::FPackageData::~FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 374 · prototype

```
UE::Cook::FPackageData::~FPackageData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120282)

<a id="sym-1120579"></a>

## UE::Cook::FPackageData::operator new

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 375 · function

```
void * UE::Cook::FPackageData::operator new(size_t Size)
```

AST · строки 375–379

```
377 Вызывает checkf(false, TEXT("PackageDatas should be allocated using FPackageDatas.Allocator"))
378 Возвращает FMemory::Malloc(Size)
```

<a id="sym-1120580"></a>

## UE::Cook::FPackageData::operator new

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 380 · function

```
void * UE::Cook::FPackageData::operator new(size_t Size,void * PlacementNewPtr)
```

AST · строки 380–383

```
382 Возвращает PlacementNewPtr
```

<a id="sym-1120581"></a>

## UE::Cook::FPackageData::operator delete

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 384 · function

```
void UE::Cook::FPackageData::operator delete(void * Ptr,size_t Size)
```

AST · строки 384–387

```
386 Вызывает checkf(false, TEXT("PackageDatas should be freed using FPackageDatas.Allocator"))
```

<a id="sym-1120582"></a>

## UE::Cook::FPackageData::ClearReferences

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 393 · prototype

```
void UE::Cook::FPackageData::ClearReferences()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120283)

Комментарий исходника

```
ClearReferences is called on every PackageData before any packageDatas are deleted,
so references are still valid during ClearReferences
```

<a id="sym-1120583"></a>

## UE::Cook::FPackageData::FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 395 · prototype

```
UE::Cook::FPackageData::FPackageData(const FPackageData & other)
```

Явное объявление · строки 395–395

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1120584"></a>

## UE::Cook::FPackageData::FPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 396 · prototype

```
UE::Cook::FPackageData::FPackageData(FPackageData && other)
```

Явное объявление · строки 396–396

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1120585"></a>

## UE::Cook::FPackageData::operator =

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 397 · prototype

```
FPackageData & UE::Cook::FPackageData::operator =(const FPackageData & other)
```

Явное объявление · строки 397–397

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1120586"></a>

## UE::Cook::FPackageData::operator =

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 398 · prototype

```
FPackageData & UE::Cook::FPackageData::operator =(FPackageData && other)
```

Явное объявление · строки 398–398

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1120587"></a>

## UE::Cook::FPackageData::GetPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 400 · prototype

```
FPackageDatas & UE::Cook::FPackageData::GetPackageDatas() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120912)

<a id="sym-1120588"></a>

## UE::Cook::FPackageData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 403 · prototype

```
const FName & UE::Cook::FPackageData::GetPackageName() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120913)

Комментарий исходника

```
Return a copy of Package->GetName(). It is derived from the FileName if necessary, and is never modified.
```

<a id="sym-1120589"></a>

## UE::Cook::FPackageData::GetFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 409 · prototype

```
const FName & UE::Cook::FPackageData::GetFileName() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120914)

Комментарий исходника

```
Return a copy of the FileName containing the package, normalized as returned from MakeStandardFilename.
This field may change from e.g. *.umap to *.uasset if LoadPackage loads a different FileName for the
requested PackageName.
```

<a id="sym-1120590"></a>

## UE::Cook::FPackageData::GetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 415 · prototype

```
uint32 UE::Cook::FPackageData::GetLeafToRootRank() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120916)

Комментарий исходника

```
Get the LeafToRootRank that was found for this PackageData, if set. Returns MAX_uint32 if not yet set.
This value is not replicated to CookWorkers; each CookWorker calculates it individually during Pumploads.
```

<a id="sym-1120591"></a>

## UE::Cook::FPackageData::SetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 417 · prototype

```
void UE::Cook::FPackageData::SetLeafToRootRank(uint32 Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120917)

Комментарий исходника

```
Set the LeafToRootRank for this package data.
```

<a id="sym-1120592"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 421 · prototype

```
void UE::Cook::FPackageData::GetPlatformsNeedingCommit(ArrayType & OutPlatforms,ECookPhase CookPhase) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120918)

Комментарий исходника

```
Reset OutPlatforms and copy NeedsCommit platforms into it, for the given CookPhase (@see NeedsCommit).
```

<a id="sym-1120593"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommitNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 423 · prototype

```
int32 UE::Cook::FPackageData::GetPlatformsNeedingCommitNum(ECookPhase CookPhase) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120919)

Комментарий исходника

```
Number of platforms that would be returned by GetPlatformsNeedingCommit.
```

<a id="sym-1120594"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 427 · prototype

```
void UE::Cook::FPackageData::GetPlatformsNeedingCommit(ArrayType & OutPlatforms,EReachability Reachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120920)

Комментарий исходника

```
Reset OutPlatforms and copy NeedsCommit platforms into it, for the given Reachability (@see NeedsCommit).
```

<a id="sym-1120595"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommitNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 429 · prototype

```
int32 UE::Cook::FPackageData::GetPlatformsNeedingCommitNum(EReachability Reachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120284)

Комментарий исходника

```
Number of platforms that would be returned by GetPlatformsNeedingCommit.
```

<a id="sym-1120596"></a>

## UE::Cook::FPackageData::GetReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 433 · prototype

```
void UE::Cook::FPackageData::GetReachablePlatforms(EReachability InReachability,ArrayType & OutPlatforms) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120921)

Комментарий исходника

```
Reset OutPlatforms and copy current set of reachable platforms into it.
```

<a id="sym-1120597"></a>

## UE::Cook::FPackageData::IsPlatformVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 439 · prototype

```
bool UE::Cook::FPackageData::IsPlatformVisitedByCluster(const ITargetPlatform * Platform,EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120285)

Комментарий исходника

```
Return true if and only if the Platform has been visited by a cluster (and hence is reachable and explored)
for all of the requested Reachability bits.
```

<a id="sym-1120598"></a>

## UE::Cook::FPackageData::HasReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 445 · prototype

```
bool UE::Cook::FPackageData::HasReachablePlatforms(EReachability InReachability,const TArrayView<const ITargetPlatform * const> & Platforms) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120286)

Комментарий исходника

```
Return true if and only if every element of Platforms is currently reachable for all of the given
reachability bits. Returns true if Platforms is empty.
```

<a id="sym-1120599"></a>

## UE::Cook::FPackageData::AreAllReachablePlatformsVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 452 · prototype

```
bool UE::Cook::FPackageData::AreAllReachablePlatformsVisitedByCluster(EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120287)

Комментарий исходника

```
Return whether all Platforms that have been marked reachable for the given reachability property have also been
explored in an FRequestCluster for that reachability.
```

<a id="sym-1120600"></a>

## UE::Cook::FPackageData::GetUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 455 · prototype

```
EUrgency UE::Cook::FPackageData::GetUrgency() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120924)

Комментарий исходника

```
Get/Set the urgency of a package. Always EUrgency::Normal for pacakges that are not in progress.
```

<a id="sym-1120601"></a>

## UE::Cook::FPackageData::SetUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 456 · prototype

```
void UE::Cook::FPackageData::SetUrgency(EUrgency NewUrgency,ESendFlags SendFlags,bool bAllowUrgencyInIdle=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120293)

<a id="sym-1120602"></a>

## UE::Cook::FPackageData::RaiseUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 458 · prototype

```
void UE::Cook::FPackageData::RaiseUrgency(EUrgency NewUrgency,ESendFlags SendFlags,bool bAllowUrgencyInIdle=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120925)

Комментарий исходника

```
Set the Urgency iff the newurgency is greater than current.
```

<a id="sym-1120603"></a>

## UE::Cook::FPackageData::AddReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 461 · prototype

```
void UE::Cook::FPackageData::AddReachablePlatforms(FRequestCluster & RequestCluster,EReachability InReachability,TConstArrayView<const ITargetPlatform * > Platforms,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120289)

Комментарий исходника

```
Accessor for RequestClusters to add reachable platforms directly without modifying dependent data.
```

<a id="sym-1120604"></a>

## UE::Cook::FPackageData::QueueAsDiscovered

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 465 · prototype

```
void UE::Cook::FPackageData::QueueAsDiscovered(FInstigator && InInstigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency InUrgency)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120291)

Комментарий исходника

```
Add the given reachable platforms to this PackageData and send it back to Request state for exploration.
```

<a id="sym-1120605"></a>

## UE::Cook::FPackageData::ClearInProgressData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 471 · prototype

```
void UE::Cook::FPackageData::ClearInProgressData(EStateChangeReason StateChangeReason)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120299)

Комментарий исходника

```
Clear all the inprogress variables from the current PackageData. It is invalid to call this except when
the PackageData is transitioning out of InProgress.
```

<a id="sym-1120606"></a>

## UE::Cook::FPackageData::SetPlatformsCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 477 · prototype

```
void UE::Cook::FPackageData::SetPlatformsCooked(const TConstArrayView<const ITargetPlatform * > TargetPlatforms,const TConstArrayView<ECookResult> Succeeded,bool bInWasCookedThisSession=true)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120300)

Комментарий исходника

```
FindOrAdd each TargetPlatform and set its flags: CookAttempted=true, Succeeded=<given>.
In version that takes two arrays, TargetPlatforms and Succeeded must be the same length.
```

<a id="sym-1120607"></a>

## UE::Cook::FPackageData::SetPlatformsCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 479 · prototype

```
void UE::Cook::FPackageData::SetPlatformsCooked(const TConstArrayView<const ITargetPlatform * > TargetPlatforms,ECookResult Result,bool bInWasCookedThisSession=true)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120301)

<a id="sym-1120608"></a>

## UE::Cook::FPackageData::SetPlatformCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 481 · prototype

```
void UE::Cook::FPackageData::SetPlatformCooked(const ITargetPlatform * TargetPlatform,ECookResult Result,bool bInWasCookedThisSession=true)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120302)

<a id="sym-1120609"></a>

## UE::Cook::FPackageData::SetPlatformCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 483 · prototype

```
void UE::Cook::FPackageData::SetPlatformCommitted(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120303)

<a id="sym-1120610"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 489 · prototype

```
void UE::Cook::FPackageData::ClearCookResults(const TConstArrayView<const ITargetPlatform * > TargetPlatforms)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120304)

Комментарий исходника

```
FindOrAdd each TargetPlatform and set its flags: CookAttempted=false.
In Version that takes no TargetPlatform, CookAttempted is cleared from all existing platforms.
```

<a id="sym-1120611"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 490 · prototype

```
void UE::Cook::FPackageData::ClearCookResults()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120306)

<a id="sym-1120612"></a>

## UE::Cook::FPackageData::ClearCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 491 · prototype

```
void UE::Cook::FPackageData::ClearCookResults(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120307)

<a id="sym-1120613"></a>

## UE::Cook::FPackageData::ResetReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 493 · prototype

```
void UE::Cook::FPackageData::ResetReachable(EReachability InReachability)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120305)

Комментарий исходника

```
Clear reachable and related fields from all platforms for the given reachability bits.
```

<a id="sym-1120614"></a>

## UE::Cook::FPackageData::GetPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 496 · prototype

```
const TSortedMap<const ITargetPlatform *,FPackagePlatformData,TInlineAllocator<1>> & UE::Cook::FPackageData::GetPlatformDatas() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120308)

Комментарий исходника

```
Access the information about platforms interacted with by *this.
```

<a id="sym-1120615"></a>

## UE::Cook::FPackageData::GetPlatformDatasConstKeysMutableValues

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 498 · prototype

```
TSortedMap<const ITargetPlatform *,FPackagePlatformData,TInlineAllocator<1>> & UE::Cook::FPackageData::GetPlatformDatasConstKeysMutableValues()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120309)

<a id="sym-1120616"></a>

## UE::Cook::FPackageData::FindOrAddPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 501 · prototype

```
FPackagePlatformData & UE::Cook::FPackageData::FindOrAddPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120310)

Комментарий исходника

```
Add a platform if not already existing and return a writable pointer to its flags.
```

<a id="sym-1120617"></a>

## UE::Cook::FPackageData::FindPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 504 · prototype

```
FPackagePlatformData * UE::Cook::FPackageData::FindPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120311)

Комментарий исходника

```
Find a platform if it exists and return a writable pointer to its flags.
```

<a id="sym-1120618"></a>

## UE::Cook::FPackageData::FindPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 507 · prototype

```
const FPackagePlatformData * UE::Cook::FPackageData::FindPlatformData(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120312)

Комментарий исходника

```
Find a platform if it exists and return a writable pointer to its flags.
```

<a id="sym-1120619"></a>

## UE::Cook::FPackageData::HasAnyCookedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 510 · prototype

```
bool UE::Cook::FPackageData::HasAnyCookedPlatform() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120313)

Комментарий исходника

```
Return true if and only if at least one platform has been cooked.
```

<a id="sym-1120620"></a>

## UE::Cook::FPackageData::HasAnyCommittedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 513 · prototype

```
bool UE::Cook::FPackageData::HasAnyCommittedPlatforms() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120315)

Комментарий исходника

```
Return true if and only if at least one platform has been committed.
```

<a id="sym-1120621"></a>

## UE::Cook::FPackageData::HasAnyCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 519 · prototype

```
bool UE::Cook::FPackageData::HasAnyCookedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms,bool bIncludeFailed) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120317)

Комментарий исходника

```
Return true if and only if at least one element of Platforms has been cooked, and with its
succeeded flag set to true if bIncludeFailed is false. Returns false if Platforms is empty.
```

<a id="sym-1120622"></a>

## UE::Cook::FPackageData::HasAllCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 524 · prototype

```
bool UE::Cook::FPackageData::HasAllCookedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms,bool bIncludeFailed) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120318)

Комментарий исходника

```
Return true if and only if every element of Platforms has been cooked, and with its succeeded
flag set to true if bIncludeFailed is false. Returns true if Platforms is empty.
```

<a id="sym-1120623"></a>

## UE::Cook::FPackageData::HasCookedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 529 · prototype

```
bool UE::Cook::FPackageData::HasCookedPlatform(const ITargetPlatform * Platform,bool bIncludeFailed) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120319)

Комментарий исходника

```
Return true if and only if the given Platform has been cooked, and with its succeeded flag
set to true if bIncludeFailed is false.
```

<a id="sym-1120624"></a>

## UE::Cook::FPackageData::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 534 · prototype

```
ECookResult UE::Cook::FPackageData::GetCookResults(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120320)

Комментарий исходника

```
Return the CookResult for the given platform.  If the platform has not been cooked,
returns ECookResult::NotAttempted, otherwise returns whatever result has been set.
```

<a id="sym-1120625"></a>

## UE::Cook::FPackageData::GetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 536 · prototype

```
ESuppressCookReason UE::Cook::FPackageData::GetSuppressCookReason() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120926)

Комментарий исходника

```
Get/Set the SuppressCookReason for the package. Defaults to ESuppressCookReason::NotSuppressed.
```

<a id="sym-1120626"></a>

## UE::Cook::FPackageData::SetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 538 · prototype

```
void UE::Cook::FPackageData::SetSuppressCookReason(ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120927)

Комментарий исходника

```
Get/Set the SuppressCookReason for the package. Defaults to ESuppressCookReason::NotSuppressed.
```

<a id="sym-1120627"></a>

## UE::Cook::FPackageData::HasAllCommittedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 540 · prototype

```
bool UE::Cook::FPackageData::HasAllCommittedPlatforms(const TArrayView<const ITargetPlatform * const> & Platforms) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120321)

Комментарий исходника

```
Return true iff every element of Platforms has been committed. Returns true if Platforms is empty.
```

<a id="sym-1120628"></a>

## UE::Cook::FPackageData::HasCommittedPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 542 · prototype

```
bool UE::Cook::FPackageData::HasCommittedPlatform(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120322)

Комментарий исходника

```
Return true if and only if the given Platform has been committed.
```

<a id="sym-1120629"></a>

## UE::Cook::FPackageData::GetPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 548 · prototype

```
UPackage * UE::Cook::FPackageData::GetPackage() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120323)

Комментарий исходника

```
Return the package pointer. By contract it will be non-null if and only if the PackageData's state is
>= EPackageState::Load.
```

<a id="sym-1120630"></a>

## UE::Cook::FPackageData::SetPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 550 · prototype

```
void UE::Cook::FPackageData::SetPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120324)

Комментарий исходника

```
Set the package pointer. Caller is responsible for maintaining the contract for this field.
```

<a id="sym-1120631"></a>

## UE::Cook::FPackageData::GetState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 553 · prototype

```
EPackageState UE::Cook::FPackageData::GetState() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120325)

Комментарий исходника

```
Return the current PackageState
```

<a id="sym-1120632"></a>

## UE::Cook::FPackageData::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 565 · prototype

```
void UE::Cook::FPackageData::SendToState(EPackageState NextState,ESendFlags SendFlags,EStateChangeReason ReleaseSaveReason)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120327)

Комментарий исходника

```
Set the PackageData's state to the given state, remove and add of from the appropriate queues, and destroy,
create, and verify the appropriate state-specific data.

@param NextState The destination state
@param SendFlags Behavior for how the PackageData should be added/removed from the queues corresponding to
                 the new and old states. Callers may want to manage queue membership directly for better
                 performance; removing from the middle is more expensive than popping from the front.
                 See definition of ESendFlags for a description of the behavior controlled by SendFlags.
@param ReleaseSaveReason Explanation for why the state is changing, used for debugging.
```

<a id="sym-1120633"></a>

## UE::Cook::FPackageData::Stall

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 571 · prototype

```
void UE::Cook::FPackageData::Stall(EPackageState TargetState,ESendFlags SendFlags)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120330)

Комментарий исходника

```
Stall the package into the target stalled state, if it is in a valid source state for the target stalled state.
Does nothing if not in a valid source state. SendFlags are passed into SendToState.
```

<a id="sym-1120634"></a>

## UE::Cook::FPackageData::UnStall

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 577 · prototype

```
void UE::Cook::FPackageData::UnStall(ESendFlags SendFlags)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120331)

Комментарий исходника

```
If the package is in a stalled state, returns the package to the active state that is a source state for that
stalled state. Does nothing if not in a valid source state.SendFlags are passed into SendToState.
```

<a id="sym-1120635"></a>

## UE::Cook::FPackageData::IsStalled

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 580 · prototype

```
bool UE::Cook::FPackageData::IsStalled() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120332)

Комментарий исходника

```
Return whether the package is in one of the stalled states.
```

<a id="sym-1120636"></a>

## UE::Cook::FPackageData::CheckInContainer

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 583 · prototype

```
void UE::Cook::FPackageData::CheckInContainer() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120333)

Комментарий исходника

```
Debug-only code to assert that this PackageData is contained by the container matching its current state.
```

<a id="sym-1120637"></a>

## UE::Cook::FPackageData::IsInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 589 · prototype

```
bool UE::Cook::FPackageData::IsInProgress() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120334)

Комментарий исходника

```
Return true if and only if this PackageData is InProgress in the current CookOnTheFlyServer session.
Some data is allocated/destroyed/verified when moving in and out of InProgress.
InProgress means the CookOnTheFlyServer will in the future decide to cook, failtocook, or skip the PackageData.
```

<a id="sym-1120638"></a>

## UE::Cook::FPackageData::IsInStateProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 592 · prototype

```
bool UE::Cook::FPackageData::IsInStateProperty(EPackageStateProperty Property) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120335)

Комментарий исходника

```
Return true if the Package's current state is in the given Property Group
```

<a id="sym-1120639"></a>

## UE::Cook::FPackageData::GetCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 599 · prototype

```
FCompletionCallback & UE::Cook::FPackageData::GetCompletionCallback()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120359)

Комментарий исходника

```
Get a reference to the currently set callback, to e.g. move it into a local variable during execution.
```

<a id="sym-1120640"></a>

## UE::Cook::FPackageData::AddCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 604 · prototype

```
void UE::Cook::FPackageData::AddCompletionCallback(TConstArrayView<const ITargetPlatform * > TargetPlatforms,FCompletionCallback && InCompletionCallback)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120360)

Комментарий исходника

```
Add the given callback into this PackageData's callback field. It is invalid to call this function with a
non-empty callback if this PackageData already has a CompletionCallback.
```

<a id="sym-1120641"></a>

## UE::Cook::FPackageData::SetIsCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 608 · prototype

```
void UE::Cook::FPackageData::SetIsCookLast(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120294)

Комментарий исходника

```
Get/Set whether the package has been marked for cooking after all other packages, via -cooklast
```

<a id="sym-1120642"></a>

## UE::Cook::FPackageData::GetIsCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 609 · prototype

```
bool UE::Cook::FPackageData::GetIsCookLast() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120928)

<a id="sym-1120643"></a>

## UE::Cook::FPackageData::GetIsVisited

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 615 · prototype

```
bool UE::Cook::FPackageData::GetIsVisited() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120929)

Комментарий исходника

```
Get/Set a visited flag used when searching graphs of PackageData. User of the graph is responsible for 
setting the bIsVisited flag back to empty when graph operations are done.
```

<a id="sym-1120644"></a>

## UE::Cook::FPackageData::SetIsVisited

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 616 · prototype

```
void UE::Cook::FPackageData::SetIsVisited(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120930)

<a id="sym-1120645"></a>

## UE::Cook::FPackageData::GetLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 623 · prototype

```
const FBuildResultDependenciesMap * UE::Cook::FPackageData::GetLoadDependencies() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120364)

Комментарий исходника

```
Return the LoadDependencies if they have been created, otherwise nullptr. LoadDependencies are stored in the
incremental cook oplog and are used by CookRequestCluster to test invalidation of previous cookresults for the
package and for other packages that have the package as a transitive build dependency.
```

<a id="sym-1120646"></a>

## UE::Cook::FPackageData::CreateLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 625 · prototype

```
void UE::Cook::FPackageData::CreateLoadDependencies()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120365)

Комментарий исходника

```
Calculate the LoadDependencies if not already created.
```

<a id="sym-1120647"></a>

## UE::Cook::FPackageData::ClearLoadDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 626 · prototype

```
void UE::Cook::FPackageData::ClearLoadDependencies()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120366)

<a id="sym-1120648"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 632 · prototype

```
TArray<FCachedObjectInOuter> & UE::Cook::FPackageData::GetCachedObjectsInOuter()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120367)

Комментарий исходника

```
The list of objects inside the package.  Only non-empty during saving; it is populated on demand by
TryCreateObjectCache and is cleared when leaving the save state.
```

<a id="sym-1120649"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 633 · prototype

```
const TArray<FCachedObjectInOuter> & UE::Cook::FPackageData::GetCachedObjectsInOuter() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120368)

<a id="sym-1120650"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuterPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 636 · prototype

```
void UE::Cook::FPackageData::GetCachedObjectsInOuterPlatforms(ArrayType & OutPlatforms) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120931)

Комментарий исходника

```
The list of platforms that were recorded as NeedsCooking when CachedObjeObjectsInOuter was recorded.
```

<a id="sym-1120651"></a>

## UE::Cook::FPackageData::CheckObjectCacheEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 639 · prototype

```
void UE::Cook::FPackageData::CheckObjectCacheEmpty() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120369)

Комментарий исходника

```
Validate that the CachedObjectsInOuter-dependent variables are empty, when entering save.
```

<a id="sym-1120652"></a>

## UE::Cook::FPackageData::CreateObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 641 · prototype

```
void UE::Cook::FPackageData::CreateObjectCache()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120370)

Комментарий исходника

```
Populate CachedObjectsInOuter if not already populated. Invalid to call except when in the save state.
```

<a id="sym-1120653"></a>

## UE::Cook::FPackageData::CreateObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 643 · prototype

```
void UE::Cook::FPackageData::CreateObjectCache(TArray<FCachedObjectInOuter> & OutBuffer,UPackage * Package)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120371)

Комментарий исходника

```
Populate OutBuffer with all objects from the given Package; filters out objects not relevant to the cook.
```

<a id="sym-1120654"></a>

## UE::Cook::FPackageData::RefreshObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 649 · prototype

```
EPollStatus UE::Cook::FPackageData::RefreshObjectCache(bool & bOutFoundNewObjects)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120373)

Комментарий исходника

```
Look for new Objects that were created during BeginCacheForCookedPlatformData calls, and if found add
them to the ObjectCache and set state so that we call BeginCacheForCookedPlatformData on the new objects.
ErrorExits if this creation of new objects happens too many times.
```

<a id="sym-1120655"></a>

## UE::Cook::FPackageData::ClearObjectCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 651 · prototype

```
void UE::Cook::FPackageData::ClearObjectCache()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120374)

Комментарий исходника

```
Clear the CachedObjectsInOuter list, when e.g. leaving the save state.
```

<a id="sym-1120656"></a>

## UE::Cook::FPackageData::GetNumPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 653 · prototype

```
const int32 & UE::Cook::FPackageData::GetNumPendingCookedPlatformData() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120375)

<a id="sym-1120657"></a>

## UE::Cook::FPackageData::GetNumPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 654 · prototype

```
int32 & UE::Cook::FPackageData::GetNumPendingCookedPlatformData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120376)

<a id="sym-1120658"></a>

## UE::Cook::FPackageData::GetCookedPlatformDataNextIndex

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 655 · prototype

```
const int32 & UE::Cook::FPackageData::GetCookedPlatformDataNextIndex() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120377)

<a id="sym-1120659"></a>

## UE::Cook::FPackageData::GetCookedPlatformDataNextIndex

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 656 · prototype

```
int32 & UE::Cook::FPackageData::GetCookedPlatformDataNextIndex()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120378)

<a id="sym-1120660"></a>

## UE::Cook::FPackageData::GetNumRetriesBeginCacheOnObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 657 · prototype

```
int32 & UE::Cook::FPackageData::GetNumRetriesBeginCacheOnObjects()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120379)

<a id="sym-1120661"></a>

## UE::Cook::FPackageData::GetMaxNumRetriesBeginCacheOnObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 658 · prototype

```
int32 UE::Cook::FPackageData::GetMaxNumRetriesBeginCacheOnObjects()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120380)

<a id="sym-1120662"></a>

## UE::Cook::FPackageData::GetHasSaveCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 661 · prototype

```
bool UE::Cook::FPackageData::GetHasSaveCache() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120932)

Комментарий исходника

```
Get/Set the flag for whether CachedObjectsInOuter is populated. Always false except during save state.
```

<a id="sym-1120663"></a>

## UE::Cook::FPackageData::SetHasSaveCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 662 · prototype

```
void UE::Cook::FPackageData::SetHasSaveCache(bool Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120933)

<a id="sym-1120664"></a>

## UE::Cook::FPackageData::GetSaveSubState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 668 · prototype

```
ESaveSubState UE::Cook::FPackageData::GetSaveSubState() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120934)

Комментарий исходника

```
Get/Set the SubState within EPackageState::Save. Outside of EPackageStateProperty::Saving it is always
ESaveSubState::StartSave, and is ignored and logs an error if attempting to set to any other value.
```

<a id="sym-1120665"></a>

## UE::Cook::FPackageData::SetSaveSubState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 669 · prototype

```
void UE::Cook::FPackageData::SetSaveSubState(ESaveSubState Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120381)

<a id="sym-1120666"></a>

## UE::Cook::FPackageData::SetSaveSubStateComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 671 · prototype

```
void UE::Cook::FPackageData::SetSaveSubStateComplete(ESaveSubState Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120382)

Комментарий исходника

```
Set the SaveSubState to the next state after Value.
```

<a id="sym-1120667"></a>

## UE::Cook::FPackageData::UpdateSaveAfterGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 677 · prototype

```
void UE::Cook::FPackageData::UpdateSaveAfterGarbageCollect(bool & bOutDemote)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120388)

Комментарий исходника

```
Check whether savestate contracts on the PackageData were invalidated by by e.g. garbage collection.
Request demotion if so unless we have a contract to keep it, in which case it is fixed up.
```

<a id="sym-1120668"></a>

## UE::Cook::FPackageData::HasPrepareSaveFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 680 · prototype

```
bool UE::Cook::FPackageData::HasPrepareSaveFailed() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120935)

Комментарий исходника

```
Get/Set the flag for whether PrepareSave has been called and returned an error.
```

<a id="sym-1120669"></a>

## UE::Cook::FPackageData::SetHasPrepareSaveFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 681 · prototype

```
void UE::Cook::FPackageData::SetHasPrepareSaveFailed(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120936)

<a id="sym-1120670"></a>

## UE::Cook::FPackageData::IsPrepareSaveRequiresGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 683 · prototype

```
bool UE::Cook::FPackageData::IsPrepareSaveRequiresGC() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120937)

<a id="sym-1120671"></a>

## UE::Cook::FPackageData::SetIsPrepareSaveRequiresGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 684 · prototype

```
void UE::Cook::FPackageData::SetIsPrepareSaveRequiresGC(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120938)

<a id="sym-1120672"></a>

## UE::Cook::FPackageData::CheckCookedPlatformDataEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 687 · prototype

```
void UE::Cook::FPackageData::CheckCookedPlatformDataEmpty() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120383)

Комментарий исходника

```
Validate that the BeginCacheForCookedPlatformData-dependent fields are empty, when entering save.
```

<a id="sym-1120673"></a>

## UE::Cook::FPackageData::ClearCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 692 · prototype

```
void UE::Cook::FPackageData::ClearCookedPlatformData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120384)

Комментарий исходника

```
Clear the BeginCacheForCookedPlatformData-dependent fields, when leaving save.
Caller must have already executed any required cancellation steps to avoid dangling pending operations.
```

<a id="sym-1120674"></a>

## UE::Cook::FPackageData::GetMonitorCookResult

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 695 · prototype

```
ECookResult UE::Cook::FPackageData::GetMonitorCookResult() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120939)

Комментарий исходника

```
Get/Set the Monitor's flag that counts whether this PackageData has finished cooking and with what result.
```

<a id="sym-1120675"></a>

## UE::Cook::FPackageData::SetMonitorCookResult

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 696 · prototype

```
void UE::Cook::FPackageData::SetMonitorCookResult(ECookResult Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120940)

<a id="sym-1120676"></a>

## UE::Cook::FPackageData::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 699 · prototype

```
void UE::Cook::FPackageData::OnRemoveSessionPlatform(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120385)

Комментарий исходника

```
Remove all data about the given platform from all fields in this PackageData.
```

<a id="sym-1120677"></a>

## UE::Cook::FPackageData::HasReferencedObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 702 · prototype

```
bool UE::Cook::FPackageData::HasReferencedObjects() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120386)

Комментарий исходника

```
Report whether this PackageData holds references to UObjects and would be affected by GarbageCollection.
```

<a id="sym-1120678"></a>

## UE::Cook::FPackageData::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 705 · prototype

```
void UE::Cook::FPackageData::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120387)

Комментарий исходника

```
Swap all ITargetPlatform* stored on this instance according to the mapping in @param Remap.
```

<a id="sym-1120679"></a>

## UE::Cook::FPackageData::GetPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 711 · prototype

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackageData::GetPackagePreloader() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120361)

Комментарий исходника

```
Return the PackagePreloader if it already exists, otherwise return nullptr.
```

<a id="sym-1120680"></a>

## UE::Cook::FPackageData::CreatePackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 713 · prototype

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackageData::CreatePackagePreloader()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120362)

Комментарий исходника

```
Create the PackagePreloader if it does not already exist and return a non-null TRefCountPtr to it.
```

<a id="sym-1120681"></a>

## UE::Cook::FPackageData::OnPackagePreloaderDestroyed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 715 · prototype

```
void UE::Cook::FPackageData::OnPackagePreloaderDestroyed(FPackagePreloader & InPackagePreloader)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120363)

Комментарий исходника

```
Helper function for ~FPackagePreloader: clear the pointer this->PackagePreloader.
```

<a id="sym-1120682"></a>

## UE::Cook::FPackageData::GetGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 722 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetGenerationHelper() const
```

Комментарий исходника

```
Return the GenerationHelper if it already exists, otherwise return nullptr.
```

<a id="sym-1120683"></a>

## UE::Cook::FPackageData::GetGenerationHelperIfValid

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 727 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetGenerationHelperIfValid()
```

Комментарий исходника

```
Return the GenerationHelper if it already exists and is initialized and is valid. If not initialized,
load the package to initialize it. If it is not valid after initialization, return nullptr.
```

<a id="sym-1120684"></a>

## UE::Cook::FPackageData::CreateUninitializedGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 729 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::CreateUninitializedGenerationHelper()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120396)

Комментарий исходника

```
Return the GenerationHelper if it already exists, otherwise create it without calling Initialize.
```

<a id="sym-1120685"></a>

## UE::Cook::FPackageData::TryCreateValidGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 736 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::TryCreateValidGenerationHelper(bool bCookedPlatformDataIsLoaded,bool & bOutNeedWaitForIsLoaded)
```

Комментарий исходника

```
Return the GenerationHelper if it already exists, otherwise load the package and check all the objects
to see whether any of them have a registered CookPackageSplitter. If a split object exists, create the
GenerationHelper and return it. Otherwise return nullptr. If the splitter requires it, also return nullptr
if the caller needs to call IsCachedCookedPlatformDataLoaded before creation.
```

<a id="sym-1120686"></a>

## UE::Cook::FPackageData::OnGenerationHelperDestroyed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 739 · prototype

```
void UE::Cook::FPackageData::OnGenerationHelperDestroyed(FGenerationHelper & InGenerationHelper)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120399)

Комментарий исходника

```
Helper function for ~FGenerationHelper: clear the pointer this->GenerationHelper.
```

<a id="sym-1120687"></a>

## UE::Cook::FPackageData::IsGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 741 · prototype

```
bool UE::Cook::FPackageData::IsGenerated() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120941)

Комментарий исходника

```
Return whether the PackageData is a generated package created by a owning generator PackageData.
```

<a id="sym-1120688"></a>

## UE::Cook::FPackageData::SetGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 743 · prototype

```
void UE::Cook::FPackageData::SetGenerated(FName InParentGenerator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120390)

Комментарий исходника

```
Mark that the PackageData is a generated package created by a ParentGenerator.
```

<a id="sym-1120689"></a>

## UE::Cook::FPackageData::GetParentGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 745 · prototype

```
FName UE::Cook::FPackageData::GetParentGenerator() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120942)

Комментарий исходника

```
Return the name of the generator package that generates this package, or NAME_None if not IsGenerated.
```

<a id="sym-1120690"></a>

## UE::Cook::FPackageData::SetParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 750 · prototype

```
void UE::Cook::FPackageData::SetParentGenerationHelper(FGenerationHelper * InGenerationHelper,EStateChangeReason StateChangeReason,FCookGenerationInfo * InfoOfPackageInGenerator=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120392)

Комментарий исходника

```
Set the owning generator PackageData. Only valid to call with non-null if SetGenerated() has been called. Keeps
the GenerationHelper referenced until SetParentGenerationHelper(nullptr) is called.
```

<a id="sym-1120691"></a>

## UE::Cook::FPackageData::GetParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 753 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetParentGenerationHelper() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120391)

Комментарий исходника

```
Return the ParentGenerator's GenerationHelper if the pointer to it has already been set on this.
```

<a id="sym-1120692"></a>

## UE::Cook::FPackageData::GetOrFindParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 759 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetOrFindParentGenerationHelper()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120393)

Комментарий исходника

```
Return the ParentGenerator's GenerationHelper if the pointer to it has already been set on this, otherwise
look for it on the ParentGenerator by calling GetGenerationHelper, and if found, store a reference to it
and return it, otherwise return null.
```

<a id="sym-1120693"></a>

## UE::Cook::FPackageData::GetOrFindParentGenerationHelperNoCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 765 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::GetOrFindParentGenerationHelperNoCache()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120394)

Комментарий исходника

```
Return the ParentGenerator's GenerationHelper if the pointer to it has already been set on this, otherwise
look for it on the ParentGenerator by calling GetGenerationHelper, return the found generator or null.
Does not cache the found generator on this if found.
```

<a id="sym-1120694"></a>

## UE::Cook::FPackageData::TryCreateValidParentGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 770 · prototype

```
TRefCountPtr<FGenerationHelper> UE::Cook::FPackageData::TryCreateValidParentGenerationHelper()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120395)

Комментарий исходника

```
Return the ParentGenerator's GenerationHelper if the pointer to it has already been set on this, otherwise
try to find or create it by calling TryCreateValidGenerationHelper on the ParentGenerator.
```

<a id="sym-1120695"></a>

## UE::Cook::FPackageData::DoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 776 · prototype

```
ICookPackageSplitter::EGeneratedRequiresGenerator UE::Cook::FPackageData::DoesGeneratedRequireGenerator() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120943)

Комментарий исходника

```
Get/Set the package's parent's CookPackageSplitter's value for DoesGeneratedRequireGenerator.
Should only be called for generated packages.
```

<a id="sym-1120696"></a>

## UE::Cook::FPackageData::SetDoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 777 · prototype

```
void UE::Cook::FPackageData::SetDoesGeneratedRequireGenerator(ICookPackageSplitter::EGeneratedRequiresGenerator Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120944)

<a id="sym-1120697"></a>

## UE::Cook::FPackageData::GetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 785 · prototype

```
const FInstigator & UE::Cook::FPackageData::GetInstigator(EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120945)

Комментарий исходника

```
Return the instigator for this package for the given reachability bits. The Instigator is the first code
location or referencing package that causes the package to enter the requested state for the given
reachability bit. If multiple bits of Reachability are specified, the most important one that has an
instigator is returned. EReachability::None is invalid.
```

<a id="sym-1120698"></a>

## UE::Cook::FPackageData::HasInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 786 · prototype

```
bool UE::Cook::FPackageData::HasInstigator(EReachability InReachability) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120946)

<a id="sym-1120699"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 788 · prototype

```
void UE::Cook::FPackageData::SetInstigator(FRequestCluster & Cluster,EReachability InReachability,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120295)

Комментарий исходника

```
Setting the instigator is mostly private - it should only be done during clustering.
```

<a id="sym-1120700"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 789 · prototype

```
void UE::Cook::FPackageData::SetInstigator(FCookWorkerClient & Client,EReachability InReachability,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120296)

<a id="sym-1120701"></a>

## UE::Cook::FPackageData::SetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 790 · prototype

```
void UE::Cook::FPackageData::SetInstigator(FGenerationHelper & InHelper,EReachability InReachability,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120297)

<a id="sym-1120702"></a>

## UE::Cook::FPackageData::IsKeepReferencedDuringGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 793 · prototype

```
bool UE::Cook::FPackageData::IsKeepReferencedDuringGC() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120947)

Комментарий исходника

```
Get whether COTFS is keeping this package referenced referenced during GC.
```

<a id="sym-1120703"></a>

## UE::Cook::FPackageData::SetKeepReferencedDuringGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 795 · prototype

```
void UE::Cook::FPackageData::SetKeepReferencedDuringGC(bool Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120948)

Комментарий исходника

```
Set whether COTFS is keeping this package referenced referenced during GC.
```

<a id="sym-1120704"></a>

## UE::Cook::FPackageData::GetWasCookedThisSession

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 798 · prototype

```
bool UE::Cook::FPackageData::GetWasCookedThisSession() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120949)

Комментарий исходника

```
Return whether the package was cooked during this session
```

<a id="sym-1120705"></a>

## UE::Cook::FPackageData::GetWorkerAssignment

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 801 · prototype

```
FWorkerId UE::Cook::FPackageData::GetWorkerAssignment() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120954)

Комментарий исходника

```
For MultiProcessCooks, Get the id of the worker this Package is assigned to; InvalidId means owned by local.
```

<a id="sym-1120706"></a>

## UE::Cook::FPackageData::SetWorkerAssignment

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 806 · prototype

```
void UE::Cook::FPackageData::SetWorkerAssignment(FWorkerId InWorkerAssignment,ESendFlags SendFlags=ESendFlags::QueueAddAndRemove)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120341)

Комментарий исходника

```
Set the id of the worker this Package is assigned to. If value changes from Valid to Invalid and SendFlags
includes QueueRemove, also calls NotifyRemovedFromWorker.
```

<a id="sym-1120707"></a>

## UE::Cook::FPackageData::GetWorkerAssignmentConstraint

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 808 · prototype

```
FWorkerId UE::Cook::FPackageData::GetWorkerAssignmentConstraint() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120955)

Комментарий исходника

```
Get the workerid that is the only worker allowed to cook this package; InvalidId means no constraint.
```

<a id="sym-1120708"></a>

## UE::Cook::FPackageData::SetWorkerAssignmentConstraint

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 810 · function

```
void UE::Cook::FPackageData::SetWorkerAssignmentConstraint(FWorkerId InWorkerAssignment)
```

Выполняет присваивание WorkerAssignmentConstraint из InWorkerAssignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 810–813

```
812 Записывает в WorkerAssignmentConstraint значение InWorkerAssignment
```

<a id="sym-1120709"></a>

## UE::Cook::FPackageData::CreateConstructData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 816 · prototype

```
FConstructPackageData UE::Cook::FPackageData::CreateConstructData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120400)

Комментарий исходника

```
Marshall this PackageData to a ConstructData that is used later or on a remote machine to reconstruct it.
```

<a id="sym-1120710"></a>

## UE::Cook::FPackageData::AddDiscoveredDependency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 819 · prototype

```
void UE::Cook::FPackageData::AddDiscoveredDependency(const FDiscoveredPlatformSet & Platforms,FPackageData * Dependency,EInstigator Category)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120401)

Комментарий исходника

```
Storage for dependencies discovered for the package during cook that are not reported by the AssetRegistry.
```

<a id="sym-1120711"></a>

## UE::Cook::FPackageData::ClearDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 821 · prototype

```
void UE::Cook::FPackageData::ClearDiscoveredDependencies()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120402)

<a id="sym-1120712"></a>

## UE::Cook::FPackageData::CreateOrGetDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 822 · prototype

```
TMap<FPackageData *,EInstigator> & UE::Cook::FPackageData::CreateOrGetDiscoveredDependencies(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120403)

<a id="sym-1120713"></a>

## UE::Cook::FPackageData::GetDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 823 · prototype

```
TMap<FPackageData *,EInstigator> * UE::Cook::FPackageData::GetDiscoveredDependencies(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120404)

<a id="sym-1120714"></a>

## UE::Cook::FPackageData::AddLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 826 · prototype

```
void UE::Cook::FPackageData::AddLogMessage(FReplicatedLogData && LogData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120405)

Комментарий исходника

```
Storage for warnings and errors about the package discovered during cook; these are saved into the oplog.
```

<a id="sym-1120715"></a>

## UE::Cook::FPackageData::GetLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 827 · prototype

```
TConstArrayView<FReplicatedLogData> UE::Cook::FPackageData::GetLogMessages() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120406)

<a id="sym-1120716"></a>

## UE::Cook::FPackageData::ClearLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 828 · prototype

```
void UE::Cook::FPackageData::ClearLogMessages()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120407)

<a id="sym-1120717"></a>

## UE::Cook::FPackageData::HasReplayedLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 829 · prototype

```
bool UE::Cook::FPackageData::HasReplayedLogMessages() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120950)

<a id="sym-1120718"></a>

## UE::Cook::FPackageData::SetHasReplayedLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 830 · prototype

```
void UE::Cook::FPackageData::SetHasReplayedLogMessages(bool bValue)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120951)

<a id="sym-1120719"></a>

## UE::Cook::FPackageData::HasBeenLoadedForCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 831 · prototype

```
bool UE::Cook::FPackageData::HasBeenLoadedForCooking() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120952)

<a id="sym-1120720"></a>

## UE::Cook::FPackageData::SetHasBeenLoadedForCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 832 · prototype

```
void UE::Cook::FPackageData::SetHasBeenLoadedForCooking(bool Value)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120953)

<a id="sym-1120721"></a>

## UE::Cook::FPackageData::GetReachablePlatformsForInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 839 · prototype

```
void UE::Cook::FPackageData::GetReachablePlatformsForInstigator(EReachability InReachability,UCookOnTheFlyServer & COTFS,FPackageData * InInstigator,ArrayType & Platforms)
```

Комментарий исходника

```
Return the platforms for which the given Package has been marked reachable.
If the package does not exist, return the COTFS's list of Session platforms
```

<a id="sym-1120722"></a>

## UE::Cook::FPackageData::GetReachablePlatformsForInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 842 · prototype

```
void UE::Cook::FPackageData::GetReachablePlatformsForInstigator(EReachability InReachability,UCookOnTheFlyServer & COTFS,FName InInstigator,ArrayType & Platforms)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120922)

<a id="sym-1120723"></a>

## UE::Cook::FPackageData::UpdateContainerUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 847 · prototype

```
void UE::Cook::FPackageData::UpdateContainerUrgency(EUrgency OldUrgency,EUrgency NewUrgency)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120329)

<a id="sym-1120724"></a>

## UE::Cook::FPackageData::SetInstigatorInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 848 · prototype

```
void UE::Cook::FPackageData::SetInstigatorInternal(EReachability InReachability,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120298)

<a id="sym-1120725"></a>

## UE::Cook::FPackageData::GetSessionPlatformsInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 849 · prototype

```
const TArray<const ITargetPlatform * > & UE::Cook::FPackageData::GetSessionPlatformsInternal(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120288)

<a id="sym-1120726"></a>

## UE::Cook::FPackageData::AddReachablePlatformsInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 850 · prototype

```
void UE::Cook::FPackageData::AddReachablePlatformsInternal(FPackageData & PackageData,EReachability InReachability,TConstArrayView<const ITargetPlatform * > Platforms,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120290)

<a id="sym-1120727"></a>

## UE::Cook::FPackageData::QueueAsDiscoveredInternal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 852 · prototype

```
void UE::Cook::FPackageData::QueueAsDiscoveredInternal(FPackageData & PackageData,FInstigator && InInstigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency InUrgency)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120292)

<a id="sym-1120728"></a>

## UE::Cook::FPackageData::SetFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 859 · prototype

```
void UE::Cook::FPackageData::SetFileName(const FName & InFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120915)

Комментарий исходника

```
Set the FileName of the file that contains the package. This member is private because FPackageDatas
keeps a map from FileName to PackageData that needs to be updated in sync with it.
```

<a id="sym-1120729"></a>

## UE::Cook::FPackageData::SetState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 865 · prototype

```
void UE::Cook::FPackageData::SetState(EPackageState NextState)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120358)

Комментарий исходника

```
Set the State of this PackageDAta in the CookOnTheFlyServer's session. This member is private because it
needs to be updated in sync with other contract data.
```

<a id="sym-1120730"></a>

## UE::Cook::FPackageData::UpdateDownEdge

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 873 · prototype

```
void UE::Cook::FPackageData::UpdateDownEdge(bool bOld,bool bNew,const FEdgeFunction & EdgeFunction)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120956)

<a id="sym-1120731"></a>

## UE::Cook::FPackageData::UpdateUpEdge

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 878 · prototype

```
void UE::Cook::FPackageData::UpdateUpEdge(bool bOld,bool bNew,const FEdgeFunction & EdgeFunction)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120957)

Комментарий исходника

```
Helper function to call the given EdgeFunction (e.g. OnEnterInProgress)\
when a property changes from false to true.
```

<a id="sym-1120732"></a>

## UE::Cook::FPackageData::OnEnterIdle

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 881 · prototype

```
void UE::Cook::FPackageData::OnEnterIdle()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120336)

Комментарий исходника

```
Entry/Exit gates for PackageData states, used to enforce state contracts and free unneeded memory.
```

<a id="sym-1120733"></a>

## UE::Cook::FPackageData::OnExitIdle

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 882 · prototype

```
void UE::Cook::FPackageData::OnExitIdle()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120337)

<a id="sym-1120734"></a>

## UE::Cook::FPackageData::OnEnterRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 883 · prototype

```
void UE::Cook::FPackageData::OnEnterRequest()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120338)

<a id="sym-1120735"></a>

## UE::Cook::FPackageData::OnExitRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 884 · prototype

```
void UE::Cook::FPackageData::OnExitRequest()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120339)

<a id="sym-1120736"></a>

## UE::Cook::FPackageData::OnEnterAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 885 · prototype

```
void UE::Cook::FPackageData::OnEnterAssignedToWorker()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120340)

<a id="sym-1120737"></a>

## UE::Cook::FPackageData::OnExitAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 886 · prototype

```
void UE::Cook::FPackageData::OnExitAssignedToWorker()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120342)

<a id="sym-1120738"></a>

## UE::Cook::FPackageData::OnEnterLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 887 · prototype

```
void UE::Cook::FPackageData::OnEnterLoad()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120343)

<a id="sym-1120739"></a>

## UE::Cook::FPackageData::OnExitLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 888 · prototype

```
void UE::Cook::FPackageData::OnExitLoad()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120344)

<a id="sym-1120740"></a>

## UE::Cook::FPackageData::OnEnterSaveActive

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 889 · prototype

```
void UE::Cook::FPackageData::OnEnterSaveActive()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120345)

<a id="sym-1120741"></a>

## UE::Cook::FPackageData::OnExitSaveActive

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 890 · prototype

```
void UE::Cook::FPackageData::OnExitSaveActive()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120346)

<a id="sym-1120742"></a>

## UE::Cook::FPackageData::OnEnterSaveStalledRetracted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 891 · prototype

```
void UE::Cook::FPackageData::OnEnterSaveStalledRetracted()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120347)

<a id="sym-1120743"></a>

## UE::Cook::FPackageData::OnExitSaveStalledRetracted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 892 · prototype

```
void UE::Cook::FPackageData::OnExitSaveStalledRetracted()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120348)

<a id="sym-1120744"></a>

## UE::Cook::FPackageData::OnEnterSaveStalledAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 893 · prototype

```
void UE::Cook::FPackageData::OnEnterSaveStalledAssignedToWorker()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120349)

<a id="sym-1120745"></a>

## UE::Cook::FPackageData::OnExitSaveStalledAssignedToWorker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 894 · prototype

```
void UE::Cook::FPackageData::OnExitSaveStalledAssignedToWorker()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120350)

<a id="sym-1120746"></a>

## UE::Cook::FPackageData::OnExitInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 896 · prototype

```
void UE::Cook::FPackageData::OnExitInProgress(EStateChangeReason StateChangeReason)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120352)

Комментарий исходника

```
Entry/Exit gates for Properties shared between multiple states
```

<a id="sym-1120747"></a>

## UE::Cook::FPackageData::OnEnterInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 897 · prototype

```
void UE::Cook::FPackageData::OnEnterInProgress()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120351)

<a id="sym-1120748"></a>

## UE::Cook::FPackageData::OnExitSaving

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 898 · prototype

```
void UE::Cook::FPackageData::OnExitSaving(EStateChangeReason ReleaseSaveReason,EPackageState NewState)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120354)

<a id="sym-1120749"></a>

## UE::Cook::FPackageData::OnEnterSaving

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 899 · prototype

```
void UE::Cook::FPackageData::OnEnterSaving()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120353)

<a id="sym-1120750"></a>

## UE::Cook::FPackageData::OnExitAssignedToWorkerProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 900 · prototype

```
void UE::Cook::FPackageData::OnExitAssignedToWorkerProperty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120357)

<a id="sym-1120751"></a>

## UE::Cook::FPackageData::OnEnterAssignedToWorkerProperty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 901 · prototype

```
void UE::Cook::FPackageData::OnEnterAssignedToWorkerProperty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120356)

<a id="sym-1120752"></a>

## UE::Cook::FPackageData::OnPackageDataFirstMarkedReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 903 · prototype

```
void UE::Cook::FPackageData::OnPackageDataFirstMarkedReachable(EReachability InReachability,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120355)

<a id="sym-1120753"></a>

## UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 960 · prototype

```
UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData(UObject * InObject,const ITargetPlatform * InTargetPlatform,FPackageData & InPackageData,bool bInNeedsResourceRelease,UCookOnTheFlyServer & InCookOnTheFlyServer)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120410)

<a id="sym-1120754"></a>

## UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 962 · prototype

```
UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData(FPendingCookedPlatformData && Other)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120411)

<a id="sym-1120755"></a>

## UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 963 · prototype

```
UE::Cook::FPendingCookedPlatformData::FPendingCookedPlatformData(const FPendingCookedPlatformData & Other)
```

Явное объявление · строки 963–963

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1120756"></a>

## UE::Cook::FPendingCookedPlatformData::~FPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 964 · prototype

```
UE::Cook::FPendingCookedPlatformData::~FPendingCookedPlatformData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120412)

<a id="sym-1120757"></a>

## UE::Cook::FPendingCookedPlatformData::operator =

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 965 · prototype

```
FPendingCookedPlatformData & UE::Cook::FPendingCookedPlatformData::operator =(const FPendingCookedPlatformData & Other)
```

Явное объявление · строки 965–965

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1120758"></a>

## UE::Cook::FPendingCookedPlatformData::operator =

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 966 · prototype

```
FPendingCookedPlatformData & UE::Cook::FPendingCookedPlatformData::operator =(const FPendingCookedPlatformData && Other)
```

Явное объявление · строки 966–966

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1120759"></a>

## UE::Cook::FPendingCookedPlatformData::ClearCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 969 · prototype

```
void UE::Cook::FPendingCookedPlatformData::ClearCachedCookedPlatformData(UObject * Object,FPackageData & PackageData,bool bCompletedSuccesfully)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120416)

Комментарий исходника

```
Helper for both pending and synchronous; call ClearCachedCookedPlatformData and related teardowns.
```

<a id="sym-1120760"></a>

## UE::Cook::FPendingCookedPlatformData::PollIsComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 977 · prototype

```
bool UE::Cook::FPendingCookedPlatformData::PollIsComplete()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120413)

Комментарий исходника

```
Call IsCachedCookedPlatformDataLoaded on the object if it has not already returned true.
If IsCachedCookedPlatformDataLoaded returns true, this function releases all held resources related to the
pending call, and returns true. Otherwise takes no action and returns false.
Returns true and early exits if IsCachedCookedPlatformDataLoaded has already returned true.
```

<a id="sym-1120761"></a>

## UE::Cook::FPendingCookedPlatformData::Release

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 979 · prototype

```
void UE::Cook::FPendingCookedPlatformData::Release()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120414)

Комментарий исходника

```
Release all held resources related to the pending call, if they have not already been released.
```

<a id="sym-1120762"></a>

## UE::Cook::FPendingCookedPlatformData::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 982 · prototype

```
void UE::Cook::FPendingCookedPlatformData::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120415)

Комментарий исходника

```
Swap all ITargetPlatform* stored on this instance according to the mapping in @param Remap.
```

<a id="sym-1120763"></a>

## UE::Cook::FPendingCookedPlatformDataCancelManager::Release

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1019 · prototype

```
void UE::Cook::FPendingCookedPlatformDataCancelManager::Release(FPendingCookedPlatformData & Data)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120417)

Комментарий исходника

```
Decrement the reference count, and if it has reached 0, release the resources and delete *this.
```

<a id="sym-1120764"></a>

## UE::Cook::FPackageDataMonitor::FPackageDataMonitor

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1040 · prototype

```
UE::Cook::FPackageDataMonitor::FPackageDataMonitor()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120418)

<a id="sym-1120765"></a>

## UE::Cook::FPackageDataMonitor::GetNumInProgress

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1043 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumInProgress() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120424)

Комментарий исходника

```
Report the number of FPackageData that are in any non-idle state and need action by CookOnTheFlyServer.
```

<a id="sym-1120766"></a>

## UE::Cook::FPackageDataMonitor::GetNumPreloadAllocated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1044 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumPreloadAllocated() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120423)

<a id="sym-1120767"></a>

## UE::Cook::FPackageDataMonitor::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1046 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumCooked(ECookResult CookResult) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120425)

Комментарий исходника

```
Report the number of packages that have cooked any platform. Used by CookCommandlet progress reporting.
```

<a id="sym-1120768"></a>

## UE::Cook::FPackageDataMonitor::GetNumUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1051 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumUrgent(EUrgency UrgencyLevel) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120419)

Комментарий исходника

```
Report the number of FPackageData that are currently set to the given urgency level.
Used to check if a Pump function needs to exit to handle urgent PackageData in other states.
```

<a id="sym-1120769"></a>

## UE::Cook::FPackageDataMonitor::GetNumUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1057 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumUrgent(EPackageState InState,EUrgency UrgencyLevel) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120421)

Комментарий исходника

```
Report the number of FPackageData that are in the given state and are set to the given urgency level. Only
valid to call on states that are in the InProgress set, such as Save.
Used to prioritize scheduler actions.
```

<a id="sym-1120770"></a>

## UE::Cook::FPackageDataMonitor::GetNumCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1059 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumCookLast() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120420)

Комментарий исходника

```
Report the number of CookLast packages.
```

<a id="sym-1120771"></a>

## UE::Cook::FPackageDataMonitor::GetNumCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1061 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetNumCookLast(EPackageState InState) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120422)

Комментарий исходника

```
Report the number of CookLast packages in the given state.
```

<a id="sym-1120772"></a>

## UE::Cook::FPackageDataMonitor::OnInProgressChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1064 · prototype

```
void UE::Cook::FPackageDataMonitor::OnInProgressChanged(FPackageData & PackageData,bool bInProgress)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120426)

Комментарий исходника

```
Callback called from FPackageData when it transitions to or from inprogress.
```

<a id="sym-1120773"></a>

## UE::Cook::FPackageDataMonitor::OnPreloadAllocatedChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1065 · prototype

```
void UE::Cook::FPackageDataMonitor::OnPreloadAllocatedChanged(FPackageData & PackageData,bool bPreloadAllocated)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120427)

<a id="sym-1120774"></a>

## UE::Cook::FPackageDataMonitor::OnFirstCookedPlatformAdded

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1070 · prototype

```
void UE::Cook::FPackageDataMonitor::OnFirstCookedPlatformAdded(FPackageData & PackageData,ECookResult CookResult)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120428)

Комментарий исходника

```
Callback called from FPackageData when it has set a platform to CookAttempted=true and it does not have
any others cooked.
```

<a id="sym-1120775"></a>

## UE::Cook::FPackageDataMonitor::OnLastCookedPlatformRemoved

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1075 · prototype

```
void UE::Cook::FPackageDataMonitor::OnLastCookedPlatformRemoved(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120429)

Комментарий исходника

```
Callback called from FPackageData when it has set a platform to CookAttempted=false and it does not have
any others cooked.
```

<a id="sym-1120776"></a>

## UE::Cook::FPackageDataMonitor::OnUrgencyChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1077 · prototype

```
void UE::Cook::FPackageDataMonitor::OnUrgencyChanged(FPackageData & PackageData,EUrgency OldUrgency,EUrgency NewUrgency)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120430)

Комментарий исходника

```
Callback called from FPackageData when it has changed its urgency.
```

<a id="sym-1120777"></a>

## UE::Cook::FPackageDataMonitor::OnCookLastChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1079 · prototype

```
void UE::Cook::FPackageDataMonitor::OnCookLastChanged(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120431)

Комментарий исходника

```
Callback called from FPackageData when it has changed its value of IsCookLast.
```

<a id="sym-1120778"></a>

## UE::Cook::FPackageDataMonitor::OnStateChanged

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1081 · prototype

```
void UE::Cook::FPackageDataMonitor::OnStateChanged(FPackageData & PackageData,EPackageState OldState)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120432)

Комментарий исходника

```
Callback called from FPackageData when it has changed its state.
```

<a id="sym-1120779"></a>

## UE::Cook::FPackageDataMonitor::GetMPCookAssignedFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1083 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetMPCookAssignedFenceMarker() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120435)

<a id="sym-1120780"></a>

## UE::Cook::FPackageDataMonitor::GetMPCookRetiredFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1084 · prototype

```
int32 UE::Cook::FPackageDataMonitor::GetMPCookRetiredFenceMarker() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120436)

<a id="sym-1120781"></a>

## UE::Cook::FPackageDataMonitor::TrackUrgentRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1088 · prototype

```
void UE::Cook::FPackageDataMonitor::TrackUrgentRequests(EPackageState State,EUrgency Urgency,int32 Delta)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120433)

Комментарий исходника

```
Increment or decrement the NumUrgent counter for the given state.
```

<a id="sym-1120782"></a>

## UE::Cook::FPackageDataMonitor::TrackCookLastRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1090 · prototype

```
void UE::Cook::FPackageDataMonitor::TrackCookLastRequests(EPackageState State,int32 Delta)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120434)

Комментарий исходника

```
Increment or decrement the NumCookLast counter for the given state.
```

<a id="sym-1120783"></a>

## UE::Cook::FRequestQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1117 · prototype

```
bool UE::Cook::FRequestQueue::IsEmpty() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120491)

<a id="sym-1120784"></a>

## UE::Cook::FRequestQueue::Num

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1118 · prototype

```
uint32 UE::Cook::FRequestQueue::Num() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120492)

<a id="sym-1120785"></a>

## UE::Cook::FRequestQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1119 · prototype

```
uint32 UE::Cook::FRequestQueue::Remove(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120496)

<a id="sym-1120786"></a>

## UE::Cook::FRequestQueue::Contains

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1120 · prototype

```
bool UE::Cook::FRequestQueue::Contains(const FPackageData * PackageData) const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120493)

<a id="sym-1120787"></a>

## UE::Cook::FRequestQueue::Empty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1121 · prototype

```
void UE::Cook::FRequestQueue::Empty()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120490)

<a id="sym-1120788"></a>

## UE::Cook::FRequestQueue::AddRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1123 · prototype

```
void UE::Cook::FRequestQueue::AddRequest(FPackageData * PackageData,bool bForceUrgent=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120501)

<a id="sym-1120789"></a>

## UE::Cook::FRequestQueue::HasRequestsToExplore

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1125 · prototype

```
bool UE::Cook::FRequestQueue::HasRequestsToExplore() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120498)

<a id="sym-1120790"></a>

## UE::Cook::FRequestQueue::ReadyRequestsNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1126 · prototype

```
uint32 UE::Cook::FRequestQueue::ReadyRequestsNum() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120499)

<a id="sym-1120791"></a>

## UE::Cook::FRequestQueue::IsReadyRequestsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1127 · prototype

```
bool UE::Cook::FRequestQueue::IsReadyRequestsEmpty() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120497)

<a id="sym-1120792"></a>

## UE::Cook::FRequestQueue::PopReadyRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1128 · prototype

```
FPackageData * UE::Cook::FRequestQueue::PopReadyRequest()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120500)

<a id="sym-1120793"></a>

## UE::Cook::FRequestQueue::AddReadyRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1129 · prototype

```
void UE::Cook::FRequestQueue::AddReadyRequest(FPackageData * PackageData,bool bForceUrgent=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120502)

<a id="sym-1120794"></a>

## UE::Cook::FRequestQueue::RemoveRequest

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1130 · prototype

```
uint32 UE::Cook::FRequestQueue::RemoveRequest(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120495)

<a id="sym-1120795"></a>

## UE::Cook::FRequestQueue::RemoveRequestExceptFromCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1131 · prototype

```
uint32 UE::Cook::FRequestQueue::RemoveRequestExceptFromCluster(FPackageData * PackageData,FRequestCluster * ExceptFromCluster)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120494)

<a id="sym-1120796"></a>

## UE::Cook::FRequestQueue::UpdateUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1132 · prototype

```
void UE::Cook::FRequestQueue::UpdateUrgency(FPackageData * PackageData,EUrgency bOldUrgency,EUrgency NewUrgency)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120503)

<a id="sym-1120797"></a>

## UE::Cook::FRequestQueue::GetRestartedRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1134 · prototype

```
TPackageDataMap<ESuppressCookReason> & UE::Cook::FRequestQueue::GetRestartedRequests()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120958)

<a id="sym-1120798"></a>

## UE::Cook::FRequestQueue::GetDiscoveryQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1141 · prototype

```
TRingBuffer<FDiscoveryQueueElement> & UE::Cook::FRequestQueue::GetDiscoveryQueue()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120959)

Комментарий исходника

```
Unlike non-discovery containers on PackageData, GetDiscoveryQueue and GetBuildDependencyDiscoveryQueue
are not ownership containers.
PackageDatas in the DiscoveryQueues are PackageDatas we need to look at - in the right order during
PumpRequests - they can be in any state and are owned by another container (or are in the idle state).
```

<a id="sym-1120799"></a>

## UE::Cook::FRequestQueue::GetBuildDependencyDiscoveryQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1142 · prototype

```
TRingBuffer<FPackageData * > & UE::Cook::FRequestQueue::GetBuildDependencyDiscoveryQueue()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120960)

<a id="sym-1120800"></a>

## UE::Cook::FRequestQueue::GetRequestClusters

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1143 · prototype

```
TRingBuffer<TUniquePtr<FRequestCluster>> & UE::Cook::FRequestQueue::GetRequestClusters()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120961)

<a id="sym-1120801"></a>

## UE::Cook::FRequestQueue::GetReadyRequestsUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1144 · prototype

```
FPackageDataSortedSet & UE::Cook::FRequestQueue::GetReadyRequestsUrgent()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120962)

<a id="sym-1120802"></a>

## UE::Cook::FRequestQueue::GetReadyRequestsNormal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1145 · prototype

```
FPackageDataSortedSet & UE::Cook::FRequestQueue::GetReadyRequestsNormal()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120963)

<a id="sym-1120803"></a>

## UE::Cook::FRequestQueue::AddRequestFenceListener

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1150 · prototype

```
void UE::Cook::FRequestQueue::AddRequestFenceListener(FName PackageName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120504)

Комментарий исходника

```
Add an FPackageData by name that will be notified when all packages that were present in the DiscoveryQueue
before the fence was created have been assigned or demoted to idle.
```

<a id="sym-1120804"></a>

## UE::Cook::FRequestQueue::NotifyRequestFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1152 · prototype

```
void UE::Cook::FRequestQueue::NotifyRequestFencePassed(FPackageDatas & PackageDatas)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120505)

Комментарий исходника

```
Called when the DiscoveryQueue has been flushed and fence listeners can therefore be notified.
```

<a id="sym-1120805"></a>

## UE::Cook::FPackagePreloaderPriorityWrapper::operator <

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1168 · prototype

```
bool UE::Cook::FPackagePreloaderPriorityWrapper::operator <(const FPackagePreloaderPriorityWrapper & Other) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121014)

<a id="sym-1120806"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1178 · prototype

```
bool UE::Cook::FPackagePreloaderPriorityQueue::IsEmpty() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121015)

<a id="sym-1120807"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1179 · prototype

```
void UE::Cook::FPackagePreloaderPriorityQueue::Add(TRefCountPtr<FPackagePreloader> Preloader)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121016)

<a id="sym-1120808"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1180 · prototype

```
void UE::Cook::FPackagePreloaderPriorityQueue::Remove(const TRefCountPtr<FPackagePreloader> & Preloader)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121017)

<a id="sym-1120809"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::PopFront

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1181 · prototype

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackagePreloaderPriorityQueue::PopFront()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121019)

<a id="sym-1120810"></a>

## UE::Cook::FLoadQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1196 · prototype

```
bool UE::Cook::FLoadQueue::IsEmpty()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121020)

<a id="sym-1120811"></a>

## UE::Cook::FLoadQueue::Num

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1197 · prototype

```
int32 UE::Cook::FLoadQueue::Num() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121021)

<a id="sym-1120812"></a>

## UE::Cook::FLoadQueue::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1198 · prototype

```
void UE::Cook::FLoadQueue::Add(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121022)

<a id="sym-1120813"></a>

## UE::Cook::FLoadQueue::Contains

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1199 · prototype

```
bool UE::Cook::FLoadQueue::Contains(const FPackageData * PackageData) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121023)

<a id="sym-1120814"></a>

## UE::Cook::FLoadQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1200 · prototype

```
uint32 UE::Cook::FLoadQueue::Remove(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121024)

<a id="sym-1120815"></a>

## UE::Cook::FLoadQueue::UpdateUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1201 · prototype

```
void UE::Cook::FLoadQueue::UpdateUrgency(FPackageData * PackageData,EUrgency bOldUrgency,EUrgency NewUrgency)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121025)

<a id="sym-1120816"></a>

## UE::Cook::FLoadQueue::begin

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1202 · prototype

```
TSet<FPackageData * >::TRangedForIterator UE::Cook::FLoadQueue::begin()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121026)

<a id="sym-1120817"></a>

## UE::Cook::FLoadQueue::end

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1203 · prototype

```
TSet<FPackageData * >::TRangedForIterator UE::Cook::FLoadQueue::end()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121027)

<a id="sym-1120818"></a>

## UE::Cook::FThreadsafePackageData::FThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1221 · prototype

```
UE::Cook::FThreadsafePackageData::FThreadsafePackageData()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120463)

<a id="sym-1120819"></a>

## UE::Cook::FPackageDatas::FPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1237 · prototype

```
UE::Cook::FPackageDatas::FPackageDatas(UCookOnTheFlyServer & InCookOnTheFlyServer)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120437)

<a id="sym-1120820"></a>

## UE::Cook::FPackageDatas::~FPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1238 · prototype

```
UE::Cook::FPackageDatas::~FPackageDatas()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120439)

<a id="sym-1120821"></a>

## UE::Cook::FPackageDatas::OnAssetRegistryGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1240 · prototype

```
void UE::Cook::FPackageDatas::OnAssetRegistryGenerated(IAssetRegistry & InAssetRegistry)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120440)

Комментарий исходника

```
Called when the initial AssetRegistry search is done and it can be used to determine package existence.
```

<a id="sym-1120822"></a>

## UE::Cook::FPackageDatas::SetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1243 · prototype

```
void UE::Cook::FPackageDatas::SetBeginCookConfigSettings(FStringView CookShowInstigator)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120438)

Комментарий исходника

```
Called each time BeginCook is called, to initialize settings from config
```

<a id="sym-1120823"></a>

## UE::Cook::FPackageDatas::GetReferencerName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1246 · prototype

```
FString UE::Cook::FPackageDatas::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120441)

Комментарий исходника

```
FGCObject interface function - return a debug name describing this FGCObject.
```

<a id="sym-1120824"></a>

## UE::Cook::FPackageDatas::AddReferencedObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1251 · prototype

```
void UE::Cook::FPackageDatas::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120442)

Комментарий исходника

```
FGCObject interface function - add the objects referenced by this FGCObject to the ReferenceCollector.
This class forwards the query on to the CookOnTheFlyServer.
```

<a id="sym-1120825"></a>

## UE::Cook::FPackageDatas::GetMonitor

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1254 · prototype

```
FPackageDataMonitor & UE::Cook::FPackageDatas::GetMonitor()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120964)

Комментарий исходника

```
Return the Monitor used to report aggregated information about FPackageDatas.
```

<a id="sym-1120826"></a>

## UE::Cook::FPackageDatas::GetCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1256 · prototype

```
UCookOnTheFlyServer & UE::Cook::FPackageDatas::GetCookOnTheFlyServer()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120965)

Комментарий исходника

```
Return the backpointer to the CookOnTheFlyServer
```

<a id="sym-1120827"></a>

## UE::Cook::FPackageDatas::GetNextLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1259 · prototype

```
uint32 UE::Cook::FPackageDatas::GetNextLeafToRootRank()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120966)

Комментарий исходника

```
Return and increment the RoofToLankRank that should be assigned to the next PackageData needing one.
```

<a id="sym-1120828"></a>

## UE::Cook::FPackageDatas::ResetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1261 · prototype

```
void UE::Cook::FPackageDatas::ResetLeafToRootRank()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120967)

Комментарий исходника

```
Reset the LeafToRootRank index back to 0; called when the cook is reset.
```

<a id="sym-1120829"></a>

## UE::Cook::FPackageDatas::GetRequestQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1267 · prototype

```
FRequestQueue & UE::Cook::FPackageDatas::GetRequestQueue()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120968)

Комментарий исходника

```
Return the RequestQueue used by the CookOnTheFlyServer. The RequestQueue is the mostly-FIFO list of
PackageData that need to be cooked.
```

<a id="sym-1120830"></a>

## UE::Cook::FPackageDatas::GetAssignedToWorkerSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1270 · prototype

```
TSet<FPackageData * > & UE::Cook::FPackageDatas::GetAssignedToWorkerSet()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120969)

Комментарий исходника

```
Return the Set that holds unordered all PackageDatas that are in the AssignedToWorker state.
```

<a id="sym-1120831"></a>

## UE::Cook::FPackageDatas::GetLoadQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1276 · prototype

```
FLoadQueue & UE::Cook::FPackageDatas::GetLoadQueue()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120970)

Комментарий исходника

```
Return the LoadQueue used by CookOnTheFlyServer. Container for packages in the Load state and for various
data that manages their passage through the state.
```

<a id="sym-1120832"></a>

## UE::Cook::FPackageDatas::GetSaveQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1281 · prototype

```
FPackageDataQueue & UE::Cook::FPackageDatas::GetSaveQueue()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120972)

Комментарий исходника

```
Return the SaveQueue used by the CookOnTheFlyServer. The SaveQueue is the performance-sorted list of
PackageData that have been loaded and need to start or are only part way through saving.
```

<a id="sym-1120833"></a>

## UE::Cook::FPackageDatas::GetSaveStalledSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1284 · prototype

```
TSet<FPackageData * > & UE::Cook::FPackageDatas::GetSaveStalledSet()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120971)

Комментарий исходника

```
Return the Set that holds unordered all PackageDatas that are in one of the SaveStalled states.
```

<a id="sym-1120834"></a>

## UE::Cook::FPackageDatas::FindOrAddPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1290 · prototype

```
FPackageData & UE::Cook::FPackageDatas::FindOrAddPackageData(const FName & PackageName,const FName & NormalizedFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120443)

Комментарий исходника

```
Return the PackageData for the given PackageName and FileName; no validation is done on the names.
Creates the PackageData if it does not already exist.
```

<a id="sym-1120835"></a>

## UE::Cook::FPackageDatas::FindPackageDataByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1293 · prototype

```
FPackageData * UE::Cook::FPackageDatas::FindPackageDataByPackageName(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120444)

Комментарий исходника

```
Return the PackageData with the given PackageName if one exists, otherwise return nullptr.
```

<a id="sym-1120836"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1306 · prototype

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByPackageName(const FName & PackageName,bool bRequireExists=true,bool bCreateAsMap=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120445)

Комментарий исходника

```
Return a pointer to the PackageData for the given PackageName. If one does not already exist,
find its FileName on disk and create the PackageData.  Will fail if the path is not mounted,
or if the file does not exist and bRequireExists is true. If it fails, returns nullptr.

@param bRequireExists If true, returns nullptr if the PackageData does not already exist and the
                      package does not exist on disk in the Workspace Domain.
                      If false, creates the PackageData so long as the package path is mounted.
@param bCreateAsMap Only used if the PackageData does not already exist, the package does not exist
                    on disk and bRequireExists is false. If true the extension is set to .umap,
                    if false, it is set to .uasset.
```

<a id="sym-1120837"></a>

## UE::Cook::FPackageDatas::AddPackageDataByPackageNameChecked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1320 · prototype

```
FPackageData & UE::Cook::FPackageDatas::AddPackageDataByPackageNameChecked(const FName & PackageName,bool bRequireExists=true,bool bCreateAsMap=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120446)

Комментарий исходника

```
Return a reference to the PackageData for the given PackageName. If one does not already exist,
find its FileName on disk and create the PackageData. Will fail if the path is not mounted,
or if the file does not exist and bRequireExists is true. If it fails, this function will assert.

@param bRequireExists If true, asserts if the PackageData does not already exist and the
                      package does not exist on disk in the Workspace Domain.
                      If false, creates the PackageData so long as the package path is mounted.
@param bCreateAsMap Only used if the PackageData does not already exist, the package does not exist
                    on disk and bRequireExists is false. If true the extension is set to .umap,
                    if false, it is set to .uasset.
```

<a id="sym-1120838"></a>

## UE::Cook::FPackageDatas::UpdateThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1323 · prototype

```
void UE::Cook::FPackageDatas::UpdateThreadsafePackageData(const FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120464)

<a id="sym-1120839"></a>

## UE::Cook::FPackageDatas::UpdateThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1326 · prototype

```
void UE::Cook::FPackageDatas::UpdateThreadsafePackageData(FName PackageName,CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120973)

Комментарий исходника

```
Callback == void (*Callback)(FThreadsafePackageData& Value, bool bNew)
```

<a id="sym-1120840"></a>

## UE::Cook::FPackageDatas::FindThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1327 · prototype

```
TOptional<FThreadsafePackageData> UE::Cook::FPackageDatas::FindThreadsafePackageData(FName PackageName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120974)

<a id="sym-1120841"></a>

## UE::Cook::FPackageDatas::FindPackageDataByFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1331 · prototype

```
FPackageData * UE::Cook::FPackageDatas::FindPackageDataByFileName(const FName & InFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120447)

Комментарий исходника

```
Return the PackageData with the given FileName if one exists, otherwise return nullptr.
```

<a id="sym-1120842"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1337 · prototype

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByFileName(const FName & InFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120448)

Комментарий исходника

```
Return a pointer to the PackageData for the given FileName.
If one does not already exist, verify the FileName on disk and create the PackageData.
If no filename exists for the package on disk, return nullptr.
```

<a id="sym-1120843"></a>

## UE::Cook::FPackageDatas::TryAddPackageDataByStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1348 · prototype

```
FPackageData * UE::Cook::FPackageDatas::TryAddPackageDataByStandardFileName(const FName & InFileName,bool bExactMatchRequired=true,FName * OutFoundFileName=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120449)

Комментарий исходника

```
Return a pointer to the PackageData for the given FileName.
If one does not already exist, verify the FileName on disk and create the PackageData.
If no filename exists for the package on disk, return nullptr.
FileName must have been normalized by FPackageDatas::GetStandardFileName.

@param bExactMatchRequired If true, returns true even if the FileName is not an exact match, e.g.
                           because it is missing the extension.
@param FoundFileName If non-null, will be set to the discovered FileName, only useful if !bExactMatchRequired
```

<a id="sym-1120844"></a>

## UE::Cook::FPackageDatas::AddPackageDataByFileNameChecked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1355 · prototype

```
FPackageData & UE::Cook::FPackageDatas::AddPackageDataByFileNameChecked(const FName & FileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120451)

Комментарий исходника

```
Return a reference to the PackageData for the given FileName.
If one does not already exist, verify the FileName on disk and create the PackageData. Asserts if FileName
does not exist; caller is claiming it does.
```

<a id="sym-1120845"></a>

## UE::Cook::FPackageDatas::GetFileNameByPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1367 · prototype

```
FName UE::Cook::FPackageDatas::GetFileNameByPackageName(FName PackageName,bool bRequireExists=true,bool bCreateAsMap=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120452)

Комментарий исходника

```
Return the local path for the given packagename.

@param PackageName The LongPackageName of the Package
@param bRequireExists If true, fails if the package does not exist on disk in the Workspace Domain.
                      If false, returns the filename it would have so long as the package path is mounted.
@param bCreateAsMap Only used if bRequireExists is false and the path does not exist. If true
                    the extension is set to .umap, if false, it is set to .uasset.
@return Local WorkspaceDomain path in FPaths::MakeStandardFilename form, or NAME_None if it does not exist.
```

<a id="sym-1120846"></a>

## UE::Cook::FPackageDatas::TryGetNamesByFlexName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1379 · prototype

```
bool UE::Cook::FPackageDatas::TryGetNamesByFlexName(FName PackageOrFileName,FName * OutPackageName=nullptr,FName * OutFileName=nullptr,bool bRequireExists=true,bool bCreateAsMap=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120453)

Комментарий исходника

```
Return the local path for the given LongPackageName or unnormalized localpath.

@param PackageName The name or local path for the package.
@param bRequireExists If true, fails if the package does not exist on disk in the Workspace Domain.
                      If false, returns the filename it would have so long as the package path is mounted.
@param bCreateAsMap Only used if bRequireExists is false and the path does not exist. If true
                    the extension is set to .umap, if false, it is set to .uasset.
@return Local WorkspaceDomain path in FPaths::MakeStandardFilename form, or NAME_None if it does not exist.
```

<a id="sym-1120847"></a>

## UE::Cook::FPackageDatas::LookupFileNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1395 · prototype

```
FName UE::Cook::FPackageDatas::LookupFileNameOnDisk(FName PackageName,bool bRequireExists=true,bool bCreateAsMap=false)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120454)

Комментарий исходника

```
Uncached; reads the AssetRegistry and disk to find the filename for the given PackageName.
This is the same function that the other caching lookup functions use internally.
It can be called from multiple threads on a batch of files to accelerate the lookup, and
the results passed to FindOrAddPackageData(PackageName, FileName) which will then skip the lookup.

@param bRequireExists If true, fails if the package does not exist on disk in the Workspace Domain.
                      If false, returns the filename it would have so long as the package path is mounted.
@param bCreateAsMap Only used if bRequireExists is false and the path does not exist. If true
                    the extension is set to .umap, if false, it is set to .uasset.
@return The FPaths::MakeStandardFilename format of the localpath for the packagename, or NAME_None if
        it does not exist.
```

<a id="sym-1120848"></a>

## UE::Cook::FPackageDatas::GetStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1397 · prototype

```
FName UE::Cook::FPackageDatas::GetStandardFileName(FName FileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120457)

Комментарий исходника

```
Normalize the given FileName for use in looking up the cached data associated with the FileName.
```

<a id="sym-1120849"></a>

## UE::Cook::FPackageDatas::GetStandardFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1399 · prototype

```
FName UE::Cook::FPackageDatas::GetStandardFileName(FStringView FileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120458)

Комментарий исходника

```
Normalize the given FileName for use in looking up the cached data associated with the FileName.
```

<a id="sym-1120850"></a>

## UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1402 · prototype

```
void UE::Cook::FPackageDatas::AddExistingPackageDatasForPlatform(TConstArrayView<FConstructPackageData> ExistingPackages,const ITargetPlatform * TargetPlatform,bool bExpectPackageDatasAreNew,int32 & OutPackageDataFromBaseGameNum)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120459)

Комментарий исходника

```
Create and mark-cooked a batch of PackageDatas, used by DLC for cooked-in-earlier-release packages.
```

<a id="sym-1120851"></a>

## UE::Cook::FPackageDatas::UpdateFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1412 · prototype

```
FPackageData * UE::Cook::FPackageDatas::UpdateFileName(FName PackageName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120462)

Комментарий исходника

```
Try to find the PackageData for the given PackageName.
If it exists, change the PackageData's FileName if current FileName is different and update the map to it.
This is called in response to the package being moved in the editor or if we attempted to load a FileName
and got redirected to another FileName.
Returns the PackageData if it exists.
```

<a id="sym-1120852"></a>

## UE::Cook::FPackageDatas::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1415 · prototype

```
int32 UE::Cook::FPackageDatas::GetNumCooked()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120466)

Комментарий исходника

```
Report the number of packages that have cooked any platform. Used by cook commandlet progress reporting.
```

<a id="sym-1120853"></a>

## UE::Cook::FPackageDatas::GetNumCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1416 · prototype

```
int32 UE::Cook::FPackageDatas::GetNumCooked(ECookResult CookResult)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120467)

<a id="sym-1120854"></a>

## UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1422 · prototype

```
void UE::Cook::FPackageDatas::GetCommittedPackagesForPlatform(const ITargetPlatform * Platform,TArray<FPackageData * > & SucceededPackages,TArray<FPackageData * > & FailedPackages)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120468)

Комментарий исходника

```
Append to SucceededPackages all packages that have cooked any platform with success, and to
FailedPackages all packages that were committed for any platform with other results. The output variables are
permitted to point to the same array.
```

<a id="sym-1120855"></a>

## UE::Cook::FPackageDatas::Clear

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1429 · prototype

```
void UE::Cook::FPackageDatas::Clear()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120470)

Комментарий исходника

```
Delete all PackageDatas and free all other memory used by this FPackageDatas.
For performance reasons, should only be called on destruction.
```

<a id="sym-1120856"></a>

## UE::Cook::FPackageDatas::ClearCookedPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1431 · prototype

```
void UE::Cook::FPackageDatas::ClearCookedPlatforms()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120473)

Комментарий исходника

```
Set all platforms to not cooked in all PackageDatas. Used to e.g. invalidate previous cooks.
```

<a id="sym-1120857"></a>

## UE::Cook::FPackageDatas::ClearCookResultsForPackages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1433 · prototype

```
void UE::Cook::FPackageDatas::ClearCookResultsForPackages(const TSet<FName> & InPackages,const ITargetPlatform * TargetPlatform,int32 & InOutNumBaseGamePackages)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120475)

Комментарий исходника

```
Set PackageDatas that are in the given set to not cooked for the given platform.
```

<a id="sym-1120858"></a>

## UE::Cook::FPackageDatas::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1436 · prototype

```
void UE::Cook::FPackageDatas::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120477)

Комментарий исходника

```
Remove all data about the given platform from all PackageDatas and other memory used by *this.
```

<a id="sym-1120859"></a>

## UE::Cook::FPackageDatas::ForEachPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1440 · prototype

```
void UE::Cook::FPackageDatas::ForEachPendingCookedPlatformData(const FunctionType & Function)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120975)

Комментарий исходника

```
Enumerate PendingPlatformDatas: the list of pending calls to BeginCacheForCookedPlatformData.
```

<a id="sym-1120860"></a>

## UE::Cook::FPackageDatas::GetPendingCookedPlatformDataNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1441 · prototype

```
int32 UE::Cook::FPackageDatas::GetPendingCookedPlatformDataNum() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120976)

<a id="sym-1120861"></a>

## UE::Cook::FPackageDatas::AddPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1442 · prototype

```
void UE::Cook::FPackageDatas::AddPendingCookedPlatformData(FPendingCookedPlatformData && Data)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120479)

<a id="sym-1120862"></a>

## UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1448 · prototype

```
TArray<FPendingCookedPlatformData * > UE::Cook::FPackageDatas::GetPendingCookedPlatformDatas(UObject * Object)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120480)

Комментарий исходника

```
Return pointers to the PendingCookedPlatformDatas for the given object, if any exist. These
pointers are to TArray elements and must not be dereferenced after any modifications to
PendingCookedPlatformData: e.g. AddPendingCookedPlatformData or PollPendingCookedPlatformDatas.
```

<a id="sym-1120863"></a>

## UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1454 · prototype

```
void UE::Cook::FPackageDatas::PollPendingCookedPlatformDatas(bool bForce,double & LastCookableObjectTickTime,int32 & OutNumRetired)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120482)

Комментарий исходника

```
Iterate over all elements in PendingCookedPlatformDatas and check whether they have completed,
releasing their resources and pending count if so.
```

<a id="sym-1120864"></a>

## UE::Cook::FPackageDatas::ClearCancelManager

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1455 · prototype

```
void UE::Cook::FPackageDatas::ClearCancelManager(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120484)

<a id="sym-1120865"></a>

## UE::Cook::FPackageDatas::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1458 · prototype

```
void UE::Cook::FPackageDatas::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120486)

Комментарий исходника

```
Swap all ITargetPlatform* stored on this instance according to the mapping in @param Remap.
```

<a id="sym-1120866"></a>

## UE::Cook::FPackageDatas::DebugInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1461 · prototype

```
void UE::Cook::FPackageDatas::DebugInstigator(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120489)

Комментарий исходника

```
Called when a PackageData assigns its instigator, for debugging.
```

<a id="sym-1120867"></a>

## UE::Cook::FPackageDatas::LockAndEnumeratePackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1465 · prototype

```
void UE::Cook::FPackageDatas::LockAndEnumeratePackageDatas(CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120977)

Комментарий исходника

```
Enter the required locks and enumerate all created PackageDatas.
```

<a id="sym-1120868"></a>

## UE::Cook::FPackageDatas::GetCachedCookedPlatformDataObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1467 · prototype

```
FMapOfCachedCookedPlatformDataState & UE::Cook::FPackageDatas::GetCachedCookedPlatformDataObjects()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120978)

<a id="sym-1120869"></a>

## UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsPostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1468 · prototype

```
void UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsPostGarbageCollect(const TSet<UObject * > & SaveQueueObjectsThatStillExist)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120509)

<a id="sym-1120870"></a>

## UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsOnDestroyedOutsideOfGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1469 · prototype

```
void UE::Cook::FPackageDatas::CachedCookedPlatformDataObjectsOnDestroyedOutsideOfGC(const UObject * DestroyedObject)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120510)

<a id="sym-1120871"></a>

## UE::Cook::FPackageDatas::CreatePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1476 · prototype

```
FPackageData & UE::Cook::FPackageDatas::CreatePackageData(FName PackageName,FName FileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120450)

Комментарий исходника

```
Construct a new FPackageData with the given PackageName and FileName and store references to it in the maps.
New FPackageData are always created in the Idle state.
```

<a id="sym-1120872"></a>

## UE::Cook::FPackageDatas::EnumeratePackageDatasWithinLock

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1479 · prototype

```
void UE::Cook::FPackageDatas::EnumeratePackageDatasWithinLock(CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120979)

Комментарий исходника

```
Called from within ExistenceLock, enumerate all created PackageDatas.
```

<a id="sym-1120873"></a>

## UE::Cook::FPackageDatas::TryLookupFileNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1481 · prototype

```
bool UE::Cook::FPackageDatas::TryLookupFileNameOnDisk(FName PackageName,FString & OutFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120455)

Комментарий исходника

```
Return whether a filename exists for the package on disk, and return it, unnormalized.
```

<a id="sym-1120874"></a>

## UE::Cook::FPackageDatas::LookupPackageNameOnDisk

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1483 · prototype

```
FName UE::Cook::FPackageDatas::LookupPackageNameOnDisk(FName NormalizedFileName,bool bExactMatchRequired,FName & FoundFileName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120456)

Комментарий исходника

```
Return the corresponding PackageName if the normalized filename exists on disk.
```

<a id="sym-1120875"></a>

## UE::Cook::FPoppedPackageDataScope::FPoppedPackageDataScope

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1517 · prototype

```
UE::Cook::FPoppedPackageDataScope::FPoppedPackageDataScope(FPackageData & InPackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120506)

<a id="sym-1120876"></a>

## UE::Cook::FPoppedPackageDataScope::~FPoppedPackageDataScope

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1520 · prototype

```
UE::Cook::FPoppedPackageDataScope::~FPoppedPackageDataScope()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120507)

<a id="sym-1120877"></a>

## UE::Cook::FPackagePlatformData::GetReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1532 · function

```
EReachability UE::Cook::FPackagePlatformData::GetReachability() const
```

AST · строки 1532–1535

```
1534 Возвращает (EReachability)Reachability
```

<a id="sym-1120878"></a>

## UE::Cook::FPackagePlatformData::IsReachable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1537 · function

```
bool UE::Cook::FPackagePlatformData::IsReachable(EReachability InReachability) const
```

AST · строки 1537–1540

```
1539 Возвращает EnumHasAllFlags((EReachability)Reachability, InReachability)
```

<a id="sym-1120879"></a>

## UE::Cook::FPackagePlatformData::AddReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1542 · function

```
void UE::Cook::FPackagePlatformData::AddReachability(EReachability InReachability)
```

AST · строки 1542–1545

```
1544 Обновляет Reachability операцией |= с (uint8)InReachability
```

<a id="sym-1120880"></a>

## UE::Cook::FPackagePlatformData::ClearReachability

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1547 · function

```
void UE::Cook::FPackagePlatformData::ClearReachability(EReachability InReachability)
```

AST · строки 1547–1550

```
1549 Обновляет Reachability операцией &= с ~(uint8)InReachability
```

<a id="sym-1120881"></a>

## UE::Cook::FPackagePlatformData::IsVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1552 · function

```
bool UE::Cook::FPackagePlatformData::IsVisitedByCluster(EReachability InReachability) const
```

AST · строки 1552–1555

```
1554 Возвращает EnumHasAllFlags((EReachability)ReachabilityVisitedByCluster, InReachability)
```

<a id="sym-1120882"></a>

## UE::Cook::FPackagePlatformData::AddVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1557 · function

```
void UE::Cook::FPackagePlatformData::AddVisitedByCluster(EReachability InReachability)
```

AST · строки 1557–1560

```
1559 Обновляет ReachabilityVisitedByCluster операцией |= с (uint8)InReachability
```

<a id="sym-1120883"></a>

## UE::Cook::FPackagePlatformData::ClearVisitedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1562 · function

```
void UE::Cook::FPackagePlatformData::ClearVisitedByCluster(EReachability InReachability)
```

AST · строки 1562–1565

```
1564 Обновляет ReachabilityVisitedByCluster операцией &= с ~((uint8)InReachability)
```

<a id="sym-1120884"></a>

## UE::Cook::FPackagePlatformData::IsSaveTimedOut

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1567 · function

```
bool UE::Cook::FPackagePlatformData::IsSaveTimedOut() const
```

Результат определяет оператор != для левого операнда bSaveTimedOut и правого операнда 0.

AST · строки 1567–1570

```
1569 Возвращает bSaveTimedOut != 0
```

<a id="sym-1120885"></a>

## UE::Cook::FPackagePlatformData::SetSaveTimedOut

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1572 · function

```
void UE::Cook::FPackagePlatformData::SetSaveTimedOut(bool bValue)
```

AST · строки 1572–1575

```
1574 Записывает в bSaveTimedOut значение (uint32)bValue
```

<a id="sym-1120886"></a>

## UE::Cook::FPackagePlatformData::IsCookable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1577 · function

```
bool UE::Cook::FPackagePlatformData::IsCookable() const
```

Результат определяет оператор != для левого операнда bCookable и правого операнда 0.

AST · строки 1577–1580

```
1579 Возвращает bCookable != 0
```

<a id="sym-1120887"></a>

## UE::Cook::FPackagePlatformData::SetCookable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1582 · function

```
void UE::Cook::FPackagePlatformData::SetCookable(bool bValue)
```

AST · строки 1582–1585

```
1584 Записывает в bCookable значение (uint32)bValue
```

<a id="sym-1120888"></a>

## UE::Cook::FPackagePlatformData::IsExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1587 · function

```
bool UE::Cook::FPackagePlatformData::IsExplorable() const
```

Результат определяет оператор != для левого операнда bExplorable и правого операнда 0.

AST · строки 1587–1590

```
1589 Возвращает bExplorable != 0
```

<a id="sym-1120889"></a>

## UE::Cook::FPackagePlatformData::SetExplorable

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1592 · function

```
void UE::Cook::FPackagePlatformData::SetExplorable(bool bValue)
```

AST · строки 1592–1595

```
1594 Записывает в bExplorable значение (uint32)bValue
```

<a id="sym-1120890"></a>

## UE::Cook::FPackagePlatformData::IsExplorableOverride

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1597 · function

```
bool UE::Cook::FPackagePlatformData::IsExplorableOverride() const
```

Результат определяет оператор != для левого операнда bExplorableOverride и правого операнда 0.

AST · строки 1597–1600

```
1599 Возвращает bExplorableOverride != 0
```

<a id="sym-1120891"></a>

## UE::Cook::FPackagePlatformData::SetExplorableOverride

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1602 · function

```
void UE::Cook::FPackagePlatformData::SetExplorableOverride(bool bValue)
```

AST · строки 1602–1605

```
1604 Записывает в bExplorableOverride значение (uint32)bValue
```

<a id="sym-1120892"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallyUnmodifiedSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1607 · function

```
bool UE::Cook::FPackagePlatformData::IsIncrementallyUnmodifiedSet() const
```

Результат определяет оператор != для левого операнда IncrementallyUnmodified и правого операнда 0.

AST · строки 1607–1610

```
1609 Возвращает IncrementallyUnmodified != 0
```

<a id="sym-1120893"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1612 · function

```
bool UE::Cook::FPackagePlatformData::IsIncrementallyUnmodified() const
```

Результат определяет оператор == для левого операнда IncrementallyUnmodified и правого операнда 2.

AST · строки 1612–1615

```
1614 Возвращает IncrementallyUnmodified == 2
```

<a id="sym-1120894"></a>

## UE::Cook::FPackagePlatformData::SetIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1617 · function

```
void UE::Cook::FPackagePlatformData::SetIncrementallyUnmodified(bool bValue)
```

AST · строки 1617–1620

```
1619 Записывает в IncrementallyUnmodified значение bValue ? 2 : 1
```

<a id="sym-1120895"></a>

## UE::Cook::FPackagePlatformData::ClearIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1622 · function

```
void UE::Cook::FPackagePlatformData::ClearIncrementallyUnmodified()
```

Выполняет присваивание IncrementallyUnmodified из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1622–1625

```
1624 Записывает в IncrementallyUnmodified значение 0
```

<a id="sym-1120896"></a>

## UE::Cook::FPackagePlatformData::IsIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1627 · function

```
bool UE::Cook::FPackagePlatformData::IsIncrementallySkipped() const
```

Результат определяет оператор != для левого операнда bIncrementallySkipped и правого операнда 0.

AST · строки 1627–1630

```
1629 Возвращает bIncrementallySkipped != 0
```

<a id="sym-1120897"></a>

## UE::Cook::FPackagePlatformData::SetIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1632 · function

```
void UE::Cook::FPackagePlatformData::SetIncrementallySkipped(bool bValue)
```

AST · строки 1632–1635

```
1634 Записывает в bIncrementallySkipped значение (uint32)bValue
```

<a id="sym-1120898"></a>

## UE::Cook::FPackagePlatformData::GetWhereCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1637 · function

```
EWhereCooked UE::Cook::FPackagePlatformData::GetWhereCooked() const
```

AST · строки 1637–1640

```
1639 Возвращает static_cast<EWhereCooked>(WhereCooked)
```

<a id="sym-1120899"></a>

## UE::Cook::FPackagePlatformData::SetWhereCooked

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1642 · function

```
void UE::Cook::FPackagePlatformData::SetWhereCooked(EWhereCooked Value)
```

AST · строки 1642–1645

```
1644 Записывает в WhereCooked значение static_cast<uint32>(Value)
```

<a id="sym-1120900"></a>

## UE::Cook::FPackagePlatformData::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1647 · function

```
ECookResult UE::Cook::FPackagePlatformData::GetCookResults() const
```

AST · строки 1647–1650

```
1649 Возвращает (ECookResult)CookResults
```

<a id="sym-1120901"></a>

## UE::Cook::FPackagePlatformData::IsCookAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1652 · function

```
bool UE::Cook::FPackagePlatformData::IsCookAttempted() const
```

AST · строки 1652–1655

```
1654 Возвращает CookResults != (uint32)ECookResult::NotAttempted
```

<a id="sym-1120902"></a>

## UE::Cook::FPackagePlatformData::IsCookSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1657 · function

```
bool UE::Cook::FPackagePlatformData::IsCookSucceeded() const
```

AST · строки 1657–1660

```
1659 Возвращает CookResults == (uint32)ECookResult::Succeeded
```

<a id="sym-1120903"></a>

## UE::Cook::FPackagePlatformData::SetCookResults

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1662 · function

```
void UE::Cook::FPackagePlatformData::SetCookResults(ECookResult Value)
```

AST · строки 1662–1671

```
1665 Вызывает check(Value != ECookResult::Invalid)
1666 Записывает в CookResults значение (uint32)Value
1667 Если (Value == ECookResult::Succeeded || Value == ECookResult::Failed)
1669   Вызывает SetCommitted(true)
```

<a id="sym-1120904"></a>

## UE::Cook::FPackagePlatformData::IsCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1673 · function

```
bool UE::Cook::FPackagePlatformData::IsCommitted() const
```

Результат определяет оператор != для левого операнда bCommitted и правого операнда 0.

AST · строки 1673–1676

```
1675 Возвращает bCommitted != 0
```

<a id="sym-1120905"></a>

## UE::Cook::FPackagePlatformData::SetCommitted

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1678 · function

```
void UE::Cook::FPackagePlatformData::SetCommitted(bool bValue)
```

AST · строки 1678–1682

```
1680 Записывает в bCommitted значение (uint32)bValue
1681 Вызывает SetReportedToDirector(false)
```

<a id="sym-1120906"></a>

## UE::Cook::FPackagePlatformData::NeedsCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1684 · function

```
bool UE::Cook::FPackagePlatformData::NeedsCooking(const ITargetPlatform * PlatformItBelongsTo) const
```

Возвращает результат NeedsCommit с аргументами PlatformItBelongsTo, EReachability::Runtime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает NeedsCommit(PlatformItBelongsTo, EReachability::Runtime)
```

<a id="sym-1120907"></a>

## UE::Cook::FPackagePlatformData::NeedsCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1689 · function

```
bool UE::Cook::FPackagePlatformData::NeedsCommit(const ITargetPlatform * PlatformItBelongsTo,ECookPhase CookPhase) const
```

Возвращает результат NeedsCommit с аргументами PlatformItBelongsTo, CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1689–1693

```
1691 Возвращает NeedsCommit(PlatformItBelongsTo, CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build)
```

<a id="sym-1120908"></a>

## UE::Cook::FPackagePlatformData::IsRegisteredForCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1695 · function

```
bool UE::Cook::FPackagePlatformData::IsRegisteredForCachedObjectsInOuter() const
```

Результат определяет оператор != для левого операнда bRegisteredForCachedObjectsInOuter и правого операнда 0.

AST · строки 1695–1698

```
1697 Возвращает bRegisteredForCachedObjectsInOuter != 0
```

<a id="sym-1120909"></a>

## UE::Cook::FPackagePlatformData::SetRegisteredForCachedObjectsInOuter

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1700 · function

```
void UE::Cook::FPackagePlatformData::SetRegisteredForCachedObjectsInOuter(bool bValue)
```

Выполняет присваивание bRegisteredForCachedObjectsInOuter из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1700–1703

```
1702 Записывает в bRegisteredForCachedObjectsInOuter значение bValue
```

<a id="sym-1120910"></a>

## UE::Cook::FPackagePlatformData::IsReportedToDirector

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1705 · function

```
bool UE::Cook::FPackagePlatformData::IsReportedToDirector()
```

Результат определяет оператор != для левого операнда bReportedToDirector и правого операнда 0.

AST · строки 1705–1708

```
1707 Возвращает bReportedToDirector != 0
```

<a id="sym-1120911"></a>

## UE::Cook::FPackagePlatformData::SetReportedToDirector

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1710 · function

```
void UE::Cook::FPackagePlatformData::SetReportedToDirector(bool bValue)
```

AST · строки 1710–1713

```
1712 Записывает в bReportedToDirector значение (uint32)bValue
```

<a id="sym-1120912"></a>

## UE::Cook::FPackageData::GetPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1715 · function

```
FPackageDatas & UE::Cook::FPackageData::GetPackageDatas() const
```

Границы Ctags · строки 1715–1718

```
1717 Возвращает PackageDatas
```

<a id="sym-1120913"></a>

## UE::Cook::FPackageData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1720 · function

```
const FName & UE::Cook::FPackageData::GetPackageName() const
```

Границы Ctags · строки 1720–1723

```
1722 Возвращает PackageName
```

<a id="sym-1120914"></a>

## UE::Cook::FPackageData::GetFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1725 · function

```
const FName & UE::Cook::FPackageData::GetFileName() const
```

Границы Ctags · строки 1725–1728

```
1727 Возвращает FileName
```

<a id="sym-1120915"></a>

## UE::Cook::FPackageData::SetFileName

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1730 · function

```
void UE::Cook::FPackageData::SetFileName(const FName & InFileName)
```

Выполняет присваивание FileName из InFileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1730–1733

```
1732 Записывает в FileName значение InFileName
```

<a id="sym-1120916"></a>

## UE::Cook::FPackageData::GetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1735 · function

```
uint32 UE::Cook::FPackageData::GetLeafToRootRank() const
```

AST · строки 1735–1738

```
1737 Возвращает LeafToRootRank
```

<a id="sym-1120917"></a>

## UE::Cook::FPackageData::SetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1740 · function

```
void UE::Cook::FPackageData::SetLeafToRootRank(uint32 Value)
```

Выполняет присваивание LeafToRootRank из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1740–1743

```
1742 Записывает в LeafToRootRank значение Value
```

<a id="sym-1120918"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1746 · function

```
void UE::Cook::FPackageData::GetPlatformsNeedingCommit(ArrayType & OutPlatforms,ECookPhase CookPhase) const
```

Возвращает результат GetPlatformsNeedingCommit с аргументами OutPlatforms, CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1750

```
1748 Возвращает GetPlatformsNeedingCommit(OutPlatforms, CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build)
```

<a id="sym-1120919"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommitNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1752 · function

```
int32 UE::Cook::FPackageData::GetPlatformsNeedingCommitNum(ECookPhase CookPhase) const
```

Возвращает результат GetPlatformsNeedingCommitNum с аргументами  CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1752–1756

```
1754 Возвращает GetPlatformsNeedingCommitNum( CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build)
```

<a id="sym-1120920"></a>

## UE::Cook::FPackageData::GetPlatformsNeedingCommit

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1759 · function

```
void UE::Cook::FPackageData::GetPlatformsNeedingCommit(ArrayType & OutPlatforms,EReachability Reachability) const
```

AST · строки 1759–1769

```
1761 Вызывает OutPlatforms.Reset(PlatformDatas.Num())
1762 Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
1764   Если (Pair.Value.NeedsCommit(Pair.Key, Reachability))
1766     Вызывает OutPlatforms.Add(Pair.Key)
```

<a id="sym-1120921"></a>

## UE::Cook::FPackageData::GetReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1772 · function

```
void UE::Cook::FPackageData::GetReachablePlatforms(EReachability InReachability,ArrayType & OutPlatforms) const
```

AST · строки 1772–1782

```
1774 Вызывает OutPlatforms.Reset(PlatformDatas.Num())
1775 Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
1777   Если (Pair.Value.IsReachable(InReachability))
1779     Вызывает OutPlatforms.Add(Pair.Key)
```

<a id="sym-1120922"></a>

## UE::Cook::FPackageData::GetReachablePlatformsForInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1785 · function

```
void UE::Cook::FPackageData::GetReachablePlatformsForInstigator(EReachability InReachability,UCookOnTheFlyServer & COTFS,FName InInstigator,ArrayType & Platforms)
```

AST · строки 1785–1790

```
1788 Возвращает GetReachablePlatformsForInstigator(InReachability, COTFS, COTFS.PackageDatas->TryAddPackageDataByPackageName(InInstigator), Platforms)
```

<a id="sym-1120923"></a>

## UE::Cook::FPackageData::GetReachablePlatformsForInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1793 · function

```
void UE::Cook::FPackageData::GetReachablePlatformsForInstigator(EReachability InReachability,UCookOnTheFlyServer & COTFS,UE::Cook::FPackageData * InInstigator,ArrayType & Platforms)
```

AST · строки 1793–1806

```
1796 Если (InInstigator)
1798   Вызывает InInstigator->GetReachablePlatforms(InReachability, Platforms)
1800 Иначе
1802   Объявляет — const TArray<const ITargetPlatform*>& SessionPlatforms = GetSessionPlatformsInternal(COTFS);
1803   Вызывает Platforms.Reset(SessionPlatforms.Num() + 1)
1804   Вызывает Platforms.Append(SessionPlatforms)
```

<a id="sym-1120924"></a>

## UE::Cook::FPackageData::GetUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1808 · function

```
EUrgency UE::Cook::FPackageData::GetUrgency() const
```

AST · строки 1808–1811

```
1810 Возвращает static_cast<EUrgency>(Urgency)
```

<a id="sym-1120925"></a>

## UE::Cook::FPackageData::RaiseUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1813 · function

```
void UE::Cook::FPackageData::RaiseUrgency(EUrgency NewUrgency,ESendFlags SendFlags,bool bAllowUrgencyInIdle)
```

AST · строки 1813–1819

```
1815 Если (NewUrgency > GetUrgency())
1817   Вызывает SetUrgency(NewUrgency, SendFlags, bAllowUrgencyInIdle)
```

<a id="sym-1120926"></a>

## UE::Cook::FPackageData::GetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1821 · function

```
ESuppressCookReason UE::Cook::FPackageData::GetSuppressCookReason() const
```

AST · строки 1821–1824

```
1823 Возвращает static_cast<ESuppressCookReason>(SuppressCookReason)
```

<a id="sym-1120927"></a>

## UE::Cook::FPackageData::SetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1826 · function

```
void UE::Cook::FPackageData::SetSuppressCookReason(ESuppressCookReason Reason)
```

AST · строки 1826–1829

```
1828 Записывает в SuppressCookReason значение static_cast<uint32>(Reason)
```

<a id="sym-1120928"></a>

## UE::Cook::FPackageData::GetIsCookLast

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1831 · function

```
bool UE::Cook::FPackageData::GetIsCookLast() const
```

Результат определяет оператор != для левого операнда bIsCookLast и правого операнда 0.

AST · строки 1831–1834

```
1833 Возвращает bIsCookLast != 0
```

<a id="sym-1120929"></a>

## UE::Cook::FPackageData::GetIsVisited

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1836 · function

```
bool UE::Cook::FPackageData::GetIsVisited() const
```

Результат определяет оператор != для левого операнда bIsVisited и правого операнда 0.

AST · строки 1836–1839

```
1838 Возвращает bIsVisited != 0
```

<a id="sym-1120930"></a>

## UE::Cook::FPackageData::SetIsVisited

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1841 · function

```
void UE::Cook::FPackageData::SetIsVisited(bool bValue)
```

AST · строки 1841–1844

```
1843 Записывает в bIsVisited значение static_cast<uint32>(bValue)
```

<a id="sym-1120931"></a>

## UE::Cook::FPackageData::GetCachedObjectsInOuterPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1847 · function

```
void UE::Cook::FPackageData::GetCachedObjectsInOuterPlatforms(ArrayType & OutPlatforms) const
```

AST · строки 1847–1857

```
1849 Вызывает OutPlatforms.Reset(PlatformDatas.Num())
1850 Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PlatformDatas)
1852   Если (Pair.Value.IsRegisteredForCachedObjectsInOuter())
1854     Вызывает OutPlatforms.Add(Pair.Key)
```

<a id="sym-1120932"></a>

## UE::Cook::FPackageData::GetHasSaveCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1859 · function

```
bool UE::Cook::FPackageData::GetHasSaveCache() const
```

AST · строки 1859–1862

```
1861 Возвращает static_cast<bool>(bHasSaveCache)
```

<a id="sym-1120933"></a>

## UE::Cook::FPackageData::SetHasSaveCache

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1864 · function

```
void UE::Cook::FPackageData::SetHasSaveCache(bool Value)
```

AST · строки 1864–1867

```
1866 Записывает в bHasSaveCache значение Value != 0
```

<a id="sym-1120934"></a>

## UE::Cook::FPackageData::GetSaveSubState

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1869 · function

```
ESaveSubState UE::Cook::FPackageData::GetSaveSubState() const
```

AST · строки 1869–1872

```
1871 Возвращает static_cast<ESaveSubState>(SaveSubState)
```

<a id="sym-1120935"></a>

## UE::Cook::FPackageData::HasPrepareSaveFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1874 · function

```
bool UE::Cook::FPackageData::HasPrepareSaveFailed() const
```

AST · строки 1874–1877

```
1876 Возвращает static_cast<bool>(bPrepareSaveFailed)
```

<a id="sym-1120936"></a>

## UE::Cook::FPackageData::SetHasPrepareSaveFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1879 · function

```
void UE::Cook::FPackageData::SetHasPrepareSaveFailed(bool bValue)
```

AST · строки 1879–1882

```
1881 Записывает в bPrepareSaveFailed значение bValue != 0
```

<a id="sym-1120937"></a>

## UE::Cook::FPackageData::IsPrepareSaveRequiresGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1884 · function

```
bool UE::Cook::FPackageData::IsPrepareSaveRequiresGC() const
```

AST · строки 1884–1887

```
1886 Возвращает bPrepareSaveRequiresGC
```

<a id="sym-1120938"></a>

## UE::Cook::FPackageData::SetIsPrepareSaveRequiresGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1889 · function

```
void UE::Cook::FPackageData::SetIsPrepareSaveRequiresGC(bool bValue)
```

AST · строки 1889–1892

```
1891 Записывает в bPrepareSaveRequiresGC значение bValue != 0
```

<a id="sym-1120939"></a>

## UE::Cook::FPackageData::GetMonitorCookResult

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1894 · function

```
ECookResult UE::Cook::FPackageData::GetMonitorCookResult() const
```

AST · строки 1894–1897

```
1896 Возвращает (ECookResult)MonitorCookResult
```

<a id="sym-1120940"></a>

## UE::Cook::FPackageData::SetMonitorCookResult

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1899 · function

```
void UE::Cook::FPackageData::SetMonitorCookResult(ECookResult Value)
```

AST · строки 1899–1902

```
1901 Записывает в MonitorCookResult значение (uint8)Value
```

<a id="sym-1120941"></a>

## UE::Cook::FPackageData::IsGenerated

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1904 · function

```
bool UE::Cook::FPackageData::IsGenerated() const
```

AST · строки 1904–1907

```
1906 Возвращает static_cast<bool>(bGenerated)
```

<a id="sym-1120942"></a>

## UE::Cook::FPackageData::GetParentGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1909 · function

```
FName UE::Cook::FPackageData::GetParentGenerator() const
```

AST · строки 1909–1912

```
1911 Возвращает ParentGenerator
```

<a id="sym-1120943"></a>

## UE::Cook::FPackageData::DoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1914 · function

```
ICookPackageSplitter::EGeneratedRequiresGenerator UE::Cook::FPackageData::DoesGeneratedRequireGenerator() const
```

AST · строки 1914–1917

```
1916 Возвращает static_cast<ICookPackageSplitter::EGeneratedRequiresGenerator>(DoesGeneratedRequireGeneratorValue)
```

<a id="sym-1120944"></a>

## UE::Cook::FPackageData::SetDoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1919 · function

```
void UE::Cook::FPackageData::SetDoesGeneratedRequireGenerator(ICookPackageSplitter::EGeneratedRequiresGenerator Value)
```

AST · строки 1919–1922

```
1921 Записывает в DoesGeneratedRequireGeneratorValue значение static_cast<uint32>(Value)
```

<a id="sym-1120945"></a>

## UE::Cook::FPackageData::GetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1924 · function

```
const FInstigator & UE::Cook::FPackageData::GetInstigator(EReachability InReachability) const
```

Границы Ctags · строки 1924–1948

```
1926 Если (InReachability == EReachability::None)
1928   Вызывает checkf(false, TEXT("Invalid argument EReachability::None."))
1929   Возвращает Instigator
1931 Если (EnumHasAnyFlags(InReachability, EReachability::Runtime) && Instigator.Category != EInstigator::NotYetRequested)
1934   Возвращает Instigator
1936 Если (EnumHasAnyFlags(InReachability, EReachability::Build) && BuildInstigator.Category != EInstigator::NotYetRequested)
1939   Возвращает BuildInstigator
1943 Если (EnumHasAnyFlags(InReachability, EReachability::Runtime))
1945   Возвращает Instigator
1947 Возвращает BuildInstigator
```

<a id="sym-1120946"></a>

## UE::Cook::FPackageData::HasInstigator

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1950 · function

```
bool UE::Cook::FPackageData::HasInstigator(EReachability InReachability) const
```

AST · строки 1950–1968

```
1952 Если (InReachability == EReachability::None)
1954   Вызывает checkf(false, TEXT("Invalid argument EReachability::None."))
1955   Возвращает false
1957 Если (EnumHasAnyFlags(InReachability, EReachability::Runtime) && Instigator.Category != EInstigator::NotYetRequested)
1960   Возвращает true
1962 Если (EnumHasAnyFlags(InReachability, EReachability::Build) && BuildInstigator.Category != EInstigator::NotYetRequested)
1965   Возвращает true
1967 Возвращает false
```

<a id="sym-1120947"></a>

## UE::Cook::FPackageData::IsKeepReferencedDuringGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1970 · function

```
bool UE::Cook::FPackageData::IsKeepReferencedDuringGC() const
```

AST · строки 1970–1973

```
1972 Возвращает static_cast<bool>(bKeepReferencedDuringGC)
```

<a id="sym-1120948"></a>

## UE::Cook::FPackageData::SetKeepReferencedDuringGC

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1975 · function

```
void UE::Cook::FPackageData::SetKeepReferencedDuringGC(bool Value)
```

AST · строки 1975–1978

```
1977 Записывает в bKeepReferencedDuringGC значение Value != 0
```

<a id="sym-1120949"></a>

## UE::Cook::FPackageData::GetWasCookedThisSession

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1980 · function

```
bool UE::Cook::FPackageData::GetWasCookedThisSession() const
```

AST · строки 1980–1983

```
1982 Возвращает static_cast<bool>(bWasCookedThisSession)
```

<a id="sym-1120950"></a>

## UE::Cook::FPackageData::HasReplayedLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1985 · function

```
bool UE::Cook::FPackageData::HasReplayedLogMessages() const
```

AST · строки 1985–1988

```
1987 Возвращает static_cast<bool>(bHasReplayedLogMessages)
```

<a id="sym-1120951"></a>

## UE::Cook::FPackageData::SetHasReplayedLogMessages

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1990 · function

```
void UE::Cook::FPackageData::SetHasReplayedLogMessages(bool Value)
```

AST · строки 1990–1993

```
1992 Записывает в bHasReplayedLogMessages значение Value != 0
```

<a id="sym-1120952"></a>

## UE::Cook::FPackageData::HasBeenLoadedForCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 1995 · function

```
bool UE::Cook::FPackageData::HasBeenLoadedForCooking() const
```

AST · строки 1995–1998

```
1997 Возвращает static_cast<bool>(bHasBeenLoadedForCooking)
```

<a id="sym-1120953"></a>

## UE::Cook::FPackageData::SetHasBeenLoadedForCooking

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2000 · function

```
void UE::Cook::FPackageData::SetHasBeenLoadedForCooking(bool Value)
```

AST · строки 2000–2003

```
2002 Записывает в bHasBeenLoadedForCooking значение Value != 0
```

<a id="sym-1120954"></a>

## UE::Cook::FPackageData::GetWorkerAssignment

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2005 · function

```
FWorkerId UE::Cook::FPackageData::GetWorkerAssignment() const
```

AST · строки 2005–2008

```
2007 Возвращает WorkerAssignment
```

<a id="sym-1120955"></a>

## UE::Cook::FPackageData::GetWorkerAssignmentConstraint

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2010 · function

```
FWorkerId UE::Cook::FPackageData::GetWorkerAssignmentConstraint() const
```

AST · строки 2010–2013

```
2012 Возвращает WorkerAssignmentConstraint
```

<a id="sym-1120956"></a>

## UE::Cook::FPackageData::UpdateDownEdge

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2016 · function

```
void UE::Cook::FPackageData::UpdateDownEdge(bool bOld,bool bNew,const FEdgeFunction & EdgeFunction)
```

AST с фрагментами · строки 2016–2022

```
2018 Если ((bOld != bNew) & bOld)
2020   Вызывает (this->*EdgeFunction)()
```

<a id="sym-1120957"></a>

## UE::Cook::FPackageData::UpdateUpEdge

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2024 · function

```
void UE::Cook::FPackageData::UpdateUpEdge(bool bOld,bool bNew,const FEdgeFunction & EdgeFunction)
```

AST с фрагментами · строки 2024–2030

```
2026 Если ((bOld != bNew) & bNew)
2028   Вызывает (this->*EdgeFunction)()
```

<a id="sym-1120958"></a>

## UE::Cook::FRequestQueue::GetRestartedRequests

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2032 · function

```
TPackageDataMap<ESuppressCookReason> & UE::Cook::FRequestQueue::GetRestartedRequests()
```

Границы Ctags · строки 2032–2035

```
2034 Возвращает RestartedRequests
```

<a id="sym-1120959"></a>

## UE::Cook::FRequestQueue::GetDiscoveryQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2037 · function

```
TRingBuffer<FDiscoveryQueueElement> & UE::Cook::FRequestQueue::GetDiscoveryQueue()
```

Границы Ctags · строки 2037–2040

```
2039 Возвращает DiscoveryQueue
```

<a id="sym-1120960"></a>

## UE::Cook::FRequestQueue::GetBuildDependencyDiscoveryQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2042 · function

```
TRingBuffer<FPackageData * > & UE::Cook::FRequestQueue::GetBuildDependencyDiscoveryQueue()
```

Границы Ctags · строки 2042–2045

```
2044 Возвращает BuildDependencyDiscoveryQueue
```

<a id="sym-1120961"></a>

## UE::Cook::FRequestQueue::GetRequestClusters

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2047 · function

```
TRingBuffer<TUniquePtr<FRequestCluster>> & UE::Cook::FRequestQueue::GetRequestClusters()
```

Границы Ctags · строки 2047–2050

```
2049 Возвращает RequestClusters
```

<a id="sym-1120962"></a>

## UE::Cook::FRequestQueue::GetReadyRequestsUrgent

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2052 · function

```
FPackageDataSortedSet & UE::Cook::FRequestQueue::GetReadyRequestsUrgent()
```

Границы Ctags · строки 2052–2055

```
2054 Возвращает UrgentRequests
```

<a id="sym-1120963"></a>

## UE::Cook::FRequestQueue::GetReadyRequestsNormal

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2057 · function

```
FPackageDataSortedSet & UE::Cook::FRequestQueue::GetReadyRequestsNormal()
```

Границы Ctags · строки 2057–2060

```
2059 Возвращает NormalRequests
```

<a id="sym-1120964"></a>

## UE::Cook::FPackageDatas::GetMonitor

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2062 · function

```
FPackageDataMonitor & UE::Cook::FPackageDatas::GetMonitor()
```

Границы Ctags · строки 2062–2065

```
2064 Возвращает Monitor
```

<a id="sym-1120965"></a>

## UE::Cook::FPackageDatas::GetCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2067 · function

```
UCookOnTheFlyServer & UE::Cook::FPackageDatas::GetCookOnTheFlyServer()
```

Границы Ctags · строки 2067–2070

```
2069 Возвращает CookOnTheFlyServer
```

<a id="sym-1120966"></a>

## UE::Cook::FPackageDatas::GetNextLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2072 · function

```
uint32 UE::Cook::FPackageDatas::GetNextLeafToRootRank()
```

AST · строки 2072–2075

```
2074 Возвращает NextLeafToRootRank++
```

<a id="sym-1120967"></a>

## UE::Cook::FPackageDatas::ResetLeafToRootRank

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2077 · function

```
void UE::Cook::FPackageDatas::ResetLeafToRootRank()
```

Выполняет присваивание NextLeafToRootRank из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2077–2080

```
2079 Записывает в NextLeafToRootRank значение 0
```

<a id="sym-1120968"></a>

## UE::Cook::FPackageDatas::GetRequestQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2082 · function

```
FRequestQueue & UE::Cook::FPackageDatas::GetRequestQueue()
```

Границы Ctags · строки 2082–2085

```
2084 Возвращает RequestQueue
```

<a id="sym-1120969"></a>

## UE::Cook::FPackageDatas::GetAssignedToWorkerSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2087 · function

```
TSet<FPackageData * > & UE::Cook::FPackageDatas::GetAssignedToWorkerSet()
```

Границы Ctags · строки 2087–2090

```
2089 Возвращает AssignedToWorkerSet
```

<a id="sym-1120970"></a>

## UE::Cook::FPackageDatas::GetLoadQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2092 · function

```
FLoadQueue & UE::Cook::FPackageDatas::GetLoadQueue()
```

Границы Ctags · строки 2092–2095

```
2094 Возвращает LoadQueue
```

<a id="sym-1120971"></a>

## UE::Cook::FPackageDatas::GetSaveStalledSet

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2097 · function

```
TSet<FPackageData * > & UE::Cook::FPackageDatas::GetSaveStalledSet()
```

Границы Ctags · строки 2097–2100

```
2099 Возвращает SaveStalledSet
```

<a id="sym-1120972"></a>

## UE::Cook::FPackageDatas::GetSaveQueue

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2102 · function

```
FPackageDataQueue & UE::Cook::FPackageDatas::GetSaveQueue()
```

Границы Ctags · строки 2102–2105

```
2104 Возвращает SaveQueue
```

<a id="sym-1120973"></a>

## UE::Cook::FPackageDatas::UpdateThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2108 · function

```
void UE::Cook::FPackageDatas::UpdateThreadsafePackageData(FName PackageName,CallbackType && Callback)
```

AST · строки 2108–2119

```
2110 Объявляет — FWriteScopeLock ExistenceWriteLock(ExistenceLock);
2111 Объявляет — FThreadsafePackageData& Value = ThreadsafePackageDatas.FindOrAdd(PackageName);
2112 Объявляет — bool bNew = false;
2113 Если (!Value.bInitialized)
2115   Записывает в Value.bInitialized значение true
2116   Записывает в bNew значение true
2118 Вызывает Callback(Value, bNew)
```

<a id="sym-1120974"></a>

## UE::Cook::FPackageDatas::FindThreadsafePackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2121 · function

```
TOptional<FThreadsafePackageData> UE::Cook::FPackageDatas::FindThreadsafePackageData(FName PackageName)
```

AST · строки 2121–2126

```
2123 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2124 Объявляет — FThreadsafePackageData* Value = ThreadsafePackageDatas.Find(PackageName);
2125 Возвращает Value ? TOptional<FThreadsafePackageData>(*Value) : TOptional<FThreadsafePackageData>()
```

<a id="sym-1120975"></a>

## UE::Cook::FPackageDatas::ForEachPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2129 · function

```
void UE::Cook::FPackageDatas::ForEachPendingCookedPlatformData(const FunctionType & Function)
```

AST · строки 2129–2138

```
2131 Перебор — for (FPendingCookedPlatformDataContainer& Container : PendingCookedPlatformDataLists)
2133   Перебор — for (FPendingCookedPlatformData& Data : Container)
2135     Вызывает Function(Data)
```

<a id="sym-1120976"></a>

## UE::Cook::FPackageDatas::GetPendingCookedPlatformDataNum

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2140 · function

```
int32 UE::Cook::FPackageDatas::GetPendingCookedPlatformDataNum() const
```

AST · строки 2140–2143

```
2142 Возвращает PendingCookedPlatformDataNum
```

<a id="sym-1120977"></a>

## UE::Cook::FPackageDatas::LockAndEnumeratePackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2146 · function

```
void UE::Cook::FPackageDatas::LockAndEnumeratePackageDatas(CallbackType && Callback)
```

AST · строки 2146–2150

```
2148 Объявляет — FReadScopeLock ExistenceReadLock(ExistenceLock);
2149 Вызывает EnumeratePackageDatasWithinLock(Forward<CallbackType>(Callback))
```

<a id="sym-1120978"></a>

## UE::Cook::FPackageDatas::GetCachedCookedPlatformDataObjects

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2152 · function

```
FMapOfCachedCookedPlatformDataState & UE::Cook::FPackageDatas::GetCachedCookedPlatformDataObjects()
```

Границы Ctags · строки 2152–2155

```
2154 Возвращает CachedCookedPlatformDataObjects
```

<a id="sym-1120979"></a>

## UE::Cook::FPackageDatas::EnumeratePackageDatasWithinLock

Source/Editor/UnrealEd/Private/Cooker/CookPackageData.h, строка 2158 · function

```
void UE::Cook::FPackageDatas::EnumeratePackageDatasWithinLock(CallbackType && Callback)
```

AST · строки 2158–2161

```
2160 Вызывает Allocator.EnumerateAllocations(Forward<CallbackType>(Callback))
```

<a id="sym-1120980"></a>

## UE::Cook::FPackagePreloader::InitializeConfig

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 28 · function

```
void UE::Cook::FPackagePreloader::InitializeConfig()
```

AST · строки 28–34

```
30 Записывает в bConfigInitialized значение true
32 Записывает в bAllowPreloadImports значение true
33 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("-CookPreloadImports="), bAllowPreloadImports)
```

<a id="sym-1120981"></a>

## UE::Cook::FPackagePreloader::~FPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 36 · function

```
UE::Cook::FPackagePreloader::~FPackagePreloader()
```

AST · строки 36–42

```
40 Вызывает SendToState(EPreloaderState::Inactive, ESendFlags::QueueNone)
41 Вызывает PackageData.OnPackagePreloaderDestroyed(*this)
```

<a id="sym-1120982"></a>

## UE::Cook::FPackagePreloader::Shutdown

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 44 · function

```
void UE::Cook::FPackagePreloader::Shutdown()
```

AST · строки 44–48

```
46 Объявляет — TRefCountPtr<FPackagePreloader> LocalRef(this);
47 Вызывает SendToState(EPreloaderState::Inactive, ESendFlags::QueueAddAndRemove)
```

<a id="sym-1120983"></a>

## UE::Cook::FPackagePreloader::TraverseImportGraph

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 51 · function

```
void UE::Cook::FPackagePreloader::TraverseImportGraph(ShouldKeepFunc && ShouldKeep,ReportAndIsContinueFunc && ReportAndIsContinue,bool bAllowGather)
```

AST · строки 51–135

```
56 Вызывает check(VisitState == EGraphVisitState::Unvisited)
58 Операция — struct FStackData { FPackagePreloader* Preloader = nullptr; int32 NextImport = 0; FStackData(FPackagePreloader* InPreloader) : Preloader(InPreloader) { } }
68 Объявляет — TArray<FStackData, TInlineAllocator<16>> Stack;
69 Объявляет — TArray<FPackagePreloader*, TInlineAllocator<128>> VisitedList;
72 Вызывает Stack.Emplace(this)
73 Цикл с условием — while (!Stack.IsEmpty())
75   Объявляет — FStackData& Top = Stack.Last();
79   Если (Top.NextImport == 0)
81     Если (Top.Preloader->VisitState != EGraphVisitState::Unvisited)
84       Вызывает Stack.Pop(EAllowShrinking::No)
85       Переходит к следующей итерации — continue;
88     Если (!ShouldKeep(*Top.Preloader))
91       Записывает в Top.Preloader->VisitState значение EGraphVisitState::Visited
92       Вызывает VisitedList.Add(Top.Preloader)
93       Вызывает Stack.Pop(EAllowShrinking::No)
94       Переходит к следующей итерации — continue;
97     Если (!ReportAndIsContinue(*Top.Preloader))
100       Выходит из ближайшего цикла или switch — break;
104     Если (bAllowGather)
106       Вызывает Top.Preloader->GatherUnloadedImports()
110     Записывает в Top.Preloader->VisitState значение EGraphVisitState::InProgress
111     Вызывает VisitedList.Add(Top.Preloader)
117   Если (Top.NextImport < Top.Preloader->UnloadedImports.Num())
119     Объявляет — FPackagePreloader* Import = Top.Preloader->UnloadedImports[Top.NextImport++];
120     Вызывает Stack.Emplace(Import)
122     Переходит к следующей итерации — continue;
126   Записывает в Top.Preloader->VisitState значение EGraphVisitState::Visited
127   Вызывает Stack.Pop(EAllowShrinking::No)
131 Перебор — for (FPackagePreloader* PackagePreloader : VisitedList)
133   Записывает в PackagePreloader->VisitState значение EGraphVisitState::Unvisited
```

<a id="sym-1120984"></a>

## UE::Cook::FPackagePreloader::TraverseImportGraph::FStackData::FStackData

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 63 · function

```
UE::Cook::FPackagePreloader::TraverseImportGraph::FStackData::FStackData(FPackagePreloader * InPreloader)
```

AST · строки 63–66

```
64 Инициализирует — : Preloader(InPreloader)
65 Пустое тело функции.
```

<a id="sym-1120985"></a>

## UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 137 · function

```
void UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree(TArray<TRefCountPtr<FPackagePreloader>> & OutPreloaders)
```

AST · строки 137–152

```
139 Вызывает TraverseImportGraph( [](FPackagePreloader& Preloader) -> bool // ShouldKeep { // Traverse every import; TraverseImportGraph already filters the imports by NeedsLoad return true; }, [&OutPreloaders](FPackagePreloader& Preloader) -> bool // ReportAndIsContinue { OutPreloaders.Add(&Preloader); return true; // Continue iterating through the entire unloaded import graph }, true /* bAllowGather */ )
```

<a id="sym-1120986"></a>

## UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree::__anonebeed21d0102

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 141 · function

```
bool UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree::__anonebeed21d0102(FPackagePreloader& Preloader)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — []
143 Возвращает true
```

<a id="sym-1120987"></a>

## UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree::__anonebeed21d0202

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 146 · function

```
bool UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree::__anonebeed21d0202(FPackagePreloader& Preloader)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [&OutPreloaders]
147 Вызывает OutPreloaders.Add(&Preloader)
148 Возвращает true
```

<a id="sym-1120988"></a>

## UE::Cook::FPackagePreloader::GatherUnloadedImports

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 154 · function

```
void UE::Cook::FPackagePreloader::GatherUnloadedImports()
```

AST · строки 154–197

```
156 Если (IsImportsGathered())
158   Завершает вызов без значения
160 Вызывает SetIsImportsGathered(true)
162 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
163 Объявляет — TArray<FName> ImportNames;
164 Объявляет — FPackageDatas& PackageDatas = PackageData.GetPackageDatas();
166 Вызывает AssetRegistry.GetDependencies(PackageData.GetPackageName(), ImportNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
168 Вызывает UnloadedImports.Reset(ImportNames.Num())
169 Перебор — for (FName ImportName : ImportNames)
171   Объявляет — FPackageData* ImportData = PackageDatas.TryAddPackageDataByPackageName(ImportName);
172   Если (!ImportData)
174     Переходит к следующей итерации — continue;
177   Объявляет — TRefCountPtr<FPackagePreloader> ImportPreloader = ImportData->GetPackagePreloader();
178   Если (!ImportPreloader)
182     Если (FPackagePreloader::IsPackageLoaded(*ImportData))
184       Переходит к следующей итерации — continue;
186     Записывает в ImportPreloader значение ImportData->CreatePackagePreloader()
188   Иначе
190     Если (!ImportPreloader->NeedsLoad())
192       Переходит к следующей итерации — continue;
195   Вызывает UnloadedImports.Add(MoveTemp(ImportPreloader))
```

<a id="sym-1120989"></a>

## UE::Cook::FPackagePreloader::EmptyImports

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 199 · function

```
void UE::Cook::FPackagePreloader::EmptyImports()
```

AST · строки 199–203

```
201 Вызывает UnloadedImports.Empty()
202 Вызывает SetIsImportsGathered(false)
```

<a id="sym-1120990"></a>

## UE::Cook::FPackagePreloader::TryPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 205 · function

```
bool UE::Cook::FPackagePreloader::TryPreload(FString * OutFailReason)
```

AST · строки 205–406

```
207 Объявляет — bool bTreatPackageAsLoaded = WasLoadAttempted() || IsPackageLoaded();
208 Если (bTreatPackageAsLoaded)
210   Если (AsyncRequest || IsPreloaded())
212     Если (AsyncRequest && !AsyncRequest->IsCompleted())
216       Если (OutFailReason)
218         Записывает в *OutFailReason значение TEXT("Package is loaded but AsyncRequest is not completed")
220       Возвращает false
224     Вызывает ClearPreload()
226   Вызывает SetIsPreloadAttempted(true)
227   Возвращает true
229 Иначе
231   Если (IsPreloadAttempted())
233     Возвращает true
235   Иначе
235     Если (AsyncRequest && AsyncRequest->IsFailed())
237       Вызывает SetIsPreloadAttempted(true)
238       Возвращает true
242 Если (PackageData.IsGenerated())
245   Вызывает ClearPreload()
246   Вызывает SetIsPreloadAttempted(true)
247   Возвращает true
249 Если (IsAsyncLoadingMultithreaded())
251   Объявляет — bool bResetOldAsyncRequest = false;
252   Если (AsyncRequest && AsyncRequest->IsCompleted() && !IsPackageLoaded())
256     Вызывает AsyncRequest.Reset()
258     Вызывает PackageData.GetPackageDatas().GetMonitor().OnPreloadAllocatedChanged(PackageData, false)
259     Записывает в bResetOldAsyncRequest значение true
260     Если (OutFailReason)
262       Записывает в *OutFailReason значение TEXT("AsyncRequest was completed but package is not loaded")
266   Если (!AsyncRequest.IsValid())
271     Объявляет — static FName ScriptPackageNameEngine(TEXT("/Script/Engine"));
272     Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(ScriptPackageNameEngine, PackageAccessTrackingOps::NAME_Load)
274     Вызывает PackageData.GetPackageDatas().GetMonitor().OnPreloadAllocatedChanged(PackageData, true)
275     Записывает в AsyncRequest значение MakeShared<FAsyncRequest>()
276     Объявляет — int32 RequestID = LoadPackageAsync( PackageData.GetFileName().ToString(), FLoadPackageAsyncDelegate::CreateLambda( [AsyncRequest = AsyncRequest, PackageName = this->PackageData.GetPackageName()] (const FName&, UPackage* LoadedPackage, EAsyncLoadingResult::Type) { if (!LoadedPackage) { // PackageLoad failed, mark the preload as complete; UCookOnTheFlyServer::LoadPackageInQueue will // call LoadPackage and handle the error. AsyncRequest->SetFailed(); } else if (LoadedPackage->GetFName() != PackageName) { // The PackageName is not the name that we loaded. This can happen due to CoreRedirects. // Do not attempt to handle this here in the preloader; just mark the preload complete. // UCookOnTheFlyServer::LoadPackageInQueue will call LoadPackage and will detect the renamed // package there and will handle the update of the cooker. AsyncRequest->SetFailed(); } else if (!FPackagePreloader::IsPackageLoaded(PackageName)) { UE_LOGF(LogCook, Error, "Package %ls finished loading asynchronously, but IsPackageLoaded returned false. We will try to recover, but this error is unexpected.", *PackageName.ToString()); AsyncRequest->SetFailed(); } else { AsyncRequest->SetSucceeded(); } } ), 32 /* Use arbitrary higher priority for preload as we're going to need them very soon */ );
311     Вызывает AsyncRequest->SetRequestID(RequestID)
313     Если (OutFailReason && !bResetOldAsyncRequest)
315       Записывает в *OutFailReason значение TEXT("AsyncRequest was not yet created")
318   Иначе
320     Если (OutFailReason)
322       Записывает в *OutFailReason значение TEXT("AsyncRequest is not yet complete")
327   Возвращает false
329 Если (!PreloadableFile.Get())
331   Если (FEditorDomain* EditorDomain(FEditorDomain::Get()); EditorDomain && EditorDomain->IsReadingPackages())
334     Вызывает EditorDomain->PrecachePackageDigest(PackageData.GetPackageName())
336   Объявляет — TStringBuilder<NAME_SIZE> FileNameString;
337   Вызывает PackageData.GetFileName().ToString(FileNameString)
338   Вызывает PreloadableFile.Set(MakeShared<FPreloadableArchive>(FileNameString.ToString()), PackageData)
339   Вызывает PreloadableFile.Get()->InitializeAsync([this]() { TStringBuilder<NAME_SIZE> FileNameString; // Note this async callback has an read of PackageData->GetFilename and a write of this->PreloadableFileOpenResult // outside of a critical section. This read and write is allowed because GetFilename does // not change until the PackageData is destructed, and the destructor does not run and other threads do not read // or write PreloadableFileOpenResult until after PreloadableFile.Get() has finished initialization // and this callback is therefore complete. // The code that accomplishes that waiting is in TryPreload (via IsInitialized) and ClearPreload // (via ReleaseCache) PackageData.GetFileName().ToString(FileNameString); FPackagePath PackagePath = FPackagePath::FromLocalPath(FileNameString); FOpenPackageResult Result = IPackageResourceManager::Get().OpenReadPackage(PackagePath); if (Result.Archive) { this->PreloadableFileOpenResult.CopyMetaData(Result); } return Result.Archive.Release(); }, FPreloadableFile::Flags::PreloadHandle | FPreloadableFile::Flags::Prime)
360 Объявляет — const TSharedPtr<FPreloadableArchive>& FilePtr = PreloadableFile.Get();
361 Если (!FilePtr->IsInitialized())
363   Если (PackageData.GetUrgency() == EUrgency::Blocking)
367     Вызывает FilePtr->WaitForInitialization()
368     Вызывает check(FilePtr->IsInitialized())
370   Иначе
372     Если (OutFailReason)
374       Записывает в *OutFailReason значение TEXT("Waiting on PreloadableFile async load")
377     Возвращает false
380 Если (FilePtr->TotalSize() < 0)
382   Вызывает UE_LOGF(LogCook, Warning, "Failed to find file when preloading %ls.", *PackageData.GetFileName().ToString())
384   Вызывает SetIsPreloadAttempted(true)
385   Вызывает PreloadableFile.Reset(PackageData)
386   Записывает в PreloadableFileOpenResult значение FOpenPackageResult()
387   Возвращает true
390 Объявляет — TStringBuilder<NAME_SIZE> FileNameString;
391 Вызывает PackageData.GetFileName().ToString(FileNameString)
392 Если (!IPackageResourceManager::TryRegisterPreloadableArchive(FPackagePath::FromLocalPath(FileNameString), FilePtr, PreloadableFileOpenResult))
395   Вызывает UE_LOGF(LogCook, Warning, "Failed to register %ls for preload.", *PackageData.GetFileName().ToString())
397   Вызывает SetIsPreloadAttempted(true)
398   Вызывает PreloadableFile.Reset(PackageData)
399   Записывает в PreloadableFileOpenResult значение FOpenPackageResult()
400   Возвращает true
403 Вызывает SetIsPreloaded(true)
404 Вызывает SetIsPreloadAttempted(true)
405 Возвращает true
```

<a id="sym-1120991"></a>

## UE::Cook::FPackagePreloader::TryPreload::__anonebeed21d0302

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 281 · function

```
UE::Cook::FPackagePreloader::TryPreload::__anonebeed21d0302(const FName&, UPackage* LoadedPackage, EAsyncLoadingResult::Type)
```

Лямбда AST · строки 281–307

```
279 Захват лямбды — [AsyncRequest = AsyncRequest, PackageName = this->PackageData.GetPackageName()]
282 Если (!LoadedPackage)
286   Вызывает AsyncRequest->SetFailed()
288 Иначе
288   Если (LoadedPackage->GetFName() != PackageName)
294     Вызывает AsyncRequest->SetFailed()
296   Иначе
296     Если (!FPackagePreloader::IsPackageLoaded(PackageName))
298       Вызывает UE_LOGF(LogCook, Error, "Package %ls finished loading asynchronously, but IsPackageLoaded returned false. We will try to recover, but this error is unexpected.", *PackageName.ToString())
301       Вызывает AsyncRequest->SetFailed()
303     Иначе
305       Вызывает AsyncRequest->SetSucceeded()
```

<a id="sym-1120992"></a>

## UE::Cook::FPackagePreloader::TryPreload::__anonebeed21d0402

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 340 · function

```
UE::Cook::FPackagePreloader::TryPreload::__anonebeed21d0402()
```

Лямбда AST · строки 340–357

```
339 Захват лямбды — [this]
341 Объявляет — TStringBuilder<NAME_SIZE> FileNameString;
349 Вызывает PackageData.GetFileName().ToString(FileNameString)
350 Объявляет — FPackagePath PackagePath = FPackagePath::FromLocalPath(FileNameString);
351 Объявляет — FOpenPackageResult Result = IPackageResourceManager::Get().OpenReadPackage(PackagePath);
352 Если (Result.Archive)
354   Вызывает this->PreloadableFileOpenResult.CopyMetaData(Result)
356 Возвращает Result.Archive.Release()
```

<a id="sym-1120993"></a>

## UE::Cook::FPackagePreloader::ClearPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 408 · function

```
void UE::Cook::FPackagePreloader::ClearPreload()
```

AST · строки 408–444

```
410 Если (AsyncRequest)
412   Если (!AsyncRequest->IsCompleted())
414     Вызывает FlushAsyncLoading(AsyncRequest->GetRequestID())
415     Вызывает check(AsyncRequest->IsCompleted())
417   Вызывает PackageData.GetPackageDatas().GetMonitor().OnPreloadAllocatedChanged(PackageData, false)
418   Вызывает AsyncRequest.Reset()
421 Объявляет — const TSharedPtr<FPreloadableArchive>& FilePtr = PreloadableFile.Get();
422 Если (IsPreloaded())
424   Вызывает check(FilePtr)
425   Объявляет — TStringBuilder<NAME_SIZE> FileNameString;
426   Вызывает PackageData.GetFileName().ToString(FileNameString)
427   Если (IPackageResourceManager::UnRegisterPreloadableArchive(FPackagePath::FromLocalPath(FileNameString)))
429     Вызывает UE_LOGF(LogCook, Display, "PreloadableFile was created for %ls but never used. This is wasteful and bad for cook performance.", *PackageData.GetPackageName().ToString())
433   Вызывает FilePtr->ReleaseCache()
435 Иначе
437   Вызывает check(!FilePtr || !FilePtr->IsCacheAllocated())
440 Вызывает PreloadableFile.Reset(PackageData)
441 Записывает в PreloadableFileOpenResult значение FOpenPackageResult()
442 Вызывает SetIsPreloaded(false)
443 Вызывает SetIsPreloadAttempted(false)
```

<a id="sym-1120994"></a>

## UE::Cook::FPackagePreloader::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 446 · function

```
void UE::Cook::FPackagePreloader::PostGarbageCollect()
```

AST · строки 446–485

```
449 Вызывает SetIsImportsGathered(false)
452 Вызывает SetLoadAttempted(false)
454 Если (!AsyncRequest && !PreloadableFile.Get())
458   Вызывает ClearPreload()
460 Иначе
462   Если (AsyncRequest)
466     Вызывает ClearPreload()
469   Если (PreloadableFile.Get() && IsPreloaded() && !PreloadableFile.Get()->HasValidData())
476     Вызывает ClearPreload()
481 Если (State > EPreloaderState::ActivePreload)
483   Вызывает SendToState(EPreloaderState::ActivePreload, ESendFlags::QueueAddAndRemove)
```

<a id="sym-1120995"></a>

## UE::Cook::FPackagePreloader::OnPackageLeaveLoadState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 487 · function

```
void UE::Cook::FPackagePreloader::OnPackageLeaveLoadState()
```

AST · строки 487–508

```
491 Если (HasInitializedRequestedLoads())
493   Вызывает SetHasInitializedRequestedLoads(false)
496   Вызывает check(CountFromRequestedLoads > 0)
498   Вызывает IncrementCountFromRequestedLoads()
500   Перебор — for (TRefCountPtr<FPackagePreloader>& Other : RequestedLoads)
502     Вызывает Other->DecrementCountFromRequestedLoads()
504   Вызывает RequestedLoads.Empty()
506   Вызывает DecrementCountFromRequestedLoads()
```

<a id="sym-1120996"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 510 · function

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded() const
```

AST · строки 510–513

```
512 Возвращает IsPackageLoaded(PackageData.GetPackageName())
```

<a id="sym-1120997"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 515 · function

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded(const FPackageData & InPackageData)
```

AST · строки 515–518

```
517 Возвращает IsPackageLoaded(InPackageData.GetPackageName())
```

<a id="sym-1120998"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 520 · function

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded(FName InPackageName)
```

AST · строки 520–523

```
522 Возвращает FindObjectFast<UPackage>(nullptr, InPackageName) != nullptr
```

<a id="sym-1120999"></a>

## UE::Cook::FPackagePreloader::IncrementCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 525 · function

```
void UE::Cook::FPackagePreloader::IncrementCountFromRequestedLoads()
```

AST · строки 525–528

```
527 Операция — ++CountFromRequestedLoads
```

<a id="sym-1121000"></a>

## UE::Cook::FPackagePreloader::DecrementCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 530 · function

```
void UE::Cook::FPackagePreloader::DecrementCountFromRequestedLoads()
```

AST · строки 530–539

```
532 Вызывает check(CountFromRequestedLoads > 0)
533 Операция — --CountFromRequestedLoads
535 Если (CountFromRequestedLoads == 0 && GetState() != EPreloaderState::Inactive)
537   Вызывает SendToState(EPreloaderState::Inactive, ESendFlags::QueueAddAndRemove)
```

