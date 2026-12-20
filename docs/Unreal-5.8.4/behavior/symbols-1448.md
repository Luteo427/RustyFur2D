# Записи 1447001–1448000

[По модулям](README.md) · [Предыдущий том](symbols-1447.md) · [Следующий том](symbols-1449.md)

<a id="sym-1447001"></a>

## UInterchangeBaseNodeContainer::GetCachedNodeChildrenUids

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 309 · function

```
TArray<FString> * UInterchangeBaseNodeContainer::GetCachedNodeChildrenUids(const FString & NodeUniqueID) const
```

AST · строки 309–317

```
311 Если (TArray<FString>* CacheChildrenPtr = ChildrenCache.Find(NodeUniqueID))
313   Возвращает CacheChildrenPtr
316 Возвращает nullptr
```

<a id="sym-1447002"></a>

## UInterchangeBaseNodeContainer::GetNodeChildren

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 319 · function

```
UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildren(const FString & NodeUniqueID,int32 ChildIndex)
```

Возвращает результат GetNodeChildrenInternal с аргументами NodeUniqueID, ChildIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает GetNodeChildrenInternal(NodeUniqueID, ChildIndex)
```

<a id="sym-1447003"></a>

## UInterchangeBaseNodeContainer::GetNodeChildren

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 324 · function

```
const UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildren(const FString & NodeUniqueID,int32 ChildIndex) const
```

AST · строки 324–327

```
326 Возвращает const_cast<UInterchangeBaseNodeContainer*>(this)->GetNodeChildrenInternal(NodeUniqueID, ChildIndex)
```

<a id="sym-1447004"></a>

## UInterchangeBaseNodeContainer::SerializeNodeContainerData

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 329 · function

```
void UInterchangeBaseNodeContainer::SerializeNodeContainerData(FArchive & Ar)
```

AST · строки 329–394

```
331 Если (Ar.IsLoading())
333   Вызывает Nodes.Reset()
335 Объявляет — int32 NodeCount = Nodes.Num();
336 Операция — Ar << NodeCount
338 Если (Ar.IsSaving())
341   Объявляет — auto SerializeNodePair = [&Ar](UInterchangeBaseNode* BaseNode) { FString ClassFullName = BaseNode->GetClass()->GetFullName(); Ar << ClassFullName; BaseNode->Serialize(Ar); };
348   Перебор — for (auto NodePair : Nodes)
350     Вызывает SerializeNodePair(NodePair.Value)
353 Иначе
353   Если (Ar.IsLoading())
356     Объявляет — TMap<FString, UClass*> ClassPerName;
358     Объявляет — TArray<UClass*> Classes;
359     Вызывает GetDerivedClasses(UInterchangeBaseNode::StaticClass(), Classes)
361     Перебор — for (UClass* Class : Classes)
363       Вызывает ClassPerName.Add(Class->GetFullName(), Class)
367     Вызывает ClassPerName.Add(UInterchangeBaseNode::StaticClass()->GetFullName(), UInterchangeBaseNode::StaticClass())
369     Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeCount; ++NodeIndex)
371       Объявляет — FString ClassFullName;
372       Операция — Ar << ClassFullName
374       Объявляет — FCoreRedirectObjectName RedirectedObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(ClassFullName));
375       Если (RedirectedObjectName.IsValid())
377         Записывает в ClassFullName значение RedirectedObjectName.ToString()
381       Если (!ensure(ClassPerName.Contains(ClassFullName)))
384         Завершает вызов без значения
386       Объявляет — UClass* ToCreateClass = ClassPerName.FindChecked(ClassFullName);
388       Объявляет — UInterchangeBaseNode* BaseNode = NewObject<UInterchangeBaseNode>(this, ToCreateClass);
389       Вызывает BaseNode->Serialize(Ar)
390       Вызывает AddNode(BaseNode)
392     Вызывает ComputeChildrenCache()
```

<a id="sym-1447005"></a>

## UInterchangeBaseNodeContainer::SerializeNodeContainerData::__anon2602ba560202

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 342 · function

```
UInterchangeBaseNodeContainer::SerializeNodeContainerData::__anon2602ba560202(UInterchangeBaseNode* BaseNode)
```

Лямбда AST · строки 342–346

```
341 Захват лямбды — [&Ar]
343 Объявляет — FString ClassFullName = BaseNode->GetClass()->GetFullName();
344 Операция — Ar << ClassFullName
345 Вызывает BaseNode->Serialize(Ar)
```

<a id="sym-1447006"></a>

## UInterchangeBaseNodeContainer::SaveToFile

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 396 · function

```
void UInterchangeBaseNodeContainer::SaveToFile(const FString & Filename)
```

AST с фрагментами · строки 396–405

```
398 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::SaveToFile)
399 Объявляет — FLargeMemoryWriter Ar;
400 Вызывает SerializeNodeContainerData(Ar)
401 Объявляет — uint8* ArchiveData = Ar.GetData();
402 Объявляет — int64 ArchiveSize = Ar.TotalSize();
403 Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
404 Вызывает FFileHelper::SaveArrayToFile(Buffer, *Filename)
```

<a id="sym-1447007"></a>

## UInterchangeBaseNodeContainer::LoadFromFile

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 407 · function

```
void UInterchangeBaseNodeContainer::LoadFromFile(const FString & Filename)
```

AST с фрагментами · строки 407–424

```
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::LoadFromFile) //All sub object should be gone with the reset Nodes.Reset()
412 Объявляет — TArray64<uint8> Buffer;
413 Вызывает FFileHelper::LoadFileToArray(Buffer, *Filename)
414 Объявляет — uint8* FileData = Buffer.GetData();
415 Объявляет — int64 FileDataSize = Buffer.Num();
416 Если (FileDataSize < 1)
419   Завершает вызов без значения
422 Объявляет — FLargeMemoryReader Ar(FileData, FileDataSize);
423 Вызывает SerializeNodeContainerData(Ar)
```

<a id="sym-1447008"></a>

## UInterchangeBaseNodeContainer::ComputeChildrenCache

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 426 · function

```
void UInterchangeBaseNodeContainer::ComputeChildrenCache()
```

AST с фрагментами · строки 426–444

```
428 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::ComputeChildrenCache)
429 Вызывает ResetChildrenCache()
430 Перебор — for (const auto& NodeKeyValue : Nodes)
433   Объявляет — const FString ParentUid = NodeKeyValue.Value->GetParentUid();
434   Если (!ParentUid.IsEmpty())
436     Объявляет — TArray<FString>& Children = ChildrenCache.FindOrAdd(ParentUid);
437     Вызывает Children.Add(NodeKeyValue.Key)
440 Перебор — for (TPair<FString, TArray<FString>>& ParentChildrenCache : ChildrenCache)
442   Вызывает InternalReorderChildren(ParentChildrenCache.Value)
```

<a id="sym-1447009"></a>

## UInterchangeBaseNodeContainer::SetChildrenCache

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 446 · function

```
void UInterchangeBaseNodeContainer::SetChildrenCache(const TMap<FString,TArray<FString>> & InChildrenCache)
```

AST с фрагментами · строки 446–452

```
448 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::SetChildrenCache)
450 Вызывает ChildrenCache.Reset()
451 Вызывает ChildrenCache.Append(InChildrenCache)
```

<a id="sym-1447010"></a>

## UInterchangeBaseNodeContainer::GetChildrenCache

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 454 · function

```
TMap<FString,TArray<FString>> & UInterchangeBaseNodeContainer::GetChildrenCache()
```

Границы Ctags · строки 454–457

```
456 Возвращает ChildrenCache
```

<a id="sym-1447011"></a>

## UInterchangeBaseNodeContainer::InternalReorderChildren

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 459 · function

```
void UInterchangeBaseNodeContainer::InternalReorderChildren(TArray<FString> & Children) const
```

AST с фрагментами · строки 459–500

```
461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::InternalReorderChildren)
462 Объявляет — bool bSortChildren = false;
463 Объявляет — const int32 ChildrenCount = Children.Num();
464 Объявляет — TMap<int32, FString> NodeChildIndexCache;
465 Вызывает NodeChildIndexCache.Reserve(ChildrenCount)
466 Цикл — for(int32 ChildIndex = 0; ChildIndex < ChildrenCount; ++ChildIndex)
468   Объявляет — const FString& ChildUid = Children[ChildIndex];
469   Объявляет — const UInterchangeBaseNode* Node = GetNode(ChildUid);
470   Объявляет — int32 ChildDesiredIndex = Node ? Node->GetDesiredChildIndex() : INDEX_NONE;
471   Если (ChildDesiredIndex != INDEX_NONE)
473     Записывает в bSortChildren значение true
475   Иначе
478     Записывает в ChildDesiredIndex значение ChildrenCount + ChildIndex
480   Записывает в NodeChildIndexCache.FindOrAdd(ChildDesiredIndex) значение ChildUid
484 Если (!bSortChildren)
486   Завершает вызов без значения
489 Вызывает NodeChildIndexCache.KeySort([](const int32& ChildA, const int32& ChildB) { return ChildA < ChildB; })
494 Вызывает Children.Reset()
496 Перебор — for (const TPair<int32, FString>& ChildData : NodeChildIndexCache)
498   Вызывает Children.Add(ChildData.Value)
```

<a id="sym-1447012"></a>

## UInterchangeBaseNodeContainer::InternalReorderChildren::__anon2602ba560302

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 490 · function

```
UInterchangeBaseNodeContainer::InternalReorderChildren::__anon2602ba560302(const int32& ChildA, const int32& ChildB)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — []
491 Возвращает ChildA < ChildB
```

<a id="sym-1447013"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenInternal

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 502 · function

```
UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildrenInternal(const FString & NodeUniqueID,int32 ChildIndex)
```

AST · строки 502–511

```
504 Объявляет — TArray<FString> ChildrenUids = GetNodeChildrenUids(NodeUniqueID);
505 Если (!ChildrenUids.IsValidIndex(ChildIndex))
507   Возвращает nullptr
510 Возвращает Nodes.FindRef(ChildrenUids[ChildIndex])
```

<a id="sym-1447014"></a>

## UInterchangeBaseNodeContainer::GetIsAncestor

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 513 · function

```
bool UInterchangeBaseNodeContainer::GetIsAncestor(const FString & NodeUniqueID,const FString & AncestorUID) const
```

AST · строки 513–535

```
515 Объявляет — FString CurrentNodeUID = NodeUniqueID;
517 Цикл с условием — while (CurrentNodeUID != UInterchangeBaseNode::InvalidNodeUid())
519   Объявляет — UInterchangeBaseNode* Node = Nodes.FindRef(CurrentNodeUID);
520   Если (!Node)
522     Выходит из ближайшего цикла или switch — break;
524   Объявляет — const FString& ParentUID = Node->GetParentUid();
526   Если (AncestorUID == ParentUID)
528     Возвращает true
531   Записывает в CurrentNodeUID значение ParentUID
534 Возвращает false
```

<a id="sym-1447015"></a>

## UInterchangeBaseNodeContainer::SetupNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 537 · function

```
void UInterchangeBaseNodeContainer::SetupNode(UInterchangeBaseNode * Node,const FString & NodeUID,const FString & DisplayLabel,EInterchangeNodeContainerType ContainerType,const FString & ParentNodeUID)
```

AST · строки 537–549

```
541 Вызывает Node->InitializeNode(NodeUID, DisplayLabel, ContainerType)
543 Вызывает AddNode(Node)
545 Если (ParentNodeUID.Len())
547   Вызывает SetNodeParentUid(NodeUID, ParentNodeUID)
```

<a id="sym-1447016"></a>

## UInterchangeBaseNodeContainer::SetupAndReplaceFactoryNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 551 · function

```
void UInterchangeBaseNodeContainer::SetupAndReplaceFactoryNode(UInterchangeFactoryBaseNode * Node,const FString & NodeUID,const FString & DisplayLabel,EInterchangeNodeContainerType ContainerType,const FString & OldNodeUID,const FString & ParentNodeUID)
```

AST · строки 551–560

```
556 Если (RemoveFactoryNode(OldNodeUID))
558   Вызывает SetupNode(Node, NodeUID, DisplayLabel, ContainerType, ParentNodeUID)
```

<a id="sym-1447017"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 19 · function

```
const FString & UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FString BaseNodeFactoryDependencies_BaseKey = "__BaseNodeFactoryDependencies__";
22 Возвращает BaseNodeFactoryDependencies_BaseKey
```

<a id="sym-1447018"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::AttributesAppliedThroughDelegatesBaseKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 25 · function

```
const FString & UE::Interchange::FFactoryBaseNodeStaticData::AttributesAppliedThroughDelegatesBaseKey()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static FString AttributesAppliedThroughDelegates_BaseKey = "__AttributeAppliedThroughDelegate__";
28 Возвращает AttributesAppliedThroughDelegates_BaseKey
```

<a id="sym-1447019"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 31 · function

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FAttributeKey AttributeKey(TEXT("__Reimport_Strategy_Flags_Key__"));
34 Возвращает AttributeKey
```

<a id="sym-1447020"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 37 · function

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static FAttributeKey AttributeKey(TEXT("__Internal_Task_Skip_Node__"));
40 Возвращает AttributeKey
```

<a id="sym-1447021"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 43 · function

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FAttributeKey AttributeKey(TEXT("__Internal_Task_Force_Node_Reimport__"));
46 Возвращает AttributeKey
```

<a id="sym-1447022"></a>

## UInterchangeFactoryBaseNode::UInterchangeFactoryBaseNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 53 · function

```
UInterchangeFactoryBaseNode::UInterchangeFactoryBaseNode()
```

AST · строки 53–59

```
55 Вызывает FactoryDependencies.Initialize(Attributes, UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey())
56 Вызывает AttributesAppliedThroughDelegates.Initialize(Attributes, UE::Interchange::FFactoryBaseNodeStaticData::AttributesAppliedThroughDelegatesBaseKey())
58 Вызывает RegisterAttribute<uint8>(UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey(), static_cast<uint8>(EReimportStrategyFlags::ApplyNoProperties))
```

<a id="sym-1447023"></a>

## UInterchangeFactoryBaseNode::GetKeyDisplayName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 62 · function

```
FString UInterchangeFactoryBaseNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 62–96

```
64 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
65 Объявляет — const FString OriginalKeyName = KeyDisplayName;
66 Если (NodeAttributeKey == Macro_CustomSubPathKey)
68   Записывает в KeyDisplayName значение TEXT("Asset Sub-Path")
70 Иначе
70   Если (OriginalKeyName.Equals(UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()))
72     Записывает в KeyDisplayName значение TEXT("Factory Dependencies Count")
74   Иначе
74     Если (OriginalKeyName.StartsWith(UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()))
76       Записывает в KeyDisplayName значение UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Factory Dependencies Index "), OriginalKeyName)
78     Иначе
78       Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey())
80         Записывает в KeyDisplayName значение TEXT("Re-Import Strategy")
82       Иначе
82         Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey())
84           Записывает в KeyDisplayName значение TEXT("Skip Node Import")
86         Иначе
86           Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey())
88             Записывает в KeyDisplayName значение TEXT("Force Node Reimport")
90           Иначе
92             Записывает в KeyDisplayName значение Super::GetKeyDisplayName(NodeAttributeKey)
95 Возвращает KeyDisplayName
```

<a id="sym-1447024"></a>

## UInterchangeFactoryBaseNode::GetAttributeCategory

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 99 · function

```
FString UInterchangeFactoryBaseNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 99–109

```
101 Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()))
103   Возвращает TEXT("FactoryDependencies")
105 Иначе
107   Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-1447025"></a>

## UInterchangeFactoryBaseNode::ShouldHideAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 111 · function

```
bool UInterchangeFactoryBaseNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 111–143

```
113 Если (UserInterfaceContext == EInterchangeNodeUserInterfaceContext::Preview)
115   Объявляет — const FString KeyDisplayName = NodeAttributeKey.ToString();
116   Если (KeyDisplayName.Equals(UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()))
118     Возвращает true
120   Иначе
120     Если (KeyDisplayName.StartsWith(UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()))
122       Возвращает true
124     Иначе
124       Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey())
126         Возвращает true
128       Иначе
128         Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey())
130           Возвращает true
132         Иначе
132           Если (NodeAttributeKey == UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey())
134             Возвращает true
136           Иначе
136             Если (NodeAttributeKey == Macro_CustomReferenceObjectKey)
138               Возвращает true
142 Возвращает Super::ShouldHideAttribute(NodeAttributeKey)
```

<a id="sym-1447026"></a>

## UInterchangeFactoryBaseNode::GetObjectClass

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 146 · function

```
UClass * UInterchangeFactoryBaseNode::GetObjectClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-1447027"></a>

## UInterchangeFactoryBaseNode::GetReimportStrategyFlags

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 151 · function

```
EReimportStrategyFlags UInterchangeFactoryBaseNode::GetReimportStrategyFlags() const
```

AST · строки 151–157

```
153 Вызывает checkSlow(Attributes->ContainAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey()))
154 Объявляет — uint8 ReimportStrategyFlags = static_cast<uint8>(EReimportStrategyFlags::ApplyNoProperties);
155 Вызывает Attributes->GetAttributeHandle<uint8>(UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey()).Get(ReimportStrategyFlags)
156 Возвращает static_cast<EReimportStrategyFlags>(ReimportStrategyFlags)
```

<a id="sym-1447028"></a>

## UInterchangeFactoryBaseNode::SetReimportStrategyFlags

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 159 · function

```
bool UInterchangeFactoryBaseNode::SetReimportStrategyFlags(const EReimportStrategyFlags & ReimportStrategyFlags)
```

AST · строки 159–168

```
161 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey(), static_cast<uint8>(ReimportStrategyFlags));
162 Если (IsAttributeStorageResultSuccess(Result))
164   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<uint8> Handle = Attributes->GetAttributeHandle<uint8>(UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey());
165   Возвращает Handle.IsValid()
167 Возвращает false
```

<a id="sym-1447029"></a>

## UInterchangeFactoryBaseNode::ShouldSkipNodeImport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 170 · function

```
bool UInterchangeFactoryBaseNode::ShouldSkipNodeImport() const
```

AST · строки 170–179

```
172 Если (!Attributes->ContainAttribute(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey()))
174   Возвращает false
176 Объявляет — bool bShouldSkipNodeImport = false;
177 Вызывает Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey()).Get(bShouldSkipNodeImport)
178 Возвращает bShouldSkipNodeImport
```

<a id="sym-1447030"></a>

## UInterchangeFactoryBaseNode::SetSkipNodeImport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 181 · function

```
bool UInterchangeFactoryBaseNode::SetSkipNodeImport()
```

AST · строки 181–190

```
183 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey(), true);
184 Если (IsAttributeStorageResultSuccess(Result))
186   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey());
187   Возвращает Handle.IsValid()
189 Возвращает false
```

<a id="sym-1447031"></a>

## UInterchangeFactoryBaseNode::UnsetSkipNodeImport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 192 · function

```
bool UInterchangeFactoryBaseNode::UnsetSkipNodeImport()
```

AST · строки 192–205

```
194 Если (!Attributes->ContainAttribute(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey()))
196   Возвращает true
198 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->UnregisterAttribute(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey());
199 Если (IsAttributeStorageResultSuccess(Result))
201   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey());
202   Возвращает !Handle.IsValid()
204 Возвращает false
```

<a id="sym-1447032"></a>

## UInterchangeFactoryBaseNode::GetCustomSubPath

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 207 · function

```
bool UInterchangeFactoryBaseNode::GetCustomSubPath(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 207–210

```
209 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SubPath, FString)
```

<a id="sym-1447033"></a>

## UInterchangeFactoryBaseNode::SetCustomSubPath

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 212 · function

```
bool UInterchangeFactoryBaseNode::SetCustomSubPath(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 212–215

```
214 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SubPath, FString)
```

<a id="sym-1447034"></a>

## UInterchangeFactoryBaseNode::GetCustomLevelUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 217 · function

```
bool UInterchangeFactoryBaseNode::GetCustomLevelUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LevelUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LevelUid, FString)
```

<a id="sym-1447035"></a>

## UInterchangeFactoryBaseNode::SetCustomLevelUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 222 · function

```
bool UInterchangeFactoryBaseNode::SetCustomLevelUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами LevelUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LevelUid, FString)
```

<a id="sym-1447036"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependenciesCount

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 228 · function

```
int32 UInterchangeFactoryBaseNode::GetFactoryDependenciesCount() const
```

Возвращает результат FactoryDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FactoryDependencies.GetCount()
```

<a id="sym-1447037"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependency

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 234 · function

```
void UInterchangeFactoryBaseNode::GetFactoryDependency(const int32 Index,FString & OutDependency) const
```

Передаёт управление UE_LOGF с аргументами LogInterchangeCore, Error, "GetFactoryDependency is deprecated and will not return correct value. Please use GetFactoryDependencies/HasFactoryDependency instead.". Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает UE_LOGF(LogInterchangeCore, Error, "GetFactoryDependency is deprecated and will not return correct value. Please use GetFactoryDependencies/HasFactoryDependency instead.")
```

<a id="sym-1447038"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependencies

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 239 · function

```
TSet<FString> UInterchangeFactoryBaseNode::GetFactoryDependencies() const
```

Возвращает результат FactoryDependencies.ToSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает FactoryDependencies.ToSet()
```

<a id="sym-1447039"></a>

## UInterchangeFactoryBaseNode::HasFactoryDependency

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 244 · function

```
bool UInterchangeFactoryBaseNode::HasFactoryDependency(const FString & DependencyUid) const
```

Возвращает результат FactoryDependencies.HasItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FactoryDependencies.HasItem(DependencyUid)
```

<a id="sym-1447040"></a>

## UInterchangeFactoryBaseNode::AddFactoryDependencyUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 249 · function

```
bool UInterchangeFactoryBaseNode::AddFactoryDependencyUid(const FString & DependencyUid)
```

Возвращает результат FactoryDependencies.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FactoryDependencies.AddItem(DependencyUid)
```

<a id="sym-1447041"></a>

## UInterchangeFactoryBaseNode::RemoveFactoryDependencyUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 254 · function

```
bool UInterchangeFactoryBaseNode::RemoveFactoryDependencyUid(const FString & DependencyUid)
```

Возвращает результат FactoryDependencies.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает FactoryDependencies.RemoveItem(DependencyUid)
```

<a id="sym-1447042"></a>

## UInterchangeFactoryBaseNode::GetCustomReferenceObject

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 259 · function

```
bool UInterchangeFactoryBaseNode::GetCustomReferenceObject(FSoftObjectPath & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 259–262

```
261 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ReferenceObject, FSoftObjectPath)
```

<a id="sym-1447043"></a>

## UInterchangeFactoryBaseNode::SetCustomReferenceObject

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 264 · function

```
bool UInterchangeFactoryBaseNode::SetCustomReferenceObject(const FSoftObjectPath & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 264–267

```
266 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ReferenceObject, FSoftObjectPath)
```

<a id="sym-1447044"></a>

## UInterchangeFactoryBaseNode::BuildFactoryNodeUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 269 · function

```
FString UInterchangeFactoryBaseNode::BuildFactoryNodeUid(const FString & TranslatedNodeUid)
```

AST · строки 269–279

```
271 Объявляет — const static FString FactoryPrefix = "Factory_";
273 Если (TranslatedNodeUid.StartsWith(FactoryPrefix))
275   Возвращает TranslatedNodeUid
278 Возвращает FactoryPrefix + TranslatedNodeUid
```

<a id="sym-1447045"></a>

## UInterchangeFactoryBaseNode::BuildTranslatedNodeUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 281 · function

```
FString UInterchangeFactoryBaseNode::BuildTranslatedNodeUid(const FString & InFactoryNodeUid)
```

AST · строки 281–293

```
283 Объявляет — const static FString FactoryPrefix = "Factory_";
285 Объявляет — FStringView View{InFactoryNodeUid};
286 Если (View.StartsWith(FactoryPrefix))
288   Вызывает View.RemovePrefix(FactoryPrefix.Len())
289   Возвращает FString{View}
292 Возвращает InFactoryNodeUid
```

<a id="sym-1447046"></a>

## UInterchangeFactoryBaseNode::ApplyAllCustomAttributeToObject

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 295 · function

```
void UInterchangeFactoryBaseNode::ApplyAllCustomAttributeToObject(UObject * Object) const
```

AST · строки 295–311

```
297 Объявляет — UClass* ObjectClass = Object->GetClass();
298 Перебор — for (const TPair<UClass*, TArray<UE::Interchange::FApplyAttributeToAsset>>& ClassDelegatePair : ApplyCustomAttributeDelegates)
300   Если (ObjectClass->IsChildOf(ClassDelegatePair.Key))
302     Перебор — for (const UE::Interchange::FApplyAttributeToAsset& Delegate : ClassDelegatePair.Value)
304       Если (Delegate.IsBound())
306         Вызывает Delegate.Execute(Object)
```

<a id="sym-1447047"></a>

## UInterchangeFactoryBaseNode::FillAllCustomAttributeFromObject

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 313 · function

```
void UInterchangeFactoryBaseNode::FillAllCustomAttributeFromObject(UObject * Object) const
```

AST · строки 313–329

```
315 Объявляет — UClass* ObjectClass = Object->GetClass();
316 Перебор — for (const TPair<UClass*, TArray<UE::Interchange::FFillAttributeToAsset>>& ClassDelegatePair : FillCustomAttributeDelegates)
318   Если (ObjectClass->IsChildOf(ClassDelegatePair.Key))
320     Перебор — for (const UE::Interchange::FFillAttributeToAsset& Delegate : ClassDelegatePair.Value)
322       Если (Delegate.IsBound())
324         Вызывает Delegate.Execute(Object)
```

<a id="sym-1447048"></a>

## UInterchangeFactoryBaseNode::RestoreAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 331 · function

```
void UInterchangeFactoryBaseNode::RestoreAllCustomAttributeDelegates()
```

AST · строки 331–343

```
333 Объявляет — TArray<FString> AttributeKeys;
334 Вызывает AttributesAppliedThroughDelegates.GetItems(AttributeKeys)
335 Перебор — for (const FString& Key : AttributeKeys)
337   Вызывает AttributesAppliedThroughDelegatesKeySet.Add(Key)
341 Вызывает AttributesAppliedThroughDelegates.RemoveAllItems()
342 Вызывает OnRestoreAllCustomAttributeDelegates()
```

<a id="sym-1447049"></a>

## UInterchangeFactoryBaseNode::RemoveCustomAttributesForClass

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 345 · function

```
void UInterchangeFactoryBaseNode::RemoveCustomAttributesForClass(UClass * Class)
```

AST · строки 345–349

```
347 Вызывает ApplyCustomAttributeDelegates.Remove(Class)
348 Вызывает FillCustomAttributeDelegates.Remove(Class)
```

<a id="sym-1447050"></a>

## UInterchangeFactoryBaseNode::RemoveAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 351 · function

```
void UInterchangeFactoryBaseNode::RemoveAllCustomAttributeDelegates()
```

AST · строки 351–355

```
353 Вызывает ApplyCustomAttributeDelegates.Empty()
354 Вызывает FillCustomAttributeDelegates.Empty()
```

<a id="sym-1447051"></a>

## UInterchangeFactoryBaseNode::DuplicateWithObject

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 357 · function

```
UInterchangeFactoryBaseNode * UInterchangeFactoryBaseNode::DuplicateWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST · строки 357–366

```
359 Объявляет — UInterchangeFactoryBaseNode* CurrentNode = NewObject<UInterchangeFactoryBaseNode>(GetTransientPackage(), SourceNode->GetClass());
361 Вызывает CurrentNode->CopyWithObject(SourceNode, Object)
363 Вызывает CurrentNode->FillAllCustomAttributeFromObject(Object)
365 Возвращает CurrentNode
```

<a id="sym-1447052"></a>

## UInterchangeFactoryBaseNode::ShouldForceNodeReimport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 368 · function

```
bool UInterchangeFactoryBaseNode::ShouldForceNodeReimport() const
```

AST · строки 368–377

```
370 Если (!Attributes->ContainAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey()))
372   Возвращает false
374 Объявляет — bool bShouldForceNodeReimport = false;
375 Вызывает Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey()).Get(bShouldForceNodeReimport)
376 Возвращает bShouldForceNodeReimport
```

<a id="sym-1447053"></a>

## UInterchangeFactoryBaseNode::SetForceNodeReimport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 379 · function

```
bool UInterchangeFactoryBaseNode::SetForceNodeReimport()
```

AST · строки 379–388

```
381 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey(), true);
382 Если (IsAttributeStorageResultSuccess(Result))
384   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey());
385   Возвращает Handle.IsValid()
387 Возвращает false
```

<a id="sym-1447054"></a>

## UInterchangeFactoryBaseNode::UnsetForceNodeReimport

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 390 · function

```
bool UInterchangeFactoryBaseNode::UnsetForceNodeReimport()
```

AST · строки 390–403

```
392 Если (!Attributes->ContainAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey()))
394   Возвращает true
396 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->UnregisterAttribute(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey());
397 Если (IsAttributeStorageResultSuccess(Result))
399   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey());
400   Возвращает !Handle.IsValid()
402 Возвращает false
```

<a id="sym-1447055"></a>

## UInterchangeFactoryBaseNode::OnRestoreAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeFactoryBaseNode.cpp, строка 405 · function

```
void UInterchangeFactoryBaseNode::OnRestoreAllCustomAttributeDelegates()
```

AST · строки 405–408

```
406 Пустое тело функции.
```

<a id="sym-1447056"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 17 · function

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FString ApplicationVendorExtraInfoKey = "Application Vendor";
20 Возвращает ApplicationVendorExtraInfoKey
```

<a id="sym-1447057"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 23 · function

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FString ApplicationNameExtraInfoKey = "Application Name";
26 Возвращает ApplicationNameExtraInfoKey
```

<a id="sym-1447058"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 29 · function

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FString ApplicationVersionExtraInfoKey = "Application Version";
32 Возвращает ApplicationVersionExtraInfoKey
```

<a id="sym-1447059"></a>

## UE::Interchange::SourceNode::GetSourceNodeUniqueID

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 37 · function

```
FString UE::Interchange::SourceNode::GetSourceNodeUniqueID()
```

AST · строки 37–41

```
39 Объявляет — static FString StaticUid = "__SourceNode__";
40 Возвращает StaticUid
```

<a id="sym-1447060"></a>

## UE::Interchange::SourceNode::GetExtraInformationKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 43 · function

```
const FString & UE::Interchange::SourceNode::GetExtraInformationKey()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FString ExtraInformationKey("__ExtraInformation__Key");
46 Возвращает ExtraInformationKey
```

<a id="sym-1447061"></a>

## UInterchangeSourceNode::UInterchangeSourceNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 51 · function

```
UInterchangeSourceNode::UInterchangeSourceNode()
```

AST · строки 51–54

```
53 Вызывает ExtraInformation.Initialize(Attributes.ToSharedRef(), UE::Interchange::SourceNode::GetExtraInformationKey())
```

<a id="sym-1447062"></a>

## UInterchangeSourceNode::InitializeSourceNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 56 · function

```
void UInterchangeSourceNode::InitializeSourceNode(const FString & UniqueID,const FString & DisplayLabel,UInterchangeBaseNodeContainer * NodeContainer)
```

Передаёт управление NodeContainer->SetupNode с аргументами this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает NodeContainer->SetupNode(this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
```

<a id="sym-1447063"></a>

## UInterchangeSourceNode::GetTypeName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 61 · function

```
FString UInterchangeSourceNode::GetTypeName() const
```

AST · строки 61–65

```
63 Объявляет — const FString TypeName = "SourceNode";
64 Возвращает TypeName
```

<a id="sym-1447064"></a>

## UInterchangeSourceNode::FindOrCreateUniqueInstance

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 68 · function

```
UInterchangeSourceNode * UInterchangeSourceNode::FindOrCreateUniqueInstance(UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 68–79

```
70 Объявляет — const FString StaticUid = UE::Interchange::SourceNode::GetSourceNodeUniqueID();
71 Объявляет — UInterchangeSourceNode* SourceNode = Cast<UInterchangeSourceNode>(const_cast<UInterchangeBaseNode*>(NodeContainer->GetNode(StaticUid)));
72 Если (!SourceNode)
74   Записывает в SourceNode значение NewObject<UInterchangeSourceNode>(NodeContainer, NAME_None)
75   Вызывает NodeContainer->SetupNode(SourceNode, StaticUid, StaticUid, EInterchangeNodeContainerType::FactoryData)
78 Возвращает SourceNode
```

<a id="sym-1447065"></a>

## UInterchangeSourceNode::GetUniqueInstance

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 81 · function

```
const UInterchangeSourceNode * UInterchangeSourceNode::GetUniqueInstance(const UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 81–85

```
83 Объявляет — static FString StaticUid = UE::Interchange::SourceNode::GetSourceNodeUniqueID();
84 Возвращает Cast<const UInterchangeSourceNode>(NodeContainer->GetNode(StaticUid))
```

<a id="sym-1447066"></a>

## UInterchangeSourceNode::GetCustomSourceFrameRateNumerator

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 87 · function

```
bool UInterchangeSourceNode::GetCustomSourceFrameRateNumerator(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SourceFrameRateNumerator, int32. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceFrameRateNumerator, int32)
```

<a id="sym-1447067"></a>

## UInterchangeSourceNode::SetCustomSourceFrameRateNumerator

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 92 · function

```
bool UInterchangeSourceNode::SetCustomSourceFrameRateNumerator(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SourceFrameRateNumerator, int32. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceFrameRateNumerator, int32)
```

<a id="sym-1447068"></a>

## UInterchangeSourceNode::GetCustomSourceFrameRateDenominator

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 97 · function

```
bool UInterchangeSourceNode::GetCustomSourceFrameRateDenominator(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SourceFrameRateDenominator, int32. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceFrameRateDenominator, int32)
```

<a id="sym-1447069"></a>

## UInterchangeSourceNode::SetCustomSourceFrameRateDenominator

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 102 · function

```
bool UInterchangeSourceNode::SetCustomSourceFrameRateDenominator(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SourceFrameRateDenominator, int32. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceFrameRateDenominator, int32)
```

<a id="sym-1447070"></a>

## UInterchangeSourceNode::GetCustomSourceTimelineStart

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 107 · function

```
bool UInterchangeSourceNode::GetCustomSourceTimelineStart(double & AttributeValue) const
```

AST с фрагментами · строки 107–110

```
109 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceTimelineStart, double)
109 Операция — ;
```

<a id="sym-1447071"></a>

## UInterchangeSourceNode::SetCustomSourceTimelineStart

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 112 · function

```
bool UInterchangeSourceNode::SetCustomSourceTimelineStart(const double & AttributeValue)
```

AST с фрагментами · строки 112–115

```
114 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceTimelineStart, double)
114 Операция — ;
```

<a id="sym-1447072"></a>

## UInterchangeSourceNode::GetCustomSourceTimelineEnd

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 117 · function

```
bool UInterchangeSourceNode::GetCustomSourceTimelineEnd(double & AttributeValue) const
```

AST с фрагментами · строки 117–120

```
119 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceTimelineEnd, double)
119 Операция — ;
```

<a id="sym-1447073"></a>

## UInterchangeSourceNode::SetCustomSourceTimelineEnd

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 122 · function

```
bool UInterchangeSourceNode::SetCustomSourceTimelineEnd(const double & AttributeValue)
```

AST с фрагментами · строки 122–125

```
124 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceTimelineEnd, double)
124 Операция — ;
```

<a id="sym-1447074"></a>

## UInterchangeSourceNode::GetCustomAnimatedTimeStart

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 127 · function

```
bool UInterchangeSourceNode::GetCustomAnimatedTimeStart(double & AttributeValue) const
```

AST с фрагментами · строки 127–130

```
129 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimatedTimeStart, double)
129 Операция — ;
```

<a id="sym-1447075"></a>

## UInterchangeSourceNode::SetCustomAnimatedTimeStart

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 132 · function

```
bool UInterchangeSourceNode::SetCustomAnimatedTimeStart(const double & AttributeValue)
```

AST с фрагментами · строки 132–135

```
134 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimatedTimeStart, double)
134 Операция — ;
```

<a id="sym-1447076"></a>

## UInterchangeSourceNode::GetCustomAnimatedTimeEnd

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 137 · function

```
bool UInterchangeSourceNode::GetCustomAnimatedTimeEnd(double & AttributeValue) const
```

AST с фрагментами · строки 137–140

```
139 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimatedTimeEnd, double)
139 Операция — ;
```

<a id="sym-1447077"></a>

## UInterchangeSourceNode::SetCustomAnimatedTimeEnd

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 142 · function

```
bool UInterchangeSourceNode::SetCustomAnimatedTimeEnd(const double & AttributeValue)
```

AST с фрагментами · строки 142–145

```
144 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimatedTimeEnd, double)
144 Операция — ;
```

<a id="sym-1447078"></a>

## UInterchangeSourceNode::GetCustomImportUnusedMaterial

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 147 · function

```
bool UInterchangeSourceNode::GetCustomImportUnusedMaterial(bool & AttributeValue) const
```

AST с фрагментами · строки 147–150

```
149 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportUnusedMaterial, bool)
149 Операция — ;
```

<a id="sym-1447079"></a>

## UInterchangeSourceNode::SetCustomImportUnusedMaterial

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 152 · function

```
bool UInterchangeSourceNode::SetCustomImportUnusedMaterial(const bool & AttributeValue)
```

AST с фрагментами · строки 152–155

```
154 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportUnusedMaterial, bool)
154 Операция — ;
```

<a id="sym-1447080"></a>

## UInterchangeSourceNode::SetExtraInformation

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 157 · function

```
bool UInterchangeSourceNode::SetExtraInformation(const FString & Name,const FString & Value)
```

Возвращает результат ExtraInformation.SetKeyValue с аргументами Name, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает ExtraInformation.SetKeyValue(Name, Value)
```

<a id="sym-1447081"></a>

## UInterchangeSourceNode::RemoveExtraInformation

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 162 · function

```
bool UInterchangeSourceNode::RemoveExtraInformation(const FString & Name)
```

Возвращает результат ExtraInformation.RemoveKey с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает ExtraInformation.RemoveKey(Name)
```

<a id="sym-1447082"></a>

## UInterchangeSourceNode::GetExtraInformation

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 167 · function

```
void UInterchangeSourceNode::GetExtraInformation(TMap<FString,FString> & OutExtraInformation) const
```

AST · строки 167–170

```
169 Записывает в OutExtraInformation значение ExtraInformation.ToMap()
```

<a id="sym-1447083"></a>

## UInterchangeSourceNode::GetCustomAxisConversionInverseTransform

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 172 · function

```
bool UInterchangeSourceNode::GetCustomAxisConversionInverseTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AxisConversionInverseTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AxisConversionInverseTransform, FTransform)
```

<a id="sym-1447084"></a>

## UInterchangeSourceNode::SetCustomAxisConversionInverseTransform

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 176 · function

```
bool UInterchangeSourceNode::SetCustomAxisConversionInverseTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AxisConversionInverseTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AxisConversionInverseTransform, FTransform)
```

<a id="sym-1447085"></a>

## UInterchangeSourceNode::GetCustomSubPathPrefix

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 181 · function

```
bool UInterchangeSourceNode::GetCustomSubPathPrefix(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SubPathPrefix, FString. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SubPathPrefix, FString)
```

<a id="sym-1447086"></a>

## UInterchangeSourceNode::SetCustomSubPathPrefix

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 185 · function

```
bool UInterchangeSourceNode::SetCustomSubPathPrefix(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SubPathPrefix, FString. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SubPathPrefix, FString)
```

<a id="sym-1447087"></a>

## UInterchangeSourceNode::GetCustomUseAssetTypeSubPathSuffix

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 190 · function

```
bool UInterchangeSourceNode::GetCustomUseAssetTypeSubPathSuffix(bool & AttributeValue) const
```

AST с фрагментами · строки 190–193

```
192 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseAssetTypeSubPathSuffix, bool)
192 Операция — ;
```

<a id="sym-1447088"></a>

## UInterchangeSourceNode::SetCustomUseAssetTypeSubPathSuffix

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 194 · function

```
bool UInterchangeSourceNode::SetCustomUseAssetTypeSubPathSuffix(const bool & AttributeValue)
```

AST с фрагментами · строки 194–197

```
196 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UseAssetTypeSubPathSuffix, bool)
196 Операция — ;
```

<a id="sym-1447089"></a>

## UInterchangeSourceNode::GetCustomReimportStrategyFlags

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 199 · function

```
bool UInterchangeSourceNode::GetCustomReimportStrategyFlags(uint8 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ReimportStrategyFlags, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ReimportStrategyFlags, uint8)
```

<a id="sym-1447090"></a>

## UInterchangeSourceNode::SetCustomReimportStrategyFlags

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 204 · function

```
bool UInterchangeSourceNode::SetCustomReimportStrategyFlags(uint8 AttributeValue)
```

Текст тела в диапазоне Ctags · строки 204–207

```
206 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ReimportStrategyFlags, uint8)
```

<a id="sym-1447091"></a>

## UInterchangeSourceNode::GetCustomSkeletalMeshFrontAxis

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 209 · function

```
bool UInterchangeSourceNode::GetCustomSkeletalMeshFrontAxis(uint8 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SkeletalMeshFrontAxis, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletalMeshFrontAxis, uint8)
```

<a id="sym-1447092"></a>

## UInterchangeSourceNode::SetCustomSkeletalMeshFrontAxis

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 214 · function

```
bool UInterchangeSourceNode::SetCustomSkeletalMeshFrontAxis(uint8 AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SkeletalMeshFrontAxis, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletalMeshFrontAxis, uint8)
```

<a id="sym-1447093"></a>

## UInterchangeSourceNode::GetCustomNaniteTriangleThreshold

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 219 · function

```
bool UInterchangeSourceNode::GetCustomNaniteTriangleThreshold(int64 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NaniteTriangleThreshold, int64. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NaniteTriangleThreshold, int64)
```

<a id="sym-1447094"></a>

## UInterchangeSourceNode::SetCustomNaniteTriangleThreshold

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 224 · function

```
bool UInterchangeSourceNode::SetCustomNaniteTriangleThreshold(const int64 & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 224–227

```
226 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NaniteTriangleThreshold, int64)
```

<a id="sym-1447095"></a>

## UInterchangeSourceNode::GetCustomAllowSceneRootAsJoint

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 229 · function

```
bool UInterchangeSourceNode::GetCustomAllowSceneRootAsJoint(bool & AttributeValue) const
```

AST с фрагментами · строки 229–232

```
231 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AllowSceneRootAsJoint, bool)
231 Операция — ;
```

<a id="sym-1447096"></a>

## UInterchangeSourceNode::SetCustomAllowSceneRootAsJoint

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 234 · function

```
bool UInterchangeSourceNode::SetCustomAllowSceneRootAsJoint(const bool & AttributeValue)
```

AST с фрагментами · строки 234–237

```
236 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AllowSceneRootAsJoint, bool)
```

<a id="sym-1447097"></a>

## UInterchangeSourceNode::GetCustomAlignSkeletalMeshInScene

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 239 · function

```
bool UInterchangeSourceNode::GetCustomAlignSkeletalMeshInScene(bool & AttributeValue) const
```

AST с фрагментами · строки 239–242

```
241 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AlignSkeletalMeshInScene, bool)
241 Операция — ;
```

<a id="sym-1447098"></a>

## UInterchangeSourceNode::SetCustomAlignSkeletalMeshInScene

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeSourceNode.cpp, строка 244 · function

```
bool UInterchangeSourceNode::SetCustomAlignSkeletalMeshInScene(const bool & AttributeValue)
```

AST с фрагментами · строки 244–247

```
246 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AlignSkeletalMeshInScene, bool)
```

<a id="sym-1447099"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Boolean

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 16 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Boolean(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const bool & Value,const FString & PayloadKey,bool RequiresDelegate)
```

AST · строки 16–24

```
18 Объявляет — TOptional<FString> OptionalPayload;
19 Если (!PayloadKey.IsEmpty())
21   Записывает в OptionalPayload значение PayloadKey
23 Возвращает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, Value, OptionalPayload, RequiresDelegate)
```

<a id="sym-1447100"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Float

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 26 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Float(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const float & Value,const FString & PayloadKey,bool RequiresDelegate)
```

AST · строки 26–34

```
28 Объявляет — TOptional<FString> OptionalPayload;
29 Если (!PayloadKey.IsEmpty())
31   Записывает в OptionalPayload значение PayloadKey
33 Возвращает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, Value, OptionalPayload, RequiresDelegate)
```

<a id="sym-1447101"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Double

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 36 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Double(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const double & Value,const FString & PayloadKey,bool RequiresDelegate)
```

AST · строки 36–44

```
38 Объявляет — TOptional<FString> OptionalPayload;
39 Если (!PayloadKey.IsEmpty())
41   Записывает в OptionalPayload значение PayloadKey
43 Возвращает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, Value, OptionalPayload, RequiresDelegate)
```

<a id="sym-1447102"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Int32

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 46 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Int32(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const int32 & Value,const FString & PayloadKey,bool RequiresDelegate)
```

AST · строки 46–54

```
48 Объявляет — TOptional<FString> OptionalPayload;
49 Если (!PayloadKey.IsEmpty())
51   Записывает в OptionalPayload значение PayloadKey
53 Возвращает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, Value, OptionalPayload, RequiresDelegate)
```

<a id="sym-1447103"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 56 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const FString & Value,const FString & PayloadKey,bool RequiresDelegate)
```

AST · строки 56–64

```
58 Объявляет — TOptional<FString> OptionalPayload;
59 Если (!PayloadKey.IsEmpty())
61   Записывает в OptionalPayload значение PayloadKey
63 Возвращает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, Value, OptionalPayload, RequiresDelegate)
```

<a id="sym-1447104"></a>

## UInterchangeUserDefinedAttributesAPI::RemoveUserDefinedAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 66 · function

```
bool UInterchangeUserDefinedAttributesAPI::RemoveUserDefinedAttribute(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName)
```

AST · строки 66–90

```
68 Объявляет — bool RequiresDelegates;
69 Объявляет — const bool bGeneratePayloadKey = false;
70 Если (HasAttribute(InterchangeNode, UserDefinedAttributeName, bGeneratePayloadKey, RequiresDelegates))
72   Объявляет — UE::Interchange::FAttributeKey UserDefinedValueKey = MakeUserDefinedPropertyValueKey(UserDefinedAttributeName, RequiresDelegates);
73   Если (!InterchangeNode->RemoveAttribute(UserDefinedValueKey.Key))
75     Возвращает false
78   Объявляет — UE::Interchange::FAttributeKey UserDefinedPayloadKey = MakeUserDefinedPropertyPayloadKey(UserDefinedAttributeName, RequiresDelegates);
79   Если (InterchangeNode->HasAttribute(UserDefinedPayloadKey))
81     Если (!InterchangeNode->RemoveAttribute(UserDefinedPayloadKey.Key))
83       Возвращает false
89 Возвращает true
```

<a id="sym-1447105"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Boolean

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 92 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Boolean(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,bool & OutValue,FString & OutPayloadKey)
```

AST · строки 92–101

```
94 Объявляет — TOptional<FString> OptionalPayload;
95 Объявляет — bool bResult = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, OutValue, OptionalPayload);
96 Если (OptionalPayload.IsSet())
98   Записывает в OutPayloadKey значение OptionalPayload.GetValue()
100 Возвращает bResult
```

<a id="sym-1447106"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Float

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 103 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Float(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,float & OutValue,FString & OutPayloadKey)
```

AST · строки 103–112

```
105 Объявляет — TOptional<FString> OptionalPayload;
106 Объявляет — bool bResult = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, OutValue, OptionalPayload);
107 Если (OptionalPayload.IsSet())
109   Записывает в OutPayloadKey значение OptionalPayload.GetValue()
111 Возвращает bResult
```

<a id="sym-1447107"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Double

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 114 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Double(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,double & OutValue,FString & OutPayloadKey)
```

AST · строки 114–123

```
116 Объявляет — TOptional<FString> OptionalPayload;
117 Объявляет — bool bResult = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, OutValue, OptionalPayload);
118 Если (OptionalPayload.IsSet())
120   Записывает в OutPayloadKey значение OptionalPayload.GetValue()
122 Возвращает bResult
```

<a id="sym-1447108"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Int32

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 125 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Int32(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,int32 & OutValue,FString & OutPayloadKey)
```

AST · строки 125–134

```
127 Объявляет — TOptional<FString> OptionalPayload;
128 Объявляет — bool bResult = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, OutValue, OptionalPayload);
129 Если (OptionalPayload.IsSet())
131   Записывает в OutPayloadKey значение OptionalPayload.GetValue()
133 Возвращает bResult
```

<a id="sym-1447109"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_FString

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 136 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_FString(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,FString & OutValue,FString & OutPayloadKey)
```

AST · строки 136–145

```
138 Объявляет — TOptional<FString> OptionalPayload;
139 Объявляет — bool bResult = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(InterchangeNode, UserDefinedAttributeName, OutValue, OptionalPayload);
140 Если (OptionalPayload.IsSet())
142   Записывает в OutPayloadKey значение OptionalPayload.GetValue()
144 Возвращает bResult
```

<a id="sym-1447110"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 147 · function

```
TArray<FInterchangeUserDefinedAttributeInfo> UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(const UInterchangeBaseNode * InterchangeNode)
```

AST · строки 147–190

```
149 Вызывает check(InterchangeNode)
150 Объявляет — TArray<UE::Interchange::FAttributeKey> AttributeKeys;
151 Вызывает InterchangeNode->GetAttributeKeys(AttributeKeys)
152 Объявляет — TArray<FInterchangeUserDefinedAttributeInfo> UserDefinedAttributeInfos;
153 Объявляет — int32 RightChopIndex = UserDefinedAttributeBaseKey.Len();
154 Объявляет — int32 LeftChopIndex = UserDefinedAttributeValuePostKey.Len();
155 Объявляет — int32 AddDelegateRightChopIndex = UserDefinedAttributeDelegateKey.Len();
157 Перебор — for (const UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
159   Если (AttributeKey.Key.StartsWith(UserDefinedAttributeBaseKey) && AttributeKey.Key.EndsWith(UserDefinedAttributeValuePostKey))
161     Объявляет — bool RequiresDelegate = false;
163     Объявляет — FStringView UserDefinedAttributeName = FStringView(AttributeKey.Key);
164     Вызывает UserDefinedAttributeName.RemovePrefix(RightChopIndex)
165     Вызывает UserDefinedAttributeName.RemoveSuffix(LeftChopIndex)
167     Если (UserDefinedAttributeName.StartsWith(UserDefinedAttributeDelegateKey))
169       Вызывает UserDefinedAttributeName.RemovePrefix(AddDelegateRightChopIndex)
170       Записывает в RequiresDelegate значение true
173     Объявляет — FInterchangeUserDefinedAttributeInfo& UserDefinedAttributeInfo = UserDefinedAttributeInfos.AddDefaulted_GetRef();
174     Записывает в UserDefinedAttributeInfo.Type значение InterchangeNode->GetAttributeType(AttributeKey)
175     Записывает в UserDefinedAttributeInfo.Name значение UserDefinedAttributeName
176     Записывает в UserDefinedAttributeInfo.RequiresDelegate значение RequiresDelegate
179     Объявляет — const UE::Interchange::FAttributeKey UserDefinedPayloadKey = MakeUserDefinedPropertyPayloadKey(UserDefinedAttributeName, RequiresDelegate);
180     Если (InterchangeNode->HasAttribute(UserDefinedPayloadKey))
182       Объявляет — FString PayloadKey;
183       Вызывает InterchangeNode->GetStringAttribute(UserDefinedPayloadKey.Key, PayloadKey)
184       Записывает в UserDefinedAttributeInfo.PayloadKey значение PayloadKey
189 Возвращает UserDefinedAttributeInfos
```

<a id="sym-1447111"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 192 · function

```
void UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(const UInterchangeBaseNode * InterchangeNode,TArray<FInterchangeUserDefinedAttributeInfo> & UserDefinedAttributeInfos)
```

AST · строки 192–196

```
194 Вызывает check(InterchangeNode)
195 Записывает в UserDefinedAttributeInfos значение GetUserDefinedAttributeInfos(InterchangeNode)
```

<a id="sym-1447112"></a>

## UInterchangeUserDefinedAttributesAPI::DuplicateAllUserDefinedAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 198 · function

```
void UInterchangeUserDefinedAttributesAPI::DuplicateAllUserDefinedAttribute(const UInterchangeBaseNode * InterchangeSourceNode,UInterchangeBaseNode * InterchangeDestinationNode,bool bAddSourceNodeName)
```

AST · строки 198–578

```
200 Вызывает check(InterchangeSourceNode)
201 Вызывает check(InterchangeDestinationNode)
202 Объявляет — TArray<UE::Interchange::FAttributeKey> AttributeKeys;
203 Вызывает InterchangeSourceNode->GetAttributeKeys(AttributeKeys)
204 Объявляет — int32 RightChopIndex = UserDefinedAttributeBaseKey.Len();
205 Объявляет — int32 LeftChopIndex = UserDefinedAttributeValuePostKey.Len();
206 Объявляет — int32 AddDelegateRightChopIndex = UserDefinedAttributeDelegateKey.Len();
208 Перебор — for (UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
210   Объявляет — const FString AttributeKeyString = AttributeKey.ToString();
211   Если (AttributeKeyString.StartsWith(UserDefinedAttributeBaseKey) && AttributeKeyString.EndsWith(UserDefinedAttributeValuePostKey))
213     Объявляет — bool RequiresDelegate = false;
214     Объявляет — FString UserDefinedAttributeName = AttributeKeyString.RightChop(RightChopIndex).LeftChop(LeftChopIndex);
215     Если (UserDefinedAttributeName.StartsWith(UserDefinedAttributeDelegateKey))
217       Записывает в UserDefinedAttributeName значение UserDefinedAttributeName.RightChop(AddDelegateRightChopIndex)
218       Записывает в RequiresDelegate значение true
221     Объявляет — UE::Interchange::EAttributeTypes Type = InterchangeSourceNode->GetAttributeType(AttributeKey);
222     Объявляет — FString DuplicateName = UserDefinedAttributeName;
223     Если (bAddSourceNodeName)
225       Записывает в DuplicateName значение InterchangeSourceNode->GetDisplayLabel() + TEXT(".") + UserDefinedAttributeName
229     Объявляет — const UE::Interchange::FAttributeKey UserDefinedPayloadKey = MakeUserDefinedPropertyPayloadKey(UserDefinedAttributeName, RequiresDelegate);
230     Объявляет — TOptional<FString> PayloadKey;
231     Если (InterchangeSourceNode->HasAttribute(UserDefinedPayloadKey))
233       Объявляет — FString PayloadKeyValue;
234       Вызывает InterchangeSourceNode->GetStringAttribute(UserDefinedPayloadKey.Key, PayloadKeyValue)
235       Записывает в PayloadKey значение PayloadKeyValue
237     Выбор ветви — switch (Type)
239       Ветка UE::Interchange::EAttributeTypes::Bool
240         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<bool>(AttributeKey.Key), PayloadKey, RequiresDelegate)
241         Выходит из ближайшего цикла или switch — break;
242       Ветка UE::Interchange::EAttributeTypes::Color
243         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FColor>(AttributeKey.Key), PayloadKey, RequiresDelegate)
244         Выходит из ближайшего цикла или switch — break;
245       Ветка UE::Interchange::EAttributeTypes::DateTime
246         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FDateTime>(AttributeKey.Key), PayloadKey, RequiresDelegate)
247         Выходит из ближайшего цикла или switch — break;
248       Ветка UE::Interchange::EAttributeTypes::Double
249         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<double>(AttributeKey.Key), PayloadKey, RequiresDelegate)
250         Выходит из ближайшего цикла или switch — break;
251       Ветка UE::Interchange::EAttributeTypes::Enum
252         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<uint8>(AttributeKey.Key), PayloadKey, RequiresDelegate)
253         Выходит из ближайшего цикла или switch — break;
254       Ветка UE::Interchange::EAttributeTypes::Float
255         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<float>(AttributeKey.Key), PayloadKey, RequiresDelegate)
256         Выходит из ближайшего цикла или switch — break;
257       Ветка UE::Interchange::EAttributeTypes::Guid
258         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FGuid>(AttributeKey.Key), PayloadKey, RequiresDelegate)
259         Выходит из ближайшего цикла или switch — break;
260       Ветка UE::Interchange::EAttributeTypes::Int8
261         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<int8>(AttributeKey.Key), PayloadKey, RequiresDelegate)
262         Выходит из ближайшего цикла или switch — break;
263       Ветка UE::Interchange::EAttributeTypes::Int16
264         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<int16>(AttributeKey.Key), PayloadKey, RequiresDelegate)
265         Выходит из ближайшего цикла или switch — break;
266       Ветка UE::Interchange::EAttributeTypes::Int32
267         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<int32>(AttributeKey.Key), PayloadKey, RequiresDelegate)
268         Выходит из ближайшего цикла или switch — break;
269       Ветка UE::Interchange::EAttributeTypes::Int64
270         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<int64>(AttributeKey.Key), PayloadKey, RequiresDelegate)
271         Выходит из ближайшего цикла или switch — break;
272       Ветка UE::Interchange::EAttributeTypes::IntRect
273         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FIntRect>(AttributeKey.Key), PayloadKey, RequiresDelegate)
274         Выходит из ближайшего цикла или switch — break;
275       Ветка UE::Interchange::EAttributeTypes::LinearColor
276         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FLinearColor>(AttributeKey.Key), PayloadKey, RequiresDelegate)
277         Выходит из ближайшего цикла или switch — break;
278       Ветка UE::Interchange::EAttributeTypes::Name
279         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FName>(AttributeKey.Key), PayloadKey, RequiresDelegate)
280         Выходит из ближайшего цикла или switch — break;
281       Ветка UE::Interchange::EAttributeTypes::RandomStream
282         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FRandomStream>(AttributeKey.Key), PayloadKey, RequiresDelegate)
283         Выходит из ближайшего цикла или switch — break;
284       Ветка UE::Interchange::EAttributeTypes::String
285         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FString>(AttributeKey.Key), PayloadKey, RequiresDelegate)
286         Выходит из ближайшего цикла или switch — break;
287       Ветка UE::Interchange::EAttributeTypes::Timespan
288         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FTimespan>(AttributeKey.Key), PayloadKey, RequiresDelegate)
289         Выходит из ближайшего цикла или switch — break;
290       Ветка UE::Interchange::EAttributeTypes::TwoVectors
291         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FTwoVectors>(AttributeKey.Key), PayloadKey, RequiresDelegate)
292         Выходит из ближайшего цикла или switch — break;
293       Ветка UE::Interchange::EAttributeTypes::UInt8
294         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<uint8>(AttributeKey.Key), PayloadKey, RequiresDelegate)
295         Выходит из ближайшего цикла или switch — break;
296       Ветка UE::Interchange::EAttributeTypes::UInt16
297         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<uint16>(AttributeKey.Key), PayloadKey, RequiresDelegate)
298         Выходит из ближайшего цикла или switch — break;
299       Ветка UE::Interchange::EAttributeTypes::UInt32
300         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<uint32>(AttributeKey.Key), PayloadKey, RequiresDelegate)
301         Выходит из ближайшего цикла или switch — break;
302       Ветка UE::Interchange::EAttributeTypes::UInt64
303         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<uint64>(AttributeKey.Key), PayloadKey, RequiresDelegate)
304         Выходит из ближайшего цикла или switch — break;
305       Ветка UE::Interchange::EAttributeTypes::Vector2d
306         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector2d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
307         Выходит из ближайшего цикла или switch — break;
308       Ветка UE::Interchange::EAttributeTypes::IntPoint
309         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FIntPoint>(AttributeKey.Key), PayloadKey, RequiresDelegate)
310         Выходит из ближайшего цикла или switch — break;
311       Ветка UE::Interchange::EAttributeTypes::IntVector
312         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FIntVector>(AttributeKey.Key), PayloadKey, RequiresDelegate)
313         Выходит из ближайшего цикла или switch — break;
314       Ветка UE::Interchange::EAttributeTypes::Vector2DHalf
315         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector2DHalf>(AttributeKey.Key), PayloadKey, RequiresDelegate)
316         Выходит из ближайшего цикла или switch — break;
317       Ветка UE::Interchange::EAttributeTypes::Float16
318         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FFloat16>(AttributeKey.Key), PayloadKey, RequiresDelegate)
319         Выходит из ближайшего цикла или switch — break;
320       Ветка UE::Interchange::EAttributeTypes::OrientedBox
321         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FOrientedBox>(AttributeKey.Key), PayloadKey, RequiresDelegate)
322         Выходит из ближайшего цикла или switch — break;
323       Ветка UE::Interchange::EAttributeTypes::FrameNumber
324         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FFrameNumber>(AttributeKey.Key), PayloadKey, RequiresDelegate)
325         Выходит из ближайшего цикла или switch — break;
326       Ветка UE::Interchange::EAttributeTypes::FrameRate
327         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FFrameRate>(AttributeKey.Key), PayloadKey, RequiresDelegate)
328         Выходит из ближайшего цикла или switch — break;
329       Ветка UE::Interchange::EAttributeTypes::FrameTime
330         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FFrameTime>(AttributeKey.Key), PayloadKey, RequiresDelegate)
331         Выходит из ближайшего цикла или switch — break;
332       Ветка UE::Interchange::EAttributeTypes::SoftObjectPath
333         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FSoftObjectPath>(AttributeKey.Key), PayloadKey, RequiresDelegate)
334         Выходит из ближайшего цикла или switch — break;
335       Ветка UE::Interchange::EAttributeTypes::Matrix44f
336         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FMatrix44f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
337         Выходит из ближайшего цикла или switch — break;
338       Ветка UE::Interchange::EAttributeTypes::Matrix44d
339         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FMatrix44d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
340         Выходит из ближайшего цикла или switch — break;
341       Ветка UE::Interchange::EAttributeTypes::Plane4f
342         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FPlane4f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
343         Выходит из ближайшего цикла или switch — break;
344       Ветка UE::Interchange::EAttributeTypes::Plane4d
345         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FPlane4d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
346         Выходит из ближайшего цикла или switch — break;
347       Ветка UE::Interchange::EAttributeTypes::Quat4f
348         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FQuat4f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
349         Выходит из ближайшего цикла или switch — break;
350       Ветка UE::Interchange::EAttributeTypes::Quat4d
351         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FQuat4d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
352         Выходит из ближайшего цикла или switch — break;
353       Ветка UE::Interchange::EAttributeTypes::Rotator3f
354         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FRotator3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
355         Выходит из ближайшего цикла или switch — break;
356       Ветка UE::Interchange::EAttributeTypes::Rotator3d
357         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FRotator3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
358         Выходит из ближайшего цикла или switch — break;
359       Ветка UE::Interchange::EAttributeTypes::Transform3f
360         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FTransform3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
361         Выходит из ближайшего цикла или switch — break;
362       Ветка UE::Interchange::EAttributeTypes::Transform3d
363         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FTransform3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
364         Выходит из ближайшего цикла или switch — break;
365       Ветка UE::Interchange::EAttributeTypes::Vector3f
366         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
367         Выходит из ближайшего цикла или switch — break;
368       Ветка UE::Interchange::EAttributeTypes::Vector3d
369         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
370         Выходит из ближайшего цикла или switch — break;
371       Ветка UE::Interchange::EAttributeTypes::Vector2f
372         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector2f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
373         Выходит из ближайшего цикла или switch — break;
374       Ветка UE::Interchange::EAttributeTypes::Vector4f
375         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector4f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
376         Выходит из ближайшего цикла или switch — break;
377       Ветка UE::Interchange::EAttributeTypes::Vector4d
378         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FVector4d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
379         Выходит из ближайшего цикла или switch — break;
380       Ветка UE::Interchange::EAttributeTypes::Box2f
381         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBox2f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
382         Выходит из ближайшего цикла или switch — break;
383       Ветка UE::Interchange::EAttributeTypes::Box2D
384         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBox2D>(AttributeKey.Key), PayloadKey, RequiresDelegate)
385         Выходит из ближайшего цикла или switch — break;
386       Ветка UE::Interchange::EAttributeTypes::Box3f
387         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBox3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
388         Выходит из ближайшего цикла или switch — break;
389       Ветка UE::Interchange::EAttributeTypes::Box3d
390         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBox3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
391         Выходит из ближайшего цикла или switch — break;
392       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3f
393         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBoxSphereBounds3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
394         Выходит из ближайшего цикла или switch — break;
395       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3d
396         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FBoxSphereBounds3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
397         Выходит из ближайшего цикла или switch — break;
398       Ветка UE::Interchange::EAttributeTypes::Sphere3f
399         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FSphere3f>(AttributeKey.Key), PayloadKey, RequiresDelegate)
400         Выходит из ближайшего цикла или switch — break;
401       Ветка UE::Interchange::EAttributeTypes::Sphere3d
402         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<FSphere3d>(AttributeKey.Key), PayloadKey, RequiresDelegate)
403         Выходит из ближайшего цикла или switch — break;
404       Ветка UE::Interchange::EAttributeTypes::BoolArray
405         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<bool>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
406         Выходит из ближайшего цикла или switch — break;
407       Ветка UE::Interchange::EAttributeTypes::ColorArray
408         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FColor>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
409         Выходит из ближайшего цикла или switch — break;
410       Ветка UE::Interchange::EAttributeTypes::DateTimeArray
411         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FDateTime>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
412         Выходит из ближайшего цикла или switch — break;
413       Ветка UE::Interchange::EAttributeTypes::DoubleArray
414         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<double>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
415         Выходит из ближайшего цикла или switch — break;
416       Ветка UE::Interchange::EAttributeTypes::EnumArray
417         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint8>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
418         Выходит из ближайшего цикла или switch — break;
419       Ветка UE::Interchange::EAttributeTypes::FloatArray
420         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<float>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
421         Выходит из ближайшего цикла или switch — break;
422       Ветка UE::Interchange::EAttributeTypes::GuidArray
423         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FGuid>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
424         Выходит из ближайшего цикла или switch — break;
425       Ветка UE::Interchange::EAttributeTypes::Int8Array
426         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint8>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
427         Выходит из ближайшего цикла или switch — break;
428       Ветка UE::Interchange::EAttributeTypes::Int16Array
429         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<int16>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
430         Выходит из ближайшего цикла или switch — break;
431       Ветка UE::Interchange::EAttributeTypes::Int32Array
432         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<int32>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
433         Выходит из ближайшего цикла или switch — break;
434       Ветка UE::Interchange::EAttributeTypes::Int64Array
435         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<int64>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
436         Выходит из ближайшего цикла или switch — break;
437       Ветка UE::Interchange::EAttributeTypes::IntRectArray
438         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FIntRect>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
439         Выходит из ближайшего цикла или switch — break;
440       Ветка UE::Interchange::EAttributeTypes::LinearColorArray
441         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FLinearColor>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
442         Выходит из ближайшего цикла или switch — break;
443       Ветка UE::Interchange::EAttributeTypes::NameArray
444         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FName>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
445         Выходит из ближайшего цикла или switch — break;
446       Ветка UE::Interchange::EAttributeTypes::RandomStreamArray
447         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FRandomStream>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
448         Выходит из ближайшего цикла или switch — break;
449       Ветка UE::Interchange::EAttributeTypes::StringArray
450         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FString>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
451         Выходит из ближайшего цикла или switch — break;
452       Ветка UE::Interchange::EAttributeTypes::TimespanArray
453         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FTimespan>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
454         Выходит из ближайшего цикла или switch — break;
455       Ветка UE::Interchange::EAttributeTypes::TwoVectorsArray
456         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FTwoVectors>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
457         Выходит из ближайшего цикла или switch — break;
458       Ветка UE::Interchange::EAttributeTypes::ByteArray
459         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint8>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
460         Выходит из ближайшего цикла или switch — break;
461       Ветка UE::Interchange::EAttributeTypes::ByteArray64
462         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray64<uint8>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
463         Выходит из ближайшего цикла или switch — break;
464       Ветка UE::Interchange::EAttributeTypes::UInt16Array
465         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint16>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
466         Выходит из ближайшего цикла или switch — break;
467       Ветка UE::Interchange::EAttributeTypes::UInt32Array
468         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint32>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
469         Выходит из ближайшего цикла или switch — break;
470       Ветка UE::Interchange::EAttributeTypes::UInt64Array
471         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<uint64>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
472         Выходит из ближайшего цикла или switch — break;
473       Ветка UE::Interchange::EAttributeTypes::Vector2dArray
474         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector2d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
475         Выходит из ближайшего цикла или switch — break;
476       Ветка UE::Interchange::EAttributeTypes::IntPointArray
477         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FIntPoint>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
478         Выходит из ближайшего цикла или switch — break;
479       Ветка UE::Interchange::EAttributeTypes::IntVectorArray
480         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FIntVector>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
481         Выходит из ближайшего цикла или switch — break;
482       Ветка UE::Interchange::EAttributeTypes::Vector2DHalfArray
483         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector2DHalf>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
484         Выходит из ближайшего цикла или switch — break;
485       Ветка UE::Interchange::EAttributeTypes::Float16Array
486         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FFloat16>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
487         Выходит из ближайшего цикла или switch — break;
488       Ветка UE::Interchange::EAttributeTypes::OrientedBoxArray
489         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FOrientedBox>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
490         Выходит из ближайшего цикла или switch — break;
491       Ветка UE::Interchange::EAttributeTypes::FrameNumberArray
492         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FFrameNumber>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
493         Выходит из ближайшего цикла или switch — break;
494       Ветка UE::Interchange::EAttributeTypes::FrameRateArray
495         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FFrameRate>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
496         Выходит из ближайшего цикла или switch — break;
497       Ветка UE::Interchange::EAttributeTypes::FrameTimeArray
498         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FFrameTime>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
499         Выходит из ближайшего цикла или switch — break;
500       Ветка UE::Interchange::EAttributeTypes::SoftObjectPathArray
501         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FSoftObjectPath>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
502         Выходит из ближайшего цикла или switch — break;
503       Ветка UE::Interchange::EAttributeTypes::Matrix44fArray
504         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FMatrix44f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
505         Выходит из ближайшего цикла или switch — break;
506       Ветка UE::Interchange::EAttributeTypes::Matrix44dArray
507         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FMatrix44d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
508         Выходит из ближайшего цикла или switch — break;
509       Ветка UE::Interchange::EAttributeTypes::Plane4fArray
510         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FPlane4f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
511         Выходит из ближайшего цикла или switch — break;
512       Ветка UE::Interchange::EAttributeTypes::Plane4dArray
513         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FPlane4d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
514         Выходит из ближайшего цикла или switch — break;
515       Ветка UE::Interchange::EAttributeTypes::Quat4fArray
516         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FQuat4f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
517         Выходит из ближайшего цикла или switch — break;
518       Ветка UE::Interchange::EAttributeTypes::Quat4dArray
519         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FQuat4d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
520         Выходит из ближайшего цикла или switch — break;
521       Ветка UE::Interchange::EAttributeTypes::Rotator3fArray
522         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FRotator3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
523         Выходит из ближайшего цикла или switch — break;
524       Ветка UE::Interchange::EAttributeTypes::Rotator3dArray
525         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FRotator3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
526         Выходит из ближайшего цикла или switch — break;
527       Ветка UE::Interchange::EAttributeTypes::Transform3fArray
528         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FTransform3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
529         Выходит из ближайшего цикла или switch — break;
530       Ветка UE::Interchange::EAttributeTypes::Transform3dArray
531         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FTransform3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
532         Выходит из ближайшего цикла или switch — break;
533       Ветка UE::Interchange::EAttributeTypes::Vector3fArray
534         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
535         Выходит из ближайшего цикла или switch — break;
536       Ветка UE::Interchange::EAttributeTypes::Vector3dArray
537         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
538         Выходит из ближайшего цикла или switch — break;
539       Ветка UE::Interchange::EAttributeTypes::Vector2fArray
540         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector2f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
541         Выходит из ближайшего цикла или switch — break;
542       Ветка UE::Interchange::EAttributeTypes::Vector4fArray
543         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector4f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
544         Выходит из ближайшего цикла или switch — break;
545       Ветка UE::Interchange::EAttributeTypes::Vector4dArray
546         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FVector4d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
547         Выходит из ближайшего цикла или switch — break;
548       Ветка UE::Interchange::EAttributeTypes::Box2fArray
549         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBox2f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
550         Выходит из ближайшего цикла или switch — break;
551       Ветка UE::Interchange::EAttributeTypes::Box2DArray
552         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBox2D>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
553         Выходит из ближайшего цикла или switch — break;
554       Ветка UE::Interchange::EAttributeTypes::Box3fArray
555         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBox3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
556         Выходит из ближайшего цикла или switch — break;
557       Ветка UE::Interchange::EAttributeTypes::Box3dArray
558         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBox3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
559         Выходит из ближайшего цикла или switch — break;
560       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3fArray
561         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBoxSphereBounds3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
562         Выходит из ближайшего цикла или switch — break;
563       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3dArray
564         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FBoxSphereBounds3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
565         Выходит из ближайшего цикла или switch — break;
566       Ветка UE::Interchange::EAttributeTypes::Sphere3fArray
567         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FSphere3f>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
568         Выходит из ближайшего цикла или switch — break;
569       Ветка UE::Interchange::EAttributeTypes::Sphere3dArray
570         Вызывает CreateUserDefinedAttribute(InterchangeDestinationNode, DuplicateName, InterchangeSourceNode->GetAttributeChecked<TArray<FSphere3d>>(AttributeKey.Key), PayloadKey, RequiresDelegate)
571         Выходит из ближайшего цикла или switch — break;
572       Ветка default
573         Вызывает ensureMsgf(false, TEXT("Unsupported EAttributeTypes value!"))
574         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1447113"></a>

## UInterchangeUserDefinedAttributesAPI::AddApplyAndFillDelegatesToFactory

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 580 · function

```
void UInterchangeUserDefinedAttributesAPI::AddApplyAndFillDelegatesToFactory(UInterchangeFactoryBaseNode * InterchangeFactoryNode,UClass * ParentClass)
```

AST · строки 580–945

```
582 Объявляет — TArray<UE::Interchange::FAttributeKey> AttributeKeys;
583 Вызывает InterchangeFactoryNode->GetAttributeKeys(AttributeKeys)
584 Объявляет — int32 RightChopIndex = UserDefinedAttributeBaseKey.Len();
585 Объявляет — int32 LeftChopIndex = UserDefinedAttributeValuePostKey.Len();
586 Объявляет — int32 AddDelegateRightChopIndex = UserDefinedAttributeDelegateKey.Len();
588 Перебор — for (UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
590   Объявляет — const FString AttributeKeyString = AttributeKey.ToString();
591   Если (AttributeKeyString.StartsWith(UserDefinedAttributeBaseKey) && AttributeKeyString.EndsWith(UserDefinedAttributeValuePostKey))
593     Объявляет — bool RequiresDelegate = false;
594     Объявляет — FString UserDefinedAttributeName = AttributeKeyString.RightChop(RightChopIndex).LeftChop(LeftChopIndex);
595     Если (!UserDefinedAttributeName.StartsWith(UserDefinedAttributeDelegateKey))
597       Переходит к следующей итерации — continue;
600     Записывает в UserDefinedAttributeName значение UserDefinedAttributeName.RightChop(AddDelegateRightChopIndex)
601     Записывает в RequiresDelegate значение true
603     Объявляет — UE::Interchange::EAttributeTypes Type = InterchangeFactoryNode->GetAttributeType(AttributeKey);
604     Выбор ветви — switch (Type)
606       Ветка UE::Interchange::EAttributeTypes::Bool
607         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<bool>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
608         Выходит из ближайшего цикла или switch — break;
609       Ветка UE::Interchange::EAttributeTypes::Color
610         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FColor>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
611         Выходит из ближайшего цикла или switch — break;
612       Ветка UE::Interchange::EAttributeTypes::DateTime
613         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FDateTime>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
614         Выходит из ближайшего цикла или switch — break;
615       Ветка UE::Interchange::EAttributeTypes::Double
616         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<double>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
617         Выходит из ближайшего цикла или switch — break;
618       Ветка UE::Interchange::EAttributeTypes::Enum
619         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<bool>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
620         Выходит из ближайшего цикла или switch — break;
621       Ветка UE::Interchange::EAttributeTypes::Float
622         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<float>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
623         Выходит из ближайшего цикла или switch — break;
624       Ветка UE::Interchange::EAttributeTypes::Guid
625         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FGuid>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
626         Выходит из ближайшего цикла или switch — break;
627       Ветка UE::Interchange::EAttributeTypes::Int8
628         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<int8>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
629         Выходит из ближайшего цикла или switch — break;
630       Ветка UE::Interchange::EAttributeTypes::Int16
631         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<int16>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
632         Выходит из ближайшего цикла или switch — break;
633       Ветка UE::Interchange::EAttributeTypes::Int32
634         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<int32>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
635         Выходит из ближайшего цикла или switch — break;
636       Ветка UE::Interchange::EAttributeTypes::Int64
637         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<int64>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
638         Выходит из ближайшего цикла или switch — break;
639       Ветка UE::Interchange::EAttributeTypes::IntRect
640         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FIntRect>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
641         Выходит из ближайшего цикла или switch — break;
642       Ветка UE::Interchange::EAttributeTypes::LinearColor
643         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FLinearColor>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
644         Выходит из ближайшего цикла или switch — break;
645       Ветка UE::Interchange::EAttributeTypes::Name
646         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FName>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
647         Выходит из ближайшего цикла или switch — break;
648       Ветка UE::Interchange::EAttributeTypes::RandomStream
649         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FRandomStream>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
650         Выходит из ближайшего цикла или switch — break;
651       Ветка UE::Interchange::EAttributeTypes::String
652         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FString>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
653         Выходит из ближайшего цикла или switch — break;
654       Ветка UE::Interchange::EAttributeTypes::Timespan
655         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FTimespan>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
656         Выходит из ближайшего цикла или switch — break;
657       Ветка UE::Interchange::EAttributeTypes::TwoVectors
658         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FTwoVectors>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
659         Выходит из ближайшего цикла или switch — break;
660       Ветка UE::Interchange::EAttributeTypes::UInt8
661         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<uint8>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
662         Выходит из ближайшего цикла или switch — break;
663       Ветка UE::Interchange::EAttributeTypes::UInt16
664         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<uint16>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
665         Выходит из ближайшего цикла или switch — break;
666       Ветка UE::Interchange::EAttributeTypes::UInt32
667         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<uint32>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
668         Выходит из ближайшего цикла или switch — break;
669       Ветка UE::Interchange::EAttributeTypes::UInt64
670         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<uint64>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
671         Выходит из ближайшего цикла или switch — break;
672       Ветка UE::Interchange::EAttributeTypes::Vector2d
673         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector2d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
674         Выходит из ближайшего цикла или switch — break;
675       Ветка UE::Interchange::EAttributeTypes::IntPoint
676         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FIntPoint>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
677         Выходит из ближайшего цикла или switch — break;
678       Ветка UE::Interchange::EAttributeTypes::IntVector
679         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FIntVector>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
680         Выходит из ближайшего цикла или switch — break;
681       Ветка UE::Interchange::EAttributeTypes::Vector2DHalf
682         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector2DHalf>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
683         Выходит из ближайшего цикла или switch — break;
684       Ветка UE::Interchange::EAttributeTypes::Float16
685         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FFloat16>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
686         Выходит из ближайшего цикла или switch — break;
687       Ветка UE::Interchange::EAttributeTypes::OrientedBox
688         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FOrientedBox>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
689         Выходит из ближайшего цикла или switch — break;
690       Ветка UE::Interchange::EAttributeTypes::FrameNumber
691         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FFrameNumber>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
692         Выходит из ближайшего цикла или switch — break;
693       Ветка UE::Interchange::EAttributeTypes::FrameRate
694         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FFrameRate>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
695         Выходит из ближайшего цикла или switch — break;
696       Ветка UE::Interchange::EAttributeTypes::FrameTime
697         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FFrameTime>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
698         Выходит из ближайшего цикла или switch — break;
699       Ветка UE::Interchange::EAttributeTypes::SoftObjectPath
700         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FSoftObjectPath>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
701         Выходит из ближайшего цикла или switch — break;
702       Ветка UE::Interchange::EAttributeTypes::Matrix44f
703         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FMatrix44f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
704         Выходит из ближайшего цикла или switch — break;
705       Ветка UE::Interchange::EAttributeTypes::Matrix44d
706         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FMatrix44d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
707         Выходит из ближайшего цикла или switch — break;
708       Ветка UE::Interchange::EAttributeTypes::Plane4f
709         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FPlane4f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
710         Выходит из ближайшего цикла или switch — break;
711       Ветка UE::Interchange::EAttributeTypes::Plane4d
712         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FPlane4d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
713         Выходит из ближайшего цикла или switch — break;
714       Ветка UE::Interchange::EAttributeTypes::Quat4f
715         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FQuat4f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
716         Выходит из ближайшего цикла или switch — break;
717       Ветка UE::Interchange::EAttributeTypes::Quat4d
718         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FQuat4d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
719         Выходит из ближайшего цикла или switch — break;
720       Ветка UE::Interchange::EAttributeTypes::Rotator3f
721         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FRotator3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
722         Выходит из ближайшего цикла или switch — break;
723       Ветка UE::Interchange::EAttributeTypes::Rotator3d
724         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FRotator3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
725         Выходит из ближайшего цикла или switch — break;
726       Ветка UE::Interchange::EAttributeTypes::Transform3f
727         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FTransform3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
728         Выходит из ближайшего цикла или switch — break;
729       Ветка UE::Interchange::EAttributeTypes::Transform3d
730         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FTransform3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
731         Выходит из ближайшего цикла или switch — break;
732       Ветка UE::Interchange::EAttributeTypes::Vector3f
733         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
734         Выходит из ближайшего цикла или switch — break;
735       Ветка UE::Interchange::EAttributeTypes::Vector3d
736         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
737         Выходит из ближайшего цикла или switch — break;
738       Ветка UE::Interchange::EAttributeTypes::Vector2f
739         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector2f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
740         Выходит из ближайшего цикла или switch — break;
741       Ветка UE::Interchange::EAttributeTypes::Vector4f
742         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector4f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
743         Выходит из ближайшего цикла или switch — break;
744       Ветка UE::Interchange::EAttributeTypes::Vector4d
745         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FVector4d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
746         Выходит из ближайшего цикла или switch — break;
747       Ветка UE::Interchange::EAttributeTypes::Box2f
748         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBox2f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
749         Выходит из ближайшего цикла или switch — break;
750       Ветка UE::Interchange::EAttributeTypes::Box2D
751         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBox2D>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
752         Выходит из ближайшего цикла или switch — break;
753       Ветка UE::Interchange::EAttributeTypes::Box3f
754         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBox3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
755         Выходит из ближайшего цикла или switch — break;
756       Ветка UE::Interchange::EAttributeTypes::Box3d
757         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBox3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
758         Выходит из ближайшего цикла или switch — break;
759       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3f
760         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBoxSphereBounds3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
761         Выходит из ближайшего цикла или switch — break;
762       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3d
763         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FBoxSphereBounds3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
764         Выходит из ближайшего цикла или switch — break;
765       Ветка UE::Interchange::EAttributeTypes::Sphere3f
766         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FSphere3f>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
767         Выходит из ближайшего цикла или switch — break;
768       Ветка UE::Interchange::EAttributeTypes::Sphere3d
769         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<FSphere3d>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
770         Выходит из ближайшего цикла или switch — break;
771       Ветка UE::Interchange::EAttributeTypes::BoolArray
772         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<bool>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
773         Выходит из ближайшего цикла или switch — break;
774       Ветка UE::Interchange::EAttributeTypes::ColorArray
775         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FColor>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
776         Выходит из ближайшего цикла или switch — break;
777       Ветка UE::Interchange::EAttributeTypes::DateTimeArray
778         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FDateTime>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
779         Выходит из ближайшего цикла или switch — break;
780       Ветка UE::Interchange::EAttributeTypes::DoubleArray
781         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<double>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
782         Выходит из ближайшего цикла или switch — break;
783       Ветка UE::Interchange::EAttributeTypes::EnumArray
784         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<bool>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
785         Выходит из ближайшего цикла или switch — break;
786       Ветка UE::Interchange::EAttributeTypes::FloatArray
787         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<float>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
788         Выходит из ближайшего цикла или switch — break;
789       Ветка UE::Interchange::EAttributeTypes::GuidArray
790         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FGuid>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
791         Выходит из ближайшего цикла или switch — break;
792       Ветка UE::Interchange::EAttributeTypes::Int8Array
793         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<uint8>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
794         Выходит из ближайшего цикла или switch — break;
795       Ветка UE::Interchange::EAttributeTypes::Int16Array
796         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<int16>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
797         Выходит из ближайшего цикла или switch — break;
798       Ветка UE::Interchange::EAttributeTypes::Int32Array
799         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<int32>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
800         Выходит из ближайшего цикла или switch — break;
801       Ветка UE::Interchange::EAttributeTypes::Int64Array
802         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<int64>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
803         Выходит из ближайшего цикла или switch — break;
804       Ветка UE::Interchange::EAttributeTypes::IntRectArray
805         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FIntRect>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
806         Выходит из ближайшего цикла или switch — break;
807       Ветка UE::Interchange::EAttributeTypes::LinearColorArray
808         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FLinearColor>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
809         Выходит из ближайшего цикла или switch — break;
810       Ветка UE::Interchange::EAttributeTypes::NameArray
811         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FName>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
812         Выходит из ближайшего цикла или switch — break;
813       Ветка UE::Interchange::EAttributeTypes::RandomStreamArray
814         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FRandomStream>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
815         Выходит из ближайшего цикла или switch — break;
816       Ветка UE::Interchange::EAttributeTypes::StringArray
817         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FString>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
818         Выходит из ближайшего цикла или switch — break;
819       Ветка UE::Interchange::EAttributeTypes::TimespanArray
820         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FTimespan>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
821         Выходит из ближайшего цикла или switch — break;
822       Ветка UE::Interchange::EAttributeTypes::TwoVectorsArray
823         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FTwoVectors>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
824         Выходит из ближайшего цикла или switch — break;
825       Ветка UE::Interchange::EAttributeTypes::ByteArray
826         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<uint8>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
827         Выходит из ближайшего цикла или switch — break;
828       Ветка UE::Interchange::EAttributeTypes::ByteArray64
829         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray64<uint8>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
830         Выходит из ближайшего цикла или switch — break;
831       Ветка UE::Interchange::EAttributeTypes::UInt16Array
832         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<uint16>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
833         Выходит из ближайшего цикла или switch — break;
834       Ветка UE::Interchange::EAttributeTypes::UInt32Array
835         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<uint32>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
836         Выходит из ближайшего цикла или switch — break;
837       Ветка UE::Interchange::EAttributeTypes::UInt64Array
838         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<uint64>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
839         Выходит из ближайшего цикла или switch — break;
840       Ветка UE::Interchange::EAttributeTypes::Vector2dArray
841         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector2d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
842         Выходит из ближайшего цикла или switch — break;
843       Ветка UE::Interchange::EAttributeTypes::IntPointArray
844         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FIntPoint>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
845         Выходит из ближайшего цикла или switch — break;
846       Ветка UE::Interchange::EAttributeTypes::IntVectorArray
847         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FIntVector>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
848         Выходит из ближайшего цикла или switch — break;
849       Ветка UE::Interchange::EAttributeTypes::Vector2DHalfArray
850         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector2DHalf>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
851         Выходит из ближайшего цикла или switch — break;
852       Ветка UE::Interchange::EAttributeTypes::Float16Array
853         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FFloat16>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
854         Выходит из ближайшего цикла или switch — break;
855       Ветка UE::Interchange::EAttributeTypes::OrientedBoxArray
856         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FOrientedBox>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
857         Выходит из ближайшего цикла или switch — break;
858       Ветка UE::Interchange::EAttributeTypes::FrameNumberArray
859         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FFrameNumber>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
860         Выходит из ближайшего цикла или switch — break;
861       Ветка UE::Interchange::EAttributeTypes::FrameRateArray
862         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FFrameRate>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
863         Выходит из ближайшего цикла или switch — break;
864       Ветка UE::Interchange::EAttributeTypes::FrameTimeArray
865         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FFrameTime>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
866         Выходит из ближайшего цикла или switch — break;
867       Ветка UE::Interchange::EAttributeTypes::SoftObjectPathArray
868         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FSoftObjectPath>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
869         Выходит из ближайшего цикла или switch — break;
870       Ветка UE::Interchange::EAttributeTypes::Matrix44fArray
871         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FMatrix44f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
872         Выходит из ближайшего цикла или switch — break;
873       Ветка UE::Interchange::EAttributeTypes::Matrix44dArray
874         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FMatrix44d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
875         Выходит из ближайшего цикла или switch — break;
876       Ветка UE::Interchange::EAttributeTypes::Plane4fArray
877         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FPlane4f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
878         Выходит из ближайшего цикла или switch — break;
879       Ветка UE::Interchange::EAttributeTypes::Plane4dArray
880         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FPlane4d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
881         Выходит из ближайшего цикла или switch — break;
882       Ветка UE::Interchange::EAttributeTypes::Quat4fArray
883         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FQuat4f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
884         Выходит из ближайшего цикла или switch — break;
885       Ветка UE::Interchange::EAttributeTypes::Quat4dArray
886         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FQuat4d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
887         Выходит из ближайшего цикла или switch — break;
888       Ветка UE::Interchange::EAttributeTypes::Rotator3fArray
889         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FRotator3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
890         Выходит из ближайшего цикла или switch — break;
891       Ветка UE::Interchange::EAttributeTypes::Rotator3dArray
892         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FRotator3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
893         Выходит из ближайшего цикла или switch — break;
894       Ветка UE::Interchange::EAttributeTypes::Transform3fArray
895         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FTransform3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
896         Выходит из ближайшего цикла или switch — break;
897       Ветка UE::Interchange::EAttributeTypes::Transform3dArray
898         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FTransform3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
899         Выходит из ближайшего цикла или switch — break;
900       Ветка UE::Interchange::EAttributeTypes::Vector3fArray
901         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
902         Выходит из ближайшего цикла или switch — break;
903       Ветка UE::Interchange::EAttributeTypes::Vector3dArray
904         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
905         Выходит из ближайшего цикла или switch — break;
906       Ветка UE::Interchange::EAttributeTypes::Vector2fArray
907         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector2f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
908         Выходит из ближайшего цикла или switch — break;
909       Ветка UE::Interchange::EAttributeTypes::Vector4fArray
910         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector4f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
911         Выходит из ближайшего цикла или switch — break;
912       Ветка UE::Interchange::EAttributeTypes::Vector4dArray
913         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FVector4d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
914         Выходит из ближайшего цикла или switch — break;
915       Ветка UE::Interchange::EAttributeTypes::Box2fArray
916         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBox2f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
917         Выходит из ближайшего цикла или switch — break;
918       Ветка UE::Interchange::EAttributeTypes::Box2DArray
919         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBox2D>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
920         Выходит из ближайшего цикла или switch — break;
921       Ветка UE::Interchange::EAttributeTypes::Box3fArray
922         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBox3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
923         Выходит из ближайшего цикла или switch — break;
924       Ветка UE::Interchange::EAttributeTypes::Box3dArray
925         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBox3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
926         Выходит из ближайшего цикла или switch — break;
927       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3fArray
928         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBoxSphereBounds3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
929         Выходит из ближайшего цикла или switch — break;
930       Ветка UE::Interchange::EAttributeTypes::BoxSphereBounds3dArray
931         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FBoxSphereBounds3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
932         Выходит из ближайшего цикла или switch — break;
933       Ветка UE::Interchange::EAttributeTypes::Sphere3fArray
934         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FSphere3f>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
935         Выходит из ближайшего цикла или switch — break;
936       Ветка UE::Interchange::EAttributeTypes::Sphere3dArray
937         Вызывает InterchangeFactoryNode->AddApplyAndFillDelegates<TArray<FSphere3d>>(AttributeKey.Key, ParentClass, *UserDefinedAttributeName)
938         Выходит из ближайшего цикла или switch — break;
939       Ветка default
940         Вызывает ensureMsgf(false, TEXT("Unsupported EAttributeTypes value!"))
941         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1447114"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 947 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate)
```

Возвращает результат MakeUserDefinedPropertyKey с аргументами UserDefinedAttributeName, RequiresDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate)
```

<a id="sym-1447115"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 952 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey(const FString & UserDefinedAttributeName,bool RequiresDelegate)
```

Возвращает результат MakeUserDefinedPropertyKey с аргументами UserDefinedAttributeName, RequiresDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate)
```

<a id="sym-1447116"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 957 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate)
```

AST · строки 957–961

```
959 Объявляет — const bool bGeneratePayloadKey = true;
960 Возвращает MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate, bGeneratePayloadKey)
```

<a id="sym-1447117"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 963 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey(const FString & UserDefinedAttributeName,bool RequiresDelegate)
```

AST · строки 963–967

```
965 Объявляет — const bool bGeneratePayloadKey = true;
966 Возвращает MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate, bGeneratePayloadKey)
```

<a id="sym-1447118"></a>

## UInterchangeUserDefinedAttributesAPI::HasAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 969 · function

```
bool UInterchangeUserDefinedAttributesAPI::HasAttribute(const UInterchangeBaseNode * InterchangeSourceNode,const FString & InUserDefinedAttributeName,bool GeneratePayloadKey,bool & OutRequiresDelegate)
```

AST · строки 969–985

```
971 Объявляет — UE::Interchange::FAttributeKey KeyWithDelegate = MakeUserDefinedPropertyKey(InUserDefinedAttributeName,/*RequiresDelegate =*/ true, GeneratePayloadKey);
972 Объявляет — UE::Interchange::FAttributeKey KeyWithoutDelegate = MakeUserDefinedPropertyKey(InUserDefinedAttributeName,/*RequiresDelegate =*/ false, GeneratePayloadKey);
973 Записывает в OutRequiresDelegate значение true
974 Если (InterchangeSourceNode->HasAttribute(KeyWithDelegate))
976   Возвращает true
978 Иначе
978   Если (InterchangeSourceNode->HasAttribute(KeyWithoutDelegate))
980     Записывает в OutRequiresDelegate значение false
981     Возвращает true
984 Возвращает false
```

<a id="sym-1447119"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 987 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate,bool GeneratePayloadKey)
```

AST · строки 987–1011

```
990 Объявляет — TStringBuilder<256> StringBuilder;
992 Вызывает StringBuilder.Append(UserDefinedAttributeBaseKey)
994 Если (RequiresDelegate)
996   Вызывает StringBuilder.Append(UserDefinedAttributeDelegateKey)
999 Вызывает StringBuilder.Append(UserDefinedAttributeName)
1001 Если (GeneratePayloadKey)
1003   Вызывает StringBuilder.Append(UserDefinedAttributePayLoadPostKey)
1005 Иначе
1007   Вызывает StringBuilder.Append(UserDefinedAttributeValuePostKey)
1010 Возвращает UE::Interchange::FAttributeKey(StringBuilder.ToView())
```

<a id="sym-1447120"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeUserDefinedAttribute.cpp, строка 1013 · function

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey(const FString & UserDefinedAttributeName,bool RequiresDelegate,bool GeneratePayloadKey)
```

AST · строки 1013–1016

```
1015 Возвращает MakeUserDefinedPropertyKey(FStringView(UserDefinedAttributeName), RequiresDelegate, GeneratePayloadKey)
```

<a id="sym-1447121"></a>

## UE::ArrayAttributeHelperTests::Private::RunTestInternal

Source/Runtime/Interchange/Core/Private/Tests/ArrayAttributeHelperTests.cpp, строка 23 · function

```
void UE::ArrayAttributeHelperTests::Private::RunTestInternal(FArrayAttributeHelperTests & Tester)
```

AST · строки 23–60

```
25 Объявляет — using namespace UE::Interchange;
27 Объявляет — const FString BaseKeyName = "TestKey";
28 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
30 Объявляет — UE::Interchange::TArrayAttributeHelper<T> Helper;
31 Вызывает Helper.Initialize(TestStorage, BaseKeyName)
33 Объявляет — const T SomeItem = T{};
34 Вызывает Helper.AddItem(SomeItem)
35 Вызывает Helper.AddItem(SomeItem)
36 Вызывает Helper.AddItem(SomeItem)
37 Вызывает Tester.TestEqual(TEXT("Count after adding 3"), Helper.GetCount(), 3)
39 Объявляет — T GotItem;
40 Вызывает Helper.GetItem(2, GotItem)
41 Вызывает Tester.TestEqual(TEXT("Retrieved item after adding 3"), GotItem, SomeItem)
43 Вызывает Helper.RemoveItem(SomeItem)
44 Вызывает Tester.TestEqual(TEXT("Count after removal with duplicates"), Helper.GetCount(), 2)
46 Объявляет — TArray<T> Results;
47 Вызывает Helper.GetItems(Results)
48 Вызывает Tester.TestEqual(TEXT("Actual number of items in the result"), Results.Num(), 2)
50 Перебор — for (const T& Result : Results)
52   Вызывает Tester.TestEqual(TEXT("Item equals the expected value"), Result, SomeItem)
55 Вызывает Helper.RemoveAllItems()
56 Вызывает Tester.TestEqual(TEXT("Count after remove all"), Helper.GetCount(), 0)
58 Вызывает Helper.GetItems(Results)
59 Вызывает Tester.TestEqual(TEXT("Actual number of items in the result"), Results.Num(), 0)
```

<a id="sym-1447122"></a>

## FArrayAttributeHelperTests::RunTest

Source/Runtime/Interchange/Core/Private/Tests/ArrayAttributeHelperTests.cpp, строка 63 · function

```
bool FArrayAttributeHelperTests::RunTest(const FString & Parameters)
```

AST · строки 63–73

```
65 Объявляет — using namespace UE::ArrayAttributeHelperTests::Private;
67 Вызывает RunTestInternal<FString>(*this)
68 Вызывает RunTestInternal<int32>(*this)
69 Вызывает RunTestInternal<double>(*this)
70 Вызывает RunTestInternal<float>(*this)
72 Возвращает true
```

<a id="sym-1447123"></a>

## UE::MapAttributeHelperTests::Private::RunTestInternal

Source/Runtime/Interchange/Core/Private/Tests/MapAttributeHelperTests.cpp, строка 23 · function

```
void UE::MapAttributeHelperTests::Private::RunTestInternal(FMapAttributeHelperTests & Tester)
```

AST · строки 23–83

```
25 Объявляет — using namespace UE::Interchange;
27 Объявляет — const FString BaseKeyName = "TestKey";
28 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
30 Объявляет — UE::Interchange::TMapAttributeHelper<T, U> Helper;
31 Вызывает Helper.Initialize(TestStorage.ToSharedRef(), BaseKeyName)
33 Объявляет — T SomeKey = T{};
34 Объявляет — T AnotherKey = T{};
35 Если (std::is_same_v<T, FString>)
37   Записывает в SomeKey значение TEXT("SomeKey")
38   Записывает в AnotherKey значение TEXT("AnotherKey")
40 Иначе
40   Если (std::is_arithmetic_v<T>)
42     Записывает в SomeKey значение 1
43     Записывает в AnotherKey значение 20
46 Объявляет — U SomeValue = U{};
47 Объявляет — U AnotherValue = U{};
48 Если (std::is_same_v<U, FString>)
50   Записывает в SomeValue значение TEXT("SomeValue")
51   Записывает в AnotherValue значение TEXT("AnotherValue")
53 Иначе
53   Если (std::is_arithmetic_v<U>)
55     Записывает в SomeValue значение 1
56     Записывает в AnotherValue значение 20
59 Вызывает Helper.SetKeyValue(SomeKey, AnotherValue)
60 Вызывает Helper.SetKeyValue(SomeKey, SomeValue)
61 Вызывает Helper.SetKeyValue(AnotherKey, SomeValue)
62 Вызывает Helper.SetKeyValue(AnotherKey, AnotherValue)
64 Объявляет — TMap<T, U> Map = Helper.ToMap();
65 Вызывает Tester.TestEqual(TEXT("Compare maps after ToMap"), Map.Num(), 2)
67 Объявляет — U SomeGotValue = U{};
68 Объявляет — U AnotherGotValue = U{};
69 Объявляет — bool bSuccess = Helper.GetValue(SomeKey, SomeGotValue);
70 Записывает в bSuccess значение bSuccess && Helper.GetValue(AnotherKey, AnotherGotValue)
71 Вызывает Tester.TestTrue(TEXT("GetValue succeeded"), bSuccess)
72 Вызывает Tester.TestEqual(TEXT("Compare result after add 1"), SomeGotValue, SomeValue)
73 Вызывает Tester.TestEqual(TEXT("Compare result after add 2"), AnotherGotValue, AnotherValue)
75 Вызывает Tester.TestTrue(TEXT("Test removing a key"), Helper.RemoveKey(AnotherKey))
77 Объявляет — U RemovedValue;
78 Записывает в bSuccess значение Helper.RemoveKeyAndGetValue(SomeKey, RemovedValue)
79 Вызывает Tester.TestTrue(TEXT("RemoveKeyAndGetValue succeeded"), bSuccess)
80 Вызывает Tester.TestEqual(TEXT("Compare removed value"), RemovedValue, SomeValue)
82 Вызывает Tester.TestFalse(TEXT("Test removing missing key"), Helper.RemoveKey(AnotherKey))
```

<a id="sym-1447124"></a>

## FMapAttributeHelperTests::RunTest

Source/Runtime/Interchange/Core/Private/Tests/MapAttributeHelperTests.cpp, строка 86 · function

```
bool FMapAttributeHelperTests::RunTest(const FString & Parameters)
```

AST · строки 86–98

```
88 Объявляет — using namespace UE::MapAttributeHelperTests::Private;
90 Вызывает RunTestInternal<FString, FString>(*this)
91 Вызывает RunTestInternal<FString, int32>(*this)
92 Вызывает RunTestInternal<FString, float>(*this)
93 Вызывает RunTestInternal<int32, FString>(*this)
94 Вызывает RunTestInternal<int32, int32>(*this)
95 Вызывает RunTestInternal<int32, float>(*this)
97 Возвращает true
```

<a id="sym-1447125"></a>

## FNodeContainerTest::RunTest

Source/Runtime/Interchange/Core/Private/Tests/NodeContainerTests.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeContainerTest,"System.Runtime.Interchange.NodeContainer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FNodeContainerTest::RunTest(const FString & Parameters)
```

AST · строки 16–252

```
18 Объявляет — using namespace UE::Interchange;
21 Объявляет — UInterchangeBaseNodeContainer* NodeContainer = NewObject<UInterchangeBaseNodeContainer>();
22 Если (!NodeContainer)
24   Вызывает AddError(TEXT("Cannot create a UInterchangeNodeContainer object."))
25   Возвращает false
28 Объявляет — const FString TranslatedAssetNodePrefix = "TranslatedAssetNode_";
29 Объявляет — const int32 TranslatedAssetNodeCount = 10;
30 Цикл — for (int32 NodeIndex = 0; NodeIndex < TranslatedAssetNodeCount; ++NodeIndex)
32   Объявляет — UInterchangeBaseNode* Node = NewObject<UInterchangeBaseNode>();
33   Объявляет — FString NodeUniqueID = TranslatedAssetNodePrefix + FString::FromInt(NodeIndex);
34   Вызывает NodeContainer->SetupNode(Node, NodeUniqueID, NodeUniqueID, EInterchangeNodeContainerType::TranslatedAsset)
38 Объявляет — const FString TranslatedSceneNodePrefix = "TranslatedSceneNode_";
39 Объявляет — const FString TranslatedRootNodeUid = TranslatedSceneNodePrefix + FString::FromInt(0);
40 Объявляет — const int32 TranslatedSceneNodeCount = 100;
41 Объявляет — const int32 ChildCount = 9;
43 Объявляет — int32 CurrentParentIndex = 0;
44 Объявляет — FString CurrentParentUid = TranslatedSceneNodePrefix + FString::FromInt(0);
45 Цикл — for(int32 NodeIndex = 0; NodeIndex < TranslatedSceneNodeCount; ++NodeIndex)
47   Объявляет — UInterchangeBaseNode* Node = NewObject<UInterchangeBaseNode>();
48   Объявляет — FString NodeUniqueID = TranslatedSceneNodePrefix + FString::FromInt(NodeIndex);
49   Вызывает NodeContainer->SetupNode(Node, NodeUniqueID, NodeUniqueID, EInterchangeNodeContainerType::TranslatedScene, CurrentParentIndex != NodeIndex ? CurrentParentUid : TEXT(""))
50   Объявляет — int32 ComputeParentIndex = (NodeIndex % ChildCount == 0) ? NodeIndex : CurrentParentIndex;
51   Если (ComputeParentIndex != CurrentParentIndex)
54     Записывает в CurrentParentIndex значение ComputeParentIndex
55     Записывает в CurrentParentUid значение NodeUniqueID
61 Объявляет — const FString FactoryNodePrefix = "FactoryNode_";
62 Объявляет — const int32 FactoryNodeCount = 3;
64 Цикл — for (int32 NodeIndex = 0; NodeIndex < FactoryNodeCount; ++NodeIndex)
66   Объявляет — UInterchangeBaseNode* Node = NewObject<UInterchangeBaseNode>();
67   Объявляет — FString NodeUniqueID = FactoryNodePrefix + FString::FromInt(NodeIndex);
68   Вызывает NodeContainer->SetupNode(Node, NodeUniqueID, NodeUniqueID, EInterchangeNodeContainerType::FactoryData)
69   Вызывает Node->AddTargetNodeUid(TranslatedRootNodeUid)
73 Объявляет — TArray<FString> TranslatedAssetNodes;
74 Объявляет — TArray<FString> TranslatedSceneNodes;
75 Объявляет — TArray<FString> FactoryNodes;
76 Объявляет — TArray<UInterchangeBaseNode*> FactoryNodesPtr;
78 Объявляет — bool bUnknownNodeType = false;
79 Вызывает NodeContainer->IterateNodes([&TranslatedAssetNodes, &TranslatedSceneNodes, &FactoryNodes, &FactoryNodesPtr, &bUnknownNodeType](const FString& NodeUid, UInterchangeBaseNode* Node) { switch(Node->GetNodeContainerType()) { case EInterchangeNodeContainerType::TranslatedAsset: { TranslatedAssetNodes.Add(NodeUid); } break; case EInterchangeNodeContainerType::TranslatedScene: { TranslatedSceneNodes.Add(NodeUid); } break; case EInterchangeNodeContainerType::FactoryData: { FactoryNodes.Add(NodeUid); FactoryNodesPtr.Add(Node); } break; default: { bUnknownNodeType = true; } } })
109 Вызывает TestEqual(TEXT("Node container translated asset node count"), TranslatedAssetNodes.Num(), TranslatedAssetNodeCount)
110 Вызывает TestEqual(TEXT("Node container translated scene node count"), TranslatedSceneNodes.Num(), TranslatedSceneNodeCount)
111 Вызывает TestEqual(TEXT("Node container translated asset node count"), FactoryNodes.Num(), FactoryNodeCount)
112 Вызывает TestFalse(TEXT("Node container contains unknown node"), bUnknownNodeType)
117 Объявляет — TArray<FString> RootNodes;
118 Вызывает NodeContainer->GetRoots(RootNodes)
119 Вызывает TestEqual(TEXT("Node container root count"), RootNodes.Num(), 14)
124 Объявляет — TArray<FString>* RootChildrenUidsPtr = NodeContainer->GetCachedNodeChildrenUids(TranslatedRootNodeUid);
125 Если (RootChildrenUidsPtr)
128   Объявляет — TArray<FString> RootChildrenUids = *RootChildrenUidsPtr;
131   Вызывает TestEqual(TEXT("Node container root node children count"), RootChildrenUids.Num(), ChildCount)
132   Цикл — for (int32 ChildIndex = 0; ChildIndex < RootChildrenUids.Num(); ++ChildIndex)
134     Объявляет — FString ExpectedChildName = TranslatedSceneNodePrefix + FString::FromInt(ChildIndex + 1);
135     Если (!TestEqual(TEXT("Node container child unique id doesn't match"), RootChildrenUids[ChildIndex], ExpectedChildName))
138       Выходит из ближайшего цикла или switch — break;
145   Объявляет — TArray<int32> RemapChildren;
146   Объявляет — const int32 RootChildCount = RootChildrenUids.Num();
147   Вызывает RemapChildren.AddZeroed(RootChildCount)
148   Цикл — for (int32 ChildIndex = 0; ChildIndex < RootChildCount; ++ChildIndex)
150     Записывает в RemapChildren[ChildIndex] значение RootChildCount - ChildIndex - 1
151     Вызывает NodeContainer->SetNodeDesiredChildIndex(RootChildrenUids[ChildIndex], RemapChildren[ChildIndex])
153   Объявляет — auto VerifyCacheChildrenReorder = [this, &NodeContainer, &RootChildrenUids, &RemapChildren, &TranslatedRootNodeUid]() { TArray<FString>* ReorderedChildrenPtr = NodeContainer->GetCachedNodeChildrenUids(TranslatedRootNodeUid); if(ReorderedChildrenPtr) { TArray<FString> ReorderedChildren = *ReorderedChildrenPtr; if(RootChildrenUids.Num() == ReorderedChildren.Num()) { for (int32 ChildIndex = 0; ChildIndex < ReorderedChildren.Num(); ++ChildIndex) { if (!TestEqual(TEXT("Node container child index reorder fail"), ReorderedChildren[ChildIndex], RootChildrenUids[RemapChildren[ChildIndex]])) { //Log only one error break; } } } else { AddError(TEXT("Node container child index feature fail, the number of child change when indexes are specified.")); } } else { AddError(TEXT("Node container child index feature fail, Cannot get the cache node childrenUids.")); } };
182   Вызывает VerifyCacheChildrenReorder()
184   Вызывает NodeContainer->ComputeChildrenCache()
187   Вызывает VerifyCacheChildrenReorder()
190 Иначе
192   Вызывает AddError(TEXT("Node container child index feature fail, Cannot get the cache node childrenUids."))
198 Объявляет — const FString Namespace = "Foo";
199 Объявляет — const FString NamespaceAndUniqueId = Namespace + TranslatedRootNodeUid;
200 Объявляет — const UInterchangeBaseNode* TranslatedNode = nullptr;
202 Объявляет — auto TestFactoryNodeTargetUid = [this, &FactoryNodesPtr, &NamespaceAndUniqueId, &TranslatedRootNodeUid](bool bWithNamespace) { for (UInterchangeBaseNode* Node : FactoryNodesPtr) { if (Node) { TArray<FString> TargetNodeUids; Node->GetTargetNodeUids(TargetNodeUids); if (TargetNodeUids.IsValidIndex(0)) { const FString TestUid = bWithNamespace ? NamespaceAndUniqueId : TranslatedRootNodeUid; if(!TestEqual(TEXT("Namespace should update node reference into all node attributes"), TestUid, TargetNodeUids[0])) { break; } } } } };
223 Записывает в TranslatedNode значение NodeContainer->GetNode(TranslatedRootNodeUid)
224 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return the node if the unique id is pass without the namesapce, if the container dont have any namespace"), TranslatedNode != nullptr)
225 Записывает в TranslatedNode значение nullptr
226 Записывает в TranslatedNode значение NodeContainer->GetNode(NamespaceAndUniqueId)
227 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return null node if the namespace and the unique id are combine, if the container dont have any namespace"), TranslatedNode == nullptr)
228 Вызывает TestFactoryNodeTargetUid(false)
231 Вызывает NodeContainer->SetNamespace(Namespace, nullptr)
232 Записывает в TranslatedNode значение nullptr
233 Записывает в TranslatedNode значение NodeContainer->GetNode(TranslatedRootNodeUid)
234 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return null node if the unique id is pass without the namesapce, if the container have a namespace"), TranslatedNode == nullptr)
235 Записывает в TranslatedNode значение nullptr
236 Записывает в TranslatedNode значение NodeContainer->GetNode(NamespaceAndUniqueId)
237 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return the node if the namespace and the unique id are combine, if the container have a namespace"), TranslatedNode != nullptr)
238 Вызывает TestFactoryNodeTargetUid(true)
241 Вызывает NodeContainer->SetNamespace(FString(), nullptr)
242 Записывает в TranslatedNode значение nullptr
243 Записывает в TranslatedNode значение NodeContainer->GetNode(TranslatedRootNodeUid)
244 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return the node if the unique id is pass without the namesapce, if the container dont have any namespace"), TranslatedNode != nullptr)
245 Записывает в TranslatedNode значение nullptr
246 Записывает в TranslatedNode значение NodeContainer->GetNode(NamespaceAndUniqueId)
247 Вызывает TestTrue(TEXT("UInterchangeNodeContainer::GetNode() should return null node if the namespace and the unique id are combine, if the container dont have any namespace"), TranslatedNode == nullptr)
248 Вызывает TestFactoryNodeTargetUid(false)
251 Возвращает true
```

<a id="sym-1447126"></a>

## FNodeContainerTest::RunTest::__anonef887c000102

Source/Runtime/Interchange/Core/Private/Tests/NodeContainerTests.cpp, строка 80 · function

```
FNodeContainerTest::RunTest::__anonef887c000102(const FString& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 80–107

```
79 Захват лямбды — [&TranslatedAssetNodes, &TranslatedSceneNodes, &FactoryNodes, &FactoryNodesPtr, &bUnknownNodeType]
81 Выбор ветви — switch(Node->GetNodeContainerType())
83   Ветка EInterchangeNodeContainerType::TranslatedAsset
85     Вызывает TranslatedAssetNodes.Add(NodeUid)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка EInterchangeNodeContainerType::TranslatedScene
91     Вызывает TranslatedSceneNodes.Add(NodeUid)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка EInterchangeNodeContainerType::FactoryData
97     Вызывает FactoryNodes.Add(NodeUid)
98     Вызывает FactoryNodesPtr.Add(Node)
100     Выходит из ближайшего цикла или switch — break;
102   Ветка default
104     Записывает в bUnknownNodeType значение true
```

<a id="sym-1447127"></a>

## FNodeContainerTest::RunTest::__anonef887c000202

Source/Runtime/Interchange/Core/Private/Tests/NodeContainerTests.cpp, строка 154 · function

```
FNodeContainerTest::RunTest::__anonef887c000202()
```

Лямбда AST · строки 154–179

```
153 Захват лямбды — [this, &NodeContainer, &RootChildrenUids, &RemapChildren, &TranslatedRootNodeUid]
155 Объявляет — TArray<FString>* ReorderedChildrenPtr = NodeContainer->GetCachedNodeChildrenUids(TranslatedRootNodeUid);
156 Если (ReorderedChildrenPtr)
158   Объявляет — TArray<FString> ReorderedChildren = *ReorderedChildrenPtr;
159   Если (RootChildrenUids.Num() == ReorderedChildren.Num())
161     Цикл — for (int32 ChildIndex = 0; ChildIndex < ReorderedChildren.Num(); ++ChildIndex)
163       Если (!TestEqual(TEXT("Node container child index reorder fail"), ReorderedChildren[ChildIndex], RootChildrenUids[RemapChildren[ChildIndex]]))
166         Выходит из ближайшего цикла или switch — break;
170   Иначе
172     Вызывает AddError(TEXT("Node container child index feature fail, the number of child change when indexes are specified."))
175 Иначе
177   Вызывает AddError(TEXT("Node container child index feature fail, Cannot get the cache node childrenUids."))
```

<a id="sym-1447128"></a>

## FNodeContainerTest::RunTest::__anonef887c000302

Source/Runtime/Interchange/Core/Private/Tests/NodeContainerTests.cpp, строка 203 · function

```
FNodeContainerTest::RunTest::__anonef887c000302(bool bWithNamespace)
```

Лямбда AST · строки 203–220

```
202 Захват лямбды — [this, &FactoryNodesPtr, &NamespaceAndUniqueId, &TranslatedRootNodeUid]
204 Перебор — for (UInterchangeBaseNode* Node : FactoryNodesPtr)
206   Если (Node)
208     Объявляет — TArray<FString> TargetNodeUids;
209     Вызывает Node->GetTargetNodeUids(TargetNodeUids)
210     Если (TargetNodeUids.IsValidIndex(0))
212       Объявляет — const FString TestUid = bWithNamespace ? NamespaceAndUniqueId : TranslatedRootNodeUid;
213       Если (!TestEqual(TEXT("Namespace should update node reference into all node attributes"), TestUid, TargetNodeUids[0]))
215         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1447129"></a>

## UE::SetAttributeHelperTests::Private::RunTestInternal

Source/Runtime/Interchange/Core/Private/Tests/SetAttributeHelperTests.cpp, строка 23 · function

```
void UE::SetAttributeHelperTests::Private::RunTestInternal(FSetAttributeHelperTests & Tester,const T Item1,const T Item2,const T Item3,const T Item4)
```

AST · строки 23–266

```
25 Объявляет — using namespace UE::Interchange;
27 Объявляет — const FString BaseKeyName = "TestKey";
31 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
33 Объявляет — UE::Interchange::TSetAttributeHelper<T> Helper;
34 Вызывает Helper.Initialize(TestStorage, BaseKeyName)
36 Вызывает Tester.TestEqual(TEXT("Count after empty Initialize"), Helper.GetCount(), 0)
37 Вызывает Tester.TestEqual(TEXT("Count of Set after empty Initialize"), Helper.ToSet().Num(), 0)
42 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
44 Объявляет — UE::Interchange::TSetAttributeHelper<T> Helper;
45 Вызывает Helper.Initialize(TestStorage, BaseKeyName)
47 Вызывает Helper.AddItem(Item1)
48 Вызывает Helper.AddItem(Item2)
49 Вызывает Helper.AddItem(Item3)
51 Вызывает Tester.TestEqual(TEXT("Count after pre-filling a TSetAttributeHelper"), Helper.GetCount(), 3)
52 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item1))
53 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item2))
54 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item3))
57 Объявляет — UE::Interchange::TSetAttributeHelper<T> AnotherHelper;
58 Вызывает AnotherHelper.Initialize(TestStorage, BaseKeyName)
60 Вызывает Tester.TestEqual(TEXT("Count after Initialize from a previous TSetAttributeHelper"), AnotherHelper.GetCount(), 3)
61 Вызывает Tester.TestTrue(TEXT(""), AnotherHelper.HasItem(Item1))
62 Вызывает Tester.TestTrue(TEXT(""), AnotherHelper.HasItem(Item2))
63 Вызывает Tester.TestTrue(TEXT(""), AnotherHelper.HasItem(Item3))
65 Объявляет — TSet<T> Set = AnotherHelper.ToSet();
66 Вызывает Tester.TestEqual(TEXT("Count of Set after Initialize from a previous TSetAttributeHelper"), Set.Num(), 3)
67 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item1))
68 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item2))
69 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item3))
74 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
76 Объявляет — UE::Interchange::TArrayAttributeHelper<T> ArrayHelper;
77 Вызывает ArrayHelper.Initialize(TestStorage, BaseKeyName)
79 Вызывает ArrayHelper.AddItem(Item1)
80 Вызывает ArrayHelper.AddItem(Item2)
81 Вызывает ArrayHelper.AddItem(Item3)
85 Объявляет — UE::Interchange::TSetAttributeHelper<T> SetHelper;
86 Вызывает SetHelper.Initialize(TestStorage, BaseKeyName)
88 Вызывает Tester.TestEqual(TEXT("Count after Initialize from a previous TArrayAttributeHelper"), SetHelper.GetCount(), 3)
89 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item1))
90 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item2))
91 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item3))
93 Объявляет — TSet<T> Set = SetHelper.ToSet();
94 Вызывает Tester.TestEqual(TEXT("Count of Set after Initialize from a previous TArrayAttributeHelper"), Set.Num(), 3)
95 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item1))
96 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item2))
97 Вызывает Tester.TestTrue(TEXT(""), Set.Contains(Item3))
99 Вызывает SetHelper.AddItem(Item4)
100 Вызывает SetHelper.RemoveItem(Item1)
101 Вызывает SetHelper.RemoveItem(Item3)
103 Вызывает Tester.TestFalse(TEXT(""), SetHelper.HasItem(Item1))
104 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item2))
105 Вызывает Tester.TestFalse(TEXT(""), SetHelper.HasItem(Item3))
106 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item4))
110 Объявляет — UE::Interchange::TArrayAttributeHelper<T> ArrayHelper;
111 Вызывает ArrayHelper.Initialize(TestStorage, BaseKeyName)
113 Вызывает Tester.TestEqual(TEXT("Count of TArrayAttributeHelper after Initialize from a previous TSetAttributeHelper"), ArrayHelper.GetCount(), 2)
115 Объявляет — TArray<T> OutItems;
116 Вызывает ArrayHelper.GetItems(OutItems)
118 Вызывает Tester.TestEqual(TEXT("Count of TArray returned by TArrayAttributeHelper"), OutItems.Num(), 2)
119 Вызывает Tester.TestTrue(TEXT("Verify Item2 is in the TArrayAttributeHelper"), OutItems.Contains(Item2))
120 Вызывает Tester.TestTrue(TEXT("Verify Item4 is in the TArrayAttributeHelper"), OutItems.Contains(Item4))
126 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
127 Объявляет — UE::Interchange::TSetAttributeHelper<T> Helper;
128 Вызывает Helper.Initialize(TestStorage, BaseKeyName)
130 Объявляет — bool bRet;
133 Записывает в bRet значение Helper.AddItem(Item1)
135 Вызывает Tester.TestTrue(TEXT(""), bRet)
136 Вызывает Tester.TestEqual(TEXT("Count after adding 1 item"), Helper.GetCount(), 1)
137 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item1))
138 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item2))
139 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item3))
140 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item4))
143 Записывает в bRet значение Helper.AddItem(Item1)
145 Вызывает Tester.TestFalse(TEXT(""), bRet)
146 Вызывает Tester.TestEqual(TEXT("Count after adding an existing item"), Helper.GetCount(), 1)
147 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item1))
148 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item2))
149 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item3))
150 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item4))
153 Вызывает Helper.AddItem(Item2)
154 Вызывает Helper.AddItem(Item3)
156 Вызывает Tester.TestEqual(TEXT("Count after adding 2 items"), Helper.GetCount(), 3)
157 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item1))
158 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item2))
159 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item3))
160 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item4))
163 Записывает в bRet значение Helper.RemoveItem(Item4)
165 Вызывает Tester.TestFalse(TEXT(""), bRet)
166 Вызывает Tester.TestEqual(TEXT("Count after removing an non-existing item"), Helper.GetCount(), 3)
167 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item1))
168 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item2))
169 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item3))
170 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item4))
173 Записывает в bRet значение Helper.RemoveItem(Item1)
175 Вызывает Tester.TestTrue(TEXT(""), bRet)
176 Вызывает Tester.TestEqual(TEXT("Count after removing item 1"), Helper.GetCount(), 2)
177 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item1))
178 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item2))
179 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item3))
182 Записывает в bRet значение Helper.RemoveItem(Item3)
184 Вызывает Tester.TestTrue(TEXT(""), bRet)
185 Вызывает Tester.TestEqual(TEXT("Count after removing item 3"), Helper.GetCount(), 1)
186 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item1))
187 Вызывает Tester.TestTrue(TEXT(""), Helper.HasItem(Item2))
188 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item3))
191 Записывает в bRet значение Helper.RemoveItem(Item2)
193 Вызывает Tester.TestTrue(TEXT(""), bRet)
194 Вызывает Tester.TestEqual(TEXT("Count after removing last item"), Helper.GetCount(), 0)
195 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item1))
196 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item2))
197 Вызывает Tester.TestFalse(TEXT(""), Helper.HasItem(Item3))
202 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
203 Объявляет — UE::Interchange::TSetAttributeHelper<T> Helper;
204 Вызывает Helper.Initialize(TestStorage, BaseKeyName)
206 Вызывает Helper.Empty()
207 Вызывает Tester.TestEqual(TEXT("Count after emptying a new TSetAttributeHelper"), Helper.GetCount(), 0)
209 Вызывает Helper.AddItem(Item1)
210 Вызывает Helper.AddItem(Item2)
211 Вызывает Helper.AddItem(Item3)
212 Вызывает Helper.AddItem(Item4)
214 Вызывает Tester.TestEqual(TEXT("Count after adding 4 items"), Helper.GetCount(), 4)
216 Вызывает Helper.Empty()
217 Вызывает Tester.TestEqual(TEXT("Count after emptying a full TSetAttributeHelper"), Helper.GetCount(), 0)
222 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> TestStorage = MakeShared<FAttributeStorage>();
224 Объявляет — UE::Interchange::TArrayAttributeHelper<T> ArrayHelper;
225 Вызывает ArrayHelper.Initialize(TestStorage, BaseKeyName)
227 Вызывает ArrayHelper.AddItem(Item1)
228 Вызывает ArrayHelper.AddItem(Item1)
230 Вызывает ArrayHelper.AddItem(Item2)
232 Вызывает ArrayHelper.AddItem(Item3)
233 Вызывает ArrayHelper.AddItem(Item3)
235 Вызывает ArrayHelper.AddItem(Item4)
237 Вызывает Tester.TestEqual(TEXT("Count after pre-filling the TArrayAttributeHelper"), ArrayHelper.GetCount(), 6)
241 Объявляет — UE::Interchange::TSetAttributeHelper<T> SetHelper;
242 Вызывает SetHelper.Initialize(TestStorage, BaseKeyName)
244 Вызывает Tester.TestEqual(TEXT("Count after Initializing with duplicated items"), SetHelper.GetCount(), 4)
245 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item1))
246 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item2))
247 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item3))
248 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item4))
253 Объявляет — FAttributeKey KeyToRemove = UE::Interchange::BuildArrayKeyFromIndex(BaseKeyName, 2);
254 Вызывает Tester.TestEqual(TEXT("Verify the key is properly removed from storage"), TestStorage->UnregisterAttribute(KeyToRemove), EAttributeStorageResult::Operation_Success)
256 Объявляет — UE::Interchange::TSetAttributeHelper<T> SetHelper;
257 Вызывает SetHelper.Initialize(TestStorage, BaseKeyName)
259 Вызывает Tester.TestEqual(TEXT("Count after Initializing with corrupted items"), SetHelper.GetCount(), 3)
260 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item1))
261 Вызывает Tester.TestFalse(TEXT(""), SetHelper.HasItem(Item2))
262 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item3))
263 Вызывает Tester.TestTrue(TEXT(""), SetHelper.HasItem(Item4))
```

<a id="sym-1447130"></a>

## FSetAttributeHelperTests::RunTest

Source/Runtime/Interchange/Core/Private/Tests/SetAttributeHelperTests.cpp, строка 269 · function

```
bool FSetAttributeHelperTests::RunTest(const FString & Parameters)
```

AST · строки 269–279

```
271 Объявляет — using namespace UE::SetAttributeHelperTests::Private;
273 Вызывает RunTestInternal<FString>(*this, "Foo", "Bar", "Baz", "Qux")
274 Вызывает RunTestInternal<int32>(*this, 111, 2222, 33333, 444444)
275 Вызывает RunTestInternal<double>(*this, 111.111, 2222.222, 33333.333, 444444.44)
276 Вызывает RunTestInternal<float>(*this, 111.111f, 2222.222f, 33333.333f, 444444.44f)
278 Возвращает true
```

<a id="sym-1447131"></a>

## FAttributeStorageTest::RunTest

Source/Runtime/Interchange/Core/Private/Tests/StorageTest.cpp, строка 60 · function

```
bool FAttributeStorageTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 60–914

```
62 Объявляет — using namespace UE::Interchange;
64 Объявляет — FString KeyPrefix = "TestKey";
65 Объявляет — int32 KeySuffixCounter = 1;
66 Объявляет — auto CreateUniqueKey = [&KeyPrefix, &KeySuffixCounter]()->UE::Interchange::FAttributeKey { check(IsInGameThread()); FString KeyFinal = KeyPrefix + TEXT("_") + FString::FromInt(KeySuffixCounter++); const UE::Interchange::FAttributeKey UniqueKeyRet = UE::Interchange::FAttributeKey(KeyFinal); return UniqueKeyRet; };
74 Объявляет — FAttributeStorage TestStorage = FAttributeStorage();
76 Объявляет — FRandomStream RandomStream(564389);
77 Объявляет — const UE::Interchange::FAttributeKey TestInt32KeyName = CreateUniqueKey();
78 Объявляет — const UE::Interchange::FAttributeKey BigArrayKey = CreateUniqueKey();
79 Объявляет — const int32 NegativeValueRef = -1;
80 Объявляет — const int32 OverrideValueRef = 3327;
81 Объявляет — const UE::Interchange::FAttributeKey RandomStreamKey = CreateUniqueKey();
82 Объявляет — int32 TestStoredSeed = 0;
83 Объявляет — const int32 RandHelperUInt8 = 255;
85 Фрагмент с неоднозначным синтаксисом — ADD_ATTRIBUTE_STORAGE(bool, false)
85 Операция — ;
86 Фрагмент с неоднозначным синтаксисом — ADD_ATTRIBUTE_STORAGE(bool, true)
86 Операция — ;
87 Вызывает ADD_ATTRIBUTE_STORAGE(FColor, FColor(0xdf,0xcf, 0x00))
88 Вызывает ADD_ATTRIBUTE_STORAGE(FDateTime, FDateTime(2022,01,25,10, 24))
89 Фрагмент с неоднозначным синтаксисом — ADD_ATTRIBUTE_STORAGE(double, 0.1234567890123456789); ADD_ATTRIBUTE_STORAGE(float, 0.1234567f); ADD_ATTRIBUTE_STORAGE(FGuid, FGuid(0xA4F0E4CD, 0xF97C4375, 0x9C25C211, 0xFD17B8BF)); ADD_ATTRIBUTE_STORAGE(int8, -0x7f); ADD_ATTRIBUTE_STORAGE(int8, 0x7f); ADD_ATTRIBUTE_STORAGE(int16, -0x75cc); ADD_ATTRIBUTE_STORAGE(int16, 0x7fcc); ADD_ATTRIBUTE_STORAGE(int32, -0x75ccabcd); ADD_ATTRIBUTE_STORAGE(int32, 0x7fccabcd); ADD_ATTRIBUTE_STORAGE(int64, -0x75ccabcd12345678); ADD_ATTRIBUTE_STORAGE(int64, 0x7fccabcd12345678); ADD_ATTRIBUTE_STORAGE(FIntRect, FIntRect(-1,-2, 1, 2)); ADD_ATTRIBUTE_STORAGE(FLinearColor, FLinearColor(0.59f, 0.49f, 0.0f)); ADD_ATTRIBUTE_STORAGE(FName, FName("Testing FName storage")); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(FRandomStream, FRandomStream(34)) FRandomStream StoredValue; TestStorage.GetAttributeHandle<FRandomStream>(Key).Get(StoredValue); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve FRandomStream attribute"), StoredValue.ToString(), RefValue.ToString()); } ADD_ATTRIBUTE_STORAGE(FString, FString("Testing FString storage")); ADD_ATTRIBUTE_STORAGE(FString, FString()); ADD_ATTRIBUTE_STORAGE(FString, FString("A")); ADD_ATTRIBUTE_STORAGE(FTimespan, FTimespan(10, 44, 38)); ADD_ATTRIBUTE_STORAGE(FTwoVectors, FTwoVectors(FVector(150.0, -203.0, 4500.7), FVector(1.0, 1.0, 1.0))); ADD_ATTRIBUTE_STORAGE(uint8, 0x85); ADD_ATTRIBUTE_STORAGE(uint8, 0x7f); ADD_ATTRIBUTE_STORAGE(uint16, 0x85cc); ADD_ATTRIBUTE_STORAGE(uint16, 0x7fcc); ADD_ATTRIBUTE_STORAGE(uint32, 0x85ccabcd); ADD_ATTRIBUTE_STORAGE(uint32, 0x7fccabcd); ADD_ATTRIBUTE_STORAGE(uint64, 0x85ccabcd12345678); ADD_ATTRIBUTE_STORAGE(uint64, 0x7fccabcd12345678); ADD_ATTRIBUTE_STORAGE(FIntPoint, FIntPoint(1, 4)); ADD_ATTRIBUTE_STORAGE(FIntVector, FIntVector(1, 4, 3)); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(FVector2DHalf, FVector2DHalf(150.0, -203.0)) FVector2DHalf StoredValue; TestStorage.GetAttributeHandle<FVector2DHalf>(Key).Get(StoredValue); if (TestEqual(TEXT("`AttributeStorage` must handle add and retrieve FVector2DHalf attribute"), StoredValue.X, RefValue.X)) { TestEqual(TEXT("`AttributeStorage` must handle add and retrieve FVector2DHalf attribute"), StoredValue.Y, RefValue.Y); } } ADD_ATTRIBUTE_STORAGE(FFloat16, FFloat16(0.1234567f)); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(FOrientedBox, FOrientedBox()) FOrientedBox StoredValue; TestStorage.GetAttributeHandle<FOrientedBox>(Key).Get(StoredValue); if (!StoredValue.AxisX.Equals(RefValue.AxisX) || !StoredValue.AxisY.Equals(RefValue.AxisY) || !StoredValue.AxisZ.Equals(RefValue.AxisZ) || !FMath::IsNearlyEqual(StoredValue.ExtentX, RefValue.ExtentX) || !FMath::IsNearlyEqual(StoredValue.ExtentY, RefValue.ExtentY) || !FMath::IsNearlyEqual(StoredValue.ExtentZ, RefValue.ExtentZ) || !StoredValue.Center.Equals(RefValue.Center)) { AddError(FString("`AttributeStorage` must handle adding FOrientedBox attribute")); } } ADD_ATTRIBUTE_STORAGE(FFrameNumber, FFrameNumber(30)); ADD_ATTRIBUTE_STORAGE(FFrameRate, FFrameRate(1,60)); ADD_ATTRIBUTE_STORAGE(FFrameTime, FFrameTime(29,0.5f)); ADD_ATTRIBUTE_STORAGE(FSoftObjectPath, FSoftObjectPath(UClass::StaticClass())); ADD_ATTRIBUTE_STORAGE(FMatrix44f, FMatrix44f(FTransform3f(FRotator3f(25.0f, 2.0f, 3.14159f), FVector3f(150.0f, -203.0f, 4500.7f), FVector3f(1.0f, 1.0f, 1.0f)).ToMatrixWithScale())); ADD_ATTRIBUTE_STORAGE(FMatrix44d, FMatrix44d(FTransform3d(FRotator3d(25.0, 2.0, 3.14159), FVector3d(150.0, -203.0, 4500.7), FVector3d(1.0, 1.0, 1.0)).ToMatrixWithScale())); ADD_ATTRIBUTE_STORAGE(FPlane4f, FPlane4f(FVector3f(1.0f, 1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f))); ADD_ATTRIBUTE_STORAGE(FPlane4d, FPlane4d(FVector3d(1.0, 1.0, 0), FVector3d(0, 0, 1.0))); ADD_ATTRIBUTE_STORAGE(FQuat4f, FQuat4f(1.0f, 1.0f, 0.0f, 1.0f)); ADD_ATTRIBUTE_STORAGE(FQuat4d, FQuat4d(1.0, 1.0, 0, 1.0)); ADD_ATTRIBUTE_STORAGE(FRotator3f, FRotator3f(25.0f, 2.0f, 3.14159f)); ADD_ATTRIBUTE_STORAGE(FRotator3d, FRotator3d(25.0, 2.0, 3.14159)); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(FTransform3f, FTransform3f(FRotator3f(25.0f, 2.0f, 3.14159f), FVector3f(150.0f, -203.0f, 4500.7f), FVector3f(1.0f, 1.0f, 1.0f))) FTransform3f StoredValue; TestStorage.GetAttributeHandle<FTransform3f>(Key).Get(StoredValue); if (!StoredValue.Equals(RefValue)) { AddError(FString("`AttributeStorage` must handle adding FTransform3f attribute")); } } { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(FTransform3d, FTransform3d(FRotator3d(25.0, 2.0, 3.14159), FVector3d(150.0, -203.0, 4500.7), FVector3d(1.0, 1.0, 1.0))) FTransform3d StoredValue; TestStorage.GetAttributeHandle<FTransform>(Key).Get(StoredValue); if (!StoredValue.Equals(RefValue)) { AddError(FString("`AttributeStorage` must handle adding FTransform3d attribute")); } } ADD_ATTRIBUTE_STORAGE(FVector3f, FVector3f(150.0f, -203.0f, 4500.7f)); ADD_ATTRIBUTE_STORAGE(FVector3d, FVector3d(150.0, -203.0, 4500.7)); ADD_ATTRIBUTE_STORAGE(FVector2f, FVector2f(150.0f, -203.0f)); ADD_ATTRIBUTE_STORAGE(FVector4f, FVector4f(150.0f, -203.0f, 4500.7f, 2.0f)); ADD_ATTRIBUTE_STORAGE(FVector4d, FVector4d(150.0, -203.0, 4500.7, 2.0)); ADD_ATTRIBUTE_STORAGE(FBox2f, FBox2f(FVector2f(-1.0f), FVector2f(1.0f))); ADD_ATTRIBUTE_STORAGE(FBox2D, FBox2D(FVector2D(-1.0), FVector2D(1.0))); ADD_ATTRIBUTE_STORAGE(FBox3f, FBox3f(FVector3f(-1.0f), FVector3f(1.0f))); ADD_ATTRIBUTE_STORAGE(FBox3d, FBox3d(FVector3d(-1.0), FVector3d(1.0))); ADD_ATTRIBUTE_STORAGE(FBoxSphereBounds3f, FBoxSphereBounds3f(FVector3f(0.0f), FVector3f(2.0f), 2.2f)); ADD_ATTRIBUTE_STORAGE(FBoxSphereBounds3d, FBoxSphereBounds3d(FVector3d(0.0), FVector3d(2.0), 2.2)); { FSphere3f RefValue; RefValue.Center = FVector3f(2.0f); RefValue.W = 2.2f; UE::Interchange::FAttributeKey Key = CreateUniqueKey(); if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(Key, RefValue))) { AddError(FString("`AttributeStorage` must handle adding FSphere3f attribute")); } FSphere3f StoredValue; TestStorage.GetAttributeHandle<FSphere3f>(Key).Get(StoredValue); if (!StoredValue.Equals(RefValue)) { AddError(FString("`AttributeStorage` must handle adding FSphere3f attribute")); } } { FSphere3d RefValue; RefValue.Center = FVector3d(2.0); RefValue.W = 2.2; UE::Interchange::FAttributeKey Key = CreateUniqueKey(); if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(Key, RefValue))) { AddError(FString("`AttributeStorage` must handle adding FSphere3d attribute")); } FSphere3d StoredValue; TestStorage.GetAttributeHandle<FSphere3d>(Key).Get(StoredValue); if (!StoredValue.Equals(RefValue)) { AddError(FString("`AttributeStorage` must handle adding FSphere attribute")); } } //Test Adding/Reading uint8 attribute with different value { ADD_ATTRIBUTE_STORAGE(uint8, 0); ADD_ATTRIBUTE_STORAGE(uint8, 43); } //Test Adding/Reading int32 attribute with a negative value { if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(TestInt32KeyName, NegativeValueRef))) { AddError(FString("`AttributeStorage` must handle adding int32 attribute")); } int32 StoredValue = 0; TestStorage.GetAttributeHandle<int32>(TestInt32KeyName).Get(StoredValue); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve int32 attribute"), StoredValue, NegativeValueRef); } //Adding many FVector for (int32 AddedIndex = 0; AddedIndex < 2; ++AddedIndex) { const FVector ValueRef = RandomStream.VRand(); ADD_ATTRIBUTE_STORAGE(FVector, ValueRef); } //Adding FName { const FName ValueRef = "The magic carpet ride!"; ADD_ATTRIBUTE_STORAGE(FName, ValueRef); } //Adding FSoftObjectPath { const FSoftObjectPath ValueRef(UClass::StaticClass()); ADD_ATTRIBUTE_STORAGE(FSoftObjectPath, ValueRef); } //Adding one big TArray64<uint8> outside of the Hash { TArray64<uint8> ValueRef; uint64 ArrayNum = 500; ValueRef.Reserve(ArrayNum); for (uint64 ArrayIndex = 0; ArrayIndex < ArrayNum; ++ArrayIndex) { ValueRef.Add(static_cast<uint8>(RandomStream.RandHelper(RandHelperUInt8))); } if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(BigArrayKey, ValueRef, EAttributeProperty::NoHash))) { AddError(FString("`AttributeStorage` must handle adding TArray<uint8> attribute")); } TArray64<uint8> StoredValue; TestStorage.GetAttributeHandle<TArray64<uint8> >(BigArrayKey).Get(StoredValue); int32 TestArrayIndex = RandomStream.RandHelper(ArrayNum - 1); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray64<uint8> attribute"), StoredValue[TestArrayIndex], ValueRef[TestArrayIndex]); } //Adding many TArray<uint8> for (int32 AddedIndex = 0; AddedIndex < 5; ++AddedIndex) { TArray<uint8> ValueRef; int32 ArrayNum = 2 * (AddedIndex + 1); for (int32 ArrayIndex = 0; ArrayIndex < ArrayNum; ++ArrayIndex) { ValueRef.Add(static_cast<uint8>(RandomStream.RandHelper(RandHelperUInt8))); } UE::Interchange::FAttributeKey Key = CreateUniqueKey(); if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(Key, ValueRef))) { AddError(FString("`AttributeStorage` must handle adding TArray<uint8> attribute")); break; } TArray<uint8> StoredValue; TestStorage.GetAttributeHandle<TArray<uint8> >(Key).Get(StoredValue); int32 TestArrayIndex = RandomStream.RandHelper(ArrayNum-1); if (!TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<uint8> attribute"), StoredValue[TestArrayIndex], ValueRef[TestArrayIndex])) { break; } } //Store a FString { const FString ValueRef = "The quick brown fox jumped over the lazy dogs"; ADD_ATTRIBUTE_STORAGE(FString, ValueRef); } //Store the random stream { if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(RandomStreamKey, RandomStream))) { AddError(FString("`AttributeStorage` must handle adding FRandomStream attribute")); } FRandomStream StoredRandomStream; TestStorage.GetAttributeHandle<FRandomStream>(RandomStreamKey).Get(StoredRandomStream); //Equal random stream should give the same result when asking fraction TestStoredSeed = RandomStream.RandHelper(RandHelperUInt8); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve FRandomStream attribute"), StoredRandomStream.RandHelper(RandHelperUInt8), TestStoredSeed); } //Store an enum class { enum class EAttributeStorageEnumTest : uint8 { EnumValue0 = 0, EnumValue23 = 23, EnumValue35 = 35, EnumValue255 = 255, }; ADD_ATTRIBUTE_STORAGE(EAttributeStorageEnumTest, EAttributeStorageEnumTest::EnumValue0); ADD_ATTRIBUTE_STORAGE(EAttributeStorageEnumTest, EAttributeStorageEnumTest::EnumValue23); ADD_ATTRIBUTE_STORAGE(EAttributeStorageEnumTest, EAttributeStorageEnumTest::EnumValue35); ADD_ATTRIBUTE_STORAGE(EAttributeStorageEnumTest, EAttributeStorageEnumTest::EnumValue255); } //Store a TEnumAsByte class { enum EBlueprintEnum : int { Opaque, Masked, Translucent, Additive }; ADD_ATTRIBUTE_STORAGE(TEnumAsByte<EBlueprintEnum>, EBlueprintEnum::Opaque); ADD_ATTRIBUTE_STORAGE(TEnumAsByte<EBlueprintEnum>, EBlueprintEnum::Masked); ADD_ATTRIBUTE_STORAGE(TEnumAsByte<EBlueprintEnum>, EBlueprintEnum::Translucent); ADD_ATTRIBUTE_STORAGE(TEnumAsByte<EBlueprintEnum>, EBlueprintEnum::Additive); using namespace UE::InterchangeStorageTest::Private; ADD_ATTRIBUTE_STORAGE(TEnumAsByte<ETestEnum::Type>, ETestEnum::Perspective); ADD_ATTRIBUTE_STORAGE(TEnumAsByte<ETestEnum::Type>, ETestEnum::Orthographic); } // Store array types { enum class EAttributeStorageEnumTest : uint8 { EnumValue0 = 0, EnumValue23 = 23, EnumValue35 = 35, EnumValue255 = 255, }; enum EBlueprintEnum : int { Opaque, Masked, Translucent, Additive }; using namespace UE::InterchangeStorageTest::Private; ADD_ATTRIBUTE_STORAGE(TArray<bool>, TArray<bool>({true, false, false})); ADD_ATTRIBUTE_STORAGE(TArray<FColor>, TArray<FColor>({FColor::Black, FColor::Green, FColor::Yellow})); ADD_ATTRIBUTE_STORAGE(TArray<FDateTime>, TArray<FDateTime>({FDateTime(), FDateTime(2024, 02, 03), FDateTime(4765417645)})); ADD_ATTRIBUTE_STORAGE(TArray<double>, TArray<double>({0.1234567890123456789, 0.123, -3.5e10})); ADD_ATTRIBUTE_STORAGE(TArray<EAttributeStorageEnumTest>, TArray<EAttributeStorageEnumTest>({EAttributeStorageEnumTest::EnumValue0, EAttributeStorageEnumTest::EnumValue255, EAttributeStorageEnumTest::EnumValue35})); ADD_ATTRIBUTE_STORAGE(TArray<EAttributeStorageEnumTest>, TArray<EAttributeStorageEnumTest>({EAttributeStorageEnumTest::EnumValue0})); ADD_ATTRIBUTE_STORAGE(TArray<EAttributeStorageEnumTest>, TArray<EAttributeStorageEnumTest>({})); ADD_ATTRIBUTE_STORAGE(TArray<EBlueprintEnum>, TArray<EBlueprintEnum>({EBlueprintEnum::Opaque, EBlueprintEnum::Masked, EBlueprintEnum::Translucent})); ADD_ATTRIBUTE_STORAGE(TArray<EBlueprintEnum>, TArray<EBlueprintEnum>({EBlueprintEnum::Opaque, EBlueprintEnum::Masked})); ADD_ATTRIBUTE_STORAGE(TArray<EBlueprintEnum>, TArray<EBlueprintEnum>({})); ADD_ATTRIBUTE_STORAGE(TArray<TEnumAsByte<ETestEnum::Type>>, TArray<TEnumAsByte<ETestEnum::Type>>({ETestEnum::Perspective, ETestEnum::Orthographic})); ADD_ATTRIBUTE_STORAGE(TArray<TEnumAsByte<ETestEnum::Type>>, TArray<TEnumAsByte<ETestEnum::Type>>({ETestEnum::Perspective})); ADD_ATTRIBUTE_STORAGE(TArray<TEnumAsByte<ETestEnum::Type>>, TArray<TEnumAsByte<ETestEnum::Type>>({})); ADD_ATTRIBUTE_STORAGE(TArray<float>, TArray<float>({0.1234567f, 0.1234567f, 0.0f})); ADD_ATTRIBUTE_STORAGE(TArray<FGuid>, TArray<FGuid>({FGuid(0xA4F0E4CD, 0xF97C4375, 0x9C25C211, 0xFD17B8BF), FGuid()})); ADD_ATTRIBUTE_STORAGE(TArray<int8>, TArray<int8>({-0x7f, 65})); ADD_ATTRIBUTE_STORAGE(TArray<int16>, TArray<int16>({-0x75cc, -2})); ADD_ATTRIBUTE_STORAGE(TArray<int32>, TArray<int32>({0x7fccabcd, 655})); ADD_ATTRIBUTE_STORAGE(TArray<int64>, TArray<int64>({0x7fccabcd12345678, 456154})); ADD_ATTRIBUTE_STORAGE(TArray<FIntRect>, TArray<FIntRect>({FIntRect(-1,-2, 1, 2), FIntRect(-1,-2, 1, 2), FIntRect()})); ADD_ATTRIBUTE_STORAGE(TArray<FLinearColor>, TArray<FLinearColor>({FLinearColor(0.59f, 0.49f, 0.0f), FLinearColor::Red})); ADD_ATTRIBUTE_STORAGE(TArray<FName>, TArray<FName>({FName("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"), FName("BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"), NAME_None})); ADD_ATTRIBUTE_STORAGE(TArray<FName>, TArray<FName>({FName("CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC"), NAME_None})); ADD_ATTRIBUTE_STORAGE(TArray<FName>, TArray<FName>({NAME_None})); ADD_ATTRIBUTE_STORAGE(TArray<FName>, TArray<FName>({})); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FRandomStream>, TArray<FRandomStream>({34, 45, 2})); } ADD_ATTRIBUTE_STORAGE(TArray<FString>, TArray<FString>({TEXT("DDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD"), TEXT("EEEEEEEEEEEEEEEEEEEEEEEEEEEE"), FString{}})); ADD_ATTRIBUTE_STORAGE(TArray<FString>, TArray<FString>({TEXT("FFFFFFFFFFFFF")})); ADD_ATTRIBUTE_STORAGE(TArray<FString>, TArray<FString>({TEXT("")})); ADD_ATTRIBUTE_STORAGE(TArray<FString>, TArray<FString>({})); ADD_ATTRIBUTE_STORAGE(TArray<FSoftObjectPath>, TArray<FSoftObjectPath>({(UClass::StaticClass(), UObject::StaticClass())})); ADD_ATTRIBUTE_STORAGE(TArray<FSoftObjectPath>, TArray<FSoftObjectPath>({(UClass::StaticClass(), FSoftObjectPath())})); ADD_ATTRIBUTE_STORAGE(TArray<FSoftObjectPath>, TArray<FSoftObjectPath>({(FSoftObjectPath())})); ADD_ATTRIBUTE_STORAGE(TArray<FSoftObjectPath>, TArray<FSoftObjectPath>({})); ADD_ATTRIBUTE_STORAGE(TArray<FTimespan>, TArray<FTimespan>({FTimespan{10, 44, 38}, FTimespan{47652}})); ADD_ATTRIBUTE_STORAGE(TArray<FTwoVectors>, TArray<FTwoVectors>({ FTwoVectors(FVector(150.0, -203.0, 4500.7), FVector(1.0, 1.0, 1.0)), FTwoVectors(FVector(0.0, 0.0, 4500.7), FVector(1.0, 0.0, 1.0)) })); ADD_ATTRIBUTE_STORAGE(TArray<uint8>, TArray<uint8>({0x85, 0})); ADD_ATTRIBUTE_STORAGE(TArray<uint16>, TArray<uint16>({0x85cc})); ADD_ATTRIBUTE_STORAGE(TArray<uint32>, TArray<uint32>({0x85ccabcd})); ADD_ATTRIBUTE_STORAGE(TArray<uint64>, TArray<uint64>({0x85ccabcd12345678})); ADD_ATTRIBUTE_STORAGE(TArray<FIntPoint>, TArray<FIntPoint>({FIntPoint{1, 4}, FIntPoint{0, 0}})); ADD_ATTRIBUTE_STORAGE(TArray<FIntVector>, TArray<FIntVector>({FIntVector(1, 4, 3), FIntVector()})); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FVector2DHalf>, TArray<FVector2DHalf>({FVector2DHalf(150.0, -203.0)})) TArray<FVector2DHalf> StoredValue; TestStorage.GetAttributeHandle<TArray<FVector2DHalf>>(Key).Get(StoredValue); for (int32 Index = 0; Index < StoredValue.Num(); ++Index) { if (TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FVector2DHalf> attribute"), StoredValue[Index].X, RefValue[Index].X)) { TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FVector2DHalf> attribute"), StoredValue[Index].Y, RefValue[Index].Y); } } } ADD_ATTRIBUTE_STORAGE(TArray<FFloat16>, TArray<FFloat16>({0.12f, 0.0f, -0.2f})); { TArray<FOrientedBox> SourceBoxes{FOrientedBox(), FOrientedBox(), FOrientedBox()}; SourceBoxes[0].Center = RandomStream.VRand(); SourceBoxes[0].AxisX = RandomStream.VRand(); SourceBoxes[0].AxisY = RandomStream.VRand(); SourceBoxes[0].AxisZ = RandomStream.VRand(); SourceBoxes[0].ExtentX = RandomStream.FRand(); SourceBoxes[0].ExtentY = RandomStream.FRand(); SourceBoxes[0].ExtentZ = RandomStream.FRand(); SourceBoxes[1].Center = RandomStream.VRand(); SourceBoxes[1].AxisX = RandomStream.VRand(); SourceBoxes[1].AxisY = RandomStream.VRand(); SourceBoxes[1].AxisZ = RandomStream.VRand(); SourceBoxes[1].ExtentX = RandomStream.FRand(); SourceBoxes[1].ExtentY = RandomStream.FRand(); SourceBoxes[1].ExtentZ = RandomStream.FRand(); ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FOrientedBox>, SourceBoxes) TArray<FOrientedBox> StoredValue; TestStorage.GetAttributeHandle<TArray<FOrientedBox>>(Key).Get(StoredValue); for(int32 Index = 0; Index < StoredValue.Num(); ++Index) { TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].Center, RefValue[Index].Center); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].AxisX, RefValue[Index].AxisX); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].AxisY, RefValue[Index].AxisY); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].AxisZ, RefValue[Index].AxisZ); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].ExtentX, RefValue[Index].ExtentX); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].ExtentY, RefValue[Index].ExtentY); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FOrientedBox> attribute"), StoredValue[Index].ExtentZ, RefValue[Index].ExtentZ); } } ADD_ATTRIBUTE_STORAGE(TArray<FFrameNumber>, TArray<FFrameNumber>({FFrameNumber{30}, FFrameNumber{1}, FFrameNumber{}})); ADD_ATTRIBUTE_STORAGE(TArray<FFrameRate>, TArray<FFrameRate>({FFrameRate(1,60), FFrameRate()})); ADD_ATTRIBUTE_STORAGE(TArray<FFrameTime>, TArray<FFrameTime>({FFrameTime(29,0.5f), FFrameTime()})); ADD_ATTRIBUTE_STORAGE(TArray<FMatrix44f>, TArray<FMatrix44f>({ (FTransform3f(FRotator3f(25.0f, 2.0f, 3.14159f), FVector3f(150.0f, -203.0f, 4500.7f), FVector3f(1.0f, 1.0f, 1.0f)).ToMatrixWithScale()), (FTransform3f(FRotator3f(0.0f, -2.0f, 3.1f), FVector3f(150.0f, 23.0f, 450.7f), FVector3f(2.0f, 2.0f, 2.0f)).ToMatrixWithScale()), FMatrix44f::Identity })); ADD_ATTRIBUTE_STORAGE(TArray<FMatrix44d>, TArray<FMatrix44d>({ (FTransform3d(FRotator3d(25.0f, 2.0f, 3.14159f), FVector3d(150.0f, -203.0f, 4500.7f), FVector3d(1.0f, 1.0f, 1.0f)).ToMatrixWithScale()), (FTransform3d(FRotator3d(0.0f, -2.0f, 5), FVector3d(15.0f, -2.0f, 40.7f), FVector3d(4.0f, 4.0f, 4.0f)).ToMatrixWithScale()), FMatrix44d::Identity })); ADD_ATTRIBUTE_STORAGE(TArray<FPlane4f>, TArray<FPlane4f>({ FPlane4f(FVector3f(1.0f, 1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f)), FPlane4f(FVector3f(-1.0f, -1.0f, 0.0f), FVector3f(1.0f, 0.0f, 1.0f)), FPlane4f(), })); ADD_ATTRIBUTE_STORAGE(TArray<FPlane4d>, TArray<FPlane4d>({ FPlane4d(FVector3d(1.0, 1.0, 0), FVector3d(0, 0, 1.0)), FPlane4d(FVector3d(1.0, -1.0, 0), FVector3d(2.0, 0, 1.0)), FPlane4d(), })); ADD_ATTRIBUTE_STORAGE(TArray<FQuat4f>, TArray<FQuat4f>({FQuat4f(1.0f, 1.0f, 0.0f, 1.0f), FQuat4f(-1.0f, -1.0f, 0.0f, 1.0f), FQuat4f()})); ADD_ATTRIBUTE_STORAGE(TArray<FQuat4d>, TArray<FQuat4d>({FQuat4d(1.0, 1.0, 0, 1.0), FQuat4d(1.0f, 1.0f, 0.0f, 2.0f), FQuat4d::Identity})); ADD_ATTRIBUTE_STORAGE(TArray<FRotator3f>, TArray<FRotator3f>({FRotator3f(25.0f, 2.0f, 3.14159f), FRotator3f(2.0f, 3.0f, -3.14159f), FRotator3f()})); ADD_ATTRIBUTE_STORAGE(TArray<FRotator3d>, TArray<FRotator3d>({FRotator3d(25.0, 2.0, 3.14159), FRotator3d(55.0, -2.0, 6.14159), FRotator3d()})); { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FTransform3f>, TArray<FTransform3f>({ FTransform3f(FRotator3f(25.0f, 2.0f, 3.14159f), FVector3f(150.0f, -203.0f, 4500.7f), FVector3f(1.0f, 1.0f, 1.0f)), FTransform3f(FRotator3f(0.0f, -2.0f, 3.59f), FVector3f(10.0f, 3.0f, 450.7f), FVector3f(2.0f, 2.0f, 2.0f)), FTransform3f::Identity, })); TArray<FTransform3f> StoredValue; TestStorage.GetAttributeHandle<TArray<FTransform3f>>(Key).Get(StoredValue); TestEqual(TEXT("`AttributeStorage` must handle adding TArray<FTransform3f> attribute"), StoredValue.Num(), RefValue.Num()); for (int32 Index = 0; Index < StoredValue.Num(); ++Index) { if (!StoredValue[Index].Equals(RefValue[Index])) { AddError(FString("`AttributeStorage` must handle adding TArray<FTransform3f> attribute")); } } } { ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FTransform3d>, TArray<FTransform3d>({ FTransform3d(FRotator3d(25.0f, 2.0f, 3.14159f), FVector3d(150.0f, -203.0f, 4500.7f), FVector3d(1.0f, 1.0f, 1.0f)), FTransform3d(FRotator3d(0.0f, -2.0f, 3.59f), FVector3d(10.0f, 3.0f, 450.7f), FVector3d(2.0f, 2.0f, 2.0f)), FTransform3d::Identity, })); TArray<FTransform3d> StoredValue; TestStorage.GetAttributeHandle<TArray<FTransform3d>>(Key).Get(StoredValue); TestEqual(TEXT("`AttributeStorage` must handle adding TArray<FTransform3d> attribute"), StoredValue.Num(), RefValue.Num()); for (int32 Index = 0; Index < StoredValue.Num(); ++Index) { if (!StoredValue[Index].Equals(RefValue[Index])) { AddError(FString("`AttributeStorage` must handle adding TArray<FTransform3d> attribute")); } } } ADD_ATTRIBUTE_STORAGE(TArray<FVector2f>, TArray<FVector2f>({FVector2f(150.0f, -203.0f), FVector2f(15065.0f, -03.0f), FVector2f()})); ADD_ATTRIBUTE_STORAGE(TArray<FVector2d>, TArray<FVector2d>({FVector2d(150.0, -203.0), FVector2d(16550.0, 203.0), FVector2d()})); ADD_ATTRIBUTE_STORAGE(TArray<FVector3f>, TArray<FVector3f>({FVector3f(150.0f, -203.0f, 4500.7f), FVector3f()})); ADD_ATTRIBUTE_STORAGE(TArray<FVector3d>, TArray<FVector3d>({FVector3d(150.0, -203.0, 4500.7), FVector3d()})); ADD_ATTRIBUTE_STORAGE(TArray<FVector4f>, TArray<FVector4f>({FVector4f(150.0f, -203.0f, 4500.7f, 2.0f), FVector4f()})); ADD_ATTRIBUTE_STORAGE(TArray<FVector4d>, TArray<FVector4d>({FVector4d(150.0, -203.0, 4500.7, 2.0), FVector4d()})); ADD_ATTRIBUTE_STORAGE(TArray<FBox2f>, TArray<FBox2f>({FBox2f(FVector2f(-1.0f), FVector2f(1.0f)), FBox2f(FVector2f(1.0f), FVector2f(-1.0f))})); ADD_ATTRIBUTE_STORAGE(TArray<FBox2D>, TArray<FBox2D>({FBox2D(FVector2D(-1.0), FVector2D(1.0)), FBox2D(FVector2D(1.0), FVector2D(-1.0))})); ADD_ATTRIBUTE_STORAGE(TArray<FBox3f>, TArray<FBox3f>({FBox3f(FVector3f(-1.0f), FVector3f(1.0f)), FBox3f(FVector3f(1.0f), FVector3f(-1.0f))})); ADD_ATTRIBUTE_STORAGE(TArray<FBox3d>, TArray<FBox3d>({FBox3d(FVector3d(-1.0), FVector3d(1.0)), FBox3d(FVector3d(1.0), FVector3d(-1.0))})); ADD_ATTRIBUTE_STORAGE(TArray<FBoxSphereBounds3f>, TArray<FBoxSphereBounds3f>({FBoxSphereBounds3f(FVector3f(0.0f), FVector3f(2.0f), 2.2f), FBoxSphereBounds3f(FVector3f(-1.0f), FVector3f(-2.0f), 5.2f)})); ADD_ATTRIBUTE_STORAGE(TArray<FBoxSphereBounds3d>, TArray<FBoxSphereBounds3d>({FBoxSphereBounds3d(FVector3d(0.0), FVector3d(2.0), 2.2), FBoxSphereBounds3d(FVector3d(6.0), FVector3d(4.0), 6.2)})); { TArray<FSphere3f> Spheres{FSphere3f(), FSphere3f(), FSphere3f()}; Spheres[0].Center.X = RandomStream.FRand(); Spheres[0].Center.Y = RandomStream.FRand(); Spheres[0].Center.Z = RandomStream.FRand(); Spheres[0].W = RandomStream.FRand(); Spheres[1].Center.X = RandomStream.FRand(); Spheres[1].Center.Y = RandomStream.FRand(); Spheres[1].Center.Z = RandomStream.FRand(); Spheres[1].W = RandomStream.FRand(); ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FSphere3f>, Spheres) TArray<FSphere3f> StoredValue; TestStorage.GetAttributeHandle<TArray<FSphere3f>>(Key).Get(StoredValue); for(int32 Index = 0; Index < StoredValue.Num(); ++Index) { TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FSphere3f> attribute"), StoredValue[Index].Center, RefValue[Index].Center); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FSphere3f> attribute"), StoredValue[Index].W, RefValue[Index].W); } } { TArray<FSphere3d> Spheres{FSphere3d(), FSphere3d(), FSphere3d()}; Spheres[0].Center.X = RandomStream.FRand(); Spheres[0].Center.Y = RandomStream.FRand(); Spheres[0].Center.Z = RandomStream.FRand(); Spheres[0].W = RandomStream.FRand(); Spheres[1].Center.X = RandomStream.FRand(); Spheres[1].Center.Y = RandomStream.FRand(); Spheres[1].Center.Z = RandomStream.FRand(); Spheres[1].W = RandomStream.FRand(); ADD_ATTRIBUTE_STORAGE_NOCOMPARE(TArray<FSphere3d>, Spheres) TArray<FSphere3d> StoredValue; TestStorage.GetAttributeHandle<TArray<FSphere3d>>(Key).Get(StoredValue); for(int32 Index = 0; Index < StoredValue.Num(); ++Index) { TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FSphere3d> attribute"), StoredValue[Index].Center, RefValue[Index].Center); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve TArray<FSphere3d> attribute"), StoredValue[Index].W, RefValue[Index].W); } } } //Get the Hash we will use it later to do some test FGuid HashGuidRef = TestStorage.GetStorageHash(); //Test hashing twice give the same result { FGuid HashGuidTest = TestStorage.GetStorageHash(); if (HashGuidRef != HashGuidTest) { AddError(FString("`AttributeStorage` hash must be deterministic when calculating it twice.")); } } //Removing... { if (!IsAttributeStorageResultSuccess(TestStorage.UnregisterAttribute(TestInt32KeyName))) { AddError(FString("`AttributeStorage` must handle removing attribute")); } //This will kick a defrag of the storage if (!IsAttributeStorageResultSuccess(TestStorage.UnregisterAttribute(BigArrayKey))) { AddError(FString("`AttributeStorage` must handle removing attribute with defrag")); } } //Re-adding the negative integer value { if (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(TestInt32KeyName, NegativeValueRef))) { AddError(FString("`AttributeStorage` must handle adding int32 attribute")); } int32 StoredValue = 0; TestStorage.GetAttributeHandle<int32>(TestInt32KeyName).Get(StoredValue); TestEqual(TEXT("`AttributeStorage` must handle add and retrieve int32 attribute"), StoredValue, NegativeValueRef); } //Test hash must be deterministic even if the order of attributes have change { FGuid HashGuidTest = TestStorage.GetStorageHash(); if (HashGuidRef != HashGuidTest) { AddError(FString("`AttributeStorage` hash must be deterministic even if the attributes order differ.")); } } //Get the random stream after the defrag and re-adding { FRandomStream StoredRandomStream; TestStorage.GetAttributeHandle<FRandomStream>(RandomStreamKey).Get(StoredRandomStream); //Equal random stream should give the same result when asking fraction TestEqual(TEXT(
651 Операция — "`AttributeStorage` must handle add and retrieve FRandomStream attribute"), StoredRandomStream.RandHelper(RandHelperUInt8), TestStoredSeed
```

<a id="sym-1447132"></a>

## FAttributeStorageTest::RunTest::__anon34f874b90102

Source/Runtime/Interchange/Core/Private/Tests/StorageTest.cpp, строка 67 · function

```
UE::Interchange::FAttributeKey FAttributeStorageTest::RunTest::__anon34f874b90102()
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [&KeyPrefix, &KeySuffixCounter]
68 Вызывает check(IsInGameThread())
69 Объявляет — FString KeyFinal = KeyPrefix + TEXT("_") + FString::FromInt(KeySuffixCounter++);
70 Объявляет — const UE::Interchange::FAttributeKey UniqueKeyRet = UE::Interchange::FAttributeKey(KeyFinal);
71 Возвращает UniqueKeyRet
```

<a id="sym-1447133"></a>

## FAttributeStorageTest::RunTest::__anon34f874b90202

Source/Runtime/Interchange/Core/Private/Tests/StorageTest.cpp, строка 687 · function

```
FAttributeStorageTest::RunTest::__anon34f874b90202(const int32 BatchIndex)
```

Лямбда AST · строки 687–707

```
686 Захват лямбды — [&TestStorage, &RandomStreamHandle, &BatchSize, &Keys, &CreateUniqueKey, &ThreadError]
689 Объявляет — FRandomStream RandomStream;
690 Вызывает RandomStreamHandle.Get(RandomStream)
691 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < BatchSize; ++AttributeIndex)
693   Объявляет — const uint64 RealIndex = (BatchIndex * BatchSize) + AttributeIndex;
694   Объявляет — const FVector ValueRef = RandomStream.VRand();
695   Если (!IsAttributeStorageResultSuccess(TestStorage.RegisterAttribute(Keys[RealIndex], ValueRef)))
697     Записывает в ThreadError значение true
698     Переходит к следующей итерации — continue;
700   Объявляет — FVector StoredValue(0);
701   Вызывает TestStorage.GetAttributeHandle<FVector>(Keys[RealIndex]).Get(StoredValue)
702   Если (StoredValue.X != ValueRef.X)
704     Записывает в ThreadError значение true
```

<a id="sym-1447134"></a>

## FAttributeStorageTest::RunTest::__anon34f874b90302

Source/Runtime/Interchange/Core/Private/Tests/StorageTest.cpp, строка 720 · function

```
FAttributeStorageTest::RunTest::__anon34f874b90302(int32 BatchIndex)
```

Лямбда AST · строки 720–729

```
719 Захват лямбды — [&TestStorage, &BatchSize, &Keys, &ThreadError]
721 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < BatchSize; ++AttributeIndex)
723   Объявляет — const uint64 RealIndex = BatchIndex * BatchSize + AttributeIndex;
724   Если (!IsAttributeStorageResultSuccess(TestStorage.UnregisterAttribute(Keys[RealIndex])))
726     Записывает в ThreadError значение true
```

<a id="sym-1447135"></a>

## UE::Interchange::StringifyArrayAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 62 · function

```
FString UE::Interchange::StringifyArrayAttribute(const T & Array)
```

AST · строки 62–74

```
64 Операция — static_assert(TIsTArray<T>::Value);
66 Объявляет — FString Result = "[";
67 Перебор — for (const auto& Element : Array)
69   Обновляет Result операцией += с TAttributeTypeTraitsInternal<typename T::ElementType>::ToString(Element) + TEXT(", ")
71 Вызывает Result.RemoveFromEnd(TEXT(", "))
72 Обновляет Result операцией += с TEXT("]")
73 Возвращает Result
```

<a id="sym-1447136"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 79 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 79–79

```
79 Возвращает EAttributeTypes::Bool
```

<a id="sym-1447137"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 80 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const bool & Value)
```

AST · строки 80–80

```
80 Возвращает Value ? TEXT("true") : TEXT("false")
```

<a id="sym-1447138"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 86 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 86–86

```
86 Возвращает EAttributeTypes::Color
```

<a id="sym-1447139"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 87 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FColor & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает Value.ToString()
```

<a id="sym-1447140"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 93 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 93–93

```
93 Возвращает EAttributeTypes::DateTime
```

<a id="sym-1447141"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 94 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FDateTime & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Value.ToString()
```

<a id="sym-1447142"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 100 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 100–100

```
100 Возвращает EAttributeTypes::Double
```

<a id="sym-1447143"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 101 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const double & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает LexToString(Value)
```

<a id="sym-1447144"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 107 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 107–107

```
107 Возвращает EAttributeTypes::Float
```

<a id="sym-1447145"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 108 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const float & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает LexToString(Value)
```

<a id="sym-1447146"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 114 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 114–114

```
114 Возвращает EAttributeTypes::Guid
```

<a id="sym-1447147"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 115 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FGuid & Value)
```

Возвращает результат Value.ToString с аргументами EGuidFormats::DigitsLower. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Value.ToString(EGuidFormats::DigitsLower)
```

<a id="sym-1447148"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 121 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 121–121

```
121 Возвращает EAttributeTypes::Int8
```

<a id="sym-1447149"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 122 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const int8 & Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает FString::FromInt(Value)
```

<a id="sym-1447150"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 128 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 128–128

```
128 Возвращает EAttributeTypes::Int16
```

<a id="sym-1447151"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 129 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const int16 & Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает FString::FromInt(Value)
```

<a id="sym-1447152"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 135 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 135–135

```
135 Возвращает EAttributeTypes::Int32
```

<a id="sym-1447153"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 136 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const int32 & Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает FString::FromInt(Value)
```

<a id="sym-1447154"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 142 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 142–142

```
142 Возвращает EAttributeTypes::Int64
```

<a id="sym-1447155"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 143 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const int64 & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает LexToString(Value)
```

<a id="sym-1447156"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 149 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 149–149

```
149 Возвращает EAttributeTypes::IntRect
```

<a id="sym-1447157"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 150 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FIntRect & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает Value.ToString()
```

<a id="sym-1447158"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 156 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 156–156

```
156 Возвращает EAttributeTypes::LinearColor
```

<a id="sym-1447159"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 157 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FLinearColor & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает Value.ToString()
```

<a id="sym-1447160"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 163 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 163–163

```
163 Возвращает EAttributeTypes::Name
```

<a id="sym-1447161"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 164 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FName & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Value.ToString()
```

<a id="sym-1447162"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 170 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 170–170

```
170 Возвращает EAttributeTypes::RandomStream
```

<a id="sym-1447163"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 171 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FRandomStream & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Value.ToString()
```

<a id="sym-1447164"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 177 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 177–177

```
177 Возвращает EAttributeTypes::String
```

<a id="sym-1447165"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 178 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FString & Value)
```

AST · строки 178–178

```
178 Возвращает Value
```

<a id="sym-1447166"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 184 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 184–184

```
184 Возвращает EAttributeTypes::Timespan
```

<a id="sym-1447167"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 185 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FTimespan & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает Value.ToString()
```

<a id="sym-1447168"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 191 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 191–191

```
191 Возвращает EAttributeTypes::TwoVectors
```

<a id="sym-1447169"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 192 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FTwoVectors & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает Value.ToString()
```

<a id="sym-1447170"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 198 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 198–198

```
198 Возвращает EAttributeTypes::UInt8
```

<a id="sym-1447171"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 199 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const uint8 & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает LexToString(Value)
```

<a id="sym-1447172"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 205 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 205–205

```
205 Возвращает EAttributeTypes::UInt16
```

<a id="sym-1447173"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 206 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const uint16 & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает LexToString(Value)
```

<a id="sym-1447174"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 212 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 212–212

```
212 Возвращает EAttributeTypes::UInt32
```

<a id="sym-1447175"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 213 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const uint32 & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает LexToString(Value)
```

<a id="sym-1447176"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 219 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 219–219

```
219 Возвращает EAttributeTypes::UInt64
```

<a id="sym-1447177"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 220 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const uint64 & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает LexToString(Value)
```

<a id="sym-1447178"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 226 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 226–226

```
226 Возвращает EAttributeTypes::Vector2d
```

<a id="sym-1447179"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 227 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector2D & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает Value.ToString()
```

<a id="sym-1447180"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 233 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 233–233

```
233 Возвращает EAttributeTypes::IntPoint
```

<a id="sym-1447181"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 234 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FIntPoint & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает Value.ToString()
```

<a id="sym-1447182"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 240 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 240–240

```
240 Возвращает EAttributeTypes::IntVector
```

<a id="sym-1447183"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 241 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FIntVector & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает Value.ToString()
```

<a id="sym-1447184"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 247 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 247–247

```
247 Возвращает EAttributeTypes::Vector2DHalf
```

<a id="sym-1447185"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 248 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector2DHalf & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает Value.ToString()
```

<a id="sym-1447186"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 254 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 254–254

```
254 Возвращает EAttributeTypes::Float16
```

<a id="sym-1447187"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 255 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FFloat16 & Value)
```

AST · строки 255–255

```
255 Возвращает LexToString(Value.GetFloat())
```

<a id="sym-1447188"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 261 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 261–261

```
261 Возвращает EAttributeTypes::OrientedBox
```

<a id="sym-1447189"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 262 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FOrientedBox & Value)
```

AST · строки 262–282

```
264 Возвращает FString::Printf( TEXT("Center= %f, %f, %f | AxisX= %f, %f, %f | AxisY= %f, %f, %f | AxisZ= %f, %f, %f | Extents= %f, %f, %f"), Value.Center.X, Value.Center.Y, Value.Center.Z, Value.AxisX.X, Value.AxisX.Y, Value.AxisX.Z, Value.AxisY.X, Value.AxisY.Y, Value.AxisY.Z, Value.AxisZ.X, Value.AxisZ.Y, Value.AxisZ.Z, Value.ExtentX, Value.ExtentY, Value.ExtentZ )
```

<a id="sym-1447190"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 288 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 288–288

```
288 Возвращает EAttributeTypes::FrameNumber
```

<a id="sym-1447191"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 289 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FFrameNumber & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает LexToString(Value)
```

<a id="sym-1447192"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 295 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 295–295

```
295 Возвращает EAttributeTypes::FrameRate
```

<a id="sym-1447193"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 296 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FFrameRate & Value)
```

AST · строки 296–296

```
296 Возвращает Value.ToPrettyText().ToString()
```

<a id="sym-1447194"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 302 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 302–302

```
302 Возвращает EAttributeTypes::FrameTime
```

<a id="sym-1447195"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 303 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FFrameTime & Value)
```

AST · строки 303–303

```
303 Возвращает LexToString(Value.AsDecimal())
```

<a id="sym-1447196"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 309 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 309–309

```
309 Возвращает EAttributeTypes::SoftObjectPath
```

<a id="sym-1447197"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 310 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FSoftObjectPath & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает Value.ToString()
```

<a id="sym-1447198"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 316 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 316–316

```
316 Возвращает EAttributeTypes::Matrix44f
```

<a id="sym-1447199"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 317 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FMatrix44f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает Value.ToString()
```

<a id="sym-1447200"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 323 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 323–323

```
323 Возвращает EAttributeTypes::Matrix44d
```

<a id="sym-1447201"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 324 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FMatrix44d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает Value.ToString()
```

<a id="sym-1447202"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 330 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 330–330

```
330 Возвращает EAttributeTypes::Plane4f
```

<a id="sym-1447203"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 331 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FPlane4f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает Value.ToString()
```

<a id="sym-1447204"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 337 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 337–337

```
337 Возвращает EAttributeTypes::Plane4d
```

<a id="sym-1447205"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 338 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FPlane4d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает Value.ToString()
```

<a id="sym-1447206"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 344 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 344–344

```
344 Возвращает EAttributeTypes::Quat4f
```

<a id="sym-1447207"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 345 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FQuat4f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает Value.ToString()
```

<a id="sym-1447208"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 351 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 351–351

```
351 Возвращает EAttributeTypes::Quat4d
```

<a id="sym-1447209"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 352 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FQuat4d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает Value.ToString()
```

<a id="sym-1447210"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 358 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 358–358

```
358 Возвращает EAttributeTypes::Rotator3f
```

<a id="sym-1447211"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 359 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FRotator3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает Value.ToString()
```

<a id="sym-1447212"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 365 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 365–365

```
365 Возвращает EAttributeTypes::Rotator3d
```

<a id="sym-1447213"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 366 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FRotator3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает Value.ToString()
```

<a id="sym-1447214"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 372 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 372–372

```
372 Возвращает EAttributeTypes::Transform3f
```

<a id="sym-1447215"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 373 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FTransform3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает Value.ToString()
```

<a id="sym-1447216"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 379 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 379–379

```
379 Возвращает EAttributeTypes::Transform3d
```

<a id="sym-1447217"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 380 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FTransform3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает Value.ToString()
```

<a id="sym-1447218"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 386 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 386–386

```
386 Возвращает EAttributeTypes::Vector3f
```

<a id="sym-1447219"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 387 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает Value.ToString()
```

<a id="sym-1447220"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 393 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 393–393

```
393 Возвращает EAttributeTypes::Vector3d
```

<a id="sym-1447221"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 394 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает Value.ToString()
```

<a id="sym-1447222"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 400 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 400–400

```
400 Возвращает EAttributeTypes::Vector2f
```

<a id="sym-1447223"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 401 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector2f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает Value.ToString()
```

<a id="sym-1447224"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 407 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 407–407

```
407 Возвращает EAttributeTypes::Vector4f
```

<a id="sym-1447225"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 408 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector4f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает Value.ToString()
```

<a id="sym-1447226"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 414 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 414–414

```
414 Возвращает EAttributeTypes::Vector4d
```

<a id="sym-1447227"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 415 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FVector4d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает Value.ToString()
```

<a id="sym-1447228"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 421 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 421–421

```
421 Возвращает EAttributeTypes::Box2f
```

<a id="sym-1447229"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 422 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBox2f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает Value.ToString()
```

<a id="sym-1447230"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 428 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 428–428

```
428 Возвращает EAttributeTypes::Box2D
```

<a id="sym-1447231"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 429 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBox2D & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–429

```
429 Возвращает Value.ToString()
```

<a id="sym-1447232"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 435 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 435–435

```
435 Возвращает EAttributeTypes::Box3f
```

<a id="sym-1447233"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 436 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBox3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает Value.ToString()
```

<a id="sym-1447234"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 442 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 442–442

```
442 Возвращает EAttributeTypes::Box3d
```

<a id="sym-1447235"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 443 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBox3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает Value.ToString()
```

<a id="sym-1447236"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 449 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 449–449

```
449 Возвращает EAttributeTypes::BoxSphereBounds3f
```

<a id="sym-1447237"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 450 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBoxSphereBounds3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает Value.ToString()
```

<a id="sym-1447238"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 456 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 456–456

```
456 Возвращает EAttributeTypes::BoxSphereBounds3d
```

<a id="sym-1447239"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 457 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FBoxSphereBounds3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает Value.ToString()
```

<a id="sym-1447240"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 463 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 463–463

```
463 Возвращает EAttributeTypes::Sphere3f
```

<a id="sym-1447241"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 464 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FSphere3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает Value.ToString()
```

<a id="sym-1447242"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 470 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 470–470

```
470 Возвращает EAttributeTypes::Sphere3d
```

<a id="sym-1447243"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 471 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FSphere3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает Value.ToString()
```

<a id="sym-1447244"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 477 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 477–477

```
477 Возвращает EAttributeTypes::BoolArray
```

<a id="sym-1447245"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 478 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<bool> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447246"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 484 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 484–484

```
484 Возвращает EAttributeTypes::ColorArray
```

<a id="sym-1447247"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 485 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FColor> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–485

```
485 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447248"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 491 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 491–491

```
491 Возвращает EAttributeTypes::DateTimeArray
```

<a id="sym-1447249"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 492 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FDateTime> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447250"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 498 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 498–498

```
498 Возвращает EAttributeTypes::DoubleArray
```

<a id="sym-1447251"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 499 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<double> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447252"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 505 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 505–505

```
505 Возвращает EAttributeTypes::FloatArray
```

<a id="sym-1447253"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 506 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<float> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–506

```
506 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447254"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 512 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 512–512

```
512 Возвращает EAttributeTypes::GuidArray
```

<a id="sym-1447255"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 513 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FGuid> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–513

```
513 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447256"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 519 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 519–519

```
519 Возвращает EAttributeTypes::Int8Array
```

<a id="sym-1447257"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 520 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<int8> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–520

```
520 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447258"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 526 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 526–526

```
526 Возвращает EAttributeTypes::Int16Array
```

<a id="sym-1447259"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 527 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<int16> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447260"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 533 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 533–533

```
533 Возвращает EAttributeTypes::Int32Array
```

<a id="sym-1447261"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 534 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<int32> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447262"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 540 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 540–540

```
540 Возвращает EAttributeTypes::Int64Array
```

<a id="sym-1447263"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 541 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<int64> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447264"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 547 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 547–547

```
547 Возвращает EAttributeTypes::IntRectArray
```

<a id="sym-1447265"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 548 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FIntRect> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447266"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 554 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 554–554

```
554 Возвращает EAttributeTypes::LinearColorArray
```

<a id="sym-1447267"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 555 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FLinearColor> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–555

```
555 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447268"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 561 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 561–561

```
561 Возвращает EAttributeTypes::NameArray
```

<a id="sym-1447269"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 562 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FName> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447270"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 568 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 568–568

```
568 Возвращает EAttributeTypes::RandomStreamArray
```

<a id="sym-1447271"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 569 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FRandomStream> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447272"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 575 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 575–575

```
575 Возвращает EAttributeTypes::StringArray
```

<a id="sym-1447273"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 576 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FString> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447274"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 582 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 582–582

```
582 Возвращает EAttributeTypes::TimespanArray
```

<a id="sym-1447275"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 583 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FTimespan> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–583

```
583 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447276"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 589 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 589–589

```
589 Возвращает EAttributeTypes::TwoVectorsArray
```

<a id="sym-1447277"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 590 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FTwoVectors> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447278"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 596 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 596–596

```
596 Возвращает EAttributeTypes::ByteArray
```

<a id="sym-1447279"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 597 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<uint8> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–597

```
597 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447280"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 603 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 603–603

```
603 Возвращает EAttributeTypes::ByteArray64
```

<a id="sym-1447281"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 604 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray64<uint8> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447282"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 610 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 610–610

```
610 Возвращает EAttributeTypes::UInt16Array
```

<a id="sym-1447283"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 611 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<uint16> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–611

```
611 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447284"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 617 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 617–617

```
617 Возвращает EAttributeTypes::UInt32Array
```

<a id="sym-1447285"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 618 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<uint32> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–618

```
618 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447286"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 624 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 624–624

```
624 Возвращает EAttributeTypes::UInt64Array
```

<a id="sym-1447287"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 625 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<uint64> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–625

```
625 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447288"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 631 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 631–631

```
631 Возвращает EAttributeTypes::Vector2dArray
```

<a id="sym-1447289"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 632 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector2D> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447290"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 638 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 638–638

```
638 Возвращает EAttributeTypes::IntPointArray
```

<a id="sym-1447291"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 639 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FIntPoint> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–639

```
639 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447292"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 645 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 645–645

```
645 Возвращает EAttributeTypes::IntVectorArray
```

<a id="sym-1447293"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 646 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FIntVector> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447294"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 652 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 652–652

```
652 Возвращает EAttributeTypes::Vector2DHalfArray
```

<a id="sym-1447295"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 653 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector2DHalf> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447296"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 659 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 659–659

```
659 Возвращает EAttributeTypes::Float16Array
```

<a id="sym-1447297"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 660 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FFloat16> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–660

```
660 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447298"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 666 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 666–666

```
666 Возвращает EAttributeTypes::OrientedBoxArray
```

<a id="sym-1447299"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 667 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FOrientedBox> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–667

```
667 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447300"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 673 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 673–673

```
673 Возвращает EAttributeTypes::FrameNumberArray
```

<a id="sym-1447301"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 674 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FFrameNumber> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–674

```
674 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447302"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 680 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 680–680

```
680 Возвращает EAttributeTypes::FrameRateArray
```

<a id="sym-1447303"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 681 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FFrameRate> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–681

```
681 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447304"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 687 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 687–687

```
687 Возвращает EAttributeTypes::FrameTimeArray
```

<a id="sym-1447305"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 688 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FFrameTime> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447306"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 694 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 694–694

```
694 Возвращает EAttributeTypes::SoftObjectPathArray
```

<a id="sym-1447307"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 695 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FSoftObjectPath> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–695

```
695 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447308"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 701 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 701–701

```
701 Возвращает EAttributeTypes::Matrix44fArray
```

<a id="sym-1447309"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 702 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FMatrix44f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–702

```
702 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447310"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 708 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 708–708

```
708 Возвращает EAttributeTypes::Matrix44dArray
```

<a id="sym-1447311"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 709 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FMatrix44d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447312"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 715 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 715–715

```
715 Возвращает EAttributeTypes::Plane4fArray
```

<a id="sym-1447313"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 716 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FPlane4f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–716

```
716 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447314"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 722 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 722–722

```
722 Возвращает EAttributeTypes::Plane4dArray
```

<a id="sym-1447315"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 723 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FPlane4d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–723

```
723 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447316"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 729 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 729–729

```
729 Возвращает EAttributeTypes::Quat4fArray
```

<a id="sym-1447317"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 730 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FQuat4f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–730

```
730 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447318"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 736 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 736–736

```
736 Возвращает EAttributeTypes::Quat4dArray
```

<a id="sym-1447319"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 737 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FQuat4d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–737

```
737 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447320"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 743 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 743–743

```
743 Возвращает EAttributeTypes::Rotator3fArray
```

<a id="sym-1447321"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 744 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FRotator3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447322"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 750 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 750–750

```
750 Возвращает EAttributeTypes::Rotator3dArray
```

<a id="sym-1447323"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 751 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FRotator3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–751

```
751 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447324"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 757 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 757–757

```
757 Возвращает EAttributeTypes::Transform3fArray
```

<a id="sym-1447325"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 758 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FTransform3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–758

```
758 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447326"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 764 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 764–764

```
764 Возвращает EAttributeTypes::Transform3dArray
```

<a id="sym-1447327"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 765 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FTransform3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–765

```
765 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447328"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 771 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 771–771

```
771 Возвращает EAttributeTypes::Vector3fArray
```

<a id="sym-1447329"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 772 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–772

```
772 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447330"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 778 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 778–778

```
778 Возвращает EAttributeTypes::Vector3dArray
```

<a id="sym-1447331"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 779 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447332"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 785 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 785–785

```
785 Возвращает EAttributeTypes::Vector2fArray
```

<a id="sym-1447333"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 786 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector2f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–786

```
786 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447334"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 792 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 792–792

```
792 Возвращает EAttributeTypes::Vector4fArray
```

<a id="sym-1447335"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 793 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector4f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–793

```
793 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447336"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 799 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 799–799

```
799 Возвращает EAttributeTypes::Vector4dArray
```

<a id="sym-1447337"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 800 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FVector4d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447338"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 806 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 806–806

```
806 Возвращает EAttributeTypes::Box2fArray
```

<a id="sym-1447339"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 807 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBox2f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–807

```
807 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447340"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 813 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 813–813

```
813 Возвращает EAttributeTypes::Box2DArray
```

<a id="sym-1447341"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 814 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBox2D> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–814

```
814 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447342"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 820 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 820–820

```
820 Возвращает EAttributeTypes::Box3fArray
```

<a id="sym-1447343"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 821 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBox3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–821

```
821 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447344"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 827 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 827–827

```
827 Возвращает EAttributeTypes::Box3dArray
```

<a id="sym-1447345"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 828 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBox3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447346"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 834 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 834–834

```
834 Возвращает EAttributeTypes::BoxSphereBounds3fArray
```

<a id="sym-1447347"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 835 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBoxSphereBounds3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–835

```
835 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447348"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 841 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 841–841

```
841 Возвращает EAttributeTypes::BoxSphereBounds3dArray
```

<a id="sym-1447349"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 842 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FBoxSphereBounds3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–842

```
842 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447350"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 848 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 848–848

```
848 Возвращает EAttributeTypes::Sphere3fArray
```

<a id="sym-1447351"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 849 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FSphere3f> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–849

```
849 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447352"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 855 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 855–855

```
855 Возвращает EAttributeTypes::Sphere3dArray
```

<a id="sym-1447353"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 856 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FSphere3d> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–856

```
856 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447354"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 863 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 863–863

```
863 Возвращает EAttributeTypes::InterchangeLODMeshData
```

<a id="sym-1447355"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 864 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const FInterchangeLODMeshData & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–864

```
864 Возвращает Value.ToString()
```

<a id="sym-1447356"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::GetType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 870 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraitsInternal::GetType()
```

AST · строки 870–870

```
870 Возвращает EAttributeTypes::InterchangeLODMeshDataArray
```

<a id="sym-1447357"></a>

## UE::Interchange::TAttributeTypeTraitsInternal::ToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 871 · function

```
FString UE::Interchange::TAttributeTypeTraitsInternal::ToString(const TArray<FInterchangeLODMeshData> & Value)
```

Возвращает результат StringifyArrayAttribute с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–871

```
871 Возвращает StringifyArrayAttribute(Value)
```

<a id="sym-1447358"></a>

## UE::Interchange::AttributeTypeToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 874 · function

```
FString UE::Interchange::AttributeTypeToString(EAttributeTypes AttributeType)
```

AST · строки 874–1002

```
876 Объявляет — FString AttributeTypeString;
877 Выбор ветви — switch (AttributeType)
879   Ветка EAttributeTypes::None
879     Записывает в AttributeTypeString значение TEXT("None")
879     Выходит из ближайшего цикла или switch — break;
881   Ветка EAttributeTypes::Bool
881     Записывает в AttributeTypeString значение TEXT("Bool")
881     Выходит из ближайшего цикла или switch — break;
882   Ветка EAttributeTypes::Color
882     Записывает в AttributeTypeString значение TEXT("Color")
882     Выходит из ближайшего цикла или switch — break;
883   Ветка EAttributeTypes::DateTime
883     Записывает в AttributeTypeString значение TEXT("DateTime")
883     Выходит из ближайшего цикла или switch — break;
884   Ветка EAttributeTypes::Double
884     Записывает в AttributeTypeString значение TEXT("Double")
884     Выходит из ближайшего цикла или switch — break;
885   Ветка EAttributeTypes::Enum
885     Записывает в AttributeTypeString значение TEXT("Enum")
885     Выходит из ближайшего цикла или switch — break;
886   Ветка EAttributeTypes::Float
886     Записывает в AttributeTypeString значение TEXT("Float")
886     Выходит из ближайшего цикла или switch — break;
887   Ветка EAttributeTypes::Guid
887     Записывает в AttributeTypeString значение TEXT("Guid")
887     Выходит из ближайшего цикла или switch — break;
888   Ветка EAttributeTypes::Int8
888     Записывает в AttributeTypeString значение TEXT("Int8")
888     Выходит из ближайшего цикла или switch — break;
889   Ветка EAttributeTypes::Int16
889     Записывает в AttributeTypeString значение TEXT("Int16")
889     Выходит из ближайшего цикла или switch — break;
890   Ветка EAttributeTypes::Int32
890     Записывает в AttributeTypeString значение TEXT("Int32")
890     Выходит из ближайшего цикла или switch — break;
891   Ветка EAttributeTypes::Int64
891     Записывает в AttributeTypeString значение TEXT("Int64")
891     Выходит из ближайшего цикла или switch — break;
892   Ветка EAttributeTypes::IntRect
892     Записывает в AttributeTypeString значение TEXT("IntRect")
892     Выходит из ближайшего цикла или switch — break;
893   Ветка EAttributeTypes::LinearColor
893     Записывает в AttributeTypeString значение TEXT("LinearColor")
893     Выходит из ближайшего цикла или switch — break;
894   Ветка EAttributeTypes::Name
894     Записывает в AttributeTypeString значение TEXT("Name")
894     Выходит из ближайшего цикла или switch — break;
895   Ветка EAttributeTypes::RandomStream
895     Записывает в AttributeTypeString значение TEXT("RandomStream")
895     Выходит из ближайшего цикла или switch — break;
896   Ветка EAttributeTypes::String
896     Записывает в AttributeTypeString значение TEXT("String")
896     Выходит из ближайшего цикла или switch — break;
897   Ветка EAttributeTypes::Timespan
897     Записывает в AttributeTypeString значение TEXT("Timespan")
897     Выходит из ближайшего цикла или switch — break;
898   Ветка EAttributeTypes::TwoVectors
898     Записывает в AttributeTypeString значение TEXT("TwoVectors")
898     Выходит из ближайшего цикла или switch — break;
899   Ветка EAttributeTypes::UInt8
899     Записывает в AttributeTypeString значение TEXT("UInt8")
899     Выходит из ближайшего цикла или switch — break;
900   Ветка EAttributeTypes::UInt16
900     Записывает в AttributeTypeString значение TEXT("UInt16")
900     Выходит из ближайшего цикла или switch — break;
901   Ветка EAttributeTypes::UInt32
901     Записывает в AttributeTypeString значение TEXT("UInt32")
901     Выходит из ближайшего цикла или switch — break;
902   Ветка EAttributeTypes::UInt64
902     Записывает в AttributeTypeString значение TEXT("UInt64")
902     Выходит из ближайшего цикла или switch — break;
903   Ветка EAttributeTypes::Vector2d
903     Записывает в AttributeTypeString значение TEXT("Vector2d")
903     Выходит из ближайшего цикла или switch — break;
904   Ветка EAttributeTypes::IntPoint
904     Записывает в AttributeTypeString значение TEXT("IntPoint")
904     Выходит из ближайшего цикла или switch — break;
905   Ветка EAttributeTypes::IntVector
905     Записывает в AttributeTypeString значение TEXT("IntVector")
905     Выходит из ближайшего цикла или switch — break;
906   Ветка EAttributeTypes::Vector2DHalf
906     Записывает в AttributeTypeString значение TEXT("Vector2DHalf")
906     Выходит из ближайшего цикла или switch — break;
907   Ветка EAttributeTypes::Float16
907     Записывает в AttributeTypeString значение TEXT("Float16")
907     Выходит из ближайшего цикла или switch — break;
908   Ветка EAttributeTypes::OrientedBox
908     Записывает в AttributeTypeString значение TEXT("OrientedBox")
908     Выходит из ближайшего цикла или switch — break;
909   Ветка EAttributeTypes::FrameNumber
909     Записывает в AttributeTypeString значение TEXT("FrameNumber")
909     Выходит из ближайшего цикла или switch — break;
910   Ветка EAttributeTypes::FrameRate
910     Записывает в AttributeTypeString значение TEXT("FrameRate")
910     Выходит из ближайшего цикла или switch — break;
911   Ветка EAttributeTypes::FrameTime
911     Записывает в AttributeTypeString значение TEXT("FrameTime")
911     Выходит из ближайшего цикла или switch — break;
912   Ветка EAttributeTypes::SoftObjectPath
912     Записывает в AttributeTypeString значение TEXT("SoftObjectPath")
912     Выходит из ближайшего цикла или switch — break;
913   Ветка EAttributeTypes::Matrix44f
913     Записывает в AttributeTypeString значение TEXT("Matrix44f")
913     Выходит из ближайшего цикла или switch — break;
914   Ветка EAttributeTypes::Matrix44d
914     Записывает в AttributeTypeString значение TEXT("Matrix44d")
914     Выходит из ближайшего цикла или switch — break;
915   Ветка EAttributeTypes::Plane4f
915     Записывает в AttributeTypeString значение TEXT("Plane4f")
915     Выходит из ближайшего цикла или switch — break;
916   Ветка EAttributeTypes::Plane4d
916     Записывает в AttributeTypeString значение TEXT("Plane4d")
916     Выходит из ближайшего цикла или switch — break;
917   Ветка EAttributeTypes::Quat4f
917     Записывает в AttributeTypeString значение TEXT("Quat4f")
917     Выходит из ближайшего цикла или switch — break;
918   Ветка EAttributeTypes::Quat4d
918     Записывает в AttributeTypeString значение TEXT("Quat4d")
918     Выходит из ближайшего цикла или switch — break;
919   Ветка EAttributeTypes::Rotator3f
919     Записывает в AttributeTypeString значение TEXT("Rotator3f")
919     Выходит из ближайшего цикла или switch — break;
920   Ветка EAttributeTypes::Rotator3d
920     Записывает в AttributeTypeString значение TEXT("Rotator3d")
920     Выходит из ближайшего цикла или switch — break;
921   Ветка EAttributeTypes::Transform3f
921     Записывает в AttributeTypeString значение TEXT("Transform3f")
921     Выходит из ближайшего цикла или switch — break;
922   Ветка EAttributeTypes::Transform3d
922     Записывает в AttributeTypeString значение TEXT("Transform3d")
922     Выходит из ближайшего цикла или switch — break;
923   Ветка EAttributeTypes::Vector3f
923     Записывает в AttributeTypeString значение TEXT("Vector3f")
923     Выходит из ближайшего цикла или switch — break;
924   Ветка EAttributeTypes::Vector3d
924     Записывает в AttributeTypeString значение TEXT("Vector3d")
924     Выходит из ближайшего цикла или switch — break;
925   Ветка EAttributeTypes::Vector2f
925     Записывает в AttributeTypeString значение TEXT("Vector2f")
925     Выходит из ближайшего цикла или switch — break;
926   Ветка EAttributeTypes::Vector4f
926     Записывает в AttributeTypeString значение TEXT("Vector4f")
926     Выходит из ближайшего цикла или switch — break;
927   Ветка EAttributeTypes::Vector4d
927     Записывает в AttributeTypeString значение TEXT("Vector4d")
927     Выходит из ближайшего цикла или switch — break;
928   Ветка EAttributeTypes::Box2f
928     Записывает в AttributeTypeString значение TEXT("Box2f")
928     Выходит из ближайшего цикла или switch — break;
929   Ветка EAttributeTypes::Box2D
929     Записывает в AttributeTypeString значение TEXT("Box2D")
929     Выходит из ближайшего цикла или switch — break;
930   Ветка EAttributeTypes::Box3f
930     Записывает в AttributeTypeString значение TEXT("Box3f")
930     Выходит из ближайшего цикла или switch — break;
931   Ветка EAttributeTypes::Box3d
931     Записывает в AttributeTypeString значение TEXT("Box3d")
931     Выходит из ближайшего цикла или switch — break;
932   Ветка EAttributeTypes::BoxSphereBounds3f
932     Записывает в AttributeTypeString значение TEXT("BoxSphereBounds3f")
932     Выходит из ближайшего цикла или switch — break;
933   Ветка EAttributeTypes::BoxSphereBounds3d
933     Записывает в AttributeTypeString значение TEXT("BoxSphereBounds3d")
933     Выходит из ближайшего цикла или switch — break;
934   Ветка EAttributeTypes::Sphere3f
934     Записывает в AttributeTypeString значение TEXT("Sphere3f")
934     Выходит из ближайшего цикла или switch — break;
935   Ветка EAttributeTypes::Sphere3d
935     Записывает в AttributeTypeString значение TEXT("Sphere3d")
935     Выходит из ближайшего цикла или switch — break;
937   Ветка EAttributeTypes::BoolArray
937     Записывает в AttributeTypeString значение TEXT("BoolArray")
937     Выходит из ближайшего цикла или switch — break;
938   Ветка EAttributeTypes::ColorArray
938     Записывает в AttributeTypeString значение TEXT("ColorArray")
938     Выходит из ближайшего цикла или switch — break;
939   Ветка EAttributeTypes::DateTimeArray
939     Записывает в AttributeTypeString значение TEXT("DateTimeArray")
939     Выходит из ближайшего цикла или switch — break;
940   Ветка EAttributeTypes::DoubleArray
940     Записывает в AttributeTypeString значение TEXT("DoubleArray")
940     Выходит из ближайшего цикла или switch — break;
941   Ветка EAttributeTypes::EnumArray
941     Записывает в AttributeTypeString значение TEXT("EnumArray")
941     Выходит из ближайшего цикла или switch — break;
942   Ветка EAttributeTypes::FloatArray
942     Записывает в AttributeTypeString значение TEXT("FloatArray")
942     Выходит из ближайшего цикла или switch — break;
943   Ветка EAttributeTypes::GuidArray
943     Записывает в AttributeTypeString значение TEXT("GuidArray")
943     Выходит из ближайшего цикла или switch — break;
944   Ветка EAttributeTypes::Int8Array
944     Записывает в AttributeTypeString значение TEXT("Int8Array")
944     Выходит из ближайшего цикла или switch — break;
945   Ветка EAttributeTypes::Int16Array
945     Записывает в AttributeTypeString значение TEXT("Int16Array")
945     Выходит из ближайшего цикла или switch — break;
946   Ветка EAttributeTypes::Int32Array
946     Записывает в AttributeTypeString значение TEXT("Int32Array")
946     Выходит из ближайшего цикла или switch — break;
947   Ветка EAttributeTypes::Int64Array
947     Записывает в AttributeTypeString значение TEXT("Int64Array")
947     Выходит из ближайшего цикла или switch — break;
948   Ветка EAttributeTypes::IntRectArray
948     Записывает в AttributeTypeString значение TEXT("IntRectArray")
948     Выходит из ближайшего цикла или switch — break;
949   Ветка EAttributeTypes::LinearColorArray
949     Записывает в AttributeTypeString значение TEXT("LinearColorArray")
949     Выходит из ближайшего цикла или switch — break;
950   Ветка EAttributeTypes::NameArray
950     Записывает в AttributeTypeString значение TEXT("NameArray")
950     Выходит из ближайшего цикла или switch — break;
951   Ветка EAttributeTypes::RandomStreamArray
951     Записывает в AttributeTypeString значение TEXT("RandomStreamArray")
951     Выходит из ближайшего цикла или switch — break;
952   Ветка EAttributeTypes::StringArray
952     Записывает в AttributeTypeString значение TEXT("StringArray")
952     Выходит из ближайшего цикла или switch — break;
953   Ветка EAttributeTypes::TimespanArray
953     Записывает в AttributeTypeString значение TEXT("TimespanArray")
953     Выходит из ближайшего цикла или switch — break;
954   Ветка EAttributeTypes::TwoVectorsArray
954     Записывает в AttributeTypeString значение TEXT("TwoVectorsArray")
954     Выходит из ближайшего цикла или switch — break;
955   Ветка EAttributeTypes::ByteArray
955     Записывает в AttributeTypeString значение TEXT("ByteArray")
955     Выходит из ближайшего цикла или switch — break;
956   Ветка EAttributeTypes::ByteArray64
956     Записывает в AttributeTypeString значение TEXT("ByteArray64")
956     Выходит из ближайшего цикла или switch — break;
957   Ветка EAttributeTypes::UInt16Array
957     Записывает в AttributeTypeString значение TEXT("UInt16Array")
957     Выходит из ближайшего цикла или switch — break;
958   Ветка EAttributeTypes::UInt32Array
958     Записывает в AttributeTypeString значение TEXT("UInt32Array")
958     Выходит из ближайшего цикла или switch — break;
959   Ветка EAttributeTypes::UInt64Array
959     Записывает в AttributeTypeString значение TEXT("UInt64Array")
959     Выходит из ближайшего цикла или switch — break;
960   Ветка EAttributeTypes::Vector2dArray
960     Записывает в AttributeTypeString значение TEXT("Vector2dArray")
960     Выходит из ближайшего цикла или switch — break;
961   Ветка EAttributeTypes::IntPointArray
961     Записывает в AttributeTypeString значение TEXT("IntPointArray")
961     Выходит из ближайшего цикла или switch — break;
962   Ветка EAttributeTypes::IntVectorArray
962     Записывает в AttributeTypeString значение TEXT("IntVectorArray")
962     Выходит из ближайшего цикла или switch — break;
963   Ветка EAttributeTypes::Vector2DHalfArray
963     Записывает в AttributeTypeString значение TEXT("Vector2DHalfArray")
963     Выходит из ближайшего цикла или switch — break;
964   Ветка EAttributeTypes::Float16Array
964     Записывает в AttributeTypeString значение TEXT("Float16Array")
964     Выходит из ближайшего цикла или switch — break;
965   Ветка EAttributeTypes::OrientedBoxArray
965     Записывает в AttributeTypeString значение TEXT("OrientedBoxArray")
965     Выходит из ближайшего цикла или switch — break;
966   Ветка EAttributeTypes::FrameNumberArray
966     Записывает в AttributeTypeString значение TEXT("FrameNumberArray")
966     Выходит из ближайшего цикла или switch — break;
967   Ветка EAttributeTypes::FrameRateArray
967     Записывает в AttributeTypeString значение TEXT("FrameRateArray")
967     Выходит из ближайшего цикла или switch — break;
968   Ветка EAttributeTypes::FrameTimeArray
968     Записывает в AttributeTypeString значение TEXT("FrameTimeArray")
968     Выходит из ближайшего цикла или switch — break;
969   Ветка EAttributeTypes::SoftObjectPathArray
969     Записывает в AttributeTypeString значение TEXT("SoftObjectPathArray")
969     Выходит из ближайшего цикла или switch — break;
970   Ветка EAttributeTypes::Matrix44fArray
970     Записывает в AttributeTypeString значение TEXT("Matrix44fArray")
970     Выходит из ближайшего цикла или switch — break;
971   Ветка EAttributeTypes::Matrix44dArray
971     Записывает в AttributeTypeString значение TEXT("Matrix44dArray")
971     Выходит из ближайшего цикла или switch — break;
972   Ветка EAttributeTypes::Plane4fArray
972     Записывает в AttributeTypeString значение TEXT("Plane4fArray")
972     Выходит из ближайшего цикла или switch — break;
973   Ветка EAttributeTypes::Plane4dArray
973     Записывает в AttributeTypeString значение TEXT("Plane4dArray")
973     Выходит из ближайшего цикла или switch — break;
974   Ветка EAttributeTypes::Quat4fArray
974     Записывает в AttributeTypeString значение TEXT("Quat4fArray")
974     Выходит из ближайшего цикла или switch — break;
975   Ветка EAttributeTypes::Quat4dArray
975     Записывает в AttributeTypeString значение TEXT("Quat4dArray")
975     Выходит из ближайшего цикла или switch — break;
976   Ветка EAttributeTypes::Rotator3fArray
976     Записывает в AttributeTypeString значение TEXT("Rotator3fArray")
976     Выходит из ближайшего цикла или switch — break;
977   Ветка EAttributeTypes::Rotator3dArray
977     Записывает в AttributeTypeString значение TEXT("Rotator3dArray")
977     Выходит из ближайшего цикла или switch — break;
978   Ветка EAttributeTypes::Transform3fArray
978     Записывает в AttributeTypeString значение TEXT("Transform3fArray")
978     Выходит из ближайшего цикла или switch — break;
979   Ветка EAttributeTypes::Transform3dArray
979     Записывает в AttributeTypeString значение TEXT("Transform3dArray")
979     Выходит из ближайшего цикла или switch — break;
980   Ветка EAttributeTypes::Vector3fArray
980     Записывает в AttributeTypeString значение TEXT("Vector3fArray")
980     Выходит из ближайшего цикла или switch — break;
981   Ветка EAttributeTypes::Vector3dArray
981     Записывает в AttributeTypeString значение TEXT("Vector3dArray")
981     Выходит из ближайшего цикла или switch — break;
982   Ветка EAttributeTypes::Vector2fArray
982     Записывает в AttributeTypeString значение TEXT("Vector2fArray")
982     Выходит из ближайшего цикла или switch — break;
983   Ветка EAttributeTypes::Vector4fArray
983     Записывает в AttributeTypeString значение TEXT("Vector4fArray")
983     Выходит из ближайшего цикла или switch — break;
984   Ветка EAttributeTypes::Vector4dArray
984     Записывает в AttributeTypeString значение TEXT("Vector4dArray")
984     Выходит из ближайшего цикла или switch — break;
985   Ветка EAttributeTypes::Box2fArray
985     Записывает в AttributeTypeString значение TEXT("Box2fArray")
985     Выходит из ближайшего цикла или switch — break;
986   Ветка EAttributeTypes::Box2DArray
986     Записывает в AttributeTypeString значение TEXT("Box2DArray")
986     Выходит из ближайшего цикла или switch — break;
987   Ветка EAttributeTypes::Box3fArray
987     Записывает в AttributeTypeString значение TEXT("Box3fArray")
987     Выходит из ближайшего цикла или switch — break;
988   Ветка EAttributeTypes::Box3dArray
988     Записывает в AttributeTypeString значение TEXT("Box3dArray")
988     Выходит из ближайшего цикла или switch — break;
989   Ветка EAttributeTypes::BoxSphereBounds3fArray
989     Записывает в AttributeTypeString значение TEXT("BoxSphereBounds3fArray")
989     Выходит из ближайшего цикла или switch — break;
990   Ветка EAttributeTypes::BoxSphereBounds3dArray
990     Записывает в AttributeTypeString значение TEXT("BoxSphereBounds3dArray")
990     Выходит из ближайшего цикла или switch — break;
991   Ветка EAttributeTypes::Sphere3fArray
991     Записывает в AttributeTypeString значение TEXT("Sphere3fArray")
991     Выходит из ближайшего цикла или switch — break;
992   Ветка EAttributeTypes::Sphere3dArray
992     Записывает в AttributeTypeString значение TEXT("Sphere3dArray")
992     Выходит из ближайшего цикла или switch — break;
994   Ветка EAttributeTypes::InterchangeLODMeshData
994     Записывает в AttributeTypeString значение TEXT("InterchangeLODMeshData")
994     Выходит из ближайшего цикла или switch — break;
995   Ветка EAttributeTypes::InterchangeLODMeshDataArray
995     Записывает в AttributeTypeString значение TEXT("InterchangeLODMeshDataArray")
995     Выходит из ближайшего цикла или switch — break;
997   Ветка default
998     Вызывает ensureMsgf(false, TEXT("Unsupported EAttributeTypes value!"))
999     Выходит из ближайшего цикла или switch — break;
1001 Возвращает AttributeTypeString
```

<a id="sym-1447359"></a>

## UE::Interchange::StringToAttributeType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1004 · function

```
EAttributeTypes UE::Interchange::StringToAttributeType(const FString & AttributeTypeString)
```

AST · строки 1004–1016

```
1006 Объявляет — const int32 MaxAttributetypes = static_cast<int32>(EAttributeTypes::Max);
1007 Цикл — for (int32 AttributeTypeEnumIndex = 0; AttributeTypeEnumIndex < MaxAttributetypes; ++AttributeTypeEnumIndex)
1009   Объявляет — const EAttributeTypes Attributetype = static_cast<EAttributeTypes>(AttributeTypeEnumIndex);
1010   Если (AttributeTypeString.Equals(AttributeTypeToString(Attributetype)))
1012     Возвращает Attributetype
1015 Возвращает EAttributeTypes::None
```

<a id="sym-1447360"></a>

## UE::Interchange::AttributeValueToString

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1019 · function

```
FString UE::Interchange::AttributeValueToString(const ValueType & Value)
```

AST · строки 1019–1022

```
1021 Возвращает TAttributeTypeTraitsInternal<ValueType>::ToString(Value)
```

<a id="sym-1447361"></a>

## UE::Interchange::GetValueSizeInternal

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1026 · function

```
uint64 UE::Interchange::GetValueSizeInternal(const T & Value)
```

AST · строки 1026–1054

```
1028 Если (TIsTArray<T>::Value)
1031   Операция — static_assert(!TIsArrayOfStringType<T>);
1033   Возвращает Value.NumBytes()
1035 Иначе
1035   Если (std::is_same_v<T, FString>)
1038     Возвращает (Value.Len() + 1) * sizeof(TCHAR)
1040   Иначе
1040     Если (std::is_same_v<T, FName> || std::is_same_v<T, FSoftObjectPath>)
1042       Объявляет — FString ValueStr = Value.ToString();
1043       Возвращает GetValueSizeInternal(ValueStr)
1045     Иначе
1047       Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
1048       Если (ValueType == EAttributeTypes::None)
1050         Возвращает 0
1052       Возвращает sizeof(T)
```

<a id="sym-1447362"></a>

## UE::Interchange::LogAttributeStorageErrors

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1056 · function

```
void UE::Interchange::LogAttributeStorageErrors(const EAttributeStorageResult Result,const FString OperationName,const FAttributeKey AttributeKey)
```

AST · строки 1056–1101

```
1060 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_AttributeAllocationCorrupted))
1062   Вызывает UE_LOGF(LogInterchangeCore, Error, "Attribute storage operation [%ls] Key[%ls]: Storage is corrupted.", *OperationName, *(AttributeKey.ToString()))
1067 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_CannotFoundKey))
1069   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Cannot find attribute key.", *OperationName, *(AttributeKey.ToString()))
1072 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_CannotOverrideAttribute))
1074   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Cannot override attribute.", *OperationName, *(AttributeKey.ToString()))
1077 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_CannotRemoveAttribute))
1079   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Cannot remove an attribute.", *OperationName, *(AttributeKey.ToString()))
1082 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_WrongSize))
1084   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Stored attribute value size does not match parameter value size.", *OperationName, *(AttributeKey.ToString()))
1087 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_WrongType))
1089   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Stored attribute value type does not match parameter value type.", *OperationName, *(AttributeKey.ToString()))
1092 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_InvalidStorage))
1094   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: The storage is invalid (NULL).", *OperationName, *(AttributeKey.ToString()))
1097 Если (HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Error_InvalidMultiSizeValueData))
1099   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Attribute storage operation [%ls] Key[%ls]: Cannot retrieve the multisize value data pointer.", *OperationName, *(AttributeKey.ToString()))
```

<a id="sym-1447363"></a>

## UE::Interchange::FAttributeStorage::FAttributeStorage

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1103 · function

```
UE::Interchange::FAttributeStorage::FAttributeStorage(const FAttributeStorage & Other)
```

AST · строки 1103–1115

```
1106 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1107 Объявляет — FScopeLock ScopeLockOther(&Other.StorageMutex);
1110 Записывает в AttributeAllocationTable значение Other.AttributeAllocationTable
1111 Записывает в AttributeStorage значение Other.AttributeStorage
1112 Записывает в FragmentedMemoryCost значение Other.FragmentedMemoryCost
1113 Записывает в DefragRatio значение Other.DefragRatio
1114 Записывает в AllocationCount значение Other.AllocationCount
```

<a id="sym-1447364"></a>

## UE::Interchange::FAttributeStorage::operator =

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1117 · function

```
FAttributeStorage & UE::Interchange::FAttributeStorage::operator =(const FAttributeStorage & Other)
```

Границы Ctags · строки 1117–1131

```
1120 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1121 Объявляет — FScopeLock ScopeLockOther(&Other.StorageMutex);
1124 Записывает в AttributeAllocationTable значение Other.AttributeAllocationTable
1125 Записывает в AttributeStorage значение Other.AttributeStorage
1126 Записывает в FragmentedMemoryCost значение Other.FragmentedMemoryCost
1127 Записывает в DefragRatio значение Other.DefragRatio
1128 Записывает в AllocationCount значение Other.AllocationCount
1130 Возвращает *this
```

<a id="sym-1447365"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::TAttributeHandle

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1134 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::TAttributeHandle()
```

Границы Ctags · строки 1134–1139

```
1138 Операция — static_assert(TAttributeTypeTraitsInternal<T>::GetType() != EAttributeTypes::None, "Unsupported attribute type");
```

<a id="sym-1447366"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::IsValid

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1142 · function

```
bool UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::IsValid() const
```

Границы Ctags · строки 1142–1146

```
1144 Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
1145 Возвращает (AttributeStorage && AttributeStorage->ContainAttribute(Key) && AttributeStorage->GetAttributeType(Key) == ValueType)
```

<a id="sym-1447367"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::Get

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1149 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::Get(T & Value) const
```

Границы Ctags · строки 1149–1156

```
1151 Если (AttributeStorage)
1153   Возвращает AttributeStorage->GetAttribute<T>(Key, Value)
1155 Возвращает EAttributeStorageResult::Operation_Error_InvalidStorage
```

<a id="sym-1447368"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::Set

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1159 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::Set(const T & Value)
```

Границы Ctags · строки 1159–1166

```
1161 Если (AttributeStorage)
1163   Возвращает AttributeStorage->SetAttribute<T>(Key, Value)
1165 Возвращает EAttributeStorageResult::Operation_Error_InvalidStorage
```

<a id="sym-1447369"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::GetKey

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1169 · function

```
const FAttributeKey & UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::GetKey() const
```

Границы Ctags · строки 1169–1172

```
1171 Возвращает Key
```

<a id="sym-1447370"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::TAttributeHandle

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1175 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::enable_if_t::TAttributeHandle(const FAttributeKey & InKey,const FAttributeStorage * InAttributeStorage)
```

Границы Ctags · строки 1175–1200

```
1177 Записывает в AttributeStorage значение const_cast<FAttributeStorage*>(InAttributeStorage)
1178 Записывает в Key значение InKey
1181 Если (AttributeStorage == nullptr)
1184   Вызывает LogAttributeStorageErrors(EAttributeStorageResult::Operation_Error_InvalidStorage, TEXT("GetAttributeHandle"), Key)
1186 Иначе
1189   Если (!AttributeStorage->ContainAttribute(Key))
1192     Вызывает LogAttributeStorageErrors(EAttributeStorageResult::Operation_Error_CannotFoundKey, TEXT("GetAttributeHandle"), Key)
1194   Если (AttributeStorage->GetAttributeType(Key) != TAttributeTypeTraitsInternal<T>::GetType())
1197     Вызывает LogAttributeStorageErrors(EAttributeStorageResult::Operation_Error_WrongType, TEXT("GetAttributeHandle"), Key)
```

<a id="sym-1447371"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1203 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const T & DefaultValue,EAttributeProperty AttributeProperty)
```

AST · строки 1203–1354

```
1205 Операция — static_assert(TAttributeTypeTraitsInternal<T>::GetType() != EAttributeTypes::None, "T is not a supported type for the attributes. Check EAttributeTypes for the supported types");
1206 Операция — static_assert(!TIsEnum<T>::Value && !TIsTEnumAsByte<T>::Value, "This function should only be instantiated for enum underlying types.");
1209 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1211 Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
1213 Объявляет — FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
1214 Если (AttributeAllocationInfo)
1216   Если (AttributeAllocationInfo->Type != ValueType)
1218     Возвращает EAttributeStorageResult::Operation_Error_WrongType
1221   Перебор — for (uint64 Offset : AttributeAllocationInfo->Offsets)
1223     Если (!AttributeStorage.IsValidIndex(Offset))
1225       Возвращает EAttributeStorageResult::Operation_Error_AttributeAllocationCorrupted
1229 Иначе
1232   Если (TIsArrayOfStringType<T>)
1234     Записывает в AttributeAllocationInfo значение &AttributeAllocationTable.Add(ElementAttributeKey)
1235     Записывает в AttributeAllocationInfo->Type значение ValueType
1236     Вызывает AttributeAllocationInfo->Sizes.SetNumZeroed(DefaultValue.Num())
1237     Вызывает AttributeAllocationInfo->Offsets.SetNumZeroed(DefaultValue.Num())
1238     Обновляет AllocationCount операцией += с DefaultValue.Num()
1240     Цикл — for (int32 Index = 0; Index < DefaultValue.Num(); ++Index)
1242       Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(DefaultValue[Index]);
1244       Записывает в AttributeAllocationInfo->Sizes[Index] значение ElementValueSize
1245       Записывает в AttributeAllocationInfo->Offsets[Index] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1248   Иначе
1248     Если (std::is_same_v<T, FInterchangeLODMeshData>)
1250       Объявляет — constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
1251       Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
1253       Записывает в AttributeAllocationInfo значение &AttributeAllocationTable.Add(ElementAttributeKey)
1254       Записывает в AttributeAllocationInfo->Type значение ValueType
1255       Вызывает AttributeAllocationInfo->Sizes.SetNumZeroed(NumberOfAttributes)
1256       Вызывает AttributeAllocationInfo->Offsets.SetNumZeroed(NumberOfAttributes)
1257       Обновляет AllocationCount операцией += с NumberOfAttributes
1260       Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(DefaultValue.MeshUid);
1262       Записывает в AttributeAllocationInfo->Sizes[0] значение ElementValueSize
1263       Записывает в AttributeAllocationInfo->Offsets[0] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1266       Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(DefaultValue.SceneNodeName);
1268       Записывает в AttributeAllocationInfo->Sizes[1] значение ElementValueSize
1269       Записывает в AttributeAllocationInfo->Offsets[1] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1272       Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(DefaultValue.Transform);
1274       Записывает в AttributeAllocationInfo->Sizes[2] значение ElementValueSize
1275       Записывает в AttributeAllocationInfo->Offsets[2] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1278       Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(DefaultValue.GeometricTransform);
1280       Записывает в AttributeAllocationInfo->Sizes[3] значение ElementValueSize
1281       Записывает в AttributeAllocationInfo->Offsets[3] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1284     Иначе
1284       Если (std::is_same_v<T, TArray<FInterchangeLODMeshData>>)
1286         Объявляет — constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
1287         Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
1289         Объявляет — const TArray<FInterchangeLODMeshData>& InterchangeLODMeshArray = DefaultValue;
1290         Объявляет — const int32 NumOfAllocations = InterchangeLODMeshArray.Num() * NumberOfAttributes;
1291         Записывает в AttributeAllocationInfo значение &AttributeAllocationTable.Add(ElementAttributeKey)
1292         Записывает в AttributeAllocationInfo->Type значение ValueType
1293         Вызывает AttributeAllocationInfo->Sizes.SetNumZeroed(NumOfAllocations)
1294         Вызывает AttributeAllocationInfo->Offsets.SetNumZeroed(NumOfAllocations)
1295         Обновляет AllocationCount операцией += с NumOfAllocations
1297         Цикл — for (int32 Index = 0; Index < InterchangeLODMeshArray.Num(); ++Index)
1299           Объявляет — const FInterchangeLODMeshData& InterchangeLODMesh = InterchangeLODMeshArray[Index];
1300           Объявляет — int32 MeshUidIndex = Index * NumberOfAttributes;
1301           Объявляет — int32 SceneNodeNameIndex = MeshUidIndex + 1;
1302           Объявляет — int32 TransformIndex = SceneNodeNameIndex + 1;
1303           Объявляет — int32 GeometricTransformIndex = TransformIndex + 1;
1305           Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(InterchangeLODMesh.MeshUid);
1307           Записывает в AttributeAllocationInfo->Sizes[MeshUidIndex] значение ElementValueSize
1308           Записывает в AttributeAllocationInfo->Offsets[MeshUidIndex] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1311           Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(InterchangeLODMesh.SceneNodeName);
1313           Записывает в AttributeAllocationInfo->Sizes[SceneNodeNameIndex] значение ElementValueSize
1314           Записывает в AttributeAllocationInfo->Offsets[SceneNodeNameIndex] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1317           Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(InterchangeLODMesh.Transform);
1319           Записывает в AttributeAllocationInfo->Sizes[TransformIndex] значение ElementValueSize
1320           Записывает в AttributeAllocationInfo->Offsets[TransformIndex] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1323           Объявляет — const uint64 ElementValueSize = GetValueSizeInternal(InterchangeLODMesh.GeometricTransform);
1325           Записывает в AttributeAllocationInfo->Sizes[GeometricTransformIndex] значение ElementValueSize
1326           Записывает в AttributeAllocationInfo->Offsets[GeometricTransformIndex] значение (uint64)AttributeStorage.AddZeroed(ElementValueSize)
1331       Иначе
1333         Объявляет — const uint64 ValueSize = GetValueSizeInternal(DefaultValue);
1335         Записывает в AttributeAllocationInfo значение &AttributeAllocationTable.Add(ElementAttributeKey)
1336         Записывает в AttributeAllocationInfo->Type значение ValueType
1337         Записывает в AttributeAllocationInfo->Sizes значение {ValueSize}
1338         Записывает в AttributeAllocationInfo->Offsets значение {(uint64)AttributeStorage.AddZeroed(ValueSize)}
1339         Обновляет AllocationCount операцией += с 1
1344 Записывает в AttributeAllocationInfo->Property значение AttributeProperty
1347 Объявляет — const EAttributeStorageResult Result = SetAttribute(AttributeAllocationInfo, DefaultValue);
1348 Если (!IsAttributeStorageResultSuccess(Result))
1351   Вызывает UnregisterAttribute(ElementAttributeKey)
1353 Возвращает Result
```

<a id="sym-1447372"></a>

## UE::Interchange::FAttributeStorage::UnregisterAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1356 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::UnregisterAttribute(const FAttributeKey & ElementAttributeKey)
```

AST · строки 1356–1381

```
1359 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1361 Объявляет — FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
1362 Если (!AttributeAllocationInfo)
1364   Возвращает EAttributeStorageResult::Operation_Error_CannotFoundKey
1367 Перебор — for (uint64 Size : AttributeAllocationInfo->Sizes)
1369   Обновляет FragmentedMemoryCost операцией += с Size
1371 Обновляет AllocationCount операцией -= с AttributeAllocationInfo->Sizes.Num()
1373 Если (AttributeAllocationTable.Remove(ElementAttributeKey) == 0)
1375   Возвращает EAttributeStorageResult::Operation_Error_CannotRemoveAttribute
1378 Вызывает DefragInternal()
1380 Возвращает EAttributeStorageResult::Operation_Success
```

<a id="sym-1447373"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1384 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,T & OutValue) const
```

Границы Ctags · строки 1384–1495

```
1386 Операция — static_assert(TAttributeTypeTraitsInternal<T>::GetType() != EAttributeTypes::None, "T is not a supported type for the attributes. Check EAttributeTypes for the supported types");
1387 Операция — static_assert(!TIsEnum<T>::Value && !TIsTEnumAsByte<T>::Value, "This function should only be instantiated for enum underlying types.");
1389 Если (TIsTArray<T>::Value)
1391   Возвращает GenericArrayGetAttribute(ElementAttributeKey, OutValue)
1393 Иначе
1396   Объявляет — FScopeLock ScopeLock(&StorageMutex);
1398   Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
1400   Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
1401   Если (AttributeAllocationInfo)
1403     Если (AttributeAllocationInfo->Type != ValueType)
1405       Возвращает EAttributeStorageResult::Operation_Error_WrongType
1407     Если (!std::is_same_v<T, FInterchangeLODMeshData>)
1409       Если (!ensure(AttributeAllocationInfo->Sizes.Num() == 1))
1411         Возвращает EAttributeStorageResult::Operation_Error_WrongSize
1413       Если (!TIsStringType<T>)
1416         Если (AttributeAllocationInfo->Sizes[0] != GetValueSizeInternal(OutValue))
1418           Возвращает EAttributeStorageResult::Operation_Error_WrongSize
1421       Если (!ensure(AttributeAllocationInfo->Offsets.Num() == 1) || !AttributeStorage.IsValidIndex(AttributeAllocationInfo->Offsets[0]))
1423         Возвращает EAttributeStorageResult::Operation_Error_AttributeAllocationCorrupted
1427   Иначе
1430     Возвращает EAttributeStorageResult::Operation_Error_CannotFoundKey
1433   Если (TIsStringType<T>)
1435     Если (AttributeAllocationInfo->Sizes[0] <= sizeof(TCHAR))
1437       Записывает в OutValue значение T()
1438       Возвращает EAttributeStorageResult::Operation_Success
1441     Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(AttributeStorage.GetData(), AttributeAllocationInfo);
1442     Записывает в OutValue значение T{ValueView}
1444   Иначе
1444     Если (std::is_same_v<T, FInterchangeLODMeshData>)
1446       Объявляет — const uint64 NumAllocations = AttributeAllocationInfo->Sizes.Num();
1448       Объявляет — constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
1449       Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
1451       Если (!ensure(NumAllocations == NumberOfAttributes))
1453         Возвращает EAttributeStorageResult::Operation_Error_WrongSize
1456       Объявляет — const uint64 NumElements = NumAllocations;
1457       Объявляет — const uint8* StorageData = AttributeStorage.GetData();
1459       Объявляет — FInterchangeLODMeshData& InterchangeLODMesh = OutValue;
1463       Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(StorageData, AttributeAllocationInfo, 0);
1464       Записывает в InterchangeLODMesh.MeshUid значение ValueView
1469       Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(StorageData, AttributeAllocationInfo, 1);
1470       Записывает в InterchangeLODMesh.SceneNodeName значение ValueView
1475       Объявляет — const uint8* SourceBytes = &StorageData[AttributeAllocationInfo->Offsets[2]];
1476       Объявляет — const uint64 AllocationSize = AttributeAllocationInfo->Sizes[2];
1477       Вызывает FMemory::Memcpy(&InterchangeLODMesh.Transform, SourceBytes, AllocationSize)
1482       Объявляет — const uint8* SourceBytes = &StorageData[AttributeAllocationInfo->Offsets[3]];
1483       Объявляет — const uint64 AllocationSize = AttributeAllocationInfo->Sizes[3];
1484       Вызывает FMemory::Memcpy(&InterchangeLODMesh.GeometricTransform, SourceBytes, AllocationSize)
1487     Иначе
1489       Объявляет — const uint8* StorageData = AttributeStorage.GetData();
1490       Вызывает FMemory::Memcpy(&OutValue, &StorageData[AttributeAllocationInfo->Offsets[0]], AttributeAllocationInfo->Sizes[0])
1493   Возвращает EAttributeStorageResult::Operation_Success
```

<a id="sym-1447374"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1498 · function

```
FAttributeStorage::TAttributeHandle<T> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 1498–1502

```
1500 Объявляет — TAttributeHandle<T> AttributeHandle(ElementAttributeKey, this);
1501 Возвращает AttributeHandle
```

<a id="sym-1447375"></a>

## UE::Interchange::FAttributeStorage::GetAttributeType

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1504 · function

```
EAttributeTypes UE::Interchange::FAttributeStorage::GetAttributeType(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 1504–1514

```
1507 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1508 Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
1509 Если (AttributeAllocationInfo)
1511   Возвращает AttributeAllocationInfo->Type
1513 Возвращает EAttributeTypes::None
```

<a id="sym-1447376"></a>

## UE::Interchange::FAttributeStorage::ContainAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1516 · function

```
bool UE::Interchange::FAttributeStorage::ContainAttribute(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 1516–1522

```
1519 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1521 Возвращает AttributeAllocationTable.Contains(ElementAttributeKey)
```

<a id="sym-1447377"></a>

## UE::Interchange::FAttributeStorage::GetAttributeKeys

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1524 · function

```
void UE::Interchange::FAttributeStorage::GetAttributeKeys(TArray<FAttributeKey> & AttributeKeys) const
```

AST · строки 1524–1528

```
1526 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1527 Вызывает AttributeAllocationTable.GetKeys(AttributeKeys)
```

<a id="sym-1447378"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHash

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1530 · function

```
FGuid UE::Interchange::FAttributeStorage::GetAttributeHash(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 1530–1535

```
1532 Объявляет — FGuid AttributeHash;
1533 Вызывает GetAttributeHash(ElementAttributeKey, AttributeHash)
1534 Возвращает AttributeHash
```

<a id="sym-1447379"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHash

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1537 · function

```
bool UE::Interchange::FAttributeStorage::GetAttributeHash(const FAttributeKey & ElementAttributeKey,FGuid & OutGuid) const
```

AST · строки 1537–1549

```
1540 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1542 Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
1543 Если (AttributeAllocationInfo)
1545   Записывает в OutGuid значение AttributeAllocationInfo->Hash
1546   Возвращает true
1548 Возвращает false
```

<a id="sym-1447380"></a>

## UE::Interchange::FAttributeStorage::GetStorageHash

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1551 · function

```
FGuid UE::Interchange::FAttributeStorage::GetStorageHash() const
```

AST · строки 1551–1580

```
1554 Объявляет — FScopeLock ScopeLock(&StorageMutex);
1556 Объявляет — TArray<FAttributeKey> OrderedKeys;
1557 Вызывает AttributeAllocationTable.GetKeys(OrderedKeys)
1558 Вызывает OrderedKeys.Sort()
1559 Объявляет — FSHA1 Sha;
1560 Перебор — for (FAttributeKey Key : OrderedKeys)
1562   Объявляет — const FAttributeAllocationInfo& AttributeAllocationInfo = AttributeAllocationTable.FindChecked(Key);
1564   Если (HasAttributeProperty(AttributeAllocationInfo.Property, EAttributeProperty::NoHash))
1566     Переходит к следующей итерации — continue;
1568   Объявляет — uint32 GuidData[4];
1569   Записывает в GuidData[0] значение AttributeAllocationInfo.Hash.A
1570   Записывает в GuidData[1] значение AttributeAllocationInfo.Hash.B
1571   Записывает в GuidData[2] значение AttributeAllocationInfo.Hash.C
1572   Записывает в GuidData[3] значение AttributeAllocationInfo.Hash.D
1573   Вызывает Sha.Update(reinterpret_cast<uint8*>(&GuidData[0]), 16)
1575 Вызывает Sha.Final()
1577 Объявляет — uint32 Hash[5];
1578 Вызывает Sha.GetHash(reinterpret_cast<uint8*>(Hash))
1579 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1447381"></a>

## UE::Interchange::FAttributeStorage::AreAllocationInfosEqual

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1637 · function

```
bool UE::Interchange::FAttributeStorage::AreAllocationInfosEqual(const FAttributeKey & BaseKey,const FAttributeAllocationInfo & BaseInfo,const FAttributeStorage & VersionStorage,const FAttributeAllocationInfo & VersionInfo) const
```

AST с фрагментами · строки 1637–1941

```
1639 Если (BaseInfo == VersionInfo)
1641   Возвращает true
1644 Объявляет — using namespace UE::Math;
1646 Объявляет — auto CompareTransform = []<typename T>(const TTransform<T>& Base, const TTransform<T>& Version) -> bool { bool bResult = TTransform<T>::AreTranslationsEqual(Base, Version); bResult &= TTransform<T>::AreScale3DsEqual(Base, Version); // Do not compare TQuat values but resulting TRotator values as TQuat values are eventually converted to TRotator // and 2 different TQuat values can generate the same TRotator value bResult &= Base.GetRotation().Rotator().Equals(Version.GetRotation().Rotator()); return bResult; };
1658 Объявляет — auto GetAttributeValue = [&BaseKey]<typename ValueType>(const FAttributeStorage & Attributes, ValueType& OutValue) -> bool { if (!Attributes.ContainAttribute(BaseKey)) { return false; } TAttributeHandle<ValueType> AttributeHandle = Attributes.GetAttributeHandle<ValueType>(BaseKey); if (!AttributeHandle.IsValid()) { return false; } EAttributeStorageResult Result = AttributeHandle.Get(OutValue); if (!IsAttributeStorageResultSuccess(Result)) { LogAttributeStorageErrors(Result, TEXT("FAttributeStorage::AreAllocationInfosEqual"), BaseKey); return false; } return true; };
1683 Выбор ветви — switch (BaseInfo.Type)
1685   Вызывает COMPARE_MATH_STRUCTS(Vector4d)
1686   Вызывает COMPARE_MATH_STRUCTS(Vector4f)
1687   Вызывает COMPARE_MATH_STRUCTS(Vector3d)
1688   Вызывает COMPARE_MATH_STRUCTS(Vector3f)
1689   Вызывает COMPARE_MATH_STRUCTS(Vector2d)
1690   Вызывает COMPARE_MATH_STRUCTS(Vector2f)
1691   Вызывает COMPARE_MATH_STRUCTS(Box3d)
1692   Вызывает COMPARE_MATH_STRUCTS(Box3f)
1693   Вызывает COMPARE_MATH_STRUCTS(Box2D)
1694   Вызывает COMPARE_MATH_STRUCTS(Box2f)
1695   Вызывает COMPARE_MATH_STRUCTS(Sphere3d)
1696   Вызывает COMPARE_MATH_STRUCTS(Sphere3f)
1697   Вызывает COMPARE_MATH_STRUCTS(Plane4d)
1698   Вызывает COMPARE_MATH_STRUCTS(Plane4f)
1699   Вызывает COMPARE_MATH_STRUCTS(Quat4d)
1700   Вызывает COMPARE_MATH_STRUCTS(Quat4f)
1701   Вызывает COMPARE_MATH_STRUCTS(Matrix44d)
1702   Вызывает COMPARE_MATH_STRUCTS(Matrix44f)
1703   Вызывает COMPARE_MATH_STRUCTS(Rotator3d)
1704   Вызывает COMPARE_MATH_STRUCTS(Rotator3f)
1705   Вызывает COMPARE_MATH_STRUCTS(LinearColor)
1707   Вызывает COMPARE_MATH_ARRAY(Vector4d)
1708   Вызывает COMPARE_MATH_ARRAY(Vector4f)
1709   Вызывает COMPARE_MATH_ARRAY(Vector3d)
1710   Вызывает COMPARE_MATH_ARRAY(Vector3f)
1711   Вызывает COMPARE_MATH_ARRAY(Vector2d)
1712   Вызывает COMPARE_MATH_ARRAY(Vector2f)
1713   Вызывает COMPARE_MATH_ARRAY(Box3d)
1714   Вызывает COMPARE_MATH_ARRAY(Box3f)
1715   Вызывает COMPARE_MATH_ARRAY(Box2D)
1716   Вызывает COMPARE_MATH_ARRAY(Box2f)
1717   Вызывает COMPARE_MATH_ARRAY(Sphere3d)
1718   Вызывает COMPARE_MATH_ARRAY(Sphere3f)
1719   Вызывает COMPARE_MATH_ARRAY(Plane4d)
1720   Вызывает COMPARE_MATH_ARRAY(Plane4f)
1721   Вызывает COMPARE_MATH_ARRAY(Quat4d)
1722   Вызывает COMPARE_MATH_ARRAY(Quat4f)
1723   Вызывает COMPARE_MATH_ARRAY(Matrix44d)
1724   Вызывает COMPARE_MATH_ARRAY(Matrix44f)
1725   Вызывает COMPARE_MATH_ARRAY(Rotator3d)
1726   Вызывает COMPARE_MATH_ARRAY(Rotator3f)
1727   Вызывает COMPARE_MATH_ARRAY(LinearColor)
1729   Ветка EAttributeTypes::Transform3f
1731     Вызывает DECLARE_LOCAL_VARIABLES(Transform3f )
1732     Возвращает CompareTransform(BaseTransform3f, VersionTransform3f)
1735   Ветка EAttributeTypes::Transform3fArray
1737     Вызывает DECLARE_LOCAL_ARRAY_VARIABLES(Transform3f)
1739     Цикл — for (int32 Index = 0; Index < BaseTransform3fs.Num(); ++Index)
1741       Если (!CompareTransform(BaseTransform3fs[Index], VersionTransform3fs[Index]))
1743         Возвращает false
1747     Возвращает true
1750   Ветка EAttributeTypes::Transform3d
1752     Вызывает DECLARE_LOCAL_VARIABLES(Transform3d)
1753     Возвращает CompareTransform(BaseTransform3d, VersionTransform3d)
1756   Ветка EAttributeTypes::Transform3dArray
1758     Вызывает DECLARE_LOCAL_ARRAY_VARIABLES(Transform3d)
1760     Цикл — for (int32 Index = 0; Index < BaseTransform3ds.Num(); ++Index)
1762       Если (!CompareTransform(BaseTransform3ds[Index], VersionTransform3ds[Index]))
1764         Возвращает false
1768     Возвращает true
1771   Ветка EAttributeTypes::OrientedBox
1773     Вызывает DECLARE_LOCAL_VARIABLES(OrientedBox)
1775     Объявляет — bool bIsEqual = BaseOrientedBox.AxisX.Equals(VersionOrientedBox.AxisX);
1776     Обновляет bIsEqual операцией &= с BaseOrientedBox.AxisY.Equals(VersionOrientedBox.AxisY)
1777     Обновляет bIsEqual операцией &= с BaseOrientedBox.AxisZ.Equals(VersionOrientedBox.AxisZ)
1778     Обновляет bIsEqual операцией &= с BaseOrientedBox.Center.Equals(VersionOrientedBox.Center)
1779     Обновляет bIsEqual операцией &= с FMath::IsNearlyEqual(BaseOrientedBox.ExtentX, VersionOrientedBox.ExtentX)
1780     Обновляет bIsEqual операцией &= с FMath::IsNearlyEqual(BaseOrientedBox.ExtentY, VersionOrientedBox.ExtentY)
1781     Обновляет bIsEqual операцией &= с FMath::IsNearlyEqual(BaseOrientedBox.ExtentZ, VersionOrientedBox.ExtentZ)
1783     Возвращает bIsEqual
1786   Ветка EAttributeTypes::TwoVectors
1788     Вызывает DECLARE_LOCAL_VARIABLES(TwoVectors)
1790     Объявляет — bool bIsEqual = BaseTwoVectors.v1.Equals(VersionTwoVectors.v1);
1791     Обновляет bIsEqual операцией &= с BaseTwoVectors.v2.Equals(VersionTwoVectors.v2)
1793     Возвращает bIsEqual
1796   Ветка EAttributeTypes::TwoVectorsArray
1798     Вызывает DECLARE_LOCAL_ARRAY_VARIABLES(TwoVectors)
1800     Цикл — for (int32 Index = 0; Index < BaseTwoVectorss.Num(); ++Index)
1802       Объявляет — const FTwoVectors& BaseValue = BaseTwoVectorss[Index];
1803       Объявляет — const FTwoVectors& VersionValue = VersionTwoVectorss[Index];
1805       Если (!BaseValue.v1.Equals(VersionValue.v1) || !BaseValue.v2.Equals(VersionValue.v2))
1807         Возвращает false
1811     Возвращает true
1814   Ветка EAttributeTypes::Float16
1816     Вызывает DECLARE_LOCAL_VARIABLES(Float16)
1817     Возвращает FMath::IsNearlyEqual(BaseFloat16.GetFloat(), VersionFloat16.GetFloat())
1820   Ветка EAttributeTypes::Float16Array
1822     Вызывает DECLARE_LOCAL_ARRAY_VARIABLES(Float16)
1824     Цикл — for (int32 Index = 0; Index < BaseFloat16s.Num(); ++Index)
1826       Если (!FMath::IsNearlyEqual(BaseFloat16s[Index].GetFloat(), VersionFloat16s[Index].GetFloat()))
1828         Возвращает false
1832     Возвращает true
1835   Ветка EAttributeTypes::Vector2DHalf
1837     Вызывает DECLARE_LOCAL_VARIABLES(Vector2DHalf)
1838     Возвращает FMath::IsNearlyEqual(BaseVector2DHalf.X.GetFloat(), VersionVector2DHalf.X.GetFloat()) && FMath::IsNearlyEqual(BaseVector2DHalf.Y.GetFloat(), VersionVector2DHalf.Y.GetFloat())
1842   Ветка EAttributeTypes::Vector2DHalfArray
1844     Вызывает DECLARE_LOCAL_ARRAY_VARIABLES(Vector2DHalf)
1846     Цикл — for (int32 Index = 0; Index < BaseVector2DHalfs.Num(); ++Index)
1848       Объявляет — const FVector2DHalf& BaseValue = BaseVector2DHalfs[Index];
1849       Объявляет — const FVector2DHalf& VersionValue = VersionVector2DHalfs[Index];
1851       Если (!FMath::IsNearlyEqual(BaseValue.X.GetFloat(), VersionValue.X.GetFloat()) || !FMath::IsNearlyEqual(BaseValue.Y.GetFloat(), VersionValue.Y.GetFloat()))
1853         Возвращает false
1857     Возвращает true
1860   Ветка EAttributeTypes::Float
1862     Объявляет — float BaseFloat;
1863     Вызывает ensure(GetAttributeValue(*this, BaseFloat))
1864     Объявляет — float VersionFloat;
1865     Объявляет — bool bVersionValue = GetAttributeValue(VersionStorage, VersionFloat);
1867     Если (!bVersionValue)
1869       Возвращает false
1872     Возвращает FMath::IsNearlyEqual(BaseFloat, VersionFloat)
1875   Ветка EAttributeTypes::FloatArray
1877     Объявляет — TArray<float> BaseFloats;
1878     Вызывает ensure(GetAttributeValue(*this, BaseFloats))
1879     Объявляет — TArray<float> VersionFloats;
1880     Объявляет — bool bVersionValue = GetAttributeValue(VersionStorage, VersionFloats);
1882     Если (!bVersionValue || BaseFloats.Num() != VersionFloats.Num())
1884       Возвращает false
1887     Цикл — for (int32 Index = 0; Index < BaseFloats.Num(); ++Index)
1889       Если (!FMath::IsNearlyEqual(BaseFloats[Index], VersionFloats[Index]))
1891         Возвращает false
1895     Возвращает true
1898   Ветка EAttributeTypes::Double
1900     Объявляет — double BaseDouble;
1901     Вызывает ensure(GetAttributeValue(*this, BaseDouble))
1902     Объявляет — double VersionDouble;
1903     Объявляет — bool bVersionValue = GetAttributeValue(VersionStorage, VersionDouble);
1905     Если (!bVersionValue)
1907       Возвращает false
1910     Возвращает FMath::IsNearlyEqual(BaseDouble, VersionDouble)
1913   Ветка EAttributeTypes::DoubleArray
1915     Объявляет — TArray<double> BaseDoubles;
1916     Вызывает ensure(GetAttributeValue(*this, BaseDoubles))
1917     Объявляет — TArray<double> VersionDoubles;
1918     Объявляет — bool bVersionValue = GetAttributeValue(VersionStorage, VersionDoubles);
1920     Если (!bVersionValue || BaseDoubles.Num() != VersionDoubles.Num())
1922       Возвращает false
1925     Цикл — for (int32 Index = 0; Index < BaseDoubles.Num(); ++Index)
1927       Если (!FMath::IsNearlyEqual(BaseDoubles[Index], VersionDoubles[Index]))
1929         Возвращает false
1933     Возвращает true
1936   Ветка default
1937     Выходит из ближайшего цикла или switch — break;
1940 Возвращает BaseInfo.Hash == VersionInfo.Hash
```

<a id="sym-1447382"></a>

## UE::Interchange::FAttributeStorage::CompareStorage

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1943 · function

```
void UE::Interchange::FAttributeStorage::CompareStorage(const FAttributeStorage & BaseStorage,const FAttributeStorage & VersionStorage,TArray<FAttributeKey> & RemovedAttributes,TArray<FAttributeKey> & AddedAttributes,TArray<FAttributeKey> & ModifiedAttributes)
```

AST · строки 1943–1976

```
1946 Объявляет — FScopeLock ScopeLockVersion(&VersionStorage.StorageMutex);
1948 Объявляет — FScopeLock ScopeLockBase(&BaseStorage.StorageMutex);
1950 Перебор — for (const auto& KvpBase : BaseStorage.AttributeAllocationTable)
1952   Объявляет — FAttributeKey KeyBase = KvpBase.Key;
1953   Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfoVersion = VersionStorage.AttributeAllocationTable.Find(KeyBase);
1954   Если (!AttributeAllocationInfoVersion)
1957     Вызывает RemovedAttributes.Add(KeyBase)
1959   Иначе
1959     Если (!BaseStorage.AreAllocationInfosEqual(KeyBase, KvpBase.Value, VersionStorage , *AttributeAllocationInfoVersion))
1962       Вызывает ModifiedAttributes.Add(KeyBase)
1966 Перебор — for (const auto& KvpVersion : VersionStorage.AttributeAllocationTable)
1968   Объявляет — FAttributeKey KeyVersion = KvpVersion.Key;
1969   Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfoBase = BaseStorage.AttributeAllocationTable.Find(KeyVersion);
1970   Если (!AttributeAllocationInfoBase)
1973     Вызывает AddedAttributes.Add(KeyVersion)
```

<a id="sym-1447383"></a>

## UE::Interchange::CopyStorageAttributesInternal

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 1979 · function

```
void UE::Interchange::CopyStorageAttributesInternal(const FAttributeStorage & SourceStorage,FAttributeStorage & DestinationStorage,const TArray<T> & AttributeKeys)
```

AST · строки 1979–2104

```
1982 Объявляет — FScopeLock SourceScopeLock(&SourceStorage.StorageMutex);
1983 Объявляет — FScopeLock DestinationScopeLock(&DestinationStorage.StorageMutex);
1985 Объявляет — constexpr bool bIsPairAttributeKey = std::is_same_v<T, TPair<FAttributeKey, FAttributeKey>>;
1987 Перебор — for (const T& AttributeKey : AttributeKeys)
1989   Объявляет — const FAttributeStorage::FAttributeAllocationInfo* SourceAttributeInfo = nullptr;
1991   Если (bIsPairAttributeKey)
1993     Записывает в SourceAttributeInfo значение SourceStorage.AttributeAllocationTable.Find(AttributeKey.Key)
1995   Иначе
1997     Записывает в SourceAttributeInfo значение SourceStorage.AttributeAllocationTable.Find(AttributeKey)
2000   Если (SourceAttributeInfo)
2002     Объявляет — bool bSkipAttribute = false;
2003     Перебор — for (uint64 Offset : SourceAttributeInfo->Offsets)
2005       Если (!SourceStorage.AttributeStorage.IsValidIndex(Offset))
2008         Записывает в bSkipAttribute значение true
2009         Выходит из ближайшего цикла или switch — break;
2012     Если (bSkipAttribute)
2014       Переходит к следующей итерации — continue;
2017     Объявляет — const EAttributeTypes SourceValueType = SourceAttributeInfo->Type;
2018     Объявляет — const TArray<uint64>& SourceValueSizes = SourceAttributeInfo->Sizes;
2021     Объявляет — FAttributeStorage::FAttributeAllocationInfo* DestinationAttributeInfo = nullptr;
2022     Если (bIsPairAttributeKey)
2024       Записывает в DestinationAttributeInfo значение DestinationStorage.AttributeAllocationTable.Find(AttributeKey.Key)
2027       Если (!DestinationAttributeInfo)
2029         Записывает в DestinationAttributeInfo значение DestinationStorage.AttributeAllocationTable.Find(AttributeKey.Value)
2032     Иначе
2034       Записывает в DestinationAttributeInfo значение DestinationStorage.AttributeAllocationTable.Find(AttributeKey)
2037     Если (DestinationAttributeInfo)
2039       Если (DestinationAttributeInfo->Type != SourceValueType)
2042         Переходит к следующей итерации — continue;
2044       Если (DestinationAttributeInfo->Sizes != SourceValueSizes)
2047         Переходит к следующей итерации — continue;
2050       Перебор — for (uint64 Offset : DestinationAttributeInfo->Offsets)
2052         Если (!DestinationStorage.AttributeStorage.IsValidIndex(Offset))
2055           Записывает в bSkipAttribute значение true
2056           Выходит из ближайшего цикла или switch — break;
2059       Если (bSkipAttribute)
2061         Переходит к следующей итерации — continue;
2064     Иначе
2066       Если (bIsPairAttributeKey)
2068         Записывает в DestinationAttributeInfo значение &DestinationStorage.AttributeAllocationTable.Add(AttributeKey.Value)
2070       Иначе
2072         Записывает в DestinationAttributeInfo значение &DestinationStorage.AttributeAllocationTable.Add(AttributeKey)
2074       Записывает в DestinationAttributeInfo->Type значение SourceValueType
2075       Записывает в DestinationAttributeInfo->Sizes значение SourceValueSizes
2077       Вызывает DestinationAttributeInfo->Offsets.Reset(DestinationAttributeInfo->Sizes.Num())
2078       Перебор — for (uint64 Size : DestinationAttributeInfo->Sizes)
2080         Вызывает DestinationAttributeInfo->Offsets.Add(DestinationStorage.AttributeStorage.AddZeroed(Size))
2085     Записывает в DestinationAttributeInfo->Property значение SourceAttributeInfo->Property
2087     Записывает в DestinationAttributeInfo->Hash значение SourceAttributeInfo->Hash
2090     Цикл — for (int32 AllocIndex = 0; AllocIndex < SourceValueSizes.Num(); ++AllocIndex)
2092       Объявляет — const uint8* SourceStorageData = SourceStorage.AttributeStorage.GetData();
2093       Объявляет — uint8* DestinationStorageData = DestinationStorage.AttributeStorage.GetData();
2094       Вызывает FMemory::Memcpy( &DestinationStorageData[DestinationAttributeInfo->Offsets[AllocIndex]], &SourceStorageData[SourceAttributeInfo->Offsets[AllocIndex]], SourceValueSizes[AllocIndex] )
2103 Вызывает DestinationStorage.UpdateAllocationCount()
```

<a id="sym-1447384"></a>

## UE::Interchange::FAttributeStorage::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2106 · function

```
void UE::Interchange::FAttributeStorage::CopyStorageAttributes(const FAttributeStorage & SourceStorage,FAttributeStorage & DestinationStorage,const TArray<TPair<FAttributeKey,FAttributeKey>> & AttributeKeys)
```

Передаёт управление CopyStorageAttributesInternal с аргументами SourceStorage, DestinationStorage, AttributeKeys. Сам вызов записан как отдельная инструкция.

AST · строки 2106–2109

```
2108 Вызывает CopyStorageAttributesInternal(SourceStorage, DestinationStorage, AttributeKeys)
```

<a id="sym-1447385"></a>

## UE::Interchange::FAttributeStorage::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2111 · function

```
void UE::Interchange::FAttributeStorage::CopyStorageAttributes(const FAttributeStorage & SourceStorage,FAttributeStorage & DestinationStorage,const TArray<FAttributeKey> & AttributeKeys)
```

Передаёт управление CopyStorageAttributesInternal с аргументами SourceStorage, DestinationStorage, AttributeKeys. Сам вызов записан как отдельная инструкция.

AST · строки 2111–2114

```
2113 Вызывает CopyStorageAttributesInternal(SourceStorage, DestinationStorage, AttributeKeys)
```

<a id="sym-1447386"></a>

## UE::Interchange::FAttributeStorage::SetDefragRatio

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2116 · function

```
void UE::Interchange::FAttributeStorage::SetDefragRatio(const float InDefragRatio)
```

AST · строки 2116–2121

```
2118 Объявляет — FScopeLock ScopeLock(&StorageMutex);
2119 Записывает в DefragRatio значение InDefragRatio
2120 Вызывает DefragInternal()
```

<a id="sym-1447387"></a>

## UE::Interchange::FAttributeStorage::Reserve

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2123 · function

```
void UE::Interchange::FAttributeStorage::Reserve(int64 NewAttributeCount,int64 NewStorageSize)
```

AST · строки 2123–2135

```
2125 Если (NewAttributeCount > 0)
2127   Объявляет — const int64 ReserveCount = AttributeAllocationTable.Num() + NewAttributeCount;
2128   Вызывает AttributeAllocationTable.Reserve(ReserveCount)
2130 Если (NewStorageSize > 0)
2132   Объявляет — const int64 ReserveCount = AttributeStorage.Num() + NewStorageSize;
2133   Вызывает AttributeStorage.Reserve(ReserveCount)
```

<a id="sym-1447388"></a>

## UE::Interchange::FAttributeStorage::SetAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2138 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::SetAttribute(const FAttributeKey & ElementAttributeKey,const T & Value)
```

AST · строки 2138–2142

```
2140 Объявляет — FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
2141 Возвращает SetAttribute(AttributeAllocationInfo, Value)
```

<a id="sym-1447389"></a>

## UE::Interchange::FAttributeStorage::GetFStringViewAttributeFromStorage

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2144 · function

```
const FStringView UE::Interchange::FAttributeStorage::GetFStringViewAttributeFromStorage(const uint8 * StorageData,const FAttributeAllocationInfo * AttributeAllocationInfo,int32 ElementIndex) const
```

AST · строки 2144–2162

```
2146 Если (!ensure(AttributeAllocationInfo->Sizes.IsValidIndex(ElementIndex)) || !ensure(AttributeAllocationInfo->Offsets.IsValidIndex(ElementIndex)))
2148   Возвращает {}
2151 Объявляет — const uint64 NumberOfChar = AttributeAllocationInfo->Sizes[ElementIndex] / sizeof(TCHAR);
2152 Вызывает check(NumberOfChar > 0)
2155 Если (NumberOfChar <= 1)
2157   Возвращает FStringView()
2160 Объявляет — const TCHAR* StringContents = reinterpret_cast<const TCHAR*>(&StorageData[AttributeAllocationInfo->Offsets[ElementIndex]]);
2161 Возвращает FStringView(StringContents, int32(NumberOfChar - 1))
```

<a id="sym-1447390"></a>

## UE::Interchange::FAttributeStorage::MultiSizeSetAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2171 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::MultiSizeSetAttribute(FAttributeAllocationInfo * AttributeAllocationInfo,int32 TargetAllocationIndex,const MultiSizeType & Value,const void * SourceDataPtr,bool & bOutNeedsDefrag)
```

AST · строки 2171–2258

```
2179 Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<MultiSizeType>::GetType();
2180 Объявляет — const uint64 ValueSize = GetValueSizeInternal(Value);
2182 Если (!AttributeAllocationInfo)
2184   Возвращает EAttributeStorageResult::Operation_Error_CannotFoundKey
2189 Если (TIsStringType<MultiSizeType>)
2192   Операция — static_assert(std::is_same_v<MultiSizeType, FString>);
2194   Объявляет — const static TSet<EAttributeTypes> AllowedTypes = { EAttributeTypes::String, EAttributeTypes::StringArray, EAttributeTypes::Name, EAttributeTypes::NameArray, EAttributeTypes::SoftObjectPath, EAttributeTypes::SoftObjectPathArray, EAttributeTypes::InterchangeLODMeshData, EAttributeTypes::InterchangeLODMeshDataArray };
2204   Если (!AllowedTypes.Contains(ValueType))
2206     Возвращает EAttributeStorageResult::Operation_Error_WrongType
2210 Иначе
2210   Если (AttributeAllocationInfo->Type != ValueType && !(AttributeAllocationInfo->Type == EAttributeTypes::InterchangeLODMeshData || AttributeAllocationInfo->Type == EAttributeTypes::InterchangeLODMeshDataArray))
2212     Возвращает EAttributeStorageResult::Operation_Error_WrongType
2217 Если (!SourceDataPtr && ValueSize > 0)
2219   Возвращает EAttributeStorageResult::Operation_Error_InvalidMultiSizeValueData
2223 Если (TargetAllocationIndex >= AttributeAllocationInfo->Sizes.Num())
2225   Вызывает AttributeAllocationInfo->Sizes.SetNumZeroed(TargetAllocationIndex + 1)
2226   Вызывает AttributeAllocationInfo->Offsets.SetNumZeroed(TargetAllocationIndex + 1)
2230 Если (ValueSize > AttributeAllocationInfo->Sizes[TargetAllocationIndex])
2232   Обновляет FragmentedMemoryCost операцией += с AttributeAllocationInfo->Sizes[TargetAllocationIndex]
2233   Записывает в bOutNeedsDefrag значение true
2235   Записывает в AttributeAllocationInfo->Sizes[TargetAllocationIndex] значение ValueSize
2236   Записывает в AttributeAllocationInfo->Offsets[TargetAllocationIndex] значение AttributeStorage.AddZeroed(ValueSize)
2238 Иначе
2241   Обновляет FragmentedMemoryCost операцией += с AttributeAllocationInfo->Sizes[TargetAllocationIndex] - ValueSize
2242   Записывает в bOutNeedsDefrag значение true
2244   Записывает в AttributeAllocationInfo->Sizes[TargetAllocationIndex] значение ValueSize
2247 Если (ValueSize > 0)
2249   Объявляет — uint8* StorageData = AttributeStorage.GetData();
2250   Вызывает FMemory::Memcpy( &StorageData[AttributeAllocationInfo->Offsets[TargetAllocationIndex]], SourceDataPtr, ValueSize )
2257 Возвращает EAttributeStorageResult::Operation_Success
```

<a id="sym-1447391"></a>

## UE::Interchange::FAttributeStorage::GenericArrayGetAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2261 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GenericArrayGetAttribute(const FAttributeKey & ElementAttributeKey,ArrayType & OutValue) const
```

AST с фрагментами · строки 2261–2382

```
2264 Объявляет — FScopeLock ScopeLock(&StorageMutex);
2266 Операция — static_assert(TIsTArray<ArrayType>::Value);
2268 Объявляет — const FAttributeAllocationInfo* AttributeAllocationInfo = AttributeAllocationTable.Find(ElementAttributeKey);
2269 Если (AttributeAllocationInfo)
2271   Если (AttributeAllocationInfo->Type != TAttributeTypeTraitsInternal<ArrayType>::GetType())
2273     Возвращает EAttributeStorageResult::Operation_Error_WrongType
2275   Если (AttributeAllocationInfo->Offsets.Num() != AttributeAllocationInfo->Sizes.Num())
2278     Возвращает EAttributeStorageResult::Operation_Error_WrongSize
2280   Перебор — for (uint64 Offset : AttributeAllocationInfo->Offsets)
2282     Если (!AttributeStorage.IsValidIndex(Offset))
2284       Возвращает EAttributeStorageResult::Operation_Error_AttributeAllocationCorrupted
2288 Иначе
2291   Возвращает EAttributeStorageResult::Operation_Error_CannotFoundKey
2294 Объявляет — constexpr bool bOneAllocationPerElement = TIsArrayOfStringType<ArrayType>;
2295 Если (bOneAllocationPerElement)
2297   Объявляет — const uint64 NumAllocations = AttributeAllocationInfo->Sizes.Num();
2298   Объявляет — const uint64 NumElements = NumAllocations;
2300   Объявляет — const uint8* StorageData = AttributeStorage.GetData();
2302   Вызывает OutValue.SetNum(NumElements)
2303   Цикл — for (int32 AllocIndex = 0; AllocIndex < NumAllocations; ++AllocIndex)
2305     Если (TIsStringType<typename ArrayType::ElementType>)
2307       Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(StorageData, AttributeAllocationInfo, AllocIndex);
2308       Обновляет OutValue[AllocIndex] операцией = typename с ArrayType::ElementType{ValueView}
2310     Иначе
2313       Вызывает ensureMsgf(false, TEXT("Actual nested TArrays are not supported!"))
2317 Иначе
2317   Если (std::is_same_v<ArrayType, TArray<FInterchangeLODMeshData>>)
2319     Объявляет — const uint64 NumAllocations = AttributeAllocationInfo->Sizes.Num();
2321     Объявляет — const constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
2322     Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
2323     Вызывает ensure(NumAllocations % NumberOfAttributes == 0)
2325     Объявляет — const uint64 NumElements = NumAllocations / NumberOfAttributes;
2326     Вызывает OutValue.SetNum(NumElements)
2328     Объявляет — const uint8* StorageData = AttributeStorage.GetData();
2330     Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
2334       Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(StorageData, AttributeAllocationInfo, ElementIndex * NumberOfAttributes);
2335       Записывает в OutValue[ElementIndex].MeshUid значение ValueView
2340       Объявляет — const FStringView ValueView = GetFStringViewAttributeFromStorage(StorageData, AttributeAllocationInfo, ElementIndex * NumberOfAttributes + 1);
2341       Записывает в OutValue[ElementIndex].SceneNodeName значение ValueView
2346       Объявляет — const int32 AllocationIndex = (ElementIndex * NumberOfAttributes) + 2;
2347       Объявляет — const uint8* SourceBytes = &StorageData[AttributeAllocationInfo->Offsets[AllocationIndex]];
2348       Объявляет — const uint64 AllocationSize = AttributeAllocationInfo->Sizes[AllocationIndex];
2349       Вызывает FMemory::Memcpy(&OutValue[ElementIndex].Transform, SourceBytes, AllocationSize)
2354       Объявляет — const int32 AllocationIndex = (ElementIndex * NumberOfAttributes) + 3;
2355       Объявляет — const uint8* SourceBytes = &StorageData[AttributeAllocationInfo->Offsets[AllocationIndex]];
2356       Объявляет — const uint64 AllocationSize = AttributeAllocationInfo->Sizes[AllocationIndex];
2357       Вызывает FMemory::Memcpy(&OutValue[ElementIndex].GeometricTransform, SourceBytes, AllocationSize)
2361   Иначе
2363     Объявляет — const uint64 NumAllocations = AttributeAllocationInfo->Sizes.Num();
2364     Вызывает ensure(NumAllocations <= 1)
2366     Если (NumAllocations == 0 || AttributeAllocationInfo->Sizes[0] == 0)
2368       Вызывает OutValue.Empty()
2369       Возвращает EAttributeStorageResult::Operation_Success
2372     Объявляет — const uint64 AllocationSize = AttributeAllocationInfo->Sizes[0];
2373     Объявляет — const uint64 NumElements = AllocationSize / ArrayType::GetTypeSize();
2374     Вызывает OutValue.SetNumUninitialized(NumElements)
2376     Объявляет — const uint8* StorageData = AttributeStorage.GetData();
2377     Объявляет — const uint8* SourceBytes = &StorageData[AttributeAllocationInfo->Offsets[0]];
2378     Вызывает FMemory::Memcpy(OutValue.GetData(), SourceBytes, AllocationSize)
2381 Возвращает EAttributeStorageResult::Operation_Success
```

<a id="sym-1447392"></a>

## UE::Interchange::FAttributeStorage::DefragInternal

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2385 · function

```
void UE::Interchange::FAttributeStorage::DefragInternal()
```

AST · строки 2385–2522

```
2389 Если (FragmentedMemoryCost < 11 || FragmentedMemoryCost < AttributeStorage.Num() * DefragRatio)
2391   Завершает вызов без значения
2396 Операция — struct FLinearAllocation { FAttributeKey Key; uint32 Index; uint64 Offset; uint64 Size; }
2403 Объявляет — TArray<FLinearAllocation> LinearAllocations;
2404 Вызывает LinearAllocations.Reserve(AttributeAllocationTable.Num())
2405 Перебор — for (const TPair<FAttributeKey, FAttributeAllocationInfo>& Pair : AttributeAllocationTable)
2407   Объявляет — const FAttributeKey& AllocKey = Pair.Key;
2408   Объявляет — const FAttributeAllocationInfo& AllocInfo = Pair.Value;
2410   Объявляет — int32 NumAllocs = AllocInfo.Sizes.Num();
2411   Если (!ensure(NumAllocs == AllocInfo.Offsets.Num()))
2413     Завершает вызов без значения
2416   Цикл — for (int32 AllocIndex = 0; AllocIndex < NumAllocs; ++AllocIndex)
2418     Объявляет — FLinearAllocation& LinearAlloc = LinearAllocations.Emplace_GetRef();
2419     Записывает в LinearAlloc.Key значение AllocKey
2420     Записывает в LinearAlloc.Index значение AllocIndex
2421     Записывает в LinearAlloc.Offset значение AllocInfo.Offsets[AllocIndex]
2422     Записывает в LinearAlloc.Size значение AllocInfo.Sizes[AllocIndex]
2427 Вызывает LinearAllocations.Sort([](const FLinearAllocation& A, const FLinearAllocation& B) { if (A.Offset == B.Offset) { return A.Size < B.Size; } return A.Offset < B.Offset; })
2437 Объявляет — uint8* StorageData = AttributeStorage.GetData();
2439 Объявляет — uint64 HandledAllocations = 0;
2441 Объявляет — uint64 CurrentOffset = 0;
2443 Объявляет — bool bBuildBlock = false;
2445 Объявляет — uint64 MemmoveBlockStart = 0;
2447 Объявляет — uint64 MemmoveBlockCurrentOffset = 0;
2448 Объявляет — const uint64 NumAllocations = LinearAllocations.Num();
2449 Перебор — for (FLinearAllocation& LinearAllocation : LinearAllocations)
2451   Операция — HandledAllocations++
2452   Объявляет — const bool bLast = HandledAllocations == NumAllocations;
2454   Если (LinearAllocation.Offset == CurrentOffset)
2456     Обновляет CurrentOffset операцией += с LinearAllocation.Size
2457     Переходит к следующей итерации — continue;
2459   Вызывает check(CurrentOffset < LinearAllocation.Offset)
2460   Если (!bBuildBlock)
2462     Записывает в bBuildBlock значение true
2463     Записывает в MemmoveBlockStart значение LinearAllocation.Offset
2464     Записывает в LinearAllocation.Offset значение CurrentOffset
2465     Записывает в MemmoveBlockCurrentOffset значение MemmoveBlockStart + LinearAllocation.Size
2467   Иначе
2469     Если (LinearAllocation.Offset == MemmoveBlockCurrentOffset)
2471       Обновляет LinearAllocation.Offset операцией -= с MemmoveBlockStart - CurrentOffset
2472       Обновляет MemmoveBlockCurrentOffset операцией += с LinearAllocation.Size
2474     Иначе
2476       Объявляет — const uint64 BlockSize = MemmoveBlockCurrentOffset - MemmoveBlockStart;
2478       Вызывает FMemory::Memmove(&StorageData[CurrentOffset], &StorageData[MemmoveBlockStart], BlockSize)
2479       Обновляет CurrentOffset операцией += с BlockSize
2481       Записывает в MemmoveBlockStart значение LinearAllocation.Offset
2482       Записывает в LinearAllocation.Offset значение CurrentOffset
2483       Записывает в MemmoveBlockCurrentOffset значение MemmoveBlockStart + LinearAllocation.Size
2488   Если (bLast)
2490     Объявляет — const uint64 BlockSize = MemmoveBlockCurrentOffset - MemmoveBlockStart;
2492     Вызывает FMemory::Memmove(&StorageData[CurrentOffset], &StorageData[MemmoveBlockStart], BlockSize)
2493     Объявляет — const uint64 RemoveStartIndex = CurrentOffset + BlockSize;
2494     Объявляет — const uint64 RemoveCount = AttributeStorage.Num() - RemoveStartIndex;
2496     Вызывает AttributeStorage.RemoveAt(RemoveStartIndex, RemoveCount)
2501 Записывает в AllocationCount значение LinearAllocations.Num()
2504 Записывает в FragmentedMemoryCost значение 0
2507 Вызывает AttributeAllocationTable.Compact()
2510 Перебор — for (const FLinearAllocation& Alloc : LinearAllocations)
2512   Объявляет — FAttributeAllocationInfo* FoundInfo = AttributeAllocationTable.Find(Alloc.Key);
2513   Если (ensure(FoundInfo))
2515     Если (ensure(FoundInfo->Sizes.IsValidIndex(Alloc.Index) && FoundInfo->Offsets.IsValidIndex(Alloc.Index)))
2517       Записывает в FoundInfo->Sizes[Alloc.Index] значение Alloc.Size
2518       Записывает в FoundInfo->Offsets[Alloc.Index] значение Alloc.Offset
```

<a id="sym-1447393"></a>

## UE::Interchange::FAttributeStorage::DefragInternal::__anonec3b746f0102

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2428 · function

```
UE::Interchange::FAttributeStorage::DefragInternal::__anonec3b746f0102(const FLinearAllocation& A, const FLinearAllocation& B)
```

Лямбда AST · строки 2428–2435

```
2427 Захват лямбды — []
2429 Если (A.Offset == B.Offset)
2431   Возвращает A.Size < B.Size
2434 Возвращает A.Offset < B.Offset
```

<a id="sym-1447394"></a>

## UE::Interchange::FAttributeStorage::SetAttribute

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2525 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::SetAttribute(FAttributeAllocationInfo * AttributeAllocationInfo,const T & Value)
```

AST · строки 2525–2726

```
2527 Операция — static_assert(TAttributeTypeTraitsInternal<T>::GetType() != EAttributeTypes::None, "T is not a supported type for the attributes. Check EAttributeTypes for the supported types");
2528 Операция — static_assert(!TIsEnum<T>::Value && !TIsTEnumAsByte<T>::Value, "This function should only be instantiated for enum underlying types.");
2530 Если (!AttributeAllocationInfo)
2532   Возвращает EAttributeStorageResult::Operation_Error_CannotFoundKey
2535 Объявляет — FScopeLock ScopeLock(&StorageMutex);
2537 Объявляет — bool bNeedsDefrag = false;
2539 Объявляет — EAttributeStorageResult Result = EAttributeStorageResult::Operation_Success;
2540 Если (TIsArrayOfStringType<T>)
2542   Обновляет AllocationCount операцией -= с AttributeAllocationInfo->Sizes.Num()
2543   Обновляет AllocationCount операцией += с Value.Num()
2546   Цикл — for (int32 Index = AttributeAllocationInfo->Sizes.Num() - 1; Index >= Value.Num(); --Index)
2548     Обновляет FragmentedMemoryCost операцией += с AttributeAllocationInfo->Sizes[Index]
2549     Записывает в bNeedsDefrag значение true
2551   Вызывает AttributeAllocationInfo->Sizes.SetNum(Value.Num())
2552   Вызывает AttributeAllocationInfo->Offsets.SetNum(Value.Num())
2555   Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
2557     Если (std::is_same_v<typename T::ElementType, FString>)
2559       Объявляет — const FString& Element = Value[Index];
2560       Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index, Element, (uint8*)(*Element), bNeedsDefrag)
2562     Иначе
2564       Объявляет — const FString& Element = Value[Index].ToString();
2565       Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index, Element, (uint8*)(*Element), bNeedsDefrag)
2568     Если (Result != EAttributeStorageResult::Operation_Success)
2570       Выходит из ближайшего цикла или switch — break;
2574 Иначе
2574   Если (TIsTArray<T>::Value)
2576     Если (std::is_same_v<T, TArray<FInterchangeLODMeshData>>)
2578       Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
2580       Если (AttributeAllocationInfo->Type != ValueType)
2582         Записывает в Result значение EAttributeStorageResult::Operation_Error_WrongType
2584       Если (Result == EAttributeStorageResult::Operation_Success)
2586         Объявляет — constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
2587         Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
2589         Объявляет — const int32 NumOfAllocations = Value.Num() * NumberOfAttributes;
2590         Обновляет AllocationCount операцией -= с AttributeAllocationInfo->Sizes.Num()
2591         Обновляет AllocationCount операцией += с NumOfAllocations
2594         Цикл — for (int32 Index = AttributeAllocationInfo->Sizes.Num() - 1; Index >= NumOfAllocations; --Index)
2596           Обновляет FragmentedMemoryCost операцией += с AttributeAllocationInfo->Sizes[Index]
2597           Записывает в bNeedsDefrag значение true
2599         Вызывает AttributeAllocationInfo->Sizes.SetNum(NumOfAllocations)
2600         Вызывает AttributeAllocationInfo->Offsets.SetNum(NumOfAllocations)
2602         Объявляет — int32 Index = 0;
2603         Перебор — for (const FInterchangeLODMeshData& InterchangeLODMesh : Value)
2606           Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index++, InterchangeLODMesh.MeshUid, (uint8*)(*InterchangeLODMesh.MeshUid), bNeedsDefrag)
2609           Если (Result == EAttributeStorageResult::Operation_Success)
2611             Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index++, InterchangeLODMesh.SceneNodeName, (uint8*)(*InterchangeLODMesh.SceneNodeName), bNeedsDefrag)
2615           Если (Result == EAttributeStorageResult::Operation_Success)
2617             Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index++, InterchangeLODMesh.Transform, &InterchangeLODMesh.Transform, bNeedsDefrag)
2621           Если (Result == EAttributeStorageResult::Operation_Success)
2623             Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, Index++, InterchangeLODMesh.GeometricTransform, &InterchangeLODMesh.GeometricTransform, bNeedsDefrag)
2628     Иначе
2630       Объявляет — const int32 TargetAllocationIndex = 0;
2631       Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, TargetAllocationIndex, Value, (uint8*)(Value.GetData()), bNeedsDefrag)
2634   Иначе
2634     Если (std::is_same_v<T, FString>)
2636       Объявляет — const int32 TargetAllocationIndex = 0;
2637       Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, TargetAllocationIndex, Value, (uint8*)(*Value), bNeedsDefrag)
2639     Иначе
2639       Если (std::is_same_v<T, FName> || std::is_same_v<T, FSoftObjectPath>)
2642         Объявляет — const int32 TargetAllocationIndex = 0;
2643         Объявляет — FString ValueStr = Value.ToString();
2644         Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, TargetAllocationIndex, ValueStr, (uint8*)(*ValueStr), bNeedsDefrag)
2646       Иначе
2646         Если (std::is_same_v<T, FInterchangeLODMeshData>)
2648           Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
2650           Если (AttributeAllocationInfo->Type != ValueType)
2652             Записывает в Result значение EAttributeStorageResult::Operation_Error_WrongType
2654           Если (Result == EAttributeStorageResult::Operation_Success)
2656             Объявляет — const constexpr int32 NumberOfAttributes = FInterchangeLODMeshData::NumberOfAttributes();
2657             Операция — static_assert(NumberOfAttributes == 4, "Unexpected number of attributes on FInterchangeLODMeshData. Please update attribute parsing in scope.");
2659             Обновляет AllocationCount операцией -= с AttributeAllocationInfo->Sizes.Num()
2660             Обновляет AllocationCount операцией += с NumberOfAttributes
2663             Цикл — for (int32 Index = AttributeAllocationInfo->Sizes.Num() - 1; Index >= NumberOfAttributes; --Index)
2665               Обновляет FragmentedMemoryCost операцией += с AttributeAllocationInfo->Sizes[Index]
2666               Записывает в bNeedsDefrag значение true
2668             Вызывает AttributeAllocationInfo->Sizes.SetNum(NumberOfAttributes)
2669             Вызывает AttributeAllocationInfo->Offsets.SetNum(NumberOfAttributes)
2672             Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, 0, Value.MeshUid, (uint8*)(*Value.MeshUid), bNeedsDefrag)
2673             Если (Result == EAttributeStorageResult::Operation_Success)
2675               Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, 1, Value.SceneNodeName, (uint8*)(*Value.SceneNodeName), bNeedsDefrag)
2679             Если (Result == EAttributeStorageResult::Operation_Success)
2681               Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, 2, Value.Transform, &Value.Transform, bNeedsDefrag)
2685             Если (Result == EAttributeStorageResult::Operation_Success)
2687               Записывает в Result значение MultiSizeSetAttribute(AttributeAllocationInfo, 3, Value.GeometricTransform, &Value.GeometricTransform, bNeedsDefrag)
2691         Иначе
2693           Объявляет — const EAttributeTypes ValueType = TAttributeTypeTraitsInternal<T>::GetType();
2694           Объявляет — const uint64 ValueSize = GetValueSizeInternal(Value);
2696           Если (AttributeAllocationInfo->Type != ValueType)
2698             Записывает в Result значение EAttributeStorageResult::Operation_Error_WrongType
2700           Если (!ensure(AttributeAllocationInfo->Sizes.Num() == 1) || AttributeAllocationInfo->Sizes[0] != ValueSize)
2702             Записывает в Result значение EAttributeStorageResult::Operation_Error_WrongSize
2704           Если (!ensure(AttributeAllocationInfo->Offsets.Num() == 1) || !AttributeStorage.IsValidIndex(AttributeAllocationInfo->Offsets[0]))
2706             Записывает в Result значение EAttributeStorageResult::Operation_Error_AttributeAllocationCorrupted
2709           Если (Result == EAttributeStorageResult::Operation_Success)
2711             Объявляет — uint8* StorageData = AttributeStorage.GetData();
2712             Вызывает FMemory::Memcpy(&StorageData[AttributeAllocationInfo->Offsets[0]], &Value, ValueSize)
2716 Вызывает UpdateAllocationInfoHash(*AttributeAllocationInfo)
2720 Если (bNeedsDefrag)
2722   Вызывает DefragInternal()
2725 Возвращает Result
```

<a id="sym-1447395"></a>

## UE::Interchange::FAttributeStorage::UpdateAllocationInfoHash

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2728 · function

```
void UE::Interchange::FAttributeStorage::UpdateAllocationInfoHash(FAttributeStorage::FAttributeAllocationInfo & AllocationInfo)
```

AST · строки 2728–2748

```
2730 Вызывает ensure(AllocationInfo.Offsets.Num() == AllocationInfo.Sizes.Num())
2732 Объявляет — const uint8* StorageData = AttributeStorage.GetData();
2734 Объявляет — FSHA1 Sha;
2735 Цикл — for (int32 AllocIndex = 0; AllocIndex < AllocationInfo.Sizes.Num(); ++AllocIndex)
2737   Вызывает Sha.Update( &StorageData[AllocationInfo.Offsets[AllocIndex]], AllocationInfo.Sizes[AllocIndex] )
2742 Вызывает Sha.Final()
2745 Объявляет — uint32 Hash[5];
2746 Вызывает Sha.GetHash(reinterpret_cast<uint8*>(Hash))
2747 Записывает в AllocationInfo.Hash значение FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1447396"></a>

## UE::Interchange::FAttributeStorage::UpdateAllocationCount

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2750 · function

```
void UE::Interchange::FAttributeStorage::UpdateAllocationCount()
```

AST · строки 2750–2757

```
2752 Записывает в AllocationCount значение 0
2753 Перебор — for (const TPair<FAttributeKey, FAttributeAllocationInfo>& Pair : AttributeAllocationTable)
2755   Обновляет AllocationCount операцией += с Pair.Value.Sizes.Num()
```

<a id="sym-1447397"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2771 · prototype

```
UE::Interchange::SPECIALIZE(bool)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447398"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2772 · prototype

```
UE::Interchange::SPECIALIZE(FColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447399"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2773 · prototype

```
UE::Interchange::SPECIALIZE(FDateTime)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447400"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2774 · prototype

```
UE::Interchange::SPECIALIZE(double)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447401"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2775 · prototype

```
UE::Interchange::SPECIALIZE(float)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447402"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2776 · prototype

```
UE::Interchange::SPECIALIZE(FGuid)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447403"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2777 · prototype

```
UE::Interchange::SPECIALIZE(int8)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447404"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2778 · prototype

```
UE::Interchange::SPECIALIZE(int16)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447405"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2779 · prototype

```
UE::Interchange::SPECIALIZE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447406"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2780 · prototype

```
UE::Interchange::SPECIALIZE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447407"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2781 · prototype

```
UE::Interchange::SPECIALIZE(FIntRect)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447408"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2782 · prototype

```
UE::Interchange::SPECIALIZE(FLinearColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447409"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2783 · prototype

```
UE::Interchange::SPECIALIZE(FName)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447410"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2784 · prototype

```
UE::Interchange::SPECIALIZE(FRandomStream)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447411"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2785 · prototype

```
UE::Interchange::SPECIALIZE(FTimespan)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447412"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2786 · prototype

```
UE::Interchange::SPECIALIZE(FString)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447413"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2787 · prototype

```
UE::Interchange::SPECIALIZE(FTwoVectors)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447414"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2788 · prototype

```
UE::Interchange::SPECIALIZE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447415"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2789 · prototype

```
UE::Interchange::SPECIALIZE(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447416"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2790 · prototype

```
UE::Interchange::SPECIALIZE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447417"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2791 · prototype

```
UE::Interchange::SPECIALIZE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447418"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2792 · prototype

```
UE::Interchange::SPECIALIZE(FVector2D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447419"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2793 · prototype

```
UE::Interchange::SPECIALIZE(FIntPoint)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447420"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2794 · prototype

```
UE::Interchange::SPECIALIZE(FIntVector)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447421"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2795 · prototype

```
UE::Interchange::SPECIALIZE(FVector2DHalf)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447422"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2796 · prototype

```
UE::Interchange::SPECIALIZE(FFloat16)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447423"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2797 · prototype

```
UE::Interchange::SPECIALIZE(FOrientedBox)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447424"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2798 · prototype

```
UE::Interchange::SPECIALIZE(FFrameNumber)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447425"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2799 · prototype

```
UE::Interchange::SPECIALIZE(FFrameRate)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447426"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2800 · prototype

```
UE::Interchange::SPECIALIZE(FFrameTime)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447427"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2801 · prototype

```
UE::Interchange::SPECIALIZE(FSoftObjectPath)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447428"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2802 · prototype

```
UE::Interchange::SPECIALIZE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447429"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2803 · prototype

```
UE::Interchange::SPECIALIZE(FMatrix44d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447430"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2804 · prototype

```
UE::Interchange::SPECIALIZE(FPlane4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447431"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2805 · prototype

```
UE::Interchange::SPECIALIZE(FPlane4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447432"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2806 · prototype

```
UE::Interchange::SPECIALIZE(FQuat4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447433"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2807 · prototype

```
UE::Interchange::SPECIALIZE(FQuat4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447434"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2808 · prototype

```
UE::Interchange::SPECIALIZE(FRotator3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447435"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2809 · prototype

```
UE::Interchange::SPECIALIZE(FRotator3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447436"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2810 · prototype

```
UE::Interchange::SPECIALIZE(FTransform3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447437"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2811 · prototype

```
UE::Interchange::SPECIALIZE(FTransform3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447438"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2812 · prototype

```
UE::Interchange::SPECIALIZE(FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447439"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2813 · prototype

```
UE::Interchange::SPECIALIZE(FVector3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447440"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2814 · prototype

```
UE::Interchange::SPECIALIZE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447441"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2815 · prototype

```
UE::Interchange::SPECIALIZE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447442"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2816 · prototype

```
UE::Interchange::SPECIALIZE(FVector4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447443"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2817 · prototype

```
UE::Interchange::SPECIALIZE(FBox2f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447444"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2818 · prototype

```
UE::Interchange::SPECIALIZE(FBox2D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447445"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2819 · prototype

```
UE::Interchange::SPECIALIZE(FBox3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447446"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2820 · prototype

```
UE::Interchange::SPECIALIZE(FBox3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447447"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2821 · prototype

```
UE::Interchange::SPECIALIZE(FBoxSphereBounds3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447448"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2822 · prototype

```
UE::Interchange::SPECIALIZE(FBoxSphereBounds3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447449"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2823 · prototype

```
UE::Interchange::SPECIALIZE(FSphere3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447450"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2824 · prototype

```
UE::Interchange::SPECIALIZE(FSphere3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447451"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2826 · prototype

```
UE::Interchange::SPECIALIZE(TArray<bool>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447452"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2827 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447453"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2828 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FDateTime>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447454"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2829 · prototype

```
UE::Interchange::SPECIALIZE(TArray<double>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447455"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2830 · prototype

```
UE::Interchange::SPECIALIZE(TArray<float>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447456"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2831 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FGuid>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447457"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2832 · prototype

```
UE::Interchange::SPECIALIZE(TArray<int8>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447458"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2833 · prototype

```
UE::Interchange::SPECIALIZE(TArray<int16>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447459"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2834 · prototype

```
UE::Interchange::SPECIALIZE(TArray<int32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447460"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2835 · prototype

```
UE::Interchange::SPECIALIZE(TArray<int64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447461"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2836 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FIntRect>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447462"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2837 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FLinearColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447463"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2838 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FName>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447464"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2839 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FRandomStream>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447465"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2840 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FTimespan>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447466"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2841 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FString>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447467"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2842 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FTwoVectors>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447468"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2843 · prototype

```
UE::Interchange::SPECIALIZE(TArray<uint8>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447469"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2844 · prototype

```
UE::Interchange::SPECIALIZE(TArray64<uint8>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447470"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2845 · prototype

```
UE::Interchange::SPECIALIZE(TArray<uint16>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447471"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2846 · prototype

```
UE::Interchange::SPECIALIZE(TArray<uint32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447472"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2847 · prototype

```
UE::Interchange::SPECIALIZE(TArray<uint64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447473"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2848 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector2D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447474"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2849 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FIntPoint>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447475"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2850 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FIntVector>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447476"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2851 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector2DHalf>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447477"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2852 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FFloat16>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447478"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2853 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FOrientedBox>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447479"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2854 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FFrameNumber>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447480"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2855 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FFrameRate>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447481"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2856 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FFrameTime>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447482"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2857 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FSoftObjectPath>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447483"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2858 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FMatrix44f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447484"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2859 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FMatrix44d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447485"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2860 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FPlane4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447486"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2861 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FPlane4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447487"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2862 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FQuat4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447488"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2863 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FQuat4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447489"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2864 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FRotator3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447490"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2865 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FRotator3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447491"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2866 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FTransform3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447492"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2867 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FTransform3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447493"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2868 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447494"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2869 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447495"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2870 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector2f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447496"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2871 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447497"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2872 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FVector4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447498"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2873 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBox2f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447499"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2874 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBox2D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447500"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2875 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBox3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447501"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2876 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBox3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447502"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2877 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBoxSphereBounds3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447503"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2878 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FBoxSphereBounds3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447504"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2879 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FSphere3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447505"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2880 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FSphere3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447506"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2882 · prototype

```
UE::Interchange::SPECIALIZE(FInterchangeLODMeshData)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447507"></a>

## UE::Interchange::SPECIALIZE

Source/Runtime/Interchange/Core/Private/Types/AttributeStorage.cpp, строка 2883 · prototype

```
UE::Interchange::SPECIALIZE(TArray<FInterchangeLODMeshData>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-1447508"></a>

## FInterchangeCustomVersion::FInterchangeCustomVersion

Source/Runtime/Interchange/Core/Public/InterchangeCustomVersion.h, строка 37 · function

```
FInterchangeCustomVersion::FInterchangeCustomVersion()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1447509"></a>

## FInterchangePostImportTask::Execute

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 46 · function

```
void FInterchangePostImportTask::Execute()
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1447510"></a>

## UInterchangeFactoryBase::GetFactoryClass

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 79 · function

```
UClass * UInterchangeFactoryBase::GetFactoryClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–82

```
81 Возвращает nullptr
```

<a id="sym-1447511"></a>

## UInterchangeFactoryBase::GetFactoryAssetType

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 88 · function

```
EInterchangeFactoryAssetType UInterchangeFactoryBase::GetFactoryAssetType()
```

AST · строки 88–88

```
88 Возвращает EInterchangeFactoryAssetType::None
```

<a id="sym-1447512"></a>

## UInterchangeFactoryBase::ImportAssetObject_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 131 · function

```
UObject * UInterchangeFactoryBase::ImportAssetObject_GameThread(const FImportAssetObjectParams & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 131–134

```
133 Возвращает nullptr
```

<a id="sym-1447513"></a>

## UInterchangeFactoryBase::CreatePayloadTasks

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 136 · function

```
void UInterchangeFactoryBase::CreatePayloadTasks(const FImportAssetObjectParams & Arguments,bool bAsync,TArray<TSharedPtr<UE::Interchange::FInterchangeTaskBase>> & PayloadTasks)
```

AST · строки 136–139

```
138 Завершает вызов без значения
```

<a id="sym-1447514"></a>

## UInterchangeFactoryBase::BeginImportAsset_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 150 · function

```
FImportAssetResult UInterchangeFactoryBase::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

AST с фрагментами · строки 150–157

```
152 Объявляет — FImportAssetResult ImportAssetResult;
153 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ImportAssetResult.ImportedObject = ImportAssetObject_GameThread(Arguments);
155 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return ImportAssetResult;
```

<a id="sym-1447515"></a>

## UInterchangeFactoryBase::ImportAssetObject_Async

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 160 · function

```
UObject * UInterchangeFactoryBase::ImportAssetObject_Async(const FImportAssetObjectParams & Arguments)
```

AST · строки 160–169

```
163 Объявляет — FSoftObjectPath ReferenceObject;
164 Если (Arguments.AssetNode && Arguments.AssetNode->GetCustomReferenceObject(ReferenceObject))
166   Возвращает ReferenceObject.TryLoad()
168 Возвращает nullptr
```

<a id="sym-1447516"></a>

## UInterchangeFactoryBase::ImportAsset_Async

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 178 · function

```
FImportAssetResult UInterchangeFactoryBase::ImportAsset_Async(const FImportAssetObjectParams & Arguments)
```

AST с фрагментами · строки 178–185

```
180 Объявляет — FImportAssetResult ImportAssetResult;
181 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ImportAssetResult.ImportedObject = ImportAssetObject_Async(Arguments);
183 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return ImportAssetResult;
```

<a id="sym-1447517"></a>

## UInterchangeFactoryBase::EndImportAsset_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 194 · function

```
FImportAssetResult UInterchangeFactoryBase::EndImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

AST · строки 194–204

```
196 Объявляет — FImportAssetResult ImportAssetResult;
198 Объявляет — FSoftObjectPath ReferenceObject;
199 Если (Arguments.AssetNode && Arguments.AssetNode->GetCustomReferenceObject(ReferenceObject))
201   Записывает в ImportAssetResult.ImportedObject значение ReferenceObject.TryLoad()
203 Возвращает ImportAssetResult
```

<a id="sym-1447518"></a>

## UInterchangeFactoryBase::ImportSceneObject_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 256 · function

```
UObject * UInterchangeFactoryBase::ImportSceneObject_GameThread(const FImportSceneObjectsParams & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 256–259

```
258 Возвращает nullptr
```

<a id="sym-1447519"></a>

## UInterchangeFactoryBase::Cancel

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 262 · function

```
void UInterchangeFactoryBase::Cancel()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1447520"></a>

## UInterchangeFactoryBase::SetupObject_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 289 · function

```
void UInterchangeFactoryBase::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

AST · строки 289–292

```
291 Вызывает check(IsInGameThread())
```

<a id="sym-1447521"></a>

## UInterchangeFactoryBase::BuildObject_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 302 · function

```
void UInterchangeFactoryBase::BuildObject_GameThread(const FSetupObjectParams & Arguments,bool & OutPostEditchangeCalled)
```

AST · строки 302–312

```
304 Вызывает check(IsInGameThread())
305 Ветка препроцессора — #if WITH_EDITOR
306   Если (Arguments.ImportedObject)
308     Вызывает Arguments.ImportedObject->PostEditChange()
309     Записывает в OutPostEditchangeCalled значение true
```

<a id="sym-1447522"></a>

## UInterchangeFactoryBase::FinalizeObject_GameThread

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 318 · function

```
void UInterchangeFactoryBase::FinalizeObject_GameThread(const FSetupObjectParams & Arguments)
```

AST · строки 318–321

```
320 Вызывает check(IsInGameThread())
```

<a id="sym-1447523"></a>

## UInterchangeFactoryBase::GetSourceFilenames

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 328 · function

```
bool UInterchangeFactoryBase::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–331

```
330 Возвращает false
```

<a id="sym-1447524"></a>

## UInterchangeFactoryBase::SetSourceFilename

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 337 · function

```
bool UInterchangeFactoryBase::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 337–340

```
339 Возвращает false
```

<a id="sym-1447525"></a>

## UInterchangeFactoryBase::BackupSourceData

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 345 · function

```
void UInterchangeFactoryBase::BackupSourceData(const UObject * Object) const
```

AST · строки 345–347

```
346 Пустое тело функции.
```

<a id="sym-1447526"></a>

## UInterchangeFactoryBase::ReinstateSourceData

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 352 · function

```
void UInterchangeFactoryBase::ReinstateSourceData(const UObject * Object) const
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-1447527"></a>

## UInterchangeFactoryBase::ClearBackupSourceData

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 359 · function

```
void UInterchangeFactoryBase::ClearBackupSourceData(const UObject * Object) const
```

AST · строки 359–361

```
360 Пустое тело функции.
```

<a id="sym-1447528"></a>

## UInterchangeFactoryBase::SetReimportSourceIndex

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 366 · function

```
bool UInterchangeFactoryBase::SetReimportSourceIndex(const UObject * Object,int32 SourceIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 366–369

```
368 Возвращает false
```

<a id="sym-1447529"></a>

## UInterchangeFactoryBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 375 · function

```
T * UInterchangeFactoryBase::AddMessage()
```

AST · строки 375–380

```
377 Вызывает check(Results != nullptr)
378 Объявляет — T* Item = Results->Add<T>();
379 Возвращает Item
```

<a id="sym-1447530"></a>

## UInterchangeFactoryBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 383 · function

```
void UInterchangeFactoryBase::AddMessage(UInterchangeResult * Item)
```

AST · строки 383–387

```
385 Вызывает check(Results != nullptr)
386 Вызывает Results->Add(Item)
```

<a id="sym-1447531"></a>

## UInterchangeFactoryBase::SetResultsContainer

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 390 · function

```
void UInterchangeFactoryBase::SetResultsContainer(UInterchangeResultsContainer * InResults)
```

Выполняет присваивание Results из InResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–393

```
392 Записывает в Results значение InResults
```

<a id="sym-1447532"></a>

## UInterchangeFactoryBase::PreResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 399 · function

```
void UInterchangeFactoryBase::PreResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

AST · строки 399–405

```
402 Вызывает FactoryNode->RestoreAllCustomAttributeDelegates()
404 Вызывает ExecutePreResetObjectProperties(BaseNodeContainer, FactoryNode, ImportedObject)
```

<a id="sym-1447533"></a>

## UInterchangeFactoryBase::ResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 411 · function

```
void UInterchangeFactoryBase::ResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

AST · строки 411–421

```
414 Объявляет — EReimportStrategyFlags CachedReimportStrategyFlags = FactoryNode->GetReimportStrategyFlags();
415 Вызывает FactoryNode->SetReimportStrategyFlags(EReimportStrategyFlags::ApplyPipelineProperties)
417 Вызывает ExecuteResetObjectProperties(BaseNodeContainer, FactoryNode, ImportedObject)
420 Вызывает FactoryNode->SetReimportStrategyFlags(CachedReimportStrategyFlags)
```

<a id="sym-1447534"></a>

## UInterchangeFactoryBase::PostResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 427 · function

```
void UInterchangeFactoryBase::PostResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

AST · строки 427–431

```
429 Вызывает ExecutePostResetObjectProperties(BaseNodeContainer, FactoryNode, ImportedObject)
430 Вызывает FactoryNode->RemoveAllCustomAttributeDelegates()
```

<a id="sym-1447535"></a>

## UInterchangeFactoryBase::GetObjectToReimport

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 439 · function

```
UObject * UInterchangeFactoryBase::GetObjectToReimport(UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

AST · строки 439–442

```
441 Возвращает ReimportObject
```

<a id="sym-1447536"></a>

## UInterchangeFactoryBase::ExecutePreResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 449 · function

```
void UInterchangeFactoryBase::ExecutePreResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

AST · строки 449–451

```
450 Пустое тело функции.
```

<a id="sym-1447537"></a>

## UInterchangeFactoryBase::ExecuteResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 457 · function

```
void UInterchangeFactoryBase::ExecuteResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

Передаёт управление FactoryNode->ApplyAllCustomAttributeToObject с аргументами ImportedObject. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает FactoryNode->ApplyAllCustomAttributeToObject(ImportedObject)
```

<a id="sym-1447538"></a>

## UInterchangeFactoryBase::ExecutePostResetObjectProperties

Source/Runtime/Interchange/Core/Public/InterchangeFactoryBase.h, строка 465 · function

```
void UInterchangeFactoryBase::ExecutePostResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

AST · строки 465–467

```
466 Пустое тело функции.
```

<a id="sym-1447539"></a>

## UE::Interchange::SanitizeName

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 14 · prototype

```
void UE::Interchange::SanitizeName(FString & InOutName,bool bIsJoint=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446840)

Комментарий исходника

```
Sanitize InOutName so it's both filename and FName compatible.
@param InOutName The name to sanitize in place, will be replaced by "Null" if empty or invalid for FName.
```

<a id="sym-1447540"></a>

## UE::Interchange::MakeSanitizedName

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 20 · prototype

```
FString UE::Interchange::MakeSanitizedName(const FString & InName,bool bIsJoint=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446841)

Комментарий исходника

```
Returns a sanitized copy of InName, that is both filename and FName compatible.
Returns "Null" if empty or invalid for FName.
```

<a id="sym-1447541"></a>

## UE::Interchange::MakeName

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 23 · prototype

```
FString UE::Interchange::MakeName(const FString & InName,bool bIsJoint=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446842)

<a id="sym-1447542"></a>

## UE::Interchange::GetAssetNameMaxCharCount

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 32 · prototype

```
int32 UE::Interchange::GetAssetNameMaxCharCount(const FString & ParentPackage)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446843)

Комментарий исходника

```
Try to compute a char budget for asset names, including FNames constraints, OS constraints,
parent package, and user defined limitation.

@param ParentPackage destination of the asset (Package path consume a part of the budget)
@return An estimation of the budget for asset names
```

<a id="sym-1447543"></a>

## UE::Interchange::GetAssetNameWBudget

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 41 · prototype

```
FString UE::Interchange::GetAssetNameWBudget(const FString & ParentPackage,int32 CharBudget,TCHAR CharReplacement=TEXT ('_'))
```

[Разбор связанной реализации](symbols-1447.md#sym-1446844)

Комментарий исходника

```
Generate a new name for DesiredAssetName based on a character budget. Any characters out of the budget limit will be stripped out
@param DesiredAssetName - the name of the package that needs to fulfill the OS constraints
@param CharBudget - characters limit for the new generated name (if 0, the string will be returned with a warning, meaning we couldn't generate a new name)
@param CharReplacement - the character replacement of the trimmed substring
@return The new generated name if out of budget, or just the string if it's in the budget limitation
```

<a id="sym-1447544"></a>

## UE::Interchange::FScopedLambda::FScopedLambda

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 46 · function

```
UE::Interchange::FScopedLambda::FScopedLambda(TFunction<void (void)> && Lambda)
```

AST · строки 46–48

```
47 Инициализирует — : _Lambda(Lambda)
48 Пустое тело функции.
```

<a id="sym-1447545"></a>

## UE::Interchange::FScopedLambda::~FScopedLambda

Source/Runtime/Interchange/Core/Public/InterchangeHelper.h, строка 50 · function

```
UE::Interchange::FScopedLambda::~FScopedLambda()
```

AST · строки 50–56

```
52 Если (_Lambda)
54   Вызывает _Lambda()
```

<a id="sym-1447546"></a>

## FInterchangePipelinePropertyStates::IsPropertyLocked

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 99 · function

```
bool FInterchangePipelinePropertyStates::IsPropertyLocked() const
```

AST · строки 99–102

```
101 Возвращает bLocked
```

<a id="sym-1447547"></a>

## FInterchangePipelinePropertyStates::SetPropertyLocked

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 104 · function

```
void FInterchangePipelinePropertyStates::SetPropertyLocked(const bool bLockValue)
```

Выполняет присваивание bLocked из bLockValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в bLocked значение bLockValue
```

<a id="sym-1447548"></a>

## FInterchangePipelinePropertyStates::IsPropertyPreDialogReset

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 110 · function

```
bool FInterchangePipelinePropertyStates::IsPropertyPreDialogReset() const
```

AST · строки 110–113

```
112 Возвращает bPreDialogReset
```

<a id="sym-1447549"></a>

## FInterchangePipelinePropertyStates::SetPropertyPreDialogReset

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 115 · function

```
void FInterchangePipelinePropertyStates::SetPropertyPreDialogReset(const bool bPreDialogResetValue)
```

Выполняет присваивание bPreDialogReset из bPreDialogResetValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в bPreDialogReset значение bPreDialogResetValue
```

<a id="sym-1447550"></a>

## FInterchangePipelinePropertyStates::IsPropertyVisibleInShowEssentials

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 122 · function

```
bool FInterchangePipelinePropertyStates::IsPropertyVisibleInShowEssentials() const
```

AST · строки 122–125

```
124 Возвращает BasicLayoutStates.bVisible
```

<a id="sym-1447551"></a>

## FInterchangePipelinePropertyStates::IsPropertyVisible

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 128 · function

```
bool FInterchangePipelinePropertyStates::IsPropertyVisible(const bool bIsReimportContext,const bool bIsShowEssentials) const
```

AST · строки 128–136

```
130 Объявляет — bool bVisible = bIsReimportContext ? ReimportStates.bVisible : ImportStates.bVisible;
131 Если (bVisible)
133   Записывает в bVisible значение bIsShowEssentials ? BasicLayoutStates.bVisible : true
135 Возвращает bVisible
```

<a id="sym-1447552"></a>

## FInterchangePipelinePropertyStates::SetPropertyImportVisibility

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 138 · function

```
void FInterchangePipelinePropertyStates::SetPropertyImportVisibility(const bool bVisibleValue)
```

Выполняет присваивание ImportStates.bVisible из bVisibleValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в ImportStates.bVisible значение bVisibleValue
```

<a id="sym-1447553"></a>

## FInterchangePipelinePropertyStates::SetPropertyReimportVisibility

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 143 · function

```
void FInterchangePipelinePropertyStates::SetPropertyReimportVisibility(const bool bVisibleValue)
```

Выполняет присваивание ReimportStates.bVisible из bVisibleValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в ReimportStates.bVisible значение bVisibleValue
```

<a id="sym-1447554"></a>

## FInterchangePipelinePropertyStates::SetPropertyShowEssentialsVisibility

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 148 · function

```
void FInterchangePipelinePropertyStates::SetPropertyShowEssentialsVisibility(const bool bVisibleValue)
```

Выполняет присваивание BasicLayoutStates.bVisible из bVisibleValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в BasicLayoutStates.bVisible значение bVisibleValue
```

<a id="sym-1447555"></a>

## SInterchangeBaseConflictWidget::SLATE_BEGIN_ARGS

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 188 · function

```
SInterchangeBaseConflictWidget::SLATE_BEGIN_ARGS(SInterchangeBaseConflictWidget)
```

AST · строки 188–190

```
189 Инициализирует — : _WidgetWindow(nullptr)
190 Пустое тело функции.
```

<a id="sym-1447556"></a>

## SInterchangeBaseConflictWidget::SLATE_ARGUMENT

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 192 · function

```
SInterchangeBaseConflictWidget::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Выполняет присваивание WidgetWindow из InWidgetWindow. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 192–199

```
198 Записывает в WidgetWindow значение InWidgetWindow
```

<a id="sym-1447557"></a>

## SInterchangeBaseConflictWidget::GetMinimumSize

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 201 · function

```
FVector2D SInterchangeBaseConflictWidget::GetMinimumSize(float ApplicationScale) const
```

Возвращает результат ComputeDesiredSize с аргументами ApplicationScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает ComputeDesiredSize(ApplicationScale)
```

<a id="sym-1447558"></a>

## UInterchangePipelineBase::ScriptedGetPipelineDisplayName

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 240 · prototype

```
UE_API FString UInterchangePipelineBase::ScriptedGetPipelineDisplayName() const
```

Явное объявление · строки 240–240

```
240 Событие UInterchangePipelineBase::ScriptedGetPipelineDisplayName допускает переопределение в Blueprint. Нативная точка реализации — ScriptedGetPipelineDisplayName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447559)

<a id="sym-1447559"></a>

## UInterchangePipelineBase::ScriptedGetPipelineDisplayName_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 242 · function

```
FString UInterchangePipelineBase::ScriptedGetPipelineDisplayName_Implementation() const
```

Возвращает результат GetPipelineDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–246

```
245 Возвращает GetPipelineDisplayName()
```

<a id="sym-1447560"></a>

## UInterchangePipelineBase::ScriptedExecutePipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 255 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

Явное объявление · строки 255–255

```
255 Событие UInterchangePipelineBase::ScriptedExecutePipeline допускает переопределение в Blueprint. Нативная точка реализации — ScriptedExecutePipeline_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447561)

<a id="sym-1447561"></a>

## UInterchangePipelineBase::ScriptedExecutePipeline_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 257 · function

```
void UInterchangePipelineBase::ScriptedExecutePipeline_Implementation(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

Передаёт управление ExecutePipeline с аргументами BaseNodeContainer, SourceDatas, ContentBasePath. Сам вызов записан как отдельная инструкция.

AST · строки 257–261

```
260 Вызывает ExecutePipeline(BaseNodeContainer, SourceDatas, ContentBasePath)
```

<a id="sym-1447562"></a>

## UInterchangePipelineBase::ScriptedExecutePostFactoryPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 268 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Явное объявление · строки 268–268

```
268 Событие UInterchangePipelineBase::ScriptedExecutePostFactoryPipeline допускает переопределение в Blueprint. Нативная точка реализации — ScriptedExecutePostFactoryPipeline_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447563)

<a id="sym-1447563"></a>

## UInterchangePipelineBase::ScriptedExecutePostFactoryPipeline_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 270 · function

```
void UInterchangePipelineBase::ScriptedExecutePostFactoryPipeline_Implementation(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Передаёт управление ExecutePostFactoryPipeline с аргументами BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport. Сам вызов записан как отдельная инструкция.

AST · строки 270–274

```
273 Вызывает ExecutePostFactoryPipeline(BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-1447564"></a>

## UInterchangePipelineBase::ScriptedExecutePostImportPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 282 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Явное объявление · строки 282–282

```
282 Событие UInterchangePipelineBase::ScriptedExecutePostImportPipeline допускает переопределение в Blueprint. Нативная точка реализации — ScriptedExecutePostImportPipeline_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447565)

<a id="sym-1447565"></a>

## UInterchangePipelineBase::ScriptedExecutePostImportPipeline_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 284 · function

```
void UInterchangePipelineBase::ScriptedExecutePostImportPipeline_Implementation(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Передаёт управление ExecutePostImportPipeline с аргументами BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport. Сам вызов записан как отдельная инструкция.

AST · строки 284–288

```
287 Вызывает ExecutePostImportPipeline(BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-1447566"></a>

## UInterchangePipelineBase::ScriptedExecutePostBroadcastPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 296 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedExecutePostBroadcastPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Явное объявление · строки 296–296

```
296 Событие UInterchangePipelineBase::ScriptedExecutePostBroadcastPipeline допускает переопределение в Blueprint. Нативная точка реализации — ScriptedExecutePostBroadcastPipeline_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447567)

<a id="sym-1447567"></a>

## UInterchangePipelineBase::ScriptedExecutePostBroadcastPipeline_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 298 · function

```
void UInterchangePipelineBase::ScriptedExecutePostBroadcastPipeline_Implementation(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

Передаёт управление ExecutePostBroadcastPipeline с аргументами BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport. Сам вызов записан как отдельная инструкция.

AST · строки 298–302

```
301 Вызывает ExecutePostBroadcastPipeline(BaseNodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-1447568"></a>

## UInterchangePipelineBase::ScriptedExecuteExportPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 309 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedExecuteExportPipeline(UInterchangeBaseNodeContainer * BaseNodeContainer)
```

Явное объявление · строки 309–309

```
309 Событие UInterchangePipelineBase::ScriptedExecuteExportPipeline допускает переопределение в Blueprint. Нативная точка реализации — ScriptedExecuteExportPipeline_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447569)

<a id="sym-1447569"></a>

## UInterchangePipelineBase::ScriptedExecuteExportPipeline_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 312 · function

```
void UInterchangePipelineBase::ScriptedExecuteExportPipeline_Implementation(UInterchangeBaseNodeContainer * BaseNodeContainer)
```

Передаёт управление ExecuteExportPipeline с аргументами BaseNodeContainer. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает ExecuteExportPipeline(BaseNodeContainer)
```

<a id="sym-1447570"></a>

## UInterchangePipelineBase::ScriptedCanExecuteOnAnyThread

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 318 · function

```
bool UInterchangePipelineBase::ScriptedCanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Возвращает результат CanExecuteOnAnyThread с аргументами PipelineTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает CanExecuteOnAnyThread(PipelineTask)
```

<a id="sym-1447571"></a>

## UInterchangePipelineBase::CanExecuteOnAnyThread

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 329 · function

```
bool UInterchangePipelineBase::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–332

```
331 Возвращает true
```

<a id="sym-1447572"></a>

## UInterchangePipelineBase::ScriptedSetReimportSourceIndex

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 339 · prototype

```
UE_API void UInterchangePipelineBase::ScriptedSetReimportSourceIndex(UClass * ReimportObjectClass,const int32 SourceFileIndex)
```

Явное объявление · строки 339–339

```
339 Событие UInterchangePipelineBase::ScriptedSetReimportSourceIndex допускает переопределение в Blueprint. Нативная точка реализации — ScriptedSetReimportSourceIndex_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1448.md#sym-1447573)

<a id="sym-1447573"></a>

## UInterchangePipelineBase::ScriptedSetReimportSourceIndex_Implementation

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 342 · function

```
void UInterchangePipelineBase::ScriptedSetReimportSourceIndex_Implementation(UClass * ReimportObjectClass,const int32 SourceFileIndex)
```

Передаёт управление SetReimportSourceIndex с аргументами ReimportObjectClass, SourceFileIndex. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает SetReimportSourceIndex(ReimportObjectClass, SourceFileIndex)
```

<a id="sym-1447574"></a>

## UInterchangePipelineBase::IsScripted

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 354 · function

```
bool UInterchangePipelineBase::IsScripted()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 354–357

```
356 Возвращает true
```

<a id="sym-1447575"></a>

## UInterchangePipelineBase::GetDefaultConfigFileName

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 359 · prototype

```
UE_API FString UInterchangePipelineBase::GetDefaultConfigFileName()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446849)

<a id="sym-1447576"></a>

## UInterchangePipelineBase::LoadSettings

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 361 · prototype

```
UE_API void UInterchangePipelineBase::LoadSettings(const FName PipelineStackName,bool bResetPreDialog=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446853)

<a id="sym-1447577"></a>

## UInterchangePipelineBase::SaveSettings

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 363 · prototype

```
UE_API void UInterchangePipelineBase::SaveSettings(const FName PipelineStackName)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446854)

<a id="sym-1447578"></a>

## UInterchangePipelineBase::AdjustSettingsForContext

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 372 · prototype

```
UE_API void UInterchangePipelineBase::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446855)

Комментарий исходника

```
This function is called before we show the pipeline dialog. Pipelines that override it can change the existing settings according to the reimport type.
The function is also called when we import or reimport custom LOD and alternate skinning.

@Note - The function will set the context of the pipeline.
@Param ContextParams - Give all the context information to the pipeline for the current import.
```

<a id="sym-1447579"></a>

## UInterchangePipelineBase::AdjustSettingsFromCache

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 373 · prototype

```
UE_API void UInterchangePipelineBase::AdjustSettingsFromCache()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446856)

<a id="sym-1447580"></a>

## UInterchangePipelineBase::TransferAdjustSettings

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 376 · prototype

```
UE_API void UInterchangePipelineBase::TransferAdjustSettings(const UInterchangePipelineBase * SourcePipeline)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446857)

Комментарий исходника

```
Transfer the source pipeline adjust settings to this pipeline.
```

<a id="sym-1447581"></a>

## UInterchangePipelineBase::SetShowEssentialsMode

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 378 · function

```
void UInterchangePipelineBase::SetShowEssentialsMode(bool bShowEssentialsModeValue)
```

Выполняет присваивание bIsShowEssentials из bShowEssentialsModeValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в bIsShowEssentials значение bShowEssentialsModeValue
```

<a id="sym-1447582"></a>

## UInterchangePipelineBase::SetFromReimportOrOverride

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 386 · function

```
void UInterchangePipelineBase::SetFromReimportOrOverride(bool bInFromReimportOrOverride)
```

Выполняет присваивание bFromReimportOrOverride из bInFromReimportOrOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–389

```
388 Записывает в bFromReimportOrOverride значение bInFromReimportOrOverride
```

<a id="sym-1447583"></a>

## UInterchangePipelineBase::IsFromReimportOrOverride

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 394 · function

```
bool UInterchangePipelineBase::IsFromReimportOrOverride() const
```

AST · строки 394–397

```
396 Возвращает bFromReimportOrOverride
```

<a id="sym-1447584"></a>

## UInterchangePipelineBase::PreDialogCleanup

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 402 · function

```
void UInterchangePipelineBase::PreDialogCleanup(const FName PipelineStackName)
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1447585"></a>

## UInterchangePipelineBase::IsSettingsAreValid

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 408 · function

```
bool UInterchangePipelineBase::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 408–411

```
410 Возвращает true
```

<a id="sym-1447586"></a>

## UInterchangePipelineBase::FilterPropertiesFromTranslatedData

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 418 · function

```
void UInterchangePipelineBase::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

AST · строки 418–421

```
419 Пустое тело функции.
```

<a id="sym-1447587"></a>

## UInterchangePipelineBase::IsPropertyChangeNeedRefresh

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 427 · function

```
bool UInterchangePipelineBase::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 427–430

```
429 Возвращает false
```

<a id="sym-1447588"></a>

## UInterchangePipelineBase::GetSupportAssetClasses

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 434 · function

```
void UInterchangePipelineBase::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

AST · строки 434–437

```
436 Завершает вызов без значения
```

<a id="sym-1447589"></a>

## UInterchangePipelineBase::GetConflictInfos

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 445 · function

```
TArray<FInterchangeConflictInfo> UInterchangePipelineBase::GetConflictInfos(UObject * ReimportObject,UInterchangeBaseNodeContainer * InBaseNodeContainer,UInterchangeSourceData * SourceData)
```

AST · строки 445–450

```
448 Вызывает ConflictInfos.Empty()
449 Возвращает ConflictInfos
```

<a id="sym-1447590"></a>

## UInterchangePipelineBase::ShowConflictDialog

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 452 · function

```
void UInterchangePipelineBase::ShowConflictDialog(const FGuid & ConflictUniqueId)
```

AST · строки 452–455

```
454 Завершает вызов без значения
```

<a id="sym-1447591"></a>

## UInterchangePipelineBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 461 · function

```
T * UInterchangePipelineBase::AddMessage() const
```

AST · строки 461–466

```
463 Вызывает check(Results != nullptr)
464 Объявляет — T* Item = Results->Add<T>();
465 Возвращает Item
```

<a id="sym-1447592"></a>

## UInterchangePipelineBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 468 · function

```
void UInterchangePipelineBase::AddMessage(UInterchangeResult * Item) const
```

AST · строки 468–472

```
470 Вызывает check(Results != nullptr)
471 Вызывает Results->Add(Item)
```

<a id="sym-1447593"></a>

## UInterchangePipelineBase::SetResultsContainer

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 474 · function

```
void UInterchangePipelineBase::SetResultsContainer(UInterchangeResultsContainer * InResults)
```

Выполняет присваивание Results из InResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–477

```
476 Записывает в Results значение InResults
```

<a id="sym-1447594"></a>

## UInterchangePipelineBase::GetPropertyStates

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 482 · prototype

```
UE_API const FInterchangePipelinePropertyStates * UInterchangePipelineBase::GetPropertyStates(const FName PropertyPath) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446858)

Комментарий исходника

```
Return a const property states pointer. Return nullptr if the property does not exist.
```

<a id="sym-1447595"></a>

## UInterchangePipelineBase::GetMutablePropertyStates

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 487 · prototype

```
UE_API FInterchangePipelinePropertyStates * UInterchangePipelineBase::GetMutablePropertyStates(const FName PropertyPath)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446859)

Комментарий исходника

```
Return a mutable property states pointer. Return nullptr if the property does not exist.
```

<a id="sym-1447596"></a>

## UInterchangePipelineBase::DoesPropertyStatesExist

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 493 · prototype

```
UE_API bool UInterchangePipelineBase::DoesPropertyStatesExist(const FName PropertyPath) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446860)

Комментарий исходника

```
Return true if the property has valid states, or false if no states were set for the property.
```

<a id="sym-1447597"></a>

## UInterchangePipelineBase::FindOrAddPropertyStates

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 499 · prototype

```
UE_API FInterchangePipelinePropertyStates & UInterchangePipelineBase::FindOrAddPropertyStates(const FName PropertyPath)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446861)

Комментарий исходника

```
Return a mutable property states reference. Add the property states if it doesn't exist.
```

<a id="sym-1447598"></a>

## UInterchangePipelineBase::GetPropertiesStatesPropertyName

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 504 · prototype

```
UE_API FName UInterchangePipelineBase::GetPropertiesStatesPropertyName()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446862)

Комментарий исходника

```
Return the property name of the properties states map.
```

<a id="sym-1447599"></a>

## UInterchangePipelineBase::GetResultsPropertyName

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 506 · prototype

```
UE_API FName UInterchangePipelineBase::GetResultsPropertyName()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446863)

<a id="sym-1447600"></a>

## UInterchangePipelineBase::CanEditPropertiesStates

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 508 · function

```
bool UInterchangePipelineBase::CanEditPropertiesStates()
```

AST · строки 508–508

```
508 Возвращает bAllowPropertyStatesEdition
```

<a id="sym-1447601"></a>

## UInterchangePipelineBase::IsReimportContext

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 511 · function

```
bool UInterchangePipelineBase::IsReimportContext()
```

AST · строки 511–511

```
511 Возвращает bIsReimportContext
```

<a id="sym-1447602"></a>

## UInterchangePipelineBase::IsShowEssentials

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 513 · function

```
bool UInterchangePipelineBase::IsShowEssentials()
```

AST · строки 513–513

```
513 Возвращает bIsShowEssentials
```

<a id="sym-1447603"></a>

## UInterchangePipelineBase::GetPropertyPossibleValues

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 521 · function

```
bool UInterchangePipelineBase::GetPropertyPossibleValues(const FName PropertyPath,TArray<FString> & PossibleValues)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 521–524

```
523 Возвращает false
```

<a id="sym-1447604"></a>

## UInterchangePipelineBase::IsStandAlonePipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 533 · function

```
bool UInterchangePipelineBase::IsStandAlonePipeline() const
```

AST · строки 533–536

```
535 Возвращает this == GetMostPipelineOuter()
```

<a id="sym-1447605"></a>

## UInterchangePipelineBase::UpdateWeakObjectPtrs

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 542 · prototype

```
UE_API void UInterchangePipelineBase::UpdateWeakObjectPtrs()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446877)

Комментарий исходника

```
Update/reset the TWeakObjectPtrs to point to their original TObjectPtr.
Works based on Variable naming.
```

<a id="sym-1447606"></a>

## UInterchangePipelineBase::PostDuplicate

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 545 · prototype

```
UE_API void UInterchangePipelineBase::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446878)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-1447607"></a>

## UInterchangePipelineBase::Serialize

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 546 · prototype

```
UE_API void UInterchangePipelineBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446879)

<a id="sym-1447608"></a>

## UInterchangePipelineBase::SupportReimport

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 555 · function

```
bool UInterchangePipelineBase::SupportReimport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–555

```
555 Возвращает true
```

<a id="sym-1447609"></a>

## UInterchangePipelineBase::GetMostPipelineOuter

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 579 · prototype

```
UE_API UInterchangePipelineBase * UInterchangePipelineBase::GetMostPipelineOuter() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446870)

<a id="sym-1447610"></a>

## UInterchangePipelineBase::CanAddPropertyToAnalytics

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 582 · function

```
bool UInterchangePipelineBase::CanAddPropertyToAnalytics(FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 582–585

```
584 Возвращает false
```

<a id="sym-1447611"></a>

## UInterchangePipelineBase::CanAddPropertyToAnalytics

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 587 · prototype

```
UE_API bool UInterchangePipelineBase::CanAddPropertyToAnalytics(TPropertyValueIterator<FProperty> & PropertyValueIterator) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446864)

<a id="sym-1447612"></a>

## UInterchangePipelineBase::AddPropertyAnalytics

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 590 · function

```
void UInterchangePipelineBase::AddPropertyAnalytics(FProperty * Property,TArray<FAnalyticsEventAttribute> & PipelineAttributes)
```

AST · строки 590–592

```
591 Пустое тело функции.
```

<a id="sym-1447613"></a>

## UInterchangePipelineBase::AddPropertyAnalytics

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 594 · prototype

```
UE_API void UInterchangePipelineBase::AddPropertyAnalytics(TPropertyValueIterator<FProperty> & PropertyValueIterator,TArray<FAnalyticsEventAttribute> & PipelineAttributes)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446865)

<a id="sym-1447614"></a>

## UInterchangePipelineBase::GetCategoryNameForAnalytics

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 599 · prototype

```
UE_API FString UInterchangePipelineBase::GetCategoryNameForAnalytics(const TArray<const FProperty * > & PropertyChain) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446867)

<a id="sym-1447615"></a>

## UInterchangePipelineBase::GetPipelineDisplayName

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 601 · prototype

```
UE_API FString UInterchangePipelineBase::GetPipelineDisplayName() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446871)

<a id="sym-1447616"></a>

## UInterchangePipelineBase::ExecutePipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 603 · function

```
void UInterchangePipelineBase::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

AST · строки 603–605

```
604 Пустое тело функции.
```

<a id="sym-1447617"></a>

## UInterchangePipelineBase::ExecutePostFactoryPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 612 · function

```
void UInterchangePipelineBase::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 612–614

```
613 Пустое тело функции.
```

<a id="sym-1447618"></a>

## UInterchangePipelineBase::ExecutePostImportPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 620 · function

```
void UInterchangePipelineBase::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 620–622

```
621 Пустое тело функции.
```

<a id="sym-1447619"></a>

## UInterchangePipelineBase::ExecutePostBroadcastPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 628 · function

```
void UInterchangePipelineBase::ExecutePostBroadcastPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 628–630

```
629 Пустое тело функции.
```

<a id="sym-1447620"></a>

## UInterchangePipelineBase::SetReimportSourceIndex

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 632 · function

```
void UInterchangePipelineBase::SetReimportSourceIndex(UClass * ReimportObjectClass,const int32 SourceFileIndex)
```

AST · строки 632–634

```
633 Пустое тело функции.
```

<a id="sym-1447621"></a>

## UInterchangePipelineBase::ExecuteExportPipeline

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 637 · function

```
void UInterchangePipelineBase::ExecuteExportPipeline(UInterchangeBaseNodeContainer * BaseNodeContainer)
```

AST · строки 637–639

```
638 Пустое тело функции.
```

<a id="sym-1447622"></a>

## UInterchangePipelineBase::LoadSettingsInternal

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 641 · prototype

```
UE_API void UInterchangePipelineBase::LoadSettingsInternal(const FName PipelineStackName,const FString & ConfigFilename,TMap<FName,FInterchangePipelinePropertyStates> & ParentPropertiesStates,bool bResetPreDialog,bool & bOutRequiresSaving)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446868)

<a id="sym-1447623"></a>

## UInterchangePipelineBase::SaveSettingsInternal

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 643 · prototype

```
UE_API void UInterchangePipelineBase::SaveSettingsInternal(const FName PipelineStackName,const FString & ConfigFilename)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446869)

<a id="sym-1447624"></a>

## UInterchangePipelineBase::InternalToggleVisibilityPropertiesOfMetaDataValue

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 646 · prototype

```
UE_API void UInterchangePipelineBase::InternalToggleVisibilityPropertiesOfMetaDataValue(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,bool bDoTransientSubPipeline,const FString & MetaDataKey,const FString & MetaDataValue,const bool bVisibilityState)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446872)

<a id="sym-1447625"></a>

## UInterchangePipelineBase::HidePropertiesOfCategory

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 647 · prototype

```
UE_API void UInterchangePipelineBase::HidePropertiesOfCategory(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FString & HideCategoryName,bool bDoTransientSubPipeline=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446873)

<a id="sym-1447626"></a>

## UInterchangePipelineBase::HidePropertiesOfSubCategory

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 648 · prototype

```
UE_API void UInterchangePipelineBase::HidePropertiesOfSubCategory(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FString & HideSubCategoryName,bool bDoTransientSubPipeline=false)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446874)

<a id="sym-1447627"></a>

## UInterchangePipelineBase::HideProperty

Source/Runtime/Interchange/Core/Public/InterchangePipelineBase.h, строка 649 · prototype

```
UE_API void UInterchangePipelineBase::HideProperty(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FName & HidePropertyName)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446875)

<a id="sym-1447628"></a>

## UInterchangeResult::GetResultType

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 41 · function

```
EInterchangeResultType UInterchangeResult::GetResultType() const
```

AST · строки 41–41

```
41 Возвращает EInterchangeResultType::Success
```

<a id="sym-1447629"></a>

## UInterchangeResult::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 46 · function

```
FText UInterchangeResult::GetText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FText()
```

<a id="sym-1447630"></a>

## UInterchangeResult::GetMessageLogText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 51 · prototype

```
FText UInterchangeResult::GetMessageLogText() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446882)

Комментарий исходника

```
Return a message to be displayed in the MessageLog window.
```

<a id="sym-1447631"></a>

## UInterchangeResult::ToJson

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 56 · prototype

```
FString UInterchangeResult::ToJson()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446880)

Комментарий исходника

```
Serialize this UInterchangeResult object to Json.
```

<a id="sym-1447632"></a>

## UInterchangeResult::FromJson

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 61 · prototype

```
UInterchangeResult * UInterchangeResult::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446881)

Комментарий исходника

```
Create a new UInterchangeResult-derived object from a Json representation.
```

<a id="sym-1447633"></a>

## UInterchangeResultSuccess::GetResultType

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 91 · function

```
EInterchangeResultType UInterchangeResultSuccess::GetResultType() const
```

AST · строки 91–91

```
91 Возвращает EInterchangeResultType::Success
```

<a id="sym-1447634"></a>

## UInterchangeResultSuccess::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 92 · function

```
FText UInterchangeResultSuccess::GetText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FText()
```

<a id="sym-1447635"></a>

## UInterchangeResultWarning::GetResultType

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 106 · function

```
EInterchangeResultType UInterchangeResultWarning::GetResultType() const
```

AST · строки 106–106

```
106 Возвращает EInterchangeResultType::Warning
```

<a id="sym-1447636"></a>

## UInterchangeResultError::GetResultType

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 120 · function

```
EInterchangeResultType UInterchangeResultError::GetResultType() const
```

AST · строки 120–120

```
120 Возвращает EInterchangeResultType::Error
```

<a id="sym-1447637"></a>

## UInterchangeResultWarning_Generic::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 131 · function

```
FText UInterchangeResultWarning_Generic::GetText() const
```

AST · строки 131–131

```
131 Возвращает Text
```

<a id="sym-1447638"></a>

## UInterchangeResultError_Generic::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 145 · function

```
FText UInterchangeResultError_Generic::GetText() const
```

AST · строки 145–145

```
145 Возвращает Text
```

<a id="sym-1447639"></a>

## UInterchangeResultError_ReimportFail::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 158 · function

```
FText UInterchangeResultError_ReimportFail::GetText() const
```

Возвращает результат NSLOCTEXT с аргументами "InterchangeResultNS", "UInterchangeResultError_ReimportFail_GetText", "Re-import Fail, see log for more detail.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает NSLOCTEXT("InterchangeResultNS", "UInterchangeResultError_ReimportFail_GetText", "Re-import Fail, see log for more detail.")
```

<a id="sym-1447640"></a>

## UInterchangeResultDisplay_Generic::GetText

Source/Runtime/Interchange/Core/Public/InterchangeResult.h, строка 171 · function

```
FText UInterchangeResultDisplay_Generic::GetText() const
```

AST · строки 171–171

```
171 Возвращает Text
```

<a id="sym-1447641"></a>

## UInterchangeResultsContainer::IsEmpty

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 29 · function

```
bool UInterchangeResultsContainer::IsEmpty() const
```

AST · строки 29–33

```
31 Объявляет — FScopeLock ScopeLock(&Lock);
32 Возвращает Results.IsEmpty()
```

<a id="sym-1447642"></a>

## UInterchangeResultsContainer::Empty

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 38 · prototype

```
void UInterchangeResultsContainer::Empty()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446883)

Комментарий исходника

```
Empties the results container
```

<a id="sym-1447643"></a>

## UInterchangeResultsContainer::Append

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 43 · prototype

```
void UInterchangeResultsContainer::Append(UInterchangeResultsContainer * Other)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446884)

Комментарий исходника

```
Appends the given results container to this one
```

<a id="sym-1447644"></a>

## UInterchangeResultsContainer::Add

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 49 · function

```
T * UInterchangeResultsContainer::Add()
```

AST · строки 49–55

```
51 Объявляет — FScopeLock ScopeLock(&Lock);
52 Объявляет — T* Item = NewObject<T>(GetTransientPackage());
53 Вызывает Results.Add(Item)
54 Возвращает Item
```

<a id="sym-1447645"></a>

## UInterchangeResultsContainer::Add

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 60 · function

```
void UInterchangeResultsContainer::Add(UInterchangeResult * Item)
```

AST · строки 60–64

```
62 Объявляет — FScopeLock ScopeLock(&Lock);
63 Вызывает Results.Add(Item)
```

<a id="sym-1447646"></a>

## UInterchangeResultsContainer::Finalize

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 69 · prototype

```
void UInterchangeResultsContainer::Finalize()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446885)

Комментарий исходника

```
Finalizes the container, prior to passing it to the UI display
```

<a id="sym-1447647"></a>

## UInterchangeResultsContainer::GetResults

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 74 · function

```
TArray<UInterchangeResult * > UInterchangeResultsContainer::GetResults() const
```

AST · строки 74–78

```
76 Объявляет — FScopeLock ScopeLock(&Lock);
77 Возвращает Results
```

<a id="sym-1447648"></a>

## UInterchangeResultsContainer::RemoveResult

Source/Runtime/Interchange/Core/Public/InterchangeResultsContainer.h, строка 83 · function

```
void UInterchangeResultsContainer::RemoveResult(UInterchangeResult * Item)
```

AST · строки 83–87

```
85 Объявляет — FScopeLock ScopeLock(&Lock);
86 Вызывает Results.Remove(Item)
```

<a id="sym-1447649"></a>

## UInterchangeSourceData::UInterchangeSourceData

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 27 · prototype

```
UInterchangeSourceData::UInterchangeSourceData()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446886)

<a id="sym-1447650"></a>

## UInterchangeSourceData::UInterchangeSourceData

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 29 · prototype

```
UInterchangeSourceData::UInterchangeSourceData(FString InFilename)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446887)

<a id="sym-1447651"></a>

## UInterchangeSourceData::GetFilename

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 32 · function

```
FString UInterchangeSourceData::GetFilename() const
```

AST · строки 32–35

```
34 Возвращает Filename
```

<a id="sym-1447652"></a>

## UInterchangeSourceData::GetFileContentHash

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 38 · function

```
TOptional<FMD5Hash> UInterchangeSourceData::GetFileContentHash() const
```

AST · строки 38–46

```
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeSourceData::GetFileContentHash)
41 Если (!FileContentHashCache.IsSet())
43   Вызывает ComputeFileContentHashCache()
45 Возвращает FileContentHashCache
```

<a id="sym-1447653"></a>

## UInterchangeSourceData::SetFilename

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 49 · function

```
bool UInterchangeSourceData::SetFilename(const FString & InFilename)
```

AST · строки 49–55

```
51 Записывает в Filename значение FPaths::ConvertRelativePathToFull(InFilename)
53 Вызывает FileContentHashCache.Reset()
54 Возвращает true
```

<a id="sym-1447654"></a>

## UInterchangeSourceData::ToDisplayString

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 58 · function

```
FString UInterchangeSourceData::ToDisplayString() const
```

AST · строки 58–76

```
60 Если (!Filename.IsEmpty())
62   Объявляет — bool bFileExist = FPaths::FileExists(Filename);
63   Объявляет — FString CleanFilename = FPaths::GetCleanFilename(Filename);
64   Объявляет — FString BasePath = FPaths::GetPath(Filename);
66   Если (BasePath.Len() > 43)
68     Объявляет — FString RightPath = BasePath.Right(20);
69     Объявляет — FString LeftPath = BasePath.Left(20);
70     Записывает в BasePath значение LeftPath + TEXT("...") + RightPath
72   Объявляет — FString DisplayString = BasePath + TEXT("/") + CleanFilename;
73   Возвращает DisplayString
75 Возвращает FString()
```

<a id="sym-1447655"></a>

## UInterchangeSourceData::GetContextObjectByTag

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 79 · prototype

```
UObject * UInterchangeSourceData::GetContextObjectByTag(const FString & Tag) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446888)

<a id="sym-1447656"></a>

## UInterchangeSourceData::SetContextObjectByTag

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 82 · prototype

```
void UInterchangeSourceData::SetContextObjectByTag(const FString & Tag,UObject * Object) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446889)

<a id="sym-1447657"></a>

## UInterchangeSourceData::GetAllContextObjectTags

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 85 · prototype

```
TArray<FString> UInterchangeSourceData::GetAllContextObjectTags() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446890)

<a id="sym-1447658"></a>

## UInterchangeSourceData::RemoveAllContextObjects

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 88 · prototype

```
void UInterchangeSourceData::RemoveAllContextObjects() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446891)

<a id="sym-1447659"></a>

## UInterchangeSourceData::ComputeFileContentHashCache

Source/Runtime/Interchange/Core/Public/InterchangeSourceData.h, строка 91 · prototype

```
void UInterchangeSourceData::ComputeFileContentHashCache() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446892)

<a id="sym-1447660"></a>

## UE::Interchange::FInterchangeTaskBase::FInterchangeTaskBase

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 37 · function

```
UE::Interchange::FInterchangeTaskBase::FInterchangeTaskBase()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-1447661"></a>

## UE::Interchange::FInterchangeTaskBase::~FInterchangeTaskBase

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 40 · function

```
UE::Interchange::FInterchangeTaskBase::~FInterchangeTaskBase()
```

AST · строки 40–49

```
42 Если (GetTaskStatus() == EInterchangeTaskStatus::Executing)
44   Если (Future.IsValid())
46     Вызывает Future.Get()
```

<a id="sym-1447662"></a>

## UE::Interchange::FInterchangeTaskBase::GetTaskId

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 51 · function

```
uint64 UE::Interchange::FInterchangeTaskBase::GetTaskId() const
```

AST · строки 51–54

```
53 Возвращает TaskId
```

<a id="sym-1447663"></a>

## UE::Interchange::FInterchangeTaskBase::GetTaskThread

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 56 · function

```
EInterchangeTaskThread UE::Interchange::FInterchangeTaskBase::GetTaskThread() const
```

AST · строки 56–59

```
58 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1447664"></a>

## UE::Interchange::FInterchangeTaskBase::GetPrerequisiteTasks

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 61 · function

```
const TArray<uint64> & UE::Interchange::FInterchangeTaskBase::GetPrerequisiteTasks() const
```

Границы Ctags · строки 61–64

```
63 Возвращает PrerequisiteTasks
```

<a id="sym-1447665"></a>

## UE::Interchange::FInterchangeTaskBase::GetTaskStatus

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 66 · function

```
EInterchangeTaskStatus UE::Interchange::FInterchangeTaskBase::GetTaskStatus() const
```

AST · строки 66–70

```
68 Объявляет — FScopeLock TaskStatusLock(&TaskStatusCriticalSection);
69 Возвращает TaskStatus
```

<a id="sym-1447666"></a>

## UE::Interchange::FInterchangeTaskBase::Execute

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 79 · prototype

```
void UE::Interchange::FInterchangeTaskBase::Execute()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1447667"></a>

## UE::Interchange::FInterchangeTaskBase::Wait

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 96 · prototype

```
void UE::Interchange::FInterchangeTaskBase::Wait() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446895)

Комментарий исходника

```
Wait can be call only on game thread. Async thread wait can create dead lock by using all the thread resources.

The caller have some restriction to follow
   - This must be a safe place for any game thread task that will be executing during the wait.
       - Wait should be call from a engine tick and no lock (like the global UObject locks) should be taken before calling wait.
       - Slate ui callback are safe
       - Engine tick is safe, use FTSTicker::GetCoreTicker() when you can
   - Wait should not happen from a package/asset load call stack
   - Wait should not happen from a save package/asset call stack
   - Wait should not happen from a garbage collect call stack

If your system need to wait and you already have some locks or you are under a unsafe place you need to redesign your system to
move the wait before you get to a unsafe call stack place to wait.
```

<a id="sym-1447668"></a>

## UE::Interchange::FInterchangeTaskBase::SetTaskStatus

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 100 · prototype

```
bool UE::Interchange::FInterchangeTaskBase::SetTaskStatus(EInterchangeTaskStatus NewTaskStatus)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446893)

Комментарий исходника

```
Only friend FInterchangeTaskSystem can set a new status
```

<a id="sym-1447669"></a>

## UE::Interchange::FInterchangeTaskBase::SetPrerequisites

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 102 · prototype

```
void UE::Interchange::FInterchangeTaskBase::SetPrerequisites(const TArray<uint64> & InPrerequisiteTasks)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446894)

<a id="sym-1447670"></a>

## UE::Interchange::FInterchangeTaskLambda::FInterchangeTaskLambda

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 129 · function

```
UE::Interchange::FInterchangeTaskLambda::FInterchangeTaskLambda(EInterchangeTaskThread InTaskThread,TFunction<void ()> InExecuteLambda)
```

AST · строки 129–133

```
130 Инициализирует — : TaskThread(InTaskThread) , ExecuteLambda(MoveTemp(InExecuteLambda))
132 Пустое тело функции.
```

<a id="sym-1447671"></a>

## UE::Interchange::FInterchangeTaskLambda::GetTaskThread

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 135 · function

```
EInterchangeTaskThread UE::Interchange::FInterchangeTaskLambda::GetTaskThread() const
```

AST · строки 135–138

```
137 Возвращает TaskThread
```

<a id="sym-1447672"></a>

## UE::Interchange::FInterchangeTaskLambda::Execute

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 140 · function

```
void UE::Interchange::FInterchangeTaskLambda::Execute()
```

Передаёт управление ExecuteLambda без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает ExecuteLambda()
```

<a id="sym-1447673"></a>

## UE::Interchange::FInterchangeTaskSystem::FInterchangeTaskSystem

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 153 · prototype

```
UE::Interchange::FInterchangeTaskSystem::FInterchangeTaskSystem()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446896)

Комментарий исходника

```
The constructor should not be called directly, an ensure will be set if its the case
Use the static Get function to acces the singleton.
```

<a id="sym-1447674"></a>

## UE::Interchange::FInterchangeTaskSystem::Get

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 156 · prototype

```
FInterchangeTaskSystem & UE::Interchange::FInterchangeTaskSystem::Get()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446897)

Комментарий исходника

```
The interchange task system is a singleton
```

<a id="sym-1447675"></a>

## UE::Interchange::FInterchangeTaskSystem::AddTask

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 163 · prototype

```
uint64 UE::Interchange::FInterchangeTaskSystem::AddTask(TSharedPtr<FInterchangeTaskBase,ESPMode::ThreadSafe> Task,TArray<uint64> & TaskPrerequisites)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446900)

Комментарий исходника

```
Add a task with some prerequisites. Return the task id.
If there is an issue the returned task id will be INTERCHANGE_INVALID_TASK_ID
The task will start when all prerequisites are done and some thread resource will be available.
```

<a id="sym-1447676"></a>

## UE::Interchange::FInterchangeTaskSystem::AddTask

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 170 · prototype

```
uint64 UE::Interchange::FInterchangeTaskSystem::AddTask(TSharedPtr<FInterchangeTaskBase,ESPMode::ThreadSafe> Task)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446901)

Комментарий исходника

```
Add a task without prerequisite. Return the task id.
If there is an issue the returned task id will be INTERCHANGE_INVALID_TASK_ID
The task will start when some thread resource will be available.
```

<a id="sym-1447677"></a>

## UE::Interchange::FInterchangeTaskSystem::GetTaskStatus

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 173 · prototype

```
EInterchangeTaskStatus UE::Interchange::FInterchangeTaskSystem::GetTaskStatus(const uint64 TaskId) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446902)

Комментарий исходника

```
Return the current task status
```

<a id="sym-1447678"></a>

## UE::Interchange::FInterchangeTaskSystem::CancelTask

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 179 · prototype

```
void UE::Interchange::FInterchangeTaskSystem::CancelTask(const uint64 TaskId,const bool bCancelPrerequisites)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446904)

Комментарий исходника

```
Cancel a task, you can control if you cancel also the prerequisites, and subsequents.
Canceling a task that is waiting will simply push it state to Done which will allow subsequent to be executed.
```

<a id="sym-1447679"></a>

## UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 196 · prototype

```
void UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete(const TArray<uint64> & TasksToComplete)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446905)

Комментарий исходника

```
Wait can be call only on game thread. Async thread wait can create dead lock by using all the thread resources.

The caller have some restriction to follow
   - This must be a safe place for any game thread task that will be executing during the wait.
       - Wait should be call from a engine tick and no lock (like the global UObject locks) should be taken before calling wait.
       - Slate ui callback are safe
       - Engine tick is safe, use FTSTicker::GetCoreTicker() when you can
   - Wait should not happen from a package/asset load call stack
   - Wait should not happen from a save package/asset call stack
   - Wait should not happen from a garbage collect call stack

If your system need to wait and you already have some locks or you are under a unsafe place you need to redesign your system to
move the wait before you get to a unsafe call stack place to wait.
```

<a id="sym-1447680"></a>

## UE::Interchange::FInterchangeTaskSystem::OnTaskSystemTickDelegate

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 198 · function

```
FOnInterchangeTaskSystemTick & UE::Interchange::FInterchangeTaskSystem::OnTaskSystemTickDelegate()
```

Границы Ctags · строки 198–201

```
200 Возвращает OnTaskSystemTick
```

<a id="sym-1447681"></a>

## UE::Interchange::FInterchangeTaskSystem::InternalAddCancelRequestNoLock

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 210 · prototype

```
void UE::Interchange::FInterchangeTaskSystem::InternalAddCancelRequestNoLock(const uint64 TaskId,bool bCancelPrerequisites)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446903)

Комментарий исходника

```
Internal cancel request with no lock, lock is handle by the caller (CancelTask)
```

<a id="sym-1447682"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick

Source/Runtime/Interchange/Core/Public/InterchangeTaskSystem.h, строка 215 · prototype

```
void UE::Interchange::FInterchangeTaskSystem::Tick()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446907)

Комментарий исходника

```
The tick is where we start task execution and where we update the tasks status
```

<a id="sym-1447683"></a>

## UInterchangeTranslatorSettings::LoadSettings

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 34 · prototype

```
void UInterchangeTranslatorSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446913)

<a id="sym-1447684"></a>

## UInterchangeTranslatorSettings::SaveSettings

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 37 · prototype

```
void UInterchangeTranslatorSettings::SaveSettings()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446914)

<a id="sym-1447685"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 60 · prototype

```
ENUM_CLASS_FLAGS(EInterchangeTranslatorAssetType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1447686"></a>

## UInterchangeTranslatorBase::CanImportSourceData

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 70 · prototype

```
bool UInterchangeTranslatorBase::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446915)

Комментарий исходника

```
return true if the translator can translate the given source data.
```

<a id="sym-1447687"></a>

## UInterchangeTranslatorBase::IsThreadSafe

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 77 · function

```
bool UInterchangeTranslatorBase::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1447688"></a>

## UInterchangeTranslatorBase::GetTranslatorType

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 81 · function

```
EInterchangeTranslatorType UInterchangeTranslatorBase::GetTranslatorType() const
```

AST · строки 81–81

```
81 Возвращает EInterchangeTranslatorType::Assets
```

<a id="sym-1447689"></a>

## UInterchangeTranslatorBase::DoesSupportAssetType

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 83 · function

```
bool UInterchangeTranslatorBase::DoesSupportAssetType(EInterchangeTranslatorAssetType AssetType) const
```

AST · строки 83–83

```
83 Возвращает EnumHasAllFlags(GetSupportedAssetTypes(), AssetType)
```

<a id="sym-1447690"></a>

## UInterchangeTranslatorBase::GetSupportedAssetTypes

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 86 · prototype

```
EInterchangeTranslatorAssetType UInterchangeTranslatorBase::GetSupportedAssetTypes() const
```

Явное объявление · строки 86–86

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1447691"></a>

## UInterchangeTranslatorBase::GetSupportedFormats

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 90 · prototype

```
TArray<FString> UInterchangeTranslatorBase::GetSupportedFormats() const
```

Явное объявление · строки 90–90

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1447692"></a>

## UInterchangeTranslatorBase::Translate

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 98 · function

```
bool UInterchangeTranslatorBase::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-1447693"></a>

## UInterchangeTranslatorBase::ReleaseSource

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 109 · function

```
void UInterchangeTranslatorBase::ReleaseSource()
```

AST · строки 109–112

```
111 Завершает вызов без значения
```

<a id="sym-1447694"></a>

## UInterchangeTranslatorBase::ImportFinish

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 118 · function

```
void UInterchangeTranslatorBase::ImportFinish()
```

AST · строки 118–121

```
120 Завершает вызов без значения
```

<a id="sym-1447695"></a>

## UInterchangeTranslatorBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 127 · function

```
T * UInterchangeTranslatorBase::AddMessage() const
```

AST · строки 127–136

```
129 Если (ensure(Results) && ensure(SourceData))
131   Объявляет — T* Item = Results->Add<T>();
132   Записывает в Item->SourceAssetName значение SourceData->GetFilename()
133   Возвращает Item
135 Возвращает nullptr
```

<a id="sym-1447696"></a>

## UInterchangeTranslatorBase::AddMessage

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 138 · function

```
void UInterchangeTranslatorBase::AddMessage(UInterchangeResult * Item) const
```

AST · строки 138–145

```
140 Если (ensure(Results) && ensure(SourceData))
142   Вызывает Results->Add(Item)
143   Записывает в Item->SourceAssetName значение SourceData->GetFilename()
```

<a id="sym-1447697"></a>

## UInterchangeTranslatorBase::SetResultsContainer

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 147 · function

```
void UInterchangeTranslatorBase::SetResultsContainer(UInterchangeResultsContainer * InResults)
```

Выполняет присваивание Results из InResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в Results значение InResults
```

<a id="sym-1447698"></a>

## UInterchangeTranslatorBase::GetSourceData

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 156 · function

```
const UInterchangeSourceData * UInterchangeTranslatorBase::GetSourceData() const
```

AST · строки 156–159

```
158 Возвращает SourceData
```

<a id="sym-1447699"></a>

## UInterchangeTranslatorBase::GetSettings

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 165 · function

```
UInterchangeTranslatorSettings * UInterchangeTranslatorBase::GetSettings() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 165–165

```
165 Возвращает nullptr
```

<a id="sym-1447700"></a>

## UInterchangeTranslatorBase::SetSettings

Source/Runtime/Interchange/Core/Public/InterchangeTranslatorBase.h, строка 171 · function

```
void UInterchangeTranslatorBase::SetSettings(const UInterchangeTranslatorSettings * InterchangeTranslatorSettings)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1447701"></a>

## UInterchangeWriterBase::Export

Source/Runtime/Interchange/Core/Public/InterchangeWriterBase.h, строка 23 · function

```
bool UInterchangeWriterBase::Export(UInterchangeBaseNodeContainer * BaseNodeContainer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1447702"></a>

## InterchangePrivateNodeBase::GetCustomAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 55 · function

```
bool InterchangePrivateNodeBase::GetCustomAttribute(const UE::Interchange::FAttributeStorage & Attributes,const UE::Interchange::FAttributeKey & AttributeKey,const FString & OperationName,ValueType & OutAttributeValue)
```

AST · строки 55–73

```
57 Если (!Attributes.ContainAttribute(AttributeKey))
59   Возвращает false
61 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<ValueType> AttributeHandle = Attributes.GetAttributeHandle<ValueType>(AttributeKey);
62 Если (!AttributeHandle.IsValid())
64   Возвращает false
66 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(OutAttributeValue);
67 Если (!UE::Interchange::IsAttributeStorageResultSuccess(Result))
69   Вызывает UE::Interchange::LogAttributeStorageErrors(Result, OperationName, AttributeKey)
70   Возвращает false
72 Возвращает true
```

<a id="sym-1447703"></a>

## InterchangePrivateNodeBase::SetCustomAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 84 · function

```
bool InterchangePrivateNodeBase::SetCustomAttribute(UE::Interchange::FAttributeStorage & Attributes,const UE::Interchange::FAttributeKey & AttributeKey,const FString & OperationName,const ValueType & AttributeValue)
```

AST · строки 84–93

```
86 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes.RegisterAttribute(AttributeKey, AttributeValue);
87 Если (!UE::Interchange::IsAttributeStorageResultSuccess(Result))
89   Вызывает UE::Interchange::LogAttributeStorageErrors(Result, OperationName, AttributeKey)
90   Возвращает false
92 Возвращает true
```

<a id="sym-1447704"></a>

## InterchangePrivateNodeBase::FindPropertyByPathChecked

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 103 · prototype

```
FProperty * InterchangePrivateNodeBase::FindPropertyByPathChecked(TVariant<UObject *,uint8 * > & Container,UStruct * Outer,FStringView PropertyPath)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446982)

Комментарий исходника

```
Finds a property by name in Outer and supports looking into FStructProperties (embedded structs) with a '.' separating the property names.

@param Container - The container for the property values. If the final property is inside a UScriptStruct, the container will be set to the UScriptStruct instance address.
@param Outer - The UStruct containing the top level property.
@param PropertyPath - A dot separated chain of properties. Doesn't support going through external objects.
@return The Property matching the last name in the PropertyPath.
```

<a id="sym-1447705"></a>

## UE::Interchange::FBaseNodeStaticData::UniqueIDKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 158 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::UniqueIDKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446917)

<a id="sym-1447706"></a>

## UE::Interchange::FBaseNodeStaticData::DisplayLabelKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 159 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::DisplayLabelKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446918)

<a id="sym-1447707"></a>

## UE::Interchange::FBaseNodeStaticData::NamespaceKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 160 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::NamespaceKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446919)

<a id="sym-1447708"></a>

## UE::Interchange::FBaseNodeStaticData::ParentIDKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 161 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::ParentIDKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446920)

<a id="sym-1447709"></a>

## UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 162 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446921)

<a id="sym-1447710"></a>

## UE::Interchange::FBaseNodeStaticData::IsEnabledKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 163 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::IsEnabledKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446922)

<a id="sym-1447711"></a>

## UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 164 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446923)

<a id="sym-1447712"></a>

## UE::Interchange::FBaseNodeStaticData::ClassTypeAttributeKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 165 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::ClassTypeAttributeKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446924)

<a id="sym-1447713"></a>

## UE::Interchange::FBaseNodeStaticData::AssetNameKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 166 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::AssetNameKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446925)

<a id="sym-1447714"></a>

## UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 167 · prototype

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446926)

<a id="sym-1447715"></a>

## UInterchangeBaseNode::UInterchangeBaseNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 201 · prototype

```
UInterchangeBaseNode::UInterchangeBaseNode()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446927)

<a id="sym-1447716"></a>

## UInterchangeBaseNode::InitializeNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 211 · prototype

```
void UInterchangeBaseNode::InitializeNode(const FString & UniqueID,const FString & DisplayLabel,const EInterchangeNodeContainerType NodeContainerType)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446929)

Комментарий исходника

```
Initialize the base data of the node.
@param UniqueID - The unique ID for this node.
@param DisplayLabel - The name of the node.
If the Node to initialize also will get a Parent, then the UInterchangeBaseNodeContainer's SetupNode is better suited.
```

<a id="sym-1447717"></a>

## UInterchangeBaseNode::GetTypeName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 217 · prototype

```
FString UInterchangeBaseNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446930)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-1447718"></a>

## UInterchangeBaseNode::GetIconName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 223 · prototype

```
FName UInterchangeBaseNode::GetIconName() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446931)

Комментарий исходника

```
Icon name, used to retrieve the brush when we display the node in any UI.
```

<a id="sym-1447719"></a>

## UInterchangeBaseNode::GetKeyDisplayName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 229 · prototype

```
FString UInterchangeBaseNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446932)

Комментарий исходника

```
UI that inspects node attributes calls this to give a readable name to an attribute key.
```

<a id="sym-1447720"></a>

## UInterchangeBaseNode::ShouldHideAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 234 · prototype

```
bool UInterchangeBaseNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446933)

Комментарий исходника

```
UI that inspects node attributes calls this to display or hide an attribute.
```

<a id="sym-1447721"></a>

## UInterchangeBaseNode::GetAttributeCategory

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 239 · prototype

```
FString UInterchangeBaseNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446934)

Комментарий исходника

```
UI that inspects node attributes calls this to display the attribute under the returned category.
```

<a id="sym-1447722"></a>

## UInterchangeBaseNode::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 258 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle<T> UInterchangeBaseNode::RegisterAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey,const T & Value)
```

AST · строки 258–268

```
260 Объявляет — const UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(NodeAttributeKey, Value);
262 Если (IsAttributeStorageResultSuccess(Result))
264   Возвращает Attributes->GetAttributeHandle<T>(NodeAttributeKey)
266 Вызывает LogAttributeStorageErrors(Result, TEXT("RegisterAttribute"), NodeAttributeKey)
267 Возвращает UE::Interchange::FAttributeStorage::TAttributeHandle<T>()
```

<a id="sym-1447723"></a>

## UInterchangeBaseNode::HasAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 275 · prototype

```
bool UInterchangeBaseNode::HasAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446935)

Комментарий исходника

```
Return true if the node contains an attribute with the specified Key.
@param nodeAttributeKey - The key of the searched attribute.
```

<a id="sym-1447724"></a>

## UInterchangeBaseNode::GetAttributeType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 282 · prototype

```
UE::Interchange::EAttributeTypes UInterchangeBaseNode::GetAttributeType(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446936)

Комментарий исходника

```
This function returns an attribute type for the specified Key. Returns type None if the key is invalid.

@param NodeAttributeKey - The key of the attribute.
```

<a id="sym-1447725"></a>

## UInterchangeBaseNode::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 291 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle<T> UInterchangeBaseNode::GetAttributeHandle(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 291–294

```
293 Возвращает Attributes->GetAttributeHandle<T>(NodeAttributeKey)
```

<a id="sym-1447726"></a>

## UInterchangeBaseNode::GetAttributeKeys

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 299 · prototype

```
void UInterchangeBaseNode::GetAttributeKeys(TArray<UE::Interchange::FAttributeKey> & AttributeKeys) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446937)

Комментарий исходника

```
Query all the node attribute keys.
```

<a id="sym-1447727"></a>

## UInterchangeBaseNode::RemoveAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 305 · prototype

```
bool UInterchangeBaseNode::RemoveAttribute(const FString & NodeAttributeKey)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446938)

Комментарий исходника

```
Remove the specified attribute from this node. Returns false if it could not be removed. If the attribute does not exist, returns true.
```

<a id="sym-1447728"></a>

## UInterchangeBaseNode::AddBooleanAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 311 · prototype

```
bool UInterchangeBaseNode::AddBooleanAttribute(const FString & NodeAttributeKey,const bool & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446939)

Комментарий исходника

```
Add a Boolean attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447729"></a>

## UInterchangeBaseNode::GetBooleanAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 317 · prototype

```
bool UInterchangeBaseNode::GetBooleanAttribute(const FString & NodeAttributeKey,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446940)

Комментарий исходника

```
Get a Boolean attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447730"></a>

## UInterchangeBaseNode::AddInt32Attribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 323 · prototype

```
bool UInterchangeBaseNode::AddInt32Attribute(const FString & NodeAttributeKey,const int32 & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446941)

Комментарий исходника

```
Add a int32 attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447731"></a>

## UInterchangeBaseNode::GetInt32Attribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 329 · prototype

```
bool UInterchangeBaseNode::GetInt32Attribute(const FString & NodeAttributeKey,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446942)

Комментарий исходника

```
Get a int32 attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447732"></a>

## UInterchangeBaseNode::AddFloatAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 335 · prototype

```
bool UInterchangeBaseNode::AddFloatAttribute(const FString & NodeAttributeKey,const float & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446943)

Комментарий исходника

```
Add a float attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447733"></a>

## UInterchangeBaseNode::GetFloatAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 341 · prototype

```
bool UInterchangeBaseNode::GetFloatAttribute(const FString & NodeAttributeKey,float & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446944)

Комментарий исходника

```
Get a float attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447734"></a>

## UInterchangeBaseNode::AddDoubleAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 347 · prototype

```
bool UInterchangeBaseNode::AddDoubleAttribute(const FString & NodeAttributeKey,const double & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446945)

Комментарий исходника

```
Add a double attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447735"></a>

## UInterchangeBaseNode::GetDoubleAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 353 · prototype

```
bool UInterchangeBaseNode::GetDoubleAttribute(const FString & NodeAttributeKey,double & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446946)

Комментарий исходника

```
Get a double attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447736"></a>

## UInterchangeBaseNode::AddStringAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 359 · prototype

```
bool UInterchangeBaseNode::AddStringAttribute(const FString & NodeAttributeKey,const FString & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446947)

Комментарий исходника

```
Add a string attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447737"></a>

## UInterchangeBaseNode::GetStringAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 365 · prototype

```
bool UInterchangeBaseNode::GetStringAttribute(const FString & NodeAttributeKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446948)

Комментарий исходника

```
Get a string attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447738"></a>

## UInterchangeBaseNode::AddGuidAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 371 · prototype

```
bool UInterchangeBaseNode::AddGuidAttribute(const FString & NodeAttributeKey,const FGuid & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446949)

Комментарий исходника

```
Add a GUID attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447739"></a>

## UInterchangeBaseNode::GetGuidAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 377 · prototype

```
bool UInterchangeBaseNode::GetGuidAttribute(const FString & NodeAttributeKey,FGuid & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446950)

Комментарий исходника

```
Get a GUID attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447740"></a>

## UInterchangeBaseNode::AddLinearColorAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 383 · prototype

```
bool UInterchangeBaseNode::AddLinearColorAttribute(const FString & NodeAttributeKey,const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446951)

Комментарий исходника

```
Add an FLinearColor attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447741"></a>

## UInterchangeBaseNode::GetLinearColorAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 389 · prototype

```
bool UInterchangeBaseNode::GetLinearColorAttribute(const FString & NodeAttributeKey,FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446952)

Комментарий исходника

```
Get an FLinearColor attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447742"></a>

## UInterchangeBaseNode::AddVector2Attribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 395 · prototype

```
bool UInterchangeBaseNode::AddVector2Attribute(const FString & NodeAttributeKey,const FVector2f & Value)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446953)

Комментарий исходника

```
Add a Vector2 attribute to this node. Returns false if the attribute does not exist or if it cannot be added.
```

<a id="sym-1447743"></a>

## UInterchangeBaseNode::GetVector2Attribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 401 · prototype

```
bool UInterchangeBaseNode::GetVector2Attribute(const FString & NodeAttributeKey,FVector2f & OutValue) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446954)

Комментарий исходника

```
Get a Vector2 attribute from this node. Returns false if the attribute does not exist.
```

<a id="sym-1447744"></a>

## UInterchangeBaseNode::GetAttributeChecked

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 404 · function

```
AttributeType UInterchangeBaseNode::GetAttributeChecked(const FString & NodeAttributeKey) const
```

AST · строки 404–412

```
406 Объявляет — AttributeType Value = AttributeType();
407 Вызывает check(HasAttribute(UE::Interchange::FAttributeKey(NodeAttributeKey)))
408 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<AttributeType> Handle = GetAttributeHandle<AttributeType>(UE::Interchange::FAttributeKey(NodeAttributeKey));
409 Вызывает check(Handle.IsValid())
410 Вызывает check(Handle.Get(Value) == UE::Interchange::EAttributeStorageResult::Operation_Success)
411 Возвращает Value
```

<a id="sym-1447745"></a>

## UInterchangeBaseNode::GetAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 415 · function

```
bool UInterchangeBaseNode::GetAttribute(const FString & NodeAttributeKey,AttributeType & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами AttributeType. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(AttributeType)
```

<a id="sym-1447746"></a>

## UInterchangeBaseNode::SetAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 420 · function

```
bool UInterchangeBaseNode::SetAttribute(const FString & NodeAttributeKey,const AttributeType & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами AttributeType. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(AttributeType)
```

<a id="sym-1447747"></a>

## UInterchangeBaseNode::GetUniqueID

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 429 · prototype

```
FString UInterchangeBaseNode::GetUniqueID() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446955)

Комментарий исходника

```
Return the unique ID passed in the constructor.
```

<a id="sym-1447748"></a>

## UInterchangeBaseNode::GetDisplayLabel

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 435 · prototype

```
FString UInterchangeBaseNode::GetDisplayLabel() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446956)

Комментарий исходника

```
Return the display label.
```

<a id="sym-1447749"></a>

## UInterchangeBaseNode::SetDisplayLabel

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 442 · prototype

```
bool UInterchangeBaseNode::SetDisplayLabel(const FString & InDisplayLabel)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446957)

Комментарий исходника

```
Change the display label.
@param InDisplayLabel - Desired display label text. Sanitized to "Null" if empty or if equals "None".
```

<a id="sym-1447750"></a>

## UInterchangeBaseNode::GetNamespace

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 450 · prototype

```
bool UInterchangeBaseNode::GetNamespace(FString & Namespace) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446958)

Комментарий исходника

```
Namespace is a prefix added when calling GetUniqueId().
If the attribute exist it will fill Namespace and return true.
If the attribute do not exist, it will not touch OutNamespace and return false.
```

<a id="sym-1447751"></a>

## UInterchangeBaseNode::GetParentUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 459 · prototype

```
FString UInterchangeBaseNode::GetParentUid() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446960)

Комментарий исходника

```
Return the parent unique ID. If the attribute does not exist, returns InvalidNodeUid().

Use UInterchangeBaseNodeContainer::SetNodeParentUid function to create a parent hierarchy. This will ensure the container cache is always in sync
It's suggested to use SetupNode (that will Iintialize, Add to container and setup the Parent hierarchy as well).
```

<a id="sym-1447752"></a>

## UInterchangeBaseNode::GetDesiredChildIndex

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 468 · prototype

```
int32 UInterchangeBaseNode::GetDesiredChildIndex() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446962)

Комментарий исходника

```
Return the desired child index. If the attribute do not exist it will return INDEX_NONE.
The interchange node container will use this to re-order children if attribute are specified.

Use UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex function to set this node child index. This will ensure the container cache is always in sync
```

<a id="sym-1447753"></a>

## UInterchangeBaseNode::GetTargetNodeCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 474 · prototype

```
int32 UInterchangeBaseNode::GetTargetNodeCount() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446970)

Комментарий исходника

```
Get the number of target assets relating to this object.
```

<a id="sym-1447754"></a>

## UInterchangeBaseNode::GetTargetNodeUids

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 480 · prototype

```
void UInterchangeBaseNode::GetTargetNodeUids(TArray<FString> & OutTargetAssets) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446971)

Комментарий исходника

```
Get the target assets relating to this object.
```

<a id="sym-1447755"></a>

## UInterchangeBaseNode::AddTargetNodeUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 486 · prototype

```
bool UInterchangeBaseNode::AddTargetNodeUid(const FString & AssetUid) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446972)

Комментарий исходника

```
Add an asset node UID relating to this object.
```

<a id="sym-1447756"></a>

## UInterchangeBaseNode::RemoveTargetNodeUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 492 · prototype

```
bool UInterchangeBaseNode::RemoveTargetNodeUid(const FString & AssetUid) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446973)

Комментарий исходника

```
Remove an asset node UID relating to this object.
```

<a id="sym-1447757"></a>

## UInterchangeBaseNode::IsEnabled

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 499 · prototype

```
bool UInterchangeBaseNode::IsEnabled() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446964)

Комментарий исходника

```
If true, the node is imported or exported. If false, it is discarded.
Returns false if the node was disabled. Returns true if the attribute is not there or if it was enabled.
```

<a id="sym-1447758"></a>

## UInterchangeBaseNode::SetEnabled

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 507 · prototype

```
bool UInterchangeBaseNode::SetEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446965)

Комментарий исходника

```
Determine whether this node should be part of the import or export process.
@param bIsEnabled - If true, this node is imported or exported. If false, it is discarded.
@return true if the attribute was set, or false otherwise.
```

<a id="sym-1447759"></a>

## UInterchangeBaseNode::GetNodeContainerType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 513 · prototype

```
EInterchangeNodeContainerType UInterchangeBaseNode::GetNodeContainerType() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446966)

Комментарий исходника

```
Return the node container type that defines the purpose of the node (factory node, translated scene node, or translated asset node).
```

<a id="sym-1447760"></a>

## UInterchangeBaseNode::GetHash

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 522 · prototype

```
FGuid UInterchangeBaseNode::GetHash() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446967)

Комментарий исходника

```
Return an FGuid built from the FSHA1 of all the attribute data contained in the node.

@note the attribute are sorted by key when building the FSHA1 data. The hash will be deterministic for the same data whatever
the order we add the attributes.
This function interface is pure virtual.
```

<a id="sym-1447761"></a>

## UInterchangeBaseNode::GetAssetName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 529 · prototype

```
FString UInterchangeBaseNode::GetAssetName() const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446968)

Комментарий исходника

```
Optional. Any node that can import or export an asset should set the desired name for the asset.
If the attribute was never set, returns GetDisplayLabel().
```

<a id="sym-1447762"></a>

## UInterchangeBaseNode::SetAssetName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 535 · prototype

```
bool UInterchangeBaseNode::SetAssetName(const FString & AssetName)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446969)

Комментарий исходника

```
Set the name for the imported asset this node represents. The asset factory will call GetAssetName().
```

<a id="sym-1447763"></a>

## UInterchangeBaseNode::InvalidNodeUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 538 · prototype

```
FString UInterchangeBaseNode::InvalidNodeUid()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446974)

Комментарий исходника

```
Return the invalid unique ID.
```

<a id="sym-1447764"></a>

## UInterchangeBaseNode::Serialize

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 543 · prototype

```
void UInterchangeBaseNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446975)

Комментарий исходника

```
Serialize the node. By default, only the attribute storage is serialized for a node.
```

<a id="sym-1447765"></a>

## UInterchangeBaseNode::CompareNodeStorage

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 545 · prototype

```
void UInterchangeBaseNode::CompareNodeStorage(const UInterchangeBaseNode * NodeA,const UInterchangeBaseNode * NodeB,TArray<UE::Interchange::FAttributeKey> & RemovedAttributes,TArray<UE::Interchange::FAttributeKey> & AddedAttributes,TArray<UE::Interchange::FAttributeKey> & ModifiedAttributes)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446976)

<a id="sym-1447766"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 547 · prototype

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UInterchangeBaseNode * DestinationNode,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446977)

<a id="sym-1447767"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 548 · prototype

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UE::Interchange::FAttributeStorage & DestinationStorage,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446978)

<a id="sym-1447768"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 549 · prototype

```
void UInterchangeBaseNode::CopyStorageAttributes(const UE::Interchange::FAttributeStorage & SourceStorage,UInterchangeBaseNode * DestinationNode,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446979)

<a id="sym-1447769"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 550 · prototype

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UE::Interchange::FAttributeStorage & DestinationStorage,const TArray<TPair<UE::Interchange::FAttributeKey,UE::Interchange::FAttributeKey>> & SrcDestAttributeKeys)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446980)

<a id="sym-1447770"></a>

## UInterchangeBaseNode::CopyStorage

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 552 · prototype

```
void UInterchangeBaseNode::CopyStorage(const UInterchangeBaseNode * SourceNode,UInterchangeBaseNode * DestinationNode)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446981)

<a id="sym-1447771"></a>

## UInterchangeBaseNode::AppendAssetRegistryTags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 554 · function

```
void UInterchangeBaseNode::AppendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 554–556

```
555 Пустое тело функции.
```

<a id="sym-1447772"></a>

## UInterchangeBaseNode::AppendAssetRegistryTags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 559 · function

```
void UInterchangeBaseNode::AppendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-1447773"></a>

## UInterchangeBaseNode::SetNamespace

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 568 · prototype

```
bool UInterchangeBaseNode::SetNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446959)

Комментарий исходника

```
Return true if the Namespace attribute is added, false otherwise.
```

<a id="sym-1447774"></a>

## UInterchangeBaseNode::SetDesiredChildIndex

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 573 · prototype

```
bool UInterchangeBaseNode::SetDesiredChildIndex(const int32 & ChildIndex)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446963)

Комментарий исходника

```
Set the desired child index. Only the container should set the desired child index
```

<a id="sym-1447775"></a>

## UInterchangeBaseNode::SetParentUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNode.h, строка 580 · prototype

```
bool UInterchangeBaseNode::SetParentUid(const FString & ParentUid)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446961)

Комментарий исходника

```
Set the parent unique ID.
Use UInterchangeBaseNodeContainer::SetNodeParentUid function to create a parent hierarchy. This will ensure the container cache is always in sync
It's suggested to use SetupNode (that will Iintialize, Add to container and setup the Parent hierarchy as well).
```

<a id="sym-1447776"></a>

## UInterchangeBaseNodeContainer::UInterchangeBaseNodeContainer

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 42 · prototype

```
UInterchangeBaseNodeContainer::UInterchangeBaseNodeContainer()
```

[Разбор связанной реализации](symbols-1447.md#sym-1446983)

<a id="sym-1447777"></a>

## UInterchangeBaseNodeContainer::Reset

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 48 · function

```
void UInterchangeBaseNodeContainer::Reset()
```

AST · строки 48–52

```
50 Вызывает Nodes.Reset()
51 Вызывает ChildrenCache.Reset()
```

<a id="sym-1447778"></a>

## UInterchangeBaseNodeContainer::RemoveNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 58 · function

```
void UInterchangeBaseNodeContainer::RemoveNode(const FString & NodeUniqueID)
```

Передаёт управление Nodes.Remove с аргументами NodeUniqueID. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Nodes.Remove(NodeUniqueID)
```

<a id="sym-1447779"></a>

## UInterchangeBaseNodeContainer::AddNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 71 · prototype

```
FString UInterchangeBaseNodeContainer::AddNode(UInterchangeBaseNode * Node)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446984)

Комментарий исходника

```
Add a node to the container. The node is added into a TMap.

@param Node - a pointer on the node you want to add
@return: return the node unique ID of the added item. If the node already exist it will return the existing ID. Return InvalidNodeUid if the node cannot be added.
```

<a id="sym-1447780"></a>

## UInterchangeBaseNodeContainer::ReplaceFactoryNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 74 · prototype

```
bool UInterchangeBaseNodeContainer::ReplaceFactoryNode(const FString & NodeUniqueID,UInterchangeFactoryBaseNode * NewNode)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446986)

<a id="sym-1447781"></a>

## UInterchangeBaseNodeContainer::ReplaceNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 77 · function

```
void UInterchangeBaseNodeContainer::ReplaceNode(const FString & NodeUniqueID,UInterchangeFactoryBaseNode * NewNode)
```

Передаёт управление ReplaceFactoryNode с аргументами NodeUniqueID, NewNode. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ReplaceFactoryNode(NodeUniqueID, NewNode)
```

<a id="sym-1447782"></a>

## UInterchangeBaseNodeContainer::RemoveFactoryNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 83 · prototype

```
bool UInterchangeBaseNodeContainer::RemoveFactoryNode(const FString & NodeUniqueID)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446985)

<a id="sym-1447783"></a>

## UInterchangeBaseNodeContainer::IsNodeUidValid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 87 · prototype

```
bool UInterchangeBaseNodeContainer::IsNodeUidValid(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446987)

Комментарий исходника

```
Return true if the node unique ID exists in the container.
```

<a id="sym-1447784"></a>

## UInterchangeBaseNodeContainer::SetNamespace

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 101 · prototype

```
void UInterchangeBaseNodeContainer::SetNamespace(const FString & Namespace,UClass * TargetClass)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446988)

Комментарий исходника

```
Set a namespace to all node of the target class in this container. A valid node namespace is prefix to the unique ID in UInterchangeBaseNode::GetUniqueId().
After adding the namespace this function will find any string attribute in all the node that reference the node unique ID and replace the attribute value with the new unique id.
The last step is to remap the node container with the new Ids.

@Param Namespace - Is the new namespace you want to set. Pass an empty string to remove an existing namespace.
@Param TargetClass - Optional, this parameter represent the node class we want to apply the namespace on. If null all node will be tagged with the namespace

@Note - Changing all node namespace wont work since some node class use a combination of the unique ID in there attributes and we cannot change those attribute
        in a generic way.
```

<a id="sym-1447785"></a>

## UInterchangeBaseNodeContainer::IterateNodes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 104 · prototype

```
void UInterchangeBaseNodeContainer::IterateNodes(TFunctionRef<void (const FString &,UInterchangeBaseNode *)> IterationLambda) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446989)

Комментарий исходника

```
Unordered iteration of the all nodes.
```

<a id="sym-1447786"></a>

## UInterchangeBaseNodeContainer::IterateNodesOfType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 107 · function

```
void UInterchangeBaseNodeContainer::IterateNodesOfType(TFunctionRef<void (const FString &,T *)> IterationLambda) const
```

AST · строки 107–116

```
109 Перебор — for (const TPair<FString, TObjectPtr<UInterchangeBaseNode>>& NodeKeyValue : Nodes)
111   Если (T* Node = Cast<T>(NodeKeyValue.Value))
113     Вызывает IterationLambda(NodeKeyValue.Key, Node)
```

<a id="sym-1447787"></a>

## UInterchangeBaseNodeContainer::GetNodesOfType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 119 · function

```
void UInterchangeBaseNodeContainer::GetNodesOfType(TArray<T * > & OutNodes) const
```

AST · строки 119–130

```
121 Вызывает OutNodes.Empty()
123 Перебор — for (const TPair<FString, TObjectPtr<UInterchangeBaseNode>>& NodeKeyValue : Nodes)
125   Если (T* Node = Cast<T>(NodeKeyValue.Value))
127     Вызывает OutNodes.Add(Node)
```

<a id="sym-1447788"></a>

## UInterchangeBaseNodeContainer::GetNodeUIDsOfType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 133 · function

```
void UInterchangeBaseNodeContainer::GetNodeUIDsOfType(TArray<FString> & OutNodeUIDs) const
```

AST · строки 133–142

```
135 Перебор — for (const TPair<FString, TObjectPtr<UInterchangeBaseNode>>& NodeKeyValue : Nodes)
137   Если (T* Node = Cast<T>(NodeKeyValue.Value))
139     Вызывает OutNodeUIDs.Add(NodeKeyValue.Key)
```

<a id="sym-1447789"></a>

## UInterchangeBaseNodeContainer::IterateNodeChildren

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 148 · function

```
void UInterchangeBaseNodeContainer::IterateNodeChildren(const FString & NodeUniqueID,TFunctionRef<void (const UInterchangeBaseNode *)> IterationLambda) const
```

AST · строки 148–159

```
150 Если (const UInterchangeBaseNode* Node = GetNode(NodeUniqueID))
152   Вызывает IterationLambda(Node)
153   Объявляет — const TArray<FString> ChildrenIds = GetNodeChildrenUids(NodeUniqueID);
154   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildrenIds.Num(); ++ChildIndex)
156     Вызывает IterateNodeChildren(ChildrenIds[ChildIndex], IterationLambda)
```

<a id="sym-1447790"></a>

## UInterchangeBaseNodeContainer::BreakableIterateNodeChildren

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 167 · function

```
bool UInterchangeBaseNodeContainer::BreakableIterateNodeChildren(const FString & NodeUniqueID,TFunctionRef<bool (const UInterchangeBaseNode *)> IterationLambda) const
```

AST · строки 167–185

```
169 Если (const UInterchangeBaseNode* Node = GetNode(NodeUniqueID))
171   Если (IterationLambda(Node))
173     Возвращает true
175   Объявляет — const TArray<FString> ChildrenIds = GetNodeChildrenUids(NodeUniqueID);
176   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildrenIds.Num(); ++ChildIndex)
178     Если (BreakableIterateNodeChildren(ChildrenIds[ChildIndex], IterationLambda))
180       Возвращает true
184 Возвращает false
```

<a id="sym-1447791"></a>

## UInterchangeBaseNodeContainer::BreakableIterateNodes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 188 · prototype

```
void UInterchangeBaseNodeContainer::BreakableIterateNodes(TFunctionRef<bool (const FString &,UInterchangeBaseNode *)> IterationLambda) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446990)

Комментарий исходника

```
Unordered iteration of the all nodes, but can be stopped early by returning true.
```

<a id="sym-1447792"></a>

## UInterchangeBaseNodeContainer::BreakableIterateNodesOfType

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 191 · function

```
void UInterchangeBaseNodeContainer::BreakableIterateNodesOfType(TFunctionRef<bool (const FString &,T *)> IterationLambda) const
```

AST · строки 191–203

```
193 Перебор — for (const TPair<FString, TObjectPtr<UInterchangeBaseNode>>& NodeKeyValue : Nodes)
195   Если (T* Node = Cast<T>(NodeKeyValue.Value))
197     Если (IterationLambda(NodeKeyValue.Key, Node))
199       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1447793"></a>

## UInterchangeBaseNodeContainer::GetRoots

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 207 · prototype

```
void UInterchangeBaseNodeContainer::GetRoots(TArray<FString> & RootNodes) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446991)

Комментарий исходника

```
Return all nodes that do not have any parent.
```

<a id="sym-1447794"></a>

## UInterchangeBaseNodeContainer::GetNodes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 211 · prototype

```
void UInterchangeBaseNodeContainer::GetNodes(const UClass * ClassNode,TArray<FString> & OutNodes) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446992)

Комментарий исходника

```
Return all nodes that are of the ClassNode type.
```

<a id="sym-1447795"></a>

## UInterchangeBaseNodeContainer::GetNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 215 · prototype

```
const UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNode(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446994)

Комментарий исходника

```
Get a node pointer. Once added to the container, nodes are considered const.
```

<a id="sym-1447796"></a>

## UInterchangeBaseNodeContainer::GetFactoryNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 219 · prototype

```
UInterchangeFactoryBaseNode * UInterchangeBaseNodeContainer::GetFactoryNode(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446995)

Комментарий исходника

```
Get a factory node pointer.
```

<a id="sym-1447797"></a>

## UInterchangeBaseNodeContainer::SetNodeParentUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 223 · prototype

```
bool UInterchangeBaseNodeContainer::SetNodeParentUid(const FString & NodeUniqueID,const FString & NewParentNodeUid)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446996)

Комментарий исходника

```
Set the ParentUid of the node.
```

<a id="sym-1447798"></a>

## UInterchangeBaseNodeContainer::ClearNodeParentUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 227 · prototype

```
bool UInterchangeBaseNodeContainer::ClearNodeParentUid(const FString & NodeUniqueID)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446997)

Комментарий исходника

```
Remove the node's ParentUid, making it into a top-level node
```

<a id="sym-1447799"></a>

## UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 231 · prototype

```
bool UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex(const FString & NodeUniqueID,const int32 & NewNodeDesiredChildIndex)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446998)

Комментарий исходника

```
Set the desired child index of the node.
```

<a id="sym-1447800"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 235 · prototype

```
int32 UInterchangeBaseNodeContainer::GetNodeChildrenCount(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1446999)

Комментарий исходника

```
Get the number of children the node has.
```

<a id="sym-1447801"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenUids

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 239 · prototype

```
TArray<FString> UInterchangeBaseNodeContainer::GetNodeChildrenUids(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1447.md#sym-1447000)

Комментарий исходника

```
Get the UIDs of all the node's children.
```

<a id="sym-1447802"></a>

## UInterchangeBaseNodeContainer::GetCachedNodeChildrenUids

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 241 · prototype

```
TArray<FString> * UInterchangeBaseNodeContainer::GetCachedNodeChildrenUids(const FString & NodeUniqueID) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447001)

<a id="sym-1447803"></a>

## UInterchangeBaseNodeContainer::GetNodeChildren

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 245 · prototype

```
UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildren(const FString & NodeUniqueID,int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447002)

Комментарий исходника

```
Get the nth const child of the node
```

<a id="sym-1447804"></a>

## UInterchangeBaseNodeContainer::GetNodeChildren

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 248 · prototype

```
const UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildren(const FString & NodeUniqueID,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447003)

Комментарий исходника

```
Get the nth const child of the node. Const version.
```

<a id="sym-1447805"></a>

## UInterchangeBaseNodeContainer::SerializeNodeContainerData

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 255 · prototype

```
void UInterchangeBaseNodeContainer::SerializeNodeContainerData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447004)

Комментарий исходника

```
This function serializes the node container and all node sub-objects it points .
Out-of-process translators like FBX will dump a file containing this data, and the editor
will read the file and regenerate the container from the saved data.
```

<a id="sym-1447806"></a>

## UInterchangeBaseNodeContainer::SaveToFile

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 259 · prototype

```
void UInterchangeBaseNodeContainer::SaveToFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447006)

Комментарий исходника

```
Serialize the node container into the specified file.
```

<a id="sym-1447807"></a>

## UInterchangeBaseNodeContainer::LoadFromFile

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 263 · prototype

```
void UInterchangeBaseNodeContainer::LoadFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447007)

Комментарий исходника

```
Serialize the node container from the specified file.
```

<a id="sym-1447808"></a>

## UInterchangeBaseNodeContainer::ComputeChildrenCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 267 · prototype

```
void UInterchangeBaseNodeContainer::ComputeChildrenCache()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447008)

Комментарий исходника

```
Fill the cache of children UIDs to optimize the GetNodeChildrenUids call.
```

<a id="sym-1447809"></a>

## UInterchangeBaseNodeContainer::SetChildrenCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 270 · prototype

```
void UInterchangeBaseNodeContainer::SetChildrenCache(const TMap<FString,TArray<FString>> & InChildrenCache)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447009)

Комментарий исходника

```
Sets the children cache from an incoming data set.
```

<a id="sym-1447810"></a>

## UInterchangeBaseNodeContainer::GetChildrenCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 273 · prototype

```
TMap<FString,TArray<FString>> & UInterchangeBaseNodeContainer::GetChildrenCache()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447010)

Комментарий исходника

```
Gets the children cache.
```

<a id="sym-1447811"></a>

## UInterchangeBaseNodeContainer::ResetChildrenCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 277 · function

```
void UInterchangeBaseNodeContainer::ResetChildrenCache()
```

Передаёт управление ChildrenCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает ChildrenCache.Reset()
```

<a id="sym-1447812"></a>

## UInterchangeBaseNodeContainer::GetIsAncestor

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 286 · prototype

```
bool UInterchangeBaseNodeContainer::GetIsAncestor(const FString & NodeUniqueID,const FString & AncestorUID) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447014)

Комментарий исходника

```
Checks if ParentNodeUID is an ancestor.
```

<a id="sym-1447813"></a>

## UInterchangeBaseNodeContainer::SetupNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 288 · prototype

```
void UInterchangeBaseNodeContainer::SetupNode(UInterchangeBaseNode * Node,const FString & NodeUID,const FString & DisplayLabel,EInterchangeNodeContainerType ContainerType,const FString & ParentNodeUID=TEXT (""))
```

[Разбор связанной реализации](symbols-1448.md#sym-1447015)

<a id="sym-1447814"></a>

## UInterchangeBaseNodeContainer::SetupAndReplaceFactoryNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 292 · prototype

```
void UInterchangeBaseNodeContainer::SetupAndReplaceFactoryNode(UInterchangeFactoryBaseNode * Node,const FString & NodeUID,const FString & DisplayLabel,EInterchangeNodeContainerType ContainerType,const FString & OldNodeUID,const FString & ParentNodeUID=TEXT (""))
```

[Разбор связанной реализации](symbols-1448.md#sym-1447016)

<a id="sym-1447815"></a>

## UInterchangeBaseNodeContainer::SortNodes

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 298 · function

```
void UInterchangeBaseNodeContainer::SortNodes(const PREDICATE_CLASS & Predicate)
```

Передаёт управление Nodes.ValueSort с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает Nodes.ValueSort(Predicate)
```

<a id="sym-1447816"></a>

## UInterchangeBaseNodeContainer::InternalReorderChildren

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 305 · prototype

```
void UInterchangeBaseNodeContainer::InternalReorderChildren(TArray<FString> & Children) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447011)

<a id="sym-1447817"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenInternal

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeContainer.h, строка 307 · prototype

```
UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNodeChildrenInternal(const FString & NodeUniqueID,int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447013)

<a id="sym-1447818"></a>

## UE::Interchange::ArrayIndexKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 16 · function

```
const FString & UE::Interchange::ArrayIndexKey()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FString IndexKeyString = "_NameIndex_";
19 Возвращает IndexKeyString
```

<a id="sym-1447819"></a>

## UE::Interchange::BuildArrayKeyFromIndex

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 22 · function

```
FAttributeKey UE::Interchange::BuildArrayKeyFromIndex(const FString & BaseKeyName,uint32 Index)
```

AST · строки 22–26

```
24 Объявляет — FString DepIndexKeyString = BaseKeyName + ArrayIndexKey() + FString::FromInt(Index);
25 Возвращает FAttributeKey(DepIndexKeyString)
```

<a id="sym-1447820"></a>

## UE::Interchange::BuildDisplayNameForArrayKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 28 · function

```
FString UE::Interchange::BuildDisplayNameForArrayKey(const FString & BaseDisplayName,const FString & ArrayAttributeKey)
```

AST · строки 28–42

```
30 Объявляет — static FString IndexKeyString = ArrayIndexKey();
31 Объявляет — const int32 IndexPosition = ArrayAttributeKey.Find(IndexKeyString);
32 Если (IndexPosition != INDEX_NONE)
34   Объявляет — const int32 ChopIndex = IndexPosition + IndexKeyString.Len();
35   Если (ChopIndex < ArrayAttributeKey.Len())
37     Возвращает BaseDisplayName + ArrayAttributeKey.RightChop(ChopIndex)
41 Возвращает BaseDisplayName
```

<a id="sym-1447821"></a>

## UE::Interchange::TArrayAttributeHelper::~TArrayAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 52 · function

```
UE::Interchange::TArrayAttributeHelper::~TArrayAttributeHelper()
```

AST · строки 52–58

```
54 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
56 Записывает в Attributes значение nullptr
57 Записывает в KeyCount значение NAME_None
```

<a id="sym-1447822"></a>

## UE::Interchange::TArrayAttributeHelper::Initialize

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 60 · function

```
void UE::Interchange::TArrayAttributeHelper::Initialize(const TSharedPtr<FAttributeStorage,ESPMode::ThreadSafe> & InAttributes,const FString & BaseKeyName)
```

AST · строки 60–67

```
62 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
64 Вызывает check(InAttributes.IsValid())
65 Записывает в Attributes значение InAttributes
66 Записывает в KeyCount значение BaseKeyName
```

<a id="sym-1447823"></a>

## UE::Interchange::TArrayAttributeHelper::GetCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 69 · function

```
int32 UE::Interchange::TArrayAttributeHelper::GetCount() const
```

AST · строки 69–87

```
72 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
73 Если (!ensure(AttributePtr.IsValid()))
75   Возвращает 0
77 Объявляет — int32 ItemCount = 0;
78 Если (AttributePtr->ContainAttribute(GetKeyCount()))
80   Объявляет — FAttributeStorage::TAttributeHandle<int32> Handle = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
81   Если (Handle.IsValid())
83     Вызывает Handle.Get(ItemCount)
86 Возвращает ItemCount
```

<a id="sym-1447824"></a>

## UE::Interchange::TArrayAttributeHelper::GetItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 89 · function

```
void UE::Interchange::TArrayAttributeHelper::GetItem(const int32 Index,ItemType & OutItem) const
```

AST · строки 89–120

```
92 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
93 Если (!ensure(AttributePtr.IsValid()))
95   Завершает вызов без значения
97 Объявляет — int32 ItemCount = 0;
98 Если (!AttributePtr->ContainAttribute(GetKeyCount()))
100   Завершает вызов без значения
103 Объявляет — FAttributeStorage::TAttributeHandle<int32> Handle = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
104 Если (!Handle.IsValid())
106   Завершает вызов без значения
108 Вызывает Handle.Get(ItemCount)
109 Если (Index >= ItemCount)
111   Завершает вызов без значения
113 Объявляет — FAttributeKey DepIndexKey = GetIndexKey(Index);
114 Объявляет — FAttributeStorage::TAttributeHandle<ItemType> HandleItem = AttributePtr->GetAttributeHandle<ItemType>(DepIndexKey);
115 Если (!HandleItem.IsValid())
117   Завершает вызов без значения
119 Вызывает HandleItem.Get(OutItem)
```

<a id="sym-1447825"></a>

## UE::Interchange::TArrayAttributeHelper::GetItems

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 122 · function

```
void UE::Interchange::TArrayAttributeHelper::GetItems(TArray<ItemType> & OutItems) const
```

AST · строки 122–158

```
125 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
126 Если (!ensure(AttributePtr.IsValid()))
128   Вызывает OutItems.Empty()
129   Завершает вызов без значения
131 Объявляет — int32 ItemCount = 0;
132 Если (!AttributePtr->ContainAttribute(GetKeyCount()))
134   Вызывает OutItems.Empty()
135   Завершает вызов без значения
138 Объявляет — FAttributeStorage::TAttributeHandle<int32> Handle = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
139 Если (!Handle.IsValid())
141   Завершает вызов без значения
143 Вызывает Handle.Get(ItemCount)
146 Вызывает OutItems.Reset(ItemCount)
147 Цикл — for (int32 NameIndex = 0; NameIndex < ItemCount; ++NameIndex)
149   Объявляет — FAttributeKey DepIndexKey = GetIndexKey(NameIndex);
150   Объявляет — FAttributeStorage::TAttributeHandle<ItemType> HandleItem = AttributePtr->GetAttributeHandle<ItemType>(DepIndexKey);
151   Если (!HandleItem.IsValid())
153     Переходит к следующей итерации — continue;
155   Объявляет — ItemType& OutItem = OutItems.AddDefaulted_GetRef();
156   Вызывает HandleItem.Get(OutItem)
```

<a id="sym-1447826"></a>

## UE::Interchange::TArrayAttributeHelper::AddItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 160 · function

```
bool UE::Interchange::TArrayAttributeHelper::AddItem(const ItemType & Item)
```

AST · строки 160–198

```
163 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
164 Если (!ensure(AttributePtr.IsValid()))
166   Возвращает false
169 Если (!AttributePtr->ContainAttribute(GetKeyCount()))
171   Объявляет — const int32 DependencyCount = 0;
172   Объявляет — EAttributeStorageResult Result = AttributePtr->RegisterAttribute<int32>(GetKeyCount(), DependencyCount);
173   Если (!IsAttributeStorageResultSuccess(Result))
175     Вызывает LogAttributeStorageErrors(Result, TEXT("TArrayAttributeHelper.AddName"), GetKeyCount())
176     Возвращает false
179 Объявляет — FAttributeStorage::TAttributeHandle<int32> Handle = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
180 Если (!ensure(Handle.IsValid()))
182   Возвращает false
184 Объявляет — int32 ItemIndex = 0;
185 Вызывает Handle.Get(ItemIndex)
186 Объявляет — FAttributeKey ItemIndexKey = GetIndexKey(ItemIndex);
187 Объявляет — EAttributeStorageResult AddItemResult = AttributePtr->RegisterAttribute<ItemType>(ItemIndexKey, Item);
188 Если (!IsAttributeStorageResultSuccess(AddItemResult))
190   Вызывает LogAttributeStorageErrors(AddItemResult, TEXT("TArrayAttributeHelper.AddName"), ItemIndexKey)
191   Возвращает false
195 Операция — ItemIndex++
196 Вызывает Handle.Set(ItemIndex)
197 Возвращает true
```

<a id="sym-1447827"></a>

## UE::Interchange::TArrayAttributeHelper::RemoveItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 200 · function

```
bool UE::Interchange::TArrayAttributeHelper::RemoveItem(const ItemType & ItemToDelete)
```

AST · строки 200–262

```
203 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
204 Если (!ensure(AttributePtr.IsValid()))
206   Возвращает false
209 Объявляет — int32 ItemCount = 0;
210 Если (!AttributePtr->ContainAttribute(GetKeyCount()))
212   Возвращает false
214 Объявляет — FAttributeStorage::TAttributeHandle<int32> Handle = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
215 Если (!Handle.IsValid())
217   Возвращает false
219 Вызывает Handle.Get(ItemCount)
220 Объявляет — int32 DecrementKey = 0;
221 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
223   Объявляет — FAttributeKey DepIndexKey = GetIndexKey(ItemIndex);
224   Объявляет — FAttributeStorage::TAttributeHandle<ItemType> HandleItem = AttributePtr->GetAttributeHandle<ItemType>(DepIndexKey);
225   Если (!HandleItem.IsValid())
227     Переходит к следующей итерации — continue;
229   Объявляет — ItemType Item;
230   Вызывает HandleItem.Get(Item)
232   Если (DecrementKey == 0 && Item == ItemToDelete)
235     Вызывает AttributePtr->UnregisterAttribute(DepIndexKey)
236     Вызывает Handle.Set(ItemCount - 1)
238     Операция — DecrementKey++
240   Иначе
240     Если (DecrementKey > 0)
242       Объявляет — FAttributeKey NewDepIndexKey = GetIndexKey(ItemIndex - DecrementKey);
243       Объявляет — EAttributeStorageResult UnregisterResult = AttributePtr->UnregisterAttribute(DepIndexKey);
244       Если (IsAttributeStorageResultSuccess(UnregisterResult))
246         Объявляет — EAttributeStorageResult RegisterResult = AttributePtr->RegisterAttribute<ItemType>(NewDepIndexKey, Item);
247         Если (!IsAttributeStorageResultSuccess(RegisterResult))
249           Вызывает LogAttributeStorageErrors(RegisterResult, TEXT("TArrayAttributeHelper.RemoveItem"), NewDepIndexKey)
252       Иначе
254         Вызывает LogAttributeStorageErrors(UnregisterResult, TEXT("TArrayAttributeHelper.RemoveItem"), DepIndexKey)
258       Переходит к следующей итерации — continue;
261 Возвращает true
```

<a id="sym-1447828"></a>

## UE::Interchange::TArrayAttributeHelper::RemoveAllItems

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 264 · function

```
bool UE::Interchange::TArrayAttributeHelper::RemoveAllItems()
```

AST · строки 264–294

```
267 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributePtr = Attributes.Pin();
268 Если (!ensure(AttributePtr.IsValid()))
270   Возвращает false
273 Объявляет — int32 ItemCount = 0;
274 Если (!AttributePtr->ContainAttribute(GetKeyCount()))
276   Возвращает false
278 Объявляет — FAttributeStorage::TAttributeHandle<int32> HandleCount = AttributePtr->GetAttributeHandle<int32>(GetKeyCount());
279 Если (!HandleCount.IsValid())
281   Возвращает false
283 Вызывает HandleCount.Get(ItemCount)
285 Цикл — for (int32 NameIndex = 0; NameIndex < ItemCount; ++NameIndex)
287   Объявляет — FAttributeKey DepIndexKey = GetIndexKey(NameIndex);
288   Вызывает AttributePtr->UnregisterAttribute(DepIndexKey)
291 Записывает в ItemCount значение 0
292 Вызывает HandleCount.Set(ItemCount)
293 Возвращает true
```

<a id="sym-1447829"></a>

## UE::Interchange::TArrayAttributeHelper::GetKeyCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 299 · function

```
FAttributeKey UE::Interchange::TArrayAttributeHelper::GetKeyCount() const
```

AST · строки 299–302

```
301 Вызывает ensure(!KeyCount.Key.IsEmpty())
301 Возвращает KeyCount
```

<a id="sym-1447830"></a>

## UE::Interchange::TArrayAttributeHelper::GetIndexKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 304 · function

```
FAttributeKey UE::Interchange::TArrayAttributeHelper::GetIndexKey(int32 Index) const
```

AST · строки 304–307

```
306 Возвращает UE::Interchange::BuildArrayKeyFromIndex(GetKeyCount().ToString(), Index)
```

<a id="sym-1447831"></a>

## UE::Interchange::TMapAttributeHelper::Initialize

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 320 · function

```
void UE::Interchange::TMapAttributeHelper::Initialize(const TSharedRef<FAttributeStorage,ESPMode::ThreadSafe> & InAttributes,const FString & BaseKeyName)
```

AST · строки 320–338

```
322 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
324 Записывает в Attributes значение InAttributes
325 Объявляет — FString BaseTryName = BaseKeyName;
326 Объявляет — FAttributeKey KeyCountKey(MoveTemp(BaseTryName));
327 Если (!InAttributes->ContainAttribute(KeyCountKey))
329   Объявляет — EAttributeStorageResult Result = InAttributes->RegisterAttribute<int32>(KeyCountKey, 0);
330   Вызывает check(Result == EAttributeStorageResult::Operation_Success)
331   Записывает в KeyCountHandle значение InAttributes->GetAttributeHandle<int32>(KeyCountKey)
333 Иначе
335   Записывает в KeyCountHandle значение InAttributes->GetAttributeHandle<int32>(KeyCountKey)
336   Вызывает RebuildCache()
```

<a id="sym-1447832"></a>

## UE::Interchange::TMapAttributeHelper::TMapAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 340 · prototype

```
UE::Interchange::TMapAttributeHelper::TMapAttributeHelper()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447833"></a>

## UE::Interchange::TMapAttributeHelper::TMapAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 341 · prototype

```
UE::Interchange::TMapAttributeHelper::TMapAttributeHelper(const TMapAttributeHelper &)
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447834"></a>

## UE::Interchange::TMapAttributeHelper::TMapAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 342 · prototype

```
UE::Interchange::TMapAttributeHelper::TMapAttributeHelper(TMapAttributeHelper &&)
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447835"></a>

## UE::Interchange::TMapAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 343 · prototype

```
TMapAttributeHelper & UE::Interchange::TMapAttributeHelper::operator =(const TMapAttributeHelper &)
```

Явное объявление · строки 343–343

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1447836"></a>

## UE::Interchange::TMapAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 344 · prototype

```
TMapAttributeHelper & UE::Interchange::TMapAttributeHelper::operator =(TMapAttributeHelper &&)
```

Явное объявление · строки 344–344

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1447837"></a>

## UE::Interchange::TMapAttributeHelper::~TMapAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 346 · function

```
UE::Interchange::TMapAttributeHelper::~TMapAttributeHelper()
```

Передаёт управление Attributes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Attributes.Reset()
```

<a id="sym-1447838"></a>

## UE::Interchange::TMapAttributeHelper::SetKeyValue

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 351 · function

```
bool UE::Interchange::TMapAttributeHelper::SetKeyValue(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 351–355

```
353 Объявляет — const uint32 Hash = GetTypeHash(InKey);
354 Возвращает SetKeyValueByHash(Hash, InKey, InValue)
```

<a id="sym-1447839"></a>

## UE::Interchange::TMapAttributeHelper::GetValue

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 357 · function

```
bool UE::Interchange::TMapAttributeHelper::GetValue(const KeyType & InKey,ValueType & OutValue) const
```

AST · строки 357–361

```
359 Объявляет — const uint32 Hash = GetTypeHash(InKey);
360 Возвращает GetValueByHash(Hash, InKey, OutValue)
```

<a id="sym-1447840"></a>

## UE::Interchange::TMapAttributeHelper::RemoveKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 363 · function

```
bool UE::Interchange::TMapAttributeHelper::RemoveKey(const KeyType & InKey)
```

AST · строки 363–367

```
365 Объявляет — const uint32 Hash = GetTypeHash(InKey);
366 Возвращает RemoveKeyByHash(Hash, InKey)
```

<a id="sym-1447841"></a>

## UE::Interchange::TMapAttributeHelper::RemoveKeyAndGetValue

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 369 · function

```
bool UE::Interchange::TMapAttributeHelper::RemoveKeyAndGetValue(const KeyType & InKey,ValueType & OutValue)
```

AST · строки 369–373

```
371 Объявляет — const uint32 Hash = GetTypeHash(InKey);
372 Возвращает RemoveKeyAndGetValueByHash(Hash, InKey, OutValue)
```

<a id="sym-1447842"></a>

## UE::Interchange::TMapAttributeHelper::SetKeyValueByHash

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 375 · function

```
bool UE::Interchange::TMapAttributeHelper::SetKeyValueByHash(uint32 Hash,const KeyType & InKey,const ValueType & InValue)
```

AST · строки 375–404

```
377 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
378 Если (!ensure(AttributesPtr.IsValid()))
380   Возвращает false
383 Если (TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>* Pair = CachedKeysAndValues.FindByHash(Hash, InKey))
385   Вызывает Pair->Value.Set(InValue)
387 Иначе
389   Объявляет — FAttributeKey IndexKey = GetKeyAttribute(CachedKeysAndValues.Num());
390   Объявляет — FAttributeKey AttributeKey = GetValueAttribute(InKey);
391   Вызывает ensure(AttributesPtr->RegisterAttribute<KeyType>(IndexKey, InKey) == EAttributeStorageResult::Operation_Success)
392   Вызывает ensure(AttributesPtr->RegisterAttribute<ValueType>(AttributeKey, InValue) == EAttributeStorageResult::Operation_Success)
393   Вызывает CachedKeysAndValues.AddByHash( Hash , InKey , TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>( AttributesPtr->GetAttributeHandle<KeyType>(IndexKey) , AttributesPtr->GetAttributeHandle<ValueType>(AttributeKey) ))
400   Вызывает KeyCountHandle.Set(CachedKeysAndValues.Num())
403 Возвращает true
```

<a id="sym-1447843"></a>

## UE::Interchange::TMapAttributeHelper::GetValueByHash

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 407 · function

```
bool UE::Interchange::TMapAttributeHelper::GetValueByHash(uint32 Hash,const KeyType & InKey,ValueType & OutValue) const
```

AST · строки 407–421

```
409 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
410 Если (!ensure(AttributesPtr.IsValid()))
412   Возвращает false
415 Если (const TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>* Pair = CachedKeysAndValues.FindByHash(Hash, InKey))
417   Возвращает Pair->Value.Get(OutValue) == EAttributeStorageResult::Operation_Success
420 Возвращает false
```

<a id="sym-1447844"></a>

## UE::Interchange::TMapAttributeHelper::RemoveKeyByHash

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 424 · function

```
bool UE::Interchange::TMapAttributeHelper::RemoveKeyByHash(uint32 Hash,const KeyType & InKey)
```

AST · строки 424–438

```
426 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
427 Если (!ensure(AttributesPtr.IsValid()))
429   Возвращает false
432 Если (TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>* Pair = CachedKeysAndValues.FindByHash(Hash, InKey))
434   Возвращает RemoveBySwap(Hash, InKey, *Pair)
437 Возвращает false
```

<a id="sym-1447845"></a>

## UE::Interchange::TMapAttributeHelper::RemoveKeyAndGetValueByHash

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 440 · function

```
bool UE::Interchange::TMapAttributeHelper::RemoveKeyAndGetValueByHash(uint32 Hash,const KeyType & InKey,ValueType & OutValue)
```

AST · строки 440–457

```
442 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
443 Если (!ensure(AttributesPtr.IsValid()))
445   Возвращает false
448 Если (TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>* Pair = CachedKeysAndValues.FindByHash(Hash, InKey))
450   Если (Pair->Value.Get(OutValue) == EAttributeStorageResult::Operation_Success)
452     Возвращает RemoveBySwap(Hash, InKey, *Pair)
456 Возвращает false
```

<a id="sym-1447846"></a>

## UE::Interchange::TMapAttributeHelper::Reserve

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 459 · function

```
void UE::Interchange::TMapAttributeHelper::Reserve(int32 Number)
```

Передаёт управление CachedKeysAndValues.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает CachedKeysAndValues.Reserve(Number)
```

<a id="sym-1447847"></a>

## UE::Interchange::TMapAttributeHelper::Empty

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 464 · function

```
void UE::Interchange::TMapAttributeHelper::Empty(int32 NumOfExpectedElements=0)
```

Передаёт управление EmptyInternal с аргументами NumOfExpectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает EmptyInternal(NumOfExpectedElements)
```

<a id="sym-1447848"></a>

## UE::Interchange::TMapAttributeHelper::GetCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 469 · function

```
int32 UE::Interchange::TMapAttributeHelper::GetCount() const
```

Возвращает результат CachedKeysAndValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает CachedKeysAndValues.Num()
```

<a id="sym-1447849"></a>

## UE::Interchange::TMapAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 474 · function

```
TMapAttributeHelper & UE::Interchange::TMapAttributeHelper::operator =(const TMap<KeyType,ValueType> & InMap)
```

Границы Ctags · строки 474–493

```
476 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
477 Если (!ensure(AttributesPtr.IsValid()))
479   Возвращает *this
483 Вызывает EmptyInternal(InMap.Num())
485 Вызывает KeyCountHandle.Set(InMap.Num())
487 Перебор — for (const TPair<KeyType, ValueType>& Pair : InMap)
489   Вызывает SetKeyValue(Pair.Key, Pair.Value)
492 Возвращает *this
```

<a id="sym-1447850"></a>

## UE::Interchange::TMapAttributeHelper::ToMap

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 495 · function

```
TMap<KeyType,ValueType> UE::Interchange::TMapAttributeHelper::ToMap() const
```

AST · строки 495–511

```
497 Объявляет — TMap<KeyType, ValueType> Map;
498 Вызывает Map.Reserve(CachedKeysAndValues.Num())
500 Перебор — for (const TPair<KeyType, TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>>& Pair : CachedKeysAndValues)
502   Объявляет — KeyType Key;
503   Вызывает Pair.Value.Key.Get(Key)
504   Объявляет — ValueType Value;
505   Вызывает Pair.Value.Value.Get(Value)
507   Вызывает Map.Add(MoveTemp(Key), MoveTemp(Value))
510 Возвращает Map
```

<a id="sym-1447851"></a>

## UE::Interchange::TMapAttributeHelper::RebuildCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 513 · function

```
void UE::Interchange::TMapAttributeHelper::RebuildCache()
```

AST · строки 513–546

```
515 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
517 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
518 Если (AttributesPtr.IsValid() && KeyCountHandle.IsValid())
520   Объявляет — int32 KeyCount;
521   Если (KeyCountHandle.Get(KeyCount) == EAttributeStorageResult::Operation_Success)
523     Вызывает CachedKeysAndValues.Empty(KeyCount)
525     Цикл — for (int32 Index = 0; Index < KeyCount; Index++)
527       Объявляет — TAttributeHandle<KeyType> KeyAttribute = AttributesPtr->GetAttributeHandle<KeyType>(GetKeyAttribute(Index));
528       Если (!ensure(KeyAttribute.IsValid()))
530         Переходит к следующей итерации — continue;
533       Объявляет — KeyType Key;
534       Вызывает KeyAttribute.Get(Key)
536       Объявляет — TAttributeHandle<ValueType> ValueAttribute = AttributesPtr->GetAttributeHandle<ValueType>(GetValueAttribute(Key));
537       Если (!ensure(ValueAttribute.IsValid()))
539         Переходит к следующей итерации — continue;
542       Вызывает CachedKeysAndValues.Add(Key, TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>(KeyAttribute, ValueAttribute))
```

<a id="sym-1447852"></a>

## UE::Interchange::TMapAttributeHelper::GetKeyAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 549 · function

```
FAttributeKey UE::Interchange::TMapAttributeHelper::GetKeyAttribute(int32 Index) const
```

AST · строки 549–557

```
551 Объявляет — static const FString KeyIndex = "_KeyIndex_";
552 Объявляет — FString IndexedKey = KeyCountHandle.GetKey().ToString();
553 Вызывает IndexedKey.Reserve(KeyIndex.Len() + 16 /*Max size for a int32*/)
554 Вызывает IndexedKey.Append(KeyIndex)
555 Вызывает IndexedKey.AppendInt(Index)
556 Возвращает FAttributeKey(MoveTemp(IndexedKey))
```

<a id="sym-1447853"></a>

## UE::Interchange::TMapAttributeHelper::GetValueAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 559 · function

```
FAttributeKey UE::Interchange::TMapAttributeHelper::GetValueAttribute(const KeyType & InKey) const
```

AST · строки 559–568

```
561 Объявляет — static const FString KeyChars = "_Key_";
562 Объявляет — FString ValueAttribute = KeyCountHandle.GetKey().ToString();
563 Объявляет — FString Key = TTypeToString<KeyType>::ToString(InKey);
564 Вызывает ValueAttribute.Reserve(KeyChars.Len() + Key.Len())
565 Вызывает ValueAttribute.Append(KeyChars)
566 Вызывает ValueAttribute.Append(Key)
567 Возвращает FAttributeKey(MoveTemp(ValueAttribute))
```

<a id="sym-1447854"></a>

## UE::Interchange::TMapAttributeHelper::GetLastKeyAttributeHandle

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 570 · function

```
TAttributeHandle<KeyType> UE::Interchange::TMapAttributeHelper::GetLastKeyAttributeHandle() const
```

AST · строки 570–578

```
572 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
573 Если (!ensure(AttributesPtr.IsValid()))
575   Возвращает {}
577 Возвращает AttributesPtr->GetAttributeHandle<KeyType>(GetKeyAttribute(CachedKeysAndValues.Num() - 1))
```

<a id="sym-1447855"></a>

## UE::Interchange::TMapAttributeHelper::RemoveBySwap

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 580 · function

```
bool UE::Interchange::TMapAttributeHelper::RemoveBySwap(uint32 Hash,const KeyType & InKey,TPair<TAttributeHandle<KeyType>,TAttributeHandle<ValueType>> & CachedPair)
```

AST · строки 580–600

```
582 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
583 Если (!ensure(AttributesPtr.IsValid()))
585   Возвращает false
588 Объявляет — TAttributeHandle<KeyType> LastKeyIndex = GetLastKeyAttributeHandle();
589 Объявляет — KeyType LastKey;
590 Вызывает LastKeyIndex.Get(LastKey)
591 Записывает в CachedKeysAndValues[LastKey].Key значение CachedPair.Key
592 Вызывает CachedPair.Key.Set(MoveTemp(LastKey))
594 Вызывает AttributesPtr->UnregisterAttribute(LastKeyIndex.GetKey())
595 Вызывает AttributesPtr->UnregisterAttribute(CachedPair.Value.GetKey())
596 Вызывает CachedKeysAndValues.RemoveByHash(Hash, InKey)
597 Вызывает KeyCountHandle.Set(CachedKeysAndValues.Num())
599 Возвращает true
```

<a id="sym-1447856"></a>

## UE::Interchange::TMapAttributeHelper::EmptyInternal

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 602 · function

```
void UE::Interchange::TMapAttributeHelper::EmptyInternal(int32 NumOfExpectedElements)
```

AST · строки 602–620

```
604 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
605 Если (!ensure(AttributesPtr.IsValid()))
607   Завершает вызов без значения
610 Перебор — for (const TPair<KeyType, TPair<TAttributeHandle<KeyType>, TAttributeHandle<ValueType>>>& Pair : CachedKeysAndValues)
612   Объявляет — const FAttributeKey& KeyAttribute = Pair.Value.Key.GetKey();
613   Вызывает AttributesPtr->UnregisterAttribute(KeyAttribute)
615   Объявляет — const FAttributeKey& ValueAttribute = Pair.Value.Value.GetKey();
616   Вызывает AttributesPtr->UnregisterAttribute(ValueAttribute)
618 Вызывает CachedKeysAndValues.Empty(NumOfExpectedElements)
619 Вызывает KeyCountHandle.Set(0)
```

<a id="sym-1447857"></a>

## UE::Interchange::TSetAttributeHelper::Initialize

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 639 · function

```
void UE::Interchange::TSetAttributeHelper::Initialize(const TSharedPtr<FAttributeStorage,ESPMode::ThreadSafe> & InAttributes,const FString & BaseKeyName)
```

AST · строки 639–657

```
641 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
643 Записывает в Attributes значение InAttributes
644 Записывает в KeyCount значение BaseKeyName
646 Если (!InAttributes->ContainAttribute(KeyCount))
648   Объявляет — EAttributeStorageResult Result = InAttributes->RegisterAttribute<int32>(KeyCount, 0);
649   Вызывает check(Result == EAttributeStorageResult::Operation_Success)
650   Записывает в KeyCountHandle значение InAttributes->GetAttributeHandle<int32>(KeyCount)
652 Иначе
654   Записывает в KeyCountHandle значение InAttributes->GetAttributeHandle<int32>(KeyCount)
655   Вызывает RebuildCache()
```

<a id="sym-1447858"></a>

## UE::Interchange::TSetAttributeHelper::TSetAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 659 · prototype

```
UE::Interchange::TSetAttributeHelper::TSetAttributeHelper()
```

Явное объявление · строки 659–659

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447859"></a>

## UE::Interchange::TSetAttributeHelper::TSetAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 660 · prototype

```
UE::Interchange::TSetAttributeHelper::TSetAttributeHelper(const TSetAttributeHelper &)
```

Явное объявление · строки 660–660

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447860"></a>

## UE::Interchange::TSetAttributeHelper::TSetAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 661 · prototype

```
UE::Interchange::TSetAttributeHelper::TSetAttributeHelper(TSetAttributeHelper &&)
```

Явное объявление · строки 661–661

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1447861"></a>

## UE::Interchange::TSetAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 662 · prototype

```
TSetAttributeHelper & UE::Interchange::TSetAttributeHelper::operator =(const TSetAttributeHelper &)
```

Явное объявление · строки 662–662

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1447862"></a>

## UE::Interchange::TSetAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 663 · prototype

```
TSetAttributeHelper & UE::Interchange::TSetAttributeHelper::operator =(TSetAttributeHelper &&)
```

Явное объявление · строки 663–663

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1447863"></a>

## UE::Interchange::TSetAttributeHelper::~TSetAttributeHelper

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 665 · function

```
UE::Interchange::TSetAttributeHelper::~TSetAttributeHelper()
```

Передаёт управление Attributes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает Attributes.Reset()
```

<a id="sym-1447864"></a>

## UE::Interchange::TSetAttributeHelper::AddItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 674 · function

```
bool UE::Interchange::TSetAttributeHelper::AddItem(const ValueType & InValue)
```

AST · строки 674–693

```
676 Если (!CachedValues.Contains(InValue))
678   Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
679   Если (!ensure(AttributesPtr.IsValid()))
681     Возвращает false
684   Объявляет — FAttributeKey AttributeKey = GetIndexKey(CachedValues.Num());
685   Вызывает ensure(AttributesPtr->RegisterAttribute<ValueType>(AttributeKey, InValue) == EAttributeStorageResult::Operation_Success)
686   Вызывает CachedValues.Add(InValue, AttributeKey)
687   Вызывает KeyCountHandle.Set(CachedValues.Num())
689   Возвращает true
692 Возвращает false
```

<a id="sym-1447865"></a>

## UE::Interchange::TSetAttributeHelper::HasItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 695 · function

```
bool UE::Interchange::TSetAttributeHelper::HasItem(const ValueType & InValue) const
```

AST · строки 695–704

```
697 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
698 Если (!ensure(AttributesPtr.IsValid()))
700   Возвращает false
703 Возвращает CachedValues.Contains(InValue)
```

<a id="sym-1447866"></a>

## UE::Interchange::TSetAttributeHelper::RemoveItem

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 709 · function

```
bool UE::Interchange::TSetAttributeHelper::RemoveItem(const ValueType & InValue)
```

AST · строки 709–748

```
711 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
712 Если (!ensure(AttributesPtr.IsValid()))
714   Возвращает false
718 Объявляет — FAttributeKey* KeyToRemove = CachedValues.Find(InValue);
719 Если (!KeyToRemove)
721   Возвращает false
724 Вызывает AttributesPtr->UnregisterAttribute(*KeyToRemove)
725 Вызывает CachedValues.Remove(InValue)
726 Вызывает KeyCountHandle.Set(CachedValues.Num())
730 Объявляет — uint32 Index = 0;
731 Перебор — for (const TPair<ValueType, FAttributeKey>& Pair : CachedValues)
733   Объявляет — const FAttributeKey& AttributeKey = Pair.Value;
734   Объявляет — const FAttributeKey NewAttributeKey = GetIndexKey(Index++);
735   Если (NewAttributeKey == AttributeKey)
738     Переходит к следующей итерации — continue;
741   Вызывает AttributesPtr->UnregisterAttribute(AttributeKey)
742   Вызывает ensure(AttributesPtr->RegisterAttribute<ValueType>(NewAttributeKey, Pair.Key) == EAttributeStorageResult::Operation_Success)
744   Записывает в CachedValues[Pair.Key] значение NewAttributeKey
747 Возвращает true
```

<a id="sym-1447867"></a>

## UE::Interchange::TSetAttributeHelper::Reserve

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 750 · function

```
void UE::Interchange::TSetAttributeHelper::Reserve(int32 Number)
```

Передаёт управление CachedValues.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 750–753

```
752 Вызывает CachedValues.Reserve(Number)
```

<a id="sym-1447868"></a>

## UE::Interchange::TSetAttributeHelper::Empty

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 755 · function

```
void UE::Interchange::TSetAttributeHelper::Empty(int32 NumOfExpectedElements=0)
```

Передаёт управление EmptyInternal с аргументами NumOfExpectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает EmptyInternal(NumOfExpectedElements)
```

<a id="sym-1447869"></a>

## UE::Interchange::TSetAttributeHelper::GetCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 760 · function

```
int32 UE::Interchange::TSetAttributeHelper::GetCount() const
```

AST · строки 760–765

```
762 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
763 Вызывает ensure(AttributesPtr.IsValid())
764 Возвращает CachedValues.Num()
```

<a id="sym-1447870"></a>

## UE::Interchange::TSetAttributeHelper::operator =

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 767 · function

```
TSetAttributeHelper & UE::Interchange::TSetAttributeHelper::operator =(const TSet<ValueType> & InSet)
```

Границы Ctags · строки 767–786

```
769 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
770 Если (!ensure(AttributesPtr.IsValid()))
772   Возвращает *this
776 Вызывает EmptyInternal(InSet.Num())
778 Вызывает KeyCountHandle.Set(InSet.Num())
780 Перебор — for (const ValueType& Value : InSet)
782   Вызывает AddItem(Value)
785 Возвращает *this
```

<a id="sym-1447871"></a>

## UE::Interchange::TSetAttributeHelper::ToSet

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 788 · function

```
TSet<ValueType> UE::Interchange::TSetAttributeHelper::ToSet() const
```

AST · строки 788–801

```
790 Объявляет — TSet<ValueType> Set;
792 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
793 Если (!ensure(AttributesPtr.IsValid()))
795   Возвращает Set
798 Вызывает CachedValues.GetKeys(Set)
800 Возвращает Set
```

<a id="sym-1447872"></a>

## UE::Interchange::TSetAttributeHelper::RebuildCache

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 803 · function

```
void UE::Interchange::TSetAttributeHelper::RebuildCache()
```

AST · строки 803–831

```
805 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
807 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
808 Если (AttributesPtr.IsValid() && KeyCountHandle.IsValid())
810   Объявляет — int32 ItemCount;
811   Если (KeyCountHandle.Get(ItemCount) == EAttributeStorageResult::Operation_Success)
813     Вызывает CachedValues.Empty(ItemCount)
815     Цикл — for (int32 Index = 0; Index < ItemCount; Index++)
817       Объявляет — TAttributeHandle<ValueType> ValueAttribute = AttributesPtr->GetAttributeHandle<ValueType>(GetIndexKey(Index));
818       Если (!ValueAttribute.IsValid())
820         Переходит к следующей итерации — continue;
823       Объявляет — ValueType Value;
824       Если (ValueAttribute.Get(Value) == EAttributeStorageResult::Operation_Success)
826         Вызывает CachedValues.Add(Value, ValueAttribute.GetKey())
```

<a id="sym-1447873"></a>

## UE::Interchange::TSetAttributeHelper::EmptyInternal

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 834 · function

```
void UE::Interchange::TSetAttributeHelper::EmptyInternal(int32 NumOfExpectedElements)
```

AST · строки 834–850

```
836 Объявляет — TSharedPtr<FAttributeStorage, ESPMode::ThreadSafe> AttributesPtr = Attributes.Pin();
837 Если (!ensure(AttributesPtr.IsValid()))
839   Завершает вызов без значения
842 Перебор — for (const TPair<ValueType, FAttributeKey>& Pair : CachedValues)
844   Объявляет — const FAttributeKey& KeyAttribute = Pair.Value;
845   Вызывает AttributesPtr->UnregisterAttribute(KeyAttribute)
848 Вызывает CachedValues.Empty(NumOfExpectedElements)
849 Вызывает KeyCountHandle.Set(0)
```

<a id="sym-1447874"></a>

## UE::Interchange::TSetAttributeHelper::GetKeyCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 857 · function

```
FAttributeKey UE::Interchange::TSetAttributeHelper::GetKeyCount() const
```

AST · строки 857–860

```
859 Вызывает ensure(!KeyCount.Key.IsEmpty())
859 Возвращает KeyCount
```

<a id="sym-1447875"></a>

## UE::Interchange::TSetAttributeHelper::GetIndexKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeBaseNodeUtilities.h, строка 862 · function

```
FAttributeKey UE::Interchange::TSetAttributeHelper::GetIndexKey(int32 Index) const
```

AST · строки 862–866

```
864 Вызывает ensure(!KeyCount.Key.IsEmpty())
865 Возвращает UE::Interchange::BuildArrayKeyFromIndex(KeyCount.Key, Index)
```

<a id="sym-1447876"></a>

## UE::Interchange::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 156 · prototype

```
UE::Interchange::DECLARE_DELEGATE_RetVal_OneParam(bool,FApplyAttributeToAsset,UObject *)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FApplyAttributeToAsset,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1447877"></a>

## UE::Interchange::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 157 · prototype

```
UE::Interchange::DECLARE_DELEGATE_RetVal_OneParam(bool,FFillAttributeToAsset,UObject *)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFillAttributeToAsset,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1447878"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 161 · prototype

```
const FString & UE::Interchange::FFactoryBaseNodeStaticData::FactoryDependenciesBaseKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447017)

<a id="sym-1447879"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::AttributesAppliedThroughDelegatesBaseKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 162 · prototype

```
const FString & UE::Interchange::FFactoryBaseNodeStaticData::AttributesAppliedThroughDelegatesBaseKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447018)

<a id="sym-1447880"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 163 · prototype

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::ReimportStrategyFlagsKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447019)

<a id="sym-1447881"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 164 · prototype

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::SkipNodeImportKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447020)

<a id="sym-1447882"></a>

## UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 165 · prototype

```
const FAttributeKey & UE::Interchange::FFactoryBaseNodeStaticData::ForceNodeReimportKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447021)

<a id="sym-1447883"></a>

## UInterchangeFactoryBaseNode::UInterchangeFactoryBaseNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 192 · prototype

```
UInterchangeFactoryBaseNode::UInterchangeFactoryBaseNode()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447022)

<a id="sym-1447884"></a>

## UInterchangeFactoryBaseNode::Serialize

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 194 · function

```
void UInterchangeFactoryBaseNode::Serialize(FArchive & Ar)
```

AST · строки 194–202

```
196 Вызывает Super::Serialize(Ar)
198 Если (Ar.IsLoading() && bIsInitialized)
200   Вызывает FactoryDependencies.RebuildCache()
```

<a id="sym-1447885"></a>

## UInterchangeFactoryBaseNode::GetKeyDisplayName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 205 · prototype

```
FString UInterchangeFactoryBaseNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447023)

<a id="sym-1447886"></a>

## UInterchangeFactoryBaseNode::GetAttributeCategory

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 206 · prototype

```
FString UInterchangeFactoryBaseNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447024)

<a id="sym-1447887"></a>

## UInterchangeFactoryBaseNode::ShouldHideAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 207 · prototype

```
bool UInterchangeFactoryBaseNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447025)

<a id="sym-1447888"></a>

## UInterchangeFactoryBaseNode::GetReimportStrategyFlags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 215 · prototype

```
EReimportStrategyFlags UInterchangeFactoryBaseNode::GetReimportStrategyFlags() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447027)

Комментарий исходника

```
Return the reimport strategy flags.
```

<a id="sym-1447889"></a>

## UInterchangeFactoryBaseNode::SetReimportStrategyFlags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 222 · prototype

```
bool UInterchangeFactoryBaseNode::SetReimportStrategyFlags(const EReimportStrategyFlags & ReimportStrategyFlags)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447028)

Комментарий исходника

```
Change the reimport strategy flags.
```

<a id="sym-1447890"></a>

## UInterchangeFactoryBaseNode::ShouldSkipNodeImport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 232 · prototype

```
bool UInterchangeFactoryBaseNode::ShouldSkipNodeImport() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447029)

Комментарий исходника

```
Return true if this node should skip the factory import process, or false otherwise.
Nodes can be in a situation where we have to skip the import process because we cannot import the associated asset for multiple reasons. For example:
- An asset can already exist and represents a different type (UClass).
- An asset can already exist and is being compiled.
- An asset can already exist and is being imported by another concurrent import task (such as a user importing multiple files at the same time in the same content folder).
```

<a id="sym-1447891"></a>

## UInterchangeFactoryBaseNode::SetSkipNodeImport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 238 · prototype

```
bool UInterchangeFactoryBaseNode::SetSkipNodeImport()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447030)

Комментарий исходника

```
Add the skip node attribute. Use this function to cancel the creation of the Unreal asset. See ShouldSkipNodeImport for more documentation.
```

<a id="sym-1447892"></a>

## UInterchangeFactoryBaseNode::UnsetSkipNodeImport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 244 · prototype

```
bool UInterchangeFactoryBaseNode::UnsetSkipNodeImport()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447031)

Комментарий исходника

```
Remove the skip node attribute. See ShouldSkipNodeImport for more documentation.
```

<a id="sym-1447893"></a>

## UInterchangeFactoryBaseNode::GetObjectClass

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 250 · prototype

```
class:UClass * UInterchangeFactoryBaseNode::GetObjectClass() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447026)

Комментарий исходника

```
Return the UClass of the object we represent, so we can find the factory/writer.
```

<a id="sym-1447894"></a>

## UInterchangeFactoryBaseNode::GetCustomSubPath

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 256 · prototype

```
bool UInterchangeFactoryBaseNode::GetCustomSubPath(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447032)

Комментарий исходника

```
Return the custom sub-path under PackageBasePath where the assets will be created.
```

<a id="sym-1447895"></a>

## UInterchangeFactoryBaseNode::SetCustomSubPath

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 262 · prototype

```
bool UInterchangeFactoryBaseNode::SetCustomSubPath(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447033)

Комментарий исходника

```
Set the custom sub-path under PackageBasePath where the assets will be created.
```

<a id="sym-1447896"></a>

## UInterchangeFactoryBaseNode::GetCustomLevelUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 268 · prototype

```
bool UInterchangeFactoryBaseNode::GetCustomLevelUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447034)

Комментарий исходника

```
If this node represent a scene asset (actor), return a specific level in which we will create this scene asset.
```

<a id="sym-1447897"></a>

## UInterchangeFactoryBaseNode::SetCustomLevelUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 274 · prototype

```
bool UInterchangeFactoryBaseNode::SetCustomLevelUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447035)

Комментарий исходника

```
If this node represent a scene asset (actor), you can set a specific level in which we will create this scene asset.
```

<a id="sym-1447898"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependenciesCount

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 280 · prototype

```
int32 UInterchangeFactoryBaseNode::GetFactoryDependenciesCount() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447036)

Комментарий исходника

```
Retrieve the number of factory dependencies for this object.
```

<a id="sym-1447899"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependencies

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 286 · prototype

```
TSet<FString> UInterchangeFactoryBaseNode::GetFactoryDependencies() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447038)

Комментарий исходника

```
Retrieve the dependencies for this object.
```

<a id="sym-1447900"></a>

## UInterchangeFactoryBaseNode::GetFactoryDependency

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 293 · prototype

```
void UInterchangeFactoryBaseNode::GetFactoryDependency(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447037)

Комментарий исходника

```
Retrieve one dependency for this object.
```

<a id="sym-1447901"></a>

## UInterchangeFactoryBaseNode::HasFactoryDependency

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 299 · prototype

```
bool UInterchangeFactoryBaseNode::HasFactoryDependency(const FString & DependencyUid) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447039)

Комментарий исходника

```
Returns true if this factory node has a dependency on the factory which Uid is DependencyUid.
```

<a id="sym-1447902"></a>

## UInterchangeFactoryBaseNode::AddFactoryDependencyUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 305 · prototype

```
bool UInterchangeFactoryBaseNode::AddFactoryDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447040)

Комментарий исходника

```
Add one dependency to this object.
```

<a id="sym-1447903"></a>

## UInterchangeFactoryBaseNode::RemoveFactoryDependencyUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 311 · prototype

```
bool UInterchangeFactoryBaseNode::RemoveFactoryDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447041)

Комментарий исходника

```
Remove one dependency from this object.
```

<a id="sym-1447904"></a>

## UInterchangeFactoryBaseNode::GetCustomReferenceObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 317 · prototype

```
bool UInterchangeFactoryBaseNode::GetCustomReferenceObject(FSoftObjectPath & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447042)

Комментарий исходника

```
Return the custom ReferenceObject: the UObject this factory node has created.
```

<a id="sym-1447905"></a>

## UInterchangeFactoryBaseNode::SetCustomReferenceObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 323 · prototype

```
bool UInterchangeFactoryBaseNode::SetCustomReferenceObject(const FSoftObjectPath & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447043)

Комментарий исходника

```
Set the custom ReferenceObject: the UObject this factory node has created.
```

<a id="sym-1447906"></a>

## UInterchangeFactoryBaseNode::BuildFactoryNodeUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 325 · prototype

```
FString UInterchangeFactoryBaseNode::BuildFactoryNodeUid(const FString & TranslatedNodeUid)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447044)

<a id="sym-1447907"></a>

## UInterchangeFactoryBaseNode::BuildTranslatedNodeUid

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 326 · prototype

```
FString UInterchangeFactoryBaseNode::BuildTranslatedNodeUid(const FString & InFactoryNodeUid)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447045)

<a id="sym-1447908"></a>

## UInterchangeFactoryBaseNode::AddApplyAndFillDelegates

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 335 · prototype

```
void UInterchangeFactoryBaseNode::AddApplyAndFillDelegates(const FString & NodeAttributeKey,UClass * ObjectClass,const FName PropertyName)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447924)

Комментарий исходника

```
Adds the delegates that will read and write the attribute value to a UObject.
@param NodeAttributeKey	The key of the attribute for which we are adding the delegates.
@param ObjectClass		The class of the object that we will apply and fill on.
@param PropertyName		The name of the property of the ObjectClass that we will read and write to.
```

<a id="sym-1447909"></a>

## UInterchangeFactoryBaseNode::ApplyAttributeToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 345 · prototype

```
bool UInterchangeFactoryBaseNode::ApplyAttributeToObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447927)

Комментарий исходника

```
Writes an attribute value to a UObject.
@param NodeAttributeKey	The key for the attribute to write.
@param Object			The object to write to.
@param PropertyName		The name of the property to write to on the Object.
@result					True if the operation succeeded.
```

<a id="sym-1447910"></a>

## UInterchangeFactoryBaseNode::FillAttributeFromObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 355 · prototype

```
bool UInterchangeFactoryBaseNode::FillAttributeFromObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1448.md#sym-1447928) · [вариант 2](symbols-1448.md#sym-1447929) · [вариант 3](symbols-1448.md#sym-1447930)

Комментарий исходника

```
Reads an attribute value from a UObject.
@param NodeAttributeKey	The key for the attribute to read.
@param Object			The object to read from.
@param PropertyName		The name of the property to read from on the Object.
@result					True if the operation succeeded.
```

<a id="sym-1447911"></a>

## UInterchangeFactoryBaseNode::CopyWithObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 362 · function

```
void UInterchangeFactoryBaseNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

Передаёт управление UInterchangeBaseNode::CopyStorage с аргументами SourceNode, this. Сам вызов записан как отдельная инструкция.

AST · строки 362–366

```
365 Вызывает UInterchangeBaseNode::CopyStorage(SourceNode, this)
```

<a id="sym-1447912"></a>

## UInterchangeFactoryBaseNode::ApplyAllCustomAttributeToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 373 · prototype

```
void UInterchangeFactoryBaseNode::ApplyAllCustomAttributeToObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447046)

Комментарий исходника

```
Each Attribute that was set and has a delegate set for the specified UObject->UClass will
have the delegate executed so it applies the attribute to the UObject property.
See the macros IMPLEMENT_NODE_ATTRIBUTE_SETTER at the top of the file to know how delegates are setup for properties.
```

<a id="sym-1447913"></a>

## UInterchangeFactoryBaseNode::FillAllCustomAttributeFromObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 375 · prototype

```
void UInterchangeFactoryBaseNode::FillAllCustomAttributeFromObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447047)

<a id="sym-1447914"></a>

## UInterchangeFactoryBaseNode::RestoreAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 380 · prototype

```
void UInterchangeFactoryBaseNode::RestoreAllCustomAttributeDelegates()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447048)

Комментарий исходника

```
Adds apply and fill delegates for attributes again that were using custom delegates.
```

<a id="sym-1447915"></a>

## UInterchangeFactoryBaseNode::RemoveCustomAttributesForClass

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 386 · prototype

```
void UInterchangeFactoryBaseNode::RemoveCustomAttributesForClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447049)

Комментарий исходника

```
Removes all custom attribute delegates registered for the provided class.
@param Class				The class used to pick which delegates to remove.
```

<a id="sym-1447916"></a>

## UInterchangeFactoryBaseNode::RemoveAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 391 · prototype

```
void UInterchangeFactoryBaseNode::RemoveAllCustomAttributeDelegates()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447050)

Комментарий исходника

```
Removes all custom attribute delegates that are currently added.
```

<a id="sym-1447917"></a>

## UInterchangeFactoryBaseNode::DuplicateWithObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 399 · prototype

```
UInterchangeFactoryBaseNode * UInterchangeFactoryBaseNode::DuplicateWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447051)

Комментарий исходника

```
Copies all the custom attributes from SourceNode to this node, and
gets the appropriate values from Object.
@param SourceNode		The source factory node to copy from.
@param Object			The object to fill custom attributes' values from, if applicable.
```

<a id="sym-1447918"></a>

## UInterchangeFactoryBaseNode::ShouldForceNodeReimport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 406 · prototype

```
bool UInterchangeFactoryBaseNode::ShouldForceNodeReimport() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447052)

Комментарий исходника

```
Return whether or not an object should be created even if it has been deleted in the editor.
Return false by default.
```

<a id="sym-1447919"></a>

## UInterchangeFactoryBaseNode::SetForceNodeReimport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 412 · prototype

```
bool UInterchangeFactoryBaseNode::SetForceNodeReimport()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447053)

Комментарий исходника

```
Allow the creation of the Unreal object even if it has been previously deleted in the editor.
```

<a id="sym-1447920"></a>

## UInterchangeFactoryBaseNode::UnsetForceNodeReimport

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 418 · prototype

```
bool UInterchangeFactoryBaseNode::UnsetForceNodeReimport()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447054)

Комментарий исходника

```
Disallow the creation of the Unreal object if it has been previously deleted in the editor.
```

<a id="sym-1447921"></a>

## UInterchangeFactoryBaseNode::IsRuntimeImportAllowed

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 425 · function

```
bool UInterchangeFactoryBaseNode::IsRuntimeImportAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 425–428

```
427 Возвращает true
```

<a id="sym-1447922"></a>

## UInterchangeFactoryBaseNode::OnRestoreAllCustomAttributeDelegates

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 434 · prototype

```
void UInterchangeFactoryBaseNode::OnRestoreAllCustomAttributeDelegates()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447055)

Комментарий исходника

```
Adds apply and fill delegates for attributes again that were using custom delegates.
```

<a id="sym-1447923"></a>

## UInterchangeFactoryBaseNode::ApplyPropertyValueToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 445 · prototype

```
bool UInterchangeFactoryBaseNode::ApplyPropertyValueToObject(const PropertyType & Value,UObject * Object,const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447931)

Комментарий исходника

```
Writes a value to an UObject's property.
@param Value				The value to write.
@param Object			The object to write to.
@param PropertyName		The name of the property to write to on the Object.
@result					True if the operation succeeded.
```

<a id="sym-1447924"></a>

## UInterchangeFactoryBaseNode::AddApplyAndFillDelegates

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 471 · function

```
void UInterchangeFactoryBaseNode::AddApplyAndFillDelegates(const FString & NodeAttributeKey,UClass * ObjectClass,const FName PropertyName)
```

AST · строки 471–490

```
473 Объявляет — TArray<UE::Interchange::FApplyAttributeToAsset>& ApplyDelegates = ApplyCustomAttributeDelegates.FindOrAdd(ObjectClass);
474 Вызывает ApplyDelegates.Add( UE::Interchange::FApplyAttributeToAsset::CreateLambda( [NodeAttributeKey, PropertyName, this](UObject* Asset) { return ApplyAttributeToObject<AttributeType>(NodeAttributeKey, Asset, PropertyName); }) )
482 Объявляет — TArray<UE::Interchange::FFillAttributeToAsset>& FillDelegates = FillCustomAttributeDelegates.FindOrAdd(ObjectClass);
483 Вызывает FillDelegates.Add( UE::Interchange::FApplyAttributeToAsset::CreateLambda( [NodeAttributeKey, PropertyName, this](UObject* Asset) { return FillAttributeFromObject<AttributeType>(NodeAttributeKey, Asset, PropertyName); }) )
```

<a id="sym-1447925"></a>

## UInterchangeFactoryBaseNode::AddApplyAndFillDelegates::__anon28badcd40102

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 477 · function

```
UInterchangeFactoryBaseNode::AddApplyAndFillDelegates::__anon28badcd40102(UObject* Asset)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [NodeAttributeKey, PropertyName, this]
478 Возвращает ApplyAttributeToObject<AttributeType>(NodeAttributeKey, Asset, PropertyName)
```

<a id="sym-1447926"></a>

## UInterchangeFactoryBaseNode::AddApplyAndFillDelegates::__anon28badcd40202

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 486 · function

```
UInterchangeFactoryBaseNode::AddApplyAndFillDelegates::__anon28badcd40202(UObject* Asset)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [NodeAttributeKey, PropertyName, this]
487 Возвращает FillAttributeFromObject<AttributeType>(NodeAttributeKey, Asset, PropertyName)
```

<a id="sym-1447927"></a>

## UInterchangeFactoryBaseNode::ApplyAttributeToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 493 · function

```
bool UInterchangeFactoryBaseNode::ApplyAttributeToObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName) const
```

AST · строки 493–507

```
495 Если (!Object)
497   Возвращает false
500 Объявляет — AttributeType ValueData;
501 Если (GetAttribute<AttributeType>(NodeAttributeKey, ValueData))
503   Возвращает ApplyPropertyValueToObject(ValueData, Object, PropertyName)
506 Возвращает false
```

<a id="sym-1447928"></a>

## UInterchangeFactoryBaseNode::FillAttributeFromObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 510 · function

```
bool UInterchangeFactoryBaseNode::FillAttributeFromObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName)
```

AST · строки 510–539

```
512 Объявляет — TVariant<UObject*, uint8*> Container;
513 Вызывает Container.Set<UObject*>(Object)
514 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
516   Объявляет — AttributeType* PropertyValueAddress;
517   Если (Container.IsType<UObject*>())
519     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<AttributeType>(Container.Get<UObject*>())
521   Иначе
523     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<AttributeType>(Container.Get<uint8*>())
527   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
529     Объявляет — const bool bPropertyValue = BoolProperty->GetPropertyValue(PropertyValueAddress);
530     Возвращает SetAttribute(NodeAttributeKey, bPropertyValue)
532   Иначе
534     Возвращает SetAttribute(NodeAttributeKey, *PropertyValueAddress)
538 Возвращает false
```

<a id="sym-1447929"></a>

## UInterchangeFactoryBaseNode::FillAttributeFromObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 546 · function

```
bool UInterchangeFactoryBaseNode::FillAttributeFromObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName)
```

Границы Ctags · строки 546–574

```
548 Объявляет — TVariant<UObject*, uint8*> Container;
549 Вызывает Container.Set<UObject*>(Object)
550 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
552   Объявляет — FString* PropertyValueAddress;
553   Если (Container.IsType<UObject*>())
555     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<FString>(Container.Get<UObject*>())
557   Иначе
559     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<FString>(Container.Get<uint8*>())
562   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
564     Объявляет — UObject* ObjectValue = ObjectProperty->GetObjectPropertyValue(PropertyValueAddress);
565     Возвращает SetAttribute(NodeAttributeKey, ObjectValue->GetPathName())
567   Иначе
569     Возвращает SetAttribute(NodeAttributeKey, *PropertyValueAddress)
573 Возвращает false
```

<a id="sym-1447930"></a>

## UInterchangeFactoryBaseNode::FillAttributeFromObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 581 · function

```
bool UInterchangeFactoryBaseNode::FillAttributeFromObject(const FString & NodeAttributeKey,UObject * Object,const FName PropertyName)
```

Границы Ctags · строки 581–610

```
583 Объявляет — TVariant<UObject*, uint8*> Container;
584 Вызывает Container.Set<UObject*>(Object)
585 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
587   Объявляет — bool* PropertyValueAddress;
588   Если (Container.IsType<UObject*>())
590     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<bool>(Container.Get<UObject*>())
592   Иначе
594     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<bool>(Container.Get<uint8*>())
598   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
600     Объявляет — const bool bPropertyValue = BoolProperty->GetPropertyValue(PropertyValueAddress);
601     Возвращает SetAttribute(NodeAttributeKey, bPropertyValue)
603   Иначе
605     Возвращает SetAttribute(NodeAttributeKey, *PropertyValueAddress)
609 Возвращает false
```

<a id="sym-1447931"></a>

## UInterchangeFactoryBaseNode::ApplyPropertyValueToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 613 · function

```
bool UInterchangeFactoryBaseNode::ApplyPropertyValueToObject(const PropertyType & Value,UObject * Object,const FName PropertyName) const
```

AST · строки 613–640

```
615 Если (!Object)
617   Возвращает false
620 Объявляет — TVariant<UObject*, uint8*> Container;
621 Вызывает Container.Set<UObject*>(Object)
622 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
624   Объявляет — PropertyType* PropertyValueAddress;
625   Если (Container.IsType<UObject*>())
627     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<PropertyType>(Container.Get<UObject*>())
629   Иначе
631     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<PropertyType>(Container.Get<uint8*>())
634   Записывает в *PropertyValueAddress значение Value
636   Возвращает true
639 Возвращает false
```

<a id="sym-1447932"></a>

## UInterchangeFactoryBaseNode::ApplyPropertyValueToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 647 · function

```
bool UInterchangeFactoryBaseNode::ApplyPropertyValueToObject(const FString & Value,UObject * Object,const FName PropertyName) const
```

Границы Ctags · строки 647–680

```
649 Если (!Object)
651   Возвращает false
654 Объявляет — TVariant<UObject*, uint8*> Container;
655 Вызывает Container.Set<UObject*>(Object)
656 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
658   Объявляет — FString* PropertyValueAddress;
659   Если (Container.IsType<UObject*>())
661     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<FString>(Container.Get<UObject*>())
663   Иначе
665     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<FString>(Container.Get<uint8*>())
668   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
670     Вызывает ObjectProperty->SetObjectPropertyValue(PropertyValueAddress, FSoftObjectPath(Value).TryLoad())
672   Иначе
674     Записывает в *PropertyValueAddress значение Value
677   Возвращает true
679 Возвращает false
```

<a id="sym-1447933"></a>

## UInterchangeFactoryBaseNode::ApplyPropertyValueToObject

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeFactoryBaseNode.h, строка 687 · function

```
bool UInterchangeFactoryBaseNode::ApplyPropertyValueToObject(const bool & Value,UObject * Object,const FName PropertyName) const
```

Границы Ctags · строки 687–721

```
689 Если (!Object)
691   Возвращает false
694 Объявляет — TVariant<UObject*, uint8*> Container;
695 Вызывает Container.Set<UObject*>(Object)
696 Если (FProperty* Property = InterchangePrivateNodeBase::FindPropertyByPathChecked(Container, Object->GetClass(), PropertyName.ToString()))
698   Объявляет — bool* PropertyValueAddress;
699   Если (Container.IsType<UObject*>())
701     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<bool>(Container.Get<UObject*>())
703   Иначе
705     Записывает в PropertyValueAddress значение Property->ContainerPtrToValuePtr<bool>(Container.Get<uint8*>())
709   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
711     Вызывает BoolProperty->SetPropertyValue(PropertyValueAddress, Value)
713   Иначе
715     Записывает в *PropertyValueAddress значение Value
718   Возвращает true
720 Возвращает false
```

<a id="sym-1447934"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 22 · prototype

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447056)

<a id="sym-1447935"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 23 · prototype

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447057)

<a id="sym-1447936"></a>

## UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 24 · prototype

```
const FString & UE::Interchange::FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447058)

<a id="sym-1447937"></a>

## UInterchangeSourceNode::UInterchangeSourceNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 36 · prototype

```
UInterchangeSourceNode::UInterchangeSourceNode()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447061)

<a id="sym-1447938"></a>

## UInterchangeSourceNode::InitializeSourceNode

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 46 · prototype

```
void UInterchangeSourceNode::InitializeSourceNode(const FString & UniqueID,const FString & DisplayLabel,UInterchangeBaseNodeContainer * NodeContainer)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447062)

Комментарий исходника

```
Initialize the base data of the node. Adds it to NodeContainer.
@param UniqueID - The unique ID for this node.
@param DisplayLabel - The name of the node.
```

<a id="sym-1447939"></a>

## UInterchangeSourceNode::GetTypeName

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 51 · prototype

```
FString UInterchangeSourceNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447063)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-1447940"></a>

## UInterchangeSourceNode::FindOrCreateUniqueInstance

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 54 · prototype

```
UInterchangeSourceNode * UInterchangeSourceNode::FindOrCreateUniqueInstance(UInterchangeBaseNodeContainer * NodeContainer)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447064)

Комментарий исходника

```
Translators that want to modify the common data should ensure they create the unique common pipeline node.
```

<a id="sym-1447941"></a>

## UInterchangeSourceNode::GetUniqueInstance

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 58 · prototype

```
const UInterchangeSourceNode * UInterchangeSourceNode::GetUniqueInstance(const UInterchangeBaseNodeContainer * NodeContainer)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447065)

Комментарий исходника

```
This function should be use by pipelines to avoid creating a node. If the unique instance doesn't exist, returns nullptr.
```

<a id="sym-1447942"></a>

## UInterchangeSourceNode::GetCustomSourceFrameRateNumerator

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 62 · prototype

```
bool UInterchangeSourceNode::GetCustomSourceFrameRateNumerator(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447066)

Комментарий исходника

```
Query the source frame rate numerator.
```

<a id="sym-1447943"></a>

## UInterchangeSourceNode::SetCustomSourceFrameRateNumerator

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 66 · prototype

```
bool UInterchangeSourceNode::SetCustomSourceFrameRateNumerator(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447067)

Комментарий исходника

```
Set the source frame rate numerator.
```

<a id="sym-1447944"></a>

## UInterchangeSourceNode::GetCustomSourceFrameRateDenominator

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 70 · prototype

```
bool UInterchangeSourceNode::GetCustomSourceFrameRateDenominator(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447068)

Комментарий исходника

```
Query the source frame rate denominator.
```

<a id="sym-1447945"></a>

## UInterchangeSourceNode::SetCustomSourceFrameRateDenominator

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 74 · prototype

```
bool UInterchangeSourceNode::SetCustomSourceFrameRateDenominator(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447069)

Комментарий исходника

```
Set the source frame rate denominator.
```

<a id="sym-1447946"></a>

## UInterchangeSourceNode::GetCustomSourceTimelineStart

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 79 · prototype

```
bool UInterchangeSourceNode::GetCustomSourceTimelineStart(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447070)

Комментарий исходника

```
Query the start of the source timeline.
```

<a id="sym-1447947"></a>

## UInterchangeSourceNode::SetCustomSourceTimelineStart

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 84 · prototype

```
bool UInterchangeSourceNode::SetCustomSourceTimelineStart(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447071)

Комментарий исходника

```
Set the start of the source timeline.
```

<a id="sym-1447948"></a>

## UInterchangeSourceNode::GetCustomSourceTimelineEnd

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 89 · prototype

```
bool UInterchangeSourceNode::GetCustomSourceTimelineEnd(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447072)

Комментарий исходника

```
Query the end of the source timeline.
```

<a id="sym-1447949"></a>

## UInterchangeSourceNode::SetCustomSourceTimelineEnd

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 94 · prototype

```
bool UInterchangeSourceNode::SetCustomSourceTimelineEnd(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447073)

Комментарий исходника

```
Set the end of the source timeline.
```

<a id="sym-1447950"></a>

## UInterchangeSourceNode::GetCustomAnimatedTimeStart

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 99 · prototype

```
bool UInterchangeSourceNode::GetCustomAnimatedTimeStart(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447074)

Комментарий исходника

```
Query the start of the source animated time.
```

<a id="sym-1447951"></a>

## UInterchangeSourceNode::SetCustomAnimatedTimeStart

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 104 · prototype

```
bool UInterchangeSourceNode::SetCustomAnimatedTimeStart(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447075)

Комментарий исходника

```
Set the start of the source animated time.
```

<a id="sym-1447952"></a>

## UInterchangeSourceNode::GetCustomAnimatedTimeEnd

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 109 · prototype

```
bool UInterchangeSourceNode::GetCustomAnimatedTimeEnd(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447076)

Комментарий исходника

```
Query the end of the source animated time.
```

<a id="sym-1447953"></a>

## UInterchangeSourceNode::SetCustomAnimatedTimeEnd

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 114 · prototype

```
bool UInterchangeSourceNode::SetCustomAnimatedTimeEnd(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447077)

Комментарий исходника

```
Set the end of the source animated time.
```

<a id="sym-1447954"></a>

## UInterchangeSourceNode::GetCustomImportUnusedMaterial

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 118 · prototype

```
bool UInterchangeSourceNode::GetCustomImportUnusedMaterial(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447078)

Комментарий исходника

```
Query whether to import materials that aren't used.
```

<a id="sym-1447955"></a>

## UInterchangeSourceNode::SetCustomImportUnusedMaterial

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 122 · prototype

```
bool UInterchangeSourceNode::SetCustomImportUnusedMaterial(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447079)

Комментарий исходника

```
Set whether to import materials that aren't used.
```

<a id="sym-1447956"></a>

## UInterchangeSourceNode::SetExtraInformation

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 127 · prototype

```
bool UInterchangeSourceNode::SetExtraInformation(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447080)

Комментарий исходника

```
Set Extra Information that we want to show in the Config Panel (such as File Information).
```

<a id="sym-1447957"></a>

## UInterchangeSourceNode::RemoveExtraInformation

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 131 · prototype

```
bool UInterchangeSourceNode::RemoveExtraInformation(const FString & Name)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447081)

Комментарий исходника

```
Remove Extra Information that we dont want to show in the Config Panel.
```

<a id="sym-1447958"></a>

## UInterchangeSourceNode::GetExtraInformation

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 135 · prototype

```
void UInterchangeSourceNode::GetExtraInformation(TMap<FString,FString> & OutExtraInformation) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447082)

Комментарий исходника

```
Get Extra Information that we want to show in the Config Panel (such as File Information).
```

<a id="sym-1447959"></a>

## UInterchangeSourceNode::GetCustomAxisConversionInverseTransform

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 140 · prototype

```
bool UInterchangeSourceNode::GetCustomAxisConversionInverseTransform(FTransform & AxisConversionInverseTransform) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447083)

Комментарий исходника

```
Query Axis Conversion Inverse Transform (Primarily used for Socket transform calculations.).
```

<a id="sym-1447960"></a>

## UInterchangeSourceNode::SetCustomAxisConversionInverseTransform

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 144 · prototype

```
bool UInterchangeSourceNode::SetCustomAxisConversionInverseTransform(const FTransform & AxisConversionInverseTransform)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447084)

Комментарий исходника

```
Set the Axis Conversion Inverse Transform (Primarily used for Socket transform calculations.).
```

<a id="sym-1447961"></a>

## UInterchangeSourceNode::GetCustomSubPathPrefix

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 152 · prototype

```
bool UInterchangeSourceNode::GetCustomSubPathPrefix(FString & Prefix) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447085)

Комментарий исходника

```
Gets a prefix that should be added to factory node SubPath custom attributes.
For example this can contain the imported scene's name, so that we create an additional content folder named
after it to contain the imported assets.
```

<a id="sym-1447962"></a>

## UInterchangeSourceNode::SetCustomSubPathPrefix

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 156 · prototype

```
bool UInterchangeSourceNode::SetCustomSubPathPrefix(const FString & Prefix)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447086)

Комментарий исходника

```
Sets the prefix that should be added to factory node SubPath custom attributes.
```

<a id="sym-1447963"></a>

## UInterchangeSourceNode::GetCustomUseAssetTypeSubPathSuffix

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 168 · prototype

```
bool UInterchangeSourceNode::GetCustomUseAssetTypeSubPathSuffix(bool & Suffix) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447087)

Комментарий исходника

```
Gets whether factory nodes for this import should have a suffix named after their asset category added to their
custom sub path attribute. For example, if this is set then imported StaticMesh assets will be placed inside of
an additional content folder named "StaticMeshes".

Note that this is done automatically for all factory nodes created by the generic assets pipeline, but must be
handled manually by calling FillSubPathFromSourceNode() from InterchangePipelineHelper.h for any factory nodes
that other pipelines may create.
```

<a id="sym-1447964"></a>

## UInterchangeSourceNode::SetCustomUseAssetTypeSubPathSuffix

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 175 · prototype

```
bool UInterchangeSourceNode::SetCustomUseAssetTypeSubPathSuffix(const bool & Suffix)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447088)

Комментарий исходника

```
Sets whether factory nodes for this import should have a suffix named after their asset category added to their
custom sub path attribute.
```

<a id="sym-1447965"></a>

## UInterchangeSourceNode::GetCustomReimportStrategyFlags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 179 · prototype

```
bool UInterchangeSourceNode::GetCustomReimportStrategyFlags(uint8 & StrategyFlag) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447089)

Комментарий исходника

```
Get the reimport strategy based on EReimportStrategyFlags
```

<a id="sym-1447966"></a>

## UInterchangeSourceNode::SetCustomReimportStrategyFlags

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 183 · prototype

```
bool UInterchangeSourceNode::SetCustomReimportStrategyFlags(uint8 StrategyFlag)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447090)

Комментарий исходника

```
Set the reimport strategy based on EReimportStrategyFlags
```

<a id="sym-1447967"></a>

## UInterchangeSourceNode::GetCustomSkeletalMeshFrontAxis

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 187 · prototype

```
bool UInterchangeSourceNode::GetCustomSkeletalMeshFrontAxis(uint8 & AttributeValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447091)

Комментарий исходника

```
Get the value of the front axis to be used when importing skeletal meshes.
```

<a id="sym-1447968"></a>

## UInterchangeSourceNode::SetCustomSkeletalMeshFrontAxis

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 191 · prototype

```
bool UInterchangeSourceNode::SetCustomSkeletalMeshFrontAxis(uint8 AttributeValue)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447092)

Комментарий исходника

```
Set the value of the front axis to be used when importing skeletal meshes.
```

<a id="sym-1447969"></a>

## UInterchangeSourceNode::GetCustomNaniteTriangleThreshold

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 195 · prototype

```
bool UInterchangeSourceNode::GetCustomNaniteTriangleThreshold(int64 & MinNumTriangles) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447093)

Комментарий исходника

```
Gets the minimum triangle count a mesh needs to have in order to get Nanite enabled for it when bBuildNanite is true on the static mesh pipeline.
```

<a id="sym-1447970"></a>

## UInterchangeSourceNode::SetCustomNaniteTriangleThreshold

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 199 · prototype

```
bool UInterchangeSourceNode::SetCustomNaniteTriangleThreshold(const int64 & MinNumTriangles)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447094)

Комментарий исходника

```
Sets the minimum triangle count a mesh needs to have in order to get Nanite enabled for it when bBuildNanite is true on the static mesh pipeline.
```

<a id="sym-1447971"></a>

## UInterchangeSourceNode::GetCustomAllowSceneRootAsJoint

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 203 · prototype

```
bool UInterchangeSourceNode::GetCustomAllowSceneRootAsJoint(bool & bAllowSceneRootAsJoint) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447095)

Комментарий исходника

```
Gets, if the skeleton processing should accept a SceneRoot as a joint (root node), for when import is forced as Skeletal.
```

<a id="sym-1447972"></a>

## UInterchangeSourceNode::SetCustomAllowSceneRootAsJoint

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 207 · prototype

```
bool UInterchangeSourceNode::SetCustomAllowSceneRootAsJoint(const bool & bAllowSceneRootAsJoint)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447096)

Комментарий исходника

```
Sets, if the skeleton processing should accept a SceneRoot as a joint (root node), for when import is forced as Skeletal.
```

<a id="sym-1447973"></a>

## UInterchangeSourceNode::GetCustomAlignSkeletalMeshInScene

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 219 · prototype

```
bool UInterchangeSourceNode::GetCustomAlignSkeletalMeshInScene(bool & AlignSkeletalMeshInScene) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447097)

Комментарий исходника

```
Gets, SkeletalMeshes requires the Scene Transforms to be aligned with the Skeleton. 
If false then Skeleton and SkeletalMesh should be aligned on Asset level already.
(prior to the Scene Composition)
For example:
	true:=FBX
	false:=glTF
```

<a id="sym-1447974"></a>

## UInterchangeSourceNode::SetCustomAlignSkeletalMeshInScene

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 223 · prototype

```
bool UInterchangeSourceNode::SetCustomAlignSkeletalMeshInScene(const bool & AlignSkeletalMeshInScene)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447098)

Комментарий исходника

```
Sets, if SkeletalMeshes requires the Scene Transforms to be aligned with the Skeleton.
```

<a id="sym-1447975"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 226 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SourceFrameRateNumerator)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447976"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 227 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SourceFrameRateDenominator)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447977"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 228 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SourceTimelineStart)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447978"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 229 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SourceTimelineEnd)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447979"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 230 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AnimatedTimeStart)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447980"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 231 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AnimatedTimeEnd)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447981"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 232 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ImportUnusedMaterial)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447982"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 233 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AxisConversionInverseTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447983"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 234 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SubPathPrefix)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447984"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 235 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(UseAssetTypeSubPathSuffix)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447985"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 236 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ReimportStrategyFlags)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447986"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 237 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SkeletalMeshFrontAxis)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447987"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 238 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(NaniteTriangleThreshold)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447988"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 239 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AllowSceneRootAsJoint)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447989"></a>

## UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeSourceNode.h, строка 240 · prototype

```
UInterchangeSourceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AlignSkeletalMeshInScene)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-1447990"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 59 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const ValueType & Value,const TOptional<FString> & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448014)

Комментарий исходника

```
Create a user-defined attribute with a value and a optional payload key.
param UserDefinedAttributeName - The name of the user-defined attribute.
param Value - The value of the user-defined attribute.
param PayloadKey - The translator payload key to retrieve the FRichCurve animation for this user-defined attribute.
Note - User-defined attributes are the user custom attributes from the DCC translated node (for example, extra attributes in Maya).
       The payload key points to an FRichCurve payload.
```

<a id="sym-1447991"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Boolean

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 62 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Boolean(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const bool & Value,const FString & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447099)

<a id="sym-1447992"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Float

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 65 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Float(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const float & Value,const FString & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447100)

<a id="sym-1447993"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Double

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 68 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Double(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const double & Value,const FString & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447101)

<a id="sym-1447994"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Int32

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 71 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Int32(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const int32 & Value,const FString & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447102)

<a id="sym-1447995"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 74 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const FString & Value,const FString & PayloadKey,bool RequiresDelegate=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447103)

<a id="sym-1447996"></a>

## UInterchangeUserDefinedAttributesAPI::RemoveUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 84 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::RemoveUserDefinedAttribute(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447104)

Комментарий исходника

```
Remove the specified user-defined attribute.
@param UserDefinedAttributeName - The name of the user-defined attribute to remove.
@return - True if the attribute exists and was removed, or if the attribute doesn't exist. Returns false if the attribute exists but could not be removed.
Note - User-defined attributes are the user custom attributes from the DCC translated node (for example, extra attributes in Maya).
       The payload key points to an FRichCurve payload.
```

<a id="sym-1447997"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 95 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,ValueType & OutValue,TOptional<FString> & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448015)

Комментарий исходника

```
Get the value of a user-defined attribute and an optional payload key.
@param UserDefinedAttributeName - The name of the user-defined attribute.
@param OutValue - The value of the user-defined attribute.
@param OutPayloadKey - The translator payload key to retrieve the FRichCurve animation for this user-defined attribute.
Note - User-defined attributes are the user custom attributes from the DCC translated node (for example, extra attributes in Maya).
       The payload key points to an FRichCurve payload.
```

<a id="sym-1447998"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Boolean

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 98 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Boolean(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,bool & OutValue,FString & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447105)

<a id="sym-1447999"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Float

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 101 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Float(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,float & OutValue,FString & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447106)

<a id="sym-1448000"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Double

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 104 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Double(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,double & OutValue,FString & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447107)

