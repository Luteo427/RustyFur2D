# Записи 1326001–1327000

[По модулям](README.md) · [Предыдущий том](symbols-1326.md) · [Следующий том](symbols-1328.md)

<a id="sym-1326001"></a>

## UEdGraphNode::BreakAllNodeLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 487 · function

```
void UEdGraphNode::BreakAllNodeLinks(bool bAlwaysMarkDirty)
```

AST · строки 487–517

```
489 Объявляет — TSet<UEdGraphNode*> NodeList;
491 Вызывает NodeList.Add(this)
494 Цикл — for (int32 PinIdx = 0; PinIdx < Pins.Num(); ++PinIdx)
496   Если (UEdGraphPin* Pin = Pins[PinIdx])
499     Перебор — for (UEdGraphPin* Connection : Pin->LinkedTo)
501       Если (Connection != nullptr)
503         Вызывает NodeList.Add(Connection->GetOwningNode())
507     Объявляет — constexpr bool bNotifyNodes = false;
508     Вызывает Pin->BreakAllPinLinks(bNotifyNodes, bAlwaysMarkDirty)
513 Перебор — for (UEdGraphNode* Node : NodeList)
515   Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-1326002"></a>

## UEdGraphNode::GetPinHoverText

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 519 · function

```
void UEdGraphNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 519–523

```
521 Вызывает ensure(Pin.GetOwningNode() == this)
522 Записывает в HoverTextOut значение Pin.PinToolTip
```

<a id="sym-1326003"></a>

## UEdGraphNode::SnapToGrid

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 525 · function

```
void UEdGraphNode::SnapToGrid(uint32 GridSnapSize)
```

AST · строки 525–529

```
527 Записывает в NodePosX значение GridSnapSize * (NodePosX / GridSnapSize)
528 Записывает в NodePosY значение GridSnapSize * (NodePosY / GridSnapSize)
```

<a id="sym-1326004"></a>

## UEdGraphNode::ShowVisualWarning

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 531 · function

```
bool UEdGraphNode::ShowVisualWarning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 531–534

```
533 Возвращает false
```

<a id="sym-1326005"></a>

## UEdGraphNode::GetVisualWarningTooltipText

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 536 · function

```
FText UEdGraphNode::GetVisualWarningTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает FText()
```

<a id="sym-1326006"></a>

## UEdGraphNode::GetGraph

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 541 · function

```
class:UEdGraph * UEdGraphNode::GetGraph() const
```

AST · строки 541–552

```
543 Объявляет — UEdGraph* Graph = Cast<UEdGraph>(GetOuter());
544 Если (Graph == nullptr && IsValidChecked(this))
546   Если (GetOuter() != GetTransientPackage())
548     Вызывает ensureMsgf(false, TEXT("EdGraphNode::GetGraph : '%s' does not have a UEdGraph as an Outer."), *GetPathName())
551 Возвращает Graph
```

<a id="sym-1326007"></a>

## UEdGraphNode::DestroyNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 554 · function

```
void UEdGraphNode::DestroyNode()
```

AST · строки 554–561

```
556 Объявляет — UEdGraph* ParentGraph = GetGraph();
557 Вызывает check(ParentGraph)
560 Вызывает ParentGraph->RemoveNode(this)
```

<a id="sym-1326008"></a>

## UEdGraphNode::RemovePinAt

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 563 · function

```
void UEdGraphNode::RemovePinAt(const int32 PinIndex,const EEdGraphPinDirection PinDirection)
```

AST · строки 563–574

```
565 Вызывает Modify()
567 Объявляет — UEdGraphPin* OldPin = GetPinWithDirectionAt(PinIndex, PinDirection);
568 Вызывает checkf(OldPin, TEXT("Tried to remove a non-existent pin."))
570 Вызывает OldPin->BreakAllPinLinks()
571 Вызывает RemovePin(OldPin)
573 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1326009"></a>

## UEdGraphNode::GetSchema

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 576 · function

```
const class UEdGraphSchema * UEdGraphNode::GetSchema() const
```

AST · строки 576–580

```
578 Объявляет — UEdGraph* ParentGraph = GetGraph();
579 Возвращает ParentGraph ? ParentGraph->GetSchema() : NULL
```

<a id="sym-1326010"></a>

## UEdGraphNode::IsCompatibleWithGraph

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 582 · function

```
bool UEdGraphNode::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 582–585

```
584 Возвращает CanCreateUnderSpecifiedSchema(Graph->GetSchema())
```

<a id="sym-1326011"></a>

## UEdGraphNode::GetNodeTitleColor

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 587 · function

```
FLinearColor UEdGraphNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.4f, 0.62f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает FLinearColor(0.4f, 0.62f, 1.0f)
```

<a id="sym-1326012"></a>

## UEdGraphNode::GetNodeTitleTextColor

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 592 · function

```
FLinearColor UEdGraphNode::GetNodeTitleTextColor() const
```

AST · строки 592–600

```
594 Объявляет — FLinearColor ReturnTextColor = FLinearColor::White;
595 Если (!IsNodeEnabled() || IsDisplayAsDisabledForced() || IsNodeUnrelated())
597   Обновляет ReturnTextColor операцией *= с FLinearColor(1.0f, 1.0f, 1.0f, 0.3f)
599 Возвращает ReturnTextColor
```

<a id="sym-1326013"></a>

## UEdGraphNode::GetNodeCommentColor

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 602 · function

```
FLinearColor UEdGraphNode::GetNodeCommentColor() const
```

AST · строки 602–605

```
604 Возвращает FLinearColor::White
```

<a id="sym-1326014"></a>

## UEdGraphNode::GetNodeBodyTintColor

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 607 · function

```
FLinearColor UEdGraphNode::GetNodeBodyTintColor() const
```

AST · строки 607–610

```
609 Возвращает FLinearColor::White
```

<a id="sym-1326015"></a>

## UEdGraphNode::GetTooltipText

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 612 · function

```
FText UEdGraphNode::GetTooltipText() const
```

AST · строки 612–615

```
614 Возвращает GetClass()->GetToolTipText()
```

<a id="sym-1326016"></a>

## UEdGraphNode::GetDocumentationExcerptName

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 617 · function

```
FString UEdGraphNode::GetDocumentationExcerptName() const
```

AST · строки 617–623

```
621 Объявляет — UClass* MyClass = GetClass();
622 Возвращает FString::Printf(TEXT("%s%s"), MyClass->GetPrefixCPP(), *MyClass->GetName())
```

<a id="sym-1326017"></a>

## UEdGraphNode::GetIconAndTint

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 625 · function

```
FSlateIcon UEdGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 625–629

```
627 Объявляет — static const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Default_16x");
628 Возвращает Icon
```

<a id="sym-1326018"></a>

## UEdGraphNode::GetDescriptiveCompiledName

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 631 · function

```
FString UEdGraphNode::GetDescriptiveCompiledName() const
```

AST · строки 631–634

```
633 Возвращает GetFName().GetPlainNameString()
```

<a id="sym-1326019"></a>

## UEdGraphNode::ResizeNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 636 · function

```
void UEdGraphNode::ResizeNode(const FVector2f & NewSize)
```

AST с фрагментами · строки 636–641

```
638 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ResizeNode(FVector2D(NewSize));
640 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1326020"></a>

## UEdGraphNode::IsDeprecated

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 643 · function

```
bool UEdGraphNode::IsDeprecated() const
```

AST · строки 643–646

```
645 Возвращает GetClass()->HasAnyClassFlags(CLASS_Deprecated)
```

<a id="sym-1326021"></a>

## UEdGraphNode::GetDeprecationResponse

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 648 · function

```
FEdGraphNodeDeprecationResponse UEdGraphNode::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

AST · строки 648–664

```
650 Объявляет — FEdGraphNodeDeprecationResponse Response;
652 Если (DeprecationType == EEdGraphNodeDeprecationType::NodeTypeIsDeprecated)
654   Записывает в Response.MessageType значение EEdGraphNodeDeprecationMessageType::Warning
655   Записывает в Response.MessageText значение NSLOCTEXT("EdGraphCompiler", "NodeDeprecated_Warning", "@@ is deprecated; please replace or remove it.")
657 Иначе
657   Если (DeprecationType == EEdGraphNodeDeprecationType::NodeHasDeprecatedReference)
659     Записывает в Response.MessageType значение EEdGraphNodeDeprecationMessageType::Warning
660     Записывает в Response.MessageText значение NSLOCTEXT("EdGraphCompiler", "NodeDeprecatedReference_Note", "@@ has a deprecated reference; please replace or remove it.")
663 Возвращает Response
```

<a id="sym-1326022"></a>

## UEdGraphNode::AddReferencedObjects

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 666 · function

```
void UEdGraphNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 666–678

```
668 Вызывает Super::AddReferencedObjects(InThis, Collector)
670 Объявляет — UEdGraphNode* This = CastChecked<UEdGraphNode>(InThis);
671 Перебор — for (UEdGraphPin* Pin : This->Pins)
673   Если (Pin)
675     Вызывает Pin->AddStructReferencedObjects(Collector)
```

<a id="sym-1326023"></a>

## UEdGraphNode::PreSave

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 680 · function

```
void UEdGraphNode::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 680–691

```
682 Вызывает Super::PreSave(ObjectSaveContext)
684 Ветка препроцессора — #if WITH_EDITORONLY_DATA
685   Если (!NodeUpgradeMessage.IsEmpty())
688     Записывает в NodeUpgradeMessage значение FText::GetEmpty()
```

<a id="sym-1326024"></a>

## UEdGraphNode::PostLoad

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 693 · function

```
void UEdGraphNode::PostLoad()
```

AST · строки 693–732

```
695 Вызывает Super::PostLoad()
698 Если (!NodeGuid.IsValid() && !IsTemplate() && GetLinker() && GetLinker()->IsPersistent() && GetLinker()->IsLoading())
700   Вызывает UE_LOGF(LogBlueprint, Warning, "Node '%ls' missing NodeGuid, this can cause deterministic cooking issues please resave package.", *GetPathName())
703   Вызывает CreateNewGuid()
707 Если (GetLinkerUEVersion() < VER_UE4_POST_DUPLICATE_NODE_GUID)
709   Вызывает UE_LOGF(LogBlueprint, Warning, "Node '%ls' missing NodeGuid because of upgrade from old package version, this can cause deterministic cooking issues please resave package.", *GetPathName())
712   Вызывает CreateNewGuid()
715 Если (GetLinkerUEVersion() < VER_UE4_GRAPH_INTERACTIVE_COMMENTBUBBLES)
717   Записывает в bCommentBubbleVisible значение !NodeComment.IsEmpty()
720 Если (DeprecatedPins.Num())
722   Перебор — for (UEdGraphPin_Deprecated* LegacyPin : DeprecatedPins)
724     Вызывает LegacyPin->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_NonTransactional)
725     Вызывает LegacyPin->SetFlags(RF_Transient)
726     Вызывает LegacyPin->MarkAsGarbage()
729   Вызывает DeprecatedPins.Empty()
```

<a id="sym-1326025"></a>

## UEdGraphNode::PostEditChangeProperty

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 734 · function

```
void UEdGraphNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 734–742

```
736 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
738 Если (const UEdGraphSchema* Schema = GetSchema())
740   Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-1326026"></a>

## UEdGraphNode::PostEditUndo

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 744 · function

```
void UEdGraphNode::PostEditUndo()
```

AST · строки 744–749

```
746 Вызывает UEdGraphPin::ResolveAllPinReferences()
748 Возвращает UObject::PostEditUndo()
```

<a id="sym-1326027"></a>

## UEdGraphNode::ExportCustomProperties

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 751 · function

```
void UEdGraphNode::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 751–761

```
753 Вызывает Super::ExportCustomProperties(Out, Indent)
755 Перебор — for (const UEdGraphPin* Pin : Pins)
757   Объявляет — FString PinString;
758   Вызывает Pin->ExportTextItem(PinString, PPF_Delimited)
759   Вызывает Out.Logf(TEXT("%sCustomProperties Pin %s\r\n"), FCString::Spc(Indent), *PinString)
```

<a id="sym-1326028"></a>

## UEdGraphNode::ImportCustomProperties

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 763 · function

```
void UEdGraphNode::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 763–781

```
765 Вызывает Super::ImportCustomProperties(SourceText, Warn)
767 Если (FParse::Command(&SourceText, TEXT("Pin")))
769   Объявляет — UEdGraphPin* NewPin = UEdGraphPin::CreatePin(this);
770   Объявляет — const bool bParseSuccess = NewPin->ImportTextItem(SourceText, PPF_Delimited, this, GWarn);
771   Если (bParseSuccess)
773     Вызывает Pins.Add(NewPin)
775   Иначе
778     Вызывает Pins.Add(nullptr)
```

<a id="sym-1326029"></a>

## UEdGraphNode::BeginDestroy

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 783 · function

```
void UEdGraphNode::BeginDestroy()
```

AST · строки 783–793

```
785 Перебор — for (UEdGraphPin* Pin : Pins)
787   Вызывает Pin->MarkAsGarbage()
790 Вызывает Pins.Empty()
792 Вызывает Super::BeginDestroy()
```

<a id="sym-1326030"></a>

## UEdGraphNode::CreateNewGuid

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 795 · function

```
void UEdGraphNode::CreateNewGuid()
```

AST · строки 795–798

```
797 Записывает в NodeGuid значение FGuid::NewGuid()
```

<a id="sym-1326031"></a>

## UEdGraphNode::CreateDeterministicGuid

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 801 · function

```
void UEdGraphNode::CreateDeterministicGuid()
```

AST · строки 801–804

```
803 Записывает в NodeGuid значение FGuid::NewDeterministicGuid(GetPathName())
```

<a id="sym-1326032"></a>

## UEdGraphNode::FindDiffs

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 807 · function

```
void UEdGraphNode::FindDiffs(UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

AST · строки 807–821

```
809 Если (OtherNode != nullptr)
811   Объявляет — FDiffSingleResult Diff;
812   Записывает в Diff.Diff значение EDiffType::NODE_PROPERTY
813   Записывает в Diff.Node1 значение this
814   Записывает в Diff.Node2 значение OtherNode
815   Записывает в Diff.ToolTip значение LOCTEXT("DIF_NodePropertyToolTip", "A Property of the node has changed")
816   Записывает в Diff.Category значение EDiffType::MODIFICATION
819   Вызывает DiffProperties(GetClass(), OtherNode->GetClass(), this, OtherNode, Results, Diff)
```

<a id="sym-1326033"></a>

## UEdGraphNode::DestroyPin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 823 · function

```
void UEdGraphNode::DestroyPin(UEdGraphPin * Pin)
```

Передаёт управление Pin->MarkAsGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 823–826

```
825 Вызывает Pin->MarkAsGarbage()
```

<a id="sym-1326034"></a>

## UEdGraphNode::CanDuplicateNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 828 · function

```
bool UEdGraphNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 828–831

```
830 Возвращает true
```

<a id="sym-1326035"></a>

## UEdGraphNode::CanUserDeleteNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 833 · function

```
bool UEdGraphNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 833–836

```
835 Возвращает true
```

<a id="sym-1326036"></a>

## UEdGraphNode::GetNodeTitle

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 838 · function

```
FText UEdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 838–841

```
840 Возвращает FText::FromString(GetClass()->GetName())
```

<a id="sym-1326037"></a>

## UEdGraphNode::GetFindReferenceSearchString

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 843 · function

```
FString UEdGraphNode::GetFindReferenceSearchString() const
```

AST · строки 843–846

```
845 Возвращает GetNodeTitle(ENodeTitleType::ListView).ToString()
```

<a id="sym-1326038"></a>

## UEdGraphNode::GetFindReferenceSearchString

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 848 · function

```
FString UEdGraphNode::GetFindReferenceSearchString(EGetFindReferenceSearchStringFlags InFlags) const
```

Возвращает результат GetFindReferenceSearchString_Impl с аргументами InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает GetFindReferenceSearchString_Impl(InFlags)
```

<a id="sym-1326039"></a>

## UEdGraphNode::GetJumpTargetForDoubleClick

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 853 · function

```
UObject * UEdGraphNode::GetJumpTargetForDoubleClick() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 853–856

```
855 Возвращает nullptr
```

<a id="sym-1326040"></a>

## UEdGraphNode::CanJumpToDefinition

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 858 · function

```
bool UEdGraphNode::CanJumpToDefinition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 858–861

```
860 Возвращает false
```

<a id="sym-1326041"></a>

## UEdGraphNode::JumpToDefinition

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 863 · function

```
void UEdGraphNode::JumpToDefinition() const
```

AST · строки 863–866

```
864 Пустое тело функции.
```

<a id="sym-1326042"></a>

## UEdGraphNode::GetPinDisplayName

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 868 · function

```
FText UEdGraphNode::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 868–871

```
870 Возвращает GetSchema()->GetPinDisplayName(Pin)
```

<a id="sym-1326043"></a>

## UEdGraphNode::GetPinIndex

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 873 · function

```
int32 UEdGraphNode::GetPinIndex(UEdGraphPin * Pin) const
```

Возвращает результат Pins.Find с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–876

```
875 Возвращает Pins.Find(Pin)
```

<a id="sym-1326044"></a>

## UEdGraphNode::ShouldDrawNodeAsControlPointOnly

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 878 · function

```
bool UEdGraphNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 878–883

```
880 Записывает в OutInputPinIndex значение -1
881 Записывает в OutOutputPinIndex значение -1
882 Возвращает false
```

<a id="sym-1326045"></a>

## UEdGraphNode::GetPinAt

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 886 · function

```
UEdGraphPin * UEdGraphNode::GetPinAt(int32 index) const
```

AST · строки 886–893

```
888 Если (Pins.Num() > index)
890   Возвращает Pins[index]
892 Возвращает nullptr
```

<a id="sym-1326046"></a>

## UEdGraphNode::GetPinWithDirectionAt

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 895 · function

```
UEdGraphPin * UEdGraphNode::GetPinWithDirectionAt(int32 PinIndex,EEdGraphPinDirection PinDirection) const
```

AST · строки 895–912

```
898 Объявляет — int32 MatchingPinCount = 0;
899 Перебор — for (UEdGraphPin* Pin : Pins)
901   Если (Pin->Direction == PinDirection)
903     Если (PinIndex == MatchingPinCount)
905       Возвращает Pin
907     Операция — ++MatchingPinCount
911 Возвращает nullptr
```

<a id="sym-1326047"></a>

## UEdGraphNode::AddSearchMetaDataInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 914 · function

```
void UEdGraphNode::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 914–941

```
916 Если (GetSchema() == nullptr)
918   Вызывает ensure(false)
919   Завершает вызов без значения
923 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_Name, GetNodeTitle(ENodeTitleType::ListView)))
926 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_ClassName, FText::FromString(GetClass()->GetName())))
929 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_NodeGuid, FText::FromString(NodeGuid.ToString(EGuidFormats::Digits))))
932 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_SchemaName, FText::FromString(GetSchema()->GetClass()->GetName())))
935 Объявляет — FLinearColor GlyphColor = FLinearColor::White;
936 Объявляет — FSlateIcon Icon = GetIconAndTint(GlyphColor);
937 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_Glyph, FText::FromName(Icon.GetStyleName())))
938 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_GlyphStyleSet, FText::FromName(Icon.GetStyleSetName())))
939 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_GlyphColor, FText::FromString(GlyphColor.ToString())))
940 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_Comment, FText::FromString(NodeComment)))
```

<a id="sym-1326048"></a>

## UEdGraphNode::AddPinSearchMetaDataInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 943 · function

```
void UEdGraphNode::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 943–950

```
946 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_Name, Pin->GetSchema()->GetPinDisplayName(Pin)))
949 Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_DefaultValue, Pin->GetDefaultAsText()))
```

<a id="sym-1326049"></a>

## UEdGraphNode::OnUpdateCommentText

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 952 · function

```
void UEdGraphNode::OnUpdateCommentText(const FString & NewComment)
```

AST · строки 952–960

```
954 Если ( !NodeComment.Equals( NewComment ))
956   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "CommentCommitted", "Comment Changed" ) );
957   Вызывает Modify()
958   Записывает в NodeComment значение NewComment
```

<a id="sym-1326050"></a>

## UEdGraphNode::GetKeywords

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 962 · function

```
FText UEdGraphNode::GetKeywords() const
```

AST · строки 962–965

```
964 Возвращает GetClass()->GetMetaDataText(TEXT("Keywords"), TEXT("UObjectKeywords"), GetClass()->GetFullGroupName(false))
```

<a id="sym-1326051"></a>

## UEdGraphNode::AddNodeUpgradeNote

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 967 · function

```
void UEdGraphNode::AddNodeUpgradeNote(FText InUpgradeNote)
```

AST · строки 967–979

```
969 Ветка препроцессора — #if WITH_EDITORONLY_DATA
970   Если (NodeUpgradeMessage.IsEmpty())
972     Записывает в NodeUpgradeMessage значение InUpgradeNote
974   Иначе
976     Записывает в NodeUpgradeMessage значение FText::Format(FText::FromString(TEXT("{0}\n{1}")), NodeUpgradeMessage, InUpgradeNote)
```

<a id="sym-1326052"></a>

## UEdGraphNode::ShouldMakeCommentBubbleVisible

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 981 · function

```
bool UEdGraphNode::ShouldMakeCommentBubbleVisible() const
```

AST · строки 981–984

```
983 Возвращает bCommentBubbleMakeVisible
```

<a id="sym-1326053"></a>

## UEdGraphNode::SetMakeCommentBubbleVisible

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 986 · function

```
void UEdGraphNode::SetMakeCommentBubbleVisible(bool MakeVisible)
```

Выполняет присваивание bCommentBubbleMakeVisible из MakeVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 986–989

```
988 Записывает в bCommentBubbleMakeVisible значение MakeVisible
```

<a id="sym-1326054"></a>

## UEdGraphNode::ForEachNodeDirectlyConnected

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 991 · function

```
void UEdGraphNode::ForEachNodeDirectlyConnected(TFunctionRef<void (UEdGraphNode *)> Func)
```

AST · строки 991–1013

```
993 Объявляет — TSet<UEdGraphNode*> DirectNeighbors;
994 Перебор — for( UEdGraphPin* Pin : Pins )
996   Если (Pin->LinkedTo.Num() > 0)
998     Перебор — for(UEdGraphPin* Connection : Pin->LinkedTo)
1001       Если (Connection->GetOwningNode() != this)
1003         Вызывает DirectNeighbors.Add(Connection->GetOwningNode())
1009 Перебор — for(UEdGraphNode* Neighbor : DirectNeighbors)
1011   Вызывает Func(Neighbor)
```

<a id="sym-1326055"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedIf

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1015 · function

```
void UEdGraphNode::ForEachNodeDirectlyConnectedIf(TFunctionRef<bool (const UEdGraphPin * Pin)> Filter,TFunctionRef<void (UEdGraphNode *)> Func)
```

AST · строки 1015–1037

```
1017 Объявляет — TSet<UEdGraphNode*> NeighborsAcceptedForConsideration;
1018 Перебор — for( UEdGraphPin* Pin : Pins )
1020   Если (Pin->LinkedTo.Num() > 0 && Filter(Pin))
1022     Перебор — for(UEdGraphPin* Connection : Pin->LinkedTo)
1025       Если (Connection->GetOwningNode() != this)
1027         Вызывает NeighborsAcceptedForConsideration.Add(Connection->GetOwningNode())
1033 Перебор — for(UEdGraphNode* Neighbor : NeighborsAcceptedForConsideration)
1035   Вызывает Func(Neighbor)
```

<a id="sym-1326056"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToInputs

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1039 · function

```
void UEdGraphNode::ForEachNodeDirectlyConnectedToInputs(TFunctionRef<void (UEdGraphNode *)> Func)
```

AST · строки 1039–1052

```
1041 Вызывает ForEachNodeDirectlyConnectedIf( [](const UEdGraphPin* Pin) { if(Pin->Direction == EGPD_Input) { return true; } return false; }, Func )
```

<a id="sym-1326057"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToInputs::__anond9f418a30202

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1043 · function

```
UEdGraphNode::ForEachNodeDirectlyConnectedToInputs::__anond9f418a30202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1043–1049

```
1042 Захват лямбды — []
1044 Если (Pin->Direction == EGPD_Input)
1046   Возвращает true
1048 Возвращает false
```

<a id="sym-1326058"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1054 · function

```
void UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs(TFunctionRef<void (UEdGraphNode *)> Func)
```

AST · строки 1054–1067

```
1056 Вызывает ForEachNodeDirectlyConnectedIf( [](const UEdGraphPin* Pin) { if(Pin->Direction == EGPD_Output) { return true; } return false; }, Func )
```

<a id="sym-1326059"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs::__anond9f418a30302

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1058 · function

```
UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs::__anond9f418a30302(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1058–1064

```
1057 Захват лямбды — []
1059 Если (Pin->Direction == EGPD_Output)
1061   Возвращает true
1063 Возвращает false
```

<a id="sym-1326060"></a>

## UEdGraphNode::IsSnappedToAny

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1069 · function

```
bool UEdGraphNode::IsSnappedToAny(const TSet<TObjectPtr<UObject>> & NodeSet) const
```

AST · строки 1069–1089

```
1071 Перебор — for (const UEdGraphPin* Pin : Pins)
1073   Перебор — for (UEdGraphPin* Connection : Pin->LinkedTo)
1075     Если (Connection->IsSnappedParentOf(this))
1077       Если ( NodeSet.Contains(Connection->GetOwningNode()))
1079         Возвращает true
1081       Иначе
1081         Если (Connection->GetOwningNode()->IsSnappedToAny(NodeSet))
1083           Возвращает true
1088 Возвращает false
```

<a id="sym-1326061"></a>

## UEdGraphNode::GetRootSnappedParent

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1091 · function

```
UEdGraphNode * UEdGraphNode::GetRootSnappedParent(const TSet<TObjectPtr<UObject>> & NodeSet) const
```

AST · строки 1091–1113

```
1093 Перебор — for (const UEdGraphPin* Pin : Pins)
1095   Перебор — for (UEdGraphPin* Connection : Pin->LinkedTo)
1097     Если (Connection->IsSnappedParentOf(this))
1099       Объявляет — UEdGraphNode* OwningNode = Connection->GetOwningNode();
1100       Если ( NodeSet.Contains(OwningNode))
1102         Возвращает OwningNode
1104       Записывает в OwningNode значение OwningNode->GetRootSnappedParent(NodeSet)
1105       Если (OwningNode)
1107         Возвращает OwningNode
1112 Возвращает nullptr
```

<a id="sym-1326062"></a>

## UEdGraphNode::IsInDevelopmentMode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1117 · function

```
bool UEdGraphNode::IsInDevelopmentMode() const
```

AST · строки 1117–1125

```
1119 Ветка препроцессора — #if WITH_EDITOR
1121   Возвращает !IsRunningCookCommandlet() || GetDefault<UCookerSettings>()->bCompileBlueprintsInDevelopmentMode
1122   Ветка препроцессора — #else
1123     Возвращает false
```

<a id="sym-1326063"></a>

## UEdGraphNode::IsAutomaticallyPlacedGhostNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1127 · function

```
bool UEdGraphNode::IsAutomaticallyPlacedGhostNode() const
```

AST · строки 1127–1130

```
1129 Возвращает !bUserSetEnabledState && (EnabledState == ENodeEnabledState::Disabled)
```

<a id="sym-1326064"></a>

## UEdGraphNode::MakeAutomaticallyPlacedGhostNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 1132 · function

```
void UEdGraphNode::MakeAutomaticallyPlacedGhostNode()
```

AST · строки 1132–1137

```
1134 Записывает в EnabledState значение ENodeEnabledState::Disabled
1135 Записывает в NodeComment значение LOCTEXT("DisabledNodeComment", "This node is disabled and will not be called.\nDrag off pins to build functionality.").ToString()
1136 Записывает в bUserSetEnabledState значение false
```

<a id="sym-1326065"></a>

## UEdGraphNode_Documentation::UEdGraphNode_Documentation

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 20 · function

```
UEdGraphNode_Documentation::UEdGraphNode_Documentation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–29

```
21 Инициализирует — : Super( ObjectInitializer )
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в bCanResizeNode значение true
25   Записывает в bCanRenameNode значение false
27 Записывает в Link значение TEXT( "Shared/GraphNodes/Blueprint" )
28 Записывает в Excerpt значение TEXT( "UEdGraphNode_Documentation" )
```

<a id="sym-1326066"></a>

## UEdGraphNode_Documentation::PostPlacedNewNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 32 · function

```
void UEdGraphNode_Documentation::PostPlacedNewNode()
```

AST · строки 32–35

```
34 Записывает в NodeComment значение TEXT( "" )
```

<a id="sym-1326067"></a>

## UEdGraphNode_Documentation::GetTooltipText

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 37 · function

```
FText UEdGraphNode_Documentation::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "DocumentationBlock_Tooltip", "UDN Documentation Excerpt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает NSLOCTEXT("K2Node", "DocumentationBlock_Tooltip", "UDN Documentation Excerpt")
```

<a id="sym-1326068"></a>

## UEdGraphNode_Documentation::GetNodeTitle

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 42 · function

```
FText UEdGraphNode_Documentation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 42–55

```
44 Объявляет — FText NodeTitle;
45 Если (TitleType == ENodeTitleType::MenuTitle)
47   Записывает в NodeTitle значение NSLOCTEXT("K2Node", "DocumentationBlock_ListTitle", "Add Documentation Node...")
49 Иначе
51   Записывает в NodeTitle значение NSLOCTEXT("K2Node", "DocumentationBlock_Title", "UDN Documentation Excerpt")
54 Возвращает NodeTitle
```

<a id="sym-1326069"></a>

## UEdGraphNode_Documentation::GetIconAndTint

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 57 · function

```
FSlateIcon UEdGraphNode_Documentation::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 57–61

```
59 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation");
60 Возвращает Icon
```

<a id="sym-1326070"></a>

## UEdGraphNode_Documentation::GetPinNameOverride

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 63 · function

```
FText UEdGraphNode_Documentation::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат GetNodeTitle с аргументами  ENodeTitleType::ListView . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetNodeTitle( ENodeTitleType::ListView )
```

<a id="sym-1326071"></a>

## UEdGraphNode_Documentation::ResizeNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 68 · function

```
void UEdGraphNode_Documentation::ResizeNode(const FVector2f & NewSize)
```

AST · строки 68–75

```
70 Если ( bCanResizeNode )
72   Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.Y)
73   Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.X)
```

<a id="sym-1326072"></a>

## UEdGraphNode_Documentation::SetBounds

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 77 · function

```
void UEdGraphNode_Documentation::SetBounds(const class FSlateRect & Rect)
```

AST · строки 77–85

```
79 Записывает в NodePosX значение Rect.Left
80 Записывает в NodePosY значение Rect.Top
82 Объявляет — FVector2f Size = Rect.GetSize();
83 Записывает в NodeWidth значение Size.X
84 Записывает в NodeHeight значение Size.Y
```

<a id="sym-1326073"></a>

## UEdGraphNode_Documentation::OnRenameNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 87 · function

```
void UEdGraphNode_Documentation::OnRenameNode(const FString & NewName)
```

Выполняет присваивание NodeComment из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в NodeComment значение NewName
```

<a id="sym-1326074"></a>

## UEdGraphNode_Documentation::MakeNameValidator

Source/Runtime/Engine/Private/EdGraph/EdGraphNode_Documentation.cpp, строка 92 · function

```
TSharedPtr<class INameValidatorInterface> UEdGraphNode_Documentation::MakeNameValidator() const
```

AST · строки 92–96

```
95 Возвращает MakeShareable( new FDummyNameValidator( EValidatorResult::Ok ))
```

<a id="sym-1326075"></a>

## FPinDeletionQueue::Get

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 40 · function

```
FPinDeletionQueue * FPinDeletionQueue::Get()
```

AST · строки 40–44

```
42 Объявляет — static FPinDeletionQueue* Instance = new FPinDeletionQueue;
43 Возвращает Instance
```

<a id="sym-1326076"></a>

## FPinDeletionQueue::Add

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 46 · function

```
void FPinDeletionQueue::Add(UEdGraphPin * PinToDelete)
```

AST · строки 46–51

```
48 Объявляет — FPinDeletionQueue* PinDeletionQueue = Get();
49 Объявляет — FWriteScopeLock ScopeLock(PinDeletionQueue->PinsToDeleteLock);
50 Вызывает PinDeletionQueue->PinsToDelete.Add(PinToDelete)
```

<a id="sym-1326077"></a>

## FPinDeletionQueue::Tick

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 53 · function

```
void FPinDeletionQueue::Tick(float DeltaTime)
```

AST · строки 53–65

```
55 Объявляет — TArray<UEdGraphPin*> LocalPinsToDelete;
57 Объявляет — FWriteScopeLock ScopeLock(PinsToDeleteLock);
58 Вызывает Swap(LocalPinsToDelete, PinsToDelete)
61 Перебор — for (UEdGraphPin* Pin : LocalPinsToDelete)
63   Операция — delete Pin
```

<a id="sym-1326078"></a>

## FPinDeletionQueue::IsTickable

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 67 · function

```
bool FPinDeletionQueue::IsTickable() const
```

AST · строки 67–71

```
69 Объявляет — FReadScopeLock ScopeLock(PinsToDeleteLock);
70 Возвращает (PinsToDelete.Num() > 0)
```

<a id="sym-1326079"></a>

## FPinDeletionQueue::GetStatId

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 74 · function

```
TStatId FPinDeletionQueue::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPinDeletionQueue, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPinDeletionQueue, STATGROUP_Tickables)
```

<a id="sym-1326080"></a>

## FPinDeletionQueue::~FPinDeletionQueue

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 79 · prototype

```
FPinDeletionQueue::~FPinDeletionQueue()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1326081"></a>

## FPinDeletionQueue::FPinDeletionQueue

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 83 · prototype

```
FPinDeletionQueue::FPinDeletionQueue()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1326082"></a>

## FGraphConnectionSanitizer::AddCorruptGraph

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 91 · prototype

```
void FGraphConnectionSanitizer::AddCorruptGraph(UEdGraph * CorruptGraph)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326084)

<a id="sym-1326083"></a>

## FGraphConnectionSanitizer::SanitizeConnectionsForCorruptGraphs

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 92 · prototype

```
void FGraphConnectionSanitizer::SanitizeConnectionsForCorruptGraphs()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326085)

<a id="sym-1326084"></a>

## FGraphConnectionSanitizer::AddCorruptGraph

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 97 · function

```
void FGraphConnectionSanitizer::AddCorruptGraph(UEdGraph * CorruptGraph)
```

Передаёт управление CorruptGraphs.Add с аргументами CorruptGraph. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает CorruptGraphs.Add(CorruptGraph)
```

<a id="sym-1326085"></a>

## FGraphConnectionSanitizer::SanitizeConnectionsForCorruptGraphs

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 102 · function

```
void FGraphConnectionSanitizer::SanitizeConnectionsForCorruptGraphs()
```

AST · строки 102–141

```
104 Перебор — for(UEdGraph* CorruptGraph : CorruptGraphs)
107   Перебор — for(UEdGraphNode* Node : CorruptGraph->Nodes)
109     Объявляет — TArray<UEdGraphPin*>& NodePins = Node->Pins;
110     Цикл — for(int32 I = NodePins.Num() - 1; I >= 0; --I )
112       Объявляет — UEdGraphPin* CurrentPin = NodePins[I];
114       Если (CurrentPin == nullptr)
116         Вызывает NodePins.RemoveAtSwap(I)
118       Иначе
120         Объявляет — TArray<UEdGraphPin*>& PinLinkedTo = CurrentPin->LinkedTo;
121         Цикл — for( int32 J = PinLinkedTo.Num() - 1; J >= 0; --J )
123           Объявляет — UEdGraphPin* CurrentLinkedToPin = PinLinkedTo[J];
124           Если (CurrentLinkedToPin == nullptr)
126             Вызывает PinLinkedTo.RemoveAtSwap(J)
128           Иначе
130             Если (!CurrentLinkedToPin->LinkedTo.Contains(CurrentPin))
132               Вызывает PinLinkedTo.RemoveAtSwap(J)
140 Вызывает CorruptGraphs.Empty()
```

<a id="sym-1326086"></a>

## FEdGraphPinType::PostSerialize

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 152 · function

```
void FEdGraphPinType::PostSerialize(const FArchive & Ar)
```

AST · строки 152–161

```
154 Если (Ar.UEVer() < VER_UE4_EDGRAPHPINTYPE_SERIALIZATION)
156   Если (bIsArray_DEPRECATED)
158     Записывает в ContainerType значение EPinContainerType::Array
```

<a id="sym-1326087"></a>

## FEdGraphPinType::Serialize

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 163 · function

```
bool FEdGraphPinType::Serialize(FArchive & Ar)
```

AST · строки 163–346

```
165 Если (Ar.UEVer() < VER_UE4_EDGRAPHPINTYPE_SERIALIZATION)
167   Возвращает false
170 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
171 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
172 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
174 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PinsStoreFName)
176   Операция — Ar << PinCategory
177   Операция — Ar << PinSubCategory
179 Иначе
181   Объявляет — FString PinCategoryStr;
182   Операция — Ar << PinCategoryStr
183   Записывает в PinCategory значение *PinCategoryStr
185   Объявляет — FString PinSubCategoryStr;
186   Операция — Ar << PinSubCategoryStr
187   Записывает в PinSubCategory значение *PinSubCategoryStr
190 Если (Ar.UEVer() < VER_UE4_ADDED_SOFT_OBJECT_PATH)
193   Если (PinCategory == TEXT("asset"))
195     Записывает в PinCategory значение TEXT("softobject")
197   Иначе
197     Если (PinCategory == TEXT("assetclass"))
199       Записывает в PinCategory значение TEXT("softclass")
205 Если (!Ar.IsObjectReferenceCollector() || Ar.IsModifyingWeakAndStrongReferences() || Ar.IsPersistent())
207   Объявляет — UObject* Object = PinSubCategoryObject.Get(true);
208   Операция — Ar << Object
209   Если (Ar.IsLoading() || Ar.IsModifyingWeakAndStrongReferences())
211     Записывает в PinSubCategoryObject значение Object
215 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::EdGraphPinContainerType)
217   Операция — Ar << ContainerType
218   Если (IsMap())
220     Операция — Ar << PinValueType
223 Иначе
225   Объявляет — bool bIsMap = false;
226   Объявляет — bool bIsSet = false;
227   Объявляет — bool bIsArray = false;
229   Вызывает Ar.UsingCustomVersion(FBlueprintsObjectVersion::GUID)
230   Если (Ar.CustomVer(FBlueprintsObjectVersion::GUID) >= FBlueprintsObjectVersion::AdvancedContainerSupport)
232     Операция — Ar << bIsMap
233     Если (bIsMap)
235       Операция — Ar << PinValueType
237     Операция — Ar << bIsSet
240   Операция — Ar << bIsArray
242   Если (Ar.IsLoading())
244     Записывает в ContainerType значение ToPinContainerType(bIsArray, bIsSet, bIsMap)
248 Объявляет — bool bIsReferenceBool = bIsReference;
249 Объявляет — bool bIsWeakPointerBool = bIsWeakPointer;
251 Операция — Ar << bIsReferenceBool
252 Операция — Ar << bIsWeakPointerBool
254 Если (Ar.UEVer() >= VER_UE4_MEMBERREFERENCE_IN_PINTYPE)
256   Операция — Ar << PinSubCategoryMemberReference
258 Иначе
258   Если (Ar.IsLoading() && Ar.IsPersistent())
260     Если ((PinCategory == TEXT("delegate")) || (PinCategory == TEXT("mcdelegate")))
262       Если (const UFunction* Signature = Cast<const UFunction>(PinSubCategoryObject.Get()))
264         Записывает в PinSubCategoryMemberReference.MemberName значение Signature->GetFName()
265         Записывает в PinSubCategoryMemberReference.MemberParent значение Signature->GetOwnerClass()
266         Записывает в PinSubCategoryObject значение NULL
271 Объявляет — bool bIsConstBool = bIsConst;
273 Если (Ar.UEVer() >= VER_UE4_SERIALIZE_PINTYPE_CONST)
275   Операция — Ar << bIsConstBool
278 Объявляет — bool bIsUObjectWrapperBool = bIsUObjectWrapper;
280 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::PinTypeIncludesUObjectWrapperFlag)
282   Операция — Ar << bIsUObjectWrapperBool
285 Объявляет — FName OldPinCategory = PinCategory;
287 Если (Ar.IsLoading())
289   Записывает в bIsReference значение bIsReferenceBool
290   Записывает в bIsWeakPointer значение bIsWeakPointerBool
291   Записывает в bIsConst значение bIsConstBool
293   Ветка препроцессора — #if WITH_EDITOR
296     Если (bIsUObjectWrapperBool)
298       Объявляет — static const TArray<FName> WrappedCategories = { TEXT("class"), TEXT("object"), TEXT("interface"), TEXT("softclass"), TEXT("softobject") };
307       Если (!WrappedCategories.Contains(PinCategory))
309         Записывает в bIsUObjectWrapperBool значение false
313     Объявляет — bool bFixupPinCategories = (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::BlueprintPinsUseRealNumbers) && ((PinCategory == TEXT("double")) || (PinCategory == TEXT("float")));
317     Если (bFixupPinCategories)
319       Записывает в PinCategory значение TEXT("real")
320       Записывает в PinSubCategory значение TEXT("double")
324   Записывает в bIsUObjectWrapper значение bIsUObjectWrapperBool
327 Ветка препроцессора — #if WITH_EDITOR
328   Объявляет — bool bSerializeAsSinglePrecisionFloatBool = bSerializeAsSinglePrecisionFloat;
330   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::SerializeFloatPinDefaultValuesAsSinglePrecision)
332     Операция — Ar << bSerializeAsSinglePrecisionFloatBool
334   Иначе
336     Если (OldPinCategory == TEXT("float"))
338       Записывает в bSerializeAsSinglePrecisionFloatBool значение true
342   Записывает в bSerializeAsSinglePrecisionFloat значение bSerializeAsSinglePrecisionFloatBool
345 Возвращает true
```

<a id="sym-1326088"></a>

## FEdGraphPinType::DeclareCustomVersions

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 349 · function

```
void FEdGraphPinType::DeclareCustomVersions(FArchive & Ar)
```

AST · строки 349–353

```
351 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
352 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
```

<a id="sym-1326089"></a>

## FEdGraphPinType::GetPinTypeForTerminalType

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 356 · function

```
FEdGraphPinType FEdGraphPinType::GetPinTypeForTerminalType(const FEdGraphTerminalType & TerminalType)
```

AST · строки 356–364

```
358 Объявляет — FEdGraphPinType TerminalTypeAsPin;
359 Записывает в TerminalTypeAsPin.PinCategory значение TerminalType.TerminalCategory
360 Записывает в TerminalTypeAsPin.PinSubCategory значение TerminalType.TerminalSubCategory
361 Записывает в TerminalTypeAsPin.PinSubCategoryObject значение TerminalType.TerminalSubCategoryObject
363 Возвращает TerminalTypeAsPin
```

<a id="sym-1326090"></a>

## FEdGraphPinType::GetTerminalTypeForContainer

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 366 · function

```
FEdGraphPinType FEdGraphPinType::GetTerminalTypeForContainer(const FEdGraphPinType & ContainerType)
```

AST · строки 366–373

```
368 Вызывает ensure(ContainerType.IsContainer())
370 Объявляет — FEdGraphPinType TerminalType = ContainerType;
371 Записывает в TerminalType.ContainerType значение EPinContainerType::None
372 Возвращает TerminalType
```

<a id="sym-1326091"></a>

## FEdGraphPinReference::SetPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 377 · function

```
void FEdGraphPinReference::SetPin(const UEdGraphPin * NewPin)
```

AST · строки 377–390

```
379 Если (NewPin)
381   Записывает в OwningNode значение NewPin->GetOwningNodeUnchecked()
382   Вызывает ensure(OwningNode.Get() || NewPin->IsPendingKill())
383   Записывает в PinId значение NewPin->PinId
385 Иначе
387   Записывает в OwningNode значение nullptr
388   Вызывает PinId.Invalidate()
```

<a id="sym-1326092"></a>

## FEdGraphPinReference::Get

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 392 · function

```
UEdGraphPin * FEdGraphPinReference::Get() const
```

AST · строки 392–406

```
394 Объявляет — UEdGraphNode* ResolvedOwningNode = OwningNode.Get();
395 Если (ResolvedOwningNode && PinId.IsValid())
397   Объявляет — const FGuid& TargetId = PinId;
398   Объявляет — UEdGraphPin** ExistingPin = ResolvedOwningNode->Pins.FindByPredicate([TargetId](const UEdGraphPin* TargetPin) { return TargetPin && TargetPin->PinId == TargetId; });
399   Если (ExistingPin)
401     Возвращает *ExistingPin
405 Возвращает nullptr
```

<a id="sym-1326093"></a>

## FEdGraphPinReference::Get::__anonc97592e40102

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 398 · function

```
FEdGraphPinReference::Get::__anonc97592e40102(const UEdGraphPin* TargetPin)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [TargetId]
398 Возвращает TargetPin && TargetPin->PinId == TargetId
```

<a id="sym-1326094"></a>

## FUnresolvedPinData::FUnresolvedPinData

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 434 · function

```
FUnresolvedPinData::FUnresolvedPinData()
```

AST · строки 434–434

```
434 Инициализирует — : ReferencingPin(nullptr), ArrayIdx(INDEX_NONE), ResolveType(EPinResolveType::OwningNode)
434 Пустое тело функции.
```

<a id="sym-1326095"></a>

## FUnresolvedPinData::FUnresolvedPinData

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 435 · function

```
FUnresolvedPinData::FUnresolvedPinData(UEdGraphPin * InReferencingPin,EPinResolveType InResolveType,int32 InArrayIdx,bool bInResolveSymmetrically=false)
```

AST · строки 435–437

```
436 Инициализирует — : ReferencingPin(InReferencingPin), ArrayIdx(InArrayIdx), ResolveType(InResolveType), bResolveSymmetrically(bInResolveSymmetrically)
437 Пустое тело функции.
```

<a id="sym-1326096"></a>

## FPinResolveId::FPinResolveId

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 445 · function

```
FPinResolveId::FPinResolveId()
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-1326097"></a>

## FPinResolveId::FPinResolveId

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 447 · function

```
FPinResolveId::FPinResolveId(const FGuid & InPinGuid,const TWeakObjectPtr<UEdGraphNode> & InOwningNode)
```

AST · строки 447–449

```
448 Инициализирует — : PinGuid(InPinGuid), OwningNode(InOwningNode)
449 Пустое тело функции.
```

<a id="sym-1326098"></a>

## FPinResolveId::operator ==

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 451 · function

```
bool FPinResolveId::operator ==(const FPinResolveId & Other) const
```

AST · строки 451–454

```
453 Возвращает PinGuid == Other.PinGuid && OwningNode == Other.OwningNode
```

<a id="sym-1326099"></a>

## GetTypeHash

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 456 · function

```
uint32 GetTypeHash(const FPinResolveId & Id)
```

AST · строки 456–459

```
458 Возвращает HashCombine(GetTypeHash(Id.PinGuid), GetTypeHash(Id.OwningNode))
```

<a id="sym-1326100"></a>

## PinHelpers::ImportText_PinReference

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 501 · prototype

```
EPinResolveResult PinHelpers::ImportText_PinReference(const TCHAR * & Buffer,UEdGraphPin * & PinRef,int32 ArrayIdx,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326160)

<a id="sym-1326101"></a>

## PinHelpers::ResolveReferencesToPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 502 · prototype

```
void PinHelpers::ResolveReferencesToPin(UEdGraphPin * Pin,TArray<FUnresolvedPinData> & UnresolvedPinData,bool bStrictValidation=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326152)

<a id="sym-1326102"></a>

## UEdGraphPin::CreatePin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 507 · function

```
UEdGraphPin * UEdGraphPin::CreatePin(UEdGraphNode * InOwningNode)
```

AST · строки 507–512

```
509 Вызывает check(InOwningNode)
510 Объявляет — UEdGraphPin* NewPin = new UEdGraphPin(InOwningNode, FGuid::NewGuid());
511 Возвращает NewPin
```

<a id="sym-1326103"></a>

## UEdGraphPin::MakeLinkTo

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 514 · function

```
void UEdGraphPin::MakeLinkTo(UEdGraphPin * ToPin,bool bAlwaysMarkDirty)
```

AST · строки 514–542

```
516 Если (ToPin)
518   Вызывает check(!bWasTrashed)
521   Если (!LinkedTo.Contains(ToPin))
523     Объявляет — UEdGraphNode* MyNode = GetOwningNode();
526     Вызывает ensureMsgf(!ToPin->LinkedTo.Contains(this), TEXT("%s"), *GetLinkInfoString( LOCTEXT("MakeLinkTo", "MakeLinkTo").ToString(), LOCTEXT("IsLinked", "is linked with pin").ToString(), ToPin))
527     Вызывает ensureMsgf(MyNode->GetOuter() == ToPin->GetOwningNode()->GetOuter(), TEXT("%s"), *GetLinkInfoString( LOCTEXT("MakeLinkTo", "MakeLinkTo").ToString(), LOCTEXT("OuterMismatch", "has a different outer than pin").ToString(), ToPin))
530     Вызывает Modify(bAlwaysMarkDirty)
531     Вызывает ToPin->Modify(bAlwaysMarkDirty)
534     Вызывает LinkedTo.Add(ToPin)
535     Вызывает ToPin->LinkedTo.Add(this)
538     Вызывает UEdGraphPin::ConvertConnectedGhostNodesToRealNodes(MyNode, bAlwaysMarkDirty)
539     Вызывает UEdGraphPin::ConvertConnectedGhostNodesToRealNodes(ToPin->GetOwningNode(), bAlwaysMarkDirty)
```

<a id="sym-1326104"></a>

## UEdGraphPin::SetSnappedChild

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 545 · function

```
void UEdGraphPin::SetSnappedChild(UEdGraphPin * SnappedChild)
```

AST · строки 545–556

```
547 Вызывает check(SnappedChild)
548 Если ( !ensure(SnappedChild->bHasSnappedParent == false && bHasSnappedChild == false) || !ensure(LinkedTo.Contains(SnappedChild)))
551   Завершает вызов без значения
554 Записывает в SnappedChild->bHasSnappedParent значение true
555 Записывает в bHasSnappedChild значение true
```

<a id="sym-1326105"></a>

## UEdGraphPin::ClearSnappedChild

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 558 · function

```
void UEdGraphPin::ClearSnappedChild()
```

AST · строки 558–565

```
560 Если (UEdGraphPin* OldSnappedChild = GetSnappedChildPin())
562   Записывает в OldSnappedChild->bHasSnappedParent значение false
564 Записывает в bHasSnappedChild значение false
```

<a id="sym-1326106"></a>

## UEdGraphPin::IsSnapped

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 567 · function

```
bool UEdGraphPin::IsSnapped() const
```

AST · строки 567–570

```
569 Возвращает bHasSnappedChild || bHasSnappedParent
```

<a id="sym-1326107"></a>

## UEdGraphPin::IsSnappedParentOf

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 572 · function

```
bool UEdGraphPin::IsSnappedParentOf(const UEdGraphNode * Node) const
```

AST · строки 572–585

```
574 Если (!bHasSnappedChild)
576   Возвращает false
579 Если (UEdGraphPin* SnappedChild = GetSnappedChildPin())
581   Возвращает SnappedChild->GetOwningNode() == Node
584 Возвращает false
```

<a id="sym-1326108"></a>

## UEdGraphPin::GetSnapDescription

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 587 · function

```
FSnappedEdGraphPin UEdGraphPin::GetSnapDescription() const
```

AST · строки 587–614

```
589 Если (!IsSnapped())
591   Возвращает {}
595 Объявляет — FSnappedEdGraphPin Result;
596 Если (bHasSnappedChild)
598   Если (UEdGraphPin* ChildPin = GetSnappedChildPin())
600     Записывает в Result.ParentPin значение const_cast<UEdGraphPin*>(this)
601     Записывает в Result.ChildPin значение ChildPin
604 Иначе
607   Если (UEdGraphPin* SnappedParentPin = GetSnappedParentPin())
609     Записывает в Result.ParentPin значение SnappedParentPin
610     Записывает в Result.ChildPin значение const_cast<UEdGraphPin*>(this)
613 Возвращает Result
```

<a id="sym-1326109"></a>

## UEdGraphPin::GetSnappedChildNode

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 616 · function

```
UEdGraphNode * UEdGraphPin::GetSnappedChildNode() const
```

AST · строки 616–623

```
618 Если (UEdGraphPin* SnappedChild = GetSnappedChildPin())
620   Возвращает SnappedChild->GetOwningNode()
622 Возвращает nullptr
```

<a id="sym-1326110"></a>

## UEdGraphPin::GetSnappedChildPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 625 · function

```
UEdGraphPin * UEdGraphPin::GetSnappedChildPin() const
```

AST · строки 625–640

```
627 Если (!bHasSnappedChild)
629   Возвращает nullptr
632 Перебор — for(UEdGraphPin* LinkedPin : LinkedTo)
634   Если (LinkedPin->bHasSnappedParent)
636     Возвращает LinkedPin
639 Возвращает nullptr
```

<a id="sym-1326111"></a>

## UEdGraphPin::GetSnappedParentPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 642 · function

```
UEdGraphPin * UEdGraphPin::GetSnappedParentPin() const
```

AST · строки 642–657

```
644 Если (!bHasSnappedParent)
646   Возвращает nullptr
649 Перебор — for(UEdGraphPin* LinkedPin : LinkedTo)
651   Если (LinkedPin->bHasSnappedChild)
653     Возвращает LinkedPin
656 Возвращает nullptr
```

<a id="sym-1326112"></a>

## UEdGraphPin::BreakLinkTo

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 661 · function

```
void UEdGraphPin::BreakLinkTo(UEdGraphPin * ToPin,bool bAlwaysMarkDirty)
```

AST · строки 661–703

```
663 Если (ToPin)
666   Если (LinkedTo.Contains(ToPin))
668     Вызывает Modify(bAlwaysMarkDirty)
670     Если (ToPin->LinkedTo.Contains(this))
672       Вызывает ToPin->Modify(bAlwaysMarkDirty)
673       Вызывает ToPin->LinkedTo.Remove(this)
675     Иначе
675       Если (OwningNode && !OwningNode->HasAnyFlags(RF_BeginDestroyed))
678         Вызывает ensureAlwaysMsgf(ToPin->LinkedTo.Contains(this), TEXT("%s"), *GetLinkInfoString(LOCTEXT("BreakLinkTo", "BreakLinkTo").ToString(), LOCTEXT("NotLinked", "not reciprocally linked with pin").ToString(), ToPin))
681     Ветка препроцессора — #if WITH_EDITORONLY_DATA
683       Если (bHasSnappedParent && ToPin->bHasSnappedChild)
685         Записывает в ToPin->bHasSnappedChild значение false
686         Записывает в bHasSnappedParent значение false
688       Иначе
688         Если (bHasSnappedChild && ToPin->bHasSnappedParent)
690           Записывает в bHasSnappedChild значение false
691           Записывает в ToPin->bHasSnappedParent значение false
695     Вызывает LinkedTo.Remove(ToPin)
697   Иначе
700     Вызывает ensureAlwaysMsgf(!ToPin->LinkedTo.Contains(this), TEXT("%s"), *GetLinkInfoString(LOCTEXT("MakeLinkTo", "MakeLinkTo").ToString(), LOCTEXT("IsLinked", "is linked with pin").ToString(), ToPin))
```

<a id="sym-1326113"></a>

## UEdGraphPin::BreakAllPinLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 705 · function

```
void UEdGraphPin::BreakAllPinLinks(bool bNotifyNodes,bool bAlwaysMarkDirty)
```

AST · строки 705–722

```
707 Объявляет — TArray<UEdGraphPin*> LinkedToCopy = LinkedTo;
709 Перебор — for (UEdGraphPin* LinkedToPin : LinkedToCopy)
711   Вызывает BreakLinkTo(LinkedToPin, bAlwaysMarkDirty)
712   Ветка препроцессора — #if WITH_EDITOR
713     Если (bNotifyNodes)
715       Если (UEdGraphNode* LinkedToNode = LinkedToPin->GetOwningNodeUnchecked())
717         Вызывает LinkedToNode->PinConnectionListChanged(LinkedToPin)
```

<a id="sym-1326114"></a>

## UEdGraphPin::TransferPersistentDataFromOldPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 725 · function

```
void UEdGraphPin::TransferPersistentDataFromOldPin(UEdGraphPin & DestPin,T & SourcePin,const UEdGraphPin::ETransferPersistentDataMode TransferMode)
```

AST · строки 725–808

```
727 Вызывает DestPin.Modify(/*bAlwaysMarkDirty =*/ false)
731 Записывает в DestPin.PinId значение SourcePin.PinId
732 Ветка препроцессора — #if WITH_EDITORONLY_DATA
733   Записывает в DestPin.bHasSnappedChild значение SourcePin.bHasSnappedChild
734   Записывает в DestPin.bHasSnappedParent значение SourcePin.bHasSnappedParent
738 Если (DestPin.Direction == EGPD_Input)
740   Если (!SourcePin.DoesDefaultValueMatchAutogenerated())
742     Записывает в DestPin.DefaultObject значение SourcePin.DefaultObject
743     Записывает в DestPin.DefaultValue значение MoveTempIfPossible(SourcePin.DefaultValue)
744     Записывает в DestPin.DefaultTextValue значение MoveTempIfPossible(SourcePin.DefaultTextValue)
745     Записывает в DestPin.PinType.bSerializeAsSinglePrecisionFloat значение SourcePin.PinType.bSerializeAsSinglePrecisionFloat
747   Иначе
749     Вызывает DestPin.GetSchema()->ResetPinToAutogeneratedDefaultValue(&DestPin, false)
754 Перебор — for (UEdGraphPin* OtherPin : SourcePin.LinkedTo)
756   Вызывает check(OtherPin)
758   Вызывает OtherPin->Modify(/*bAlwaysMarkDirty =*/ false)
760   Вызывает DestPin.LinkedTo.Add(OtherPin)
765   Объявляет — const int32 Index = OtherPin->LinkedTo.IndexOfByKey(&SourcePin);
766   Если (Index != INDEX_NONE)
768     Выбор ветви — switch (TransferMode)
770       Ветка ETransferPersistentDataMode::Move
772         Записывает в OtherPin->LinkedTo[Index] значение &DestPin
773         Выходит из ближайшего цикла или switch — break;
775       Ветка ETransferPersistentDataMode::Copy
777         Вызывает OtherPin->LinkedTo.Insert(&DestPin, Index)
778         Выходит из ближайшего цикла или switch — break;
780       Ветка default
781         Вызывает check(false)
784   Иначе
787     Вызывает OtherPin->LinkedTo.Add(&DestPin)
794 Если (SourcePin.SubPins.Num() > 0 && DestPin.SubPins.Num() == 0)
796   Вызывает DestPin.GetSchema()->SplitPin(&DestPin)
799 Ветка препроцессора — #if WITH_EDITORONLY_DATA
802   Объявляет — UEdGraphNode* LocalOwningNode = DestPin.GetOwningNodeUnchecked();
803   Если (LocalOwningNode != nullptr && LocalOwningNode->CanUserEditPinAdvancedViewFlag())
805     Записывает в DestPin.bAdvancedView значение SourcePin.bAdvancedView
```

<a id="sym-1326115"></a>

## UEdGraphPin::MovePersistentDataFromOldPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 810 · function

```
void UEdGraphPin::MovePersistentDataFromOldPin(UEdGraphPin & SourcePin)
```

AST · строки 810–817

```
812 Вызывает SourcePin.Modify(/*bAlwaysMarkDirty =*/ false)
814 Вызывает TransferPersistentDataFromOldPin(*this, SourcePin, UEdGraphPin::ETransferPersistentDataMode::Move)
816 Вызывает SourcePin.LinkedTo.Reset()
```

<a id="sym-1326116"></a>

## UEdGraphPin::CopyPersistentDataFromOldPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 819 · function

```
void UEdGraphPin::CopyPersistentDataFromOldPin(const UEdGraphPin & SourcePin)
```

Передаёт управление TransferPersistentDataFromOldPin с аргументами *this, SourcePin, UEdGraphPin::ETransferPersistentDataMode::Copy. Сам вызов записан как отдельная инструкция.

AST · строки 819–822

```
821 Вызывает TransferPersistentDataFromOldPin(*this, SourcePin, UEdGraphPin::ETransferPersistentDataMode::Copy)
```

<a id="sym-1326117"></a>

## UEdGraphPin::AssignByRefPassThroughConnection

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 824 · function

```
void UEdGraphPin::AssignByRefPassThroughConnection(UEdGraphPin * InTargetPin)
```

AST · строки 824–856

```
826 Если (InTargetPin)
828   Если (GetOwningNode() != InTargetPin->GetOwningNode())
830     Вызывает UE_LOGF(LogBlueprint, Warning, "Pin '%ls' is owned by node '%ls' and pin '%ls' is owned by '%ls', they must be owned by the same node!", *GetName(), *GetOwningNode()->GetName(), *InTargetPin->GetName(), *InTargetPin->GetOwningNode()->GetName())
832   Иначе
832     Если (Direction == InTargetPin->Direction)
834       Вызывает UE_LOGF(LogBlueprint, Warning, "Both pin '%ls' and pin '%ls' on node '%ls' go in the same direction, one must be an input and the other an output!", *GetName(), *InTargetPin->GetName(), *GetOwningNode()->GetName())
836     Иначе
836       Если (!PinType.bIsReference && !InTargetPin->PinType.bIsReference)
838         Объявляет — UEdGraphPin* InputPin = (Direction == EGPD_Input) ? this : InTargetPin;
839         Объявляет — UEdGraphPin* OutputPin = (Direction == EGPD_Input) ? InTargetPin : this;
840         Вызывает UE_LOGF(LogBlueprint, Warning, "Input pin '%ls' is attempting to by-ref pass-through to output pin '%ls' on node '%ls', however neither pin is by-ref!", *InputPin->GetName(), *OutputPin->GetName(), *InputPin->GetOwningNode()->GetName())
842       Иначе
842         Если (!PinType.bIsReference)
844           Вызывает UE_LOGF(LogBlueprint, Warning, "Pin '%ls' on node '%ls' is not by-ref but it is attempting to pass-through to '%ls'", *GetName(), *GetOwningNode()->GetName(), *InTargetPin->GetName())
846         Иначе
846           Если (!InTargetPin->PinType.bIsReference)
848             Вызывает UE_LOGF(LogBlueprint, Warning, "Pin '%ls' on node '%ls' is not by-ref but it is attempting to pass-through to '%ls'", *InTargetPin->GetName(), *InTargetPin->GetOwningNode()->GetName(), *GetName())
850           Иначе
852             Записывает в ReferencePassThroughConnection значение InTargetPin
853             Записывает в InTargetPin->ReferencePassThroughConnection значение this
```

<a id="sym-1326118"></a>

## UEdGraphPin::GetSchema

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 858 · function

```
const class UEdGraphSchema * UEdGraphPin::GetSchema() const
```

AST · строки 858–866

```
860 Ветка препроцессора — #if WITH_EDITOR
861   Объявляет — UEdGraphNode* OwnerNode = GetOwningNodeUnchecked();
862   Возвращает OwnerNode ? OwnerNode->GetSchema() : nullptr
863   Ветка препроцессора — #else
864     Возвращает nullptr
```

<a id="sym-1326119"></a>

## UEdGraphPin::HasAnyConnections

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 868 · function

```
bool UEdGraphPin::HasAnyConnections() const
```

AST · строки 868–888

```
870 Объявляет — bool bHasAnyConnections = false;
871 Если (SubPins.Num() > 0)
874   Перебор — for(UEdGraphPin* Pin : SubPins)
876     Записывает в bHasAnyConnections значение Pin->HasAnyConnections()
877     Если (bHasAnyConnections)
879       Выходит из ближайшего цикла или switch — break;
883 Иначе
885   Записывает в bHasAnyConnections значение LinkedTo.Num() > 0
887 Возвращает bHasAnyConnections
```

<a id="sym-1326120"></a>

## UEdGraphPin::GetDefaultAsString

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 890 · function

```
FString UEdGraphPin::GetDefaultAsString() const
```

AST · строки 890–906

```
892 Если (DefaultObject)
894   Возвращает DefaultObject.GetPathName()
896 Иначе
896   Если (!DefaultTextValue.IsEmpty())
898     Объявляет — FString TextAsString;
899     Вызывает FTextStringHelper::WriteToBuffer(TextAsString, DefaultTextValue)
900     Возвращает TextAsString
902   Иначе
904     Возвращает DefaultValue
```

<a id="sym-1326121"></a>

## UEdGraphPin::IsDefaultAsStringEmpty

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 908 · function

```
bool UEdGraphPin::IsDefaultAsStringEmpty() const
```

AST · строки 908–911

```
910 Возвращает !DefaultObject && DefaultTextValue.IsEmpty() && DefaultValue.IsEmpty()
```

<a id="sym-1326122"></a>

## UEdGraphPin::GetDefaultAsText

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 913 · function

```
FText UEdGraphPin::GetDefaultAsText() const
```

AST · строки 913–928

```
915 Если (DefaultObject)
917   Возвращает FText::AsCultureInvariant(DefaultObject->GetPathName())
919 Иначе
919   Если (!DefaultTextValue.IsEmpty())
921     Возвращает DefaultTextValue
923   Иначе
923     Если (!DefaultValue.IsEmpty())
925       Возвращает FText::AsCultureInvariant(DefaultValue)
927 Возвращает FText::GetEmpty()
```

<a id="sym-1326123"></a>

## UEdGraphPin::DoesDefaultValueMatchAutogenerated

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 930 · function

```
bool UEdGraphPin::DoesDefaultValueMatchAutogenerated() const
```

AST · строки 930–938

```
932 Объявляет — const UEdGraphSchema* Schema = GetSchema();
933 Если (Schema)
935   Возвращает Schema->DoesDefaultValueMatchAutogenerated(*this)
937 Возвращает false
```

<a id="sym-1326124"></a>

## UEdGraphPin::GetDisplayName

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 941 · function

```
FText UEdGraphPin::GetDisplayName() const
```

AST · строки 941–961

```
943 Объявляет — FText DisplayName = FText::GetEmpty();
944 Объявляет — const UEdGraphSchema* Schema = GetSchema();
945 Если (Schema)
947   Записывает в DisplayName значение Schema->GetPinDisplayName(this)
949 Иначе
951   Записывает в DisplayName значение (!PinFriendlyName.IsEmpty()) ? PinFriendlyName : FText::AsCultureInvariant(PinName.ToString())
953   Объявляет — bool bShouldUseLocalizedNodeAndPinNames = false;
954   Вызывает GConfig->GetBool( TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), bShouldUseLocalizedNodeAndPinNames, GEditorSettingsIni )
955   Если (!bShouldUseLocalizedNodeAndPinNames)
957     Возвращает FText::AsCultureInvariant(DisplayName.BuildSourceString())
960 Возвращает DisplayName
```

<a id="sym-1326125"></a>

## UEdGraphPin::GetLinkInfoString

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 964 · function

```
const FString UEdGraphPin::GetLinkInfoString(const FString & InFunctionName,const FString & InInfoData,const UEdGraphPin * InToPin) const
```

AST · строки 964–979

```
966 Ветка препроцессора — #if WITH_EDITOR
967   Объявляет — const FString FromPinName = GetName();
968   Объявляет — const UEdGraphNode* FromPinNode = GetOwningNodeUnchecked();
969   Объявляет — const FString FromPinNodeName = (FromPinNode != nullptr) ? FromPinNode->GetNodeTitle(ENodeTitleType::ListView).ToString() : TEXT("Unknown");
971   Объявляет — const FString ToPinName = InToPin->GetName();
972   Объявляет — const UEdGraphNode* ToPinNode = InToPin->GetOwningNodeUnchecked();
973   Объявляет — const FString ToPinNodeName = (ToPinNode != nullptr) ? ToPinNode->GetNodeTitle(ENodeTitleType::ListView).ToString() : TEXT("Unknown");
974   Объявляет — const FString LinkInfo = FString::Printf( TEXT("UEdGraphPin::%s Pin '%s' on node '%s' %s '%s' on node '%s'"), *InFunctionName, *ToPinName, *ToPinNodeName, *InInfoData, *FromPinName, *FromPinNodeName);
975   Возвращает LinkInfo
976   Ветка препроцессора — #else
977     Возвращает FString()
```

<a id="sym-1326126"></a>

## UEdGraphPin::AddStructReferencedObjects

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 981 · function

```
void UEdGraphPin::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 981–991

```
983 Вызывает Collector.AddReferencedObject(PinType.PinSubCategoryMemberReference.MemberParent)
984 Вызывает Collector.AddReferencedObject(DefaultObject)
985 Ветка препроцессора — #if WITH_EDITOR
989   Вызывает Collector.AddReferencedObject(PinType.PinSubCategoryObject)
```

<a id="sym-1326127"></a>

## UEdGraphPin::SerializeAsOwningNode

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 993 · function

```
void UEdGraphPin::SerializeAsOwningNode(FArchive & Ar,TArray<UEdGraphPin * > & ArrayRef)
```

Передаёт управление UEdGraphPin::SerializePinArray с аргументами Ar, ArrayRef, nullptr, EPinResolveType::OwningNode. Сам вызов записан как отдельная инструкция.

AST · строки 993–996

```
995 Вызывает UEdGraphPin::SerializePinArray(Ar, ArrayRef, nullptr, EPinResolveType::OwningNode)
```

<a id="sym-1326128"></a>

## UEdGraphPin::Modify

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 998 · function

```
bool UEdGraphPin::Modify(bool bAlwaysMarkDirty)
```

AST · строки 998–1007

```
1000 Объявляет — UEdGraphNode* LocalOwningNode = GetOwningNodeUnchecked();
1001 Если (LocalOwningNode)
1003   Возвращает LocalOwningNode->Modify(bAlwaysMarkDirty)
1006 Возвращает false
```

<a id="sym-1326129"></a>

## UEdGraphPin::SetOwningNode

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1009 · function

```
void UEdGraphPin::SetOwningNode(UEdGraphNode * NewOwningNode)
```

AST · строки 1009–1036

```
1011 Объявляет — UEdGraphNode* OldOwningNode = GetOwningNodeUnchecked();
1012 Если (OldOwningNode)
1014   Объявляет — int32 ExistingPinIdx = OldOwningNode->Pins.IndexOfByKey(this);
1015   Если (ExistingPinIdx != INDEX_NONE)
1017     Вызывает OldOwningNode->Pins.RemoveAt(ExistingPinIdx)
1021 Записывает в OwningNode значение NewOwningNode
1023 Если (NewOwningNode)
1025   Объявляет — int32 ExistingPinIdx = NewOwningNode->Pins.IndexOfByPredicate([this](UEdGraphPin* Pin) { return Pin && Pin->PinId == this->PinId; });
1026   Если (ExistingPinIdx == INDEX_NONE)
1028     Вызывает NewOwningNode->Pins.Add(this)
1030   Иначе
1033     Вызывает check(NewOwningNode->Pins[ExistingPinIdx] == this)
```

<a id="sym-1326130"></a>

## UEdGraphPin::SetOwningNode::__anonc97592e40202

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1025 · function

```
UEdGraphPin::SetOwningNode::__anonc97592e40202(UEdGraphPin* Pin)
```

Лямбда AST · строки 1025–1025

```
1025 Захват лямбды — [this]
1025 Возвращает Pin && Pin->PinId == this->PinId
```

<a id="sym-1326131"></a>

## UEdGraphPin::CreatePinFromDeprecatedPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1038 · function

```
UEdGraphPin * UEdGraphPin::CreatePinFromDeprecatedPin(UEdGraphPin_Deprecated * DeprecatedPin)
```

AST · строки 1038–1052

```
1040 Если (!DeprecatedPin)
1042   Возвращает nullptr
1045 Объявляет — UEdGraphNode* DeprecatedPinOwningNode = CastChecked<UEdGraphNode>(DeprecatedPin->GetOuter());
1047 Объявляет — UEdGraphPin* NewPin = CreatePin(DeprecatedPinOwningNode);
1048 Вызывает DeprecatedPinOwningNode->Pins.Add(NewPin)
1049 Вызывает NewPin->InitFromDeprecatedPin(DeprecatedPin)
1051 Возвращает NewPin
```

<a id="sym-1326132"></a>

## UEdGraphPin::FindPinCreatedFromDeprecatedPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1054 · function

```
UEdGraphPin * UEdGraphPin::FindPinCreatedFromDeprecatedPin(UEdGraphPin_Deprecated * DeprecatedPin)
```

AST · строки 1054–1075

```
1056 Если (!DeprecatedPin)
1058   Возвращает nullptr
1061 Объявляет — UEdGraphNode* DeprecatedPinOwningNode = CastChecked<UEdGraphNode>(DeprecatedPin->GetOuter());
1063 Объявляет — UEdGraphPin* ReturnPin = nullptr;
1064 Объявляет — FGuid PinGuidThatWasCreatedFromDeprecatedPin = PinHelpers::DeprecatedPinToNewPinGUIDMap.FindRef(DeprecatedPin);
1065 Если (PinGuidThatWasCreatedFromDeprecatedPin.IsValid())
1067   Объявляет — UEdGraphPin** ExistingPin = DeprecatedPinOwningNode->Pins.FindByPredicate([&PinGuidThatWasCreatedFromDeprecatedPin](const UEdGraphPin* Pin) { return Pin && Pin->PinId == PinGuidThatWasCreatedFromDeprecatedPin; });
1068   Если (ExistingPin)
1070     Записывает в ReturnPin значение *ExistingPin
1074 Возвращает ReturnPin
```

<a id="sym-1326133"></a>

## UEdGraphPin::FindPinCreatedFromDeprecatedPin::__anonc97592e40302

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1067 · function

```
UEdGraphPin::FindPinCreatedFromDeprecatedPin::__anonc97592e40302(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1067–1067

```
1067 Захват лямбды — [&PinGuidThatWasCreatedFromDeprecatedPin]
1067 Возвращает Pin && Pin->PinId == PinGuidThatWasCreatedFromDeprecatedPin
```

<a id="sym-1326134"></a>

## UEdGraphPin::ExportTextItem

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1077 · function

```
bool UEdGraphPin::ExportTextItem(FString & ValueStr,int32 PortFlags) const
```

AST · строки 1077–1255

```
1079 Объявляет — const FNameProperty* NamePropCDO = GetDefault<FNameProperty>();
1080 Объявляет — const FStrProperty* StrPropCDO = GetDefault<FStrProperty>();
1081 Объявляет — const FTextProperty* TextPropCDO = GetDefault<FTextProperty>();
1082 Объявляет — const FBoolProperty* BoolPropCDO = GetDefault<FBoolProperty>();
1083 Объявляет — static UEdGraphPin DefaultPin(nullptr, FGuid());
1085 Обновляет ValueStr операцией += с "("
1087 Обновляет ValueStr операцией += с PinHelpers::PinIdName + TEXT("=")
1088 Вызывает PinId.ExportTextItem(ValueStr, FGuid(), nullptr, PortFlags, nullptr)
1089 Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1091 Если (PinName != DefaultPin.PinName)
1093   Обновляет ValueStr операцией += с PinHelpers::PinNameName + TEXT("=")
1094   Вызывает NamePropCDO->ExportTextItem_Direct(ValueStr, &PinName, nullptr, nullptr, PortFlags, nullptr)
1095   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1098 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1099   Если (!PinFriendlyName.EqualTo(DefaultPin.PinFriendlyName))
1101     Обновляет ValueStr операцией += с PinHelpers::PinFriendlyNameName + TEXT("=")
1102     Вызывает TextPropCDO->ExportTextItem_Direct(ValueStr, &PinFriendlyName, nullptr, nullptr, PortFlags, nullptr)
1103     Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1107 Если (PinToolTip != DefaultPin.PinToolTip)
1109   Обновляет ValueStr операцией += с PinHelpers::PinToolTipName + TEXT("=")
1110   Вызывает StrPropCDO->ExportTextItem_Direct(ValueStr, &PinToolTip, nullptr, nullptr, PortFlags, nullptr)
1111   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1114 Если (Direction != DefaultPin.Direction)
1116   Объявляет — const FString DirectionString = UEnum::GetValueAsString(TEXT("/Script/Engine.EEdGraphPinDirection"), Direction);
1117   Обновляет ValueStr операцией += с PinHelpers::DirectionName + TEXT("=")
1118   Вызывает StrPropCDO->ExportTextItem_Direct(ValueStr, &DirectionString, nullptr, nullptr, PortFlags, nullptr)
1119   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1122 Цикл — for (TFieldIterator<FProperty> FieldIt(FEdGraphPinType::StaticStruct()); FieldIt; ++FieldIt)
1124   Объявляет — FProperty* Prop = *FieldIt;
1125   Если (Prop->ShouldPort())
1127     Объявляет — FString PropertyStr;
1128     Объявляет — const uint8* PropertyAddr = Prop->ContainerPtrToValuePtr<uint8>(&PinType);
1129     Объявляет — const uint8* DefaultAddr = Prop->ContainerPtrToValuePtr<uint8>(&DefaultPin.PinType);
1130     Вызывает Prop->ExportTextItem_Direct(PropertyStr, PropertyAddr, DefaultAddr, NULL, PortFlags, nullptr)
1132     Если (!PropertyStr.IsEmpty())
1134       Обновляет ValueStr операцией += с PinHelpers::PinTypeName + TEXT(".") + FieldIt->GetName() + "=" + PropertyStr
1135       Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1140 Если (DefaultValue != DefaultPin.DefaultValue)
1142   Обновляет ValueStr операцией += с PinHelpers::DefaultValueName + TEXT("=")
1143   Вызывает StrPropCDO->ExportTextItem_Direct(ValueStr, &DefaultValue, nullptr, nullptr, PortFlags, nullptr)
1144   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1147 Если (AutogeneratedDefaultValue != DefaultPin.AutogeneratedDefaultValue)
1149   Обновляет ValueStr операцией += с PinHelpers::AutogeneratedDefaultValueName + TEXT("=")
1150   Вызывает StrPropCDO->ExportTextItem_Direct(ValueStr, &AutogeneratedDefaultValue, nullptr, nullptr, PortFlags, nullptr)
1151   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1154 Если (DefaultObject != DefaultPin.DefaultObject)
1156   Объявляет — const FString DefaultObjectPath = GetPathNameSafe(DefaultObject);
1157   Обновляет ValueStr операцией += с PinHelpers::DefaultObjectName + TEXT("=")
1158   Вызывает StrPropCDO->ExportTextItem_Direct(ValueStr, &DefaultObjectPath, nullptr, nullptr, PortFlags, nullptr)
1159   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1162 Если (!DefaultTextValue.EqualTo(DefaultPin.DefaultTextValue))
1164   Обновляет ValueStr операцией += с PinHelpers::DefaultTextValueName + TEXT("=")
1165   Вызывает TextPropCDO->ExportTextItem_Direct(ValueStr, &DefaultTextValue, nullptr, nullptr, PortFlags, nullptr)
1166   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1169 Если (LinkedTo.Num() > 0)
1171   Обновляет ValueStr операцией += с PinHelpers::LinkedToName + TEXT("=") + UEdGraphPin::ExportText_PinArray(LinkedTo)
1172   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1175 Если (SubPins.Num() > 0)
1177   Обновляет ValueStr операцией += с PinHelpers::SubPinsName + TEXT("=") + UEdGraphPin::ExportText_PinArray(SubPins)
1178   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1181 Если (ParentPin)
1183   Обновляет ValueStr операцией += с PinHelpers::ParentPinName + TEXT("=") + UEdGraphPin::ExportText_PinReference(ParentPin)
1184   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1187 Если (ReferencePassThroughConnection)
1189   Обновляет ValueStr операцией += с PinHelpers::ReferencePassThroughConnectionName + TEXT("=") + UEdGraphPin::ExportText_PinReference(ReferencePassThroughConnection)
1190   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1193 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1195   Обновляет ValueStr операцией += с PinHelpers::PersistentGuidName + TEXT("=")
1196   Вызывает PersistentGuid.ExportTextItem(ValueStr, FGuid(), nullptr, PortFlags, nullptr)
1197   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1199   Обновляет ValueStr операцией += с PinHelpers::bHiddenName + TEXT("=")
1200   Объявляет — bool LocalHidden = bHidden;
1201   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalHidden, nullptr, nullptr, PortFlags, nullptr)
1202   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1204   Обновляет ValueStr операцией += с PinHelpers::bNotConnectableName + TEXT("=")
1205   Объявляет — bool LocalNotConnectable = bNotConnectable;
1206   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalNotConnectable, nullptr, nullptr, PortFlags, nullptr)
1207   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1209   Обновляет ValueStr операцией += с PinHelpers::bDefaultValueIsReadOnlyName + TEXT("=")
1210   Объявляет — bool LocalDefaultValueIsReadOnly = bDefaultValueIsReadOnly;
1211   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalDefaultValueIsReadOnly, nullptr, nullptr, PortFlags, nullptr)
1212   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1214   Обновляет ValueStr операцией += с PinHelpers::bDefaultValueIsIgnoredName + TEXT("=")
1215   Объявляет — bool LocalDefaultValueIsIgnored = bDefaultValueIsIgnored;
1216   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalDefaultValueIsIgnored, nullptr, nullptr, PortFlags, nullptr)
1217   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1219   Обновляет ValueStr операцией += с PinHelpers::bAdvancedViewName + TEXT("=")
1220   Объявляет — bool LocalAdvancedView = bAdvancedView;
1221   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalAdvancedView, nullptr, nullptr, PortFlags, nullptr)
1222   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1226   Обновляет ValueStr операцией += с PinHelpers::bOrphanedPinName + TEXT("=")
1227   Объявляет — bool LocalOrphanedPin = bOrphanedPin;
1228   Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalOrphanedPin, nullptr, nullptr, PortFlags, nullptr)
1229   Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1235   Если (bHasSnappedChild)
1237     Обновляет ValueStr операцией += с UEdGraphPin::bHasSnappedChildName + TEXT("=")
1238     Объявляет — bool LocalHasSnappedChildName = bHasSnappedChild;
1239     Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalHasSnappedChildName, nullptr, nullptr, PortFlags, nullptr)
1240     Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1243   Если (bHasSnappedParent)
1245     Обновляет ValueStr операцией += с UEdGraphPin::bHasSnappedParentName + TEXT("=")
1246     Объявляет — bool LocalHasSnappedParentName = bHasSnappedParent;
1247     Вызывает BoolPropCDO->ExportTextItem_Direct(ValueStr, &LocalHasSnappedParentName, nullptr, nullptr, PortFlags, nullptr)
1248     Обновляет ValueStr операцией += с PinHelpers::ExportTextPropDelimiter
1252 Обновляет ValueStr операцией += с ")"
1254 Возвращает true
```

<a id="sym-1326135"></a>

## SkipWhitespace

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1257 · function

```
void SkipWhitespace(const TCHAR * & Str)
```

AST · строки 1257–1263

```
1259 Цикл с условием — while (Str && FChar::IsWhitespace(*Str))
1261   Операция — Str++
```

<a id="sym-1326136"></a>

## UEdGraphPin::ImportTextItem

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1265 · function

```
bool UEdGraphPin::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,class UObject * Parent,FOutputDevice * ErrorText)
```

AST с фрагментами · строки 1265–1555

```
1267 Записывает в PinId значение FGuid()
1269 Объявляет — const FNameProperty* NamePropCDO = GetDefault<FNameProperty>();
1270 Объявляет — const FStrProperty* StrPropCDO = GetDefault<FStrProperty>();
1271 Объявляет — const FTextProperty* TextPropCDO = GetDefault<FTextProperty>();
1272 Объявляет — const FBoolProperty* BoolPropCDO = GetDefault<FBoolProperty>();
1273 Объявляет — UEnum* PinDirectionEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Engine.EEdGraphPinDirection"));
1275 Вызывает SkipWhitespace(Buffer)
1276 Если (*Buffer != '(')
1278   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Missing opening \'(\' while importing property values."), *GetName())
1281   Возвращает false
1284 Операция — Buffer++
1285 Вызывает SkipWhitespace(Buffer)
1287 Цикл с условием — while (*Buffer != ')')
1289   Объявляет — const TCHAR* StartBuffer = Buffer;
1290   Если (*Buffer == 0)
1292     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Unexpected end-of-stream while importing property values."), *GetName())
1295     Возвращает false
1298   Цикл с условием — while (*Buffer != '=')
1300     Операция — Buffer++
1302     Если (*Buffer == 0)
1304       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Unexpected end-of-stream while importing property values."), *GetName())
1307       Возвращает false
1311   Объявляет — int32 NumCharsInToken = Buffer - StartBuffer;
1312   Если (NumCharsInToken <= 0)
1314     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Encountered a missing property token while importing properties."), *GetName())
1317     Возвращает false
1321   Операция — Buffer++
1323   Объявляет — FString PropertyToken = FString::ConstructFromPtrSize(StartBuffer, NumCharsInToken);
1324   Вызывает PropertyToken.TrimEndInline()
1325   Объявляет — bool bParseSuccess = false;
1326   Если (PropertyToken == PinHelpers::PinIdName)
1328     Записывает в bParseSuccess значение PinId.ImportTextItem(Buffer, PortFlags, Parent, ErrorText)
1330   Иначе
1330     Если (PropertyToken == PinHelpers::PinNameName)
1332       Записывает в Buffer значение NamePropCDO->ImportText_Direct(Buffer, &PinName, Parent, PortFlags, ErrorText)
1333       Записывает в bParseSuccess значение (Buffer != nullptr)
1335   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1336     Объявляет — else if (PropertyToken == PinHelpers::PinFriendlyNameName)
1338     Записывает в Buffer значение TextPropCDO->ImportText_Direct(Buffer, &PinFriendlyName, Parent, PortFlags, ErrorText)
1339     Записывает в bParseSuccess значение (Buffer != nullptr)
1342   Объявляет — else if (PropertyToken == PinHelpers::PinToolTipName)
1344   Записывает в Buffer значение StrPropCDO->ImportText_Direct(Buffer, &PinToolTip, Parent, PortFlags, ErrorText)
1345   Записывает в bParseSuccess значение (Buffer != nullptr)
1347   Объявляет — else if (PropertyToken == PinHelpers::DirectionName)
1349   Объявляет — FString DirectionString;
1350   Записывает в Buffer значение StrPropCDO->ImportText_Direct(Buffer, &DirectionString, Parent, PortFlags, ErrorText)
1351   Записывает в bParseSuccess значение (Buffer != nullptr)
1352   Если (bParseSuccess)
1354     Объявляет — int32 EnumIdx = PinDirectionEnum->GetIndexByNameString(DirectionString);
1355     Если (EnumIdx != INDEX_NONE)
1357       Записывает в Direction значение (EEdGraphPinDirection)PinDirectionEnum->GetValueByIndex(EnumIdx)
1359     Иначе
1361       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Unknown pin direction enum value: %s."), *DirectionString)
1364       Записывает в bParseSuccess значение false
1368   Объявляет — else if (PropertyToken.StartsWith(PinHelpers::PinTypeName + TEXT(".")))
1370   Объявляет — FString Right;
1371   Если (ensure(PropertyToken.Split(".", nullptr, &Right, ESearchCase::CaseSensitive)))
1373     Объявляет — const FName PropertyName(*Right);
1374     Объявляет — FProperty* FoundProp = FEdGraphPinType::StaticStruct()->FindPropertyByName(PropertyName);
1375     Если (FoundProp)
1377       Объявляет — uint8* PropertyAddr = FoundProp->ContainerPtrToValuePtr<uint8>(&PinType);
1378       Записывает в Buffer значение FoundProp->ImportText_Direct(Buffer, PropertyAddr, Parent, PortFlags, ErrorText)
1379       Записывает в bParseSuccess значение (Buffer != nullptr)
1382     Иначе
1382       Если (PropertyName == TEXT("bIsMap") || PropertyName == TEXT("bIsSet"))
1384         Объявляет — bool bDummyBool = false;
1385         Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &bDummyBool, Parent, PortFlags, ErrorText)
1386         Записывает в bParseSuccess значение (Buffer != nullptr)
1388       Иначе
1390         Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Unknown pin type member: %s."), *Right)
1393         Записывает в bParseSuccess значение false
1396   Иначе
1398     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Unable to parse pin type member name from token: %s."), *PropertyToken)
1401     Записывает в bParseSuccess значение false
1404   Объявляет — else if (PropertyToken == PinHelpers::DefaultValueName)
1406   Записывает в Buffer значение StrPropCDO->ImportText_Direct(Buffer, &DefaultValue, Parent, PortFlags, ErrorText)
1407   Записывает в bParseSuccess значение (Buffer != nullptr)
1409   Объявляет — else if (PropertyToken == PinHelpers::AutogeneratedDefaultValueName)
1411   Записывает в Buffer значение StrPropCDO->ImportText_Direct(Buffer, &AutogeneratedDefaultValue, Parent, PortFlags, ErrorText)
1412   Записывает в bParseSuccess значение (Buffer != nullptr)
1414   Объявляет — else if (PropertyToken == PinHelpers::DefaultObjectName)
1416   Объявляет — FString DefaultObjectString;
1417   Записывает в Buffer значение StrPropCDO->ImportText_Direct(Buffer, &DefaultObjectString, Parent, PortFlags, ErrorText)
1418   Записывает в bParseSuccess значение (Buffer != nullptr)
1419   Если (bParseSuccess)
1421     Записывает в DefaultObject значение FindObject<UObject>(nullptr, *DefaultObjectString)
1423     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1425       Цикл с условием — while (Cast<UObjectRedirector>(DefaultObject) != nullptr)
1427         Записывает в DefaultObject значение Cast<UObjectRedirector>(DefaultObject)->DestinationObject
1432   Объявляет — else if (PropertyToken == PinHelpers::DefaultTextValueName)
1434   Записывает в Buffer значение TextPropCDO->ImportText_Direct(Buffer, &DefaultTextValue, Parent, PortFlags, ErrorText)
1435   Записывает в bParseSuccess значение (Buffer != nullptr)
1437   Объявляет — else if (PropertyToken == PinHelpers::LinkedToName)
1439   Записывает в bParseSuccess значение UEdGraphPin::ImportText_PinArray(Buffer, LinkedTo, this, EPinResolveType::LinkedTo)
1441   Объявляет — else if (PropertyToken == PinHelpers::SubPinsName)
1443   Записывает в bParseSuccess значение UEdGraphPin::ImportText_PinArray(Buffer, SubPins, this, EPinResolveType::SubPins)
1445   Объявляет — else if (PropertyToken == PinHelpers::ParentPinName)
1447   Записывает в bParseSuccess значение PinHelpers::ImportText_PinReference(Buffer, ParentPin, INDEX_NONE, this, EPinResolveType::ParentPin) != EPinResolveResult::FailedParse
1449   Объявляет — else if (PropertyToken == PinHelpers::ReferencePassThroughConnectionName)
1451   Записывает в bParseSuccess значение PinHelpers::ImportText_PinReference(Buffer, ReferencePassThroughConnection, INDEX_NONE, this, EPinResolveType::ReferencePassThroughConnection) != EPinResolveResult::FailedParse
1453   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1454     Объявляет — else if (PropertyToken == PinHelpers::PersistentGuidName)
1456     Записывает в bParseSuccess значение PersistentGuid.ImportTextItem(Buffer, PortFlags, Parent, ErrorText)
1458     Объявляет — else if (PropertyToken == PinHelpers::bHiddenName)
1460     Объявляет — bool LocalHidden = bHidden;
1461     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalHidden, Parent, PortFlags, ErrorText)
1462     Записывает в bParseSuccess значение (Buffer != nullptr)
1463     Записывает в bHidden значение LocalHidden
1465     Объявляет — else if (PropertyToken == PinHelpers::bNotConnectableName)
1467     Объявляет — bool LocalNotConnectable = bNotConnectable;
1468     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalNotConnectable, Parent, PortFlags, ErrorText)
1469     Записывает в bParseSuccess значение (Buffer != nullptr)
1470     Записывает в bNotConnectable значение LocalNotConnectable
1472     Объявляет — else if (PropertyToken == PinHelpers::bDefaultValueIsReadOnlyName)
1474     Объявляет — bool LocalDefaultValueIsReadOnly = bDefaultValueIsReadOnly;
1475     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalDefaultValueIsReadOnly, Parent, PortFlags, ErrorText)
1476     Записывает в bParseSuccess значение (Buffer != nullptr)
1477     Записывает в bDefaultValueIsReadOnly значение LocalDefaultValueIsReadOnly
1479     Объявляет — else if (PropertyToken == PinHelpers::bDefaultValueIsIgnoredName)
1481     Объявляет — bool LocalDefaultValueIsIgnored = bDefaultValueIsIgnored;
1482     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalDefaultValueIsIgnored, Parent, PortFlags, ErrorText)
1483     Записывает в bParseSuccess значение (Buffer != nullptr)
1484     Записывает в bDefaultValueIsIgnored значение LocalDefaultValueIsIgnored
1486     Объявляет — else if (PropertyToken == PinHelpers::bAdvancedViewName)
1488     Объявляет — bool LocalAdvancedView = bAdvancedView;
1489     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalAdvancedView, Parent, PortFlags, ErrorText)
1490     Записывает в bParseSuccess значение (Buffer != nullptr)
1491     Записывает в bAdvancedView значение LocalAdvancedView
1494     Объявляет — else if (PropertyToken == PinHelpers::bOrphanedPinName)
1496     Объявляет — bool LocalOrphanedPin = bOrphanedPin;
1497     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalOrphanedPin, Parent, PortFlags, ErrorText)
1498     Записывает в bParseSuccess значение (Buffer != nullptr)
1499     Если (AreOrphanPinsEnabled())
1501       Записывает в bOrphanedPin значение LocalOrphanedPin
1506     Объявляет — else if (PropertyToken == UEdGraphPin::bHasSnappedChildName)
1508     Объявляет — bool LocalHasSnappedChild = bHasSnappedChild;
1509     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalHasSnappedChild, Parent, PortFlags, ErrorText)
1510     Записывает в bParseSuccess значение (Buffer != nullptr)
1511     Записывает в bHasSnappedChild значение LocalHasSnappedChild
1513     Объявляет — else if (PropertyToken == UEdGraphPin::bHasSnappedParentName)
1515     Объявляет — bool LocalHasSnappedParent = bHasSnappedParent;
1516     Записывает в Buffer значение BoolPropCDO->ImportText_Direct(Buffer, &LocalHasSnappedParent, Parent, PortFlags, ErrorText)
1517     Записывает в bParseSuccess значение (Buffer != nullptr)
1518     Записывает в bHasSnappedParent значение LocalHasSnappedParent
1522   Если (!bParseSuccess)
1524     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Parse error while importing property values (PinName = %s)."), *GetName(), *PinName.ToString())
1527     Возвращает false
1530   Вызывает SkipWhitespace(Buffer)
1532   Если (*Buffer == PinHelpers::ExportTextPropDelimiter)
1534     Операция — Buffer++
1537   Вызывает SkipWhitespace(Buffer)
1541 Операция — Buffer++
1543 Если (!PinId.IsValid())
1545   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: Invalid PinId after importing property values (PinName = %s)."), *GetName(), *PinName.ToString())
1548   Возвращает false
1552 Вызывает ResolveReferencesToPin(this)
1554 Возвращает true
```

<a id="sym-1326137"></a>

## UEdGraphPin::GetPrimaryTerminalType

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1557 · function

```
FEdGraphTerminalType UEdGraphPin::GetPrimaryTerminalType() const
```

Возвращает результат FEdGraphTerminalType::FromPinType с аргументами PinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1557–1560

```
1559 Возвращает FEdGraphTerminalType::FromPinType(PinType)
```

<a id="sym-1326138"></a>

## UEdGraphPin::MarkAsGarbage

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1562 · function

```
void UEdGraphPin::MarkAsGarbage()
```

AST · строки 1562–1568

```
1564 Если (!bWasTrashed)
1566   Вызывает DestroyImpl(true)
```

<a id="sym-1326139"></a>

## UEdGraphPin::ShutdownVerification

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1570 · function

```
void UEdGraphPin::ShutdownVerification()
```

Передаёт управление Purge без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1570–1573

```
1572 Вызывает Purge()
```

<a id="sym-1326140"></a>

## UEdGraphPin::Purge

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1575 · function

```
void UEdGraphPin::Purge()
```

AST · строки 1575–1578

```
1577 Вызывает FPinDeletionQueue::Get()->Tick(0.f)
```

<a id="sym-1326141"></a>

## UEdGraphPin::UEdGraphPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1580 · function

```
UEdGraphPin::UEdGraphPin(UEdGraphNode * InOwningNode,const FGuid & PinIdGuid)
```

AST · строки 1580–1622

```
1581 Инициализирует — : OwningNode(InOwningNode) , PinId(PinIdGuid) , PinName() , SourceIndex(INDEX_NONE) , Direction(EGPD_Input) #if WITH_EDITORONLY_DATA , bHidden(false) , bNotConnectable(false) , bDefaultValueIsReadOnly(false) , bDefaultValueIsIgnored(false) , bAdvancedView(false) , bDeprecated(false) , bDisplayAsMutableRef(false) , bAllowFriendlyName(true) , bOrphanedPin(false) , bSavePinIfOrphaned(true) , bUseBackwardsCompatForEmptyAutogeneratedValue(false) , bHasSnappedChild(false) , bHasSnappedParent(false) #endif , bWasTrashed(false) #if WITH_EDITORONLY_DATA , PinFriendlyName() #endif // WITH_EDITORONLY_DATA , PinToolTip() , PinType() , DefaultValue() , AutogeneratedDefaultValue() , DefaultObject(nullptr) , DefaultTextValue() , LinkedTo() , SubPins() , ParentPin(nullptr) , ReferencePassThroughConnection(nullptr) #if WITH_EDITORONLY_DATA , PersistentGuid()
1619 Ветка препроцессора — #ifdef TRACK_PINS
1620   Вызывает PinAllocationTracking.Emplace(this, InOwningNode ? InOwningNode->GetName() : FString("UNOWNED"))
```

<a id="sym-1326142"></a>

## UEdGraphPin::~UEdGraphPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1624 · function

```
UEdGraphPin::~UEdGraphPin()
```

AST · строки 1624–1629

```
1626 Ветка препроцессора — #ifdef TRACK_PINS
1627   Вызывает PinAllocationTracking.RemoveAll([this](const TPair<UEdGraphPin*, FString>& Entry) { return Entry.Key == this; })
```

<a id="sym-1326143"></a>

## UEdGraphPin::~UEdGraphPin::__anonc97592e40402

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1627 · function

```
UEdGraphPin::~UEdGraphPin::__anonc97592e40402(const TPair<UEdGraphPin*, FString>& Entry)
```

Лямбда AST · строки 1627–1627

```
1627 Захват лямбды — [this]
1627 Возвращает Entry.Key == this
```

<a id="sym-1326144"></a>

## UEdGraphPin::ResolveAllPinReferences

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1631 · function

```
void UEdGraphPin::ResolveAllPinReferences()
```

AST · строки 1631–1650

```
1633 Цикл — for(TMap<FPinResolveId, TArray<FUnresolvedPinData>>::TIterator Iter(PinHelpers::UnresolvedPins); Iter; ++Iter)
1635   Объявляет — const FPinResolveId& Key = Iter->Key;
1636   Объявляет — UEdGraphNode* Node = Key.OwningNode.Get();
1637   Если (!Node)
1639     Переходит к следующей итерации — continue;
1642   Объявляет — const FGuid& LocalGuid = Key.PinGuid;
1643   Объявляет — UEdGraphPin** TargetPin = Node->Pins.FindByPredicate([&LocalGuid](const UEdGraphPin* Pin) { return Pin && Pin->PinId == LocalGuid; });
1644   Если (TargetPin)
1646     Вызывает PinHelpers::ResolveReferencesToPin(*TargetPin, Iter->Value)
1649 Вызывает PinHelpers::UnresolvedPins.Reset()
```

<a id="sym-1326145"></a>

## UEdGraphPin::ResolveAllPinReferences::__anonc97592e40502

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1643 · function

```
UEdGraphPin::ResolveAllPinReferences::__anonc97592e40502(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1643–1643

```
1643 Захват лямбды — [&LocalGuid]
1643 Возвращает Pin && Pin->PinId == LocalGuid
```

<a id="sym-1326146"></a>

## UEdGraphPin::InitFromDeprecatedPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1652 · function

```
void UEdGraphPin::InitFromDeprecatedPin(class UEdGraphPin_Deprecated * DeprecatedPin)
```

AST · строки 1652–1797

```
1654 Вызывает check(DeprecatedPin)
1655 Вызывает PinHelpers::DeprecatedPinToNewPinGUIDMap.Add(DeprecatedPin, PinId)
1656 Вызывает DeprecatedPin->FixupDefaultValue()
1658 Записывает в OwningNode значение CastChecked<UEdGraphNode>(DeprecatedPin->GetOuter())
1660 Записывает в PinName значение *DeprecatedPin->PinName
1662 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1663   Записывает в PinFriendlyName значение DeprecatedPin->PinFriendlyName
1666 Записывает в PinToolTip значение DeprecatedPin->PinToolTip
1667 Записывает в Direction значение DeprecatedPin->Direction
1668 Записывает в PinType значение DeprecatedPin->PinType
1669 Записывает в DefaultValue значение DeprecatedPin->DefaultValue
1670 Записывает в AutogeneratedDefaultValue значение DeprecatedPin->AutogeneratedDefaultValue
1671 Записывает в DefaultObject значение DeprecatedPin->DefaultObject
1672 Записывает в DefaultTextValue значение DeprecatedPin->DefaultTextValue
1674 Вызывает LinkedTo.Empty(DeprecatedPin->LinkedTo.Num())
1675 Вызывает LinkedTo.SetNum(DeprecatedPin->LinkedTo.Num())
1676 Цикл — for (int32 PinIdx = 0; PinIdx < DeprecatedPin->LinkedTo.Num(); ++PinIdx)
1678   Объявляет — UEdGraphPin_Deprecated* OldLinkedToPin = DeprecatedPin->LinkedTo[PinIdx];
1679   Объявляет — UEdGraphPin*& NewPin = LinkedTo[PinIdx];
1681   Если (OldLinkedToPin && OldLinkedToPin->GetTypedOuter<UEdGraph>() == DeprecatedPin->GetTypedOuter<UEdGraph>())
1683     Объявляет — UEdGraphPin* ExistingPin = FindPinCreatedFromDeprecatedPin(OldLinkedToPin);
1684     Если (ExistingPin)
1686       Записывает в NewPin значение ExistingPin
1688     Иначе
1690       Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedDeprecatedPins.FindOrAdd(OldLinkedToPin);
1691       Вызывает UnresolvedPinData.Add(FUnresolvedPinData(this, EPinResolveType::LinkedTo, PinIdx))
1696 Вызывает SubPins.Empty(DeprecatedPin->SubPins.Num())
1697 Вызывает SubPins.SetNum(DeprecatedPin->SubPins.Num())
1698 Цикл — for (int32 PinIdx = 0; PinIdx < DeprecatedPin->SubPins.Num(); ++PinIdx)
1700   Объявляет — UEdGraphPin_Deprecated* OldSubPinsPin = DeprecatedPin->SubPins[PinIdx];
1701   Объявляет — UEdGraphPin*& NewPin = SubPins[PinIdx];
1702   Если (OldSubPinsPin)
1704     Объявляет — UEdGraphPin* ExistingPin = FindPinCreatedFromDeprecatedPin(OldSubPinsPin);
1705     Если (ExistingPin)
1707       Записывает в NewPin значение ExistingPin
1709     Иначе
1711       Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedDeprecatedPins.FindOrAdd(OldSubPinsPin);
1712       Вызывает UnresolvedPinData.Add(FUnresolvedPinData(this, EPinResolveType::SubPins, PinIdx))
1717 Если (DeprecatedPin->ParentPin)
1719   Объявляет — UEdGraphPin* ExistingPin = FindPinCreatedFromDeprecatedPin(DeprecatedPin->ParentPin);
1720   Если (ExistingPin)
1722     Записывает в ParentPin значение ExistingPin
1724   Иначе
1726     Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedDeprecatedPins.FindOrAdd(DeprecatedPin->ParentPin);
1727     Вызывает UnresolvedPinData.Add(FUnresolvedPinData(this, EPinResolveType::ParentPin, INDEX_NONE))
1731 Если (DeprecatedPin->ReferencePassThroughConnection)
1733   Объявляет — UEdGraphPin* ExistingPin = FindPinCreatedFromDeprecatedPin(DeprecatedPin->ReferencePassThroughConnection);
1734   Если (ExistingPin)
1736     Записывает в ReferencePassThroughConnection значение ExistingPin
1738   Иначе
1740     Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedDeprecatedPins.FindOrAdd(DeprecatedPin->ReferencePassThroughConnection);
1741     Вызывает UnresolvedPinData.Add(FUnresolvedPinData(this, EPinResolveType::ReferencePassThroughConnection, INDEX_NONE))
1745 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1746   Записывает в bHidden значение DeprecatedPin->bHidden
1747   Записывает в bNotConnectable значение DeprecatedPin->bNotConnectable
1748   Записывает в bDefaultValueIsReadOnly значение DeprecatedPin->bDefaultValueIsReadOnly
1749   Записывает в bDefaultValueIsIgnored значение DeprecatedPin->bDefaultValueIsIgnored
1750   Записывает в bAdvancedView значение DeprecatedPin->bAdvancedView
1751   Записывает в bDisplayAsMutableRef значение DeprecatedPin->bDisplayAsMutableRef
1752   Записывает в bUseBackwardsCompatForEmptyAutogeneratedValue значение true
1753   Записывает в bHasSnappedChild значение false
1754   Записывает в bHasSnappedParent значение false
1755   Записывает в PersistentGuid значение DeprecatedPin->PersistentGuid
1759 Объявляет — TArray<FUnresolvedPinData>* UnresolvedPinData = PinHelpers::UnresolvedDeprecatedPins.Find(DeprecatedPin);
1760 Если (UnresolvedPinData)
1762   Перебор — for (const FUnresolvedPinData& PinData : *UnresolvedPinData)
1764     Объявляет — UEdGraphPin* ReferencingPin = PinData.ReferencingPin;
1765     Если (ReferencingPin)
1767       Выбор ветви — switch (PinData.ResolveType)
1769         Ветка EPinResolveType::LinkedTo
1770           Записывает в ReferencingPin->LinkedTo[PinData.ArrayIdx] значение this
1771           Вызывает ensure(LinkedTo.Contains(ReferencingPin))
1772           Выходит из ближайшего цикла или switch — break;
1774         Ветка EPinResolveType::SubPins
1775           Записывает в ReferencingPin->SubPins[PinData.ArrayIdx] значение this
1776           Выходит из ближайшего цикла или switch — break;
1778         Ветка EPinResolveType::ParentPin
1779           Записывает в ReferencingPin->ParentPin значение this
1780           Выходит из ближайшего цикла или switch — break;
1782         Ветка EPinResolveType::ReferencePassThroughConnection
1783           Записывает в ReferencingPin->ReferencePassThroughConnection значение this
1784           Выходит из ближайшего цикла или switch — break;
1786         Ветка EPinResolveType::OwningNode
1787         Ветка default
1788           Вызывает checkf(0, TEXT("Unhandled ResolveType %d"), (int32)PinData.ResolveType)
1789           Выходит из ближайшего цикла или switch — break;
1794   Вызывает PinHelpers::UnresolvedDeprecatedPins.Remove(DeprecatedPin)
1795   Записывает в UnresolvedPinData значение nullptr
```

<a id="sym-1326147"></a>

## UEdGraphPin::DestroyImpl

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1799 · function

```
void UEdGraphPin::DestroyImpl(bool bClearLinks)
```

AST · строки 1799–1836

```
1801 Если (bClearLinks)
1803   Вызывает BreakAllPinLinks()
1804   Если (ParentPin)
1806     Вызывает ParentPin->SubPins.Remove(this)
1809 Иначе
1811   Вызывает LinkedTo.Empty()
1813 Записывает в OwningNode значение nullptr
1814 Цикл — for (int32 SubPinIndex = SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex)
1816   Объявляет — UEdGraphPin* SubPin = SubPins[SubPinIndex];
1817   Если (SubPin && !SubPin->bWasTrashed)
1819     Вызывает SubPins[SubPinIndex]->DestroyImpl(bClearLinks)
1822 Вызывает SubPins.Reset()
1823 Записывает в ParentPin значение nullptr
1827 Если (ReferencePassThroughConnection != nullptr)
1829   Вызывает ensure(ReferencePassThroughConnection->ReferencePassThroughConnection == this)
1830   Записывает в ReferencePassThroughConnection->ReferencePassThroughConnection значение nullptr
1831   Записывает в ReferencePassThroughConnection значение nullptr
1834 Записывает в bWasTrashed значение true
1835 Вызывает FPinDeletionQueue::Add(this)
```

<a id="sym-1326148"></a>

## UEdGraphPin::Serialize

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1838 · function

```
bool UEdGraphPin::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 1838–1964

```
1840 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1841 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1844 Операция — Ar << OwningNode
1845 Операция — Ar << PinId
1847 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PinsStoreFName)
1849   Операция — Ar << PinName
1851 Иначе
1853   Объявляет — FString PinNameStr;
1854   Операция — Ar << PinNameStr
1855   Записывает в PinName значение *PinNameStr
1858 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1859   Если (!Ar.IsFilterEditorOnly())
1861     Операция — Ar << PinFriendlyName
1865 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::EdGraphPinSourceIndex)
1867   Операция — Ar << SourceIndex
1870 Операция — Ar << PinToolTip
1871 Операция — Ar << Direction
1872 Вызывает PinType.Serialize(Ar)
1873 Операция — Ar << DefaultValue
1874 Операция — Ar << AutogeneratedDefaultValue
1875 Операция — Ar << DefaultObject
1876 Операция — Ar << DefaultTextValue
1886 Вызывает UEdGraphPin::SerializePinArray(Ar, LinkedTo, this, EPinResolveType::LinkedTo)
1889 Вызывает UEdGraphPin::SerializePinArray(Ar, SubPins, this, EPinResolveType::SubPins)
1890 Объявляет — TArray<UEdGraphPin*> NoExistingValues;
1891 Вызывает SerializePin(Ar, ParentPin, INDEX_NONE, this, EPinResolveType::ParentPin, NoExistingValues)
1892 Вызывает SerializePin(Ar, ReferencePassThroughConnection, INDEX_NONE, this, EPinResolveType::ReferencePassThroughConnection, NoExistingValues)
1894 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1895   Если (!Ar.IsFilterEditorOnly())
1897     Операция — Ar << PersistentGuid
1902     Объявляет — uint32 BitField = 0;
1903     Обновляет BitField операцией |= с bHidden << 0
1904     Обновляет BitField операцией |= с bNotConnectable << 1
1905     Обновляет BitField операцией |= с bDefaultValueIsReadOnly << 2
1906     Обновляет BitField операцией |= с bDefaultValueIsIgnored << 3
1907     Обновляет BitField операцией |= с bAdvancedView << 4
1908     Обновляет BitField операцией |= с bOrphanedPin << 5
1909     Обновляет BitField операцией |= с bHasSnappedChild << 6
1910     Обновляет BitField операцией |= с bHasSnappedParent << 7
1912     Объявляет — const int32 PersistentBits = 8;
1916     Если (Ar.IsTransacting())
1918       Обновляет BitField операцией |= с bDisplayAsMutableRef << (PersistentBits + 0)
1919       Обновляет BitField операцией |= с bSavePinIfOrphaned << (PersistentBits + 1)
1920       Обновляет BitField операцией |= с bWasTrashed << (PersistentBits + 2)
1923     Операция — Ar << BitField
1925     Записывает в bHidden значение !!(BitField & (1 << 0))
1926     Записывает в bNotConnectable значение !!(BitField & (1 << 1))
1927     Записывает в bDefaultValueIsReadOnly значение !!(BitField & (1 << 2))
1928     Записывает в bDefaultValueIsIgnored значение !!(BitField & (1 << 3))
1929     Записывает в bAdvancedView значение !!(BitField & (1 << 4))
1930     Если (AreOrphanPinsEnabled())
1932       Записывает в bOrphanedPin значение !!(BitField & (1 << 5))
1934     Записывает в bHasSnappedChild значение !!(BitField & (1 << 6))
1935     Записывает в bHasSnappedParent значение !!(BitField & (1 << 7))
1937     Если (Ar.IsTransacting())
1939       Записывает в bDisplayAsMutableRef значение !!(BitField & (1 << (PersistentBits + 0)))
1940       Записывает в bSavePinIfOrphaned значение !!(BitField & (1 << (PersistentBits + 1)))
1941       Записывает в bWasTrashed значение !!(BitField & (1 << (PersistentBits + 2)))
1944     Если (Ar.IsLoading() && Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::ChangeAssetPinsToString)
1946       Записывает в bUseBackwardsCompatForEmptyAutogeneratedValue значение true
1954 Если (Ar.IsLoading() #if WITH_EDITOR && !Ar.IsTransacting() #endif // WITH_EDITOR )
1960   Вызывает ResolveReferencesToPin(this)
1963 Возвращает true
```

<a id="sym-1326149"></a>

## UEdGraphPin::DeclarePinCustomVersions

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1967 · function

```
void UEdGraphPin::DeclarePinCustomVersions(FArchive & Ar)
```

AST · строки 1967–1973

```
1969 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1970 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1971 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
1972 Вызывает FEdGraphPinType::DeclareCustomVersions(Ar)
```

<a id="sym-1326150"></a>

## UEdGraphPin::ConvertConnectedGhostNodesToRealNodes

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1976 · function

```
void UEdGraphPin::ConvertConnectedGhostNodesToRealNodes(UEdGraphNode * InNode,bool bAlwaysMarkDirty)
```

AST · строки 1976–1997

```
1978 Если (InNode && InNode->IsAutomaticallyPlacedGhostNode())
1981   Вызывает InNode->Modify(bAlwaysMarkDirty)
1982   Вызывает InNode->SetEnabledState(ENodeEnabledState::Enabled, /*bUserAction=*/ false)
1983   Вызывает InNode->NodeComment.Empty()
1984   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1985     Записывает в InNode->bCommentBubbleVisible значение false
1989   Перебор — for (UEdGraphPin* Pin : InNode->Pins)
1991     Перебор — for (UEdGraphPin* OtherPin : Pin->LinkedTo)
1993       Вызывает ConvertConnectedGhostNodesToRealNodes(OtherPin->GetOwningNode(), bAlwaysMarkDirty)
```

<a id="sym-1326151"></a>

## UEdGraphPin::ResolveReferencesToPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 1999 · function

```
void UEdGraphPin::ResolveReferencesToPin(UEdGraphPin * Pin,bool bStrictValidation)
```

AST · строки 1999–2009

```
2001 Вызывает check(!Pin->bWasTrashed)
2002 Объявляет — FPinResolveId ResolveId(Pin->PinId, Pin->OwningNode);
2003 Объявляет — TArray<FUnresolvedPinData>* UnresolvedPinData = PinHelpers::UnresolvedPins.Find(ResolveId);
2004 Если (UnresolvedPinData)
2006   Вызывает PinHelpers::ResolveReferencesToPin(Pin, *UnresolvedPinData, bStrictValidation)
2007   Вызывает PinHelpers::UnresolvedPins.Remove(ResolveId)
```

<a id="sym-1326152"></a>

## PinHelpers::ResolveReferencesToPin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2011 · function

```
void PinHelpers::ResolveReferencesToPin(UEdGraphPin * Pin,TArray<FUnresolvedPinData> & UnresolvedPinData,bool bStrictValidation)
```

AST · строки 2011–2061

```
2013 Перебор — for (const FUnresolvedPinData& PinData : UnresolvedPinData)
2015   Объявляет — UEdGraphPin* ReferencingPin = PinData.ReferencingPin;
2016   Выбор ветви — switch (PinData.ResolveType)
2018     Ветка EPinResolveType::LinkedTo
2019       Если (ensure(ReferencingPin->LinkedTo.Num() > PinData.ArrayIdx))
2021         Записывает в ReferencingPin->LinkedTo[PinData.ArrayIdx] значение Pin
2023       Если (PinData.bResolveSymmetrically)
2025         Если (ensure(!Pin->LinkedTo.Contains(ReferencingPin)))
2027           Вызывает Pin->LinkedTo.Add(ReferencingPin)
2030       Если (bStrictValidation)
2032         Ветка препроцессора — #if WITH_EDITOR
2036           Вызывает ensureAlways(Pin->LinkedTo.Contains(ReferencingPin) || GEditor->Trans->IsObjectTransacting(Pin->GetOwningNode()))
2037           Ветка препроцессора — #else
2038             Вызывает ensureAlways(Pin->LinkedTo.Contains(ReferencingPin))
2041       Выходит из ближайшего цикла или switch — break;
2043     Ветка EPinResolveType::SubPins
2044       Записывает в ReferencingPin->SubPins[PinData.ArrayIdx] значение Pin
2045       Выходит из ближайшего цикла или switch — break;
2047     Ветка EPinResolveType::ParentPin
2048       Записывает в ReferencingPin->ParentPin значение Pin
2049       Выходит из ближайшего цикла или switch — break;
2051     Ветка EPinResolveType::ReferencePassThroughConnection
2052       Записывает в ReferencingPin->ReferencePassThroughConnection значение Pin
2053       Выходит из ближайшего цикла или switch — break;
2055     Ветка EPinResolveType::OwningNode
2056     Ветка default
2057       Вызывает checkf(0, TEXT("Unhandled ResolveType %d"), (int32)PinData.ResolveType)
2058       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1326153"></a>

## UEdGraphPin::SerializePinArray

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2063 · function

```
void UEdGraphPin::SerializePinArray(FArchive & Ar,TArray<UEdGraphPin * > & ArrayRef,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

AST с фрагментами · строки 2063–2130

```
2065 Объявляет — const int32 NumCurrentEntries = ArrayRef.Num();
2066 Объявляет — int32 ArrayNum = NumCurrentEntries;
2067 Операция — Ar << ArrayNum
2069 Объявляет — TArray<UEdGraphPin*> OldPins = Ar.IsLoading() && ResolveType == EPinResolveType::OwningNode ? ArrayRef : TArray<UEdGraphPin*>();
2071 Если (Ar.IsLoading())
2073   Если (Ar.IsTransacting() && ResolveType == EPinResolveType::LinkedTo)
2075     Если (ArrayNum < ArrayRef.Num())
2077       Цикл — for(int32 I = ArrayRef.Num() - 1; I >=0 ; --I)
2079         Фрагмент с неоднозначным синтаксисом — if( !ArrayRef[I]->bWasTrashed &&
2080         Ветка препроцессора — #if WITH_EDITOR
2081           Фрагмент с неоднозначным синтаксисом — !GEditor->Trans->IsObjectTransacting(ArrayRef[I]->GetOwningNode()) && #endif ArrayRef[I]->LinkedTo.Contains(RequestingPin) )
2085           Вызывает ArrayRef[I]->LinkedTo.Remove(RequestingPin)
2091   Вызывает ArrayRef.SetNum(ArrayNum)
2094 Цикл — for (int32 PinIdx = 0; PinIdx < ArrayNum; ++PinIdx)
2096   Объявляет — UEdGraphPin*& PinRef = ArrayRef[PinIdx];
2097   Вызывает SerializePin(Ar, PinRef, PinIdx, RequestingPin, ResolveType, OldPins)
2102 Перебор — for (UEdGraphPin* Pin : OldPins)
2104   Если (!Pin->WasTrashed())
2106     Ветка препроцессора — #if WITH_EDITOR
2109       Цикл — for (int32 I = 0; I < Pin->LinkedTo.Num(); ++I)
2111         Объявляет — UEdGraphPin* Peer = Pin->LinkedTo[I];
2112         Если (ensure(Peer))
2115           Объявляет — UEdGraphNode* PeerNode = Peer->GetOwningNodeUnchecked();
2116           Если (PeerNode && (!GEditor || !GEditor->Trans->IsObjectTransacting(PeerNode)))
2118             Вызывает Pin->BreakLinkTo(Peer)
2119             Операция — --I
2125       Вызывает Pin->SubPins.Reset()
2127     Вызывает Pin->DestroyImpl(false)
```

<a id="sym-1326154"></a>

## UEdGraphPin::SerializePin

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2132 · function

```
bool UEdGraphPin::SerializePin(FArchive & Ar,UEdGraphPin * & PinRef,int32 ArrayIdx,UEdGraphPin * RequestingPin,EPinResolveType ResolveType,TArray<UEdGraphPin * > & OldPins)
```

AST с фрагментами · строки 2132–2296

```
2134 Объявляет — bool bRetVal = true;
2136 Объявляет — bool bNullPtr = PinRef == nullptr;
2137 Операция — Ar << bNullPtr
2138 Если (bNullPtr)
2140   Если (Ar.IsLoading())
2142     Записывает в PinRef значение nullptr
2145 Иначе
2147   Объявляет — UEdGraphNode* LocalOwningNode = nullptr;
2148   Объявляет — FGuid PinGuid;
2149   Если (!Ar.IsLoading())
2151     Ветка препроцессора — #if DO_CHECK
2152       Если (PinRef->bWasTrashed)
2154         Если (RequestingPin)
2156           Если (!RequestingPin->bWasTrashed)
2158             Вызывает checkf(false, TEXT("Pin named %s was serialized while trashed - requesting pin named %s owned by node %s"), *(PinRef->PinName.ToString()), *RequestingPin->PinName.ToString(), *RequestingPin->GetOwningNode()->GetName())
2160           Иначе
2162             Вызывает checkf(false, TEXT("Pin named %s was serialized while trashed - requesting pin named %s"), *(PinRef->PinName.ToString()), *RequestingPin->PinName.ToString())
2165         Иначе
2167           Вызывает checkf(false, TEXT("Pin named %s was serialized while trashed with no requesting pin"), *(PinRef->PinName.ToString()))
2171     Записывает в LocalOwningNode значение PinRef->OwningNode
2172     Записывает в PinGuid значение PinRef->PinId
2175   Операция — Ar << LocalOwningNode
2176   Операция — Ar << PinGuid
2180   Если (ResolveType == EPinResolveType::LinkedTo && Ar.IsLoading())
2182     Если (LocalOwningNode == nullptr)
2184       Записывает в PinRef значение nullptr
2187   Иначе
2189     Вызывает check(LocalOwningNode)
2191   Вызывает check(PinGuid.IsValid())
2193   Если (ResolveType != EPinResolveType::OwningNode)
2195     Если (LocalOwningNode && Ar.IsLoading())
2197       Объявляет — UEdGraphPin** ExistingPin = LocalOwningNode->Pins.FindByPredicate([&PinGuid](const UEdGraphPin* Pin) { return Pin && Pin->PinId == PinGuid; });
2198       Фрагмент с неоднозначным синтаксисом — if (ExistingPin
2199       Ветка препроцессора — #if WITH_EDITOR
2201         Фрагмент с неоднозначным синтаксисом — && !Ar.IsTransacting()
2203       Фрагмент с неоднозначным синтаксисом — )
2205       Записывает в PinRef значение *ExistingPin
2206       Вызывает check(!PinRef->bWasTrashed)
2208       Операция — else { check(RequestingPin)
2211       Ветка препроцессора — #if WITH_EDITOR
2212         Если (Ar.IsTransacting() && !GEditor->Trans->IsObjectTransacting(LocalOwningNode))
2230           Вызывает check(ResolveType == EPinResolveType::LinkedTo)
2232           Если (ExistingPin && *ExistingPin)
2234             Объявляет — FGuid RequestingPinId = RequestingPin->PinId;
2235             Объявляет — UEdGraphPin** LinkedTo = (*ExistingPin)->LinkedTo.FindByPredicate([&RequestingPinId, RequestingPin](const UEdGraphPin* Pin) { return Pin == RequestingPin && Pin->PinId == RequestingPinId; });
2236             Если (LinkedTo)
2239               Записывает в PinRef значение *ExistingPin
2240               Вызывает ensureAlways(!(*ExistingPin)->LinkedTo.Contains(PinRef) || GEditor->Trans->IsObjectTransacting((*ExistingPin)->GetOwningNode()))
2242             Иначе
2245               Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedPins.FindOrAdd(FPinResolveId(PinGuid, LocalOwningNode));
2246               Вызывает UnresolvedPinData.Add(FUnresolvedPinData(RequestingPin, ResolveType, ArrayIdx, true))
2247               Записывает в bRetVal значение false
2250           Иначе
2253             Вызывает UE_LOGF(LogBlueprint, Warning, "Pin link in transaction buffer is corrupt - this occurs because node mutations are not recorded in the transaction buffer. Node links will be lost")
2254             Записывает в PinRef значение nullptr
2255             Записывает в bRetVal значение false
2260             Вызывает GraphConnectionSanitizer.AddCorruptGraph(LocalOwningNode->GetGraph())
2263         Фрагмент с неоднозначным синтаксисом — else
2266       Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedPins.FindOrAdd(FPinResolveId(PinGuid, LocalOwningNode));
2267       Вызывает UnresolvedPinData.Add(FUnresolvedPinData(RequestingPin, ResolveType, ArrayIdx))
2268       Записывает в bRetVal значение false
2273 Вызывает else { if (Ar.IsLoading()) { UEdGraphPin** PinToReuse = OldPins.FindByPredicate([&PinGuid](const UEdGraphPin* Pin) { return Pin && Pin->PinId == PinGuid; }); if (PinToReuse) { PinRef = *PinToReuse; check(!PinRef->bWasTrashed); OldPins.RemoveAtSwap(PinToReuse - OldPins.GetData()); } else { PinRef = UEdGraphPin::CreatePin(LocalOwningNode); } } PinRef->Serialize(Ar)
2291 Вызывает check(!PinRef->bWasTrashed)
```

<a id="sym-1326155"></a>

## UEdGraphPin::SerializePin::__anonc97592e40602

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2197 · function

```
UEdGraphPin::SerializePin::__anonc97592e40602(const UEdGraphPin* Pin)
```

Лямбда AST · строки 2197–2197

```
2197 Захват лямбды — [&PinGuid]
2197 Возвращает Pin && Pin->PinId == PinGuid
```

<a id="sym-1326156"></a>

## UEdGraphPin::SerializePin::__anonc97592e40702

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2235 · function

```
UEdGraphPin::SerializePin::__anonc97592e40702(const UEdGraphPin* Pin)
```

Лямбда AST · строки 2235–2235

```
2235 Захват лямбды — [&RequestingPinId, RequestingPin]
2235 Возвращает Pin == RequestingPin && Pin->PinId == RequestingPinId
```

<a id="sym-1326157"></a>

## UEdGraphPin::SerializePin::__anonc97592e40802

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2277 · function

```
UEdGraphPin::SerializePin::__anonc97592e40802(const UEdGraphPin* Pin)
```

Лямбда AST · строки 2277–2277

```
2277 Захват лямбды — [&PinGuid]
2277 Возвращает Pin && Pin->PinId == PinGuid
```

<a id="sym-1326158"></a>

## UEdGraphPin::ExportText_PinReference

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2298 · function

```
FString UEdGraphPin::ExportText_PinReference(const UEdGraphPin * Pin)
```

AST · строки 2298–2307

```
2300 Если (Pin)
2302   Объявляет — const FString OwningNodeString = Pin->GetOwningNodeUnchecked() ? Pin->OwningNode->GetName() : TEXT("null");
2303   Возвращает OwningNodeString + " " + Pin->PinId.ToString()
2306 Возвращает FString()
```

<a id="sym-1326159"></a>

## UEdGraphPin::ExportText_PinArray

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2309 · function

```
FString UEdGraphPin::ExportText_PinArray(const TArray<UEdGraphPin * > & PinArray)
```

AST · строки 2309–2325

```
2311 Объявляет — FString RetVal;
2313 Обновляет RetVal операцией += с "("
2314 Если (PinArray.Num() > 0)
2316   Перебор — for (UEdGraphPin* Pin : PinArray)
2318     Обновляет RetVal операцией += с ExportText_PinReference(Pin)
2319     Обновляет RetVal операцией += с PinHelpers::ExportTextPropDelimiter
2322 Обновляет RetVal операцией += с ")"
2324 Возвращает RetVal
```

<a id="sym-1326160"></a>

## PinHelpers::ImportText_PinReference

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2327 · function

```
EPinResolveResult PinHelpers::ImportText_PinReference(const TCHAR * & Buffer,UEdGraphPin * & PinRef,int32 ArrayIdx,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

AST · строки 2327–2370

```
2329 Объявляет — const TCHAR* BufferStart = Buffer;
2330 Цикл с условием — while (*Buffer != PinHelpers::ExportTextPropDelimiter && *Buffer != ')')
2332   Если (*Buffer == 0)
2335     Возвращает EPinResolveResult::FailedParse
2338   Операция — Buffer++
2341 Объявляет — FString PinRefLine = FString::ConstructFromPtrSize(BufferStart, Buffer - BufferStart);
2342 Объявляет — FString OwningNodeString;
2343 Объявляет — FString PinGuidString;
2344 Если (PinRefLine.Split(TEXT(" "), &OwningNodeString, &PinGuidString, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
2346   Объявляет — FGuid PinGuid;
2347   Если (FGuid::Parse(PinGuidString, PinGuid))
2349     Объявляет — UEdGraphNode* LocalOwningNode = FindObject<UEdGraphNode>(RequestingPin->GetOwningNode()->GetOuter(), *OwningNodeString);
2350     Если (LocalOwningNode)
2352       Объявляет — UEdGraphPin** ExistingPin = LocalOwningNode->Pins.FindByPredicate([&PinGuid](const UEdGraphPin* Pin) { return Pin && Pin->PinId == PinGuid; });
2353       Если (ExistingPin)
2355         Записывает в PinRef значение *ExistingPin
2356         Возвращает EPinResolveResult::Suceeded
2358       Иначе
2360         Объявляет — TArray<FUnresolvedPinData>& UnresolvedPinData = PinHelpers::UnresolvedPins.FindOrAdd(FPinResolveId(PinGuid, LocalOwningNode));
2361         Вызывает UnresolvedPinData.Add(FUnresolvedPinData(RequestingPin, ResolveType, ArrayIdx))
2362         Возвращает EPinResolveResult::Deferred
2369 Возвращает EPinResolveResult::FailedSafely
```

<a id="sym-1326161"></a>

## PinHelpers::ImportText_PinReference::__anonc97592e40902

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2352 · function

```
PinHelpers::ImportText_PinReference::__anonc97592e40902(const UEdGraphPin* Pin)
```

Лямбда AST · строки 2352–2352

```
2352 Захват лямбды — [&PinGuid]
2352 Возвращает Pin && Pin->PinId == PinGuid
```

<a id="sym-1326162"></a>

## UEdGraphPin::ImportText_PinArray

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2372 · function

```
bool UEdGraphPin::ImportText_PinArray(const TCHAR * & Buffer,TArray<UEdGraphPin * > & ArrayRef,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

AST · строки 2372–2418

```
2374 Объявляет — bool bSuccess = false;
2376 Вызывает SkipWhitespace(Buffer)
2377 Если (*Buffer == '(')
2379   Операция — Buffer++
2380   Вызывает SkipWhitespace(Buffer)
2381   Объявляет — bool bParseError = false;
2382   Цикл с условием — while (*Buffer != ')')
2384     Если (*Buffer == 0)
2386       Возвращает false
2389     Объявляет — int32 NewItemIdx = ArrayRef.Add(nullptr);
2390     Объявляет — EPinResolveResult ResolveResult = PinHelpers::ImportText_PinReference(Buffer, ArrayRef[NewItemIdx], NewItemIdx, RequestingPin, ResolveType);
2392     Если (ResolveResult == EPinResolveResult::FailedParse)
2394       Вызывает ArrayRef.Pop()
2395       Возвращает false
2397     Иначе
2397       Если (ResolveResult == EPinResolveResult::FailedSafely)
2399         Вызывает ArrayRef.Pop()
2402     Если (*Buffer == PinHelpers::ExportTextPropDelimiter)
2405       Операция — Buffer++
2408     Вызывает SkipWhitespace(Buffer)
2412   Операция — Buffer++
2414   Возвращает true
2417 Возвращает false
```

<a id="sym-1326163"></a>

## UEdGraphPin::AreOrphanPinsEnabled

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2428 · function

```
bool UEdGraphPin::AreOrphanPinsEnabled()
```

AST · строки 2428–2431

```
2430 Возвращает (GCVarDisableOrphanPins == 0)
```

<a id="sym-1326164"></a>

## UEdGraphPin::SanitizePinsPostUndoRedo

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2433 · function

```
void UEdGraphPin::SanitizePinsPostUndoRedo()
```

AST · строки 2433–2437

```
2435 Вызывает ensure(PinHelpers::UnresolvedPins.Num() == 0)
2436 Вызывает GraphConnectionSanitizer.SanitizeConnectionsForCorruptGraphs()
```

<a id="sym-1326165"></a>

## UEdGraphPin::SetSavePinIfOrphaned

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2440 · function

```
void UEdGraphPin::SetSavePinIfOrphaned(const bool bShouldSave)
```

AST · строки 2440–2454

```
2442 Если (bSavePinIfOrphaned != bShouldSave)
2444   Записывает в bSavePinIfOrphaned значение bShouldSave
2446   Если (!bSavePinIfOrphaned)
2448     Перебор — for (UEdGraphPin* SubPin : SubPins)
2450       Вызывает SubPin->SetSavePinIfOrphaned(false)
```

<a id="sym-1326166"></a>

## UEdGraphPin_Deprecated::UEdGraphPin_Deprecated

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2460 · function

```
UEdGraphPin_Deprecated::UEdGraphPin_Deprecated(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2460–2468

```
2461 Инициализирует — : Super(ObjectInitializer)
2463 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2464   Записывает в bHidden значение false
2465   Записывает в bNotConnectable значение false
2466   Записывает в bAdvancedView значение false
```

<a id="sym-1326167"></a>

## UEdGraphPin_Deprecated::FixupDefaultValue

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2470 · function

```
void UEdGraphPin_Deprecated::FixupDefaultValue()
```

AST · строки 2470–2499

```
2472 Объявляет — static FName GameplayTagName = "GameplayTag";
2473 Объявляет — static FName GameplayTagContainerName = "GameplayTagContainer";
2474 Объявляет — static FName GameplayTagsPathName = "/Script/GameplayTags";
2476 Если (PinType.PinSubCategoryObject.IsValid())
2478   Объявляет — UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
2479   Если (PinSubCategoryObject->GetOuter()->GetFName() == GameplayTagsPathName)
2481     Если (PinSubCategoryObject->GetFName() == GameplayTagName)
2486       Если (DefaultValue == TEXT("()"))
2488         Вызывает DefaultValue.Empty()
2491     Иначе
2491       Если (PinSubCategoryObject->GetFName() == GameplayTagContainerName)
2495         Вызывает DefaultValue.ReplaceInline(TEXT("GameplayTags=()"), TEXT("GameplayTags="))
```

<a id="sym-1326168"></a>

## FGraphDisplayInfo::GetNotesAsString

Source/Runtime/Engine/Private/EdGraph/EdGraphPin.cpp, строка 2501 · function

```
FString FGraphDisplayInfo::GetNotesAsString() const
```

AST · строки 2501–2520

```
2503 Объявляет — FString Result;
2505 Если (Notes.Num() > 0)
2507   Записывает в Result значение TEXT("(")
2508   Цикл — for (int32 NoteIndex = 0; NoteIndex < Notes.Num(); ++NoteIndex)
2510     Если (NoteIndex > 0)
2512       Обновляет Result операцией += с TEXT(", ")
2514     Обновляет Result операцией += с Notes[NoteIndex]
2516   Обновляет Result операцией += с TEXT(")")
2519 Возвращает Result
```

<a id="sym-1326169"></a>

## FEdGraphSchemaAction::OnDoubleClick

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 22 · function

```
FReply FEdGraphSchemaAction::OnDoubleClick(UBlueprint * InBlueprint)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FReply::Unhandled()
```

<a id="sym-1326170"></a>

## FEdGraphSchemaAction::CosmeticUpdateCategory

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 27 · function

```
void FEdGraphSchemaAction::CosmeticUpdateCategory(FText NewCategory)
```

AST · строки 27–39

```
29 Записывает в Category значение MoveTemp(NewCategory)
31 Вызывает Category.ToString().ParseIntoArray(LocalizedFullSearchCategoryArray, TEXT(" "), true)
32 Вызывает Category.BuildSourceString().ParseIntoArray(FullSearchCategoryArray, TEXT(" "), true)
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Вызывает CategoryChain.Reset()
38 Вызывает UpdateSearchText()
```

<a id="sym-1326171"></a>

## FEdGraphSchemaAction::CosmeticUpdateRootCategory

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 42 · function

```
void FEdGraphSchemaAction::CosmeticUpdateRootCategory(FText NewRootCategory)
```

AST · строки 42–55

```
44 Если (!NewRootCategory.IsEmpty())
46   Если (GetCategory().IsEmpty())
48     Вызывает CosmeticUpdateCategory(NewRootCategory)
50   Иначе
52     Вызывает CosmeticUpdateCategory(FText::FromString(FString::Format(TEXT("{0}|{1}"), { NewRootCategory.ToString(), GetCategory().ToString()})))
```

<a id="sym-1326172"></a>

## FEdGraphSchemaAction::GetCategoryChain

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 57 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetCategoryChain() const
```

Границы Ctags · строки 57–60

```
59 Возвращает CategoryChain
```

<a id="sym-1326173"></a>

## FEdGraphSchemaAction::UpdateSearchText

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 63 · function

```
void FEdGraphSchemaAction::UpdateSearchText()
```

AST · строки 63–125

```
65 Вызывает SearchText.Reset()
67 Перебор — for (FString& Entry : LocalizedFullSearchTitlesArray)
69   Вызывает Entry.ToLowerInline()
70   Обновляет SearchText операцией += с Entry
73 Вызывает SearchText.Append(LINE_TERMINATOR)
75 Перебор — for (FString& Entry : LocalizedFullSearchKeywordsArray)
77   Вызывает Entry.ToLowerInline()
78   Обновляет SearchText операцией += с Entry
81 Вызывает SearchText.Append(LINE_TERMINATOR)
83 Перебор — for (FString& Entry : LocalizedFullSearchCategoryArray)
85   Вызывает Entry.ToLowerInline()
86   Обновляет SearchText операцией += с Entry
89 Вызывает SearchText.Append(LINE_TERMINATOR)
91 Перебор — for (FString& Entry : FullSearchTitlesArray)
93   Вызывает Entry.ToLowerInline()
94   Обновляет SearchText операцией += с Entry
97 Вызывает SearchText.Append(LINE_TERMINATOR)
99 Перебор — for (FString& Entry : FullSearchKeywordsArray)
101   Вызывает Entry.ToLowerInline()
102   Обновляет SearchText операцией += с Entry
105 Вызывает SearchText.Append(LINE_TERMINATOR)
107 Перебор — for (FString& Entry : FullSearchCategoryArray)
109   Вызывает Entry.ToLowerInline()
110   Обновляет SearchText операцией += с Entry
113 Ветка препроцессора — #if WITH_EDITOR
114   Вызывает ensure(CategoryChain.IsEmpty())
115   Объявляет — const FStringView CategoryDelim = FStringView(TEXT("|"));
116   Объявляет — const UE::String::EParseTokensOptions ParseOptions = UE::String::EParseTokensOptions::IgnoreCase | UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim;
120   Объявляет — FString SubCategory = FEditorCategoryUtils::GetCategoryDisplayString(GetCategory().ToString());
121   Вызывает UE::String::ParseTokens(FStringView(SubCategory), CategoryDelim, [&CategoryChain = CategoryChain](FStringView Token) { CategoryChain.Emplace(Token); }, ParseOptions)
```

<a id="sym-1326174"></a>

## FEdGraphSchemaAction::UpdateSearchText::__anon09701fae0102

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 122 · function

```
FEdGraphSchemaAction::UpdateSearchText::__anon09701fae0102(FStringView Token)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [&CategoryChain = CategoryChain]
122 Вызывает CategoryChain.Emplace(Token)
```

<a id="sym-1326175"></a>

## FEdGraphSchemaAction::UpdateSearchData

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 127 · function

```
void FEdGraphSchemaAction::UpdateSearchData(FText NewMenuDescription,FText NewToolTipDescription,FText NewCategory,FText NewKeywords)
```

AST · строки 127–148

```
129 Записывает в MenuDescription значение MoveTemp(NewMenuDescription)
130 Записывает в TooltipDescription значение MoveTemp(NewToolTipDescription)
131 Записывает в Category значение MoveTemp(NewCategory)
132 Записывает в Keywords значение MoveTemp(NewKeywords)
134 Вызывает MenuDescription.ToString().ParseIntoArray(LocalizedMenuDescriptionArray, TEXT(" "), true)
135 Вызывает MenuDescription.BuildSourceString().ParseIntoArray(MenuDescriptionArray, TEXT(" "), true)
137 Записывает в FullSearchTitlesArray значение MenuDescriptionArray
138 Записывает в LocalizedFullSearchTitlesArray значение LocalizedMenuDescriptionArray
140 Вызывает Keywords.ToString().ParseIntoArray(LocalizedFullSearchKeywordsArray, TEXT(" "), true)
141 Вызывает Keywords.BuildSourceString().ParseIntoArray(FullSearchKeywordsArray, TEXT(" "), true)
143 Вызывает Category.ToString().ParseIntoArray(LocalizedFullSearchCategoryArray, TEXT(" "), true)
144 Вызывает Category.BuildSourceString().ParseIntoArray(FullSearchCategoryArray, TEXT(" "), true)
147 Вызывает UpdateSearchText()
```

<a id="sym-1326176"></a>

## FGraphActionListBuilderBase::AddAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 153 · function

```
void FGraphActionListBuilderBase::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction)
```

Передаёт управление Entries.Add с аргументами  NewAction . Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает Entries.Add( NewAction )
```

<a id="sym-1326177"></a>

## FGraphActionListBuilderBase::AddAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 158 · function

```
void FGraphActionListBuilderBase::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction,FString const & Category)
```

AST · строки 158–164

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Вызывает NewAction->CosmeticUpdateRootCategory(FText::FromString(Category))
163 Вызывает Entries.Add(NewAction)
```

<a id="sym-1326178"></a>

## FGraphActionListBuilderBase::AddActionList

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 166 · function

```
void FGraphActionListBuilderBase::AddActionList(const TArray<TSharedPtr<FEdGraphSchemaAction>> & NewActions,FString const & Category)
```

AST · строки 166–172

```
168 Ветка препроцессора — #if WITH_EDITOR
169   Вызывает NewActions[0]->CosmeticUpdateRootCategory(FText::FromString(Category))
171 Вызывает Entries.Add( NewActions[0] )
```

<a id="sym-1326179"></a>

## FGraphActionListBuilderBase::Append

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 174 · function

```
void FGraphActionListBuilderBase::Append(FGraphActionListBuilderBase & Other)
```

AST · строки 174–177

```
176 Вызывает Entries.Append( MoveTemp(Other.Entries) )
```

<a id="sym-1326180"></a>

## FGraphActionListBuilderBase::GetNumActions

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 179 · function

```
int32 FGraphActionListBuilderBase::GetNumActions() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Entries.Num()
```

<a id="sym-1326181"></a>

## FGraphActionListBuilderBase::GetSchemaAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 184 · function

```
TSharedPtr<FEdGraphSchemaAction> & FGraphActionListBuilderBase::GetSchemaAction(const int32 Index)
```

Возвращает результат индексирования Entries значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 184–187

```
186 Возвращает Entries[Index]
```

<a id="sym-1326182"></a>

## FGraphActionListBuilderBase::GetAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 190 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphActionListBuilderBase::ActionGroup FGraphActionListBuilderBase::GetAction(const int32 Index)
```

Возвращает результат FGraphActionListBuilderBase::ActionGroup с аргументами Entries[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FGraphActionListBuilderBase::ActionGroup(Entries[Index])
```

<a id="sym-1326183"></a>

## FGraphActionListBuilderBase::Empty

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 196 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGraphActionListBuilderBase::Empty()
```

Передаёт управление Entries.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Entries.Empty()
```

<a id="sym-1326184"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 204 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphActionListBuilderBase::ActionGroup::ActionGroup(TSharedPtr<FEdGraphSchemaAction> InAction,FString CategoryPrefix)
```

Границы Ctags · строки 204–209

```
207 Вызывает Actions.Add( InAction )
208 Вызывает InitCategoryChain()
```

<a id="sym-1326185"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 211 · function

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,FString CategoryPrefix)
```

Границы Ctags · строки 211–216

```
214 Записывает в Actions значение InActions
215 Вызывает InitCategoryChain()
```

<a id="sym-1326186"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 218 · function

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(FGraphActionListBuilderBase::ActionGroup && Other)
```

Передаёт управление Move с аргументами Other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 218–221

```
220 Вызывает Move(Other)
```

<a id="sym-1326187"></a>

## FGraphActionListBuilderBase::ActionGroup::operator =

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 223 · function

```
FGraphActionListBuilderBase::ActionGroup & FGraphActionListBuilderBase::ActionGroup::operator =(FGraphActionListBuilderBase::ActionGroup && Other)
```

Границы Ctags · строки 223–230

```
225 Если (&Other != this)
227   Вызывает Move(Other)
229 Возвращает *this
```

<a id="sym-1326188"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 232 · function

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(const FGraphActionListBuilderBase::ActionGroup & Other)
```

Передаёт управление Copy с аргументами Other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 232–235

```
234 Вызывает Copy(Other)
```

<a id="sym-1326189"></a>

## FGraphActionListBuilderBase::ActionGroup::operator =

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 237 · function

```
FGraphActionListBuilderBase::ActionGroup & FGraphActionListBuilderBase::ActionGroup::operator =(const FGraphActionListBuilderBase::ActionGroup & Other)
```

Границы Ctags · строки 237–244

```
239 Если (&Other != this)
241   Вызывает Copy(Other)
243 Возвращает *this
```

<a id="sym-1326190"></a>

## FGraphActionListBuilderBase::ActionGroup::~ActionGroup

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 246 · function

```
FGraphActionListBuilderBase::ActionGroup::~ActionGroup()
```

Границы Ctags · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-1326191"></a>

## FGraphActionListBuilderBase::ActionGroup::GetCategoryChain

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 250 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetCategoryChain() const
```

Границы Ctags · строки 250–258

```
252 Ветка препроцессора — #if WITH_EDITOR
253   Возвращает CategoryChain
254   Ветка препроцессора — #else
255     Объявляет — static TArray<FString> Dummy;
256     Возвращает Dummy
```

<a id="sym-1326192"></a>

## FGraphActionListBuilderBase::ActionGroup::PerformAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 260 · function

```
void FGraphActionListBuilderBase::ActionGroup::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const UE::Slate::FDeprecateVector2DParameter & Location)
```

Границы Ctags · строки 260–270

```
262 Цикл — for ( int32 ActionIndex = 0; ActionIndex < Actions.Num(); ActionIndex++ )
264   Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = Actions[ActionIndex];
265   Если ( CurrentAction.IsValid() )
267     Вызывает CurrentAction->PerformAction( ParentGraph, FromPins, Location )
```

<a id="sym-1326193"></a>

## FGraphActionListBuilderBase::ActionGroup::Move

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 272 · function

```
void FGraphActionListBuilderBase::ActionGroup::Move(FGraphActionListBuilderBase::ActionGroup & Other)
```

Границы Ctags · строки 272–277

```
274 Записывает в Actions значение MoveTemp(Other.Actions)
275 Записывает в RootCategory значение MoveTemp(Other.RootCategory)
276 Записывает в CategoryChain значение MoveTemp(Other.CategoryChain)
```

<a id="sym-1326194"></a>

## FGraphActionListBuilderBase::ActionGroup::Copy

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 279 · function

```
void FGraphActionListBuilderBase::ActionGroup::Copy(const ActionGroup & Other)
```

Границы Ctags · строки 279–284

```
281 Записывает в Actions значение Other.Actions
282 Записывает в RootCategory значение Other.RootCategory
283 Записывает в CategoryChain значение Other.CategoryChain
```

<a id="sym-1326195"></a>

## FGraphActionListBuilderBase::ActionGroup::InitCategoryChain

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 286 · function

```
void FGraphActionListBuilderBase::ActionGroup::InitCategoryChain()
```

Границы Ctags · строки 286–306

```
288 Ветка препроцессора — #if WITH_EDITOR
289   Объявляет — const FStringView CategoryDelim = FStringView(TEXT("|"));
290   Объявляет — const UE::String::EParseTokensOptions ParseOptions = UE::String::EParseTokensOptions::IgnoreCase | UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim;
294   Вызывает UE::String::ParseTokens(FStringView(FEditorCategoryUtils::GetCategoryDisplayString(RootCategory)), CategoryDelim, [&CategoryChain = CategoryChain](FStringView Token) { CategoryChain.Emplace(Token); }, ParseOptions)
298   Если (Actions.Num() > 0)
300     Объявляет — FString SubCategory = FEditorCategoryUtils::GetCategoryDisplayString(Actions[0]->GetCategory().ToString());
301     Вызывает UE::String::ParseTokens(FStringView(SubCategory), CategoryDelim, [&CategoryChain = CategoryChain](FStringView Token) { CategoryChain.Emplace(Token); }, ParseOptions)
```

<a id="sym-1326196"></a>

## FGraphActionListBuilderBase::ActionGroup::InitCategoryChain::__anon09701fae0202

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 295 · function

```
FGraphActionListBuilderBase::ActionGroup::InitCategoryChain::__anon09701fae0202(FStringView Token)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [&CategoryChain = CategoryChain]
295 Вызывает CategoryChain.Emplace(Token)
```

<a id="sym-1326197"></a>

## FGraphActionListBuilderBase::ActionGroup::InitCategoryChain::__anon09701fae0302

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 302 · function

```
FGraphActionListBuilderBase::ActionGroup::InitCategoryChain::__anon09701fae0302(FStringView Token)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [&CategoryChain = CategoryChain]
302 Вызывает CategoryChain.Emplace(Token)
```

<a id="sym-1326198"></a>

## ConcatCategories

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 313 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString ConcatCategories(FString RootCategory,FString const & SubCategory)
```

AST · строки 313–323

```
315 Объявляет — FString ConcatedCategory = MoveTemp(RootCategory);
316 Если (!SubCategory.IsEmpty() && !ConcatedCategory.IsEmpty())
318   Обновляет ConcatedCategory операцией += с TEXT("|")
320 Обновляет ConcatedCategory операцией += с SubCategory
322 Возвращает ConcatedCategory
```

<a id="sym-1326199"></a>

## FCategorizedGraphActionListBuilder::FCategorizedGraphActionListBuilder

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 325 · function

```
FCategorizedGraphActionListBuilder::FCategorizedGraphActionListBuilder(FString CategoryIn)
```

AST · строки 325–328

```
326 Инициализирует — : Category(MoveTemp(CategoryIn))
327 Пустое тело функции.
```

<a id="sym-1326200"></a>

## FCategorizedGraphActionListBuilder::AddAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 330 · function

```
void FCategorizedGraphActionListBuilder::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction)
```

AST · строки 330–337

```
333 Ветка препроцессора — #if WITH_EDITOR
334   Вызывает NewAction->CosmeticUpdateRootCategory(FText::FromString(Category))
336 Вызывает FGraphActionListBuilderBase::AddAction(NewAction)
```

<a id="sym-1326201"></a>

## FCategorizedGraphActionListBuilder::AddAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 339 · function

```
void FCategorizedGraphActionListBuilder::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction,FString const & CategoryIn)
```

AST · строки 339–345

```
341 Ветка препроцессора — #if WITH_EDITOR
342   Вызывает NewAction->CosmeticUpdateRootCategory(FText::FromString(ConcatCategories(Category, CategoryIn)))
344 Вызывает FGraphActionListBuilderBase::AddAction(NewAction)
```

<a id="sym-1326202"></a>

## FCategorizedGraphActionListBuilder::AddActionList

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 347 · function

```
void FCategorizedGraphActionListBuilder::AddActionList(TArray<TSharedPtr<FEdGraphSchemaAction>> const & NewActions,FString const & CategoryIn)
```

AST с фрагментами · строки 347–352

```
349 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphActionListBuilderBase::AddActionList(NewActions, ConcatCategories(Category, CategoryIn));
351 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1326203"></a>

## FGraphContextMenuBuilder::FGraphContextMenuBuilder

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 357 · function

```
FGraphContextMenuBuilder::FGraphContextMenuBuilder(const UEdGraph * InGraph)
```

AST · строки 357–361

```
358 Инициализирует — : CurrentGraph(InGraph)
360 Записывает в OwnerOfTemporaries значение NewObject<UEdGraph>((UObject*)GetTransientPackage())
```

<a id="sym-1326204"></a>

## FEdGraphSchemaAction_NewNode::CreateNode

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 372 · function

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::CreateNode(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,class UEdGraphNode * InNodeTemplate)
```

AST · строки 372–410

```
375 Объявляет — UEdGraphNode* ResultNode = nullptr;
377 Ветка препроцессора — #if WITH_EDITOR
378   Записывает в ResultNode значение DuplicateObject<UEdGraphNode>(InNodeTemplate, ParentGraph)
379   Вызывает ResultNode->SetFlags(RF_Transactional)
381   Вызывает ParentGraph->AddNode(ResultNode, true)
383   Вызывает ResultNode->CreateNewGuid()
384   Вызывает ResultNode->PostPlacedNewNode()
385   Вызывает ResultNode->AllocateDefaultPins()
386   Вызывает ResultNode->AutowireNewNode(FromPin)
390   Объявляет — int32 XLocation = Location.X;
391   Если (FromPin && FromPin->Direction == EGPD_Input)
393     Объявляет — UEdGraphNode* PinNode = FromPin->GetOwningNode();
394     Объявляет — const float XDelta = FMath::Abs(PinNode->NodePosX - Location.X);
396     Если (XDelta < NodeDistance)
400       Записывает в XLocation значение PinNode->NodePosX - NodeDistance
404   Записывает в ResultNode->NodePosX значение XLocation
405   Записывает в ResultNode->NodePosY значение Location.Y
406   Вызывает ResultNode->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
409 Возвращает ResultNode
```

<a id="sym-1326205"></a>

## FEdGraphSchemaAction_NewNode::PerformAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 412 · function

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 412–432

```
414 Объявляет — UEdGraphNode* ResultNode = nullptr;
416 Ветка препроцессора — #if WITH_EDITOR
418   Если (NodeTemplate != nullptr)
420     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
421     Вызывает ParentGraph->Modify()
422     Если (FromPin)
424       Вызывает FromPin->Modify()
427     Записывает в ResultNode значение CreateNode(ParentGraph, FromPin, Location, NodeTemplate)
431 Возвращает ResultNode
```

<a id="sym-1326206"></a>

## FEdGraphSchemaAction_NewNode::PerformAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 434 · function

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 434–456

```
436 Объявляет — UEdGraphNode* ResultNode = nullptr;
438 Ветка препроцессора — #if WITH_EDITOR
439   Если (FromPins.Num() > 0)
441     Записывает в ResultNode значение PerformAction(ParentGraph, FromPins[0], Location, bSelectNewNode)
444     Цикл — for (int32 Index = 1; Index < FromPins.Num(); ++Index)
446       Вызывает ResultNode->AutowireNewNode(FromPins[Index])
449   Иначе
451     Записывает в ResultNode значение PerformAction(ParentGraph, nullptr, Location, bSelectNewNode)
455 Возвращает ResultNode
```

<a id="sym-1326207"></a>

## FEdGraphSchemaAction_NewNode::AddReferencedObjects

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 458 · function

```
void FEdGraphSchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 458–464

```
460 Вызывает FEdGraphSchemaAction::AddReferencedObjects( Collector )
463 Вызывает Collector.AddReferencedObject( NodeTemplate )
```

<a id="sym-1326208"></a>

## UEdGraphSchema::UEdGraphSchema

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 469 · function

```
UEdGraphSchema::UEdGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 469–472

```
470 Инициализирует — : Super(ObjectInitializer)
471 Пустое тело функции.
```

<a id="sym-1326209"></a>

## UEdGraphSchema::TryCreateConnection

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 474 · function

```
bool UEdGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 474–527

```
476 Объявляет — const FPinConnectionResponse Response = CanCreateConnection(PinA, PinB);
477 Объявляет — bool bModified = false;
479 Выбор ветви — switch (Response.Response)
481   Ветка CONNECT_RESPONSE_MAKE
482     Вызывает PinA->MakeLinkTo(PinB)
483     Записывает в bModified значение true
484     Выходит из ближайшего цикла или switch — break;
486   Ветка CONNECT_RESPONSE_BREAK_OTHERS_A
487     Вызывает PinA->BreakAllPinLinks(true)
488     Вызывает PinA->MakeLinkTo(PinB)
489     Записывает в bModified значение true
490     Выходит из ближайшего цикла или switch — break;
492   Ветка CONNECT_RESPONSE_BREAK_OTHERS_B
493     Вызывает PinB->BreakAllPinLinks(true)
494     Вызывает PinA->MakeLinkTo(PinB)
495     Записывает в bModified значение true
496     Выходит из ближайшего цикла или switch — break;
498   Ветка CONNECT_RESPONSE_BREAK_OTHERS_AB
499     Вызывает PinA->BreakAllPinLinks(true)
500     Вызывает PinB->BreakAllPinLinks(true)
501     Вызывает PinA->MakeLinkTo(PinB)
502     Записывает в bModified значение true
503     Выходит из ближайшего цикла или switch — break;
505   Ветка CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE
506     Записывает в bModified значение CreateAutomaticConversionNodeAndConnections(PinA, PinB)
507     Выходит из ближайшего цикла или switch — break;
509   Ветка CONNECT_RESPONSE_MAKE_WITH_PROMOTION
510     Записывает в bModified значение CreatePromotedConnection(PinA, PinB)
511     Выходит из ближайшего цикла или switch — break;
513   Ветка CONNECT_RESPONSE_DISALLOW
514   Ветка default
515     Выходит из ближайшего цикла или switch — break;
518 Ветка препроцессора — #if WITH_EDITOR
519   Если (bModified)
521     Вызывает PinA->GetOwningNode()->PinConnectionListChanged(PinA)
522     Вызывает PinB->GetOwningNode()->PinConnectionListChanged(PinB)
526 Возвращает bModified
```

<a id="sym-1326210"></a>

## UEdGraphSchema::IsConnectionRelinkingAllowed

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 529 · function

```
bool UEdGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 529–532

```
531 Возвращает false
```

<a id="sym-1326211"></a>

## UEdGraphSchema::CanRelinkConnectionToPin

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 534 · function

```
const FPinConnectionResponse UEdGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * OldSourcePin,const UEdGraphPin * TargetPinCandidate) const
```

AST · строки 534–537

```
536 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Not implemented by this schema"))
```

<a id="sym-1326212"></a>

## UEdGraphSchema::TryRelinkConnectionTarget

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 539 · function

```
bool UEdGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,UEdGraphPin * NewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-1326213"></a>

## UEdGraphSchema::CreateAutomaticConversionNodeAndConnections

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 544 · function

```
bool UEdGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–547

```
546 Возвращает false
```

<a id="sym-1326214"></a>

## UEdGraphSchema::CreatePromotedConnection

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 549 · function

```
bool UEdGraphSchema::CreatePromotedConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–552

```
551 Возвращает false
```

<a id="sym-1326215"></a>

## UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnections

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 555 · function

```
bool UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnections() const
```

Возвращает результат ShouldShowPanelContextMenuForIncompatibleConnectionsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает ShouldShowPanelContextMenuForIncompatibleConnectionsImpl()
```

<a id="sym-1326216"></a>

## UEdGraphSchema::TrySetDefaultValue

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 561 · function

```
void UEdGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified) const
```

AST · строки 561–570

```
563 Записывает в Pin.DefaultValue значение NewDefaultValue
565 Ветка препроцессора — #if WITH_EDITOR
566   Объявляет — UEdGraphNode* Node = Pin.GetOwningNode();
567   Вызывает check(Node)
568   Вызывает Node->PinDefaultValueChanged(&Pin)
```

<a id="sym-1326217"></a>

## UEdGraphSchema::TrySetDefaultObject

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 572 · function

```
void UEdGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bMarkAsModified) const
```

AST · строки 572–581

```
574 Записывает в Pin.DefaultObject значение NewDefaultObject
576 Ветка препроцессора — #if WITH_EDITOR
577   Объявляет — UEdGraphNode* Node = Pin.GetOwningNode();
578   Вызывает check(Node)
579   Вызывает Node->PinDefaultValueChanged(&Pin)
```

<a id="sym-1326218"></a>

## UEdGraphSchema::TrySetDefaultText

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 583 · function

```
void UEdGraphSchema::TrySetDefaultText(UEdGraphPin & InPin,const FText & InNewDefaultText,bool bMarkAsModified) const
```

AST · строки 583–592

```
585 Записывает в InPin.DefaultTextValue значение InNewDefaultText
587 Ветка препроцессора — #if WITH_EDITOR
588   Объявляет — UEdGraphNode* Node = InPin.GetOwningNode();
589   Вызывает check(Node)
590   Вызывает Node->PinDefaultValueChanged(&InPin)
```

<a id="sym-1326219"></a>

## UEdGraphSchema::DoesDefaultValueMatch

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 594 · function

```
bool UEdGraphSchema::DoesDefaultValueMatch(const UEdGraphPin & InPin,const FString & InValue) const
```

AST · строки 594–612

```
596 Если (InValue.IsEmpty())
598   Возвращает InPin.IsDefaultAsStringEmpty()
603 Объявляет — FText ValueAsText;
604 Если (!InPin.DefaultTextValue.IsEmpty() && FTextStringHelper::ReadFromBuffer(*InValue, ValueAsText))
606   Возвращает FTextProperty::Identical_Implementation(ValueAsText, InPin.DefaultTextValue, 0)
608 Иначе
610   Возвращает InPin.GetDefaultAsString().Equals(InValue, ESearchCase::IgnoreCase)
```

<a id="sym-1326220"></a>

## UEdGraphSchema::DoesDefaultValueMatchAutogenerated

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 614 · function

```
bool UEdGraphSchema::DoesDefaultValueMatchAutogenerated(const UEdGraphPin & InPin) const
```

Возвращает результат UEdGraphSchema::DoesDefaultValueMatch с аргументами InPin, InPin.AutogeneratedDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–619

```
618 Возвращает UEdGraphSchema::DoesDefaultValueMatch(InPin, InPin.AutogeneratedDefaultValue)
```

<a id="sym-1326221"></a>

## UEdGraphSchema::BreakNodeLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 621 · function

```
void UEdGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 621–657

```
623 Ветка препроцессора — #if WITH_EDITOR
624   Объявляет — TSet<UEdGraphNode*> NodeList;
625   Вызывает NodeList.Add(&TargetNode)
628   Цикл — for (TArray<UEdGraphPin*>::TIterator PinIt(TargetNode.Pins); PinIt; ++PinIt)
630     Объявляет — UEdGraphPin* TargetPin = *PinIt;
631     Если (TargetPin != nullptr && TargetPin->SubPins.Num() == 0)
634       Перебор — for (UEdGraphPin*& OtherPin : TargetPin->LinkedTo)
636         Если (OtherPin)
638           Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNode();
639           Если (OtherNode)
641             Вызывает NodeList.Add(OtherNode)
646       Вызывает BreakPinLinks(*TargetPin, false)
651   Цикл — for (auto It = NodeList.CreateConstIterator(); It; ++It)
653     Объявляет — UEdGraphNode* Node = (*It);
654     Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-1326222"></a>

## UEdGraphSchema::SetNodeMetaData

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 659 · function

```
bool UEdGraphSchema::SetNodeMetaData(UEdGraphNode * Node,FName const & KeyValue)
```

AST · строки 659–670

```
661 Ветка препроцессора — #if WITH_METADATA
662   Если (UPackage* Package = Node->GetOutermost())
664     Объявляет — FMetaData& MetaData = Package->GetMetaData();
665     Вызывает MetaData.SetValue(Node, KeyValue, TEXT("true"))
666     Возвращает true
669 Возвращает false
```

<a id="sym-1326223"></a>

## UEdGraphSchema::BreakPinLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 672 · function

```
void UEdGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 672–712

```
674 Ветка препроцессора — #if WITH_EDITOR
676   Объявляет — TArray<class UEdGraphPin*> OldLinkedTo(TargetPin.LinkedTo);
679 Вызывает TargetPin.BreakAllPinLinks()
681 Ветка препроцессора — #if WITH_EDITOR
682   Объявляет — UEdGraphNode* OwningNode = TargetPin.GetOwningNode();
683   Объявляет — TSet<UEdGraphNode*> NodeList;
686   Если (OwningNode != nullptr)
688     Вызывает OwningNode->PinConnectionListChanged(&TargetPin)
689     Вызывает NodeList.Add(OwningNode)
693   Перебор — for (UEdGraphPin* OtherPin : OldLinkedTo)
695     Если (UEdGraphNode* OtherNode = OtherPin->GetOwningNode())
697       Вызывает OtherNode->PinConnectionListChanged(OtherPin)
698       Вызывает NodeList.Add(OtherNode)
702   Если (bSendsNodeNotification)
705     Перебор — for (UEdGraphNode* Node : NodeList)
707       Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-1326224"></a>

## UEdGraphSchema::BreakSinglePinLink

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 714 · function

```
void UEdGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 714–729

```
716 Вызывает SourcePin->BreakLinkTo(TargetPin)
718 Ветка препроцессора — #if WITH_EDITOR
720   Объявляет — UEdGraphNode* TargetNode = TargetPin->GetOwningNode();
721   Объявляет — UEdGraphNode* SourceNode = SourcePin->GetOwningNode();
723   Вызывает TargetNode->PinConnectionListChanged(TargetPin)
724   Вызывает SourceNode->PinConnectionListChanged(SourcePin)
726   Вызывает TargetNode->NodeConnectionListChanged()
727   Вызывает SourceNode->NodeConnectionListChanged()
```

<a id="sym-1326225"></a>

## UEdGraphSchema::MovePinLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 731 · function

```
FPinConnectionResponse UEdGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

AST с фрагментами · строки 731–788

```
733 Ветка препроцессора — #if WITH_EDITOR
734   Вызывает ensureMsgf(bIsIntermediateMove || !MoveToPin.GetOwningNode()->GetGraph()->HasAnyFlags(RF_Transient), TEXT("When moving to an Intermediate pin, use FKismetCompilerContext::MovePinLinksToIntermediate() instead of UEdGraphSchema::MovePinLinks()"))
738 Объявляет — FPinConnectionResponse FinalResponse = FPinConnectionResponse(CONNECT_RESPONSE_MAKE, FText());
740 Объявляет — TArray<UEdGraphPin*> CurrentLinks = MoveFromPin.LinkedTo;
742 Вызывает MoveFromPin.BreakAllPinLinks(false)
744 Цикл — for (int32 i=0; i<CurrentLinks.Num(); i++)
746   Объявляет — UEdGraphPin* NewLink = CurrentLinks[i];
747   Ветка препроцессора — #if WITH_EDITORONLY_DATA
749     Если (!NewLink->bOrphanedPin)
749       Операция — 
752   Объявляет — FPinConnectionResponse Response = CanCreateConnection(&MoveToPin, NewLink);
753   Объявляет — const bool bCanConnect = Response.CanSafeConnect() || (Response.Response == CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE);
755   Ветка препроцессора — #if WITH_EDITOR
756     Если (!bCanConnect && bNotifyLinkedNodes)
759       Если (UEdGraphNode* LinkedToNode = NewLink->GetOwningNodeUnchecked())
761         Вызывает LinkedToNode->PinConnectionListChanged(NewLink)
762         Записывает в Response значение CanCreateConnection(&MoveToPin, NewLink)
766   Если (bCanConnect)
768     Если (Response.Response == CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE)
770       Вызывает CreateAutomaticConversionNodeAndConnections(&MoveToPin, NewLink)
772     Иначе
774       Вызывает MoveToPin.MakeLinkTo(NewLink)
777   Иначе
779     Записывает в FinalResponse значение Response
784 Записывает в MoveToPin.DefaultValue значение MoveFromPin.DefaultValue
785 Записывает в MoveToPin.DefaultObject значение MoveFromPin.DefaultObject
786 Записывает в MoveToPin.DefaultTextValue значение MoveFromPin.DefaultTextValue
787 Возвращает FinalResponse
```

<a id="sym-1326226"></a>

## UEdGraphSchema::CopyPinLinks

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 790 · function

```
FPinConnectionResponse UEdGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy) const
```

AST с фрагментами · строки 790–822

```
792 Ветка препроцессора — #if WITH_EDITOR
793   Вызывает ensureMsgf(bIsIntermediateCopy || !CopyToPin.GetOwningNode()->GetGraph()->HasAnyFlags(RF_Transient), TEXT("When copying to an Intermediate pin, use FKismetCompilerContext::CopyPinLinksToIntermediate() instead of UEdGraphSchema::CopyPinLinks()"))
797 Объявляет — FPinConnectionResponse FinalResponse = FPinConnectionResponse(CONNECT_RESPONSE_MAKE, FText());
798 Цикл — for (int32 i=0; i<CopyFromPin.LinkedTo.Num(); i++)
800   Объявляет — UEdGraphPin* NewLink = CopyFromPin.LinkedTo[i];
801   Объявляет — FPinConnectionResponse Response = CanCreateConnection(&CopyToPin, NewLink);
802   Ветка препроцессора — #if WITH_EDITORONLY_DATA
804     Если (!NewLink->bOrphanedPin)
804       Операция — 
807   Если (Response.CanSafeConnect())
809     Вызывает CopyToPin.MakeLinkTo(NewLink)
811   Иначе
813     Записывает в FinalResponse значение Response
818 Записывает в CopyToPin.DefaultValue значение CopyFromPin.DefaultValue
819 Записывает в CopyToPin.DefaultObject значение CopyFromPin.DefaultObject
820 Записывает в CopyToPin.DefaultTextValue значение CopyFromPin.DefaultTextValue
821 Возвращает FinalResponse
```

<a id="sym-1326227"></a>

## UEdGraphSchema::GetPinDisplayName

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 825 · function

```
FText UEdGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 825–853

```
827 Объявляет — FText ResultPinName;
828 Вызывает check(Pin != nullptr)
829 Если (Pin->PinFriendlyName.IsEmpty())
832   Если (Pin->PinName.IsNone())
834     Возвращает FText::GetEmpty()
836   Иначе
838     Записывает в ResultPinName значение FText::FromName(Pin->PinName)
841 Иначе
843   Записывает в ResultPinName значение Pin->PinFriendlyName
845   Объявляет — bool bShouldUseLocalizedNodeAndPinNames = false;
846   Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), bShouldUseLocalizedNodeAndPinNames, GEditorSettingsIni)
847   Если (!bShouldUseLocalizedNodeAndPinNames)
849     Записывает в ResultPinName значение FText::FromString(ResultPinName.BuildSourceString())
852 Возвращает ResultPinName
```

<a id="sym-1326228"></a>

## UEdGraphSchema::GetActionFilteredWeight

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 855 · function

```
float UEdGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

AST · строки 855–953

```
858 Объявляет — int32 TotalWeight = 0;
863 Объявляет — const FString& SearchText = InCurrentAction.GetFullSearchText();
866 Объявляет — TArray<FGraphSchemaSearchTextWeightInfo> WeightedArrayList;
867 Объявляет — FGraphSchemaSearchWeightModifiers WeightModifiers = GetSearchWeightModifiers();
868 Объявляет — FGraphSchemaSearchTextDebugInfo DebugInfo;
869 Объявляет — int32 NonLocalizedFirstIndex = CollectSearchTextWeightInfo(InCurrentAction, WeightModifiers, WeightedArrayList, &DebugInfo);
872 Объявляет — const FString* EachTerm = nullptr;
873 Объявляет — const FString* EachTermSanitized = nullptr;
874 Цикл — for (int32 FilterIndex = 0; FilterIndex < InFilterTerms.Num(); ++FilterIndex)
876   Записывает в EachTerm значение &InFilterTerms[FilterIndex]
877   Записывает в EachTermSanitized значение &InSanitizedFilterTerms[FilterIndex]
878   Если (SearchText.Contains(*EachTerm, ESearchCase::CaseSensitive))
880     Обновляет TotalWeight операцией += с 2
882   Иначе
882     Если (SearchText.Contains(*EachTermSanitized, ESearchCase::CaseSensitive))
884       Операция — TotalWeight++
887   Цикл — for (int32 iFindCount = 0; iFindCount < WeightedArrayList.Num(); iFindCount++)
889     Объявляет — int32 WeightPerList = 0;
890     Объявляет — const TArray<FString>& KeywordArray = *WeightedArrayList[iFindCount].Array;
891     Объявляет — int32 EachWeight = WeightedArrayList[iFindCount].WeightModifier;
892     Объявляет — int32 WholeMatchCount = 0;
893     Объявляет — int32 WholeMatchMultiplier = (iFindCount < NonLocalizedFirstIndex) ? WeightModifiers.WholeMatchLocalizedWeightMultiplier : WeightModifiers.WholeMatchWeightMultiplier;
895     Цикл — for (int32 iEachWord = 0; iEachWord < KeywordArray.Num(); iEachWord++)
898       Если (KeywordArray[iEachWord].StartsWith(*EachTerm, ESearchCase::CaseSensitive))
900         Если (iEachWord == 0)
902           Обновляет WeightPerList операцией += с EachWeight * WholeMatchMultiplier
904         Иначе
906           Обновляет WeightPerList операцией += с EachWeight
908         Операция — WholeMatchCount++
910       Иначе
910         Если (KeywordArray[iEachWord].Contains(*EachTerm, ESearchCase::CaseSensitive))
912           Обновляет WeightPerList операцией += с EachWeight
914       Если (KeywordArray[iEachWord].StartsWith(*EachTermSanitized, ESearchCase::CaseSensitive))
916         Если (iEachWord == 0)
918           Обновляет WeightPerList операцией += с EachWeight * WholeMatchMultiplier
920         Иначе
922           Обновляет WeightPerList операцией += с EachWeight
924         Операция — WholeMatchCount++
926       Иначе
926         Если (KeywordArray[iEachWord].Contains(*EachTermSanitized, ESearchCase::CaseSensitive))
928           Обновляет WeightPerList операцией += с EachWeight / 2
933     Если (WholeMatchCount != 0)
935       Объявляет — int32 PercentAdjust = (100 / KeywordArray.Num()) * WholeMatchCount;
936       Объявляет — int32 PercentAdjustedWeight = WeightPerList * PercentAdjust;
937       Обновляет DebugInfo.PercentMatch операцией += с (float)KeywordArray.Num() / (float)WholeMatchCount
938       Обновляет DebugInfo.PercentMatchWeight операцией += с (PercentAdjustedWeight - WeightPerList)
939       Записывает в WeightPerList значение PercentAdjustedWeight
942     Если (WeightedArrayList[iFindCount].DebugWeight)
944       Обновляет *WeightedArrayList[iFindCount].DebugWeight операцией += с WeightPerList
946     Обновляет TotalWeight операцией += с WeightPerList
950 Вызывает PrintSearchTextDebugInfo(InFilterTerms, InCurrentAction, &DebugInfo)
951 Возвращает TotalWeight
```

<a id="sym-1326229"></a>

## UEdGraphSchema::GetActionFilteredWeight

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 956 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UEdGraphSchema::GetActionFilteredWeight(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

AST · строки 956–965

```
958 Объявляет — int32 TotalWeight = 0;
959 Объявляет — int32 Action = 0;
960 Если (InCurrentAction.Actions[Action].IsValid() == true)
962   Возвращает GetActionFilteredWeight(*InCurrentAction.Actions[Action], InFilterTerms, InSanitizedFilterTerms, DraggedFromPins)
964 Возвращает TotalWeight
```

<a id="sym-1326230"></a>

## UEdGraphSchema::CollectSearchTextWeightInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 968 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 UEdGraphSchema::CollectSearchTextWeightInfo(const FEdGraphSchemaAction & InCurrentAction,const FGraphSchemaSearchWeightModifiers & InWeightModifiers,TArray<FGraphSchemaSearchTextWeightInfo> & OutWeightedArrayList,FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

AST · строки 968–996

```
972 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetLocalizedSearchKeywordsArray(), InWeightModifiers.KeywordWeight, InDebugInfo ? &InDebugInfo->KeywordWeight : nullptr))
975 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetLocalizedMenuDescriptionArray(), InWeightModifiers.DescriptionWeight, InDebugInfo ? &InDebugInfo->DescriptionWeight : nullptr))
978 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetLocalizedSearchTitleArray(), InWeightModifiers.NodeTitleWeight, InDebugInfo ? &InDebugInfo->NodeTitleWeight : nullptr))
981 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetLocalizedSearchCategoryArray(), InWeightModifiers.CategoryWeight, InDebugInfo ? &InDebugInfo->CategoryWeight : nullptr))
984 Объявляет — int32 NonLocalizedFirstIndex = OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetSearchKeywordsArray(), InWeightModifiers.KeywordWeight, InDebugInfo ? &InDebugInfo->KeywordWeight : nullptr));
987 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetMenuDescriptionArray(), InWeightModifiers.DescriptionWeight, InDebugInfo ? &InDebugInfo->DescriptionWeight : nullptr))
990 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetSearchTitleArray(), InWeightModifiers.NodeTitleWeight, InDebugInfo ? &InDebugInfo->NodeTitleWeight : nullptr))
993 Вызывает OutWeightedArrayList.Add(FGraphSchemaSearchTextWeightInfo(&InCurrentAction.GetSearchCategoryArray(), InWeightModifiers.CategoryWeight, InDebugInfo ? &InDebugInfo->CategoryWeight : nullptr))
995 Возвращает NonLocalizedFirstIndex
```

<a id="sym-1326231"></a>

## UEdGraphSchema::CollectSearchTextWeightInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 999 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 UEdGraphSchema::CollectSearchTextWeightInfo(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const FGraphSchemaSearchWeightModifiers & InWeightModifiers,TArray<FGraphSchemaSearchTextWeightInfo> & OutWeightedArrayList,FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

Возвращает результат CollectSearchTextWeightInfo с аргументами *InCurrentAction.Actions[0], InWeightModifiers, OutWeightedArrayList, InDebugInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1003

```
1002 Возвращает CollectSearchTextWeightInfo(*InCurrentAction.Actions[0], InWeightModifiers, OutWeightedArrayList, InDebugInfo)
```

<a id="sym-1326232"></a>

## UEdGraphSchema::GetSearchWeightModifiers

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1067 · function

```
FGraphSchemaSearchWeightModifiers UEdGraphSchema::GetSearchWeightModifiers() const
```

AST · строки 1067–1078

```
1069 Объявляет — FGraphSchemaSearchWeightModifiers Modifiers;
1070 Записывает в Modifiers.NodeTitleWeight значение ContextMenuConsoleVariables::NodeTitleWeight
1071 Записывает в Modifiers.KeywordWeight значение ContextMenuConsoleVariables::KeywordWeight
1072 Записывает в Modifiers.DescriptionWeight значение ContextMenuConsoleVariables::DescriptionWeight
1073 Записывает в Modifiers.CategoryWeight значение ContextMenuConsoleVariables::DescriptionWeight
1074 Записывает в Modifiers.WholeMatchLocalizedWeightMultiplier значение ContextMenuConsoleVariables::WholeMatchLocalizedWeightMultiplier
1075 Записывает в Modifiers.WholeMatchWeightMultiplier значение ContextMenuConsoleVariables::WholeMatchWeightMultiplier
1076 Записывает в Modifiers.PercentageMatchWeightMultiplier значение ContextMenuConsoleVariables::PercentageMatchWeightMultiplier
1077 Возвращает Modifiers
```

<a id="sym-1326233"></a>

## UEdGraphSchema::PrintSearchTextDebugInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1081 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEdGraphSchema::PrintSearchTextDebugInfo(const TArray<FString> & InFilterTerms,const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

AST · строки 1081–1087

```
1083 Если (InCurrentAction.Actions.Num() > 0)
1085   Вызывает PrintSearchTextDebugInfo(InFilterTerms, *InCurrentAction.Actions[0], InDebugInfo)
```

<a id="sym-1326234"></a>

## UEdGraphSchema::PrintSearchTextDebugInfo

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1090 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEdGraphSchema::PrintSearchTextDebugInfo(const TArray<FString> & InFilterTerms,const FEdGraphSchemaAction & InCurrentAction,const FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

AST · строки 1090–1096

```
1092 Если (ContextMenuConsoleVariables::bPrintDebugInfo && InDebugInfo)
1094   Вызывает InDebugInfo->Print(InFilterTerms, InCurrentAction)
```

<a id="sym-1326235"></a>

## FGraphSchemaSearchTextDebugInfo::Print

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1098 · function

```
void FGraphSchemaSearchTextDebugInfo::Print(const TArray<FString> & SearchForKeywords,const FEdGraphSchemaAction & Action) const
```

AST с фрагментами · строки 1098–1125

```
1100 Объявляет — auto CombineStrings = [](const TArray<FString>& Strings) -> FString { FString Output; for (int32 i = 0; i < Strings.Num(); ++i) { Output += Strings[i]; Output += i > 0 ? TEXT(" ") : TEXT(""); } return Output; };
1111 Объявляет — FString SearchText = CombineStrings(SearchForKeywords);
1112 Объявляет — FString LocalizedTitle = CombineStrings(Action.GetLocalizedSearchTitleArray());
1113 Объявляет — FString LocalizedKeywords = CombineStrings(Action.GetLocalizedSearchKeywordsArray());
1114 Объявляет — FString LocalizedDescription = CombineStrings(Action.GetLocalizedMenuDescriptionArray());
1115 Объявляет — FString LocalizedCategory = CombineStrings(Action.GetLocalizedSearchCategoryArray());
1116 Объявляет — FString Title = CombineStrings(Action.GetSearchTitleArray());
1117 Объявляет — FString Keywords = CombineStrings(Action.GetSearchKeywordsArray());
1118 Объявляет — FString Description = CombineStrings(Action.GetMenuDescriptionArray());
1119 Объявляет — FString Category = CombineStrings(Action.GetSearchCategoryArray());
1121 Вызывает UE_LOG(LogTemp, Log, TEXT("Searching for \"%s\" in [LocTitle:\"%s\" LocKeywords:\"%s\" LocDescription:\"%s\" LocCategory:\"%s\" Title:\"%s\" Keywords:\"%s\" Description:\"%s\" Category:\"%s\"] \
TotalWeight: %.2f | NodeTitleWeight: %.2f | KeywordWeight: %.2f | CategoryWeight: %.2f | PercentMatchWeight: %.2f | ShorterMatchWeight: %.2f"), *SearchText, *LocalizedTitle, *LocalizedKeywords, *LocalizedDescription, *LocalizedCategory, *Title, *Keywords, *Description, *Category, TotalWeight, NodeTitleWeight, KeywordWeight, CategoryWeight, PercentMatchWeight, ShorterMatchWeight)
```

<a id="sym-1326236"></a>

## FGraphSchemaSearchTextDebugInfo::Print::__anon09701fae0502

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1101 · function

```
FString FGraphSchemaSearchTextDebugInfo::Print::__anon09701fae0502(const TArray<FString>& Strings)
```

Лямбда AST · строки 1101–1109

```
1100 Захват лямбды — []
1102 Объявляет — FString Output;
1103 Цикл — for (int32 i = 0; i < Strings.Num(); ++i)
1105   Обновляет Output операцией += с Strings[i]
1106   Обновляет Output операцией += с i > 0 ? TEXT(" ") : TEXT("")
1108 Возвращает Output
```

<a id="sym-1326237"></a>

## FGraphSchemaSearchTextDebugInfo::Print

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1128 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGraphSchemaSearchTextDebugInfo::Print(const TArray<FString> & SearchForKeywords,const FGraphActionListBuilderBase::ActionGroup & Action) const
```

Возвращает результат Print с аргументами SearchForKeywords, *Action.Actions[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает Print(SearchForKeywords, *Action.Actions[0])
```

<a id="sym-1326238"></a>

## UEdGraphSchema::ConstructBasicPinTooltip

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1135 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEdGraphSchema::ConstructBasicPinTooltip(UEdGraphPin const & Pin,FText const & PinDescription,FString & TooltipOut) const
```

AST · строки 1135–1138

```
1137 Записывает в TooltipOut значение PinDescription.ToString()
```

<a id="sym-1326239"></a>

## UEdGraphSchema::GetGraphContextActions

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1140 · function

```
void UEdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 1140–1158

```
1142 Ветка препроцессора — #if WITH_EDITOR
1144   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
1146     Объявляет — UClass* Class = *ClassIt;
1147     Если (Class->IsChildOf(UEdGraphNode::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
1149       Объявляет — const UEdGraphNode* ClassCDO = Class->GetDefaultObject<UEdGraphNode>();
1151       Если (ClassCDO->CanCreateUnderSpecifiedSchema(this))
1153         Вызывает ClassCDO->GetMenuEntries(ContextMenuBuilder)
```

<a id="sym-1326240"></a>

## UEdGraphSchema::ReconstructNode

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1160 · function

```
void UEdGraphSchema::ReconstructNode(UEdGraphNode & TargetNode,bool bIsBatchRequest) const
```

AST · строки 1160–1165

```
1162 Ветка препроцессора — #if WITH_EDITOR
1163   Вызывает TargetNode.ReconstructNode()
```

<a id="sym-1326241"></a>

## UEdGraphSchema::SetNodePosition

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1167 · function

```
void UEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2D & Position) const
```

AST · строки 1167–1173

```
1169 Вызывает check(Node)
1170 Вызывает Node->Modify()
1171 Записывает в Node->NodePosX значение Position.X
1172 Записывает в Node->NodePosY значение Position.Y
```

<a id="sym-1326242"></a>

## UEdGraphSchema::SetNodePosition

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1175 · function

```
void UEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2f & Position) const
```

AST с фрагментами · строки 1175–1180

```
1177 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetNodePosition(Node, FVector2D(Position));
1179 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1326243"></a>

## UEdGraphSchema::BeginGraphDragAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1182 · function

```
FReply UEdGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает FReply::Unhandled()
```

<a id="sym-1326244"></a>

## UEdGraphSchema::BeginGraphDragAction

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1187 · function

```
FReply UEdGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction,const FPointerEvent & MouseEvent) const
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1190

```
1189 Возвращает FReply::Unhandled()
```

<a id="sym-1326245"></a>

## UEdGraphSchema::GetGraphDisplayInformation

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1192 · function

```
void UEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 1192–1196

```
1194 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
1195 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
```

<a id="sym-1326246"></a>

## UEdGraphSchema::TrySetGraphCategory

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1198 · function

```
FReply UEdGraphSchema::TrySetGraphCategory(const UEdGraph * InGraph,const FText & InCategory) const
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает FReply::Unhandled()
```

<a id="sym-1326247"></a>

## UEdGraphSchema::GetNameValidator

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1204 · function

```
TSharedPtr<INameValidatorInterface> UEdGraphSchema::GetNameValidator(const UBlueprint * InBlueprintObj,const FName & InOriginalName,const UStruct * InValidationScope,const FName & InActionTypeId) const
```

AST · строки 1204–1207

```
1206 Возвращает MakeShareable(new FKismetNameValidator(InBlueprintObj, InOriginalName, InValidationScope))
```

<a id="sym-1326248"></a>

## UEdGraphSchema::GetContextMenuActions

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1210 · function

```
void UEdGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 1210–1215

```
1211 Пустое тело функции.
```

<a id="sym-1326249"></a>

## UEdGraphSchema::GetContextMenuName

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1217 · function

```
FName UEdGraphSchema::GetContextMenuName() const
```

AST · строки 1217–1220

```
1219 Возвращает GetContextMenuName(GetClass())
```

<a id="sym-1326250"></a>

## UEdGraphSchema::GetParentContextMenuName

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1222 · function

```
FName UEdGraphSchema::GetParentContextMenuName() const
```

AST · строки 1222–1234

```
1224 Ветка препроцессора — #if WITH_EDITOR
1225   Если (GetClass() != UEdGraphSchema::StaticClass())
1227     Если (UClass* SuperClass = GetClass()->GetSuperClass())
1229       Возвращает GetContextMenuName(SuperClass)
1233 Возвращает NAME_None
```

<a id="sym-1326251"></a>

## UEdGraphSchema::GetContextMenuName

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1236 · function

```
FName UEdGraphSchema::GetContextMenuName(UClass * InClass)
```

AST · строки 1236–1243

```
1238 Ветка препроцессора — #if WITH_EDITOR
1239   Возвращает FName(*(FString("GraphEditor.GraphContextMenu.") + InClass->GetName()))
1240   Ветка препроцессора — #else
1241     Возвращает NAME_None
```

<a id="sym-1326252"></a>

## UEdGraphSchema::IsCurrentPinDefaultValid

Source/Runtime/Engine/Private/EdGraph/EdGraphSchema.cpp, строка 1245 · function

```
FString UEdGraphSchema::IsCurrentPinDefaultValid(const UEdGraphPin * Pin) const
```

Возвращает результат IsPinDefaultValid с аргументами Pin, Pin->DefaultValue, Pin->DefaultObject, Pin->DefaultTextValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1245–1248

```
1247 Возвращает IsPinDefaultValid(Pin, Pin->DefaultValue, Pin->DefaultObject, Pin->DefaultTextValue)
```

<a id="sym-1326253"></a>

## UAssetImportData::UAssetImportData

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 20 · function

```
UAssetImportData::UAssetImportData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1326254"></a>

## UAssetImportData::ScriptedAddFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 26 · function

```
void UAssetImportData::ScriptedAddFilename(const FString & InPath,int32 Index,FString SourceFileLabel)
```

AST · строки 26–33

```
28 Вызывает Modify()
30 Вызывает AddFileName(InPath, Index, SourceFileLabel)
32 Вызывает PostEditChange()
```

<a id="sym-1326255"></a>

## FAssetImportInfo::ToJson

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 41 · function

```
FString FAssetImportInfo::ToJson() const
```

AST с фрагментами · строки 41–64

```
43 Объявляет — FString Json;
44 Вызывает Json.Reserve(1024)
45 Обновляет Json операцией += с TEXT("[")
47 Цикл — for (int32 Index = 0; Index < SourceFiles.Num(); ++Index)
49   Обновляет Json операцией += с FString::Printf(TEXT("{ \"RelativeFilename\" : \"%s\", \"Timestamp\" : \"%" INT64_FMT "\", \"FileMD5\" : \"%s\", \"DisplayLabelName\" : \"%s\" }"), *SourceFiles[Index].RelativeFilename, SourceFiles[Index].Timestamp.ToUnixTimestamp(), *LexToString(SourceFiles[Index].FileHash), *SourceFiles[Index].DisplayLabelName )
56   Если (Index != SourceFiles.Num() - 1)
58     Обновляет Json операцией += с TEXT(",")
62 Обновляет Json операцией += с TEXT("]")
63 Возвращает Json
```

<a id="sym-1326256"></a>

## FAssetImportInfo::FromJson

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 66 · function

```
TOptional<FAssetImportInfo> FAssetImportInfo::FromJson(FString InJsonString)
```

AST · строки 66–108

```
69 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(MoveTemp(InJsonString));
71 Объявляет — TArray<TSharedPtr<FJsonValue>> JSONSourceFiles;
72 Если (!FJsonSerializer::Deserialize(Reader, JSONSourceFiles))
74   Возвращает TOptional<FAssetImportInfo>()
77 Объявляет — FAssetImportInfo Info;
79 Перебор — for (const auto& Value : JSONSourceFiles)
81   Объявляет — const TSharedPtr<FJsonObject>& SourceFile = Value->AsObject();
82   Если (!SourceFile.IsValid())
84     Переходит к следующей итерации — continue;
87   Объявляет — FString RelativeFilename, TimestampString, MD5String, DisplayLabelName;
88   Вызывает SourceFile->TryGetStringField(TEXT("RelativeFilename"), RelativeFilename)
89   Вызывает SourceFile->TryGetStringField(TEXT("Timestamp"), TimestampString)
90   Вызывает SourceFile->TryGetStringField(TEXT("FileMD5"), MD5String)
91   Вызывает SourceFile->TryGetStringField(TEXT("DisplayLabelName"), DisplayLabelName)
93   Если (RelativeFilename.IsEmpty())
95     Переходит к следующей итерации — continue;
98   Объявляет — int64 UnixTimestamp = 0;
99   Вызывает LexFromString(UnixTimestamp, *TimestampString)
101   Объявляет — FMD5Hash FileHash;
102   Вызывает LexFromString(FileHash, *MD5String)
104   Вызывает Info.SourceFiles.Emplace(MoveTemp(RelativeFilename), FDateTime::FromUnixTimestamp(UnixTimestamp), FileHash, DisplayLabelName)
107 Возвращает Info
```

<a id="sym-1326257"></a>

## UAssetImportData::UpdateFilenameOnly

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 110 · function

```
void UAssetImportData::UpdateFilenameOnly(const FString & InPath)
```

AST · строки 110–122

```
113 Если (SourceData.SourceFiles.Num() == 1)
115   Записывает в SourceData.SourceFiles[0].RelativeFilename значение SanitizeImportFilename(InPath)
117 Иначе
119   Вызывает SourceData.SourceFiles.Reset()
120   Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath))
```

<a id="sym-1326258"></a>

## UAssetImportData::UpdateFilenameOnly

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 124 · function

```
void UAssetImportData::UpdateFilenameOnly(const FString & InPath,int32 Index)
```

AST · строки 124–134

```
126 Если (SourceData.SourceFiles.IsValidIndex(Index))
128   Записывает в SourceData.SourceFiles[Index].RelativeFilename значение SanitizeImportFilename(InPath)
130 Иначе
130   Если (Index == INDEX_NONE)
132     Вызывает UpdateFilenameOnly(InPath)
```

<a id="sym-1326259"></a>

## UAssetImportData::AddFileName

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 136 · function

```
void UAssetImportData::AddFileName(const FString & InPath,int32 Index,FString SourceFileLabel)
```

AST · строки 136–177

```
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetImportData::AddFileName)
139 Объявляет — FAssetImportInfo Old = SourceData;
142 Вызывает SourceData.SourceFiles.Reset()
144 Объявляет — int32 SourceIndex = 0;
145 Цикл — for (; SourceIndex < Old.SourceFiles.Num(); ++SourceIndex)
147   Если (SourceIndex == Index)
149     Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), FMD5Hash::HashFile(*InPath), SourceFileLabel)
154   Иначе
156     Вызывает SourceData.SourceFiles.Add(Old.SourceFiles[SourceIndex])
160 Цикл — for (; SourceIndex <= Index; ++SourceIndex)
162   Если (SourceIndex == Index)
164     Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), FMD5Hash::HashFile(*InPath), SourceFileLabel)
169   Иначе
171     Объявляет — FString DefaultPath = FString();
172     Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(DefaultPath))
176 Вызывает OnImportDataChanged.Broadcast(Old, this)
```

<a id="sym-1326260"></a>

## UAssetImportData::SetSourceFiles

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 179 · function

```
void UAssetImportData::SetSourceFiles(TArray<FAssetImportInfo::FSourceFile> && SourceFiles)
```

AST · строки 179–200

```
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetImportData::SetSourceFiles)
182 Объявляет — FAssetImportInfo Old = SourceData;
184 Перебор — for (FAssetImportInfo::FSourceFile& SourceFile : SourceFiles)
186   Если (!SourceFile.FileHash.IsValid())
188     Записывает в SourceFile.FileHash значение FMD5Hash::HashFile(*SourceFile.RelativeFilename)
191   Если (SourceFile.Timestamp == FDateTime())
193     Записывает в SourceFile.Timestamp значение IFileManager::Get().GetTimeStamp(*SourceFile.RelativeFilename)
197 Записывает в SourceData.SourceFiles значение MoveTemp(SourceFiles)
199 Вызывает OnImportDataChanged.Broadcast(Old, this)
```

<a id="sym-1326261"></a>

## UAssetImportData::Update

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 202 · function

```
void UAssetImportData::Update(const FString & InPath,FMD5Hash * Md5Hash)
```

AST · строки 202–228

```
204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetImportData::Update)
205 Объявляет — FAssetImportInfo Old = SourceData;
206 Вызывает SourceData.SourceFiles.Reset()
207 Цикл — for (int32 SourceIndex = 0; SourceIndex < Old.SourceFiles.Num(); ++SourceIndex)
209   Если (SourceIndex == 0)
211     Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), (Md5Hash != nullptr) ? *Md5Hash : FMD5Hash::HashFile(*InPath))
215   Иначе
217     Вызывает SourceData.SourceFiles.Add(Old.SourceFiles[SourceIndex])
220 Если (SourceData.SourceFiles.Num() == 0)
222   Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), (Md5Hash != nullptr) ? *Md5Hash : FMD5Hash::HashFile(*InPath))
227 Вызывает OnImportDataChanged.Broadcast(Old, this)
```

<a id="sym-1326262"></a>

## UAssetImportData::Update

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 231 · function

```
void UAssetImportData::Update(const FString & InPath,const FMD5Hash InPreComputedHash)
```

AST · строки 231–256

```
233 Объявляет — FAssetImportInfo Old = SourceData;
234 Вызывает SourceData.SourceFiles.Reset()
235 Цикл — for (int32 SourceIndex = 0; SourceIndex < Old.SourceFiles.Num(); ++SourceIndex)
237   Если (SourceIndex == 0)
239     Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), InPreComputedHash)
243   Иначе
245     Вызывает SourceData.SourceFiles.Add(Old.SourceFiles[SourceIndex])
248 Если (SourceData.SourceFiles.Num() == 0)
250   Вызывает SourceData.SourceFiles.Emplace(SanitizeImportFilename(InPath), IFileManager::Get().GetTimeStamp(*InPath), InPreComputedHash)
255 Вызывает OnImportDataChanged.Broadcast(Old, this)
```

<a id="sym-1326263"></a>

## UAssetImportData::K2_GetFirstFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 260 · function

```
FString UAssetImportData::K2_GetFirstFilename() const
```

Возвращает результат GetFirstFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает GetFirstFilename()
```

<a id="sym-1326264"></a>

## UAssetImportData::GetFirstFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 266 · function

```
FString UAssetImportData::GetFirstFilename() const
```

AST · строки 266–269

```
268 Возвращает SourceData.SourceFiles.Num() > 0 ? ResolveImportFilename(SourceData.SourceFiles[0].RelativeFilename) : FString()
```

<a id="sym-1326265"></a>

## UAssetImportData::K2_ExtractFilenames

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 272 · function

```
TArray<FString> UAssetImportData::K2_ExtractFilenames() const
```

Возвращает результат ExtractFilenames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает ExtractFilenames()
```

<a id="sym-1326266"></a>

## UAssetImportData::ExtractFilenames

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 278 · function

```
void UAssetImportData::ExtractFilenames(TArray<FString> & AbsoluteFilenames) const
```

AST · строки 278–284

```
280 Перебор — for (const auto& File : SourceData.SourceFiles)
282   Вызывает AbsoluteFilenames.Add(ResolveImportFilename(File.RelativeFilename))
```

<a id="sym-1326267"></a>

## UAssetImportData::ExtractFilenames

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 286 · function

```
TArray<FString> UAssetImportData::ExtractFilenames() const
```

AST · строки 286–291

```
288 Объявляет — TArray<FString> Temp;
289 Вызывает ExtractFilenames(Temp)
290 Возвращает Temp
```

<a id="sym-1326268"></a>

## UAssetImportData::ExtractDisplayLabels

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 293 · function

```
void UAssetImportData::ExtractDisplayLabels(TArray<FString> & FileDisplayLabels) const
```

AST · строки 293–299

```
295 Перебор — for (const FAssetImportInfo::FSourceFile& SourceFile : SourceData.SourceFiles)
297   Вызывает FileDisplayLabels.Add(SourceFile.DisplayLabelName)
```

<a id="sym-1326269"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 301 · function

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath) const
```

AST · строки 301–304

```
303 Возвращает SanitizeImportFilename(InPath, GetOutermost())
```

<a id="sym-1326270"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 306 · function

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath,const UPackage * Outermost)
```

AST · строки 306–309

```
308 Возвращает SanitizeImportFilename(InPath, Outermost ? Outermost->GetPathName() : FString())
```

<a id="sym-1326271"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 311 · function

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath,const FString & PackagePath)
```

AST · строки 311–353

```
313 Если (!PackagePath.IsEmpty())
315   Объявляет — const bool bIncludeDot = true;
316   Объявляет — const FName MountPoint = FPackageName::GetPackageMountPoint(PackagePath);
317   Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(PackagePath, FPaths::GetExtension(InPath, bIncludeDot));
318   Объявляет — const FString AbsolutePath = FPaths::ConvertRelativePathToFull(InPath);
320   Если ((MountPoint == FName("Engine") && AbsolutePath.StartsWith(FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir()))) || (MountPoint == FName("Game") && AbsolutePath.StartsWith(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()))) || (AbsolutePath.StartsWith(FPaths::ConvertRelativePathToFull(FPaths::ProjectPluginsDir()).Append(MountPoint.ToString()))))
324     Объявляет — FString RelativePath = InPath;
325     Вызывает FPaths::MakePathRelativeTo(RelativePath, *PackageFilename)
326     Возвращает RelativePath
330 Ветка препроцессора — #if WITH_EDITOR
331   Объявляет — FString BaseSourceFolder = GetDefault<UEditorPerProjectUserSettings>()->DataSourceFolder.Path;
332   Если (!BaseSourceFolder.IsEmpty() && FPaths::DirectoryExists(BaseSourceFolder))
335     Если (!BaseSourceFolder.EndsWith(TEXT("/")) && !BaseSourceFolder.EndsWith(TEXT("\\")))
337       Обновляет BaseSourceFolder операцией += с TEXT("/")
340     Объявляет — FString RelativePath = InPath;
341     Если (FPaths::MakePathRelativeTo(RelativePath, *BaseSourceFolder))
344       Если (!RelativePath.StartsWith(TEXT("..")))
346         Возвращает RelativePath
352 Возвращает IFileManager::Get().ConvertToRelativePath(*InPath)
```

<a id="sym-1326272"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 355 · function

```
FString UAssetImportData::ResolveImportFilename(const FString & InRelativePath,const UPackage * Outermost)
```

AST · строки 355–363

```
357 Если (Outermost)
359   Возвращает ResolveImportFilename(InRelativePath, FStringView(Outermost->GetPathName()))
362 Возвращает ResolveImportFilename(InRelativePath, FStringView())
```

<a id="sym-1326273"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 365 · function

```
FString UAssetImportData::ResolveImportFilename(FStringView InRelativePath,FStringView OutermostPath)
```

AST · строки 365–411

```
367 Если (!OutermostPath.IsEmpty())
370   Объявляет — TStringBuilder<256> Path;
371   Вызывает FPathViews::Append(Path, FPathViews::GetPath(FPackageName::LongPackageNameToFilename(FString(OutermostPath))), InRelativePath)
373   Вызывает FPathViews::ToAbsolutePathInline(Path)
374   Объявляет — FString ResolvedFile(Path);
375   Если (FPaths::FileExists(ResolvedFile))
379     Если (ResolvedFile.Find(TEXT("..")) == INDEX_NONE)
381       Возвращает ResolvedFile
386 Ветка препроцессора — #if WITH_EDITOR
387   Объявляет — FString BaseSourceFolder = GetDefault<UEditorPerProjectUserSettings>()->DataSourceFolder.Path;
388   Если (!BaseSourceFolder.IsEmpty() && FPaths::DirectoryExists(BaseSourceFolder))
391     Если (!BaseSourceFolder.EndsWith(TEXT("/")) && !BaseSourceFolder.EndsWith(TEXT("\\")))
393       Обновляет BaseSourceFolder операцией += с TEXT("/")
395     Объявляет — FString FullPath = FPaths::Combine(BaseSourceFolder, InRelativePath);
396     Если (FPaths::FileExists(FullPath))
398       Объявляет — FString FullConvertPath = FPaths::ConvertRelativePathToFull(FullPath);
399       Если (FullConvertPath.Find(TEXT("..")) == INDEX_NONE)
401         Возвращает FullConvertPath
408 Объявляет — TStringBuilder<256> Path;
409 Вызывает FPathViews::ToAbsolutePath(InRelativePath, Path)
410 Возвращает FString(Path)
```

<a id="sym-1326274"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 413 · function

```
FString UAssetImportData::ResolveImportFilename(const FString & InRelativePath) const
```

AST · строки 413–416

```
415 Возвращает ResolveImportFilename(InRelativePath, GetOutermost())
```

<a id="sym-1326275"></a>

## UAssetImportData::Serialize

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 418 · function

```
void UAssetImportData::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 418–452

```
420 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
422 Если (BaseArchive.UEVer() >= VER_UE4_ASSET_IMPORT_DATA_AS_JSON)
424   Если (!BaseArchive.IsFilterEditorOnly())
426     Объявляет — FString Json;
427     Если (BaseArchive.IsLoading())
429       Операция — Record << SA_VALUE(TEXT("Json"), Json)
430       Объявляет — TOptional<FAssetImportInfo> Copy = FAssetImportInfo::FromJson(MoveTemp(Json));
431       Если (Copy.IsSet())
433         Записывает в SourceData значение MoveTemp(Copy.GetValue())
436     Иначе
436       Если (BaseArchive.IsSaving())
438         Записывает в Json значение SourceData.ToJson()
439         Операция — Record << SA_VALUE(TEXT("Json"), Json)
444 Вызывает Super::Serialize(Record)
446 Вызывает BaseArchive.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
448 Если (BaseArchive.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::ThumbnailSceneInfoAndAssetImportDataAreTransactional)
450   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1326276"></a>

## UAssetImportData::PostLoad

Source/Runtime/Engine/Private/EditorFramework/AssetImportData.cpp, строка 454 · function

```
void UAssetImportData::PostLoad()
```

AST · строки 454–471

```
456 Если (!SourceFilePath_DEPRECATED.IsEmpty() && SourceData.SourceFiles.Num() == 0)
458   Объявляет — FDateTime SourceDateTime;
459   Если (!FDateTime::Parse(SourceFileTimestamp_DEPRECATED,SourceDateTime))
461     Записывает в SourceDateTime значение 0
464   Вызывает SourceData.SourceFiles.Add(FAssetImportInfo::FSourceFile(MoveTemp(SourceFilePath_DEPRECATED),SourceDateTime))
466   Вызывает SourceFilePath_DEPRECATED.Empty()
467   Вызывает SourceFileTimestamp_DEPRECATED.Empty()
470 Вызывает Super::PostLoad()
```

<a id="sym-1326277"></a>

## UThumbnailInfo::UThumbnailInfo

Source/Runtime/Engine/Private/EditorFramework/ThumbnailInfo.cpp, строка 7 · function

```
UThumbnailInfo::UThumbnailInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1326278"></a>

## UActorElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Private/Elements/Actor/ActorElementAssetDataInterface.cpp, строка 10 · function

```
FAssetData UActorElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

AST · строки 10–14

```
12 Объявляет — AActor* RawActorPtr = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
13 Возвращает FAssetData(RawActorPtr)
```

<a id="sym-1326279"></a>

## UActorElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementCounterInterface.cpp, строка 11 · function

```
void UActorElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 11–17

```
13 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
15   Вызывает UObjectElementCounterInterface::IncrementCounterForObjectClass(Actor, InOutCounter)
```

<a id="sym-1326280"></a>

## UActorElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementCounterInterface.cpp, строка 19 · function

```
void UActorElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 19–25

```
21 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
23   Вызывает UObjectElementCounterInterface::DecrementCounterForObjectClass(Actor, InOutCounter)
```

<a id="sym-1326281"></a>

## UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 7 · prototype

```
UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FActorElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1326282"></a>

## ActorElementDataUtil::GetActorFromHandle

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 12 · function

```
AActor * ActorElementDataUtil::GetActorFromHandle(const FTypedElementHandle & InHandle,const bool bSilent)
```

AST · строки 12–16

```
14 Объявляет — const FActorElementData* ActorElement = InHandle.GetData<FActorElementData>(bSilent);
15 Возвращает ActorElement ? ActorElement->ActorWeak.GetEvenIfUnreachable() : nullptr
```

<a id="sym-1326283"></a>

## ActorElementDataUtil::GetActorFromHandleChecked

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 18 · function

```
AActor * ActorElementDataUtil::GetActorFromHandleChecked(const FTypedElementHandle & InHandle)
```

AST · строки 18–22

```
20 Объявляет — const FActorElementData& ActorElement = InHandle.GetDataChecked<FActorElementData>();
21 Возвращает ActorElement.ActorWeak.GetEvenIfUnreachable()
```

<a id="sym-1326284"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 26 · function

```
FActorElementData::FActorElementData()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1326285"></a>

## FActorElementData::~FActorElementData

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 30 · function

```
FActorElementData::~FActorElementData()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1326286"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 34 · function

```
FActorElementData::FActorElementData(const FActorElementData & Other)
```

AST с фрагментами · строки 34–40

```
36 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Actor = Other.Actor;
38 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ActorWeak = Other.ActorWeak;
```

<a id="sym-1326287"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 42 · function

```
FActorElementData::FActorElementData(FActorElementData && Other)
```

AST с фрагментами · строки 42–48

```
44 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Actor = MoveTemp(Other.Actor);
46 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ActorWeak = MoveTemp(Other.ActorWeak);
```

<a id="sym-1326288"></a>

## FActorElementData::operator =

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 50 · function

```
FActorElementData & FActorElementData::operator =(const FActorElementData & Other)
```

Границы Ctags с фрагментами · строки 50–60

```
52 Если (this != &Other)
54   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Actor = Other.Actor;
56   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ActorWeak = Other.ActorWeak;
59 Возвращает *this
```

<a id="sym-1326289"></a>

## FActorElementData::operator =

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 62 · function

```
FActorElementData & FActorElementData::operator =(FActorElementData && Other)
```

Границы Ctags с фрагментами · строки 62–72

```
64 Если (this != &Other)
66   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Actor = Other.Actor;
68   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ActorWeak = Other.ActorWeak;
71 Возвращает *this
```

<a id="sym-1326290"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Private/Elements/Actor/ActorElementData.cpp, строка 75 · function

```
FString GetTypedElementDebugId(const FActorElementData & InElementData)
```

AST · строки 75–81

```
77 Объявляет — const AActor* Object = InElementData.ActorWeak.GetEvenIfUnreachable();
78 Возвращает IsValid(Object) ? Object->GetFullName() : TEXT("null")
```

<a id="sym-1326291"></a>

## UActorElementHierarchyInterface::GetChildElements

Source/Runtime/Engine/Private/Elements/Actor/ActorElementHierarchyInterface.cpp, строка 12 · function

```
void UActorElementHierarchyInterface::GetChildElements(const FTypedElementHandle & InElementHandle,TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate)
```

AST · строки 12–27

```
14 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
16   Ветка препроцессора — #if WITH_EDITOR
17     Перебор — for (UActorComponent* Component : Actor->GetComponents())
19       Объявляет — FTypedElementHandle ComponentHandle = Component ? UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component, bAllowCreate) : FTypedElementHandle();
20       Если (ComponentHandle)
22         Вызывает OutElementHandles.Add(MoveTemp(ComponentHandle))
```

<a id="sym-1326292"></a>

## UActorElementObjectInterface::GetObject

Source/Runtime/Engine/Private/Elements/Actor/ActorElementObjectInterface.cpp, строка 9 · function

```
UObject * UActorElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

Возвращает результат ActorElementDataUtil::GetActorFromHandle с аргументами InElementHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает ActorElementDataUtil::GetActorFromHandle(InElementHandle)
```

<a id="sym-1326293"></a>

## UActorElementTedsTypedElementBridgeInterface::GetRowHandle

Source/Runtime/Engine/Private/Elements/Actor/ActorElementTedsTypedElementBridgeInterface.cpp, строка 11 · function

```
FTedsRowHandle UActorElementTedsTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

AST · строки 11–20

```
13 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
15 Объявляет — using namespace UE::Editor::DataStorage;
16 Объявляет — ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
17 Объявляет — RowHandle Handle = CompatibilityProvider->FindRowWithCompatibleObject(Actor);
19 Возвращает FTedsRowHandle(Handle)
```

<a id="sym-1326294"></a>

## UActorElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 17 · function

```
bool UActorElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 17–21

```
19 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
20 Возвращает Actor && Actor->IsTemplate()
```

<a id="sym-1326295"></a>

## UActorElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 23 · function

```
ULevel * UActorElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

AST · строки 23–27

```
25 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
26 Возвращает Actor ? Actor->GetLevel() : nullptr
```

<a id="sym-1326296"></a>

## UActorElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 29 · function

```
UWorld * UActorElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

AST · строки 29–33

```
31 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
32 Возвращает Actor ? Actor->GetWorld() : nullptr
```

<a id="sym-1326297"></a>

## UActorElementWorldInterface::GetBounds

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 35 · function

```
bool UActorElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 35–48

```
37 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
40   Если (const USceneComponent* RootComponent = Actor->GetRootComponent())
42     Записывает в OutBounds значение RootComponent->Bounds
43     Возвращает true
47 Возвращает false
```

<a id="sym-1326298"></a>

## UActorElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 50 · function

```
bool UActorElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

AST · строки 50–72

```
52 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
54   Ветка препроцессора — #if WITH_EDITOR
56     Если (InWorldType == ETypedElementWorldType::Editor && Actor->IsLockLocation())
58       Возвращает false
63   Если (InWorldType == ETypedElementWorldType::Game && Actor->GetRootComponent() && !Actor->IsRootComponentMovable())
65     Возвращает false
68   Возвращает true
71 Возвращает false
```

<a id="sym-1326299"></a>

## UActorElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 74 · function

```
bool UActorElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 74–86

```
76 Ветка препроцессора — #if WITH_EDITOR
77   Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
80     Объявляет — FProperty* const RelativeScale3DProperty = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName());
81     Возвращает Actor->CanEditChangeComponent(Actor->GetRootComponent(), RelativeScale3DProperty)
85 Возвращает true
```

<a id="sym-1326300"></a>

## UActorElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 88 · function

```
bool UActorElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 88–97

```
90 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
92   Записывает в OutTransform значение Actor->GetActorTransform()
93   Возвращает true
96 Возвращает false
```

<a id="sym-1326301"></a>

## UActorElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 99 · function

```
bool UActorElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 99–108

```
101 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
103   Вызывает Actor->Modify()
104   Возвращает Actor->SetActorTransform(InTransform)
107 Возвращает false
```

<a id="sym-1326302"></a>

## UActorElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 110 · function

```
bool UActorElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 110–126

```
112 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
114   Если (const USceneComponent* RootComponent = Actor->GetRootComponent())
116     Записывает в OutTransform значение RootComponent->GetRelativeTransform()
118   Иначе
120     Записывает в OutTransform значение FTransform::Identity
122   Возвращает true
125 Возвращает false
```

<a id="sym-1326303"></a>

## UActorElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 128 · function

```
bool UActorElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 128–141

```
130 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
132   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
134     Вызывает Actor->Modify()
135     Вызывает RootComponent->SetRelativeTransform(InTransform)
136     Возвращает true
140 Возвращает false
```

<a id="sym-1326304"></a>

## UActorElementWorldInterface::FindSuitableTransformAtPoint

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 143 · function

```
bool UActorElementWorldInterface::FindSuitableTransformAtPoint(const FTypedElementHandle & InElementHandle,const FTransform & InPotentialTransform,FTransform & OutSuitableTransform)
```

AST · строки 143–180

```
145 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
147   Объявляет — UWorld* World = Actor->GetWorld();
148   Объявляет — const UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Actor->GetRootComponent());
150   Если (World && PrimComponent && PrimComponent->IsQueryCollisionEnabled())
152     Объявляет — const FVector PivotOffset = PrimComponent->Bounds.Origin - Actor->GetActorLocation();
154     Объявляет — FVector NewLocation = InPotentialTransform.GetTranslation();
155     Объявляет — FRotator NewRotation = InPotentialTransform.Rotator();
158     Обновляет NewLocation операцией += с PivotOffset
161     Если (World->FindTeleportSpot(Actor, NewLocation, NewRotation))
164       Обновляет NewLocation операцией -= с PivotOffset
166       Записывает в OutSuitableTransform значение InPotentialTransform
167       Вызывает OutSuitableTransform.SetTranslation(NewLocation)
168       Вызывает OutSuitableTransform.SetRotation(NewRotation.Quaternion())
169       Возвращает true
172   Иначе
174     Записывает в OutSuitableTransform значение InPotentialTransform
175     Возвращает true
179 Возвращает false
```

<a id="sym-1326305"></a>

## UActorElementWorldInterface::FindSuitableTransformAlongPath

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 182 · function

```
bool UActorElementWorldInterface::FindSuitableTransformAlongPath(const FTypedElementHandle & InElementHandle,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform)
```

AST · строки 182–204

```
184 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
186   Если (const UWorld* World = Actor->GetWorld())
188     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(FindSuitableTransformAlongPath), false);
192     Вызывает Params.AddIgnoredActor(Actor)
194     Объявляет — TArray<AActor*> ChildActors;
195     Вызывает Actor->GetAllChildActors(ChildActors)
196     Вызывает Params.AddIgnoredActors(ChildActors)
199     Возвращает UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep(World, InPathStart, InPathEnd, InTestShape, InElementsToIgnore, Params, OutSuitableTransform)
203 Возвращает false
```

<a id="sym-1326306"></a>

## UActorElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 206 · function

```
TArray<FTypedElementHandle> UActorElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

AST · строки 206–228

```
208 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
210   Если ((SelectionArgs.ShowFlags && !SelectionArgs.ShowFlags->Volumes && Actor->IsA(AVolume::StaticClass())) || FActorEditorUtils::IsABuilderBrush(Actor))
213     Возвращает {}
216   Если (!GetOwnerWorld(InElementHandle)->IsEditorWorld())
218     Если (Actor->IsHidden())
220       Возвращает {}
224   Возвращает ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction(InElementHandle, SelectionArgs, SelectionFunction)
227 Возвращает {}
```

<a id="sym-1326307"></a>

## UActorElementWorldInterface::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 230 · function

```
bool UActorElementWorldInterface::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements)
```

AST · строки 230–249

```
232 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle, /*bSilent*/true);
233 Если (!Actor)
235   Возвращает false
238 Объявляет — TArray<UObject*> IgnoredSourceObjects{ Actor };
240 Если (bAlsoIgnoreSubElements)
242   Объявляет — TArray<AActor*> ChildActors;
243   Вызывает Actor->GetAllChildActors(ChildActors)
244   Вызывает IgnoredSourceObjects.Append(ChildActors)
247 Вызывает InOutParams.AddIgnoredSourceObjects(IgnoredSourceObjects)
248 Возвращает true
```

<a id="sym-1326308"></a>

## UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 251 · function

```
bool UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep(const UWorld * InWorld,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FCollisionQueryParams & InOutParams,FTransform & OutSuitableTransform)
```

AST · строки 251–285

```
256 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
257 Если (ensure(Registry))
259   Перебор — for (const FTypedElementHandle& ElementToIgnore : InElementsToIgnore)
261     Если (TTypedElement<ITypedElementWorldInterface> WorldInterface = Registry->GetElement<ITypedElementWorldInterface>(ElementToIgnore))
263       Вызывает WorldInterface.AddIgnoredElementToCollisionQueryParams(InOutParams)
268 Объявляет — FHitResult Hit(1.0f);
269 Если (InWorld->SweepSingleByChannel(Hit, InPathStart, InPathEnd, FQuat::Identity, ECC_WorldStatic, InTestShape, InOutParams))
271   Объявляет — FVector NewLocation = Hit.Location;
272   Обновляет NewLocation.Z операцией += с UE_KINDA_SMALL_NUMBER
275   Объявляет — FRotator NewRotation = Hit.Normal.Rotation();
276   Обновляет NewRotation.Pitch операцией -= с 90.f
278   Вызывает OutSuitableTransform.SetTranslation(NewLocation)
279   Вызывает OutSuitableTransform.SetRotation(NewRotation.Quaternion())
280   Вызывает OutSuitableTransform.SetScale3D(FVector::OneVector)
281   Возвращает true
284 Возвращает false
```

<a id="sym-1326309"></a>

## UActorElementWorldInterface::AddIgnoredCollisionQueryElement

Source/Runtime/Engine/Private/Elements/Actor/ActorElementWorldInterface.cpp, строка 287 · function

```
void UActorElementWorldInterface::AddIgnoredCollisionQueryElement(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams)
```

AST · строки 287–302

```
289 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
290 Если (!ensure(Registry))
292   Завершает вызов без значения
295 Если (TTypedElement<ITypedElementWorldInterface> WorldInterface = Registry->GetElement<ITypedElementWorldInterface>(InElementHandle))
298   Объявляет — const bool bAlsoIgnoreSubElements = false;
300   Вызывает WorldInterface.AddIgnoredElementToCollisionQueryParams(InOutParams, bAlsoIgnoreSubElements)
```

<a id="sym-1326310"></a>

## UComponentElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementCounterInterface.cpp, строка 11 · function

```
void UComponentElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 11–17

```
13 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
15   Вызывает UObjectElementCounterInterface::IncrementCounterForObjectClass(Component, InOutCounter)
```

<a id="sym-1326311"></a>

## UComponentElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementCounterInterface.cpp, строка 19 · function

```
void UComponentElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 19–25

```
21 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
23   Вызывает UObjectElementCounterInterface::DecrementCounterForObjectClass(Component, InOutCounter)
```

<a id="sym-1326312"></a>

## UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 9 · prototype

```
UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FComponentElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1326313"></a>

## ComponentElementDataUtil::GetComponentFromHandle

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 14 · function

```
UActorComponent * ComponentElementDataUtil::GetComponentFromHandle(const FTypedElementHandle & InHandle,const bool bSilent)
```

AST · строки 14–18

```
16 Объявляет — const FComponentElementData* ComponentElement = InHandle.GetData<FComponentElementData>(bSilent);
17 Возвращает ComponentElement ? ComponentElement->ComponentWeak.GetEvenIfUnreachable() : nullptr
```

<a id="sym-1326314"></a>

## ComponentElementDataUtil::GetComponentFromHandleChecked

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 20 · function

```
UActorComponent * ComponentElementDataUtil::GetComponentFromHandleChecked(const FTypedElementHandle & InHandle)
```

AST · строки 20–24

```
22 Объявляет — const FComponentElementData& ComponentElement = InHandle.GetDataChecked<FComponentElementData>();
23 Возвращает ComponentElement.ComponentWeak.GetEvenIfUnreachable()
```

<a id="sym-1326315"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 28 · function

```
FComponentElementData::FComponentElementData()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1326316"></a>

## FComponentElementData::~FComponentElementData

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 32 · function

```
FComponentElementData::~FComponentElementData()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1326317"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 36 · function

```
FComponentElementData::FComponentElementData(const FComponentElementData & Other)
```

AST с фрагментами · строки 36–42

```
38 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Component = Other.Component;
40 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ComponentWeak = Other.ComponentWeak;
```

<a id="sym-1326318"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 44 · function

```
FComponentElementData::FComponentElementData(FComponentElementData && Other)
```

AST с фрагментами · строки 44–50

```
46 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Component = MoveTemp(Other.Component);
48 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ComponentWeak = MoveTemp(Other.ComponentWeak);
```

<a id="sym-1326319"></a>

## FComponentElementData::operator =

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 52 · function

```
FComponentElementData & FComponentElementData::operator =(const FComponentElementData & Other)
```

Границы Ctags с фрагментами · строки 52–62

```
54 Если (this != &Other)
56   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Component = Other.Component;
58   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ComponentWeak = Other.ComponentWeak;
61 Возвращает *this
```

<a id="sym-1326320"></a>

## FComponentElementData::operator =

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 64 · function

```
FComponentElementData & FComponentElementData::operator =(FComponentElementData && Other)
```

Границы Ctags с фрагментами · строки 64–74

```
66 Если (this != &Other)
68   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS this->Component = Other.Component;
70   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ComponentWeak = Other.ComponentWeak;
73 Возвращает *this
```

<a id="sym-1326321"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Private/Elements/Component/ComponentElementData.cpp, строка 77 · function

```
FString GetTypedElementDebugId(const FComponentElementData & InElementData)
```

AST · строки 77–83

```
79 Объявляет — UActorComponent* Object = InElementData.ComponentWeak.GetEvenIfUnreachable();
80 Возвращает Object ? Object->GetFullName() : TEXT("null")
```

<a id="sym-1326322"></a>

## UComponentElementHierarchyInterface::GetParentElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementHierarchyInterface.cpp, строка 12 · function

```
FTypedElementHandle UComponentElementHierarchyInterface::GetParentElement(const FTypedElementHandle & InElementHandle,const bool bAllowCreate)
```

AST · строки 12–24

```
14 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
16   Ветка препроцессора — #if WITH_EDITOR
17     Если (AActor* OwnerActor = Component->GetOwner())
19       Возвращает UEngineElementsLibrary::AcquireEditorActorElementHandle(OwnerActor, bAllowCreate)
23 Возвращает FTypedElementHandle()
```

<a id="sym-1326323"></a>

## UComponentElementHierarchyInterface::GetChildElements

Source/Runtime/Engine/Private/Elements/Component/ComponentElementHierarchyInterface.cpp, строка 26 · function

```
void UComponentElementHierarchyInterface::GetChildElements(const FTypedElementHandle & InElementHandle,TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate)
```

AST · строки 26–32

```
28 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
30   Вызывает Component->GetComponentChildElements(OutElementHandles, bAllowCreate)
```

<a id="sym-1326324"></a>

## UComponentElementObjectInterface::GetObject

Source/Runtime/Engine/Private/Elements/Component/ComponentElementObjectInterface.cpp, строка 9 · function

```
UObject * UComponentElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

Возвращает результат ComponentElementDataUtil::GetComponentFromHandle с аргументами InElementHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает ComponentElementDataUtil::GetComponentFromHandle(InElementHandle)
```

<a id="sym-1326325"></a>

## UComponentElementWorldInterface::CanEditElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 12 · function

```
bool UComponentElementWorldInterface::CanEditElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 12–16

```
14 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
15 Возвращает Component && Component->IsEditableWhenInherited()
```

<a id="sym-1326326"></a>

## UComponentElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 18 · function

```
bool UComponentElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 18–22

```
20 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
21 Возвращает Component && Component->IsTemplate()
```

<a id="sym-1326327"></a>

## UComponentElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 24 · function

```
ULevel * UComponentElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

AST · строки 24–35

```
26 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
28   Если (const AActor* ComponentOwner = Component->GetOwner())
30     Возвращает ComponentOwner->GetLevel()
34 Возвращает nullptr
```

<a id="sym-1326328"></a>

## UComponentElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 37 · function

```
UWorld * UComponentElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

AST · строки 37–41

```
39 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
40 Возвращает Component ? Component->GetWorld() : nullptr
```

<a id="sym-1326329"></a>

## UComponentElementWorldInterface::GetBounds

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 43 · function

```
bool UComponentElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 43–55

```
45 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
47   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
49     Записывает в OutBounds значение SceneComponent->Bounds
50     Возвращает true
54 Возвращает false
```

<a id="sym-1326330"></a>

## UComponentElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 57 · function

```
bool UComponentElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

AST · строки 57–68

```
59 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
61   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
63     Возвращает InWorldType == ETypedElementWorldType::Editor || SceneComponent->Mobility == EComponentMobility::Movable
67 Возвращает false
```

<a id="sym-1326331"></a>

## UComponentElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 70 · function

```
bool UComponentElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 70–84

```
72 Ветка препроцессора — #if WITH_EDITOR
73   Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
75     Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
77       Объявляет — FProperty* const RelativeScale3DProperty = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName());
78       Возвращает SceneComponent->CanEditChange(RelativeScale3DProperty)
83 Возвращает false
```

<a id="sym-1326332"></a>

## UComponentElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 86 · function

```
bool UComponentElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 86–98

```
88 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
90   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
92     Записывает в OutTransform значение SceneComponent->GetComponentTransform()
93     Возвращает true
97 Возвращает false
```

<a id="sym-1326333"></a>

## UComponentElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 100 · function

```
bool UComponentElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 100–113

```
102 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
104   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
106     Вызывает SceneComponent->Modify()
107     Вызывает SceneComponent->SetWorldTransform(InTransform)
108     Возвращает true
112 Возвращает false
```

<a id="sym-1326334"></a>

## UComponentElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 115 · function

```
bool UComponentElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 115–127

```
117 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
119   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
121     Записывает в OutTransform значение SceneComponent->GetRelativeTransform()
122     Возвращает true
126 Возвращает false
```

<a id="sym-1326335"></a>

## UComponentElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 129 · function

```
bool UComponentElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 129–142

```
131 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
133   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
135     Вызывает SceneComponent->Modify()
136     Вызывает SceneComponent->SetRelativeTransform(InTransform)
137     Возвращает true
141 Возвращает false
```

<a id="sym-1326336"></a>

## UComponentElementWorldInterface::FindSuitableTransformAlongPath

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 144 · function

```
bool UComponentElementWorldInterface::FindSuitableTransformAlongPath(const FTypedElementHandle & InElementHandle,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform)
```

AST · строки 144–163

```
146 Если (const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
148   Если (const UWorld* World = Component->GetWorld())
150     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(FindSuitableTransformAlongPath), false);
153     Если (const UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
155       Вызывает Params.AddIgnoredComponent(PrimComponent)
158     Возвращает UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep(World, InPathStart, InPathEnd, InTestShape, InElementsToIgnore, Params, OutSuitableTransform)
162 Возвращает false
```

<a id="sym-1326337"></a>

## UComponentElementWorldInterface::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Private/Elements/Component/ComponentElementWorldInterface.cpp, строка 165 · function

```
bool UComponentElementWorldInterface::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements)
```

AST · строки 165–201

```
167 Объявляет — UActorComponent* Component = Cast<USceneComponent>(ComponentElementDataUtil::GetComponentFromHandle(InElementHandle));
172 Объявляет — TArray<UPrimitiveComponent*> ComponentsToIgnore;
173 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
175   Вызывает ComponentsToIgnore.Add(PrimitiveComponent)
178 Если (bAlsoIgnoreSubElements)
180   Объявляет — TArray<USceneComponent*> ChildComponents;
181   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
183     Вызывает SceneComponent->GetChildrenComponents(true, ChildComponents)
186   Перебор — for (USceneComponent* Child : ChildComponents)
188     Если (UPrimitiveComponent* CastChild = Cast<UPrimitiveComponent>(Child))
190       Вызывает ComponentsToIgnore.Add(CastChild)
195 Если (!ComponentsToIgnore.IsEmpty())
197   Вызывает InOutParams.AddIgnoredComponents(ComponentsToIgnore)
198   Возвращает true
200 Возвращает false
```

<a id="sym-1326338"></a>

## RegisterEngineObjectElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElements.cpp, строка 38 · function

```
void RegisterEngineObjectElements()
```

AST · строки 38–47

```
40 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
42 Вызывает Registry->RegisterElementType<FObjectElementData, true>(NAME_Object)
43 Вызывает Registry->RegisterElementInterface<ITypedElementAssetDataInterface>(NAME_Object, NewObject<UObjectElementAssetDataInterface>())
44 Вызывает Registry->RegisterElementInterface<ITypedElementObjectInterface>(NAME_Object, NewObject<UObjectElementObjectInterface>())
45 Вызывает Registry->RegisterElementInterface<ITypedElementCounterInterface>(NAME_Object, NewObject<UObjectElementCounterInterface>())
46 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Object, NewObject<UObjectElementSelectionInterface>())
```

<a id="sym-1326339"></a>

## RegisterEngineActorElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElements.cpp, строка 49 · function

```
void RegisterEngineActorElements()
```

AST · строки 49–60

```
51 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
53 Вызывает Registry->RegisterElementType<FActorElementData, true>(NAME_Actor)
54 Вызывает Registry->RegisterElementInterface<ITypedElementAssetDataInterface>(NAME_Actor, NewObject<UActorElementAssetDataInterface>())
55 Вызывает Registry->RegisterElementInterface<ITypedElementHierarchyInterface>(NAME_Actor, NewObject<UActorElementHierarchyInterface>())
56 Вызывает Registry->RegisterElementInterface<ITypedElementObjectInterface>(NAME_Actor, NewObject<UActorElementObjectInterface>())
57 Вызывает Registry->RegisterElementInterface<ITypedElementCounterInterface>(NAME_Actor, NewObject<UActorElementCounterInterface>())
58 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_Actor, NewObject<UActorElementWorldInterface>())
59 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Actor, NewObject<UActorElementSelectionInterface>())
```

<a id="sym-1326340"></a>

## RegisterEngineComponentElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElements.cpp, строка 62 · function

```
void RegisterEngineComponentElements()
```

AST · строки 62–72

```
64 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
66 Вызывает Registry->RegisterElementType<FComponentElementData, true>(NAME_Components)
67 Вызывает Registry->RegisterElementInterface<ITypedElementHierarchyInterface>(NAME_Components, NewObject<UComponentElementHierarchyInterface>())
68 Вызывает Registry->RegisterElementInterface<ITypedElementObjectInterface>(NAME_Components, NewObject<UComponentElementObjectInterface>())
69 Вызывает Registry->RegisterElementInterface<ITypedElementCounterInterface>(NAME_Components, NewObject<UComponentElementCounterInterface>())
70 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_Components, NewObject<UComponentElementWorldInterface>())
71 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Components, NewObject<UComponentElementSelectionInterface>())
```

<a id="sym-1326341"></a>

## RegisterEngineSMInstanceElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElements.cpp, строка 74 · function

```
void RegisterEngineSMInstanceElements()
```

AST · строки 74–84

```
76 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
78 Вызывает Registry->RegisterElementType<FSMInstanceElementData, true>(NAME_SMInstance)
79 Вызывает Registry->RegisterElementInterface<ITypedElementHierarchyInterface>(NAME_SMInstance, NewObject<USMInstanceElementHierarchyInterface>())
80 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_SMInstance, NewObject<USMInstanceElementWorldInterface>())
81 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_SMInstance, NewObject<USMInstanceElementSelectionInterface>())
82 Вызывает Registry->RegisterElementInterface<ITypedElementAssetDataInterface>(NAME_SMInstance, NewObject<USMInstanceElementAssetDataInterface>())
83 Вызывает Registry->RegisterElementInterface<ITypedElementPrimitiveCustomDataInterface>(NAME_SMInstance, NewObject<USMInstanceElementPrimitiveCustomDataInterface>())
```

<a id="sym-1326342"></a>

## RegisterEngineElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElements.cpp, строка 86 · function

```
void RegisterEngineElements()
```

AST · строки 86–98

```
89 Вызывает FModuleManager::Get().LoadModuleChecked("TypedElementFramework")
90 Вызывает FModuleManager::Get().LoadModuleChecked("TypedElementRuntime")
92 Вызывает RegisterEngineObjectElements()
93 Вызывает RegisterEngineActorElements()
94 Вызывает RegisterEngineComponentElements()
95 Вызывает RegisterEngineSMInstanceElements()
97 Вызывает OnRegisterEngineElementsDelegate.Broadcast()
```

<a id="sym-1326343"></a>

## EngineElementsLibraryUtil::CreateTypedElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 30 · function

```
TTypedElementOwner<ElementDataType> EngineElementsLibraryUtil::CreateTypedElement(const ObjectClass * Object,const FName ElementTypeName)
```

AST · строки 30–42

```
32 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
34 Объявляет — TTypedElementOwner<ElementDataType> TypedElement;
35 Если (ensureMsgf(Registry, TEXT("Typed element was requested for '%s' before the registry was available! This usually means that NewObject was used instead of CreateDefaultSubobject during CDO construction."), *Object->GetPathName()))
37   Вызывает checkf(!Object->HasAnyFlags(RF_BeginDestroyed), TEXT("Typed element was requested for an object that is being destroyed!"))
38   Записывает в TypedElement значение Registry->CreateElement<ElementDataType>(ElementTypeName)
41 Возвращает TypedElement
```

<a id="sym-1326344"></a>

## EngineElementsLibraryUtil::CreateEditorTypedElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 46 · function

```
void EngineElementsLibraryUtil::CreateEditorTypedElement(const ObjectClass * Object,TTypedElementOwnerStore<ElementDataType,const ObjectClass * > & ElementOwnerStore,TFunctionRef<TTypedElementOwner<ElementDataType> (const ObjectClass *)> CreateElement)
```

AST · строки 46–52

```
48 Если (GIsEditor && !Object->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
50   Вызывает ElementOwnerStore.FindOrRegisterElementOwner(Object, [Object, &CreateElement]() { return CreateElement(Object); })
```

<a id="sym-1326345"></a>

## EngineElementsLibraryUtil::CreateEditorTypedElement::__anon980eeae90102

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 50 · function

```
EngineElementsLibraryUtil::CreateEditorTypedElement::__anon980eeae90102()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [Object, &CreateElement]
50 Возвращает CreateElement(Object)
```

<a id="sym-1326346"></a>

## EngineElementsLibraryUtil::DestroyEditorTypedElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 55 · function

```
void EngineElementsLibraryUtil::DestroyEditorTypedElement(const ObjectClass * Object,TTypedElementOwnerStore<ElementDataType,const ObjectClass * > & ElementOwnerStore,TFunctionRef<void (const ObjectClass *,TTypedElementOwner<ElementDataType> &)> DestroyElement)
```

AST · строки 55–61

```
57 Если (TTypedElementOwner<ElementDataType> EditorElement = ElementOwnerStore.UnregisterElementOwner(Object))
59   Вызывает DestroyElement(Object, EditorElement)
```

<a id="sym-1326347"></a>

## EngineElementsLibraryUtil::AcquireEditorTypedElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 64 · function

```
FTypedElementHandle EngineElementsLibraryUtil::AcquireEditorTypedElementHandle(const ObjectClass * Object,TTypedElementOwnerStore<ElementDataType,const ObjectClass * > & ElementOwnerStore,TFunctionRef<TTypedElementOwner<ElementDataType> (const ObjectClass *)> CreateElement,const bool bAllowCreate)
```

AST · строки 64–78

```
66 Если (GIsEditor)
68   Объявляет — TTypedElementOwnerScopedAccess<ElementDataType> EditorElement = bAllowCreate ? ElementOwnerStore.FindOrRegisterElementOwner(Object, [Object, &CreateElement](){ return CreateElement(Object); }) : ElementOwnerStore.FindElementOwner(Object);
71   Если (EditorElement)
73     Возвращает EditorElement->AcquireHandle()
77 Возвращает FTypedElementHandle()
```

<a id="sym-1326348"></a>

## EngineElementsLibraryUtil::AcquireEditorTypedElementHandle::__anon980eeae90202

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 69 · function

```
EngineElementsLibraryUtil::AcquireEditorTypedElementHandle::__anon980eeae90202()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [Object, &CreateElement]
69 Возвращает CreateElement(Object)
```

<a id="sym-1326349"></a>

## EngineElementsLibraryUtil::CalculatePotentialObjectReplacements

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 81 · function

```
TMap<const ObjectClass *,const ObjectClass * > EngineElementsLibraryUtil::CalculatePotentialObjectReplacements(const TMap<UObject *,UObject * > & ReplacementObjects)
```

AST · строки 81–95

```
83 Объявляет — TMap<const ObjectClass*, const ObjectClass*> PotentialObjectReplacements;
85 Перебор — for (const TTuple<UObject*, UObject*>& ReplacementObjectPair : ReplacementObjects)
87   Если (const ObjectClass* OldObject = Cast<ObjectClass>(ReplacementObjectPair.Key))
89     Объявляет — const ObjectClass* NewObject = Cast<ObjectClass>(ReplacementObjectPair.Value);
90     Вызывает PotentialObjectReplacements.Add(OldObject, NewObject)
94 Возвращает PotentialObjectReplacements
```

<a id="sym-1326350"></a>

## EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 98 · function

```
void EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles(TArray<FTypedElementHandle> & OutUpdatedElements,const TMap<KeyDataType,KeyDataType> & ReplacementKeys,TTypedElementOwnerStore<ElementDataType,KeyDataType> & ElementOwnerStore,TFunctionRef<void (KeyDataType,TTypedElementOwner<ElementDataType> &)> UpdateElement,TFunctionRef<void (KeyDataType,TTypedElementOwner<ElementDataType> &)> DestroyElement)
```

AST · строки 98–147

```
100 Перебор — for (const TTuple<KeyDataType, KeyDataType>& ReplacementKeyPair : ReplacementKeys)
102   Объявляет — const KeyDataType& OldKey = ReplacementKeyPair.Key;
103   Объявляет — const KeyDataType& NewKey = ReplacementKeyPair.Value;
106   Если (TTypedElementOwner<ElementDataType> OldEditorElement = ElementOwnerStore.UnregisterElementOwner(OldKey))
108     Если (OldEditorElement.Private_GetInternalData()->GetRefCount() > 1)
110       Если (NewKey)
114         Если (TTypedElementOwner<ElementDataType> NewEditorElement = ElementOwnerStore.UnregisterElementOwner(NewKey))
116           Если (NewEditorElement.Private_GetInternalData()->GetRefCount() > 1)
120             Объявляет — TTuple<FTypedElementHandle, FTypedElementHandle> ElementRedirect = MakeTuple(NewEditorElement.AcquireHandle(), OldEditorElement.AcquireHandle());
121             Вызывает UTypedElementRegistry::GetInstance()->OnElementReplaced().Broadcast(MakeArrayView(&ElementRedirect, 1))
124           Вызывает checkf(NewEditorElement.Private_GetInternalData()->GetRefCount() <= 1, TEXT("The old and new element both have external references! Replacing these will require support for redirection at the element level!"))
125           Вызывает DestroyElement(NewKey, NewEditorElement)
128         Вызывает UpdateElement(NewKey, OldEditorElement)
129         Вызывает OutUpdatedElements.Emplace(OldEditorElement.AcquireHandle())
130         Вызывает ElementOwnerStore.RegisterElementOwner(NewKey, MoveTemp(OldEditorElement))
132       Иначе
135         Объявляет — TTuple<FTypedElementHandle, FTypedElementHandle> ElementRedirect = MakeTuple(OldEditorElement.AcquireHandle(), FTypedElementHandle());
136         Вызывает UTypedElementRegistry::GetInstance()->OnElementReplaced().Broadcast(MakeArrayView(&ElementRedirect, 1))
137         Вызывает DestroyElement(OldKey, OldEditorElement)
140     Иначе
143       Вызывает DestroyElement(OldKey, OldEditorElement)
```

<a id="sym-1326351"></a>

## UEngineElementsLibrary::UEngineElementsLibrary

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 158 · function

```
UEngineElementsLibrary::UEngineElementsLibrary()
```

AST · строки 158–174

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (HasAnyFlags(RF_ClassDefaultObject))
164     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddStatic(&UEngineElementsLibrary::OnObjectsReplaced)
168     Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.AddStatic(&UEngineElementsLibrary::DestroyUnreachableEditorObjectElements)
171     Вызывает FSMInstanceElementIdMap::Get().OnInstanceRemoved().AddStatic([](const FSMInstanceElementId& SMInstanceElementId, int32 InstanceIndex) { UEngineElementsLibrary::DestroyEditorSMInstanceElement(SMInstanceElementId); })
```

<a id="sym-1326352"></a>

## UEngineElementsLibrary::UEngineElementsLibrary::__anon980eeae90302

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 171 · function

```
UEngineElementsLibrary::UEngineElementsLibrary::__anon980eeae90302(const FSMInstanceElementId& SMInstanceElementId, int32 InstanceIndex)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Вызывает UEngineElementsLibrary::DestroyEditorSMInstanceElement(SMInstanceElementId)
```

<a id="sym-1326353"></a>

## UEngineElementsLibrary::OnObjectsReplaced

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 177 · function

```
void UEngineElementsLibrary::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

AST · строки 177–235

```
179 Объявляет — TArray<FTypedElementHandle> UpdatedElements;
182 Объявляет — const TMap<const UObject*, const UObject*> PotentialObjectReplacements = EngineElementsLibraryUtil::CalculatePotentialObjectReplacements<UObject>(InReplacementObjects);
183 Вызывает ReplaceEditorObjectElementHandlesImpl(PotentialObjectReplacements, UpdatedElements)
187 Объявляет — const TMap<const AActor*, const AActor*> PotentialActorReplacements = EngineElementsLibraryUtil::CalculatePotentialObjectReplacements<AActor>(InReplacementObjects);
188 Вызывает ReplaceEditorActorElementHandlesImpl(PotentialActorReplacements, UpdatedElements)
192 Объявляет — const TMap<const UActorComponent*, const UActorComponent*> PotentialComponentReplacements = EngineElementsLibraryUtil::CalculatePotentialObjectReplacements<UActorComponent>(InReplacementObjects);
193 Вызывает ReplaceEditorComponentElementHandlesImpl(PotentialComponentReplacements, UpdatedElements)
197 Объявляет — TMap<FSMInstanceElementId, FSMInstanceElementId> PotentialSMInstanceReplacements;
199 Объявляет — FSMInstanceElementIdMap& SMInstanceElementIdMap = FSMInstanceElementIdMap::Get();
200 Перебор — for (const TTuple<UObject*, UObject*>& ReplacementObjectPair : InReplacementObjects)
202   Если (UInstancedStaticMeshComponent* OldISMComponent = Cast<UInstancedStaticMeshComponent>(ReplacementObjectPair.Key))
204     Объявляет — const TArray<FSMInstanceElementId> OldSMInstanceElementIds = SMInstanceElementIdMap.GetSMInstanceElementIdsForComponent(OldISMComponent);
205     Вызывает PotentialSMInstanceReplacements.Reserve(PotentialSMInstanceReplacements.Num() + OldSMInstanceElementIds.Num())
207     Если (UInstancedStaticMeshComponent* NewISMComponent = Cast<UInstancedStaticMeshComponent>(ReplacementObjectPair.Value))
211       Вызывает SMInstanceElementIdMap.OnComponentReplaced(OldISMComponent, NewISMComponent)
213       Перебор — for (const FSMInstanceElementId& OldSMInstanceElementId : OldSMInstanceElementIds)
215         Вызывает PotentialSMInstanceReplacements.Add(MakeTuple(OldSMInstanceElementId, FSMInstanceElementId{ NewISMComponent, OldSMInstanceElementId.InstanceId }))
218     Иначе
220       Перебор — for (const FSMInstanceElementId& OldSMInstanceElementId : OldSMInstanceElementIds)
222         Вызывает PotentialSMInstanceReplacements.Add(MakeTuple(OldSMInstanceElementId, FSMInstanceElementId()))
228 Вызывает ReplaceEditorSMInstanceElementHandlesImpl(PotentialSMInstanceReplacements, UpdatedElements)
231 Если (UpdatedElements.Num() > 0)
233   Вызывает UTypedElementRegistry::GetInstance()->OnElementUpdated().Broadcast(UpdatedElements)
```

<a id="sym-1326354"></a>

## UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 237 · function

```
void UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl(const TMap<const UObject *,const UObject * > & ReplacementObjects,TArray<FTypedElementHandle> & OutUpdatedElements)
```

AST · строки 237–243

```
239 Вызывает EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles<FObjectElementData, const UObject*>(OutUpdatedElements, ReplacementObjects, GObjectElementOwnerStore, [](const UObject* InObject, TTypedElementOwner<FObjectElementData>& InOutObjectElement) { InOutObjectElement.GetDataChecked().Object = const_cast<UObject*>(InObject); }, &UEngineElementsLibrary::DestroyObjectElement)
```

<a id="sym-1326355"></a>

## UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl::__anon980eeae90402

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 240 · function

```
UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl::__anon980eeae90402(const UObject* InObject, TTypedElementOwner<FObjectElementData>& InOutObjectElement)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — []
241 Записывает в InOutObjectElement.GetDataChecked().Object значение const_cast<UObject*>(InObject)
```

<a id="sym-1326356"></a>

## UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 245 · function

```
void UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl(const TMap<const AActor *,const AActor * > & ReplacementActors,TArray<FTypedElementHandle> & OutUpdatedElements)
```

AST с фрагментами · строки 245–254

```
247 Вызывает EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles<FActorElementData, const AActor*>(OutUpdatedElements, ReplacementActors, GActorElementOwnerStore, [](const AActor* InActor, TTypedElementOwner<FActorElementData>& InOutActorElement) { PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutActorElement.GetDataChecked().Actor = const_cast<AActor*>(InActor); PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutActorElement.GetDataChecked().ActorWeak = const_cast<AActor*>(InActor); }, &UEngineElementsLibrary::DestroyActorElement)
```

<a id="sym-1326357"></a>

## UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl::__anon980eeae90502

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 248 · function

```
UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl::__anon980eeae90502(const AActor* InActor, TTypedElementOwner<FActorElementData>& InOutActorElement)
```

Лямбда AST с фрагментами · строки 248–253

```
247 Захват лямбды — []
249 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutActorElement.GetDataChecked().Actor = const_cast<AActor*>(InActor);
251 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutActorElement.GetDataChecked().ActorWeak = const_cast<AActor*>(InActor);
```

<a id="sym-1326358"></a>

## UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 256 · function

```
void UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl(const TMap<const UActorComponent *,const UActorComponent * > & ReplacementComponents,TArray<FTypedElementHandle> & OutUpdatedElements)
```

AST с фрагментами · строки 256–265

```
258 Вызывает EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles<FComponentElementData, const UActorComponent*>(OutUpdatedElements, ReplacementComponents, GComponentElementOwnerStore, [](const UActorComponent* InComponent, TTypedElementOwner<FComponentElementData>& InOutComponentElement) { PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutComponentElement.GetDataChecked().Component = const_cast<UActorComponent*>(InComponent); PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutComponentElement.GetDataChecked().ComponentWeak = const_cast<UActorComponent*>(InComponent); }, &UEngineElementsLibrary::DestroyComponentElement)
```

<a id="sym-1326359"></a>

## UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl::__anon980eeae90602

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 259 · function

```
UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl::__anon980eeae90602(const UActorComponent* InComponent, TTypedElementOwner<FComponentElementData>& InOutComponentElement)
```

Лямбда AST с фрагментами · строки 259–264

```
258 Захват лямбды — []
260 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutComponentElement.GetDataChecked().Component = const_cast<UActorComponent*>(InComponent);
262 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutComponentElement.GetDataChecked().ComponentWeak = const_cast<UActorComponent*>(InComponent);
```

<a id="sym-1326360"></a>

## UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 267 · function

```
void UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl(const TMap<FSMInstanceElementId,FSMInstanceElementId> & ReplacementSMInstanceIds,TArray<FTypedElementHandle> & OutUpdatedElements)
```

AST · строки 267–273

```
269 Вызывает EngineElementsLibraryUtil::ReplaceEditorTypedElementHandles<FSMInstanceElementData, FSMInstanceElementId>(OutUpdatedElements, ReplacementSMInstanceIds, GSMInstanceElementOwnerStore, [](FSMInstanceElementId InSMInstanceElementId, TTypedElementOwner<FSMInstanceElementData>& InOutSMInstanceElement) { InOutSMInstanceElement.GetDataChecked().InstanceElementId = InSMInstanceElementId; }, &UEngineElementsLibrary::DestroySMInstanceElement)
```

<a id="sym-1326361"></a>

## UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl::__anon980eeae90702

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 270 · function

```
UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl::__anon980eeae90702(FSMInstanceElementId InSMInstanceElementId, TTypedElementOwner<FSMInstanceElementData>& InOutSMInstanceElement)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Записывает в InOutSMInstanceElement.GetDataChecked().InstanceElementId значение InSMInstanceElementId
```

<a id="sym-1326362"></a>

## UEngineElementsLibrary::CreateObjectElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 276 · function

```
TTypedElementOwner<FObjectElementData> UEngineElementsLibrary::CreateObjectElement(const UObject * InObject)
```

AST · строки 276–284

```
278 Объявляет — TTypedElementOwner<FObjectElementData> ObjectElement = EngineElementsLibraryUtil::CreateTypedElement<UObject, FObjectElementData>(InObject, NAME_Object);
279 Если (ObjectElement)
281   Записывает в ObjectElement.GetDataChecked().Object значение const_cast<UObject*>(InObject)
283 Возвращает ObjectElement
```

<a id="sym-1326363"></a>

## UEngineElementsLibrary::DestroyObjectElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 286 · function

```
void UEngineElementsLibrary::DestroyObjectElement(const UObject * InObject,TTypedElementOwner<FObjectElementData> & InOutObjectElement)
```

AST · строки 286–293

```
288 Если (InOutObjectElement)
290   Вызывает checkf(InOutObjectElement.GetDataChecked().Object == InObject, TEXT("Object element was not for this object instance! %s"), *InObject->GetPathName())
291   Вызывает UTypedElementRegistry::GetInstance()->DestroyElement(InOutObjectElement)
```

<a id="sym-1326364"></a>

## UEngineElementsLibrary::CreateEditorObjectElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 296 · function

```
void UEngineElementsLibrary::CreateEditorObjectElement(const UObject * Object)
```

AST · строки 296–299

```
298 Вызывает EngineElementsLibraryUtil::CreateEditorTypedElement<UObject, FObjectElementData>(Object, GObjectElementOwnerStore, &UEngineElementsLibrary::CreateObjectElement)
```

<a id="sym-1326365"></a>

## UEngineElementsLibrary::DestroyEditorObjectElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 301 · function

```
void UEngineElementsLibrary::DestroyEditorObjectElement(const UObject * Object)
```

AST · строки 301–304

```
303 Вызывает EngineElementsLibraryUtil::DestroyEditorTypedElement<UObject, FObjectElementData>(Object, GObjectElementOwnerStore, &UEngineElementsLibrary::DestroyObjectElement)
```

<a id="sym-1326366"></a>

## UEngineElementsLibrary::DestroyUnreachableEditorObjectElements

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 306 · function

```
void UEngineElementsLibrary::DestroyUnreachableEditorObjectElements()
```

AST · строки 306–334

```
308 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
309 Объявляет — auto IsObjectElementUnreachable = [Registry](const TTypedElementOwner<FObjectElementData>& EditorElement) { // In the case we are shutting down, the registry may have already been cleaned up when we get here via UTypedElementRegistry::FinishDestroy, // and our get checked element access will fail. We always return true if the registry is null, so that the elements can be destroyed during shutdown GC. if (!Registry) { return true; } return EditorElement.GetDataChecked().Object->IsUnreachable(); };
321 Объявляет — auto DestroyUnreachableObjectElement = [Registry](TTypedElementOwner<FObjectElementData>&& EditorElement) { if (Registry) { Registry->DestroyElement(EditorElement); } else { EditorElement.Private_DestroyNoRef(); } };
333 Вызывает GObjectElementOwnerStore.UnregisterElementOwners(IsObjectElementUnreachable, DestroyUnreachableObjectElement)
```

<a id="sym-1326367"></a>

## UEngineElementsLibrary::DestroyUnreachableEditorObjectElements::__anon980eeae90802

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 310 · function

```
UEngineElementsLibrary::DestroyUnreachableEditorObjectElements::__anon980eeae90802(const TTypedElementOwner<FObjectElementData>& EditorElement)
```

Лямбда AST · строки 310–319

```
309 Захват лямбды — [Registry]
313 Если (!Registry)
315   Возвращает true
318 Возвращает EditorElement.GetDataChecked().Object->IsUnreachable()
```

<a id="sym-1326368"></a>

## UEngineElementsLibrary::DestroyUnreachableEditorObjectElements::__anon980eeae90902

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 322 · function

```
UEngineElementsLibrary::DestroyUnreachableEditorObjectElements::__anon980eeae90902(TTypedElementOwner<FObjectElementData>&& EditorElement)
```

Лямбда AST · строки 322–331

```
321 Захват лямбды — [Registry]
323 Если (Registry)
325   Вызывает Registry->DestroyElement(EditorElement)
327 Иначе
329   Вызывает EditorElement.Private_DestroyNoRef()
```

<a id="sym-1326369"></a>

## UEngineElementsLibrary::AcquireEditorObjectElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 336 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorObjectElementHandle(const UObject * Object,const bool bAllowCreate)
```

AST · строки 336–339

```
338 Возвращает EngineElementsLibraryUtil::AcquireEditorTypedElementHandle<UObject, FObjectElementData>(Object, GObjectElementOwnerStore, &UEngineElementsLibrary::CreateObjectElement, bAllowCreate)
```

<a id="sym-1326370"></a>

## UEngineElementsLibrary::K2_AcquireEditorObjectElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 341 · function

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorObjectElementHandle(const UObject * Object,const bool bAllowCreate)
```

AST · строки 341–350

```
343 Если (!Object)
345   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot acquire an editor object element handle from a nullptr object."), ELogVerbosity::Error)
346   Возвращает FScriptTypedElementHandle()
349 Возвращает UTypedElementRegistry::GetInstance()->CreateScriptHandle(AcquireEditorObjectElementHandle(Object , bAllowCreate).GetId())
```

<a id="sym-1326371"></a>

## UEngineElementsLibrary::ReplaceEditorObjectElementHandles

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 352 · function

```
void UEngineElementsLibrary::ReplaceEditorObjectElementHandles(const TMap<const UObject *,const UObject * > & ReplacementObjects)
```

AST · строки 352–360

```
354 Объявляет — TArray<FTypedElementHandle> UpdatedElements;
355 Вызывает ReplaceEditorObjectElementHandlesImpl(ReplacementObjects, UpdatedElements)
356 Если (UpdatedElements.Num() > 0)
358   Вызывает UTypedElementRegistry::GetInstance()->OnElementUpdated().Broadcast(UpdatedElements)
```

<a id="sym-1326372"></a>

## UEngineElementsLibrary::CreateActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 363 · function

```
TTypedElementOwner<FActorElementData> UEngineElementsLibrary::CreateActorElement(const AActor * InActor)
```

AST с фрагментами · строки 363–377

```
365 Объявляет — TTypedElementOwner<FActorElementData> ActorElement = EngineElementsLibraryUtil::CreateTypedElement<AActor, FActorElementData>(InActor, NAME_Actor);
366 Если (ActorElement)
368   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActorElement.GetDataChecked().Actor = const_cast<AActor*>(InActor);
370   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ActorElement.GetDataChecked().ActorWeak = const_cast<AActor*>(InActor);
374 Вызывает RegisterActorElement(InActor)
376 Возвращает ActorElement
```

<a id="sym-1326373"></a>

## UEngineElementsLibrary::DestroyActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 379 · function

```
void UEngineElementsLibrary::DestroyActorElement(const AActor * InActor,TTypedElementOwner<FActorElementData> & InOutActorElement)
```

AST · строки 379–389

```
381 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
382 Вызывает UnregisterActorElement(InActor)
384 Если (InOutActorElement)
386   Вызывает checkf(InOutActorElement.GetDataChecked().ActorWeak.GetEvenIfUnreachable() == InActor, TEXT("Actor element was not for this actor instance! %s"), *InActor->GetPathName())
387   Вызывает UTypedElementRegistry::GetInstance()->DestroyElement(InOutActorElement)
```

<a id="sym-1326374"></a>

## UEngineElementsLibrary::RegisterActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 391 · function

```
void UEngineElementsLibrary::RegisterActorElement(const AActor * InActor)
```

AST · строки 391–405

```
393 Объявляет — using namespace UE::Editor::DataStorage;
394 Объявляет — ICompatibilityProvider* Storage = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
395 Объявляет — RowHandle AddedObjectRow = InvalidRowHandle;
396 Если (Storage)
398   Записывает в AddedObjectRow значение Storage->AddCompatibleObject(const_cast<AActor*>(InActor))
399   Объявляет — constexpr bool bIncludeChildActors = false;
400   Вызывает InActor->ForEachComponent(bIncludeChildActors, [&Storage](UActorComponent* Component) { Storage->AddCompatibleObject(const_cast<UActorComponent*>(Component)); })
```

<a id="sym-1326375"></a>

## UEngineElementsLibrary::RegisterActorElement::__anon980eeae90a02

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 401 · function

```
UEngineElementsLibrary::RegisterActorElement::__anon980eeae90a02(UActorComponent* Component)
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [&Storage]
402 Вызывает Storage->AddCompatibleObject(const_cast<UActorComponent*>(Component))
```

<a id="sym-1326376"></a>

## UEngineElementsLibrary::UnregisterActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 407 · function

```
void UEngineElementsLibrary::UnregisterActorElement(const AActor * InActor)
```

AST · строки 407–414

```
409 Объявляет — using namespace UE::Editor::DataStorage;
410 Если (ICompatibilityProvider* Storage = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
412   Вызывает Storage->RemoveCompatibleObject(const_cast<AActor*>(InActor))
```

<a id="sym-1326377"></a>

## UEngineElementsLibrary::CreateEditorActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 417 · function

```
void UEngineElementsLibrary::CreateEditorActorElement(const AActor * Actor)
```

AST · строки 417–423

```
419 Если (Actor->GetLevel())
421   Вызывает EngineElementsLibraryUtil::CreateEditorTypedElement<AActor, FActorElementData>(Actor, GActorElementOwnerStore, &UEngineElementsLibrary::CreateActorElement)
```

<a id="sym-1326378"></a>

## UEngineElementsLibrary::DestroyEditorActorElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 425 · function

```
void UEngineElementsLibrary::DestroyEditorActorElement(const AActor * Actor)
```

AST · строки 425–428

```
427 Вызывает EngineElementsLibraryUtil::DestroyEditorTypedElement<AActor, FActorElementData>(Actor, GActorElementOwnerStore, &UEngineElementsLibrary::DestroyActorElement)
```

<a id="sym-1326379"></a>

## UEngineElementsLibrary::AcquireEditorActorElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 430 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorActorElementHandle(const AActor * Actor,const bool bAllowCreate)
```

AST · строки 430–433

```
432 Возвращает EngineElementsLibraryUtil::AcquireEditorTypedElementHandle<AActor, FActorElementData>(Actor, GActorElementOwnerStore, &UEngineElementsLibrary::CreateActorElement, bAllowCreate)
```

<a id="sym-1326380"></a>

## UEngineElementsLibrary::K2_AcquireEditorActorElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 435 · function

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorActorElementHandle(const AActor * Actor,const bool bAllowCreate)
```

AST · строки 435–444

```
437 Если (!Actor)
439   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot acquire an editor actor element handle from a nullptr actor."), ELogVerbosity::Error)
440   Возвращает FScriptTypedElementHandle()
443 Возвращает UTypedElementRegistry::GetInstance()->CreateScriptHandle(AcquireEditorActorElementHandle(Actor, bAllowCreate).GetId())
```

<a id="sym-1326381"></a>

## UEngineElementsLibrary::ReplaceEditorActorElementHandles

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 446 · function

```
void UEngineElementsLibrary::ReplaceEditorActorElementHandles(const TMap<const AActor *,const AActor * > & ReplacementActors)
```

AST · строки 446–454

```
448 Объявляет — TArray<FTypedElementHandle> UpdatedElements;
449 Вызывает ReplaceEditorActorElementHandlesImpl(ReplacementActors, UpdatedElements)
450 Если (UpdatedElements.Num() > 0)
452   Вызывает UTypedElementRegistry::GetInstance()->OnElementUpdated().Broadcast(UpdatedElements)
```

<a id="sym-1326382"></a>

## UEngineElementsLibrary::CreateComponentElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 457 · function

```
TTypedElementOwner<FComponentElementData> UEngineElementsLibrary::CreateComponentElement(const UActorComponent * InComponent)
```

AST с фрагментами · строки 457–474

```
459 Объявляет — TWeakObjectPtr<UActorComponent> ComponentWeak = const_cast<UActorComponent*>(InComponent);
460 Если (!ComponentWeak.IsValid())
462   Возвращает TTypedElementOwner<FComponentElementData>()
464 Объявляет — TTypedElementOwner<FComponentElementData> ComponentElement = EngineElementsLibraryUtil::CreateTypedElement<UActorComponent, FComponentElementData>(InComponent, NAME_Components);
465 Если (ComponentElement)
467   Объявляет — FComponentElementData& ElementData = ComponentElement.GetDataChecked();
468   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ElementData.Component = const_cast<UActorComponent*>(InComponent);
470   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ElementData.ComponentWeak = const_cast<UActorComponent*>(InComponent);
473 Возвращает ComponentElement
```

<a id="sym-1326383"></a>

## UEngineElementsLibrary::DestroyComponentElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 476 · function

```
void UEngineElementsLibrary::DestroyComponentElement(const UActorComponent * InComponent,TTypedElementOwner<FComponentElementData> & InOutComponentElement)
```

AST · строки 476–483

```
478 Если (InOutComponentElement)
480   Вызывает checkf(InOutComponentElement.GetDataChecked().ComponentWeak.GetEvenIfUnreachable() == InComponent, TEXT("Component element was not for this component instance! %s"), *InComponent->GetPathName())
481   Вызывает UTypedElementRegistry::GetInstance()->DestroyElement(InOutComponentElement)
```

<a id="sym-1326384"></a>

## UEngineElementsLibrary::CreateEditorComponentElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 486 · function

```
void UEngineElementsLibrary::CreateEditorComponentElement(const UActorComponent * Component)
```

AST · строки 486–489

```
488 Вызывает EngineElementsLibraryUtil::CreateEditorTypedElement<UActorComponent, FComponentElementData>(Component, GComponentElementOwnerStore, &UEngineElementsLibrary::CreateComponentElement)
```

<a id="sym-1326385"></a>

## UEngineElementsLibrary::DestroyEditorComponentElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 491 · function

```
void UEngineElementsLibrary::DestroyEditorComponentElement(const UActorComponent * Component)
```

AST · строки 491–494

```
493 Вызывает EngineElementsLibraryUtil::DestroyEditorTypedElement<UActorComponent, FComponentElementData>(Component, GComponentElementOwnerStore, &UEngineElementsLibrary::DestroyComponentElement)
```

<a id="sym-1326386"></a>

## UEngineElementsLibrary::AcquireEditorComponentElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 496 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorComponentElementHandle(const UActorComponent * Component,const bool bAllowCreate)
```

AST · строки 496–499

```
498 Возвращает EngineElementsLibraryUtil::AcquireEditorTypedElementHandle<UActorComponent, FComponentElementData>(Component, GComponentElementOwnerStore, &UEngineElementsLibrary::CreateComponentElement, bAllowCreate)
```

<a id="sym-1326387"></a>

## UEngineElementsLibrary::K2_AcquireEditorComponentElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 501 · function

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorComponentElementHandle(const UActorComponent * Component,const bool bAllowCreate)
```

AST · строки 501–510

```
503 Если (!Component)
505   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot acquire an editor component element handle from a nullptr component."), ELogVerbosity::Error)
506   Возвращает FScriptTypedElementHandle()
509 Возвращает UTypedElementRegistry::GetInstance()->CreateScriptHandle(AcquireEditorComponentElementHandle(Component, bAllowCreate).GetId())
```

<a id="sym-1326388"></a>

## UEngineElementsLibrary::ReplaceEditorComponentElementHandles

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 512 · function

```
void UEngineElementsLibrary::ReplaceEditorComponentElementHandles(const TMap<const UActorComponent *,const UActorComponent * > & ReplacementComponents)
```

AST · строки 512–520

```
514 Объявляет — TArray<FTypedElementHandle> UpdatedElements;
515 Вызывает ReplaceEditorComponentElementHandlesImpl(ReplacementComponents, UpdatedElements)
516 Если (UpdatedElements.Num() > 0)
518   Вызывает UTypedElementRegistry::GetInstance()->OnElementUpdated().Broadcast(UpdatedElements)
```

<a id="sym-1326389"></a>

## UEngineElementsLibrary::CreateSMInstanceElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 523 · function

```
TTypedElementOwner<FSMInstanceElementData> UEngineElementsLibrary::CreateSMInstanceElement(const FSMInstanceId & InSMInstanceId)
```

AST · строки 523–528

```
525 Объявляет — const FSMInstanceElementId SMInstanceElementId = FSMInstanceElementIdMap::Get().GetSMInstanceElementIdFromSMInstanceId(InSMInstanceId);
526 Вызывает checkf(SMInstanceElementId, TEXT("Static Mesh Instance Index failed to map to a valid Static Mesh Instance Element ID!"))
527 Возвращает CreateSMInstanceElementImpl(InSMInstanceId, SMInstanceElementId)
```

<a id="sym-1326390"></a>

## UEngineElementsLibrary::CreateSMInstanceElementImpl

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 530 · function

```
TTypedElementOwner<FSMInstanceElementData> UEngineElementsLibrary::CreateSMInstanceElementImpl(const FSMInstanceId & InSMInstanceId,const FSMInstanceElementId & InSMInstanceElementId)
```

AST · строки 530–547

```
532 Вызывает checkf(InSMInstanceId.ISMComponent == InSMInstanceElementId.ISMComponent, TEXT("Component mismatch in IDs!"))
534 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
536 Объявляет — TTypedElementOwner<FSMInstanceElementData> SMInstanceElement;
537 Если (ensureAlways(Registry) && SMInstanceElementDataUtil::SMInstanceElementsEnabled() && SMInstanceElementDataUtil::GetSMInstanceManager(InSMInstanceId))
539   Записывает в SMInstanceElement значение Registry->CreateElement<FSMInstanceElementData>(NAME_SMInstance)
540   Если (SMInstanceElement)
542     Записывает в SMInstanceElement.GetDataChecked().InstanceElementId значение InSMInstanceElementId
546 Возвращает SMInstanceElement
```

<a id="sym-1326391"></a>

## UEngineElementsLibrary::DestroySMInstanceElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 549 · function

```
void UEngineElementsLibrary::DestroySMInstanceElement(const FSMInstanceElementId & InSMInstanceElementId,TTypedElementOwner<FSMInstanceElementData> & InOutSMInstanceElement)
```

AST · строки 549–556

```
551 Если (InOutSMInstanceElement)
553   Вызывает checkf(InOutSMInstanceElement.GetDataChecked().InstanceElementId == InSMInstanceElementId, TEXT("Static Mesh Instance element was not for this instance! %s"), *InSMInstanceElementId.ISMComponent->GetPathName())
554   Вызывает UTypedElementRegistry::GetInstance()->DestroyElement(InOutSMInstanceElement)
```

<a id="sym-1326392"></a>

## UEngineElementsLibrary::CreateEditorSMInstanceElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 559 · function

```
void UEngineElementsLibrary::CreateEditorSMInstanceElement(const FSMInstanceId & SMInstanceId)
```

AST · строки 559–567

```
561 Если (GIsEditor)
563   Объявляет — const FSMInstanceElementId SMInstanceElementId = FSMInstanceElementIdMap::Get().GetSMInstanceElementIdFromSMInstanceId(SMInstanceId);
564   Вызывает checkf(SMInstanceElementId, TEXT("Static Mesh Instance Index failed to map to a valid Static Mesh Instance Element ID!"))
565   Вызывает GSMInstanceElementOwnerStore.RegisterElementOwner(SMInstanceElementId, CreateSMInstanceElementImpl(SMInstanceId, SMInstanceElementId))
```

<a id="sym-1326393"></a>

## UEngineElementsLibrary::DestroyEditorSMInstanceElement

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 569 · function

```
void UEngineElementsLibrary::DestroyEditorSMInstanceElement(const FSMInstanceElementId & SMInstanceElementId)
```

AST · строки 569–575

```
571 Если (TTypedElementOwner<FSMInstanceElementData> SMInstanceElement = GSMInstanceElementOwnerStore.UnregisterElementOwner(SMInstanceElementId))
573   Вызывает DestroySMInstanceElement(SMInstanceElementId, SMInstanceElement)
```

<a id="sym-1326394"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 577 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const UInstancedStaticMeshComponent * ISMComponent,const int32 InstanceIndex,const bool bAllowCreate)
```

AST · строки 577–580

```
579 Возвращает AcquireEditorSMInstanceElementHandle(FSMInstanceId{ const_cast<UInstancedStaticMeshComponent*>(ISMComponent), InstanceIndex }, bAllowCreate)
```

<a id="sym-1326395"></a>

## UEngineElementsLibrary::K2_AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 582 · function

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorSMInstanceElementHandle(const UInstancedStaticMeshComponent * ISMComponent,const int32 InstanceIndex,const bool bAllowCreate)
```

AST · строки 582–602

```
584 Если (!ISMComponent)
586   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot acquire an editor SMInstance element handle from a nullptr ISMComponent."), ELogVerbosity::Error)
587   Возвращает FScriptTypedElementHandle()
590 Если (ISMComponent->GetInstanceCount() <= InstanceIndex || InstanceIndex < 0)
592   Объявляет — FStringFormatOrderedArguments FormatOrderedArguments;
593   Вызывает FormatOrderedArguments.Reserve(2)
594   Вызывает FormatOrderedArguments.Add(InstanceIndex)
595   Вызывает FormatOrderedArguments.Add(ISMComponent->GetInstanceCount())
596   Объявляет — const FString Message = FString::Format(TEXT("Cannot acquire an editor SMInstance element handle from a instance that doesn't exist in the ISMComponent. (InstanceIndex: {0}, Instance Count: {1})"), FormatOrderedArguments);
597   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Error)
598   Возвращает FScriptTypedElementHandle()
601 Возвращает UTypedElementRegistry::GetInstance()->CreateScriptHandle(AcquireEditorSMInstanceElementHandle(ISMComponent, InstanceIndex, bAllowCreate).GetId())
```

<a id="sym-1326396"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 604 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const FSMInstanceId & SMInstanceId,const bool bAllowCreate)
```

AST · строки 604–622

```
606 Если (GIsEditor)
608   Объявляет — const FSMInstanceElementId SMInstanceElementId = FSMInstanceElementIdMap::Get().GetSMInstanceElementIdFromSMInstanceId(SMInstanceId, bAllowCreate);
609   Вызывает checkf(!bAllowCreate || SMInstanceElementId, TEXT("Static Mesh Instance Index failed to map to a valid Static Mesh Instance Element ID!"))
611   Объявляет — TTypedElementOwnerScopedAccess<FSMInstanceElementData> SMInstanceElement = bAllowCreate ? GSMInstanceElementOwnerStore.FindOrRegisterElementOwner(SMInstanceElementId, [&SMInstanceId, &SMInstanceElementId]() { return CreateSMInstanceElementImpl(SMInstanceId, SMInstanceElementId); }) : GSMInstanceElementOwnerStore.FindElementOwner(SMInstanceElementId);
615   Если (SMInstanceElement)
617     Возвращает SMInstanceElement->AcquireHandle()
621 Возвращает FTypedElementHandle()
```

<a id="sym-1326397"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle::__anon980eeae90b02

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 612 · function

```
UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle::__anon980eeae90b02()
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — [&SMInstanceId, &SMInstanceElementId]
612 Возвращает CreateSMInstanceElementImpl(SMInstanceId, SMInstanceElementId)
```

<a id="sym-1326398"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 624 · function

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const FSMInstanceElementId & SMInstanceElementId)
```

AST · строки 624–637

```
626 Если (GIsEditor)
628   Объявляет — TTypedElementOwnerScopedAccess<FSMInstanceElementData> SMInstanceElement = GSMInstanceElementOwnerStore.FindElementOwner(SMInstanceElementId);
630   Если (SMInstanceElement)
632     Возвращает SMInstanceElement->AcquireHandle()
636 Возвращает FTypedElementHandle()
```

<a id="sym-1326399"></a>

## UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles

Source/Runtime/Engine/Private/Elements/Framework/EngineElementsLibrary.cpp, строка 639 · function

```
void UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles(const TMap<FSMInstanceId,FSMInstanceId> & ReplacementSMInstanceIds)
```

AST · строки 639–661

```
641 Объявляет — TMap<FSMInstanceElementId, FSMInstanceElementId> PotentialSMInstanceReplacements;
642 Вызывает PotentialSMInstanceReplacements.Reserve(ReplacementSMInstanceIds.Num())
644 Объявляет — FSMInstanceElementIdMap& SMInstanceElementIdMap = FSMInstanceElementIdMap::Get();
645 Перебор — for (const TTuple<FSMInstanceId, FSMInstanceId>& ReplacementSMInstanceIdPair : ReplacementSMInstanceIds)
648   Если (FSMInstanceElementId OldSMInstanceElementId = SMInstanceElementIdMap.GetSMInstanceElementIdFromSMInstanceId(ReplacementSMInstanceIdPair.Key, /*bAllowCreate*/false))
650     Объявляет — FSMInstanceElementId NewSMInstanceElementId = SMInstanceElementIdMap.GetSMInstanceElementIdFromSMInstanceId(ReplacementSMInstanceIdPair.Value, /*bAllowCreate*/true);
651     Вызывает PotentialSMInstanceReplacements.Add(MoveTemp(OldSMInstanceElementId), MoveTemp(NewSMInstanceElementId))
655 Объявляет — TArray<FTypedElementHandle> UpdatedElements;
656 Вызывает ReplaceEditorSMInstanceElementHandlesImpl(PotentialSMInstanceReplacements, UpdatedElements)
657 Если (UpdatedElements.Num() > 0)
659   Вызывает UTypedElementRegistry::GetInstance()->OnElementUpdated().Broadcast(UpdatedElements)
```

<a id="sym-1326400"></a>

## TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 25 · function

```
bool TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled()
```

Результат определяет оператор != для левого операнда GEnableElementsCopyAndPaste и правого операнда 0.

AST · строки 25–28

```
27 Возвращает GEnableElementsCopyAndPaste != 0
```

<a id="sym-1326401"></a>

## FTypedElementCommonActionsCustomization::DeleteElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 30 · function

```
bool FTypedElementCommonActionsCustomization::DeleteElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

Возвращает результат InWorldInterface->DeleteElements с аргументами InElementHandles, InWorld, InSelectionSet, InDeletionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает InWorldInterface->DeleteElements(InElementHandles, InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1326402"></a>

## FTypedElementCommonActionsCustomization::DuplicateElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 35 · function

```
void FTypedElementCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

Передаёт управление InWorldInterface->DuplicateElements с аргументами InElementHandles, InWorld, InLocationOffset, OutNewElements. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает InWorldInterface->DuplicateElements(InElementHandles, InWorld, InLocationOffset, OutNewElements)
```

<a id="sym-1326403"></a>

## FTypedElementCommonActionsCustomization::IsCopyCapable

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 40 · function

```
bool FTypedElementCommonActionsCustomization::IsCopyCapable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-1326404"></a>

## FTypedElementCommonActionsCustomization::CanCopyElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 45 · function

```
bool FTypedElementCommonActionsCustomization::CanCopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles)
```

AST · строки 45–58

```
49 Объявляет — bool bCanCopy = !InElementHandles.IsEmpty();
50 Перебор — for (const FTypedElementHandle& Handle : InElementHandles)
52   Если (!InWorldInterface->CanCopyElement(Handle))
54     Возвращает false
57 Возвращает bCanCopy
```

<a id="sym-1326405"></a>

## FTypedElementCommonActionsCustomization::CanDuplicateElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 60 · function

```
bool FTypedElementCommonActionsCustomization::CanDuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles) const
```

AST · строки 60–71

```
62 Перебор — for (const FTypedElementHandle& Handle : InElementHandles)
64   Если (!InWorldInterface->CanDuplicateElement(Handle))
66     Возвращает false
70 Возвращает true
```

<a id="sym-1326406"></a>

## FTypedElementCommonActionsCustomization::CopyElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 73 · function

```
void FTypedElementCommonActionsCustomization::CopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

Передаёт управление InWorldInterface->CopyElements с аргументами InElementHandles, Out. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает InWorldInterface->CopyElements(InElementHandles, Out)
```

<a id="sym-1326407"></a>

## FTypedElementCommonActionsCustomization::CutElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 78 · function

```
void FTypedElementCommonActionsCustomization::CutElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions,FOutputDevice & Out)
```

AST · строки 78–84

```
82 Вызывает CopyElements(InWorldInterface, InElementHandles, Out)
83 Вызывает DeleteElements(InWorldInterface, InElementHandles, InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1326408"></a>

## FTypedElementCommonActionsCustomization::GetPasteImporter

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 86 · function

```
TSharedPtr<FWorldElementPasteImporter> FTypedElementCommonActionsCustomization::GetPasteImporter(ITypedElementWorldInterface * InWorldInterface,const FTypedElementListConstPtr & InSelectedHandles,UWorld * InWorld)
```

Возвращает результат InWorldInterface->GetPasteImporter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает InWorldInterface->GetPasteImporter()
```

<a id="sym-1326409"></a>

## UTypedElementCommonActions::DeleteSelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 91 · function

```
bool UTypedElementCommonActions::DeleteSelectedElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementDeletionOptions & DeletionOptions)
```

AST · строки 91–107

```
93 Если (!SelectionSet)
95   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
96   Возвращает false
99 Если (!World)
101   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
102   Возвращает false
105 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
106 Возвращает DeleteNormalizedElements(NormalizedElements, World, SelectionSet, DeletionOptions)
```

<a id="sym-1326410"></a>

## UTypedElementCommonActions::DeleteNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 109 · function

```
bool UTypedElementCommonActions::DeleteNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,UTypedElementSelectionSet * SelectionSet,const FTypedElementDeletionOptions & DeletionOptions)
```

AST · строки 109–133

```
111 Объявляет — bool bSuccess = false;
113 Если (ElementListPtr)
115   Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToDeleteByType;
116   Вызывает TypedElementUtil::BatchElementsByType(ElementListPtr.ToSharedRef(), ElementsToDeleteByType)
118   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
119   Объявляет — UTypedElementRegistry::FDisableElementDestructionOnGC GCGuard(Registry);
121   Перебор — for (const auto& ElementsByTypePair : ElementsToDeleteByType)
123     Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(ElementsByTypePair.Key);
124     Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(ElementsByTypePair.Key);
125     Если (CommonActionsCustomization && WorldInterface)
127       Обновляет bSuccess операцией |= с CommonActionsCustomization->DeleteElements(WorldInterface, ElementsByTypePair.Value, World, SelectionSet, DeletionOptions)
132 Возвращает bSuccess
```

<a id="sym-1326411"></a>

## UTypedElementCommonActions::DuplicateSelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 135 · function

```
TArray<FTypedElementHandle> UTypedElementCommonActions::DuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet,UWorld * World,const FVector & LocationOffset)
```

AST · строки 135–139

```
137 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions().SetNameForTEDSIntegration(SelectionSet->GetNameForTedsIntegration()));
138 Возвращает DuplicateNormalizedElements(NormalizedElements, World, LocationOffset)
```

<a id="sym-1326412"></a>

## UTypedElementCommonActions::CanDuplicateSelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 141 · function

```
bool UTypedElementCommonActions::CanDuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet)
```

AST · строки 141–169

```
143 Если (SelectionSet)
145   Если (SelectionSet->GetNumSelectedElements() == 0)
148     Возвращает true
150   Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToDuplicateByType;
151   Вызывает TypedElementUtil::BatchElementsByType(SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions().SetNameForTEDSIntegration(SelectionSet->GetNameForTedsIntegration())), ElementsToDuplicateByType)
153   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
154   Перебор — for (const auto& ElementsByTypePair : ElementsToDuplicateByType)
156     Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(ElementsByTypePair.Key);
157     Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(ElementsByTypePair.Key);
158     Если (CommonActionsCustomization && WorldInterface)
160       Если (!CommonActionsCustomization->CanDuplicateElements(WorldInterface, ElementsByTypePair.Value))
162         Возвращает false
168 Возвращает true
```

<a id="sym-1326413"></a>

## UTypedElementCommonActions::DuplicateNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 171 · function

```
TArray<FTypedElementHandle> UTypedElementCommonActions::DuplicateNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,const FVector & LocationOffset)
```

AST · строки 171–194

```
173 Объявляет — TArray<FTypedElementHandle> NewElements;
174 Если (ElementListPtr)
176   Вызывает NewElements.Reserve(ElementListPtr->Num())
178   Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToDuplicateByType;
179   Вызывает TypedElementUtil::BatchElementsByType(ElementListPtr.ToSharedRef(), ElementsToDuplicateByType)
181   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
182   Перебор — for (const auto& ElementsByTypePair : ElementsToDuplicateByType)
184     Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(ElementsByTypePair.Key);
185     Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(ElementsByTypePair.Key);
186     Если (CommonActionsCustomization && WorldInterface)
188       Вызывает CommonActionsCustomization->DuplicateElements(WorldInterface, ElementsByTypePair.Value, World, LocationOffset, NewElements)
193 Возвращает NewElements
```

<a id="sym-1326414"></a>

## UTypedElementCommonActions::CanCopySelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 196 · function

```
FTypedElementCommonActions_CopyPasteCapability UTypedElementCommonActions::CanCopySelectedElements(const UTypedElementSelectionSet * SelectionSet)
```

AST · строки 196–238

```
198 Если (SelectionSet == nullptr)
200   Возвращает FTypedElementCommonActions_CopyPasteCapability()
203 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
205 Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToCopyByType;
206 Вызывает TypedElementUtil::BatchElementsByType(NormalizedElements, ElementsToCopyByType)
208 Если (ElementsToCopyByType.IsEmpty())
210   Возвращает FTypedElementCommonActions_CopyPasteCapability()
213 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
215 Объявляет — bool bCapable = true;
216 Объявляет — bool bAllowed = true;
217 Перебор — for (const TPair<FTypedHandleTypeId, TArray<FTypedElementHandle>>& ElementsByTypePair : ElementsToCopyByType)
219   Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(ElementsByTypePair.Key);
220   Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(ElementsByTypePair.Key);
221   Если (CommonActionsCustomization && WorldInterface)
223     Записывает в bCapable значение bCapable && CommonActionsCustomization->IsCopyCapable()
224     Записывает в bAllowed значение bAllowed && CommonActionsCustomization->CanCopyElements(WorldInterface, ElementsByTypePair.Value)
226   Иначе
228     Записывает в bCapable значение false
229     Записывает в bAllowed значение false
230     Выходит из ближайшего цикла или switch — break;
233 Возвращает FTypedElementCommonActions_CopyPasteCapability { .bCapable = bCapable, .bAllowed = bAllowed, }
```

<a id="sym-1326415"></a>

## UTypedElementCommonActions::CopySelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 240 · function

```
bool UTypedElementCommonActions::CopySelectedElements(UTypedElementSelectionSet * SelectionSet)
```

AST · строки 240–250

```
242 Если (!SelectionSet)
244   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
245   Возвращает false
248 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
249 Возвращает CopyNormalizedElements(NormalizedElements)
```

<a id="sym-1326416"></a>

## UTypedElementCommonActions::CopySelectedElementsToString

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 252 · function

```
bool UTypedElementCommonActions::CopySelectedElementsToString(UTypedElementSelectionSet * SelectionSet,FString & OutputString)
```

AST · строки 252–262

```
254 Если (!SelectionSet)
256   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
257   Возвращает false
260 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
261 Возвращает CopyNormalizedElements(NormalizedElements, &OutputString)
```

<a id="sym-1326417"></a>

## UTypedElementCommonActions::CopyNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 264 · function

```
bool UTypedElementCommonActions::CopyNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,FString * OptionalOutputString)
```

AST · строки 264–272

```
266 Возвращает CutOrCopyNormalizedElements(ElementListPtr, OptionalOutputString, [] (FTypedElementCommonActionsCustomization& CommonActionsCustomization, ITypedElementWorldInterface& WorldInterface, const TArray<FTypedElementHandle>& ElementsIn, FStringOutputDevice& Output) { CommonActionsCustomization.CopyElements(&WorldInterface, ElementsIn, Output); })
```

<a id="sym-1326418"></a>

## UTypedElementCommonActions::CopyNormalizedElements::__anon2c4b7c0b0102

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 269 · function

```
UTypedElementCommonActions::CopyNormalizedElements::__anon2c4b7c0b0102(FTypedElementCommonActionsCustomization& CommonActionsCustomization, ITypedElementWorldInterface& WorldInterface, const TArray<FTypedElementHandle>& ElementsIn, FStringOutputDevice& Output)
```

Лямбда AST · строки 269–271

```
266 Захват лямбды — []
270 Вызывает CommonActionsCustomization.CopyElements(&WorldInterface, ElementsIn, Output)
```

<a id="sym-1326419"></a>

## UTypedElementCommonActions::CutOrCopyNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 274 · function

```
bool UTypedElementCommonActions::CutOrCopyNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,FString * OptionalOutputString,TFunctionRef<void (FTypedElementCommonActionsCustomization & CommonActionsCustomization,ITypedElementWorldInterface & WorldInterface,const TArray<FTypedElementHandle> & ElementsIn,FStringOutputDevice & Output)> CutOrCopy)
```

AST с фрагментами · строки 274–323

```
278 Если (!ElementListPtr)
280   Возвращает false
283 Объявляет — FStringOutputDevice Out;
285 Объявляет — TMap<FTypedHandleTypeId, TArray<FTypedElementHandle>> ElementsToCopyByType;
286 Вызывает TypedElementUtil::BatchElementsByType(ElementListPtr.ToSharedRef(), ElementsToCopyByType)
288 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
289 Перебор — for (const TPair<FTypedHandleTypeId, TArray<FTypedElementHandle>>& ElementsByTypePair : ElementsToCopyByType)
292   Объявляет — FStringOutputDevice ElementsOut;
294   Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(ElementsByTypePair.Key);
295   Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(ElementsByTypePair.Key);
296   Если (CommonActionsCustomization && WorldInterface)
298     Вызывает CutOrCopy(*CommonActionsCustomization, *WorldInterface, ElementsByTypePair.Value, ElementsOut)
300   Если (ElementsOut.IsEmpty())
302     Переходит к следующей итерации — continue;
305   Объявляет — FName ElementName = Registry->GetRegisteredElementTypeName(ElementsByTypePair.Key);
306   Вызывает Out.Logf(TEXT("Begin ElementGroup Type=%s") LINE_TERMINATOR, *ElementName.ToString())
307   Вызывает Out.Append(ElementsOut)
308   Вызывает Out.Logf(TEXT("End ElementGroup") LINE_TERMINATOR)
311 Объявляет — bool bHasExportedSomething = !Out.IsEmpty();
313 Если (OptionalOutputString)
315   Записывает в *OptionalOutputString значение MoveTemp(Out)
317 Иначе
319   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Out)
322 Возвращает bHasExportedSomething
```

<a id="sym-1326420"></a>

## UTypedElementCommonActions::CutSelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 325 · function

```
bool UTypedElementCommonActions::CutSelectedElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementDeletionOptions & DeletionOptions,FString * OptionalOutputString)
```

AST · строки 325–335

```
328 Если (!SelectionSet || !World)
330   Возвращает false
333 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
334 Возвращает CutNormalizedElements(NormalizedElements, World, SelectionSet, DeletionOptions, OptionalOutputString)
```

<a id="sym-1326421"></a>

## UTypedElementCommonActions::CutNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 337 · function

```
bool UTypedElementCommonActions::CutNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & DeletionOptions,FString * OptionalOutputString)
```

AST · строки 337–346

```
340 Возвращает CutOrCopyNormalizedElements(ElementListPtr, OptionalOutputString, [World, InSelectionSet, &DeletionOptions] (FTypedElementCommonActionsCustomization& CommonActionsCustomization, ITypedElementWorldInterface& WorldInterface, const TArray<FTypedElementHandle>& ElementsIn, FStringOutputDevice& Output) { CommonActionsCustomization.CutElements(&WorldInterface, ElementsIn, World, InSelectionSet, DeletionOptions, Output); })
```

<a id="sym-1326422"></a>

## UTypedElementCommonActions::CutNormalizedElements::__anon2c4b7c0b0202

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 343 · function

```
UTypedElementCommonActions::CutNormalizedElements::__anon2c4b7c0b0202(FTypedElementCommonActionsCustomization& CommonActionsCustomization, ITypedElementWorldInterface& WorldInterface, const TArray<FTypedElementHandle>& ElementsIn, FStringOutputDevice& Output)
```

Лямбда AST · строки 343–345

```
340 Захват лямбды — [World, InSelectionSet, &DeletionOptions]
344 Вызывает CommonActionsCustomization.CutElements(&WorldInterface, ElementsIn, World, InSelectionSet, DeletionOptions, Output)
```

<a id="sym-1326423"></a>

## UTypedElementCommonActions::ParsePasteTextAndCreateImporters

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 348 · function

```
TArray<TPair<TSharedRef<FWorldElementPasteImporter>,FStringView>> UTypedElementCommonActions::ParsePasteTextAndCreateImporters(const FTypedElementPasteOptions & PasteOptions,const FString & InputString,UTypedElementRegistry * Registry,const FTypedElementListConstPtr & ElementListPtr,UWorld * World)
```

AST · строки 348–457

```
355 Объявляет — const TCHAR* StringToImport = *InputString;
357 Объявляет — TArray<TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>> ImportersAndText;
360 Объявляет — const TCHAR** CurrentPosInString = &StringToImport;
362 Объявляет — FStringView* CurrentBlock = nullptr;
363 Объявляет — const TCHAR* StartOfBlock = nullptr;
364 Объявляет — FString LookingForEndTag;
365 Объявляет — FStringView Line;
366 Объявляет — const TCHAR* BeginChars = TEXT("Begin ");
367 Объявляет — const int32 BeginCharsLen = FCString::Strlen(BeginChars);
368 Объявляет — TCHAR Buffer[NAME_SIZE];
369 Объявляет — const TCHAR* TypedElementChar = TEXT("ElementGroup");
371 Цикл с условием — while (FParse::Line(CurrentPosInString, Line))
373   Если (!LookingForEndTag.IsEmpty())
375     Если (Line.StartsWith(LookingForEndTag))
377       Если (CurrentBlock)
379         Записывает в (*CurrentBlock) значение MakeStringView(StartOfBlock, int32((Line.GetData() + Line.Len()) - StartOfBlock))
381       Вызывает LookingForEndTag.Reset()
384   Иначе
384     Если (Line.StartsWith(BeginChars))
386       Объявляет — const TCHAR* PositionInLine = Line.GetData() + BeginCharsLen;
387       Если (FParse::Token(PositionInLine, Buffer, NAME_SIZE, false))
389         Если (FCString::Strcmp(TypedElementChar, Buffer) == 0)
392           Цикл с условием — while(PositionInLine[0] == TEXT(' '))
394             Операция — ++PositionInLine
397           Объявляет — FName TypeName;
398           Если (!FParse::Value(PositionInLine, TEXT("Type="), TypeName))
400             Переходит к следующей итерации — continue;
402           Объявляет — FTypedHandleTypeId TypeID = Registry->GetRegisteredElementTypeId(TypeName);
403           Если (TypeID == 0)
405             Переходит к следующей итерации — continue;
407           Объявляет — ITypedElementWorldInterface* WorldInterface = Registry->GetElementInterface<ITypedElementWorldInterface>(TypeID);
408           Если (!WorldInterface)
410             Переходит к следующей итерации — continue;
412           Объявляет — FTypedElementCommonActionsCustomization* CommonActionsCustomization = GetInterfaceCustomizationByTypeId(TypeID);
413           Если (CommonActionsCustomization == nullptr)
416             Переходит к следующей итерации — continue;
418           Объявляет — TSharedPtr<FWorldElementPasteImporter> Importer = CommonActionsCustomization->GetPasteImporter(WorldInterface, ElementListPtr, World);
419           Если (!Importer)
421             Переходит к следующей итерации — continue;
423           Записывает в StartOfBlock значение Line.GetData()
424           Объявляет — TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair = ImportersAndText.Add_GetRef( TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>(Importer.ToSharedRef(), FStringView()) );
427           Записывает в CurrentBlock значение &Pair.Value
429           Записывает в LookingForEndTag значение FString::Printf(TEXT("End %s"), Buffer)
431         Иначе
433           Объявляет — FStringView BufferView(Buffer);
434           Если (const TFunction<TSharedRef<FWorldElementPasteImporter> ()>* GetImporterFunction = PasteOptions.ExtraCustomImport.Find(BufferView))
436             Записывает в StartOfBlock значение Line.GetData()
437             Объявляет — TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair = ImportersAndText.Add_GetRef( TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>((*GetImporterFunction)(), FStringView()) );
440             Записывает в CurrentBlock значение &Pair.Value
442             Записывает в LookingForEndTag значение FString::Printf(TEXT("End %s"), Buffer)
450 Объявляет — const int32 LastInRange = Algo::StableRemoveIf(ImportersAndText, [](TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair) { return Pair.Value.IsEmpty(); });
454 Вызывает ImportersAndText.SetNum(LastInRange)
456 Возвращает ImportersAndText
```

<a id="sym-1326424"></a>

## UTypedElementCommonActions::ParsePasteTextAndCreateImporters::__anon2c4b7c0b0302

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 451 · function

```
UTypedElementCommonActions::ParsePasteTextAndCreateImporters::__anon2c4b7c0b0302(TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — []
452 Возвращает Pair.Value.IsEmpty()
```

<a id="sym-1326425"></a>

## UTypedElementCommonActions::CanPasteElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 459 · function

```
FTypedElementCommonActions_CopyPasteCapability UTypedElementCommonActions::CanPasteElements(const FTypedElementPasteOptions & PasteOptions,const FString * OptionalInputString)
```

AST · строки 459–504

```
463 Объявляет — FString ClipboardString;
464 Если (!OptionalInputString)
466   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardString)
469 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
470 Объявляет — TArray<TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>> ImportersAndText;
472 Объявляет — const FTypedElementListConstPtr ElementListPtr;
473 Объявляет — UWorld* World = nullptr;
475 Записывает в ImportersAndText значение ParsePasteTextAndCreateImporters( PasteOptions, OptionalInputString ? *OptionalInputString : ClipboardString, Registry, ElementListPtr, World)
488 Если (ImportersAndText.IsEmpty())
490   Возвращает FTypedElementCommonActions_CopyPasteCapability { .bCapable = false, .bAllowed = false }
496 Иначе
498   Возвращает FTypedElementCommonActions_CopyPasteCapability { .bCapable = true, .bAllowed = true }
```

<a id="sym-1326426"></a>

## UTypedElementCommonActions::PasteElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 506 · function

```
TArray<FTypedElementHandle> UTypedElementCommonActions::PasteElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString * OptionalInputString)
```

AST · строки 506–510

```
508 Объявляет — FTypedElementListRef NormalizedElements = SelectionSet->GetNormalizedSelection(FTypedElementSelectionNormalizationOptions());
509 Возвращает PasteNormalizedElements(NormalizedElements, World, PasteOption, OptionalInputString)
```

<a id="sym-1326427"></a>

## UTypedElementCommonActions::PasteNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 512 · function

```
TArray<FTypedElementHandle> UTypedElementCommonActions::PasteNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,const FTypedElementPasteOptions & PasteOptions,const FString * OptionalInputString)
```

AST с фрагментами · строки 512–595

```
514 Вызывает check(World)
516 Объявляет — FString ClipboardString;
517 Объявляет — const TCHAR* StringToImport;
518 Если (OptionalInputString)
520   Записывает в StringToImport значение **OptionalInputString
522 Иначе
524   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardString)
525   Записывает в StringToImport значение *ClipboardString
528 Объявляет — UTypedElementRegistry* Registry = ElementListPtr->GetRegistry();
529 Объявляет — TArray<TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>> ImportersAndText;
531 Записывает в ImportersAndText значение ParsePasteTextAndCreateImporters( PasteOptions, OptionalInputString ? *OptionalInputString : ClipboardString, Registry, ElementListPtr, World)
538 Объявляет — TArray<FTypedElementHandle> PastedHandles;
542 Объявляет — TMap<FString, UObject*> ExportedPathToObjectCreated;
543 Перебор — for (TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair : ImportersAndText)
545   Объявляет — FWorldElementPasteImporter::FContext Context;
546   Записывает в Context.CurrentSelection значение ElementListPtr
547   Записывает в Context.World значение World
548   Записывает в Context.Text значение Pair.Value
549   Записывает в Context.PasteUnder значение PasteOptions.PasteUnder.Get(FTypedElementHandle())
550   Вызывает Pair.Key->Import(Context)
553 Перебор — for (TPair<TSharedRef<FWorldElementPasteImporter>, FStringView>& Pair : ImportersAndText)
555   Вызывает PastedHandles.Append(Pair.Key->GetImportedElements())
560 Если (PasteOptions.bPasteAtLocation)
562   Объявляет — FBox BoundingBox(ForceInit);
564   Объявляет — TArray<TTypedElement<ITypedElementWorldInterface>> WorldElements;
565   Вызывает WorldElements.Reserve(PastedHandles.Num())
566   Перебор — for (const FTypedElementHandle& Handle : PastedHandles)
568     Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle))
570       Объявляет — FTransform WorldTransform;
571       Вызывает WorldElement.GetWorldTransform(WorldTransform)
572       Обновляет BoundingBox операцией += с WorldTransform.GetLocation()
574       Вызывает WorldElements.Add(MoveTemp(WorldElement))
578   Объявляет — FVector Offset = PasteOptions.PasteLocation - BoundingBox.GetCenter();
579   Перебор — for (TTypedElement<ITypedElementWorldInterface> WorldElement : WorldElements)
581     Объявляет — FTransform WorldTransform;
582     Вызывает WorldElement.GetWorldTransform(WorldTransform)
583     Вызывает WorldTransform.SetLocation(WorldTransform.GetLocation() + Offset)
584     Вызывает WorldElement.SetWorldTransform(WorldTransform)
589 Если (PasteOptions.SelectionSetToModify && !PastedHandles.IsEmpty())
591   Вызывает PasteOptions.SelectionSetToModify->SetSelection(PastedHandles, FTypedElementSelectionOptions())
594 Возвращает PastedHandles
```

<a id="sym-1326428"></a>

## UTypedElementCommonActions::DeleteNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 597 · function

```
bool UTypedElementCommonActions::DeleteNormalizedElements(const FScriptTypedElementListProxy ElementList,UWorld * World,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & DeletionOptions)
```

AST · строки 597–613

```
599 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
600 Если (!NativeList)
602   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
603   Возвращает false
606 Если (!World)
608   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
609   Возвращает false
612 Возвращает DeleteNormalizedElements(NativeList, World, InSelectionSet, DeletionOptions)
```

<a id="sym-1326429"></a>

## UTypedElementCommonActions::K2_DuplicateSelectedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 615 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_DuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet,UWorld * World,const FVector & LocationOffset)
```

AST · строки 615–630

```
617 Если (!SelectionSet)
619   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
620   Возвращает {}
623 Если (!World)
625   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
626   Возвращает {}
629 Возвращает TypedElementUtil::ConvertToScriptElementArray(DuplicateSelectedElements(SelectionSet, World, LocationOffset), SelectionSet->GetElementList()->GetRegistry())
```

<a id="sym-1326430"></a>

## UTypedElementCommonActions::DuplicateNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 632 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::DuplicateNormalizedElements(const FScriptTypedElementListProxy ElementList,UWorld * World,const FVector & LocationOffset)
```

AST · строки 632–648

```
634 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
635 Если (!NativeList)
637   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
638   Возвращает {}
641 Если (!World)
643   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
644   Возвращает {}
647 Возвращает TypedElementUtil::ConvertToScriptElementArray(DuplicateNormalizedElements(NativeList, World, LocationOffset), NativeList->GetRegistry())
```

<a id="sym-1326431"></a>

## UTypedElementCommonActions::CopyNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 650 · function

```
bool UTypedElementCommonActions::CopyNormalizedElements(const FScriptTypedElementListProxy & ElementList)
```

AST · строки 650–660

```
652 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
653 Если (!NativeList)
655   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
656   Возвращает {}
659 Возвращает CopyNormalizedElements(NativeList)
```

<a id="sym-1326432"></a>

## UTypedElementCommonActions::CopyNormalizedElementsToString

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 662 · function

```
bool UTypedElementCommonActions::CopyNormalizedElementsToString(const FScriptTypedElementListProxy & ElementList,FString & OutputString)
```

AST · строки 662–672

```
664 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
665 Если (!NativeList)
667   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
668   Возвращает {}
671 Возвращает CopyNormalizedElements(NativeList, &OutputString)
```

<a id="sym-1326433"></a>

## UTypedElementCommonActions::K2_PasteElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 674 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_PasteElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption)
```

AST · строки 674–689

```
676 Если (!SelectionSet)
678   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
679   Возвращает {}
682 Если (!World)
684   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
685   Возвращает {}
688 Возвращает TypedElementUtil::ConvertToScriptElementArray(PasteElements(SelectionSet, World, PasteOption), SelectionSet->GetElementList()->GetRegistry())
```

<a id="sym-1326434"></a>

## UTypedElementCommonActions::PasteElementsFromString

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 691 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::PasteElementsFromString(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString & InputString)
```

AST · строки 691–706

```
693 Если (!SelectionSet)
695   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
696   Возвращает {}
699 Если (!World)
701   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
702   Возвращает {}
705 Возвращает TypedElementUtil::ConvertToScriptElementArray(PasteElements(SelectionSet, World, PasteOption, &InputString), SelectionSet->GetElementList()->GetRegistry())
```

<a id="sym-1326435"></a>

## UTypedElementCommonActions::K2_PasteNormalizedElements

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 708 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_PasteNormalizedElements(const FScriptTypedElementListProxy & ElementList,UWorld * World,const FTypedElementPasteOptions & PasteOption)
```

AST · строки 708–724

```
710 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
711 Если (!NativeList)
713   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
714   Возвращает {}
717 Если (!World)
719   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
720   Возвращает {}
723 Возвращает TypedElementUtil::ConvertToScriptElementArray(PasteNormalizedElements(NativeList, World, PasteOption), NativeList->GetRegistry())
```

<a id="sym-1326436"></a>

## UTypedElementCommonActions::PasteNormalizedElementsFromString

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 726 · function

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::PasteNormalizedElementsFromString(const FScriptTypedElementListProxy & ElementList,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString & InputString)
```

AST · строки 726–742

```
728 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
729 Если (!NativeList)
731   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
732   Возвращает {}
735 Если (!World)
737   Вызывает FFrame::KismetExecutionMessage(TEXT("World is null."), ELogVerbosity::Error)
738   Возвращает {}
741 Возвращает TypedElementUtil::ConvertToScriptElementArray(PasteNormalizedElements(NativeList, World, PasteOption, &InputString), NativeList->GetRegistry())
```

<a id="sym-1326437"></a>

## UTypedElementCommonActions::ResolveCommonActionsElement

Source/Runtime/Engine/Private/Elements/Framework/TypedElementCommonActions.cpp, строка 745 · function

```
FTypedElementCommonActionsElement UTypedElementCommonActions::ResolveCommonActionsElement(const FTypedElementHandle & InElementHandle) const
```

AST · строки 745–750

```
747 Возвращает InElementHandle ? FTypedElementCommonActionsElement(UTypedElementRegistry::GetInstance()->GetElement<ITypedElementWorldInterface>(InElementHandle), GetInterfaceCustomizationByTypeId(InElementHandle.GetId().GetTypeId())) : FTypedElementCommonActionsElement()
```

<a id="sym-1326438"></a>

## ITypedElementWorldInterface::IsElementInConvexVolume

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 14 · function

```
bool ITypedElementWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement)
```

AST · строки 14–27

```
16 Объявляет — FBoxSphereBounds Bounds;
17 Если (GetBounds(Handle, Bounds))
19   Объявляет — bool bIsFullyContained = false;
20   Если (InVolume.IntersectBox(Bounds.Origin, Bounds.BoxExtent, bIsFullyContained))
22     Возвращает !bMustEncompassEntireElement || bIsFullyContained
26 Возвращает false
```

<a id="sym-1326439"></a>

## ITypedElementWorldInterface::IsElementInBox

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 29 · function

```
bool ITypedElementWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement)
```

AST · строки 29–47

```
31 Объявляет — FBoxSphereBounds Bounds;
32 Если (GetBounds(Handle, Bounds))
34   Объявляет — const FBox& ElementBounds = Bounds.GetBox();
39   Если ((!bMustEncompassEntireElement && InBox.Intersect(ElementBounds)) || (bMustEncompassEntireElement && InBox.IsInside(ElementBounds)))
42     Возвращает true
46 Возвращает false
```

<a id="sym-1326440"></a>

## ITypedElementWorldInterface::GetSelectionElementsInConvexVolume

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 49 · function

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 49–61

```
51 Объявляет — UTypedElementRegistry& Registry = GetRegistry();
52 Возвращает GetSelectionElementsFromSelectionFunction(Handle, SelectionArgs, [&InVolume, &Registry](const FTypedElementHandle& ElementHandle, const FWorldSelectionElementArgs& SelectionArgs) -> bool { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry.GetElement<ITypedElementWorldInterface>(ElementHandle)) { return WorldElement.IsElementInConvexVolume(InVolume, SelectionArgs.bMustEncompassEntireElement); } return false; })
```

<a id="sym-1326441"></a>

## ITypedElementWorldInterface::GetSelectionElementsInConvexVolume::__anonea925c200102

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 53 · function

```
bool ITypedElementWorldInterface::GetSelectionElementsInConvexVolume::__anonea925c200102(const FTypedElementHandle& ElementHandle, const FWorldSelectionElementArgs& SelectionArgs)
```

Лямбда AST · строки 53–60

```
52 Захват лямбды — [&InVolume, &Registry]
54 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry.GetElement<ITypedElementWorldInterface>(ElementHandle))
56   Возвращает WorldElement.IsElementInConvexVolume(InVolume, SelectionArgs.bMustEncompassEntireElement)
59 Возвращает false
```

<a id="sym-1326442"></a>

## ITypedElementWorldInterface::GetSelectionElementsInBox

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 63 · function

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsInBox(const FTypedElementHandle & Handle,const FBox & InBox,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 63–75

```
65 Объявляет — UTypedElementRegistry& Registry = GetRegistry();
66 Возвращает GetSelectionElementsFromSelectionFunction(Handle, SelectionArgs, [&InBox, &Registry](const FTypedElementHandle& ElementHandle, const FWorldSelectionElementArgs& SelectionArgs) -> bool { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry.GetElement<ITypedElementWorldInterface>(ElementHandle)) { return WorldElement.IsElementInBox(InBox, SelectionArgs.bMustEncompassEntireElement); } return false; })
```

<a id="sym-1326443"></a>

## ITypedElementWorldInterface::GetSelectionElementsInBox::__anonea925c200202

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 67 · function

```
bool ITypedElementWorldInterface::GetSelectionElementsInBox::__anonea925c200202(const FTypedElementHandle& ElementHandle, const FWorldSelectionElementArgs& SelectionArgs)
```

Лямбда AST · строки 67–74

```
66 Захват лямбды — [&InBox, &Registry]
68 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry.GetElement<ITypedElementWorldInterface>(ElementHandle))
70   Возвращает WorldElement.IsElementInBox(InBox, SelectionArgs.bMustEncompassEntireElement)
73 Возвращает false
```

<a id="sym-1326444"></a>

## ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 77 · function

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

AST · строки 77–139

```
81 Объявляет — TArray<FTypedElementHandle> SelectedSubElements;
82 Объявляет — bool bTryToSelectCurrent = true;
83 Если (TTypedElement<ITypedElementHierarchyInterface> HierarchyElement = GetRegistry().GetElement<ITypedElementHierarchyInterface>(InElementHandle))
85   Объявляет — TArray<FTypedElementHandle> ChildElementHandles;
86   Вызывает HierarchyElement.GetChildElements(ChildElementHandles)
88   Записывает в bTryToSelectCurrent значение ChildElementHandles.IsEmpty()
90   Перебор — for (const FTypedElementHandle& ChildHandle : ChildElementHandles)
92     Если (TTypedElement<ITypedElementWorldInterface> ChildWorldElement = GetRegistry().GetElement<ITypedElementWorldInterface>(ChildHandle))
94       Объявляет — TArray<FTypedElementHandle> ElementsFromChildSelection = ChildWorldElement.GetSelectionElementsFromSelectionFunction(SelectionArgs, SelectionFunction);
95       Если (ElementsFromChildSelection.Num() > 1)
97         Вызывает SelectedSubElements.Reserve(SelectedSubElements.Num() + ElementsFromChildSelection.Num())
100       Перебор — for (const FTypedElementHandle& Handle : ElementsFromChildSelection)
102         Если (Handle == InElementHandle)
104           Возвращает { InElementHandle }
107         Вызывает SelectedSubElements.Add(Handle)
112   Если (!bTryToSelectCurrent && ChildElementHandles == SelectedSubElements)
115     Если (SelectionArgs.SelectionSet)
117       Вызывает SelectedSubElements.Add(SelectionArgs.SelectionSet->GetSelectionElement(InElementHandle, SelectionArgs.SelectionMethod))
119     Иначе
121       Вызывает SelectedSubElements.Add(InElementHandle)
126 Если (bTryToSelectCurrent && SelectionFunction(InElementHandle, SelectionArgs))
128   Если (SelectionArgs.SelectionSet)
130     Вызывает SelectedSubElements.Add(SelectionArgs.SelectionSet->GetSelectionElement(InElementHandle, SelectionArgs.SelectionMethod))
132   Иначе
134     Вызывает SelectedSubElements.Add(InElementHandle)
138 Возвращает SelectedSubElements
```

<a id="sym-1326445"></a>

## ITypedElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 141 · function

```
bool ITypedElementWorldInterface::IsTemplateElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 141–151

```
143 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
144 Если (!NativeHandle)
146   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
147   Возвращает false
150 Возвращает IsTemplateElement(NativeHandle)
```

<a id="sym-1326446"></a>

## ITypedElementWorldInterface::CanEditElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 153 · function

```
bool ITypedElementWorldInterface::CanEditElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 153–163

```
155 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
156 Если (!NativeHandle)
158   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
159   Возвращает false
162 Возвращает CanEditElement(NativeHandle)
```

<a id="sym-1326447"></a>

## ITypedElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 165 · function

```
ULevel * ITypedElementWorldInterface::GetOwnerLevel(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 165–175

```
167 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
168 Если (!NativeHandle)
170   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
171   Возвращает nullptr
174 Возвращает GetOwnerLevel(NativeHandle)
```

<a id="sym-1326448"></a>

## ITypedElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 177 · function

```
UWorld * ITypedElementWorldInterface::GetOwnerWorld(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 177–187

```
179 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
180 Если (!NativeHandle)
182   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
183   Возвращает nullptr
186 Возвращает GetOwnerWorld(NativeHandle)
```

<a id="sym-1326449"></a>

## ITypedElementWorldInterface::GetBounds

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 189 · function

```
bool ITypedElementWorldInterface::GetBounds(const FScriptTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 189–199

```
191 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
192 Если (!NativeHandle)
194   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
195   Возвращает false
198 Возвращает GetBounds(NativeHandle, OutBounds)
```

<a id="sym-1326450"></a>

## ITypedElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 201 · function

```
bool ITypedElementWorldInterface::CanMoveElement(const FScriptTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

AST · строки 201–211

```
203 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
204 Если (!NativeHandle)
206   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
207   Возвращает false
210 Возвращает CanMoveElement(NativeHandle, InWorldType)
```

<a id="sym-1326451"></a>

## ITypedElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 213 · function

```
bool ITypedElementWorldInterface::CanScaleElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 213–223

```
215 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
216 Если (!NativeHandle)
218   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
219   Возвращает false
222 Возвращает CanScaleElement(NativeHandle)
```

<a id="sym-1326452"></a>

## ITypedElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 225 · function

```
bool ITypedElementWorldInterface::GetWorldTransform(const FScriptTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 225–235

```
227 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
228 Если (!NativeHandle)
230   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
231   Возвращает false
234 Возвращает GetWorldTransform(NativeHandle, OutTransform)
```

<a id="sym-1326453"></a>

## ITypedElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 237 · function

```
bool ITypedElementWorldInterface::SetWorldTransform(const FScriptTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 237–247

```
239 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
240 Если (!NativeHandle)
242   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
243   Возвращает false
246 Возвращает SetWorldTransform(NativeHandle, InTransform)
```

<a id="sym-1326454"></a>

## ITypedElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 249 · function

```
bool ITypedElementWorldInterface::GetRelativeTransform(const FScriptTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 249–259

```
251 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
252 Если (!NativeHandle)
254   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
255   Возвращает false
258 Возвращает GetRelativeTransform(NativeHandle, OutTransform)
```

<a id="sym-1326455"></a>

## ITypedElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 261 · function

```
bool ITypedElementWorldInterface::SetRelativeTransform(const FScriptTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 261–271

```
263 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
264 Если (!NativeHandle)
266   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
267   Возвращает false
270 Возвращает SetRelativeTransform(NativeHandle, InTransform)
```

<a id="sym-1326456"></a>

## ITypedElementWorldInterface::GetPivotOffset

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 273 · function

```
bool ITypedElementWorldInterface::GetPivotOffset(const FScriptTypedElementHandle & InElementHandle,FVector & OutPivotOffset)
```

AST · строки 273–283

```
275 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
276 Если (!NativeHandle)
278   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
279   Возвращает false
282 Возвращает GetPivotOffset(NativeHandle, OutPivotOffset)
```

<a id="sym-1326457"></a>

## ITypedElementWorldInterface::SetPivotOffset

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 285 · function

```
bool ITypedElementWorldInterface::SetPivotOffset(const FScriptTypedElementHandle & InElementHandle,const FVector & InPivotOffset)
```

AST · строки 285–295

```
287 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
288 Если (!NativeHandle)
290   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
291   Возвращает false
294 Возвращает SetPivotOffset(NativeHandle, InPivotOffset)
```

<a id="sym-1326458"></a>

## ITypedElementWorldInterface::NotifyMovementStarted

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 298 · function

```
void ITypedElementWorldInterface::NotifyMovementStarted(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 298–308

```
300 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
301 Если (!NativeHandle)
303   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
304   Завершает вызов без значения
307 Вызывает NotifyMovementStarted(NativeHandle)
```

<a id="sym-1326459"></a>

## ITypedElementWorldInterface::NotifyMovementOngoing

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 311 · function

```
void ITypedElementWorldInterface::NotifyMovementOngoing(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 311–321

```
313 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
314 Если (!NativeHandle)
316   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
317   Завершает вызов без значения
320 Вызывает NotifyMovementOngoing(NativeHandle)
```

<a id="sym-1326460"></a>

## ITypedElementWorldInterface::NotifyMovementEnded

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 323 · function

```
void ITypedElementWorldInterface::NotifyMovementEnded(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 323–333

```
325 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
326 Если (!NativeHandle)
328   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
329   Завершает вызов без значения
332 Вызывает NotifyMovementEnded(NativeHandle)
```

<a id="sym-1326461"></a>

## ITypedElementWorldInterface::CanDeleteElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 335 · function

```
bool ITypedElementWorldInterface::CanDeleteElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 335–345

```
337 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
338 Если (!NativeHandle)
340   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
341   Возвращает false
344 Возвращает CanDeleteElement(NativeHandle)
```

<a id="sym-1326462"></a>

## ITypedElementWorldInterface::DeleteElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 347 · function

```
bool ITypedElementWorldInterface::DeleteElement(const FScriptTypedElementHandle & InElementHandle,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 347–369

```
349 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
350 Если (!NativeHandle)
352   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
353   Возвращает false
356 Если (!InWorld)
358   Вызывает FFrame::KismetExecutionMessage(TEXT("InWorld is null"), ELogVerbosity::Error)
359   Возвращает false
362 Если (!InSelectionSet)
364   Вызывает FFrame::KismetExecutionMessage(TEXT("InSelectionSet is null"), ELogVerbosity::Error)
365   Возвращает false
368 Возвращает DeleteElement(NativeHandle, InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1326463"></a>

## ITypedElementWorldInterface::CanDuplicateElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 371 · function

```
bool ITypedElementWorldInterface::CanDuplicateElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 371–381

```
373 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
374 Если (!NativeHandle)
376   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
377   Возвращает false
380 Возвращает CanDuplicateElement(NativeHandle)
```

<a id="sym-1326464"></a>

## ITypedElementWorldInterface::DuplicateElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 383 · function

```
FScriptTypedElementHandle ITypedElementWorldInterface::DuplicateElement(const FScriptTypedElementHandle & InElementHandle,UWorld * InWorld,const FVector & InLocationOffset)
```

AST · строки 383–399

```
385 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
386 Если (!NativeHandle)
388   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
389   Возвращает FScriptTypedElementHandle()
392 Если (!InWorld)
394   Вызывает FFrame::KismetExecutionMessage(TEXT("InWorld is null"), ELogVerbosity::Error)
395   Возвращает FScriptTypedElementHandle()
398 Возвращает GetRegistry().CreateScriptHandle(DuplicateElement(NativeHandle, InWorld, InLocationOffset).GetId())
```

<a id="sym-1326465"></a>

## ITypedElementWorldInterface::CanPromoteElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 401 · function

```
bool ITypedElementWorldInterface::CanPromoteElement(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 401–411

```
403 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
404 Если (!NativeHandle)
406   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
407   Возвращает false
410 Возвращает CanPromoteElement(NativeHandle)
```

<a id="sym-1326466"></a>

## ITypedElementWorldInterface::PromoteElement

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 413 · function

```
FScriptTypedElementHandle ITypedElementWorldInterface::PromoteElement(const FScriptTypedElementHandle & InElementHandle,UWorld * OverrideWorld)
```

AST · строки 413–423

```
415 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
416 Если (!NativeHandle)
418   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
419   Возвращает FScriptTypedElementHandle()
422 Возвращает GetRegistry().CreateScriptHandle(PromoteElement(NativeHandle, OverrideWorld).GetId())
```

<a id="sym-1326467"></a>

## ITypedElementWorldInterface::GetRegistry

Source/Runtime/Engine/Private/Elements/Interfaces/TypedElementWorldInterface.cpp, строка 425 · function

```
class:UTypedElementRegistry & ITypedElementWorldInterface::GetRegistry() const
```

Границы Ctags · строки 425–428

```
427 Возвращает *UTypedElementRegistry::GetInstance()
```

<a id="sym-1326468"></a>

## UObjectElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Private/Elements/Object/ObjectElementAssetDataInterface.cpp, строка 9 · function

```
FAssetData UObjectElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

AST · строки 9–13

```
11 Объявляет — UObject* RawObjectPtr = ObjectElementDataUtil::GetObjectFromHandle(InElementHandle);
12 Возвращает FAssetData(RawObjectPtr)
```

<a id="sym-1326469"></a>

## UObjectElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Private/Elements/Object/ObjectElementCounterInterface.cpp, строка 9 · function

```
void UObjectElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 9–15

```
11 Если (const UObject* Object = ObjectElementDataUtil::GetObjectFromHandle(InElementHandle))
13   Вызывает UObjectElementCounterInterface::IncrementCounterForObjectClass(Object, InOutCounter)
```

<a id="sym-1326470"></a>

## UObjectElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Private/Elements/Object/ObjectElementCounterInterface.cpp, строка 17 · function

```
void UObjectElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 17–23

```
19 Если (const UObject* Object = ObjectElementDataUtil::GetObjectFromHandle(InElementHandle))
21   Вызывает UObjectElementCounterInterface::DecrementCounterForObjectClass(Object, InOutCounter)
```

<a id="sym-1326471"></a>

## UObjectElementCounterInterface::IncrementCounterForObjectClass

Source/Runtime/Engine/Private/Elements/Object/ObjectElementCounterInterface.cpp, строка 25 · function

```
void UObjectElementCounterInterface::IncrementCounterForObjectClass(const UObject * InObject,FTypedElementCounter & InOutCounter)
```

AST · строки 25–29

```
27 Вызывает check(InObject)
28 Вызывает InOutCounter.IncrementCounter(NAME_Class, InObject->GetClass())
```

<a id="sym-1326472"></a>

## UObjectElementCounterInterface::DecrementCounterForObjectClass

Source/Runtime/Engine/Private/Elements/Object/ObjectElementCounterInterface.cpp, строка 31 · function

```
void UObjectElementCounterInterface::DecrementCounterForObjectClass(const UObject * InObject,FTypedElementCounter & InOutCounter)
```

AST · строки 31–35

```
33 Вызывает check(InObject)
34 Вызывает InOutCounter.DecrementCounter(NAME_Class, InObject->GetClass())
```

<a id="sym-1326473"></a>

## UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Private/Elements/Object/ObjectElementData.cpp, строка 7 · prototype

```
UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FObjectElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1326474"></a>

## ObjectElementDataUtil::GetObjectFromHandle

Source/Runtime/Engine/Private/Elements/Object/ObjectElementData.cpp, строка 12 · function

```
UObject * ObjectElementDataUtil::GetObjectFromHandle(const FTypedElementHandle & InHandle,const bool bSilent)
```

AST · строки 12–16

```
14 Объявляет — const FObjectElementData* ObjectElement = InHandle.GetData<FObjectElementData>(bSilent);
15 Возвращает ObjectElement ? ObjectElement->Object : nullptr
```

<a id="sym-1326475"></a>

## ObjectElementDataUtil::GetObjectFromHandleChecked

Source/Runtime/Engine/Private/Elements/Object/ObjectElementData.cpp, строка 18 · function

```
UObject * ObjectElementDataUtil::GetObjectFromHandleChecked(const FTypedElementHandle & InHandle)
```

AST · строки 18–22

```
20 Объявляет — const FObjectElementData& ObjectElement = InHandle.GetDataChecked<FObjectElementData>();
21 Возвращает ObjectElement.Object
```

<a id="sym-1326476"></a>

## UObjectElementObjectInterface::GetObject

Source/Runtime/Engine/Private/Elements/Object/ObjectElementObjectInterface.cpp, строка 8 · function

```
UObject * UObjectElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

Возвращает результат ObjectElementDataUtil::GetObjectFromHandle с аргументами InElementHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает ObjectElementDataUtil::GetObjectFromHandle(InElementHandle)
```

<a id="sym-1326477"></a>

## USMInstanceElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementAssetDataInterface.cpp, строка 11 · function

```
FAssetData USMInstanceElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

AST · строки 11–22

```
13 Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
15   Если (UStaticMesh* StaticMesh = SMInstance.GetISMComponent()->GetStaticMesh())
17     Возвращает FAssetData(StaticMesh)
21 Возвращает FAssetData()
```

<a id="sym-1326478"></a>

## UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 11 · prototype

```
UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FSMInstanceElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1326479"></a>

## SMInstanceElementDataUtil::__anone29bcf010102

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 22 · function

```
SMInstanceElementDataUtil::__anone29bcf010102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 22–25

```
21 Захват лямбды — []
23 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
24 Вызывает SMInstanceElementDataUtil::OnSMInstanceElementsEnabledChanged().Broadcast()
```

<a id="sym-1326480"></a>

## SMInstanceElementDataUtil::OnSMInstanceElementsEnabledChanged

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 28 · function

```
FSimpleMulticastDelegate & SMInstanceElementDataUtil::OnSMInstanceElementsEnabledChanged()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static FSimpleMulticastDelegate OnInstanceElementsEnabledChanged;
31 Возвращает OnInstanceElementsEnabledChanged
```

<a id="sym-1326481"></a>

## SMInstanceElementDataUtil::SMInstanceElementsEnabled

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 34 · function

```
bool SMInstanceElementDataUtil::SMInstanceElementsEnabled()
```

Результат определяет оператор != для левого операнда GEnableSMInstanceElements и правого операнда 0.

AST · строки 34–37

```
36 Возвращает GEnableSMInstanceElements != 0
```

<a id="sym-1326482"></a>

## SMInstanceElementDataUtil::GetSMInstanceManager

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 39 · function

```
ISMInstanceManager * SMInstanceElementDataUtil::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

AST · строки 39–63

```
41 Если (!InstanceId)
43   Возвращает nullptr
46 Если (AActor* OwnerActor = InstanceId.ISMComponent->GetOwner())
49   Если (ISMInstanceManagerProvider* InstanceManagerProvider = Cast<ISMInstanceManagerProvider>(OwnerActor))
51     Возвращает InstanceManagerProvider->GetSMInstanceManager(InstanceId)
55   Если (ISMInstanceManager* InstanceManager = Cast<ISMInstanceManager>(OwnerActor))
57     Возвращает InstanceManager
62 Возвращает InstanceId.ISMComponent
```

<a id="sym-1326483"></a>

## SMInstanceElementDataUtil::GetSMInstanceFromHandle

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 65 · function

```
FSMInstanceManager SMInstanceElementDataUtil::GetSMInstanceFromHandle(const FTypedElementHandle & InHandle,const bool bSilent)
```

AST · строки 65–70

```
67 Объявляет — const FSMInstanceElementData* SMInstanceElement = InHandle.GetData<FSMInstanceElementData>(bSilent);
68 Объявляет — const FSMInstanceId SMInstanceId = SMInstanceElement ? FSMInstanceElementIdMap::Get().GetSMInstanceIdFromSMInstanceElementId(SMInstanceElement->InstanceElementId) : FSMInstanceId();
69 Возвращает FSMInstanceManager(SMInstanceId, GetSMInstanceManager(SMInstanceId))
```

<a id="sym-1326484"></a>

## SMInstanceElementDataUtil::GetSMInstanceFromHandleChecked

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementData.cpp, строка 72 · function

```
FSMInstanceManager SMInstanceElementDataUtil::GetSMInstanceFromHandleChecked(const FTypedElementHandle & InHandle)
```

AST · строки 72–77

```
74 Объявляет — const FSMInstanceElementData& SMInstanceElement = InHandle.GetDataChecked<FSMInstanceElementData>();
75 Объявляет — const FSMInstanceId SMInstanceId = FSMInstanceElementIdMap::Get().GetSMInstanceIdFromSMInstanceElementId(SMInstanceElement.InstanceElementId);
76 Возвращает FSMInstanceManager(SMInstanceId, GetSMInstanceManager(SMInstanceId))
```

<a id="sym-1326485"></a>

## USMInstanceElementHierarchyInterface::GetParentElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementHierarchyInterface.cpp, строка 12 · function

```
FTypedElementHandle USMInstanceElementHierarchyInterface::GetParentElement(const FTypedElementHandle & InElementHandle,const bool bAllowCreate)
```

AST · строки 12–24

```
14 Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
16   Ветка препроцессора — #if WITH_EDITOR
17     Если (UInstancedStaticMeshComponent* ISMComponent = SMInstance.GetISMComponent())
19       Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(ISMComponent, bAllowCreate)
23 Возвращает FTypedElementHandle()
```

<a id="sym-1326486"></a>

## FSMInstanceElementIdMapEntry::FSMInstanceElementIdMapEntry

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 17 · function

```
FSMInstanceElementIdMapEntry::FSMInstanceElementIdMapEntry(FSMInstanceElementIdMap * InOwner,UInstancedStaticMeshComponent * InComponent)
```

AST · строки 17–29

```
18 Инициализирует — : Owner(InOwner) , Component(InComponent)
21 Вызывает checkf(Owner, TEXT("FSMInstanceElementIdMapEntry must be constructed with a valid owner!"))
22 Вызывает checkf(Component, TEXT("FSMInstanceElementIdMapEntry must be constructed with a valid component!"))
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в Transactor значение NewObject<USMInstanceElementIdMapTransactor>(GetTransientPackage(), NAME_None, RF_Transient)
26   Вызывает Transactor->SetFlags(RF_Transactional)
27   Вызывает Transactor->SetOwnerEntry(this)
```

<a id="sym-1326487"></a>

## FSMInstanceElementIdMapEntry::~FSMInstanceElementIdMapEntry

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 31 · function

```
FSMInstanceElementIdMapEntry::~FSMInstanceElementIdMapEntry()
```

AST · строки 31–36

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Вызывает Transactor->SetOwnerEntry(nullptr)
```

<a id="sym-1326488"></a>

## FSMInstanceElementIdMap::Get

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 39 · function

```
FSMInstanceElementIdMap & FSMInstanceElementIdMap::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FSMInstanceElementIdMap Instance;
42 Возвращает Instance
```

<a id="sym-1326489"></a>

## FSMInstanceElementIdMap::~FSMInstanceElementIdMap

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 45 · function

```
FSMInstanceElementIdMap::~FSMInstanceElementIdMap()
```

Передаёт управление UnregisterCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UnregisterCallbacks()
```

<a id="sym-1326490"></a>

## FSMInstanceElementIdMap::GetSMInstanceIdFromSMInstanceElementId

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 50 · function

```
FSMInstanceId FSMInstanceElementIdMap::GetSMInstanceIdFromSMInstanceElementId(const FSMInstanceElementId & InSMInstanceElementId)
```

AST · строки 50–66

```
52 Если (InSMInstanceElementId)
54   Объявляет — FScopeLock Lock(&ISMComponentsCS);
56   Если (TSharedPtr<FSMInstanceElementIdMapEntry> ISMEntry = ISMComponents.FindRef(InSMInstanceElementId.ISMComponent))
58     Если (const int32* InstanceIndexPtr = ISMEntry->InstanceIdToIndexMap.Find(InSMInstanceElementId.InstanceId))
60       Возвращает FSMInstanceId{ InSMInstanceElementId.ISMComponent, *InstanceIndexPtr }
65 Возвращает FSMInstanceId()
```

<a id="sym-1326491"></a>

## FSMInstanceElementIdMap::GetSMInstanceElementIdFromSMInstanceId

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 68 · function

```
FSMInstanceElementId FSMInstanceElementIdMap::GetSMInstanceElementIdFromSMInstanceId(const FSMInstanceId & InSMInstanceId,const bool bAllowCreate)
```

AST · строки 68–102

```
70 Если (InSMInstanceId)
72   Объявляет — FScopeLock Lock(&ISMComponentsCS);
74   Объявляет — TSharedPtr<FSMInstanceElementIdMapEntry> ISMEntry = ISMComponents.FindRef(InSMInstanceId.ISMComponent);
75   Если (ISMEntry)
77     Если (const uint64* InstanceIdPtr = ISMEntry->InstanceIndexToIdMap.Find(InSMInstanceId.InstanceIndex))
79       Возвращает FSMInstanceElementId{ InSMInstanceId.ISMComponent, *InstanceIdPtr }
83   Если (bAllowCreate)
85     Если (!ISMEntry)
87       Записывает в ISMEntry значение ISMComponents.Add(InSMInstanceId.ISMComponent, MakeShared<FSMInstanceElementIdMapEntry>(this, InSMInstanceId.ISMComponent))
88       Вызывает RegisterCallbacks()
91     Вызывает checkf(ISMEntry->NextInstanceId < MAX_uint64, TEXT("Ran out of instance IDs for ISM component '%s'!"), *InSMInstanceId.ISMComponent->GetPathName())
92     Объявляет — uint64 InstanceId = ISMEntry->NextInstanceId++;
94     Вызывает ISMEntry->InstanceIndexToIdMap.Add(InSMInstanceId.InstanceIndex, InstanceId)
95     Вызывает ISMEntry->InstanceIdToIndexMap.Add(InstanceId, InSMInstanceId.InstanceIndex)
97     Возвращает FSMInstanceElementId{ InSMInstanceId.ISMComponent, InstanceId }
101 Возвращает FSMInstanceElementId()
```

<a id="sym-1326492"></a>

## FSMInstanceElementIdMap::GetSMInstanceElementIdsForComponent

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 104 · function

```
TArray<FSMInstanceElementId> FSMInstanceElementIdMap::GetSMInstanceElementIdsForComponent(UInstancedStaticMeshComponent * InComponent) const
```

AST · строки 104–122

```
106 Объявляет — TArray<FSMInstanceElementId> SMInstanceElementIds;
109 Объявляет — FScopeLock Lock(&ISMComponentsCS);
111 Если (TSharedPtr<const FSMInstanceElementIdMapEntry> ISMEntry = ISMComponents.FindRef(InComponent))
113   Вызывает SMInstanceElementIds.Reserve(ISMEntry->InstanceIdToIndexMap.Num())
114   Перебор — for (const TTuple<uint64, int32>& InstanceIdToIndexPair : ISMEntry->InstanceIdToIndexMap)
116     Вызывает SMInstanceElementIds.Add(FSMInstanceElementId{ InComponent, InstanceIdToIndexPair.Key })
121 Возвращает SMInstanceElementIds
```

<a id="sym-1326493"></a>

## FSMInstanceElementIdMap::OnComponentReplaced

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 124 · function

```
void FSMInstanceElementIdMap::OnComponentReplaced(UInstancedStaticMeshComponent * InOldComponent,UInstancedStaticMeshComponent * InNewComponent)
```

AST · строки 124–153

```
126 Объявляет — FScopeLock Lock(&ISMComponentsCS);
128 Если (TSharedPtr<const FSMInstanceElementIdMapEntry> OldISMEntry = ISMComponents.FindRef(InOldComponent))
130   Объявляет — TSharedPtr<FSMInstanceElementIdMapEntry> NewISMEntry = ISMComponents.FindRef(InNewComponent);
131   Если (NewISMEntry)
133     Вызывает ClearInstanceData_NoLock(InNewComponent, *NewISMEntry)
135   Иначе
137     Записывает в NewISMEntry значение ISMComponents.Add(InNewComponent, MakeShared<FSMInstanceElementIdMapEntry>(this, InNewComponent))
140   Вызывает NewISMEntry->InstanceIndexToIdMap.Reserve(OldISMEntry->InstanceIndexToIdMap.Num())
141   Вызывает NewISMEntry->InstanceIdToIndexMap.Reserve(OldISMEntry->InstanceIdToIndexMap.Num())
142   Записывает в NewISMEntry->NextInstanceId значение OldISMEntry->NextInstanceId
144   Перебор — for (const TTuple<uint64, int32>& OldInstanceIdToIndexPair : OldISMEntry->InstanceIdToIndexMap)
146     Если (InNewComponent->IsValidInstance(OldInstanceIdToIndexPair.Value))
148       Вызывает NewISMEntry->InstanceIndexToIdMap.Add(OldInstanceIdToIndexPair.Value, OldInstanceIdToIndexPair.Key)
149       Вызывает NewISMEntry->InstanceIdToIndexMap.Add(OldInstanceIdToIndexPair.Key, OldInstanceIdToIndexPair.Value)
```

<a id="sym-1326494"></a>

## FSMInstanceElementIdMap::SerializeIdMappings

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 155 · function

```
void FSMInstanceElementIdMap::SerializeIdMappings(FSMInstanceElementIdMapEntry * InEntry,FArchive & Ar)
```

AST · строки 155–206

```
157 Объявляет — FScopeLock Lock(&ISMComponentsCS);
159 Объявляет — TMap<uint64, int32> PreviousInstanceIdToIndexMap;
160 Если (Ar.IsLoading() && (OnInstanceRemappedDelegate.IsBound() || OnInstanceRemovedDelegate.IsBound()))
163   Записывает в PreviousInstanceIdToIndexMap значение InEntry->InstanceIdToIndexMap
167 Операция — Ar << InEntry->InstanceIdToIndexMap
168 Если (Ar.IsLoading())
170   Вызывает InEntry->InstanceIndexToIdMap.Reset()
171   Вызывает InEntry->InstanceIndexToIdMap.Reserve(InEntry->InstanceIdToIndexMap.Num())
172   Перебор — for (const TTuple<uint64, int32>& InstanceIdToIndexPair : InEntry->InstanceIdToIndexMap)
174     Вызывает InEntry->InstanceIndexToIdMap.Add(InstanceIdToIndexPair.Value, InstanceIdToIndexPair.Key)
178 Если (Ar.IsLoading() && (OnInstanceRemappedDelegate.IsBound() || OnInstanceRemovedDelegate.IsBound()))
181   Перебор — for (const TTuple<uint64, int32>& PreviousInstanceIdToIndexPair : PreviousInstanceIdToIndexMap)
183     Если (const int32* InstanceIndexPtr = InEntry->InstanceIdToIndexMap.Find(PreviousInstanceIdToIndexPair.Key))
185       Если (PreviousInstanceIdToIndexPair.Value != *InstanceIndexPtr)
187         Вызывает OnInstanceRemappedDelegate.Broadcast(FSMInstanceElementId{ InEntry->Component, PreviousInstanceIdToIndexPair.Key }, PreviousInstanceIdToIndexPair.Value, *InstanceIndexPtr)
190     Иначе
192       Вызывает OnInstanceRemovedDelegate.Broadcast(FSMInstanceElementId{ InEntry->Component, PreviousInstanceIdToIndexPair.Key }, PreviousInstanceIdToIndexPair.Value)
195   Если (OnInstanceRemappedDelegate.IsBound())
197     Перебор — for (const TTuple<uint64, int32>& InstanceIdToIndexPair : InEntry->InstanceIdToIndexMap)
199       Если (!PreviousInstanceIdToIndexMap.Contains(InstanceIdToIndexPair.Key))
201         Вызывает OnInstanceRemappedDelegate.Broadcast(FSMInstanceElementId{ InEntry->Component, InstanceIdToIndexPair.Key }, INDEX_NONE, InstanceIdToIndexPair.Value)
```

<a id="sym-1326495"></a>

## FSMInstanceElementIdMap::OnInstanceIndexUpdated

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 208 · function

```
void FSMInstanceElementIdMap::OnInstanceIndexUpdated(UInstancedStaticMeshComponent * InComponent,TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

AST · строки 208–288

```
210 Объявляет — FScopeLock Lock(&ISMComponentsCS);
212 Объявляет — TSharedPtr<FSMInstanceElementIdMapEntry> ISMEntry = ISMComponents.FindRef(InComponent);
213 Если (!ISMEntry)
216   Завершает вызов без значения
219 Перебор — for (const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData& IndexUpdateData : InIndexUpdates)
221   Выбор ветви — switch (IndexUpdateData.Type)
223     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Added
224       Выходит из ближайшего цикла или switch — break;
226     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Removed
228       Если (const uint64* InstanceIdPtr = ISMEntry->InstanceIndexToIdMap.Find(IndexUpdateData.Index))
230         Объявляет — const uint64 InstanceId = *InstanceIdPtr;
232         Вызывает OnInstancePreRemovalDelegate.Broadcast(FSMInstanceElementId{ InComponent, InstanceId }, IndexUpdateData.Index)
234         Вызывает ISMEntry->InstanceIndexToIdMap.Remove(IndexUpdateData.Index)
235         Вызывает ISMEntry->InstanceIdToIndexMap.Remove(InstanceId)
237         Вызывает OnInstanceRemovedDelegate.Broadcast(FSMInstanceElementId{ InComponent, InstanceId }, IndexUpdateData.Index)
242       Выходит из ближайшего цикла или switch — break;
244     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Relocated
246       Если (const uint64* InstanceIdPtr = ISMEntry->InstanceIndexToIdMap.Find(IndexUpdateData.OldIndex))
248         Объявляет — const uint64 InstanceId = *InstanceIdPtr;
250         Вызывает ISMEntry->InstanceIndexToIdMap.Remove(IndexUpdateData.OldIndex)
251         Вызывает ISMEntry->InstanceIndexToIdMap.Add(IndexUpdateData.Index, InstanceId)
252         Записывает в ISMEntry->InstanceIdToIndexMap[InstanceId] значение IndexUpdateData.Index
254         Вызывает OnInstanceRemappedDelegate.Broadcast(FSMInstanceElementId{ InComponent, InstanceId }, IndexUpdateData.OldIndex, IndexUpdateData.Index)
257       Выходит из ближайшего цикла или switch — break;
259     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Cleared
261       Вызывает ClearInstanceData_NoLock(InComponent, *ISMEntry)
263       Выходит из ближайшего цикла или switch — break;
265     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Destroyed
267       Вызывает ISMComponents.Remove(InComponent)
269       Если (OnInstanceRemovedDelegate.IsBound())
271         Перебор — for (const TTuple<uint64, int32>& InstanceIdToIndexPair : ISMEntry->InstanceIdToIndexMap)
273           Вызывает OnInstanceRemovedDelegate.Broadcast(FSMInstanceElementId{ InComponent, InstanceIdToIndexPair.Key }, InstanceIdToIndexPair.Value)
277       Выходит из ближайшего цикла или switch — break;
279     Ветка default
280       Выходит из ближайшего цикла или switch — break;
284 Если (ISMComponents.Num() == 0)
286   Вызывает UnregisterCallbacks()
```

<a id="sym-1326496"></a>

## FSMInstanceElementIdMap::ClearInstanceData_NoLock

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 290 · function

```
void FSMInstanceElementIdMap::ClearInstanceData_NoLock(UInstancedStaticMeshComponent * InComponent,FSMInstanceElementIdMapEntry & InEntry)
```

AST · строки 290–315

```
292 Если (OnInstancePreRemovalDelegate.IsBound())
294   Перебор — for (const TTuple<uint64, int32>& InstanceIdToIndexPair : InEntry.InstanceIdToIndexMap)
296     Вызывает OnInstancePreRemovalDelegate.Broadcast(FSMInstanceElementId{ InComponent, InstanceIdToIndexPair.Key }, InstanceIdToIndexPair.Value)
301 Объявляет — TMap<uint64, int32> PreviousInstanceIdToIndexMap = MoveTemp(InEntry.InstanceIdToIndexMap);
305 Вызывает InEntry.InstanceIndexToIdMap.Reset()
306 Вызывает InEntry.InstanceIdToIndexMap.Reset()
308 Если (OnInstanceRemovedDelegate.IsBound())
310   Перебор — for (const TTuple<uint64, int32>& PreviousInstanceIdToIndexPair : PreviousInstanceIdToIndexMap)
312     Вызывает OnInstanceRemovedDelegate.Broadcast(FSMInstanceElementId{ InComponent, PreviousInstanceIdToIndexPair.Key }, PreviousInstanceIdToIndexPair.Value)
```

<a id="sym-1326497"></a>

## FSMInstanceElementIdMap::OnObjectModified

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 318 · function

```
void FSMInstanceElementIdMap::OnObjectModified(UObject * InObject)
```

AST · строки 318–330

```
320 Если (UInstancedStaticMeshComponent* Component = Cast<UInstancedStaticMeshComponent>(InObject))
322   Объявляет — FScopeLock Lock(&ISMComponentsCS);
324   Если (TSharedPtr<FSMInstanceElementIdMapEntry> ISMEntry = ISMComponents.FindRef(Component))
327     Вызывает ISMEntry->Transactor->Modify()
```

<a id="sym-1326498"></a>

## FSMInstanceElementIdMap::RegisterCallbacks

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 333 · function

```
void FSMInstanceElementIdMap::RegisterCallbacks()
```

AST · строки 333–346

```
335 Если (!OnInstanceIndexUpdatedHandle.IsValid())
337   Записывает в OnInstanceIndexUpdatedHandle значение FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.AddRaw(this, &FSMInstanceElementIdMap::OnInstanceIndexUpdated)
340 Ветка препроцессора — #if WITH_EDITOR
341   Если (!OnObjectModifiedHandle.IsValid())
343     Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FSMInstanceElementIdMap::OnObjectModified)
```

<a id="sym-1326499"></a>

## FSMInstanceElementIdMap::UnregisterCallbacks

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 348 · function

```
void FSMInstanceElementIdMap::UnregisterCallbacks()
```

AST · строки 348–363

```
350 Если (OnInstanceIndexUpdatedHandle.IsValid())
352   Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Remove(OnInstanceIndexUpdatedHandle)
353   Вызывает OnInstanceIndexUpdatedHandle.Reset()
356 Ветка препроцессора — #if WITH_EDITOR
357   Если (OnObjectModifiedHandle.IsValid())
359     Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedHandle)
360     Вызывает OnObjectModifiedHandle.Reset()
```

<a id="sym-1326500"></a>

## FSMInstanceElementIdMap::AddReferencedObjects

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 365 · function

```
void FSMInstanceElementIdMap::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 365–377

```
367 Ветка препроцессора — #if WITH_EDITORONLY_DATA
368   Объявляет — FScopeLock Lock(&ISMComponentsCS);
370   Вызывает Collector.AllowEliminatingReferences(false)
371   Перебор — for (const auto& ISMEntryPair : ISMComponents)
373     Вызывает Collector.AddReferencedObject(ISMEntryPair.Value->Transactor)
375   Вызывает Collector.AllowEliminatingReferences(true)
```

<a id="sym-1326501"></a>

## USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 379 · function

```
USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor()
```

AST · строки 379–385

```
381 Ветка препроцессора — #if WITH_EDITORONLY_DATA
383   Объявляет — static const FAutoRegisterTextReferenceCollectorCallback AutomaticRegistrationOfTextReferenceCollector(USMInstanceElementIdMapTransactor::StaticClass(), [](UObject* Object, FArchive& Ar) {});
```

<a id="sym-1326502"></a>

## USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor::__anon527507140102

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 383 · function

```
USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor::__anon527507140102(UObject* Object, FArchive& Ar)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — []
383 Пустое тело функции.
```

<a id="sym-1326503"></a>

## USMInstanceElementIdMapTransactor::Serialize

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementId.cpp, строка 388 · function

```
void USMInstanceElementIdMapTransactor::Serialize(FArchive & Ar)
```

AST · строки 388–397

```
390 Вызывает checkf(!Ar.IsPersistent() || this->HasAnyFlags(RF_ClassDefaultObject), TEXT("USMInstanceElementIdMapTransactor can only be serialized by transient archives!"))
393 Если (OwnerEntry)
395   Вызывает OwnerEntry->Owner->SerializeIdMappings(OwnerEntry, Ar)
```

<a id="sym-1326504"></a>

## USMInstanceElementPrimitiveCustomDataInterface::SetCustomData

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementPrimitiveCustomDataInterface.cpp, строка 10 · function

```
void USMInstanceElementPrimitiveCustomDataInterface::SetCustomData(const FTypedElementHandle & InElementHandle,TArrayView<const float> CustomDataFloats,bool bMarkRenderStateDirty)
```

AST · строки 10–18

```
13 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
14 Если (SMInstance)
16   Вызывает SMInstance.GetISMComponent()->SetCustomData(SMInstance.GetISMInstanceIndex(), CustomDataFloats, bMarkRenderStateDirty)
```

<a id="sym-1326505"></a>

## USMInstanceElementPrimitiveCustomDataInterface::SetCustomDataValue

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementPrimitiveCustomDataInterface.cpp, строка 20 · function

```
void USMInstanceElementPrimitiveCustomDataInterface::SetCustomDataValue(const FTypedElementHandle & InElementHandle,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty)
```

AST · строки 20–28

```
23 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
24 Если (SMInstance)
26   Вызывает SMInstance.GetISMComponent()->SetCustomDataValue(SMInstance.GetISMInstanceIndex(), CustomDataIndex, CustomDataValue, bMarkRenderStateDirty)
```

<a id="sym-1326506"></a>

## USMInstanceElementSelectionInterface::SelectElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementSelectionInterface.cpp, строка 8 · function

```
bool USMInstanceElementSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 8–17

```
10 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
11 Если (SMInstance && ITypedElementSelectionInterface::SelectElement(InElementHandle, InSelectionSet, InSelectionOptions))
13   Вызывает SMInstance.NotifySMInstanceSelectionChanged(/*bIsSelected*/true)
14   Возвращает true
16 Возвращает false
```

<a id="sym-1326507"></a>

## USMInstanceElementSelectionInterface::DeselectElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementSelectionInterface.cpp, строка 19 · function

```
bool USMInstanceElementSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 19–28

```
21 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
22 Если (SMInstance && ITypedElementSelectionInterface::DeselectElement(InElementHandle, InSelectionSet, InSelectionOptions))
24   Вызывает SMInstance.NotifySMInstanceSelectionChanged(/*bIsSelected*/false)
25   Возвращает true
27 Возвращает false
```

<a id="sym-1326508"></a>

## USMInstanceElementWorldInterface::CanEditElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 15 · function

```
bool USMInstanceElementWorldInterface::CanEditElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 15–19

```
17 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
18 Возвращает SMInstance && SMInstance.CanEditSMInstance()
```

<a id="sym-1326509"></a>

## USMInstanceElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 21 · function

```
bool USMInstanceElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 21–25

```
23 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
24 Возвращает SMInstance && SMInstance.GetISMComponent()->IsTemplate()
```

<a id="sym-1326510"></a>

## USMInstanceElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 27 · function

```
ULevel * USMInstanceElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

AST · строки 27–38

```
29 Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
31   Если (const AActor* ComponentOwner = SMInstance.GetISMComponent()->GetOwner())
33     Возвращает ComponentOwner->GetLevel()
37 Возвращает nullptr
```

<a id="sym-1326511"></a>

## USMInstanceElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 40 · function

```
UWorld * USMInstanceElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

AST · строки 40–44

```
42 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
43 Возвращает SMInstance ? SMInstance.GetISMComponent()->GetWorld() : nullptr
```

<a id="sym-1326512"></a>

## USMInstanceElementWorldInterface::GetBounds

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 46 · function

```
bool USMInstanceElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 46–67

```
48 Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
50   Если (const UStaticMesh* StaticMesh = SMInstance.GetISMComponent()->GetStaticMesh())
52     Записывает в OutBounds значение StaticMesh->GetBounds()
54   Иначе
56     Записывает в OutBounds значение FBoxSphereBounds()
59   Объявляет — FTransform InstanceTransform;
60   Вызывает SMInstance.GetSMInstanceTransform(InstanceTransform, /*bWorldSpace*/true)
62   Записывает в OutBounds значение OutBounds.TransformBy(InstanceTransform)
63   Возвращает true
66 Возвращает false
```

<a id="sym-1326513"></a>

## USMInstanceElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 69 · function

```
bool USMInstanceElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

AST · строки 69–73

```
71 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
72 Возвращает SMInstance && SMInstance.CanMoveSMInstance(InWorldType)
```

<a id="sym-1326514"></a>

## USMInstanceElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 75 · function

```
bool USMInstanceElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 75–79

```
77 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
78 Возвращает SMInstance && SMInstance.GetSMInstanceTransform(OutTransform, /*bWorldSpace*/true)
```

<a id="sym-1326515"></a>

## USMInstanceElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 81 · function

```
bool USMInstanceElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 81–85

```
83 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
84 Возвращает SMInstance && SMInstance.SetSMInstanceTransform(InTransform, /*bWorldSpace*/true, /*bMarkRenderStateDirty*/true)
```

<a id="sym-1326516"></a>

## USMInstanceElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 87 · function

```
bool USMInstanceElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

AST · строки 87–91

```
89 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
90 Возвращает SMInstance && SMInstance.GetSMInstanceTransform(OutTransform, /*bWorldSpace*/false)
```

<a id="sym-1326517"></a>

## USMInstanceElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 93 · function

```
bool USMInstanceElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

AST · строки 93–97

```
95 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
96 Возвращает SMInstance && SMInstance.SetSMInstanceTransform(InTransform, /*bWorldSpace*/false, /*bMarkRenderStateDirty*/true)
```

<a id="sym-1326518"></a>

## USMInstanceElementWorldInterface::NotifyMovementStarted

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 99 · function

```
void USMInstanceElementWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

AST · строки 99–105

```
101 Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
103   Вызывает SMInstance.NotifySMInstanceMovementStarted()
```

<a id="sym-1326519"></a>

## USMInstanceElementWorldInterface::NotifyMovementOngoing

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 107 · function

```
void USMInstanceElementWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

AST · строки 107–113

```
109 Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
111   Вызывает SMInstance.NotifySMInstanceMovementOngoing()
```

<a id="sym-1326520"></a>

## USMInstanceElementWorldInterface::NotifyMovementEnded

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 115 · function

```
void USMInstanceElementWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

AST · строки 115–121

```
117 Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
119   Вызывает SMInstance.NotifySMInstanceMovementEnded()
```

<a id="sym-1326521"></a>

## USMInstanceElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Private/Elements/SMInstance/SMInstanceElementWorldInterface.cpp, строка 123 · function

```
TArray<FTypedElementHandle> USMInstanceElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

AST · строки 123–143

```
125 Если (SelectionArgs.bBSPSelectionOnly && SelectionArgs.ShowFlags && !SelectionArgs.ShowFlags->StaticMeshes)
127   Возвращает {}
130 Если (SelectionFunction(InElementHandle, SelectionArgs))
132   Если (SelectionArgs.SelectionSet)
134     Возвращает {SelectionArgs.SelectionSet->GetSelectionElement(InElementHandle, SelectionArgs.SelectionMethod)}
136   Иначе
138     Возвращает {InElementHandle}
142 Возвращает {}
```

<a id="sym-1326522"></a>

## FActorInstanceHandleInternalHelper::SetUpAsInterface

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 33 · function

```
void FActorInstanceHandleInternalHelper::SetUpAsInterface(FActorInstanceHandle & InstanceHandle,IActorInstanceManagerInterface & InManagerInterface,const UPrimitiveComponent * RelevantComponent,const int32 CollisionInstanceIndex)
```

AST · строки 33–39

```
35 Вызывает checkf(InstanceHandle.ResolutionStatus == FActorInstanceHandle::EResolutionStatus::Invalid, TEXT("Expected to be called on a newly constructed handle."))
36 Записывает в InstanceHandle.InstanceIndex значение InManagerInterface.ConvertCollisionIndexToInstanceIndex(CollisionInstanceIndex, RelevantComponent)
37 Записывает в InstanceHandle.ReferenceObject значение InManagerInterface.FindActor(InstanceHandle)
38 Записывает в InstanceHandle.ResolutionStatus значение FActorInstanceHandle::EResolutionStatus::Resolved
```

<a id="sym-1326523"></a>

## FActorInstanceHandleInternalHelper::SetUpWithActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 41 · function

```
void FActorInstanceHandleInternalHelper::SetUpWithActor(FActorInstanceHandle & InstanceHandle,AActor * InActor,const UPrimitiveComponent * RelevantComponent,const int32 CollisionInstanceIndex)
```

AST · строки 41–54

```
43 Вызывает checkf(InstanceHandle.ResolutionStatus == FActorInstanceHandle::EResolutionStatus::Invalid, TEXT("Expected to be called on a newly constructed handle."))
44 Записывает в InstanceHandle.ManagerInterface значение FActorInstanceManagerInterface(InActor)
45 Если (IActorInstanceManagerInterface* ManagerInterfacePtr = InstanceHandle.ManagerInterface.Get())
47   Вызывает SetUpAsInterface(InstanceHandle, *ManagerInterfacePtr, RelevantComponent, CollisionInstanceIndex)
49 Иначе
51   Записывает в InstanceHandle.ReferenceObject значение InActor
53 Записывает в InstanceHandle.ResolutionStatus значение FActorInstanceHandle::EResolutionStatus::Resolved
```

<a id="sym-1326524"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 60 · function

```
FActorInstanceHandle::FActorInstanceHandle(AActor * InActor)
```

AST · строки 60–65

```
61 Инициализирует — : ReferenceObject(InActor) , ResolutionStatus(EResolutionStatus::Resolved)
64 Вызывает VALIDATE_ACCESS()
```

<a id="sym-1326525"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 67 · function

```
FActorInstanceHandle::FActorInstanceHandle(const UPrimitiveComponent * RelevantComponent,const int32 CollisionInstanceIndex)
```

AST · строки 67–80

```
69 Вызывает VALIDATE_ACCESS()
71 Если (UNLIKELY(!ensureMsgf(RelevantComponent, TEXT("Calling FActorInstanceHandle(UPrimitiveComponent, int32) constructor is pointless with RelevantComponent == nullptr"))))
73   Завершает вызов без значения
76 Если (AActor* OwnerActor = RelevantComponent->GetOwner())
78   Вызывает FActorInstanceHandleInternalHelper::SetUpWithActor(*this, OwnerActor, RelevantComponent, CollisionInstanceIndex)
```

<a id="sym-1326526"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 82 · function

```
FActorInstanceHandle::FActorInstanceHandle(AActor * InActor,const UPrimitiveComponent * RelevantComponent,const int32 CollisionInstanceIndex)
```

AST · строки 82–94

```
84 Вызывает VALIDATE_ACCESS()
86 Если (LIKELY(InActor))
88   Вызывает FActorInstanceHandleInternalHelper::SetUpWithActor(*this, InActor, RelevantComponent, CollisionInstanceIndex)
90 Иначе
90   Если (RelevantComponent)
92     Записывает в *this значение FActorInstanceHandle(RelevantComponent, CollisionInstanceIndex)
```

<a id="sym-1326527"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 96 · function

```
FActorInstanceHandle::FActorInstanceHandle(const FActorInstanceManagerInterface InManagerInterface,const int32 CollisionInstanceIndex)
```

AST · строки 96–105

```
97 Инициализирует — : ManagerInterface(InManagerInterface)
99 Вызывает VALIDATE_ACCESS()
101 Если (IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get())
103   Вызывает FActorInstanceHandleInternalHelper::SetUpAsInterface(*this, *ManagerInterfacePtr, /*RelevantComponent=*/nullptr, CollisionInstanceIndex)
```

<a id="sym-1326528"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 107 · function

```
FActorInstanceHandle::FActorInstanceHandle(const FActorInstanceHandle & Other)
```

AST · строки 107–113

```
109 Записывает в ReferenceObject значение Other.ReferenceObject
110 Записывает в ManagerInterface значение Other.ManagerInterface
111 Записывает в InstanceIndex значение Other.InstanceIndex
112 Записывает в ResolutionStatus значение Other.ResolutionStatus
```

<a id="sym-1326529"></a>

## FActorInstanceHandle::MakeDehydratedActorHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 115 · function

```
FActorInstanceHandle FActorInstanceHandle::MakeDehydratedActorHandle(UObject & Manager,const int32 InInstanceIndex)
```

AST · строки 115–123

```
117 Объявляет — FActorInstanceHandle ReturnHandle;
118 Записывает в ReturnHandle.ManagerInterface значение FActorInstanceManagerInterface(&Manager)
119 Записывает в ReturnHandle.InstanceIndex значение InInstanceIndex
120 Записывает в ReturnHandle.ResolutionStatus значение EResolutionStatus::Resolved
122 Возвращает ReturnHandle
```

<a id="sym-1326530"></a>

## FActorInstanceHandle::MakeActorHandleToResolve

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 125 · function

```
FActorInstanceHandle FActorInstanceHandle::MakeActorHandleToResolve(const TWeakObjectPtr<UPrimitiveComponent> & WeakComponent,const int32 CollisionInstanceIndex)
```

AST · строки 125–134

```
127 Вызывает ensureMsgf(!WeakComponent.IsExplicitlyNull(), TEXT("Provided weak pointer must be initialized."))
128 Объявляет — FActorInstanceHandle ReturnHandle;
129 Записывает в ReturnHandle.ReferenceObject значение WeakComponent
130 Записывает в ReturnHandle.InstanceIndex значение CollisionInstanceIndex
131 Записывает в ReturnHandle.ResolutionStatus значение EResolutionStatus::NeedsResolving
133 Возвращает ReturnHandle
```

<a id="sym-1326531"></a>

## FActorInstanceHandle::ResolveHandle

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 136 · function

```
void FActorInstanceHandle::ResolveHandle() const
```

AST с фрагментами · строки 136–164

```
138 Если (ResolutionStatus == EResolutionStatus::NeedsResolving)
140   Вызывает VALIDATE_ACCESS()
142   Объявляет — FActorInstanceHandle* MutableThis = const_cast<FActorInstanceHandle*>(this);
144   Если (const UPrimitiveComponent* Component = CastChecked<UPrimitiveComponent>(ReferenceObject.Get(), ECastCheckedType::NullAllowed))
146     Если (AActor* OwnerActor = Component->GetOwner())
149       Записывает в MutableThis->ResolutionStatus значение EResolutionStatus::Invalid
152       Вызывает FActorInstanceHandleInternalHelper::SetUpWithActor(*MutableThis, OwnerActor, Component, InstanceIndex)
153       Вызывает ensure(ResolutionStatus == EResolutionStatus::Resolved)
158   Если (ResolutionStatus == EResolutionStatus::NeedsResolving)
161     Операция — new (MutableThis)(FActorInstanceHandle)
```

<a id="sym-1326532"></a>

## FActorInstanceHandle::IsValid

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 166 · function

```
bool FActorInstanceHandle::IsValid() const
```

AST · строки 166–182

```
168 Если (ResolutionStatus == EResolutionStatus::NeedsResolving)
170   Если (IsInGameThread() || IsInParallelGameThread())
172     Вызывает ResolveHandle()
174   Иначе
177     Возвращает !ReferenceObject.IsExplicitlyNull()
181 Возвращает (ManagerInterface.IsValid() && InstanceIndex != INDEX_NONE) || IsActorValid()
```

<a id="sym-1326533"></a>

## FActorInstanceHandle::IsUnresolvedDehydratedActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 184 · function

```
bool FActorInstanceHandle::IsUnresolvedDehydratedActor() const
```

AST · строки 184–200

```
186 Если (ResolutionStatus == EResolutionStatus::NeedsResolving)
188   Если (const UPrimitiveComponent* Component = CastChecked<UPrimitiveComponent>(ReferenceObject.Get(), ECastCheckedType::NullAllowed))
190     Если (AActor* OwnerActor = Component->GetOwner())
192       Если (OwnerActor->GetClass()->ImplementsInterface(UActorInstanceManagerInterface::StaticClass()))
194         Возвращает true
199 Возвращает false
```

<a id="sym-1326534"></a>

## FActorInstanceHandle::DoesRepresentClass

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 202 · function

```
bool FActorInstanceHandle::DoesRepresentClass(const UClass * OtherClass) const
```

AST · строки 202–209

```
204 Если (const UClass* RepresentedClass = GetRepresentedClass())
206   Возвращает RepresentedClass->IsChildOf(OtherClass)
208 Возвращает false
```

<a id="sym-1326535"></a>

## FActorInstanceHandle::GetRepresentedClass

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 211 · function

```
UClass * FActorInstanceHandle::GetRepresentedClass() const
```

AST · строки 211–223

```
214 Если (const AActor* CachedActor = GetCachedActor())
216   Возвращает CachedActor->GetClass()
219 Объявляет — IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get();
220 Возвращает ManagerInterfacePtr && (InstanceIndex != INDEX_NONE) ? ManagerInterfacePtr->GetRepresentedClass(InstanceIndex) : nullptr
```

<a id="sym-1326536"></a>

## FActorInstanceHandle::GetLevel

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 225 · function

```
ULevel * FActorInstanceHandle::GetLevel() const
```

AST · строки 225–236

```
227 Если (const AActor* Actor = GetCachedActor())
229   Возвращает Actor->GetLevel()
232 Объявляет — IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get();
233 Возвращает ManagerInterfacePtr && (InstanceIndex != INDEX_NONE) ? ManagerInterfacePtr->GetLevelForInstance(InstanceIndex) : nullptr
```

<a id="sym-1326537"></a>

## FActorInstanceHandle::GetLocation

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 238 · function

```
FVector FActorInstanceHandle::GetLocation() const
```

AST · строки 238–249

```
240 Если (const AActor* Actor = GetCachedActor())
242   Возвращает Actor->GetActorLocation()
245 Объявляет — IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get();
246 Возвращает ManagerInterfacePtr && (InstanceIndex != INDEX_NONE) ? ManagerInterfacePtr->GetTransform(*this).GetLocation() : FVector()
```

<a id="sym-1326538"></a>

## FActorInstanceHandle::GetRotation

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 251 · function

```
FRotator FActorInstanceHandle::GetRotation() const
```

AST · строки 251–262

```
253 Если (const AActor* Actor = GetCachedActor())
255   Возвращает Actor->GetActorRotation()
258 Объявляет — IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get();
259 Возвращает ManagerInterfacePtr && (InstanceIndex != INDEX_NONE) ? ManagerInterfacePtr->GetTransform(*this).GetRotation().Rotator() : FRotator()
```

<a id="sym-1326539"></a>

## FActorInstanceHandle::GetTransform

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 264 · function

```
FTransform FActorInstanceHandle::GetTransform() const
```

AST · строки 264–275

```
266 Если (const AActor* Actor = GetCachedActor())
268   Возвращает Actor->GetActorTransform()
271 Объявляет — IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get();
272 Возвращает ManagerInterfacePtr && (InstanceIndex != INDEX_NONE) ? ManagerInterfacePtr->GetTransform(*this) : FTransform()
```

<a id="sym-1326540"></a>

## FActorInstanceHandle::GetFName

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 277 · function

```
FName FActorInstanceHandle::GetFName() const
```

AST · строки 277–285

```
279 Если (const AActor* Actor = GetCachedActor())
281   Возвращает Actor->GetFName()
284 Возвращает NAME_None
```

<a id="sym-1326541"></a>

## FActorInstanceHandle::GetName

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 287 · function

```
FString FActorInstanceHandle::GetName() const
```

AST · строки 287–300

```
289 Если (const AActor* Actor = GetCachedActor())
291   Возвращает Actor->GetName()
294 Если (ManagerInterface.IsValid())
296   Возвращает FString::Printf(TEXT("%s:%d"), *GetNameSafe(ManagerInterface.GetObject()), InstanceIndex)
299 Возвращает TEXT("Invalid")
```

<a id="sym-1326542"></a>

## FActorInstanceHandle::GetManagingActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 302 · function

```
AActor * FActorInstanceHandle::GetManagingActor() const
```

AST · строки 302–310

```
304 Если (AActor* Actor = GetCachedActor())
306   Возвращает Actor
309 Возвращает Cast<AActor>(ManagerInterface.GetObject())
```

<a id="sym-1326543"></a>

## FActorInstanceHandle::GetRootComponent

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 312 · function

```
USceneComponent * FActorInstanceHandle::GetRootComponent() const
```

AST · строки 312–321

```
314 Если (const AActor* Actor = GetCachedActor())
316   Возвращает Actor->GetRootComponent()
319 Объявляет — AActor* AsActor = Cast<AActor>(ManagerInterface.GetObject());
320 Возвращает AsActor ? AsActor->GetRootComponent() : nullptr
```

<a id="sym-1326544"></a>

## FActorInstanceHandle::FetchActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 323 · function

```
AActor * FActorInstanceHandle::FetchActor() const
```

AST · строки 323–338

```
325 Объявляет — AActor* FetchedActor = GetCachedActor();
326 Если (FetchedActor != nullptr)
328   Возвращает FetchedActor
331 Если (ManagerInterface.IsValid())
333   Записывает в FetchedActor значение ManagerInterface->FindOrCreateActor(*this)
334   Вызывает SetCachedActor(FetchedActor)
337 Возвращает FetchedActor
```

<a id="sym-1326545"></a>

## FActorInstanceHandle::GetActorAsUObject

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 340 · function

```
UObject * FActorInstanceHandle::GetActorAsUObject()
```

Возвращает результат GetCachedActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает GetCachedActor()
```

<a id="sym-1326546"></a>

## FActorInstanceHandle::GetActorAsUObject

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 345 · function

```
const UObject * FActorInstanceHandle::GetActorAsUObject() const
```

Возвращает результат GetCachedActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает GetCachedActor()
```

<a id="sym-1326547"></a>

## FActorInstanceHandle::IsActorValid

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 350 · function

```
bool FActorInstanceHandle::IsActorValid() const
```

AST · строки 350–353

```
352 Возвращает GetCachedActor() != nullptr
```

<a id="sym-1326548"></a>

## FActorInstanceHandle::GetCachedActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 355 · function

```
AActor * FActorInstanceHandle::GetCachedActor() const
```

AST · строки 355–361

```
358 Вызывает ResolveHandle()
360 Возвращает Cast<AActor>(ReferenceObject.Get())
```

<a id="sym-1326549"></a>

## FActorInstanceHandle::SetCachedActor

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 363 · function

```
void FActorInstanceHandle::SetCachedActor(AActor * InActor) const
```

AST · строки 363–367

```
365 Вызывает check(IsActorValid() == false)
366 Записывает в ReferenceObject значение InActor
```

<a id="sym-1326550"></a>

## FActorInstanceHandle::operator =

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 369 · function

```
FActorInstanceHandle & FActorInstanceHandle::operator =(AActor * OtherActor)
```

Границы Ctags · строки 369–373

```
371 Операция — new (this)FActorInstanceHandle(OtherActor)
372 Возвращает *this
```

<a id="sym-1326551"></a>

## FActorInstanceHandle::operator ==

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 375 · function

```
bool FActorInstanceHandle::operator ==(const FActorInstanceHandle & Other) const
```

AST с фрагментами · строки 375–440

```
377 Если (IsInGameThread() || IsInParallelGameThread())
380   Если (ResolutionStatus == EResolutionStatus::NeedsResolving)
382     Вызывает ResolveHandle()
385   Если (Other.ResolutionStatus == EResolutionStatus::NeedsResolving)
387     Вызывает Other.ResolveHandle()
390 Иначе
390   Если (ResolutionStatus == EResolutionStatus::NeedsResolving && Other.ResolutionStatus == EResolutionStatus::NeedsResolving)
394     Возвращает (ReferenceObject.HasSameIndexAndSerialNumber(Other.ReferenceObject)) && (InstanceIndex == Other.InstanceIndex)
396   Иначе
398     Вызывает ensureMsgf(false, TEXT("Comparing resolved and non-resolved handles is not supported."))
399     Возвращает false
404 Если ((InstanceIndex != INDEX_NONE && Other.InstanceIndex != INDEX_NONE) && (ManagerInterface == Other.ManagerInterface && InstanceIndex == Other.InstanceIndex))
406   Возвращает true
413 Объявляет — const AActor* MyActor = GetCachedActor();
414 Объявляет — const AActor* OtherActor = Other.GetCachedActor();
415 Если (MyActor == ManagerInterface.GetObject() && OtherActor == Other.ManagerInterface.GetObject())
420   Возвращает false
423 Если (MyActor)
425   Если (OtherActor)
427     Возвращает Other == MyActor
429   Иначе
431     Возвращает Other.operator==(MyActor)
434 Иначе
434   Если (OtherActor)
436     Возвращает operator==(OtherActor)
439 Возвращает false
```

<a id="sym-1326552"></a>

## FActorInstanceHandle::operator !=

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 442 · function

```
bool FActorInstanceHandle::operator !=(const FActorInstanceHandle & Other) const
```

AST · строки 442–445

```
444 Возвращает !(*this == Other)
```

<a id="sym-1326553"></a>

## FActorInstanceHandle::operator ==

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 447 · function

```
bool FActorInstanceHandle::operator ==(const AActor * OtherActor) const
```

AST · строки 447–471

```
449 Вызывает VALIDATE_ACCESS()
452 Если (const AActor* AsActor = GetCachedActor())
454   Возвращает AsActor == OtherActor
458 Если (OtherActor == nullptr)
460   Возвращает !ManagerInterface.IsValid() && InstanceIndex == INDEX_NONE
463 Если (IActorInstanceManagerInterface* ManagerInterfacePtr = ManagerInterface.Get())
467   Записывает в ReferenceObject значение ManagerInterfacePtr->FindActor(*this)
470 Возвращает GetCachedActor() == OtherActor
```

<a id="sym-1326554"></a>

## FActorInstanceHandle::operator !=

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 473 · function

```
bool FActorInstanceHandle::operator !=(const AActor * OtherActor) const
```

AST · строки 473–476

```
475 Возвращает !(*this == OtherActor)
```

<a id="sym-1326555"></a>

## GetTypeHash

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 478 · function

```
uint32 GetTypeHash(const FActorInstanceHandle & Handle)
```

AST · строки 478–492

```
480 Объявляет — uint32 Hash = 0;
481 Если (const AActor* Actor = Handle.GetCachedActor())
483   Записывает в Hash значение FCrc::StrCrc32(*(Actor->GetPathName()), Hash)
485 Если (UObject* ManagerInterfaceObject = Handle.ManagerInterface.GetObject())
487   Записывает в Hash значение HashCombine(Hash, GetTypeHash(ManagerInterfaceObject))
489 Записывает в Hash значение HashCombine(Hash, Handle.InstanceIndex)
491 Возвращает Hash
```

<a id="sym-1326556"></a>

## operator <<

Source/Runtime/Engine/Private/Engine/ActorInstanceHandle.cpp, строка 494 · function

```
FArchive & operator <<(FArchive & Ar,FActorInstanceHandle & Handle)
```

Границы Ctags · строки 494–535

```
496 Вызывает Ar.UsingCustomVersion(FFortniteValkyrieBranchObjectVersion::GUID)
497 Если (Ar.CustomVer(FFortniteValkyrieBranchObjectVersion::GUID) < FFortniteValkyrieBranchObjectVersion::ActorInstanceHandleSwitchedToInterfaces)
499   Операция — Ar << Handle.ReferenceObject
500   Объявляет — TWeakObjectPtr<AActor> Manager;
501   Операция — Ar << Manager
502   Вызывает ensureMsgf(Ar.IsLoading(), TEXT("We expect this piece of code to be running only while loading data."))
503   Записывает в Handle.ManagerInterface значение FActorInstanceManagerInterface(Manager.Get())
504   Операция — Ar << Handle.InstanceIndex
505   Возвращает Ar
508 Если (Ar.IsSaving())
510   Вызывает Handle.ResolveHandle()
512 Операция — Ar << Handle.ReferenceObject
513 Операция — Ar << Handle.InstanceIndex
516 Объявляет — TWeakObjectPtr<UObject> WeakManagerObject(Handle.ManagerInterface.GetObject());
517 Операция — Ar << WeakManagerObject
519 Если (Ar.IsLoading())
521   Записывает в Handle.ManagerInterface значение FActorInstanceManagerInterface(WeakManagerObject.Get())
522   Объявляет — IActorInstanceManagerInterface* AsManager = Handle.ManagerInterface.Get();
524   Если (AsManager && Handle.InstanceIndex != INDEX_NONE && Handle.ManagerInterface.GetObject() == Handle.ReferenceObject)
527     Записывает в Handle.ResolutionStatus значение FActorInstanceHandle::EResolutionStatus::Invalid
528     Записывает в Handle.ReferenceObject значение nullptr
529     Записывает в Handle.ReferenceObject значение AsManager->FindActor(Handle)
531   Записывает в Handle.ResolutionStatus значение FActorInstanceHandle::EResolutionStatus::Resolved
534 Возвращает Ar
```

<a id="sym-1326557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutoDestroySubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1326558"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAutoDestroySubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1326559"></a>

## UAutoDestroySubsystem::Deinitialize

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 11 · function

```
void UAutoDestroySubsystem::Deinitialize()
```

AST · строки 11–24

```
14 Перебор — for (AActor* Actor : ActorsToPoll)
16   Если (Actor)
18     Вызывает Actor->OnEndPlay.RemoveAll(this)
21 Вызывает ActorsToPoll.Empty()
23 Вызывает Super::Deinitialize()
```

<a id="sym-1326560"></a>

## UAutoDestroySubsystem::RegisterActor

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 26 · function

```
bool UAutoDestroySubsystem::RegisterActor(AActor * ActorToRegister)
```

AST · строки 26–36

```
28 Если (ActorToRegister && ActorToRegister->GetAutoDestroyWhenFinished())
30   Вызывает ActorsToPoll.AddUnique(ActorToRegister)
31   Вызывает ActorToRegister->OnEndPlay.AddDynamic(this, &UAutoDestroySubsystem::OnActorEndPlay)
32   Возвращает true
35 Возвращает false
```

<a id="sym-1326561"></a>

## UAutoDestroySubsystem::OnActorEndPlay

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 38 · function

```
void UAutoDestroySubsystem::OnActorEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

Передаёт управление UnregisterActor с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает UnregisterActor(Actor)
```

<a id="sym-1326562"></a>

## UAutoDestroySubsystem::UnregisterActor

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 43 · function

```
bool UAutoDestroySubsystem::UnregisterActor(AActor * ActorToRemove)
```

AST · строки 43–51

```
45 Если (ActorToRemove && ActorsToPoll.Remove(ActorToRemove))
47   Вызывает ActorToRemove->OnEndPlay.RemoveAll(this)
48   Возвращает true
50 Возвращает false
```

<a id="sym-1326563"></a>

## UAutoDestroySubsystem::CheckLatentActionsOnActor

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 53 · function

```
bool UAutoDestroySubsystem::CheckLatentActionsOnActor(FLatentActionManager & LatentActionManager,AActor * ActorToCheck,float WorldDeltaTime)
```

AST · строки 53–64

```
55 Объявляет — UClass* const ActorClass = ActorToCheck ? ActorToCheck->GetClass() : nullptr;
58 Если (ActorClass && (ActorClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint) || !ActorClass->HasAnyClassFlags(CLASS_Native)))
60   Возвращает LatentActionManager.GetNumActionsForObject(ActorToCheck) == 0
63 Возвращает true
```

<a id="sym-1326564"></a>

## UAutoDestroySubsystem::ActorComponentsAreReadyForDestroy

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 66 · function

```
bool UAutoDestroySubsystem::ActorComponentsAreReadyForDestroy(AActor * const ActorToCheck)
```

AST · строки 66–81

```
68 Если (ActorToCheck)
71   Перебор — for (UActorComponent* const Comp : ActorToCheck->GetComponents())
73     Если (Comp && !Comp->IsReadyForOwnerToAutoDestroy())
75       Возвращает false
80 Возвращает true
```

<a id="sym-1326565"></a>

## UAutoDestroySubsystem::GetTickableTickType

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 83 · function

```
ETickableTickType UAutoDestroySubsystem::GetTickableTickType() const
```

AST · строки 83–87

```
86 Возвращает IsTemplate() ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-1326566"></a>

## UAutoDestroySubsystem::Tick

Source/Runtime/Engine/Private/Engine/AutoDestroySubsystem.cpp, строка 89 · function

```
void UAutoDestroySubsystem::Tick(float DeltaTime)
```

AST · строки 89–126

```
91 Вызывает Super::Tick(DeltaTime)
93 Объявляет — UWorld* MyWorld = GetWorld();
95 Если (MyWorld && ActorsToPoll.Num())
99   Объявляет — TArray<AActor*, TInlineAllocator<8>> ActorsToDestroy;
101   Объявляет — FLatentActionManager& LatentActionManager = MyWorld->GetLatentActionManager();
103   Цикл — for (int32 i = ActorsToPoll.Num() - 1; i >= 0; --i)
105     Объявляет — AActor* const CurActor = ActorsToPoll[i];
107     Если (CurActor && CurActor->GetAutoDestroyWhenFinished())
109       Если (CheckLatentActionsOnActor(LatentActionManager, CurActor, DeltaTime) && ActorComponentsAreReadyForDestroy(CurActor))
111         Вызывает ActorsToDestroy.Emplace(CurActor)
112         Вызывает ActorsToPoll.RemoveSwap(CurActor)
118   Перебор — for (AActor* CurActor : ActorsToDestroy)
120     Если (CurActor)
122       Вызывает CurActor->Destroy()
```

<a id="sym-1326567"></a>

## UCancellableAsyncAction::Cancel

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 8 · function

```
void UCancellableAsyncAction::Cancel()
```

Передаёт управление SetReadyToDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–12

```
11 Вызывает SetReadyToDestroy()
```

<a id="sym-1326568"></a>

## UCancellableAsyncAction::BeginDestroy

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 14 · function

```
void UCancellableAsyncAction::BeginDestroy()
```

AST · строки 14–19

```
16 Вызывает Cancel()
18 Вызывает Super::BeginDestroy()
```

<a id="sym-1326569"></a>

## UCancellableAsyncAction::IsActive

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 21 · function

```
bool UCancellableAsyncAction::IsActive() const
```

Возвращает результат ShouldBroadcastDelegates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ShouldBroadcastDelegates()
```

<a id="sym-1326570"></a>

## UCancellableAsyncAction::ShouldBroadcastDelegates

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 26 · function

```
bool UCancellableAsyncAction::ShouldBroadcastDelegates() const
```

Возвращает результат IsRegistered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает IsRegistered()
```

<a id="sym-1326571"></a>

## UCancellableAsyncAction::IsRegistered

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 31 · function

```
bool UCancellableAsyncAction::IsRegistered() const
```

Возвращает результат RegisteredWithGameInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает RegisteredWithGameInstance.IsValid()
```

<a id="sym-1326572"></a>

## UCancellableAsyncAction::GetTimerManager

Source/Runtime/Engine/Private/Engine/CancellableAsyncAction.cpp, строка 36 · function

```
class:FTimerManager * UCancellableAsyncAction::GetTimerManager() const
```

AST · строки 36–44

```
38 Если (RegisteredWithGameInstance.IsValid())
40   Возвращает &RegisteredWithGameInstance->GetTimerManager()
43 Возвращает nullptr
```

<a id="sym-1326573"></a>

## FDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Private/Engine/DamageEvents.cpp, строка 8 · function

```
void FDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

AST · строки 8–31

```
10 Если (ensure(HitActor))
13   Записывает в OutHitInfo.HitObjectHandle значение FActorInstanceHandle(const_cast<AActor*>(HitActor))
14   Записывает в OutHitInfo.bBlockingHit значение true
15   Записывает в OutHitInfo.BoneName значение NAME_None
16   Записывает в OutHitInfo.Component значение Cast<UPrimitiveComponent>(HitActor->GetRootComponent())
19   Записывает в OutHitInfo.ImpactPoint значение HitActor->GetActorLocation()
20   Записывает в OutHitInfo.Location значение OutHitInfo.ImpactPoint
23   Записывает в OutImpulseDir значение HitInstigator ? (OutHitInfo.ImpactPoint - HitInstigator->GetActorLocation()).GetSafeNormal() : FVector::ZeroVector
28   Записывает в OutHitInfo.ImpactNormal значение -OutImpulseDir
29   Записывает в OutHitInfo.Normal значение OutHitInfo.ImpactNormal
```

<a id="sym-1326574"></a>

## FPointDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Private/Engine/DamageEvents.cpp, строка 33 · function

```
void FPointDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

AST · строки 33–38

```
36 Записывает в OutHitInfo значение HitInfo
37 Записывает в OutImpulseDir значение ShotDirection
```

<a id="sym-1326575"></a>

## FRadialDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Private/Engine/DamageEvents.cpp, строка 40 · function

```
void FRadialDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

AST · строки 40–47

```
42 Вызывает ensure(ComponentHits.Num() > 0)
45 Записывает в OutHitInfo значение ComponentHits[0]
46 Записывает в OutImpulseDir значение (OutHitInfo.ImpactPoint - Origin).GetSafeNormal()
```

<a id="sym-1326576"></a>

## FRadialDamageParams::GetDamageScale

Source/Runtime/Engine/Private/Engine/DamageEvents.cpp, строка 49 · function

```
float FRadialDamageParams::GetDamageScale(float DistanceFromEpicenter) const
```

AST · строки 49–72

```
51 Объявляет — float const ValidatedInnerRadius = FMath::Max(0.f, InnerRadius);
52 Объявляет — float const ValidatedOuterRadius = FMath::Max(OuterRadius, ValidatedInnerRadius);
53 Объявляет — float const ValidatedDist = FMath::Max(0.f, DistanceFromEpicenter);
55 Если (ValidatedDist >= ValidatedOuterRadius)
58   Возвращает 0.f
61 Если ((DamageFalloff == 0.f) || (ValidatedDist <= ValidatedInnerRadius))
64   Возвращает 1.f
68 Объявляет — float DamageScale = 1.f - ((ValidatedDist - ValidatedInnerRadius) / (ValidatedOuterRadius - ValidatedInnerRadius));
69 Записывает в DamageScale значение FMath::Pow(DamageScale, DamageFalloff)
71 Возвращает DamageScale
```

<a id="sym-1326577"></a>

## FEngineConsoleCommandExecutor::FEngineConsoleCommandExecutor

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 15 · function

```
FEngineConsoleCommandExecutor::FEngineConsoleCommandExecutor(UGameEngine * InGameEngine)
```

AST · строки 15–19

```
16 Инициализирует — : GameEngine(InGameEngine)
18 Вызывает IModularFeatures::Get().RegisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), this)
```

<a id="sym-1326578"></a>

## FEngineConsoleCommandExecutor::~FEngineConsoleCommandExecutor

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 21 · function

```
FEngineConsoleCommandExecutor::~FEngineConsoleCommandExecutor()
```

AST · строки 21–24

```
23 Вызывает IModularFeatures::Get().UnregisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), this)
```

<a id="sym-1326579"></a>

## FEngineConsoleCommandExecutor::StaticName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 26 · function

```
FName FEngineConsoleCommandExecutor::StaticName()
```

AST · строки 26–29

```
28 Возвращает GEngineConsoleCommandExecutorName
```

<a id="sym-1326580"></a>

## FEngineConsoleCommandExecutor::GetName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 31 · function

```
FName FEngineConsoleCommandExecutor::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает StaticName()
```

<a id="sym-1326581"></a>

## FEngineConsoleCommandExecutor::GetDisplayName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 36 · function

```
FText FEngineConsoleCommandExecutor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Cmd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("DisplayName", "Cmd")
```

<a id="sym-1326582"></a>

## FEngineConsoleCommandExecutor::GetDescription

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 41 · function

```
FText FEngineConsoleCommandExecutor::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "Description", "Execute Unreal Console Commands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("Description", "Execute Unreal Console Commands")
```

<a id="sym-1326583"></a>

## FEngineConsoleCommandExecutor::GetHintText

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 46 · function

```
FText FEngineConsoleCommandExecutor::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "HintText", "Enter Console Command". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("HintText", "Enter Console Command")
```

<a id="sym-1326584"></a>

## FEngineConsoleCommandExecutor::GetSuggestedCompletions

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 51 · function

```
void FEngineConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

AST · строки 51–74

```
53 Объявляет — const auto OnConsoleVariable = [&Out](const TCHAR* Name, IConsoleObject* CVar) { if (CVar->IsEnabled()) { Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString())); } };
61 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
62 Вызывает ConsoleManager.ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), Input)
63 Перебор — for (const FString& CommandName : GetDefault<UConsoleSettings>()->GetFilteredManualAutoCompleteCommands(Input))
65   Объявляет — FString HelpString;
67   Объявляет — const TCHAR* CommandNamePtr = *CommandName;
68   Если (IConsoleObject* CObj = ConsoleManager.FindConsoleObject(*FParse::Token(CommandNamePtr, /*UseEscape = */false), /*bTrackFrequentCalls = */false); CObj && CObj->IsEnabled())
70     Записывает в HelpString значение CObj->GetDetailedHelp().ToString()
72   Вызывает Out.Add(FConsoleSuggestion(CommandName, HelpString))
```

<a id="sym-1326585"></a>

## FEngineConsoleCommandExecutor::GetSuggestedCompletions::__anon96ee62f40102

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 54 · function

```
FEngineConsoleCommandExecutor::GetSuggestedCompletions::__anon96ee62f40102(const TCHAR* Name, IConsoleObject* CVar)
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [&Out]
55 Если (CVar->IsEnabled())
57   Вызывает Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString()))
```

<a id="sym-1326586"></a>

## FEngineConsoleCommandExecutor::GetExecHistory

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 76 · function

```
void FEngineConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

AST · строки 76–79

```
78 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT(""), Out)
```

<a id="sym-1326587"></a>

## FEngineConsoleCommandExecutor::Exec

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 81 · function

```
bool FEngineConsoleCommandExecutor::Exec(const TCHAR * Input)
```

AST · строки 81–95

```
83 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT(""), Input)
85 Объявляет — int32 Len = FCString::Strlen(Input);
86 Объявляет — TArray<TCHAR> Buffer;
87 Вызывает Buffer.AddZeroed(Len + 1)
89 Объявляет — bool bHandled = false;
90 Цикл с условием — while (FParse::Line(&Input, Buffer.GetData(), Buffer.Num()))
92   Обновляет bHandled операцией |= с ExecInternal(Buffer.GetData())
94 Возвращает bHandled
```

<a id="sym-1326588"></a>

## FEngineConsoleCommandExecutor::ExecInternal

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 97 · function

```
bool FEngineConsoleCommandExecutor::ExecInternal(const TCHAR * Input) const
```

AST · строки 97–109

```
99 Если (ULocalPlayer* Player = GameEngine->GetDebugLocalPlayer())
101   Объявляет — const bool bHandled = Player->Exec(Player->GetWorld(), Input, *GLog);
102   Если (bHandled)
104     Возвращает true
108 Возвращает GameEngine->Exec(GameEngine->GetGameWorld(), Input, *GLog)
```

<a id="sym-1326589"></a>

## FEngineConsoleCommandExecutor::AllowHotKeyClose

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 111 · function

```
bool FEngineConsoleCommandExecutor::AllowHotKeyClose() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1326590"></a>

## FEngineConsoleCommandExecutor::AllowMultiLine

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 116 · function

```
bool FEngineConsoleCommandExecutor::AllowMultiLine() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-1326591"></a>

## FEngineConsoleCommandExecutor::GetHotKey

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 121 · function

```
FInputChord FEngineConsoleCommandExecutor::GetHotKey() const
```

AST · строки 121–124

```
123 Возвращает {}
```

<a id="sym-1326592"></a>

## FEngineConsoleCommandExecutor::GetIterateExecutorHotKey

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.cpp, строка 126 · function

```
FInputChord FEngineConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

AST · строки 126–129

```
128 Возвращает {}
```

<a id="sym-1326593"></a>

## FEngineConsoleCommandExecutor::FEngineConsoleCommandExecutor

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 12 · prototype

```
FEngineConsoleCommandExecutor::FEngineConsoleCommandExecutor(UGameEngine * GameEngine)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326577)

<a id="sym-1326594"></a>

## FEngineConsoleCommandExecutor::~FEngineConsoleCommandExecutor

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 13 · prototype

```
FEngineConsoleCommandExecutor::~FEngineConsoleCommandExecutor()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326578)

<a id="sym-1326595"></a>

## FEngineConsoleCommandExecutor::StaticName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 15 · prototype

```
FName FEngineConsoleCommandExecutor::StaticName()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326579)

<a id="sym-1326596"></a>

## FEngineConsoleCommandExecutor::GetName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 17 · prototype

```
FName FEngineConsoleCommandExecutor::GetName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326580)

<a id="sym-1326597"></a>

## FEngineConsoleCommandExecutor::GetDisplayName

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 18 · prototype

```
FText FEngineConsoleCommandExecutor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326581)

<a id="sym-1326598"></a>

## FEngineConsoleCommandExecutor::GetDescription

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 19 · prototype

```
FText FEngineConsoleCommandExecutor::GetDescription() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326582)

<a id="sym-1326599"></a>

## FEngineConsoleCommandExecutor::GetHintText

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 20 · prototype

```
FText FEngineConsoleCommandExecutor::GetHintText() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326583)

<a id="sym-1326600"></a>

## FEngineConsoleCommandExecutor::GetSuggestedCompletions

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 22 · prototype

```
void FEngineConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326584)

<a id="sym-1326601"></a>

## FEngineConsoleCommandExecutor::GetExecHistory

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 23 · prototype

```
void FEngineConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326586)

<a id="sym-1326602"></a>

## FEngineConsoleCommandExecutor::Exec

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 24 · prototype

```
bool FEngineConsoleCommandExecutor::Exec(const TCHAR * Input)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326587)

<a id="sym-1326603"></a>

## FEngineConsoleCommandExecutor::AllowHotKeyClose

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 26 · prototype

```
bool FEngineConsoleCommandExecutor::AllowHotKeyClose() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326589)

<a id="sym-1326604"></a>

## FEngineConsoleCommandExecutor::AllowMultiLine

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 27 · prototype

```
bool FEngineConsoleCommandExecutor::AllowMultiLine() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326590)

<a id="sym-1326605"></a>

## FEngineConsoleCommandExecutor::GetHotKey

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 28 · prototype

```
FInputChord FEngineConsoleCommandExecutor::GetHotKey() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326591)

<a id="sym-1326606"></a>

## FEngineConsoleCommandExecutor::GetIterateExecutorHotKey

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 29 · prototype

```
FInputChord FEngineConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326592)

<a id="sym-1326607"></a>

## FEngineConsoleCommandExecutor::ExecInternal

Source/Runtime/Engine/Private/Engine/EngineConsoleCommandExecutor.h, строка 32 · prototype

```
bool FEngineConsoleCommandExecutor::ExecInternal(const TCHAR * Input) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326588)

<a id="sym-1326608"></a>

## UEngineCustomTimeStep::UpdateApplicationLastTime

Source/Runtime/Engine/Private/Engine/EngineCustomTimeStep.cpp, строка 9 · function

```
void UEngineCustomTimeStep::UpdateApplicationLastTime()
```

AST · строки 9–17

```
12 Если (FMath::IsNearlyZero(FApp::GetLastTime()))
14   Вызывает FApp::SetCurrentTime(FPlatformTime::Seconds() - 0.0001)
16 Вызывает FApp::UpdateLastTime()
```

<a id="sym-1326609"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Private/Engine/HitResult.cpp, строка 9 · function

```
FHitResult::FHitResult(class AActor * InActor,class UPrimitiveComponent * InComponent,FVector const & HitLoc,FVector const & HitNorm)
```

AST · строки 9–18

```
11 Вызывает FMemory::Memzero(this, sizeof(FHitResult))
12 Записывает в Location значение HitLoc
13 Записывает в ImpactPoint значение HitLoc
14 Записывает в Normal значение HitNorm
15 Записывает в ImpactNormal значение HitNorm
16 Записывает в HitObjectHandle значение FActorInstanceHandle(InActor)
17 Записывает в Component значение InComponent
```

<a id="sym-1326610"></a>

## FHitResult::NetSerialize

Source/Runtime/Engine/Private/Engine/HitResult.cpp, строка 20 · function

```
bool FHitResult::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 20–143

```
23 Объявляет — bool bImpactPointEqualsLocation = 0, bImpactNormalEqualsNormal = 0;
26 Объявляет — bool bInvalidItem = 0, bInvalidFaceIndex = 0, bNoPenetrationDepth = 0, bInvalidElementIndex = 0;
28 Если (Ar.IsSaving())
30   Записывает в bImpactPointEqualsLocation значение (ImpactPoint == Location)
31   Записывает в bImpactNormalEqualsNormal значение (ImpactNormal == Normal)
32   Записывает в bInvalidItem значение (Item == INDEX_NONE)
33   Записывает в bInvalidFaceIndex значение (FaceIndex == INDEX_NONE)
34   Записывает в bNoPenetrationDepth значение (PenetrationDepth == 0.0f)
35   Записывает в bInvalidElementIndex значение (ElementIndex == INDEX_NONE)
39 Объявляет — uint8 Flags = (bBlockingHit << 0) | (bStartPenetrating << 1) | (bImpactPointEqualsLocation << 2) | (bImpactNormalEqualsNormal << 3) | (bInvalidItem << 4) | (bInvalidFaceIndex << 5) | (bNoPenetrationDepth << 6) | (bInvalidElementIndex << 7);
40 Вызывает Ar.SerializeBits(&Flags, 8)
41 Записывает в bBlockingHit значение (Flags & (1 << 0)) ? 1 : 0
42 Записывает в bStartPenetrating значение (Flags & (1 << 1)) ? 1 : 0
43 Записывает в bImpactPointEqualsLocation значение (Flags & (1 << 2)) ? 1 : 0
44 Записывает в bImpactNormalEqualsNormal значение (Flags & (1 << 3)) ? 1 : 0
45 Записывает в bInvalidItem значение (Flags & (1 << 4)) ? 1 : 0
46 Записывает в bInvalidFaceIndex значение (Flags & (1 << 5)) ? 1 : 0
47 Записывает в bNoPenetrationDepth значение (Flags & (1 << 6)) ? 1 : 0
48 Записывает в bInvalidElementIndex значение (Flags & (1 << 7)) ? 1 : 0
52 Операция — Ar << Time
54 Записывает в bOutSuccess значение true
56 Объявляет — bool bOutSuccessLocal = true;
58 Вызывает Location.NetSerialize(Ar, Map, bOutSuccessLocal)
59 Обновляет bOutSuccess операцией &= с bOutSuccessLocal
60 Вызывает Normal.NetSerialize(Ar, Map, bOutSuccessLocal)
61 Обновляет bOutSuccess операцией &= с bOutSuccessLocal
63 Если (!bImpactPointEqualsLocation)
65   Вызывает ImpactPoint.NetSerialize(Ar, Map, bOutSuccessLocal)
66   Обновляет bOutSuccess операцией &= с bOutSuccessLocal
68 Иначе
68   Если (Ar.IsLoading())
70     Записывает в ImpactPoint значение Location
73 Если (!bImpactNormalEqualsNormal)
75   Вызывает ImpactNormal.NetSerialize(Ar, Map, bOutSuccessLocal)
76   Обновляет bOutSuccess операцией &= с bOutSuccessLocal
78 Иначе
78   Если (Ar.IsLoading())
80     Записывает в ImpactNormal значение Normal
82 Вызывает TraceStart.NetSerialize(Ar, Map, bOutSuccessLocal)
83 Обновляет bOutSuccess операцией &= с bOutSuccessLocal
84 Вызывает TraceEnd.NetSerialize(Ar, Map, bOutSuccessLocal)
85 Обновляет bOutSuccess операцией &= с bOutSuccessLocal
87 Если (!bNoPenetrationDepth)
89   Операция — Ar << PenetrationDepth
91 Иначе
91   Если (Ar.IsLoading())
93     Записывает в PenetrationDepth значение 0.0f
96 Если (Ar.IsLoading() && bOutSuccess)
98   Записывает в Distance значение (ImpactPoint - TraceStart).Size()
101 Если (!bInvalidItem)
103   Операция — Ar << Item
105 Иначе
105   Если (Ar.IsLoading())
107     Записывает в Item значение INDEX_NONE
110 Операция — Ar << PhysMaterial
112 Если (Ar.IsLoading() && Ar.EngineNetVer() < FEngineNetworkCustomVersion::HitResultInstanceHandle)
114   Объявляет — AActor* HitActor = nullptr;
115   Операция — Ar << HitActor
116   Записывает в HitObjectHandle значение HitActor
118 Иначе
120   Операция — Ar << HitObjectHandle
122 Операция — Ar << Component
123 Операция — Ar << BoneName
124 Если (!bInvalidFaceIndex)
126   Операция — Ar << FaceIndex
128 Иначе
128   Если (Ar.IsLoading())
130     Записывает в FaceIndex значение INDEX_NONE
133 Если (!bInvalidElementIndex)
135   Операция — Ar << ElementIndex
137 Иначе
137   Если (Ar.IsLoading())
139     Записывает в ElementIndex значение INDEX_NONE
142 Возвращает true
```

<a id="sym-1326611"></a>

## FHitResult::ToString

Source/Runtime/Engine/Private/Engine/HitResult.cpp, строка 145 · function

```
FString FHitResult::ToString() const
```

AST · строки 145–164

```
147 Возвращает FString::Printf(TEXT("bBlockingHit:%s bStartPenetrating:%s Time:%f Location:%s ImpactPoint:%s Normal:%s ImpactNormal:%s TraceStart:%s TraceEnd:%s PenetrationDepth:%f Item:%d PhysMaterial:%s Actor:%s Component:%s BoneName:%s FaceIndex:%d"), bBlockingHit == true ? TEXT("True") : TEXT("False"), bStartPenetrating == true ? TEXT("True") : TEXT("False"), Time, *Location.ToString(), *ImpactPoint.ToString(), *Normal.ToString(), *ImpactNormal.ToString(), *TraceStart.ToString(), *TraceEnd.ToString(), PenetrationDepth, Item, PhysMaterial.IsValid() ? *PhysMaterial->GetName() : TEXT("None"), HitObjectHandle.IsValid() ? *HitObjectHandle.GetName() : TEXT("None"), Component.IsValid() ? *Component->GetName() : TEXT("None"), BoneName.IsValid() ? *BoneName.ToString() : TEXT("None"), FaceIndex)
```

<a id="sym-1326612"></a>

## UE::Net::FHitResultNetSerializer::Serialize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FHitResultNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326629)

<a id="sym-1326613"></a>

## UE::Net::FHitResultNetSerializer::Deserialize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FHitResultNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326630)

<a id="sym-1326614"></a>

## UE::Net::FHitResultNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FHitResultNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326631)

<a id="sym-1326615"></a>

## UE::Net::FHitResultNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 60 · prototype

```
void UE::Net::FHitResultNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326632)

<a id="sym-1326616"></a>

## UE::Net::FHitResultNetSerializer::Quantize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 62 · prototype

```
void UE::Net::FHitResultNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326633)

<a id="sym-1326617"></a>

## UE::Net::FHitResultNetSerializer::Dequantize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 63 · prototype

```
void UE::Net::FHitResultNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326634)

<a id="sym-1326618"></a>

## UE::Net::FHitResultNetSerializer::IsEqual

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 65 · prototype

```
bool UE::Net::FHitResultNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326636)

<a id="sym-1326619"></a>

## UE::Net::FHitResultNetSerializer::Validate

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 66 · prototype

```
bool UE::Net::FHitResultNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326637)

<a id="sym-1326620"></a>

## UE::Net::FHitResultNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FHitResultNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326638)

<a id="sym-1326621"></a>

## UE::Net::FHitResultNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 69 · prototype

```
void UE::Net::FHitResultNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326639)

<a id="sym-1326622"></a>

## UE::Net::FHitResultNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::FHitResultNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326635)

<a id="sym-1326623"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 77 · prototype

```
UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326641)

<a id="sym-1326624"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 80 · prototype

```
void UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326642)

<a id="sym-1326625"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 81 · prototype

```
void UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326643)

<a id="sym-1326626"></a>

## UE::Net::FHitResultNetSerializer::GetMemberChangeMask

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 100 · prototype

```
FNetBitArrayView UE::Net::FHitResultNetSerializer::GetMemberChangeMask(uint32 * MemberMaskStorage,uint32 MemberCount,uint32 ReplicationFlags)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326628)

<a id="sym-1326627"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 110 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FHitResultNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1326628"></a>

## UE::Net::FHitResultNetSerializer::GetMemberChangeMask

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 120 · function

```
FNetBitArrayView UE::Net::FHitResultNetSerializer::GetMemberChangeMask(uint32 * MemberMaskStorage,uint32 MemberCount,uint32 ReplicationFlags)
```

AST · строки 120–140

```
122 Объявляет — FNetBitArrayView MemberMask(MemberMaskStorage, MemberCount, FNetBitArrayView::NoResetNoValidate);
125 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_ImpactPoint], (ReplicationFlags & EReplicationFlags::ImpactPointEqualsLocation) == 0)
126 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_ImpactNormal], (ReplicationFlags & EReplicationFlags::ImpactNormalEqualsNormal) == 0)
127 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_PenetrationDepth], (ReplicationFlags & EReplicationFlags::NoPenetrationDepth) == 0)
128 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_Item], (ReplicationFlags & EReplicationFlags::InvalidItem) == 0)
129 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_FaceIndex], (ReplicationFlags & EReplicationFlags::InvalidFaceIndex) == 0)
130 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_ElementIndex], (ReplicationFlags & EReplicationFlags::InvalidElementIndex) == 0)
133 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_Distance], false)
136 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_bBlockingHit], false)
137 Вызывает MemberMask.SetBitValue(PropertyToMemberIndex[EPropertyName::PropertyName_bStartPenetrating], false)
139 Возвращает MemberMask
```

<a id="sym-1326629"></a>

## UE::Net::FHitResultNetSerializer::Serialize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 142 · function

```
void UE::Net::FHitResultNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 142–183

```
144 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
146 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
148 Объявляет — const uint32 ReplicationFlags = Value.ReplicationFlags;
149 Вызывает Writer->WriteBits(ReplicationFlags, FHitResultNetSerializer::ReplicatedFlagCount)
154 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForHitResult.StateDescriptor.GetReference();
155 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
156 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
157 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
159 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
162 Объявляет — uint32 MemberMaskStorage = ~0U;
163 Объявляет — FNetBitArrayView MemberMask = GetMemberChangeMask(&MemberMaskStorage, MemberCount, ReplicationFlags);
165 Цикл — for (uint32 MemberIndex = 0; MemberIndex < MemberCount; ++MemberIndex)
167   Если (!MemberMask.GetBit(MemberIndex))
169     Переходит к следующей итерации — continue;
172   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
173   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
175   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIndex].DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
176   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberSerializerDescriptor.Serializer->Name, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
178   Объявляет — FNetSerializeArgs MemberSerializeArgs;
179   Записывает в MemberSerializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
180   Записывает в MemberSerializeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Value.HitResult) + MemberDescriptor.InternalMemberOffset
181   Вызывает MemberSerializerDescriptor.Serializer->Serialize(Context, MemberSerializeArgs)
```

<a id="sym-1326630"></a>

## UE::Net::FHitResultNetSerializer::Deserialize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 185 · function

```
void UE::Net::FHitResultNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 185–225

```
187 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
189 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
191 Объявляет — const uint32 ReplicationFlags = Reader->ReadBits(FHitResultNetSerializer::ReplicatedFlagCount);
192 Записывает в Target.ReplicationFlags значение ReplicationFlags
196 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForHitResult.StateDescriptor.GetReference();
197 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
198 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
199 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
201 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
204 Объявляет — uint32 MemberMaskStorage = ~0U;
205 Объявляет — FNetBitArrayView MemberMask = GetMemberChangeMask(&MemberMaskStorage, MemberCount, ReplicationFlags);
207 Цикл — for (uint32 MemberIndex = 0; MemberIndex < MemberCount; ++MemberIndex)
209   Если (!MemberMask.GetBit(MemberIndex))
211     Переходит к следующей итерации — continue;
214   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
215   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
217   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIndex].DebugName, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
218   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberSerializerDescriptor.Serializer->Name, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
220   Объявляет — FNetDeserializeArgs MemberDeserializeArgs;
221   Записывает в MemberDeserializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
222   Записывает в MemberDeserializeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&Target.HitResult) + MemberDescriptor.InternalMemberOffset
223   Вызывает MemberSerializerDescriptor.Serializer->Deserialize(Context, MemberDeserializeArgs)
```

<a id="sym-1326631"></a>

## UE::Net::FHitResultNetSerializer::SerializeDelta

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 227 · function

```
void UE::Net::FHitResultNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

Передаёт управление Serialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает Serialize(Context, Args)
```

<a id="sym-1326632"></a>

## UE::Net::FHitResultNetSerializer::DeserializeDelta

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 232 · function

```
void UE::Net::FHitResultNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

Передаёт управление Deserialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Deserialize(Context, Args)
```

<a id="sym-1326633"></a>

## UE::Net::FHitResultNetSerializer::Quantize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 237 · function

```
void UE::Net::FHitResultNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 237–262

```
239 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
240 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
242 Объявляет — uint32 ReplicationFlags = 0;
245 Обновляет ReplicationFlags операцией |= с SourceValue.ImpactPoint == SourceValue.Location ? EReplicationFlags::ImpactPointEqualsLocation : 0U
246 Обновляет ReplicationFlags операцией |= с SourceValue.ImpactNormal == SourceValue.Normal ? EReplicationFlags::ImpactNormalEqualsNormal : 0U
247 Обновляет ReplicationFlags операцией |= с SourceValue.Item == INDEX_NONE ? EReplicationFlags::InvalidItem : 0U
248 Обновляет ReplicationFlags операцией |= с SourceValue.FaceIndex == INDEX_NONE ? EReplicationFlags::InvalidFaceIndex : 0U
249 Обновляет ReplicationFlags операцией |= с (SourceValue.PenetrationDepth == 0.0f) ? EReplicationFlags::NoPenetrationDepth : 0U
250 Обновляет ReplicationFlags операцией |= с SourceValue.ElementIndex == INDEX_NONE ? EReplicationFlags::InvalidElementIndex : 0U
251 Обновляет ReplicationFlags операцией |= с SourceValue.bBlockingHit ? EReplicationFlags::BlockingHit : 0U
252 Обновляет ReplicationFlags операцией |= с SourceValue.bStartPenetrating ? EReplicationFlags::StartPenetrating : 0U
254 Записывает в TargetValue.ReplicationFlags значение ReplicationFlags
257 Объявляет — FNetQuantizeArgs HitResultQuantizeArgs = {};
258 Записывает в HitResultQuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
259 Записывает в HitResultQuantizeArgs.Source значение Args.Source
260 Записывает в HitResultQuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.HitResult)
261 Вызывает StructNetSerializer->Quantize(Context, HitResultQuantizeArgs)
```

<a id="sym-1326634"></a>

## UE::Net::FHitResultNetSerializer::Dequantize

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 264 · function

```
void UE::Net::FHitResultNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 264–314

```
266 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
267 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
269 Объявляет — const uint32 ReplicatonFlags = SourceValue.ReplicationFlags;
272 Объявляет — FNetDequantizeArgs HitResultQuantizeArgs = {};
273 Записывает в HitResultQuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
274 Записывает в HitResultQuantizeArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
275 Записывает в HitResultQuantizeArgs.Target значение Args.Target
276 Вызывает StructNetSerializer->Dequantize(Context, HitResultQuantizeArgs)
278 Если (ReplicatonFlags & EReplicationFlags::ImpactPointEqualsLocation)
280   Записывает в TargetValue.ImpactPoint значение TargetValue.Location
283 Если (ReplicatonFlags & EReplicationFlags::ImpactNormalEqualsNormal)
285   Записывает в TargetValue.ImpactNormal значение TargetValue.Normal
288 Если (ReplicatonFlags & EReplicationFlags::InvalidItem)
290   Записывает в TargetValue.Item значение INDEX_NONE
293 Если (ReplicatonFlags & EReplicationFlags::InvalidFaceIndex)
295   Записывает в TargetValue.FaceIndex значение INDEX_NONE
298 Если (ReplicatonFlags & EReplicationFlags::NoPenetrationDepth)
300   Записывает в TargetValue.PenetrationDepth значение 0.f
303 Если (ReplicatonFlags & EReplicationFlags::InvalidElementIndex)
305   Записывает в TargetValue.ElementIndex значение INDEX_NONE
309 Записывает в TargetValue.Distance значение (TargetValue.ImpactPoint - TargetValue.TraceStart).Size()
312 Записывает в TargetValue.bBlockingHit значение (ReplicatonFlags & EReplicationFlags::BlockingHit) != 0U ? 1 : 0
313 Записывает в TargetValue.bStartPenetrating значение (ReplicatonFlags & EReplicationFlags::StartPenetrating) != 0U ? 1 : 0
```

<a id="sym-1326635"></a>

## UE::Net::FHitResultNetSerializer::CollectNetReferences

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 316 · function

```
void UE::Net::FHitResultNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 316–324

```
318 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
320 Объявляет — FNetCollectReferencesArgs HitResultCollectReferencesArgs = Args;
321 Записывает в HitResultCollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
322 Записывает в HitResultCollectReferencesArgs.Source значение NetSerializerValuePointer(&Value.HitResult)
323 Вызывает StructNetSerializer->CollectNetReferences(Context, HitResultCollectReferencesArgs)
```

<a id="sym-1326636"></a>

## UE::Net::FHitResultNetSerializer::IsEqual

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 326 · function

```
bool UE::Net::FHitResultNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 326–390

```
328 Если (Args.bStateIsQuantized)
330   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
331   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
333   Если (Value0.ReplicationFlags != Value1.ReplicationFlags)
335     Возвращает false
339   Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForHitResult.StateDescriptor.GetReference();
340   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
341   Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
342   Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
344   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
347   Объявляет — uint32 MemberMaskStorage = ~0U;
348   Объявляет — FNetBitArrayView MemberMask = GetMemberChangeMask(&MemberMaskStorage, MemberCount, Value0.ReplicationFlags);
350   Объявляет — FNetIsEqualArgs MemberArgs;
351   Записывает в MemberArgs.Version значение 0
352   Записывает в MemberArgs.bStateIsQuantized значение Args.bStateIsQuantized
354   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
356     Если (!MemberMask.GetBit(MemberIt))
358       Переходит к следующей итерации — continue;
361     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
362     Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
363     Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
365     Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
366     Объявляет — const uint32 MemberOffset = MemberDescriptor.InternalMemberOffset;
367     Записывает в MemberArgs.Source0 значение reinterpret_cast<NetSerializerValuePointer>(&Value0.HitResult) + MemberDescriptor.InternalMemberOffset
368     Записывает в MemberArgs.Source1 значение reinterpret_cast<NetSerializerValuePointer>(&Value1.HitResult) + MemberDescriptor.InternalMemberOffset
370     Если (!Serializer->IsEqual(Context, MemberArgs))
372       Возвращает false
376 Иначе
378   Объявляет — FNetIsEqualArgs HitResultEqualArgs = Args;
379   Записывает в HitResultEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
380   Записывает в HitResultEqualArgs.Source0 значение NetSerializerValuePointer(Args.Source0)
381   Записывает в HitResultEqualArgs.Source1 значение NetSerializerValuePointer(Args.Source1)
383   Если (!StructNetSerializer->IsEqual(Context, HitResultEqualArgs))
385     Возвращает false
389 Возвращает true
```

<a id="sym-1326637"></a>

## UE::Net::FHitResultNetSerializer::Validate

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 392 · function

```
bool UE::Net::FHitResultNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 392–405

```
394 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
396 Объявляет — FNetValidateArgs HitResultValidateArgs = {};
397 Записывает в HitResultValidateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
398 Записывает в HitResultValidateArgs.Source значение Args.Source
399 Если (!StructNetSerializer->Validate(Context, HitResultValidateArgs))
401   Возвращает false
404 Возвращает true
```

<a id="sym-1326638"></a>

## UE::Net::FHitResultNetSerializer::CloneDynamicState

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 407 · function

```
void UE::Net::FHitResultNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 407–420

```
409 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
410 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
412 Если (EnumHasAnyFlags(HitResultStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState))
414   Объявляет — FNetCloneDynamicStateArgs HitResultCloneDynamicStateArgs = {};
415   Записывает в HitResultCloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
416   Записывает в HitResultCloneDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
417   Записывает в HitResultCloneDynamicStateArgs.Target значение NetSerializerValuePointer(&TargetValue.HitResult)
418   Вызывает StructNetSerializer->CloneDynamicState(Context, HitResultCloneDynamicStateArgs)
```

<a id="sym-1326639"></a>

## UE::Net::FHitResultNetSerializer::FreeDynamicState

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 422 · function

```
void UE::Net::FHitResultNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 422–433

```
424 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
426 Если (EnumHasAnyFlags(HitResultStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState))
428   Объявляет — FNetFreeDynamicStateArgs HitResultFreeDynamicStateArgs = {};
429   Записывает в HitResultFreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
430   Записывает в HitResultFreeDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
431   Вызывает StructNetSerializer->FreeDynamicState(Context, HitResultFreeDynamicStateArgs)
```

<a id="sym-1326640"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 436 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_HitResult,FHitResultNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1326641"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 438 · function

```
UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_HitResult. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 438–441

```
440 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_HitResult)
```

<a id="sym-1326642"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 443 · function

```
void UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_HitResult. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 443–446

```
445 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_HitResult)
```

<a id="sym-1326643"></a>

## UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Engine/Private/Engine/HitResultNetSerializer.cpp, строка 448 · function

```
void UE::Net::FHitResultNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 448–521

```
453 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
454 Записывает в Params.SkipCheckForCustomNetSerializerForStruct значение true
456 Объявляет — const UStruct* HitResultStruct = FHitResult::StaticStruct();
464 Записывает в StructNetSerializerConfigForHitResult.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(HitResultStruct, Params)
465 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForHitResult.StateDescriptor.GetReference();
466 Вызывает check(Descriptor != nullptr)
467 Записывает в HitResultStateTraits значение Descriptor->Traits
469 Если (Descriptor->MemberCount > 32U)
471   Вызывает LowLevelFatalError(TEXT("FHitResultNetSerializer has more than 32 replicated members (%u) needs to be updated."), Descriptor->MemberCount)
475 Объявляет — FName PropertyNames[EPropertyName::PropertyName_ConditionallyReplicatedPropertyCount];
477 Записывает в PropertyNames[PropertyName_FaceIndex] значение FName("FaceIndex")
478 Записывает в PropertyNames[PropertyName_Distance] значение FName("Distance")
479 Записывает в PropertyNames[PropertyName_ImpactPoint] значение FName("ImpactPoint")
480 Записывает в PropertyNames[PropertyName_ImpactNormal] значение FName("ImpactNormal")
481 Записывает в PropertyNames[PropertyName_PenetrationDepth] значение FName("PenetrationDepth")
482 Записывает в PropertyNames[PropertyName_Item] значение FName("Item")
483 Записывает в PropertyNames[PropertyName_ElementIndex] значение FName("ElementIndex")
484 Записывает в PropertyNames[PropertyName_bBlockingHit] значение FName("bBlockingHit")
485 Записывает в PropertyNames[PropertyName_bStartPenetrating] значение FName("bStartPenetrating")
487 Объявляет — uint32 FoundPropertyMask = 0;
490 Объявляет — const FProperty*const*MemberProperties = Descriptor->MemberProperties;
491 Цикл — for (uint32 PropertyIndex = 0; PropertyIndex != EPropertyName::PropertyName_ConditionallyReplicatedPropertyCount; ++PropertyIndex)
493   Перебор — for (const FProperty*const& MemberProperty : MakeArrayView(MemberProperties, Descriptor->MemberCount))
495     Объявляет — const SIZE_T MemberIndex = &MemberProperty - MemberProperties;
496     Если (MemberProperty->GetFName() == PropertyNames[PropertyIndex])
498       Обновляет FoundPropertyMask операцией |= с 1U << PropertyIndex
500       Записывает в FHitResultNetSerializer::PropertyToMemberIndex[PropertyIndex] значение MemberIndex
501       Выходит из ближайшего цикла или switch — break;
506 Если (FoundPropertyMask != (1U << EPropertyName::PropertyName_ConditionallyReplicatedPropertyCount) - 1U)
508   Вызывает LowLevelFatalError(TEXT("%s"), TEXT("Couldn't find expected replicated members in FHitResult."))
512 Объявляет — constexpr SIZE_T OffsetOfHitResult = offsetof(FQuantizedType, HitResult);
513 Если ((sizeof(FQuantizedType::HitResult) < Descriptor->InternalSize) || (((OffsetOfHitResult/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfHitResult))
515   Вызывает LowLevelFatalError(TEXT("FQuantizedType::HitResult has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::HitResult)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
520 Вызывает ValidateForwardingNetSerializerTraits(&UE_NET_GET_SERIALIZER(FHitResultNetSerializer), HitResultStateTraits)
```

<a id="sym-1326644"></a>

## ULODSyncInterface::ULODSyncInterface

Source/Runtime/Engine/Private/Engine/LODSyncInterface.cpp, строка 7 · function

```
ULODSyncInterface::ULODSyncInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1326645"></a>

## FOverlapResult::GetItemIndexInternal

Source/Runtime/Engine/Private/Engine/OverlapResult.cpp, строка 9 · function

```
int32 FOverlapResult::GetItemIndexInternal() const
```

AST · строки 9–12

```
11 Возвращает ItemIndex
```

<a id="sym-1326646"></a>

## FOverlapResult::GetItemIndex

Source/Runtime/Engine/Private/Engine/OverlapResult.cpp, строка 14 · function

```
int32 FOverlapResult::GetItemIndex() const
```

AST · строки 14–21

```
16 Если (const IPhysicsBodyInstanceOwner* BodyInstanceOwner = IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromOverlapResult(*this))
18   Возвращает BodyInstanceOwner->IsMultiBodyOverlap() ? ItemIndex : INDEX_NONE
20 Возвращает INDEX_NONE
```

<a id="sym-1326647"></a>

## FOverlapResult::SetItemIndex

Source/Runtime/Engine/Private/Engine/OverlapResult.cpp, строка 23 · function

```
void FOverlapResult::SetItemIndex(const int32 InItemIndex)
```

Выполняет присваивание ItemIndex из InItemIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в ItemIndex значение InItemIndex
```

<a id="sym-1326648"></a>

## PoseWatchUtil::GetChildrenPoseWatchOf

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 20 · function

```
TSet<UPoseWatch * > PoseWatchUtil::GetChildrenPoseWatchOf(const UPoseWatchFolder * Folder,const UAnimBlueprint * AnimBlueprint)
```

AST · строки 20–33

```
22 Объявляет — TSet<UPoseWatch*> Children;
24 Перебор — for (UPoseWatch* SomePoseWatch : AnimBlueprint->PoseWatches)
26   Если (SomePoseWatch->IsIn(Folder))
28     Вызывает Children.Add(SomePoseWatch)
32 Возвращает Children
```

<a id="sym-1326649"></a>

## PoseWatchUtil::GetChildrenPoseWatchFoldersOf

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 35 · function

```
TSet<UPoseWatchFolder * > PoseWatchUtil::GetChildrenPoseWatchFoldersOf(const UPoseWatchFolder * Folder,const UAnimBlueprint * AnimBlueprint)
```

AST · строки 35–48

```
37 Объявляет — TSet<UPoseWatchFolder*> Children;
39 Перебор — for (UPoseWatchFolder* SomePoseWatchFolder : AnimBlueprint->PoseWatchFolders)
41   Если (SomePoseWatchFolder->IsIn(Folder))
43     Вызывает Children.Add(SomePoseWatchFolder)
47 Возвращает Children
```

<a id="sym-1326650"></a>

## PoseWatchUtil::FindUniqueNameInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 50 · function

```
FText PoseWatchUtil::FindUniqueNameInParent(TParent * InParent,const TItem * InItem)
```

AST · строки 50–62

```
52 Объявляет — static const FTextFormat LabelFormat = FTextFormat::FromString("{0}{1}");
54 Объявляет — FText NewLabel = InItem->GetLabel();
56 Цикл — for (uint32 Counter = 1; !InItem->IsLabelUniqueInParent(NewLabel, InParent); ++Counter)
58   Записывает в NewLabel значение FText::Format(LabelFormat, InItem->GetLabel(), FText::AsNumber(Counter))
61 Возвращает NewLabel
```

<a id="sym-1326651"></a>

## PoseWatchUtil::ChoosePoseWatchColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 64 · function

```
FColor PoseWatchUtil::ChoosePoseWatchColor()
```

Возвращает результат FColor::MakeRandomColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FColor::MakeRandomColor()
```

<a id="sym-1326652"></a>

## UPoseWatchFolder::UPoseWatchFolder

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 73 · function

```
UPoseWatchFolder::UPoseWatchFolder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 73–79

```
74 Инициализирует — : Super(ObjectInitializer)
76 Ветка препроцессора — #if WITH_EDITOR
77   Записывает в Label значение GetDefaultLabel()
```

<a id="sym-1326653"></a>

## UPoseWatchFolder::GetPath

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 83 · function

```
const FText UPoseWatchFolder::GetPath() const
```

AST · строки 83–90

```
85 Если (Parent.Get() != nullptr)
87   Возвращает FText::Format(LOCTEXT("Path", "{0}/{1}"), Parent->GetPath(), Label)
89 Возвращает Label
```

<a id="sym-1326654"></a>

## UPoseWatchFolder::GetDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 92 · function

```
FText UPoseWatchFolder::GetDefaultLabel() const
```

Возвращает результат LOCTEXT с аргументами "PoseWatchFolderDefaultName", "NewFolder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("PoseWatchFolderDefaultName", "NewFolder")
```

<a id="sym-1326655"></a>

## UPoseWatchFolder::GetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 97 · function

```
FText UPoseWatchFolder::GetLabel() const
```

AST · строки 97–100

```
99 Возвращает Label
```

<a id="sym-1326656"></a>

## UPoseWatchFolder::GetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 102 · function

```
bool UPoseWatchFolder::GetIsVisible() const
```

AST · строки 102–105

```
104 Возвращает bIsVisible
```

<a id="sym-1326657"></a>

## UPoseWatchFolder::GetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 107 · function

```
UPoseWatchFolder * UPoseWatchFolder::GetParent() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Parent.Get()
```

<a id="sym-1326658"></a>

## UPoseWatchFolder::SetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 112 · function

```
bool UPoseWatchFolder::SetParent(UPoseWatchFolder * InParent,bool bForce)
```

AST с фрагментами · строки 112–127

```
114 Если (IsLabelUniqueInParent(Label, InParent))
116   Записывает в Parent значение InParent
117   Возвращает true
119 Иначе
119   Если (bForce)
121     Записывает в Label значение FindUniqueNameInParent(InParent)
122     Объявляет — check(IsLabelUniqueInParent(Label, InParent)) Parent = InParent;
124     Возвращает true
126 Возвращает false
```

<a id="sym-1326659"></a>

## UPoseWatchFolder::IsLabelUniqueInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 129 · function

```
bool UPoseWatchFolder::IsLabelUniqueInParent(const FText & InLabel,UPoseWatchFolder * InFolder) const
```

AST · строки 129–144

```
131 Перебор — for (UPoseWatchFolder* SomeChildFolder : PoseWatchUtil::GetChildrenPoseWatchFoldersOf(InFolder, GetAnimBlueprint()))
133   Если (SomeChildFolder->GetLabel().ToString().Equals(InLabel.ToString()))
135     Если (SomeChildFolder != this)
137       Возвращает false
141 Возвращает true
```

<a id="sym-1326660"></a>

## UPoseWatchFolder::MoveTo

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 146 · function

```
void UPoseWatchFolder::MoveTo(UPoseWatchFolder * InFolder)
```

Передаёт управление SetParent с аргументами InFolder. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает SetParent(InFolder)
```

<a id="sym-1326661"></a>

## UPoseWatchFolder::SetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 151 · function

```
bool UPoseWatchFolder::SetLabel(const FText & InLabel)
```

AST · строки 151–160

```
153 Объявляет — FText NewLabel = FText::TrimPrecedingAndTrailing(InLabel);
154 Если (IsLabelUniqueInParent(NewLabel, Parent.Get()))
156   Записывает в Label значение NewLabel
157   Возвращает true
159 Возвращает false
```

<a id="sym-1326662"></a>

## UPoseWatchFolder::SetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 162 · function

```
void UPoseWatchFolder::SetIsVisible(bool bInIsVisible,bool bUpdateChildren)
```

AST · строки 162–184

```
165 Если (!HasPoseWatchDescendents() && bInIsVisible)
167   Записывает в bIsVisible значение false
168   Завершает вызов без значения
171 Записывает в bIsVisible значение bInIsVisible
173 Если (bUpdateChildren)
175   Перебор — for (UPoseWatch* SomePoseWatch : PoseWatchUtil::GetChildrenPoseWatchOf(this, GetAnimBlueprint()))
177     Вызывает SomePoseWatch->SetIsVisible(bInIsVisible)
179   Перебор — for (UPoseWatchFolder* SomeChildFolder : PoseWatchUtil::GetChildrenPoseWatchFoldersOf(this, GetAnimBlueprint()))
181     Вызывает SomeChildFolder->SetIsVisible(bInIsVisible)
```

<a id="sym-1326663"></a>

## UPoseWatchFolder::SetIsExpanded

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 186 · function

```
void UPoseWatchFolder::SetIsExpanded(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-1326664"></a>

## UPoseWatchFolder::GetIsExpanded

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 191 · function

```
bool UPoseWatchFolder::GetIsExpanded() const
```

AST · строки 191–194

```
193 Возвращает bIsExpanded
```

<a id="sym-1326665"></a>

## UPoseWatchFolder::OnRemoved

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 196 · function

```
void UPoseWatchFolder::OnRemoved()
```

AST · строки 196–217

```
199 Перебор — for (UPoseWatch* SomePoseWatch : PoseWatchUtil::GetChildrenPoseWatchOf(this, GetAnimBlueprint()))
201   Вызывает SomePoseWatch->SetParent(Parent.Get(), /* bForce*/ true)
203 Перебор — for (UPoseWatchFolder* SomePoseWatchFolder : PoseWatchUtil::GetChildrenPoseWatchFoldersOf(this, GetAnimBlueprint()))
205   Вызывает SomePoseWatchFolder->SetParent(Parent.Get(), /* bForce*/ true)
208 Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(GetOuter());
209 Вызывает AnimBlueprint->PoseWatchFolders.Remove(this)
211 Если (Parent.IsValid())
213   Вызывает Parent->UpdateVisibility()
216 Вызывает AnimationEditorUtils::OnPoseWatchesChanged().Broadcast(GetAnimBlueprint(), nullptr)
```

<a id="sym-1326666"></a>

## UPoseWatchFolder::UpdateVisibility

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 219 · function

```
void UPoseWatchFolder::UpdateVisibility()
```

AST · строки 219–237

```
221 Объявляет — bool bNewIsVisible = false;
223 Перебор — for (UPoseWatch* SomePoseWatch : PoseWatchUtil::GetChildrenPoseWatchOf(this, GetAnimBlueprint()))
225   Обновляет bNewIsVisible операцией |= с SomePoseWatch->GetIsVisible()
227 Перебор — for (UPoseWatchFolder* SomePoseWatchFolder : PoseWatchUtil::GetChildrenPoseWatchFoldersOf(this, GetAnimBlueprint()))
229   Обновляет bNewIsVisible операцией |= с SomePoseWatchFolder->GetIsVisible()
232 Вызывает SetIsVisible(bNewIsVisible, false)
233 Если (Parent.IsValid())
235   Вызывает Parent->UpdateVisibility()
```

<a id="sym-1326667"></a>

## UPoseWatchFolder::GetAnimBlueprint

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 239 · function

```
UAnimBlueprint * UPoseWatchFolder::GetAnimBlueprint() const
```

AST · строки 239–242

```
241 Возвращает CastChecked<UAnimBlueprint>(GetOuter())
```

<a id="sym-1326668"></a>

## UPoseWatchFolder::IsIn

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 244 · function

```
bool UPoseWatchFolder::IsIn(const UPoseWatchFolder * InFolder) const
```

AST · строки 244–247

```
246 Возвращает Parent.Get() == InFolder
```

<a id="sym-1326669"></a>

## UPoseWatchFolder::IsDescendantOf

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 249 · function

```
bool UPoseWatchFolder::IsDescendantOf(const UPoseWatchFolder * InFolder) const
```

AST · строки 249–266

```
251 Если (IsIn(InFolder))
253   Возвращает true
256 Объявляет — TWeakObjectPtr<UPoseWatchFolder> ParentFolder = Parent;
257 Цикл с условием — while (ParentFolder.IsValid())
259   Если (ParentFolder->IsIn(InFolder))
261     Возвращает true
263   Записывает в ParentFolder значение ParentFolder->Parent
265 Возвращает false
```

<a id="sym-1326670"></a>

## UPoseWatchFolder::IsAssignedFolder

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 268 · function

```
bool UPoseWatchFolder::IsAssignedFolder() const
```

Результат определяет оператор != для левого операнда Parent и правого операнда nullptr.

AST · строки 268–271

```
270 Возвращает Parent != nullptr
```

<a id="sym-1326671"></a>

## UPoseWatchFolder::ValidateLabelRename

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 273 · function

```
bool UPoseWatchFolder::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 273–288

```
275 Объявляет — FText UseLabel = FText::TrimPrecedingAndTrailing(InLabel);
276 Если (UseLabel.IsEmptyOrWhitespace())
278   Записывает в OutErrorMessage значение LOCTEXT("PoseWatchFolderNameEmpty", "A pose watch folder must have a label")
279   Возвращает false
282 Если (!IsLabelUniqueInParent(UseLabel, Parent.Get()))
284   Записывает в OutErrorMessage значение LOCTEXT("PoseWatchFolderNameTaken", "A folder already has this name at this level")
285   Возвращает false
287 Возвращает true
```

<a id="sym-1326672"></a>

## UPoseWatchFolder::HasChildren

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 290 · function

```
bool UPoseWatchFolder::HasChildren() const
```

AST · строки 290–301

```
292 Если (PoseWatchUtil::GetChildrenPoseWatchFoldersOf(this, GetAnimBlueprint()).Num() > 0)
294   Возвращает true
296 Если (PoseWatchUtil::GetChildrenPoseWatchOf(this, GetAnimBlueprint()).Num() > 0)
298   Возвращает true
300 Возвращает false
```

<a id="sym-1326673"></a>

## UPoseWatchFolder::SetUniqueDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 303 · function

```
void UPoseWatchFolder::SetUniqueDefaultLabel()
```

AST · строки 303–307

```
305 Записывает в Label значение GetDefaultLabel()
306 Записывает в Label значение FindUniqueNameInParent(Parent.Get())
```

<a id="sym-1326674"></a>

## UPoseWatchFolder::FindUniqueNameInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 309 · function

```
FText UPoseWatchFolder::FindUniqueNameInParent(UPoseWatchFolder * InFolder) const
```

Возвращает результат PoseWatchUtil::FindUniqueNameInParent с аргументами InFolder, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает PoseWatchUtil::FindUniqueNameInParent(InFolder, this)
```

<a id="sym-1326675"></a>

## UPoseWatchFolder::HasPoseWatchChildren

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 314 · function

```
bool UPoseWatchFolder::HasPoseWatchChildren() const
```

AST · строки 314–317

```
316 Возвращает PoseWatchUtil::GetChildrenPoseWatchOf(this, GetAnimBlueprint()).Num() > 0
```

<a id="sym-1326676"></a>

## UPoseWatchFolder::HasPoseWatchDescendents

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 319 · function

```
bool UPoseWatchFolder::HasPoseWatchDescendents() const
```

AST · строки 319–333

```
321 Если (HasPoseWatchChildren())
323   Возвращает true
325 Перебор — for (UPoseWatchFolder* SomePoseWatchFolder : PoseWatchUtil::GetChildrenPoseWatchFoldersOf(this, GetAnimBlueprint()))
327   Если (SomePoseWatchFolder->HasPoseWatchDescendents())
329     Возвращает true
332 Возвращает false
```

<a id="sym-1326677"></a>

## UPoseWatchElement::GetDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 337 · function

```
FText UPoseWatchElement::GetDefaultLabel() const
```

Возвращает результат LOCTEXT с аргументами "NewPoseWatchElement", "Pose Watch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает LOCTEXT("NewPoseWatchElement", "Pose Watch")
```

<a id="sym-1326678"></a>

## UPoseWatchElement::GetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 342 · function

```
FText UPoseWatchElement::GetLabel() const
```

AST · строки 342–345

```
344 Возвращает Label
```

<a id="sym-1326679"></a>

## UPoseWatchElement::GetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 347 · function

```
bool UPoseWatchElement::GetIsVisible() const
```

AST · строки 347–350

```
349 Возвращает bIsVisible
```

<a id="sym-1326680"></a>

## UPoseWatchElement::GetIsEnabled

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 352 · function

```
bool UPoseWatchElement::GetIsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 352–355

```
354 Возвращает true
```

<a id="sym-1326681"></a>

## UPoseWatchElement::GetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 357 · function

```
UPoseWatch * UPoseWatchElement::GetParent() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает Parent.Get()
```

<a id="sym-1326682"></a>

## UPoseWatchElement::SetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 362 · function

```
void UPoseWatchElement::SetParent(UPoseWatch * InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–365

```
364 Записывает в Parent значение InParent
```

<a id="sym-1326683"></a>

## UPoseWatchElement::SetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 367 · function

```
bool UPoseWatchElement::SetLabel(const FText & InLabel)
```

AST · строки 367–376

```
369 Если (Parent.IsValid() && IsLabelUniqueInParent(InLabel, Parent.Get()))
371   Записывает в Label значение InLabel
372   Возвращает true
375 Возвращает false
```

<a id="sym-1326684"></a>

## UPoseWatchElement::SetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 378 · function

```
void UPoseWatchElement::SetIsVisible(bool bInIsVisible)
```

AST · строки 378–386

```
380 Записывает в bIsVisible значение bInIsVisible
382 Если (Parent.IsValid())
384   Вызывает Parent->UpdateVisibility()
```

<a id="sym-1326685"></a>

## UPoseWatchElement::ValidateLabelRename

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 388 · function

```
bool UPoseWatchElement::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 388–397

```
390 Если (!IsLabelUniqueInParent(InLabel, Parent.Get()))
392   Записывает в OutErrorMessage значение LOCTEXT("PoseWatchElementNameTaken", "A element already has this name in this node watch")
393   Возвращает false
396 Возвращает true
```

<a id="sym-1326686"></a>

## UPoseWatchElement::IsLabelUniqueInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 399 · function

```
bool UPoseWatchElement::IsLabelUniqueInParent(const FText & InLabel,UPoseWatch * InParent) const
```

AST · строки 399–412

```
401 Перебор — for (TObjectPtr<UPoseWatchElement>& Element : InParent->GetElements())
403   Если (Element->GetLabel().ToString().Equals(InLabel.ToString()))
405     Если (Element != this)
407       Возвращает false
411 Возвращает true
```

<a id="sym-1326687"></a>

## UPoseWatchElement::SetUniqueDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 414 · function

```
void UPoseWatchElement::SetUniqueDefaultLabel()
```

AST · строки 414–418

```
416 Записывает в Label значение GetDefaultLabel()
417 Записывает в Label значение FindUniqueNameInParent(Parent.Get())
```

<a id="sym-1326688"></a>

## UPoseWatchElement::SetUniqueLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 420 · function

```
void UPoseWatchElement::SetUniqueLabel(const FText & InLabel)
```

AST · строки 420–424

```
422 Записывает в Label значение InLabel
423 Записывает в Label значение FindUniqueNameInParent(Parent.Get())
```

<a id="sym-1326689"></a>

## UPoseWatchElement::GetColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 426 · function

```
FColor UPoseWatchElement::GetColor() const
```

AST · строки 426–429

```
428 Возвращает Color
```

<a id="sym-1326690"></a>

## UPoseWatchElement::SetColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 431 · function

```
void UPoseWatchElement::SetColor(const FColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в Color значение InColor
```

<a id="sym-1326691"></a>

## UPoseWatchElement::HasColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 436 · function

```
bool UPoseWatchElement::HasColor() const
```

AST · строки 436–439

```
438 Возвращает bHasColor
```

<a id="sym-1326692"></a>

## UPoseWatchElement::SetHasColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 441 · function

```
void UPoseWatchElement::SetHasColor(const bool bInHasColor)
```

Выполняет присваивание bHasColor из bInHasColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–444

```
443 Записывает в bHasColor значение bInHasColor
```

<a id="sym-1326693"></a>

## UPoseWatchElement::GetIconName

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 446 · function

```
FName UPoseWatchElement::GetIconName() const
```

AST · строки 446–449

```
448 Возвращает IconName
```

<a id="sym-1326694"></a>

## UPoseWatchElement::SetIconName

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 451 · function

```
void UPoseWatchElement::SetIconName(const FName InIconName)
```

Выполняет присваивание IconName из InIconName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–454

```
453 Записывает в IconName значение InIconName
```

<a id="sym-1326695"></a>

## UPoseWatchElement::ToggleIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 456 · function

```
void UPoseWatchElement::ToggleIsVisible()
```

Передаёт управление SetIsVisible с аргументами !bIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает SetIsVisible(!bIsVisible)
```

<a id="sym-1326696"></a>

## UPoseWatchElement::FindUniqueNameInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 461 · function

```
FText UPoseWatchElement::FindUniqueNameInParent(UPoseWatch * InParent) const
```

AST · строки 461–468

```
463 Если (InParent)
465   Возвращает PoseWatchUtil::FindUniqueNameInParent(InParent, this)
467 Возвращает FText()
```

<a id="sym-1326697"></a>

## UPoseWatchPoseElement::UPoseWatchPoseElement

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 474 · function

```
UPoseWatchPoseElement::UPoseWatchPoseElement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 474–486

```
475 Инициализирует — : Super(ObjectInitializer)
477 Ветка препроцессора — #if WITH_EDITOR
478   Записывает в ViewportMask значение nullptr
479   Записывает в bInvertViewportMask значение false
480   Записывает в BlendScaleThreshold значение 0.f
481   Записывает в ViewportOffset значение FVector3d::ZeroVector
483   Записывает в Label значение GetDefaultLabel()
484   Вызывает SetIconName("AnimGraph.PoseWatch.Icon")
```

<a id="sym-1326698"></a>

## UPoseWatchPoseElement::GetIsEnabled

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 490 · function

```
bool UPoseWatchPoseElement::GetIsEnabled() const
```

AST · строки 490–493

```
492 Возвращает Parent.Get() && Parent->GetIsNodeEnabled()
```

<a id="sym-1326699"></a>

## UPoseWatchPoseElement::StaticGetIcon

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 495 · function

```
FSlateIcon UPoseWatchPoseElement::StaticGetIcon()
```

AST · строки 495–499

```
497 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "AnimGraph.PoseWatch.Icon");
498 Возвращает Icon
```

<a id="sym-1326700"></a>

## UPoseWatch::UPoseWatch

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 505 · function

```
UPoseWatch::UPoseWatch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 505–511

```
506 Инициализирует — : Super(ObjectInitializer)
508 Ветка препроцессора — #if WITH_EDITOR
509   Записывает в Label значение GetDefaultLabel()
```

<a id="sym-1326701"></a>

## UPoseWatch::SetIsExpanded

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 515 · function

```
void UPoseWatch::SetIsExpanded(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–518

```
517 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-1326702"></a>

## UPoseWatch::GetIsExpanded

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 520 · function

```
bool UPoseWatch::GetIsExpanded() const
```

AST · строки 520–523

```
522 Возвращает bIsExpanded
```

<a id="sym-1326703"></a>

## UPoseWatch::GetPath

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 525 · function

```
const FText UPoseWatch::GetPath() const
```

AST с фрагментами · строки 525–533

```
527 Вызывает check(!Label.IsEmpty())
528 Если (Parent.Get() != nullptr)
530   Возвращает FText::Format(LOCTEXT("Path", "{0}/{1}"), Parent->GetPath(), Label)
532 Возвращает Label
```

<a id="sym-1326704"></a>

## UPoseWatch::GetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 535 · function

```
FText UPoseWatch::GetLabel() const
```

AST · строки 535–538

```
537 Возвращает Label
```

<a id="sym-1326705"></a>

## UPoseWatch::GetDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 540 · function

```
FText UPoseWatch::GetDefaultLabel() const
```

AST · строки 540–547

```
542 Если (Node.IsValid())
544   Возвращает Node->GetNodeTitle(ENodeTitleType::ListView)
546 Возвращает LOCTEXT("NewPoseWatch", "NewPoseWatch")
```

<a id="sym-1326706"></a>

## UPoseWatch::GetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 549 · function

```
bool UPoseWatch::GetIsVisible() const
```

AST · строки 549–552

```
551 Возвращает bIsVisible
```

<a id="sym-1326707"></a>

## UPoseWatch::GetIsNodeEnabled

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 554 · function

```
bool UPoseWatch::GetIsNodeEnabled() const
```

AST · строки 554–557

```
556 Возвращает bIsNodeEnabled
```

<a id="sym-1326708"></a>

## UPoseWatch::GetIsEnabled

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 559 · function

```
bool UPoseWatch::GetIsEnabled() const
```

AST · строки 559–570

```
561 Объявляет — bool bIsEnabled = false;
564 Перебор — for (const TObjectPtr<UPoseWatchElement>& PoseWatchElement : Elements)
566   Обновляет bIsEnabled операцией |= с PoseWatchElement->GetIsEnabled()
569 Возвращает bIsEnabled
```

<a id="sym-1326709"></a>

## UPoseWatch::GetColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 572 · function

```
FColor UPoseWatch::GetColor() const
```

AST · строки 572–575

```
574 Возвращает Color_DEPRECATED
```

<a id="sym-1326710"></a>

## UPoseWatch::GetShouldDeleteOnDeselect

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 577 · function

```
bool UPoseWatch::GetShouldDeleteOnDeselect() const
```

AST · строки 577–580

```
579 Возвращает bDeleteOnDeselection
```

<a id="sym-1326711"></a>

## UPoseWatch::OnRemoved

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 582 · function

```
void UPoseWatch::OnRemoved()
```

AST · строки 582–595

```
584 Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(GetOuter());
585 Вызывает AnimBlueprint->PoseWatches.Remove(this)
587 Вызывает AnimationEditorUtils::RemovePoseWatch(this, AnimBlueprint)
589 Если (Parent.IsValid())
591   Вызывает Parent->UpdateVisibility()
594 Вызывает AnimationEditorUtils::OnPoseWatchesChanged().Broadcast(GetAnimBlueprint(), Node.Get())
```

<a id="sym-1326712"></a>

## UPoseWatch::GetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 597 · function

```
UPoseWatchFolder * UPoseWatch::GetParent() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает Parent.Get()
```

<a id="sym-1326713"></a>

## UPoseWatch::SetParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 602 · function

```
bool UPoseWatch::SetParent(UPoseWatchFolder * InParent,bool bForce)
```

AST · строки 602–628

```
604 Если (!IsLabelUniqueInParent(Label, InParent))
606   Если (!bForce)
608     Возвращает false
610   Записывает в Label значение FindUniqueNameInParent(InParent)
613 Объявляет — UPoseWatchFolder* OldParent = Parent.Get();
614 Записывает в Parent значение InParent
616 Если (OldParent)
618   Вызывает OldParent->UpdateVisibility()
621 Если (InParent)
623   Вызывает InParent->UpdateVisibility()
624   Вызывает InParent->SetIsExpanded(true)
627 Возвращает true
```

<a id="sym-1326714"></a>

## UPoseWatch::SetIsNodeEnabled

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 630 · function

```
void UPoseWatch::SetIsNodeEnabled(const bool bInIsNodeEnabled)
```

Выполняет присваивание bIsNodeEnabled из bInIsNodeEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 630–633

```
632 Записывает в bIsNodeEnabled значение bInIsNodeEnabled
```

<a id="sym-1326715"></a>

## UPoseWatch::MoveTo

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 635 · function

```
void UPoseWatch::MoveTo(UPoseWatchFolder * InFolder)
```

Передаёт управление SetParent с аргументами InFolder. Сам вызов записан как отдельная инструкция.

AST · строки 635–638

```
637 Вызывает SetParent(InFolder)
```

<a id="sym-1326716"></a>

## UPoseWatch::SetLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 640 · function

```
bool UPoseWatch::SetLabel(const FText & InLabel)
```

AST · строки 640–651

```
642 Объявляет — FText NewLabel = FText::TrimPrecedingAndTrailing(InLabel);
644 Если (IsLabelUniqueInParent(NewLabel, Parent.Get()))
646   Записывает в Label значение NewLabel
647   Возвращает true
650 Возвращает false
```

<a id="sym-1326717"></a>

## UPoseWatch::SetIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 653 · function

```
void UPoseWatch::SetIsVisible(bool bInIsVisible)
```

AST · строки 653–666

```
655 Перебор — for (const TObjectPtr<UPoseWatchElement>& PoseWatchElement : Elements)
657   Вызывает PoseWatchElement->SetIsVisible(bInIsVisible)
660 Записывает в bIsVisible значение bInIsVisible
662 Если (Parent.IsValid())
664   Вызывает Parent->UpdateVisibility()
```

<a id="sym-1326718"></a>

## UPoseWatch::SetColor

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 668 · function

```
void UPoseWatch::SetColor(const FColor & InColor)
```

AST · строки 668–676

```
670 Записывает в Color_DEPRECATED значение InColor
672 Перебор — for (const TObjectPtr<UPoseWatchElement>& PoseWatchElement : Elements)
674   Вызывает PoseWatchElement->SetColor(InColor)
```

<a id="sym-1326719"></a>

## UPoseWatch::SetShouldDeleteOnDeselect

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 678 · function

```
void UPoseWatch::SetShouldDeleteOnDeselect(const bool bInDeleteOnDeselection)
```

Выполняет присваивание bDeleteOnDeselection из bInDeleteOnDeselection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 678–681

```
680 Записывает в bDeleteOnDeselection значение bInDeleteOnDeselection
```

<a id="sym-1326720"></a>

## UPoseWatch::ToggleIsVisible

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 683 · function

```
void UPoseWatch::ToggleIsVisible()
```

Передаёт управление SetIsVisible с аргументами !bIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 683–686

```
685 Вызывает SetIsVisible(!bIsVisible)
```

<a id="sym-1326721"></a>

## UPoseWatch::IsIn

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 688 · function

```
bool UPoseWatch::IsIn(const UPoseWatchFolder * InFolder) const
```

AST · строки 688–691

```
690 Возвращает Parent.Get() == InFolder
```

<a id="sym-1326722"></a>

## UPoseWatch::IsAssignedFolder

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 693 · function

```
bool UPoseWatch::IsAssignedFolder() const
```

Результат определяет оператор != для левого операнда Parent и правого операнда nullptr.

AST · строки 693–696

```
695 Возвращает Parent != nullptr
```

<a id="sym-1326723"></a>

## UPoseWatch::ValidateLabelRename

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 698 · function

```
bool UPoseWatch::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 698–713

```
700 Объявляет — FText UseLabel = FText::TrimPrecedingAndTrailing(InLabel);
701 Если (UseLabel.IsEmptyOrWhitespace())
703   Записывает в OutErrorMessage значение LOCTEXT("PoseWatchNameEmpty", "A pose watch must have a label")
704   Возвращает false
707 Если (!IsLabelUniqueInParent(UseLabel, Parent.Get()))
709   Записывает в OutErrorMessage значение LOCTEXT("PoseWatchNameTaken", "A pose watch already has this name at this level")
710   Возвращает false
712 Возвращает true
```

<a id="sym-1326724"></a>

## UPoseWatch::IsLabelUniqueInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 715 · function

```
bool UPoseWatch::IsLabelUniqueInParent(const FText & InLabel,UPoseWatchFolder * InFolder) const
```

AST · строки 715–728

```
717 Перебор — for (UPoseWatch* SomePoseWatch : PoseWatchUtil::GetChildrenPoseWatchOf(InFolder, GetAnimBlueprint()))
719   Если (SomePoseWatch->GetLabel().ToString().Equals(InLabel.ToString()))
721     Если (SomePoseWatch != this)
723       Возвращает false
727 Возвращает true
```

<a id="sym-1326725"></a>

## UPoseWatch::SetUniqueDefaultLabel

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 730 · function

```
void UPoseWatch::SetUniqueDefaultLabel()
```

AST · строки 730–734

```
732 Записывает в Label значение GetDefaultLabel()
733 Записывает в Label значение FindUniqueNameInParent(Parent.Get())
```

<a id="sym-1326726"></a>

## UPoseWatch::UpdateVisibility

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 736 · function

```
void UPoseWatch::UpdateVisibility()
```

AST · строки 736–745

```
738 Записывает в bIsVisible значение false
741 Перебор — for (const TObjectPtr<UPoseWatchElement>& PoseWatchElement : Elements)
743   Обновляет bIsVisible операцией |= с PoseWatchElement->GetIsVisible()
```

<a id="sym-1326727"></a>

## UPoseWatch::GetAnimBlueprint

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 747 · function

```
UAnimBlueprint * UPoseWatch::GetAnimBlueprint() const
```

AST · строки 747–750

```
749 Возвращает CastChecked<UAnimBlueprint>(GetOuter())
```

<a id="sym-1326728"></a>

## UPoseWatch::FindUniqueNameInParent

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 752 · function

```
FText UPoseWatch::FindUniqueNameInParent(UPoseWatchFolder * InParent) const
```

Возвращает результат PoseWatchUtil::FindUniqueNameInParent с аргументами InParent, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает PoseWatchUtil::FindUniqueNameInParent(InParent, this)
```

<a id="sym-1326729"></a>

## UPoseWatch::AddElement

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 757 · function

```
TObjectPtr<UPoseWatchElement> UPoseWatch::AddElement(const FText InLabel,const FName InIconName)
```

AST · строки 757–760

```
759 Возвращает AddElement<UPoseWatchElement>(InLabel, InIconName)
```

<a id="sym-1326730"></a>

## UPoseWatch::FindElement

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 762 · function

```
TObjectPtr<UPoseWatchElement> UPoseWatch::FindElement(const FText InLabel)
```

AST · строки 762–772

```
764 Объявляет — TObjectPtr<UPoseWatchElement> Element(nullptr);
766 Если (TObjectPtr<UPoseWatchElement>* FoundElement = GetElements().FindByPredicate([InLabel](const TObjectPtr<UPoseWatchElement>& Element) { return Element->GetLabel().EqualTo(InLabel); }))
768   Записывает в Element значение *FoundElement
771 Возвращает Element
```

<a id="sym-1326731"></a>

## UPoseWatch::FindElement::__anon4ffe986b0102

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 766 · function

```
UPoseWatch::FindElement::__anon4ffe986b0102(const TObjectPtr<UPoseWatchElement>& Element)
```

Лямбда AST · строки 766–766

```
766 Захват лямбды — [InLabel]
766 Возвращает Element->GetLabel().EqualTo(InLabel)
```

<a id="sym-1326732"></a>

## UPoseWatch::FindOrAddElement

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 774 · function

```
TObjectPtr<UPoseWatchElement> UPoseWatch::FindOrAddElement(const FText InLabel,const FName InIconName)
```

AST · строки 774–788

```
776 Объявляет — TObjectPtr<UPoseWatchElement> Element = FindElement(InLabel);
778 Если (!Element)
780   Записывает в Element значение AddElement(InLabel, InIconName)
782 Иначе
784   Вызывает Element->SetIconName(InIconName)
787 Возвращает Element
```

<a id="sym-1326733"></a>

## UPoseWatch::Serialize

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 794 · function

```
void UPoseWatch::Serialize(FArchive & Ar)
```

AST · строки 794–818

```
796 Вызывает Super::Serialize(Ar)
798 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
800 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PoseWatchMigrateSkeletonDrawParametersToPoseElement)
803   Объявляет — TObjectPtr<UPoseWatchPoseElement> NewPoseWatchElement = NewObject<UPoseWatchPoseElement>(this);
804   Вызывает NewPoseWatchElement->SetParent(this)
805   Вызывает NewPoseWatchElement->SetColor(Color_DEPRECATED)
806   Записывает в NewPoseWatchElement->ViewportMask значение ViewportMask_DEPRECATED
807   Записывает в NewPoseWatchElement->bInvertViewportMask значение bInvertViewportMask_DEPRECATED
808   Записывает в NewPoseWatchElement->BlendScaleThreshold значение BlendScaleThreshold_DEPRECATED
809   Записывает в NewPoseWatchElement->ViewportOffset значение ViewportOffset_DEPRECATED
810   Вызывает Elements.Add(NewPoseWatchElement)
814 Вызывает Elements.RemoveAll([](const TObjectPtr<UPoseWatchElement>& Element) { return Element == nullptr; })
```

<a id="sym-1326734"></a>

## UPoseWatch::Serialize::__anon4ffe986b0202

Source/Runtime/Engine/Private/Engine/PoseWatch.cpp, строка 815 · function

```
UPoseWatch::Serialize::__anon4ffe986b0202(const TObjectPtr<UPoseWatchElement>& Element)
```

Лямбда AST · строки 815–817

```
814 Захват лямбды — []
816 Возвращает Element == nullptr
```

<a id="sym-1326735"></a>

## FAnimNodePoseWatch::FAnimNodePoseWatch

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 11 · function

```
FAnimNodePoseWatch::FAnimNodePoseWatch()
```

AST · строки 11–20

```
13 Записывает в Object значение nullptr
14 Записывает в PoseWatch значение nullptr
15 Записывает в PoseWatchPoseElement значение nullptr
16 Записывает в NodeID значение INDEX_NONE
17 Записывает в WorldTransform значение FTransform::Identity
18 Записывает в BoneColor значение FLinearColor::White
19 Записывает в ViewportOffset значение FVector::ZeroVector
```

<a id="sym-1326736"></a>

## FAnimNodePoseWatch::SetCurves

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 22 · function

```
void FAnimNodePoseWatch::SetCurves(const FBlendedCurve & InCurves)
```

Передаёт управление Curves.CopyFrom с аргументами InCurves. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Curves.CopyFrom(InCurves)
```

<a id="sym-1326737"></a>

## FAnimNodePoseWatch::SetAttributes

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 27 · function

```
void FAnimNodePoseWatch::SetAttributes(UE::Anim::FMeshAttributeContainer & InAttributes)
```

Передаёт управление MeshAttributes.MoveFrom с аргументами InAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает MeshAttributes.MoveFrom(InAttributes)
```

<a id="sym-1326738"></a>

## FAnimNodePoseWatch::SetWorldTransform

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 32 · function

```
void FAnimNodePoseWatch::SetWorldTransform(const FTransform & InWorldTransform)
```

Выполняет присваивание WorldTransform из InWorldTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в WorldTransform значение InWorldTransform
```

<a id="sym-1326739"></a>

## FAnimNodePoseWatch::CopyPoseWatchData

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 37 · function

```
void FAnimNodePoseWatch::CopyPoseWatchData(const FReferenceSkeleton & RefSkeleton)
```

AST · строки 37–69

```
39 Записывает в BoneColor значение FLinearColor(PoseWatchPoseElement->GetColor())
40 Записывает в ViewportOffset значение PoseWatchPoseElement->ViewportOffset
41 Вызывает ParentIndices.Empty()
42 Вызывает ViewportMaskAllowedList.Empty()
44 Вызывает ParentIndices.AddUninitialized(RefSkeleton.GetNum())
45 Цикл — for (uint16 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
47   Записывает в ParentIndices[BoneIndex] значение RefSkeleton.GetParentIndex(BoneIndex)
50 Объявляет — const UBlendProfile* Mask = PoseWatchPoseElement->ViewportMask;
51 Перебор — for (const FBoneIndexType& BoneIndex : RequiredBones)
53   Если (RefSkeleton.IsValidIndex(BoneIndex))
55     Если (Mask)
57       Объявляет — const FName& BoneName = RefSkeleton.GetBoneName(BoneIndex);
58       Объявляет — const bool bBoneBlendScaleMeetsThreshold = Mask->GetBoneBlendScale(BoneName) > PoseWatchPoseElement->BlendScaleThreshold;
59       Объявляет — const bool bBoneRequired = (!PoseWatchPoseElement->bInvertViewportMask && bBoneBlendScaleMeetsThreshold) || (PoseWatchPoseElement->bInvertViewportMask && !bBoneBlendScaleMeetsThreshold);
60       Если (!bBoneRequired)
62         Переходит к следующей итерации — continue;
66     Вызывает ViewportMaskAllowedList.Add(BoneIndex)
```

<a id="sym-1326740"></a>

## FAnimNodePoseWatch::GetRequiredBones

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 71 · function

```
const TArray<FBoneIndexType> & FAnimNodePoseWatch::GetRequiredBones() const
```

Границы Ctags · строки 71–74

```
73 Возвращает RequiredBones
```

<a id="sym-1326741"></a>

## FAnimNodePoseWatch::GetBoneTransforms

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 76 · function

```
const TArray<FTransform> & FAnimNodePoseWatch::GetBoneTransforms() const
```

Границы Ctags · строки 76–79

```
78 Возвращает BoneTransforms
```

<a id="sym-1326742"></a>

## FAnimNodePoseWatch::GetCurves

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 81 · function

```
const FBlendedHeapCurve & FAnimNodePoseWatch::GetCurves() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Curves
```

<a id="sym-1326743"></a>

## FAnimNodePoseWatch::GetAttributes

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 86 · function

```
const UE::Anim::FMeshAttributeContainer & FAnimNodePoseWatch::GetAttributes() const
```

Границы Ctags · строки 86–89

```
88 Возвращает MeshAttributes
```

<a id="sym-1326744"></a>

## FAnimNodePoseWatch::GetWorldTransform

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 91 · function

```
const FTransform & FAnimNodePoseWatch::GetWorldTransform() const
```

Границы Ctags · строки 91–94

```
93 Возвращает WorldTransform
```

<a id="sym-1326745"></a>

## FAnimNodePoseWatch::IsValid

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 96 · function

```
bool FAnimNodePoseWatch::IsValid() const
```

AST · строки 96–99

```
98 Возвращает Object != nullptr && PoseWatch != nullptr
```

<a id="sym-1326746"></a>

## FAnimNodePoseWatch::GetBoneColor

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 101 · function

```
FLinearColor FAnimNodePoseWatch::GetBoneColor() const
```

AST · строки 101–104

```
103 Возвращает BoneColor
```

<a id="sym-1326747"></a>

## FAnimNodePoseWatch::GetViewportOffset

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 106 · function

```
FVector FAnimNodePoseWatch::GetViewportOffset() const
```

AST · строки 106–109

```
108 Возвращает ViewportOffset
```

<a id="sym-1326748"></a>

## FAnimNodePoseWatch::GetViewportAllowList

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 111 · function

```
const TArray<int32> & FAnimNodePoseWatch::GetViewportAllowList() const
```

Границы Ctags · строки 111–114

```
113 Возвращает ViewportMaskAllowedList
```

<a id="sym-1326749"></a>

## FAnimNodePoseWatch::GetParentIndices

Source/Runtime/Engine/Private/Engine/PoseWatchRenderData.cpp, строка 116 · function

```
const TArray<int32> & FAnimNodePoseWatch::GetParentIndices() const
```

Границы Ctags · строки 116–119

```
118 Возвращает ParentIndices
```

<a id="sym-1326750"></a>

## FRepMovement::FRepMovement

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 24 · function

```
FRepMovement::FRepMovement()
```

AST · строки 24–38

```
25 Инициализирует — : LinearVelocity(ForceInit) , AngularVelocity(ForceInit) , Location(ForceInit) , Rotation(ForceInit) , Acceleration(ForceInit) , bSimulatedPhysicSleep(false) , bRepPhysics(false) , bRepAcceleration(false) , ServerFrame(0) , LocationQuantizationLevel(EVectorQuantization::RoundWholeNumber) , VelocityQuantizationLevel(EVectorQuantization::RoundWholeNumber) , RotationQuantizationLevel(ERotatorQuantization::ByteComponents)
37 Пустое тело функции.
```

<a id="sym-1326751"></a>

## FRepMovement::SerializeQuantizedVector

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 40 · function

```
bool FRepMovement::SerializeQuantizedVector(FArchive & Ar,FVector & Vector,EVectorQuantization QuantizationLevel)
```

AST · строки 40–65

```
48 Выбор ветви — switch (QuantizationLevel)
50   Ветка EVectorQuantization::RoundTwoDecimals
52     Возвращает SerializePackedVector<100, 30>(Vector, Ar)
55   Ветка EVectorQuantization::RoundOneDecimal
57     Возвращает SerializePackedVector<10, 27>(Vector, Ar)
60   Ветка default
62     Возвращает SerializePackedVector<1, 24>(Vector, Ar)
```

<a id="sym-1326752"></a>

## FRepMovement::NetSerialize

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 67 · function

```
bool FRepMovement::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 67–155

```
69 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
72 Объявляет — const bool bServerFrameAndHandleSupported = Ar.EngineNetVer() >= FEngineNetworkCustomVersion::RepMoveServerFrameAndHandle && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE;
73 Объявляет — uint8 Flags = (bSimulatedPhysicSleep << 0) | (bRepPhysics << 1) | ((ServerFrame > 0) << 2) | ((ServerPhysicsHandle != INDEX_NONE) << 3);
74 Вызывает Ar.SerializeBits(&Flags, bServerFrameAndHandleSupported ? 4 : 2)
75 Записывает в bSimulatedPhysicSleep значение (Flags & (1 << 0)) ? 1 : 0
76 Записывает в bRepPhysics значение (Flags & (1 << 1)) ? 1 : 0
77 Объявляет — const bool bRepServerFrame = (Flags & (1 << 2) && bServerFrameAndHandleSupported) ? 1 : 0;
78 Объявляет — const bool bRepServerHandle = (Flags & (1 << 3) && bServerFrameAndHandleSupported) ? 1 : 0;
80 Записывает в bOutSuccess значение true
82 Ветка препроцессора — #if REP_MOVEMENT_DISABLE_QUANTIZATION
83   Операция — Ar << Location
84   Операция — Ar << LinearVelocity
85   Операция — Ar << Rotation
86   Если (bRepPhysics)
88     Операция — Ar << AngularVelocity
90   Ветка препроцессора — #else
93     Обновляет bOutSuccess операцией &= с SerializeQuantizedVector(Ar, Location, LocationQuantizationLevel)
95     Выбор ветви — switch (RotationQuantizationLevel)
97       Ветка ERotatorQuantization::ByteComponents
99         Вызывает Rotation.SerializeCompressed(Ar)
100         Выходит из ближайшего цикла или switch — break;
103       Ветка ERotatorQuantization::ShortComponents
105         Вызывает Rotation.SerializeCompressedShort(Ar)
106         Выходит из ближайшего цикла или switch — break;
110     Обновляет bOutSuccess операцией &= с SerializeQuantizedVector(Ar, LinearVelocity, VelocityQuantizationLevel)
113     Если (bRepPhysics)
115       Обновляет bOutSuccess операцией &= с SerializeQuantizedVector(Ar, AngularVelocity, VelocityQuantizationLevel)
119 Если (bRepServerFrame)
121   Объявляет — uint32 uServerFrame = (uint32)ServerFrame;
122   Вызывает Ar.SerializeIntPacked(uServerFrame)
123   Записывает в ServerFrame значение (int32)uServerFrame
126 Если (bRepServerHandle)
128   Объявляет — uint32 uServerPhysicsHandle = (uint32)ServerPhysicsHandle;
129   Вызывает Ar.SerializeIntPacked(uServerPhysicsHandle)
130   Записывает в ServerPhysicsHandle значение (int32)uServerPhysicsHandle
133 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::RepMoveOptionalAcceleration)
135   Объявляет — uint8 AccelFlags = (bRepAcceleration << 0);
136   Вызывает Ar.SerializeBits(&AccelFlags, 1)
137   Записывает в bRepAcceleration значение (AccelFlags & (1 << 0)) ? 1 : 0
139   Если (bRepAcceleration)
141     Ветка препроцессора — #if REP_MOVEMENT_DISABLE_QUANTIZATION
142       Операция — Ar << Acceleration
143       Ветка препроцессора — #else
145         Обновляет bOutSuccess операцией &= с SerializeQuantizedVector(Ar, Acceleration, VelocityQuantizationLevel)
149 Иначе
149   Если (Ar.IsLoading())
151     Записывает в bRepAcceleration значение false
154 Возвращает true
```

<a id="sym-1326753"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 158 · function

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const FIntVector & LocalOrigin)
```

AST · строки 158–166

```
160 Если (EnableMultiplayerWorldOriginRebasing <= 0 || LocalOrigin == FIntVector::ZeroValue)
162   Возвращает Location
165 Возвращает FVector(Location.X - LocalOrigin.X, Location.Y - LocalOrigin.Y, Location.Z - LocalOrigin.Z)
```

<a id="sym-1326754"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 169 · function

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const FIntVector & LocalOrigin)
```

AST · строки 169–177

```
171 Если (EnableMultiplayerWorldOriginRebasing <= 0 || LocalOrigin == FIntVector::ZeroValue)
173   Возвращает Location
176 Возвращает FVector(Location.X + LocalOrigin.X, Location.Y + LocalOrigin.Y, Location.Z + LocalOrigin.Z)
```

<a id="sym-1326755"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 180 · function

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const AActor * const WorldContextActor)
```

AST · строки 180–188

```
182 Если (WorldContextActor == nullptr || EnableMultiplayerWorldOriginRebasing <= 0)
184   Возвращает Location
187 Возвращает RebaseOntoLocalOrigin(Location, WorldContextActor->GetWorld()->OriginLocation)
```

<a id="sym-1326756"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 191 · function

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const AActor * const WorldContextActor)
```

AST · строки 191–199

```
193 Если (WorldContextActor == nullptr || EnableMultiplayerWorldOriginRebasing <= 0)
195   Возвращает Location
198 Возвращает RebaseOntoZeroOrigin(Location, WorldContextActor->GetWorld()->OriginLocation)
```

<a id="sym-1326757"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 204 · function

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const UActorComponent * const WorldContextActorComponent)
```

AST · строки 204–212

```
206 Если (WorldContextActorComponent == nullptr || EnableMultiplayerWorldOriginRebasing <= 0)
208   Возвращает Location
211 Возвращает RebaseOntoLocalOrigin(Location, WorldContextActorComponent->GetWorld()->OriginLocation)
```

<a id="sym-1326758"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Private/Engine/ReplicatedState.cpp, строка 215 · function

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const UActorComponent * const WorldContextActorComponent)
```

AST · строки 215–223

```
217 Если (WorldContextActorComponent == nullptr || EnableMultiplayerWorldOriginRebasing <= 0)
219   Возвращает Location
222 Возвращает RebaseOntoZeroOrigin(Location, WorldContextActorComponent->GetWorld()->OriginLocation)
```

<a id="sym-1326759"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScopedMovementUpdate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1326760"></a>

## FScopedMovementUpdate::FScopedMovementUpdate

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 10 · function

```
FScopedMovementUpdate::FScopedMovementUpdate(class USceneComponent * Component,EScopedUpdate::Type ScopeBehavior,bool bRequireOverlapsEventFlagToQueueOverlaps)
```

AST · строки 10–71

```
11 Инициализирует — : Owner(Component) , OuterDeferredScope(nullptr) , CurrentOverlapState(EOverlapState::eUseParent) , TeleportType(ETeleportType::None) , FinalOverlapCandidatesIndex(INDEX_NONE) , bDeferUpdates(ScopeBehavior == EScopedUpdate::DeferredUpdates) , bHasMoved(false) , bRequireOverlapsEventFlag(bRequireOverlapsEventFlagToQueueOverlaps) , bIsGroupDeferedUpdate(ScopeBehavior == EScopedUpdate::DeferredGroupUpdates)
21 Если (IsValid(Component))
23   Записывает в OuterDeferredScope значение Component->GetCurrentScopedMovement()
24   Записывает в InitialTransform значение Component->GetComponentToWorld()
25   Записывает в InitialRelativeLocation значение Component->GetRelativeLocation()
26   Записывает в InitialRelativeRotation значение Component->GetRelativeRotation()
27   Записывает в InitialRelativeScale значение Component->GetRelativeScale3D()
29   Если (ScopeBehavior == EScopedUpdate::ImmediateUpdates)
32     Если (OuterDeferredScope && OuterDeferredScope->bDeferUpdates)
34       Если (s_ScopedWarningCount < 100 || (GFrameCounter & 31) == 0)
36         Операция — s_ScopedWarningCount++
37         Вызывает UE_LOGF(LogScopedMovementUpdate, Error, "FScopedMovementUpdate attempting to use immediate updates within deferred scope, will use deferred updates instead.")
40       Записывает в bDeferUpdates значение true
48   Если (bIsGroupDeferedUpdate && OuterDeferredScope && !OuterDeferredScope->bIsGroupDeferedUpdate)
50     Вызывает UE_LOGF(LogScopedMovementUpdate, Warning, "FScopedMovementUpdate attempting to use group updates within an ungrouped scope, will use deferred updates instead.")
51     Записывает в bIsGroupDeferedUpdate значение false
54     Записывает в bDeferUpdates значение true
58   Если (bDeferUpdates || bIsGroupDeferedUpdate)
60     Вызывает Component->BeginScopedMovementUpdate(*this)
63 Иначе
65   Записывает в Owner значение nullptr
68   Записывает в bDeferUpdates значение false
69   Записывает в bIsGroupDeferedUpdate значение false
```

<a id="sym-1326761"></a>

## FScopedMovementUpdate::~FScopedMovementUpdate

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 73 · function

```
FScopedMovementUpdate::~FScopedMovementUpdate()
```

AST · строки 73–80

```
75 Если ((bDeferUpdates || bIsGroupDeferedUpdate) && IsValid(Owner))
77   Вызывает Owner->EndScopedMovementUpdate(*this)
79 Записывает в Owner значение nullptr
```

<a id="sym-1326762"></a>

## FScopedMovementUpdate::IsTransformDirty

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 82 · function

```
bool FScopedMovementUpdate::IsTransformDirty() const
```

AST · строки 82–90

```
84 Если (Owner)
86   Возвращает !InitialTransform.Equals(Owner->GetComponentToWorld(), UE_SMALL_NUMBER)
89 Возвращает false
```

<a id="sym-1326763"></a>

## FScopedMovementUpdate::RevertMove

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 92 · function

```
void FScopedMovementUpdate::RevertMove()
```

AST · строки 92–121

```
94 Объявляет — USceneComponent* Component = Owner;
95 Если (IsValid(Component))
97   Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
98   Вызывает PendingOverlaps.Reset()
99   Вызывает BlockingHits.Reset()
101   Если (IsTransformDirty())
104     Записывает в Component->ComponentToWorld значение InitialTransform
105     Записывает в Component->RelativeLocation значение InitialRelativeLocation
106     Записывает в Component->RelativeRotation значение InitialRelativeRotation
107     Записывает в Component->RelativeScale3D значение InitialRelativeScale
108     Вызывает Component->RelativeRotationCache.RotatorToQuat(InitialRelativeRotation)
109     Вызывает Component->WorldRotationCache.RotatorToQuat(InitialTransform.Rotator())
111     Если (!IsDeferringUpdates())
113       Вызывает Component->PropagateTransformUpdate(true)
114       Вызывает Component->UpdateOverlaps()
118 Записывает в bHasMoved значение false
119 Записывает в CurrentOverlapState значение EOverlapState::eUseParent
120 Записывает в TeleportType значение ETeleportType::None
```

<a id="sym-1326764"></a>

## FScopedMovementUpdate::AppendOverlapsAfterMove

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 123 · function

```
void FScopedMovementUpdate::AppendOverlapsAfterMove(const TOverlapArrayView & NewPendingOverlaps,bool bSweep,bool bIncludesOverlapsAtEnd)
```

AST · строки 123–154

```
125 Записывает в bHasMoved значение true
126 Объявляет — const bool bWasForcing = (CurrentOverlapState == EOverlapState::eForceUpdate);
128 Если (bIncludesOverlapsAtEnd)
130   Записывает в CurrentOverlapState значение EOverlapState::eIncludesOverlaps
131   Если (NewPendingOverlaps.Num())
133     Записывает в FinalOverlapCandidatesIndex значение PendingOverlaps.Num()
134     Вызывает PendingOverlaps.Append(NewPendingOverlaps.GetData(), NewPendingOverlaps.Num())
136   Иначе
139     Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
142 Иначе
145   Записывает в CurrentOverlapState значение EOverlapState::eUnknown
146   Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
147   Вызывает PendingOverlaps.Append(NewPendingOverlaps.GetData(), NewPendingOverlaps.Num())
150 Если (bWasForcing)
152   Записывает в CurrentOverlapState значение EOverlapState::eForceUpdate
```

<a id="sym-1326765"></a>

## FScopedMovementUpdate::OnInnerScopeComplete

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 156 · function

```
void FScopedMovementUpdate::OnInnerScopeComplete(const FScopedMovementUpdate & InnerScope)
```

AST · строки 156–203

```
158 Если (IsValid(Owner))
160   Вызывает checkSlow(IsDeferringUpdates())
161   Вызывает checkSlow(InnerScope.IsDeferringUpdates())
162   Вызывает checkSlow(InnerScope.OuterDeferredScope == this)
165   Если (InnerScope.HasMoved(EHasMovedTransformOption::eTestTransform))
167     Записывает в bHasMoved значение true
169     Если (InnerScope.CurrentOverlapState == EOverlapState::eUseParent)
173     Иначе
176       Записывает в CurrentOverlapState значение InnerScope.CurrentOverlapState
177       Если (InnerScope.FinalOverlapCandidatesIndex == INDEX_NONE)
179         Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
181       Иначе
183         Вызывает checkSlow(InnerScope.GetPendingOverlaps().Num() > 0)
184         Записывает в FinalOverlapCandidatesIndex значение PendingOverlaps.Num() + InnerScope.FinalOverlapCandidatesIndex
186       Вызывает PendingOverlaps.Append(InnerScope.GetPendingOverlaps())
187       Вызывает checkSlow(FinalOverlapCandidatesIndex < PendingOverlaps.Num())
190     Если (InnerScope.TeleportType > TeleportType)
192       Вызывает SetHasTeleported(InnerScope.TeleportType)
195   Иначе
198     Вызывает checkSlow(InnerScope.CurrentOverlapState == EOverlapState::eUseParent)
201   Вызывает BlockingHits.Append(InnerScope.GetPendingBlockingHits())
```

<a id="sym-1326766"></a>

## FScopedMovementUpdate::SetWorldLocationAndRotation

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 205 · function

```
bool FScopedMovementUpdate::SetWorldLocationAndRotation(FVector NewLocation,const FQuat & NewQuat,bool bNoPhysics,ETeleportType Teleport)
```

AST · строки 205–212

```
207 Если (Owner)
209   Возвращает Owner->InternalSetWorldLocationAndRotation(NewLocation, NewQuat, bNoPhysics, Teleport)
211 Возвращает false
```

<a id="sym-1326767"></a>

## FScopedMovementUpdate::GetOverlapsAtEnd

Source/Runtime/Engine/Private/Engine/ScopedMovementUpdate.cpp, строка 214 · function

```
TOptional<TOverlapArrayView> FScopedMovementUpdate::GetOverlapsAtEnd(class UPrimitiveComponent & PrimComponent,TInlineOverlapInfoArray & OutEndOverlaps,bool bTransformChanged) const
```

AST · строки 214–274

```
216 Объявляет — TOptional<TOverlapArrayView> Result;
217 Выбор ветви — switch (CurrentOverlapState)
219   Ветка FScopedMovementUpdate::EOverlapState::eUseParent
222     Если (bTransformChanged && PrimComponent.AreSymmetricRotations(InitialTransform.GetRotation(), PrimComponent.GetComponentQuat(), PrimComponent.GetComponentScale()))
224       Если (PrimComponent.ConvertRotationOverlapsToCurrentOverlaps(OutEndOverlaps, PrimComponent.GetOverlapInfos()))
226         Записывает в Result значение OutEndOverlaps
229     Иначе
232       Записывает в Result значение PrimComponent.GetOverlapInfos()
234     Выходит из ближайшего цикла или switch — break;
236   Ветка FScopedMovementUpdate::EOverlapState::eUnknown
237   Ветка FScopedMovementUpdate::EOverlapState::eForceUpdate
239     Выходит из ближайшего цикла или switch — break;
241   Ветка FScopedMovementUpdate::EOverlapState::eIncludesOverlaps
243     Если (FinalOverlapCandidatesIndex == INDEX_NONE)
246       Записывает в Result значение OutEndOverlaps
248     Иначе
251       Объявляет — const bool bMatchingScale = FTransform::AreScale3DsEqual(InitialTransform, PrimComponent.GetComponentTransform());
252       Если (bMatchingScale)
254         Объявляет — const bool bHasEndOverlaps = PrimComponent.ConvertSweptOverlapsToCurrentOverlaps( OutEndOverlaps, PendingOverlaps, FinalOverlapCandidatesIndex, PrimComponent.GetComponentLocation(), PrimComponent.GetComponentQuat());
258         Если (bHasEndOverlaps)
260           Записывает в Result значение OutEndOverlaps
264     Выходит из ближайшего цикла или switch — break;
266   Ветка default
268     Вызывает checkf(false, TEXT("Unknown FScopedMovementUpdate::EOverlapState value"))
269     Выходит из ближайшего цикла или switch — break;
273 Возвращает Result
```

<a id="sym-1326768"></a>

## AServerStatReplicator::AServerStatReplicator

Source/Runtime/Engine/Private/Engine/ServerStatReplicator.cpp, строка 12 · function

```
AServerStatReplicator::AServerStatReplicator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–28

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bUpdateStatNet значение true
16 Записывает в bOverwriteClientStats значение true
19 Записывает в bReplicates значение true
20 Записывает в bOnlyRelevantToOwner значение true
21 Записывает в NetPriority значение 1.f
23 Ветка препроцессора — #if STATS
25   Записывает в PrimaryActorTick.bCanEverTick значение true
26   Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
```

<a id="sym-1326769"></a>

## AServerStatReplicator::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Engine/ServerStatReplicator.cpp, строка 30 · function

```
void AServerStatReplicator::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 30–82

```
33 Вызывает DISABLE_ALL_CLASS_REPLICATED_PROPERTIES(Super, EFieldIteratorFlags::IncludeSuper)
35 Вызывает DOREPLIFETIME(AServerStatReplicator, Channels)
36 Вызывает DOREPLIFETIME(AServerStatReplicator, InRate)
37 Вызывает DOREPLIFETIME(AServerStatReplicator, OutRate)
38 Вызывает DOREPLIFETIME(AServerStatReplicator, MaxPacketOverhead)
39 Вызывает DOREPLIFETIME(AServerStatReplicator, InRateClientMax)
40 Вызывает DOREPLIFETIME(AServerStatReplicator, InRateClientMin)
41 Вызывает DOREPLIFETIME(AServerStatReplicator, InRateClientAvg)
42 Вызывает DOREPLIFETIME(AServerStatReplicator, InPacketsClientMax)
43 Вызывает DOREPLIFETIME(AServerStatReplicator, InPacketsClientMin)
44 Вызывает DOREPLIFETIME(AServerStatReplicator, InPacketsClientAvg)
45 Вызывает DOREPLIFETIME(AServerStatReplicator, OutRateClientMax)
46 Вызывает DOREPLIFETIME(AServerStatReplicator, OutRateClientMin)
47 Вызывает DOREPLIFETIME(AServerStatReplicator, OutRateClientAvg)
48 Вызывает DOREPLIFETIME(AServerStatReplicator, OutPacketsClientMax)
49 Вызывает DOREPLIFETIME(AServerStatReplicator, OutPacketsClientMin)
50 Вызывает DOREPLIFETIME(AServerStatReplicator, OutPacketsClientAvg)
51 Вызывает DOREPLIFETIME(AServerStatReplicator, NetNumClients)
52 Вызывает DOREPLIFETIME(AServerStatReplicator, InPackets)
53 Вызывает DOREPLIFETIME(AServerStatReplicator, OutPackets)
54 Вызывает DOREPLIFETIME(AServerStatReplicator, InBunches)
55 Вызывает DOREPLIFETIME(AServerStatReplicator, OutBunches)
56 Вызывает DOREPLIFETIME(AServerStatReplicator, OutLoss)
57 Вызывает DOREPLIFETIME(AServerStatReplicator, InLoss)
58 Вызывает DOREPLIFETIME(AServerStatReplicator, VoiceBytesSent)
59 Вызывает DOREPLIFETIME(AServerStatReplicator, VoiceBytesRecv)
60 Вызывает DOREPLIFETIME(AServerStatReplicator, VoicePacketsSent)
61 Вызывает DOREPLIFETIME(AServerStatReplicator, VoicePacketsRecv)
62 Вызывает DOREPLIFETIME(AServerStatReplicator, PercentInVoice)
63 Вызывает DOREPLIFETIME(AServerStatReplicator, PercentOutVoice)
64 Вызывает DOREPLIFETIME(AServerStatReplicator, NumActorChannels)
65 Вызывает DOREPLIFETIME(AServerStatReplicator, NumConsideredActors)
66 Вызывает DOREPLIFETIME(AServerStatReplicator, PrioritizedActors)
67 Вызывает DOREPLIFETIME(AServerStatReplicator, NumRelevantActors)
68 Вызывает DOREPLIFETIME(AServerStatReplicator, NumRelevantDeletedActors)
69 Вызывает DOREPLIFETIME(AServerStatReplicator, NumReplicatedActorAttempts)
70 Вызывает DOREPLIFETIME(AServerStatReplicator, NumReplicatedActors)
71 Вызывает DOREPLIFETIME(AServerStatReplicator, NumActors)
72 Вызывает DOREPLIFETIME(AServerStatReplicator, NumNetActors)
73 Вызывает DOREPLIFETIME(AServerStatReplicator, NumDormantActors)
74 Вызывает DOREPLIFETIME(AServerStatReplicator, NumInitiallyDormantActors)
75 Вызывает DOREPLIFETIME(AServerStatReplicator, NumNetGUIDsAckd)
76 Вызывает DOREPLIFETIME(AServerStatReplicator, NumNetGUIDsPending)
77 Вызывает DOREPLIFETIME(AServerStatReplicator, NumNetGUIDsUnAckd)
78 Вызывает DOREPLIFETIME(AServerStatReplicator, ObjPathBytes)
79 Вызывает DOREPLIFETIME(AServerStatReplicator, NetGUIDOutRate)
80 Вызывает DOREPLIFETIME(AServerStatReplicator, NetGUIDInRate)
81 Вызывает DOREPLIFETIME(AServerStatReplicator, NetSaturated)
```

<a id="sym-1326770"></a>

## AServerStatReplicator::Tick

Source/Runtime/Engine/Private/Engine/ServerStatReplicator.cpp, строка 84 · function

```
void AServerStatReplicator::Tick(float DeltaSeconds)
```

AST · строки 84–138

```
86 Вызывает Super::Tick(DeltaSeconds)
88 Если (!bUpdateStatNet)
90   Завершает вызов без значения
93 Ветка препроцессора — #if STATS
95   Если (bOverwriteClientStats)
97     Вызывает SET_DWORD_STAT(STAT_Channels, Channels)
98     Вызывает SET_DWORD_STAT(STAT_MaxPacketOverhead, MaxPacketOverhead)
99     Вызывает SET_DWORD_STAT(STAT_OutLoss, OutLoss)
100     Вызывает SET_DWORD_STAT(STAT_InLoss, InLoss)
101     Вызывает SET_DWORD_STAT(STAT_InRate, InRate)
102     Вызывает SET_DWORD_STAT(STAT_OutRate, OutRate)
103     Вызывает SET_DWORD_STAT(STAT_InPackets, InPackets)
104     Вызывает SET_DWORD_STAT(STAT_OutPackets, OutPackets)
105     Вызывает SET_DWORD_STAT(STAT_InBunches, InBunches)
106     Вызывает SET_DWORD_STAT(STAT_OutBunches, OutBunches)
107     Вызывает SET_DWORD_STAT(STAT_NetGUIDInRate, NetGUIDInRate)
108     Вызывает SET_DWORD_STAT(STAT_NetGUIDOutRate, NetGUIDOutRate)
109     Вызывает SET_DWORD_STAT(STAT_VoicePacketsSent, VoicePacketsSent)
110     Вызывает SET_DWORD_STAT(STAT_VoicePacketsRecv, VoicePacketsRecv)
111     Вызывает SET_DWORD_STAT(STAT_VoiceBytesSent, VoiceBytesSent)
112     Вызывает SET_DWORD_STAT(STAT_VoiceBytesRecv, VoiceBytesRecv)
113     Вызывает SET_DWORD_STAT(STAT_PercentInVoice, PercentInVoice)
114     Вызывает SET_DWORD_STAT(STAT_PercentOutVoice, PercentOutVoice)
115     Вызывает SET_DWORD_STAT(STAT_NumActorChannels, NumActorChannels)
116     Вызывает SET_DWORD_STAT(STAT_NumDormantActors, NumDormantActors)
117     Вызывает SET_DWORD_STAT(STAT_NumActors, NumActors)
118     Вызывает SET_DWORD_STAT(STAT_NumNetActors, NumNetActors)
119     Вызывает SET_DWORD_STAT(STAT_NumNetGUIDsAckd, NumNetGUIDsAckd)
120     Вызывает SET_DWORD_STAT(STAT_NumNetGUIDsPending, NumNetGUIDsPending)
121     Вызывает SET_DWORD_STAT(STAT_NumNetGUIDsUnAckd, NumNetGUIDsUnAckd)
122     Вызывает SET_DWORD_STAT(STAT_NetSaturated, NetSaturated)
124   Вызывает SET_DWORD_STAT(STAT_InRateClientMax, InRateClientMax)
125   Вызывает SET_DWORD_STAT(STAT_InRateClientMin, InRateClientMin)
126   Вызывает SET_DWORD_STAT(STAT_InRateClientAvg, InRateClientAvg)
127   Вызывает SET_DWORD_STAT(STAT_InPacketsClientMax, InPacketsClientMax)
128   Вызывает SET_DWORD_STAT(STAT_InPacketsClientMin, InPacketsClientMin)
129   Вызывает SET_DWORD_STAT(STAT_InPacketsClientAvg, InPacketsClientAvg)
130   Вызывает SET_DWORD_STAT(STAT_OutRateClientMax, OutRateClientMax)
131   Вызывает SET_DWORD_STAT(STAT_OutRateClientMin, OutRateClientMin)
132   Вызывает SET_DWORD_STAT(STAT_OutRateClientAvg, OutRateClientAvg)
133   Вызывает SET_DWORD_STAT(STAT_OutPacketsClientMax, OutPacketsClientMax)
134   Вызывает SET_DWORD_STAT(STAT_OutPacketsClientMin, OutPacketsClientMin)
135   Вызывает SET_DWORD_STAT(STAT_OutPacketsClientAvg, OutPacketsClientAvg)
136   Вызывает SET_DWORD_STAT(STAT_NetNumClients, NetNumClients)
```

<a id="sym-1326771"></a>

## AServerStatReplicator::BeginPlay

Source/Runtime/Engine/Private/Engine/ServerStatReplicator.cpp, строка 140 · function

```
void AServerStatReplicator::BeginPlay()
```

AST · строки 140–154

```
142 Вызывает Super::BeginPlay()
144 Если (!IsNetMode(NM_Client))
146   Вызывает SetActorTickEnabled(false)
147   Завершает вызов без значения
149 Иначе
151   Объявляет — UNetDriver* NetDriver = GetNetDriver();
152   Записывает в NetDriver->bSkipLocalStats значение true
```

<a id="sym-1326772"></a>

## AServerStatReplicator::Destroyed

Source/Runtime/Engine/Private/Engine/ServerStatReplicator.cpp, строка 156 · function

```
void AServerStatReplicator::Destroyed()
```

AST · строки 156–164

```
158 Если (IsNetMode(NM_Client))
160   Объявляет — UNetDriver* NetDriver = GetNetDriver();
161   Записывает в NetDriver->bSkipLocalStats значение false
163 Вызывает Super::Destroyed()
```

<a id="sym-1326773"></a>

## __anon82d5e4c60111::ComputeTimeCodeOffset

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 12 · function

```
double __anon82d5e4c60111::ComputeTimeCodeOffset()
```

AST · строки 12–17

```
14 Объявляет — const FDateTime DateTime = FDateTime::Now();
15 Объявляет — const double HighPerformanceClock = FPlatformTime::Seconds();
16 Возвращает DateTime.GetTimeOfDay().GetTotalSeconds() - HighPerformanceClock
```

<a id="sym-1326774"></a>

## USystemTimeTimecodeProvider::USystemTimeTimecodeProvider

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 23 · function

```
USystemTimeTimecodeProvider::USystemTimeTimecodeProvider()
```

AST · строки 23–29

```
24 Инициализирует — : FrameRate(60, 1) , bGenerateFullFrame(true) , bUseHighPerformanceClock(false) , State(ETimecodeProviderSynchronizationState::Closed)
28 Пустое тело функции.
```

<a id="sym-1326775"></a>

## USystemTimeTimecodeProvider::GenerateFrameTimeFromSystemTime

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 32 · function

```
FFrameTime USystemTimeTimecodeProvider::GenerateFrameTimeFromSystemTime(FFrameRate FrameRate)
```

AST · строки 32–37

```
34 Объявляет — const FDateTime DateTime = FDateTime::Now();
35 Объявляет — const FTimespan Timespan = DateTime.GetTimeOfDay();
36 Возвращает FrameRate.AsFrameTime(Timespan.GetTotalSeconds())
```

<a id="sym-1326776"></a>

## USystemTimeTimecodeProvider::GenerateTimecodeFromSystemTime

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 40 · function

```
FTimecode USystemTimeTimecodeProvider::GenerateTimecodeFromSystemTime(FFrameRate FrameRate)
```

AST · строки 40–45

```
42 Объявляет — const FDateTime DateTime = FDateTime::Now();
43 Объявляет — const FTimespan Timespan = DateTime.GetTimeOfDay();
44 Возвращает FTimecode::FromTimespan(Timespan, FrameRate, false)
```

<a id="sym-1326777"></a>

## USystemTimeTimecodeProvider::GenerateFrameTimeFromHighPerformanceClock

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 48 · function

```
FFrameTime USystemTimeTimecodeProvider::GenerateFrameTimeFromHighPerformanceClock(FFrameRate FrameRate)
```

AST · строки 48–52

```
50 Объявляет — constexpr double SecondsPerDay = 24.0 * 60.0 * 60.0;
51 Возвращает FrameRate.AsFrameTime(fmod(HighPerformanceClockDelta + FPlatformTime::Seconds(), SecondsPerDay))
```

<a id="sym-1326778"></a>

## USystemTimeTimecodeProvider::GenerateTimecodeFromHighPerformanceClock

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 55 · function

```
FTimecode USystemTimeTimecodeProvider::GenerateTimecodeFromHighPerformanceClock(FFrameRate FrameRate)
```

AST · строки 55–60

```
57 Объявляет — constexpr double SecondsPerDay = 24.0 * 60.0 * 60.0;
58 Объявляет — const FTimespan Timespan = FTimespan::FromSeconds(fmod(HighPerformanceClockDelta + FPlatformTime::Seconds(), SecondsPerDay));
59 Возвращает FTimecode::FromTimespan(Timespan, FrameRate, false)
```

<a id="sym-1326779"></a>

## USystemTimeTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/Engine/Private/Engine/SystemTimeTimecodeProvider.cpp, строка 63 · function

```
FQualifiedFrameTime USystemTimeTimecodeProvider::GetQualifiedFrameTime() const
```

AST · строки 63–68

```
65 Возвращает bGenerateFullFrame ? FQualifiedFrameTime(bUseHighPerformanceClock ? GenerateTimecodeFromHighPerformanceClock(FrameRate) : GenerateTimecodeFromSystemTime(FrameRate), FrameRate) : FQualifiedFrameTime(bUseHighPerformanceClock ? GenerateFrameTimeFromHighPerformanceClock(FrameRate) : GenerateFrameTimeFromSystemTime(FrameRate), FrameRate)
```

<a id="sym-1326780"></a>

## UE::Time::__anonaf2ff8b20102

Source/Runtime/Engine/Private/Engine/TimecodeProvider.cpp, строка 14 · function

```
UE::Time::__anonaf2ff8b20102()
```

Лямбда AST · строки 14–19

```
13 Захват лямбды — []
15 Если (GEngine)
17   Вызывает GEngine->ReinitializeTimecodeProvider()
```

<a id="sym-1326781"></a>

## UTimecodeProvider::GetDelayedQualifiedFrameTime

Source/Runtime/Engine/Private/Engine/TimecodeProvider.cpp, строка 24 · function

```
FQualifiedFrameTime UTimecodeProvider::GetDelayedQualifiedFrameTime() const
```

AST · строки 24–29

```
26 Объявляет — FQualifiedFrameTime NewFrameTime = GetQualifiedFrameTime();
27 Обновляет NewFrameTime.Time операцией -= с FFrameTime::FromDecimal(FrameDelay)
28 Возвращает NewFrameTime
```

<a id="sym-1326782"></a>

## UTimecodeProvider::GetTimecode

Source/Runtime/Engine/Private/Engine/TimecodeProvider.cpp, строка 32 · function

```
FTimecode UTimecodeProvider::GetTimecode() const
```

AST · строки 32–35

```
34 Возвращает GetQualifiedFrameTime().ToTimecode()
```

<a id="sym-1326783"></a>

## UTimecodeProvider::GetDelayedTimecode

Source/Runtime/Engine/Private/Engine/TimecodeProvider.cpp, строка 38 · function

```
FTimecode UTimecodeProvider::GetDelayedTimecode() const
```

AST · строки 38–41

```
40 Возвращает GetDelayedQualifiedFrameTime().ToTimecode()
```

<a id="sym-1326784"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogViewportStatsSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1326785"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogViewportStatsSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1326786"></a>

## FViewportDisplayDelegate::Execute

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 17 · function

```
bool FViewportDisplayDelegate::Execute(FText & OutText,FLinearColor & OutColor)
```

AST · строки 17–29

```
19 Если (FuncDynDelegate.IsBound())
21   Возвращает FuncDynDelegate.Execute(OutText, OutColor)
23 Иначе
23   Если (FuncCallback)
25     Возвращает FuncCallback(OutText, OutColor)
28 Возвращает false
```

<a id="sym-1326787"></a>

## FViewportDisplayDelegate::Unbind

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 31 · function

```
void FViewportDisplayDelegate::Unbind()
```

AST · строки 31–35

```
33 Вызывает FuncDynDelegate.Unbind()
34 Записывает в FuncCallback значение nullptr
```

<a id="sym-1326788"></a>

## UViewportStatsSubsystem::Deinitialize

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 41 · function

```
void UViewportStatsSubsystem::Deinitialize()
```

AST · строки 41–47

```
43 Вызывает Super::Deinitialize()
45 Вызывает DisplayDelegates.Empty()
46 Вызывает UniqueDisplayMessages.Empty()
```

<a id="sym-1326789"></a>

## UViewportStatsSubsystem::Draw

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 49 · function

```
void UViewportStatsSubsystem::Draw(FViewport * Viewport,FCanvas * Canvas,UCanvas * CanvasObject,float MessageStartY)
```

AST · строки 49–87

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UViewportStatsSubsystem::Draw)
53 Объявляет — static const float FontSizeY = 20.0f;
55 Объявляет — FVector2D MessagePos { 20.f, MessageStartY };
57 Объявляет — FCanvasTextItem SmallTextItem(FVector2D(0.0f, 0.0f), FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::White);
58 Записывает в SmallTextItem.Scale значение FVector2D(1.0f, 1.0f)
60 Вызывает SmallTextItem.EnableShadow(FLinearColor::Black)
63 Перебор — for(TSharedPtr<FUniqueDisplayData> Message : UniqueDisplayMessages)
65   Записывает в SmallTextItem.Text значение Message->DisplayText
66   Вызывает SmallTextItem.SetColor(Message->DisplayColor)
67   Вызывает Canvas->DrawItem(SmallTextItem, MessagePos + Message->DisplayOffset)
69   Обновляет MessagePos.Y операцией += с FontSizeY
73 Объявляет — FText OutText = FText::GetEmpty();
74 Объявляет — FLinearColor OutCol = FLinearColor::White;
76 Перебор — for(FViewportDisplayDelegate& Handle : DisplayDelegates)
78   Если (Handle.IsBound() && Handle.Execute(OutText, OutCol))
80     Записывает в SmallTextItem.Text значение OutText
81     Вызывает SmallTextItem.SetColor(OutCol)
82     Вызывает Canvas->DrawItem(SmallTextItem, MessagePos)
84     Обновляет MessagePos.Y операцией += с FontSizeY
```

<a id="sym-1326790"></a>

## UViewportStatsSubsystem::AddDisplayDelegate

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 89 · function

```
int32 UViewportStatsSubsystem::AddDisplayDelegate(FViewportDisplayCallback const & Delegate)
```

AST · строки 89–92

```
91 Возвращает DisplayDelegates.Add(FViewportDisplayDelegate(Delegate))
```

<a id="sym-1326791"></a>

## UViewportStatsSubsystem::AddDisplayDelegate

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 94 · function

```
int32 UViewportStatsSubsystem::AddDisplayDelegate(FShouldDisplayFunc && Callback)
```

AST · строки 94–97

```
96 Возвращает DisplayDelegates.Add(FViewportDisplayDelegate(MoveTemp(Callback)))
```

<a id="sym-1326792"></a>

## UViewportStatsSubsystem::RemoveDisplayDelegate

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 99 · function

```
void UViewportStatsSubsystem::RemoveDisplayDelegate(const int32 IndexToRemove)
```

AST · строки 99–107

```
102 Если (IndexToRemove >= 0 && IndexToRemove < DisplayDelegates.Num())
104   Вызывает DisplayDelegates[IndexToRemove].Unbind()
105   Вызывает DisplayDelegates.RemoveAtSwap(IndexToRemove)
```

<a id="sym-1326793"></a>

## UViewportStatsSubsystem::AddTimedDisplay

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 109 · function

```
void UViewportStatsSubsystem::AddTimedDisplay(FText Text,FLinearColor Color,float Duration,const FVector2D & DisplayOffset)
```

AST · строки 109–138

```
111 Объявляет — UWorld* MyWorld = GetWorld();
113 Если (!MyWorld)
115   Завершает вызов без значения
118 Объявляет — TSharedPtr<FUniqueDisplayData> Message = MakeShared<FUniqueDisplayData>(Text, Color, DisplayOffset);
119 Вызывает UniqueDisplayMessages.Add(Message)
122 Если (Duration != 0.0f)
124   Объявляет — FTimerDelegate TimerDel;
125   Объявляет — FTimerHandle TimerHandle;
127   Объявляет — auto RemoveAfterSecondsLambda = [](TWeakPtr<FUniqueDisplayData> DisplayItem, TArray<TSharedPtr<FUniqueDisplayData>>* ConditionArray) { if (DisplayItem.IsValid() && ConditionArray) { ConditionArray->Remove(DisplayItem.Pin()); } };
135   Вызывает TimerDel.BindLambda(RemoveAfterSecondsLambda, TWeakPtr<FUniqueDisplayData>(Message), &UniqueDisplayMessages)
136   Вызывает MyWorld->GetTimerManager().SetTimer(TimerHandle, TimerDel, Duration, /* bInLoop= */ false)
```

<a id="sym-1326794"></a>

## UViewportStatsSubsystem::AddTimedDisplay::__anon2475671b0102

Source/Runtime/Engine/Private/Engine/ViewportStatsSubsystem.cpp, строка 128 · function

```
UViewportStatsSubsystem::AddTimedDisplay::__anon2475671b0102(TWeakPtr<FUniqueDisplayData> DisplayItem, TArray<TSharedPtr<FUniqueDisplayData>>* ConditionArray)
```

Лямбда AST · строки 128–133

```
127 Захват лямбды — []
129 Если (DisplayItem.IsValid() && ConditionArray)
131   Вызывает ConditionArray->Remove(DisplayItem.Pin())
```

<a id="sym-1326795"></a>

## CreateEpicAnalyticsProvider

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 49 · function

```
TSharedPtr<IAnalyticsProviderET> CreateEpicAnalyticsProvider()
```

AST · строки 49–80

```
51 Объявляет — FAnalyticsET::Config Config;
55 Объявляет — const EAnalyticsBuildType AnalyticsBuildType = GetAnalyticsBuildType();
56 Объявляет — const bool bUseReleaseAccount = (AnalyticsBuildType == EAnalyticsBuildType::Development || AnalyticsBuildType == EAnalyticsBuildType::Release) && !FEngineBuildSettings::IsInternalBuild();
59 Объявляет — const TCHAR* BuildTypeStr = bUseReleaseAccount ? TEXT("Release") : TEXT("Dev");
61 Объявляет — FString UETypeOverride;
62 Объявляет — bool bHasOverride = GConfig->GetString(TEXT("Analytics"), TEXT("UE4TypeOverride"), UETypeOverride, GEngineIni);
63 Объявляет — const TCHAR* UETypeStr = bHasOverride ? *UETypeOverride : FEngineBuildSettings::IsPerforceBuild() ? TEXT("Perforce") : TEXT("UnrealEngine");
65 Объявляет — FString AppID;
66 Вызывает GConfig->GetString(TEXT("Analytics"), TEXT("AppIdOverride"), AppID, GEditorIni)
67 Записывает в Config.APIKeyET значение FString::Printf(TEXT("%s.%s.%s"), AppID.IsEmpty() ? TEXT("UEEditor") : *AppID, UETypeStr, BuildTypeStr)
69 Записывает в Config.APIServerET значение TEXT("https://datarouter.ol.epicgames.com/")
70 Записывает в Config.AppEnvironment значение TEXT("datacollector-binary")
71 Записывает в Config.AppVersionET значение FEngineVersion::Current().ToString()
73 Если (UE::Analytics::Private::EngineAnalyticsConfigOverride)
75   Вызывает UE::Analytics::Private::EngineAnalyticsConfigOverride->ApplyConfiguration(Config)
79 Возвращает FAnalyticsET::Get().CreateAnalyticsProvider(Config)
```

<a id="sym-1326796"></a>

## FEngineAnalytics::GetProvider

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 82 · function

```
IAnalyticsProviderET & FEngineAnalytics::GetProvider()
```

Границы Ctags · строки 82–87

```
84 Вызывает checkf(bIsInitialized && IsAvailable(), TEXT("FEngineAnalytics::GetProvider called outside of Initialize/Shutdown."))
86 Возвращает *Analytics.Get()
```

<a id="sym-1326797"></a>

## FEngineAnalytics::GetSummaryManager

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 90 · function

```
FAnalyticsSessionSummaryManager & FEngineAnalytics::GetSummaryManager()
```

Границы Ctags · строки 90–95

```
92 Вызывает checkf(bIsInitialized && AnalyticsSessionSummaryManager.IsValid(), TEXT("FEngineAnalytics::GetSessionManager called outside of Initialize/Shutdown."))
94 Возвращает *AnalyticsSessionSummaryManager.Get()
```

<a id="sym-1326798"></a>

## FEngineAnalytics::Initialize

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 98 · function

```
void FEngineAnalytics::Initialize()
```

AST · строки 98–168

```
100 Вызывает checkf(!bIsInitialized, TEXT("FEngineAnalytics::Initialize called more than once."))
102 Вызывает check(GEngine)
104 Ветка препроцессора — #if WITH_EDITOR
107   Объявляет — bool bIsEditorRun = GIsEditor && !IsRunningCommandlet();
108   Ветка препроцессора — #else
109     Объявляет — bool bIsEditorRun = false;
112 Ветка препроцессора — #if UE_BUILD_DEBUG
113   Объявляет — const bool bShouldInitAnalytics = false;
114   Ветка препроцессора — #else
116     Объявляет — const bool bShouldInitAnalytics = bIsEditorRun && GEngine->AreEditorAnalyticsEnabled();
119 Если (bShouldInitAnalytics)
121   Записывает в Analytics значение CreateEpicAnalyticsProvider()
123   Если (Analytics.IsValid())
125     Вызывает Analytics->SetUserID(CreateAnalyticsUserId(FPlatformMisc::GetEpicAccountId()))
127     Если (UE::Analytics::Private::EngineAnalyticsConfigOverride)
129       Вызывает UE::Analytics::Private::EngineAnalyticsConfigOverride->OnInitialized(*Analytics, UE::Analytics::Private::FOnEpicAccountIdChanged::CreateStatic(&FEngineAnalytics::OnEpicAccountIdChanged))
132     Объявляет — TArray<FAnalyticsEventAttribute> StartSessionAttributes;
133     Вызывает AppendMachineStats(StartSessionAttributes)
135     Вызывает Analytics->StartSession(MoveTemp(StartSessionAttributes))
136     Вызывает SendMachineInfoForAccount(FPlatformMisc::GetEpicAccountId())
137     Записывает в bIsInitialized значение true
140   Ветка препроцессора — #if WITH_EDITOR
142     Если (Analytics.IsValid() && !AnalyticsSessionSummaryManager)
145       Записывает в AnalyticsSessionSummaryManager значение MakeUnique<FAnalyticsSessionSummaryManager>( TEXT("Editor"), // The tag name of the process. FApp::GetInstanceId().ToString(EGuidFormats::Digits), // Unique key to link the principal process (Editor) with subsidiary processes (CRC), that key is passed to CRC. Analytics->GetUserID(), Analytics->GetAppID(), Analytics->GetAppVersion(), Analytics->GetSessionID())
154       Вызывает AnalyticsSessionSummaryManager->SetSender(MakeShared<FAnalyticsSessionSummarySender>(FEngineAnalytics::GetProvider()))
157       Объявляет — constexpr uint32 ReservedFileCapacity = 16 * 1024;
158       Если (TSharedPtr<IAnalyticsPropertyStore> EditorPropertyStore = AnalyticsSessionSummaryManager->MakeStore(ReservedFileCapacity))
161         Записывает в EditorAnalyticSessionSummary значение MakeUnique<FEditorAnalyticsSessionSummary>(EditorPropertyStore, FGenericCrashContext::GetOutOfProcessCrashReporterProcessId())
164       Вызывает OnInitializeEngineAnalytics.Broadcast()
```

<a id="sym-1326799"></a>

## FEngineAnalytics::Shutdown

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 170 · function

```
void FEngineAnalytics::Shutdown(bool bIsEngineShutdown)
```

AST · строки 170–201

```
172 Ветка препроцессора — #if WITH_EDITOR
173   Вызывает OnShutdownEngineAnalytics.Broadcast()
175   Если (EditorAnalyticSessionSummary)
177     Вызывает EditorAnalyticSessionSummary->Shutdown()
178     Вызывает EditorAnalyticSessionSummary.Reset()
181   Если (AnalyticsSessionSummaryManager)
183     Объявляет — bool bDiscard = !bIsEngineShutdown;
184     Вызывает AnalyticsSessionSummaryManager->Shutdown(bDiscard)
185     Вызывает AnalyticsSessionSummaryManager.Reset()
187   Иначе
190     Вызывает FAnalyticsSessionSummaryManager::CleanupExpiredFiles()
194   Вызывает CleanupDeprecatedAnalyticSessions(FAnalyticsSessionSummaryManager::GetSessionExpirationAge())
197 Записывает в bIsInitialized значение false
199 Вызывает ensure(!Analytics.IsValid() || Analytics.IsUnique())
200 Вызывает Analytics.Reset()
```

<a id="sym-1326800"></a>

## FEngineAnalytics::Tick

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 203 · function

```
void FEngineAnalytics::Tick(float DeltaTime)
```

AST · строки 203–218

```
205 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEngineAnalytics_Tick)
207 Ветка препроцессора — #if WITH_EDITOR
208   Если (EditorAnalyticSessionSummary)
210     Вызывает EditorAnalyticSessionSummary->Tick(DeltaTime)
213   Если (AnalyticsSessionSummaryManager.IsValid())
215     Вызывает AnalyticsSessionSummaryManager->Tick()
```

<a id="sym-1326801"></a>

## FEngineAnalytics::LowDriveSpaceDetected

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 220 · function

```
void FEngineAnalytics::LowDriveSpaceDetected()
```

AST · строки 220–228

```
222 Ветка препроцессора — #if WITH_EDITOR
223   Если (EditorAnalyticSessionSummary)
225     Вызывает EditorAnalyticSessionSummary->LowDriveSpaceDetected()
```

<a id="sym-1326802"></a>

## FEngineAnalytics::CreateAnalyticsUserId

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 230 · function

```
FString FEngineAnalytics::CreateAnalyticsUserId(const FString & EpicAccountId)
```

AST · строки 230–233

```
232 Возвращает FString::Printf(TEXT("%s|%s|%s"), *FPlatformMisc::GetLoginId(), *EpicAccountId, *FPlatformMisc::GetOperatingSystemId())
```

<a id="sym-1326803"></a>

## FEngineAnalytics::AppendMachineStats

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 235 · function

```
void FEngineAnalytics::AppendMachineStats(TArray<FAnalyticsEventAttribute> & EventAttributes)
```

AST · строки 235–307

```
237 Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
238 Объявляет — const FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
240 Объявляет — FString OSMajor;
241 Объявляет — FString OSMinor;
242 Вызывает FPlatformMisc::GetOSVersions(/*out*/ OSMajor, /*out*/ OSMinor)
244 Объявляет — FTextureMemoryStats TextureMemStats;
245 Вызывает RHIGetTextureMemoryStats(TextureMemStats)
247 Вызывает GEngine->CreateStartupAnalyticsAttributes( EventAttributes )
250 Вызывает EventAttributes.Emplace(TEXT("ProjectName"), ProjectSettings.ProjectName)
251 Вызывает EventAttributes.Emplace(TEXT("ProjectID"), ProjectSettings.ProjectID)
252 Вызывает EventAttributes.Emplace(TEXT("ProjectDescription"), ProjectSettings.Description)
253 Вызывает EventAttributes.Emplace(TEXT("ProjectVersion"), ProjectSettings.ProjectVersion)
254 Вызывает EventAttributes.Emplace(TEXT("Application.Commandline"), FCommandLine::Get())
255 Вызывает EventAttributes.Emplace(TEXT("Build.Configuration"), LexToString(FApp::GetBuildConfiguration()))
256 Вызывает EventAttributes.Emplace(TEXT("Build.IsInternalBuild"), FEngineBuildSettings::IsInternalBuild())
257 Вызывает EventAttributes.Emplace(TEXT("Build.IsPerforceBuild"), FEngineBuildSettings::IsPerforceBuild())
258 Вызывает EventAttributes.Emplace(TEXT("Build.IsPromotedBuild"), FApp::GetEngineIsPromotedBuild() == 0 ? false : true)
259 Вызывает EventAttributes.Emplace(TEXT("Build.BranchName"), FApp::GetBranchName())
260 Вызывает EventAttributes.Emplace(TEXT("Build.Changelist"), BuildSettings::GetCurrentChangelist())
261 Вызывает EventAttributes.Emplace(TEXT("Config.IsEditor"), GIsEditor)
262 Вызывает EventAttributes.Emplace(TEXT("Config.IsUnattended"), FApp::IsUnattended())
263 Вызывает EventAttributes.Emplace(TEXT("Config.IsBuildMachine"), GIsBuildMachine)
264 Вызывает EventAttributes.Emplace(TEXT("Config.IsRunningCommandlet"), IsRunningCommandlet())
265 Вызывает EventAttributes.Emplace(TEXT("Platform.IsRemoteSession"), FPlatformMisc::IsRemoteSession())
266 Вызывает EventAttributes.Emplace(TEXT("OSMajor"), OSMajor)
267 Вызывает EventAttributes.Emplace(TEXT("OSMinor"), OSMinor)
268 Вызывает EventAttributes.Emplace(TEXT("OSVersion"), FPlatformMisc::GetOSVersion())
269 Вызывает EventAttributes.Emplace(TEXT("Is64BitOS"), true)
270 Вызывает EventAttributes.Emplace(TEXT("GPUVendorID"), GRHIVendorId)
271 Вызывает EventAttributes.Emplace(TEXT("GPUDeviceID"), GRHIDeviceId)
272 Вызывает EventAttributes.Emplace(TEXT("GPUMemory"), static_cast<uint64>(TextureMemStats.DedicatedVideoMemory))
273 Вызывает EventAttributes.Emplace(TEXT("GRHIDeviceRevision"), GRHIDeviceRevision)
274 Вызывает EventAttributes.Emplace(TEXT("GRHIAdapterInternalDriverVersion"), GRHIAdapterInternalDriverVersion)
275 Вызывает EventAttributes.Emplace(TEXT("GRHIAdapterUserDriverVersion"), GRHIAdapterUserDriverVersion)
276 Вызывает EventAttributes.Emplace(TEXT("GRHIName"), FString(GDynamicRHI ? GDynamicRHI->GetName() : TEXT("")))
277 Вызывает EventAttributes.Emplace(TEXT("TotalPhysicalRAM"), static_cast<uint64>(Stats.TotalPhysical))
278 Вызывает EventAttributes.Emplace(TEXT("CPUPhysicalCores"), FPlatformMisc::NumberOfCores())
279 Вызывает EventAttributes.Emplace(TEXT("CPULogicalCores"), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
280 Вызывает EventAttributes.Emplace(TEXT("DesktopGPUAdapter"), FPlatformMisc::GetPrimaryGPUBrand())
281 Вызывает EventAttributes.Emplace(TEXT("RenderingGPUAdapter"), GRHIAdapterName)
282 Вызывает EventAttributes.Emplace(TEXT("CPUVendor"), FPlatformMisc::GetCPUVendor())
283 Вызывает EventAttributes.Emplace(TEXT("CPUBrand"), FPlatformMisc::GetCPUBrand())
286 Вызывает EventAttributes.Emplace(TEXT("Internationalization.Language"), FInternationalization::Get().GetCurrentLanguage()->GetName())
287 Вызывает EventAttributes.Emplace(TEXT("Internationalization.Locale"), FInternationalization::Get().GetCurrentLocale()->GetName())
289 Ветка препроцессора — #if WITH_EDITOR
290   Вызывает EventAttributes.Emplace(TEXT("Horde.TemplateID"), FHorde::GetTemplateId())
291   Вызывает EventAttributes.Emplace(TEXT("Horde.TemplateName"), FHorde::GetTemplateName())
292   Вызывает EventAttributes.Emplace(TEXT("Horde.JobURL"), FHorde::GetJobURL())
293   Вызывает EventAttributes.Emplace(TEXT("Horde.JobID"), FHorde::GetJobId())
294   Вызывает EventAttributes.Emplace(TEXT("Horde.StepName"), FHorde::GetStepName())
295   Вызывает EventAttributes.Emplace(TEXT("Horde.StepID"), FHorde::GetStepId())
296   Вызывает EventAttributes.Emplace(TEXT("Horde.StepURL"), FHorde::GetStepURL())
297   Вызывает EventAttributes.Emplace(TEXT("Horde.BatchID"), FHorde::GetBatchId())
300 Ветка препроцессора — #if PLATFORM_MAC
301   Ветка препроцессора — #if PLATFORM_MAC_ARM64
302     Вызывает EventAttributes.Emplace(TEXT("UEBuildArch"), FString("AppleSilicon"))
303     Ветка препроцессора — #else
304       Вызывает EventAttributes.Emplace(TEXT("UEBuildArch"), FString("Intel(Mac)"))
```

<a id="sym-1326804"></a>

## FEngineAnalytics::SendMachineInfoForAccount

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 309 · function

```
void FEngineAnalytics::SendMachineInfoForAccount(const FString & EpicAccountId)
```

AST · строки 309–325

```
314 Если (Analytics && !SessionEpicAccountIds.Contains(EpicAccountId))
316   Вызывает SessionEpicAccountIds.Add(EpicAccountId)
318   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
319   Вызывает AppendMachineStats(EventAttributes)
322   Объявляет — static const FString SZEventName = "SessionMachineStats";
323   Вызывает Analytics->RecordEvent(SZEventName, EventAttributes)
```

<a id="sym-1326805"></a>

## FEngineAnalytics::OnEpicAccountIdChanged

Source/Runtime/Engine/Private/EngineAnalytics.cpp, строка 327 · function

```
void FEngineAnalytics::OnEpicAccountIdChanged(const FString & EpicAccountId)
```

AST · строки 327–352

```
330 Если (!EpicAccountId.IsEmpty())
332   Объявляет — const FString NewAnalyticsUserId = CreateAnalyticsUserId(EpicAccountId);
335   Если (Analytics)
337     Вызывает Analytics->SetUserID(NewAnalyticsUserId)
338     Вызывает SendMachineInfoForAccount(EpicAccountId)
341   Ветка препроцессора — #if WITH_EDITOR
343     Если (AnalyticsSessionSummaryManager)
345       Вызывает AnalyticsSessionSummaryManager->SetUserId(NewAnalyticsUserId)
350   Вызывает FGenericCrashContext::SetEpicAccountId(EpicAccountId)
```

<a id="sym-1326806"></a>

## GetRendererModule

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 63 · function

```
IRendererModule & GetRendererModule()
```

Границы Ctags · строки 63–71

```
65 Если (!CachedRendererModule)
67   Записывает в CachedRendererModule значение &FModuleManager::LoadModuleChecked<IRendererModule>(TEXT("Renderer"))
70 Возвращает *CachedRendererModule
```

<a id="sym-1326807"></a>

## ReattachMaterialInstances

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 75 · function

```
void ReattachMaterialInstances(const TArray<FString> & Args)
```

AST · строки 75–95

```
77 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
79 Вызывает UE_LOGF(LogConsoleResponse, Display, "Reattach.MaterialInstances:")
82 Цикл — for( TObjectIterator<UMaterialInstanceConstant> MaterialIt; MaterialIt; ++MaterialIt )
84   Если (Args.Num() == 1)
86     Вызывает UE_LOGF(LogConsoleResponse, Display, "   %ls", *MaterialIt->GetName())
88     Если (MaterialIt->GetName() == Args[0])
90       Вызывает MaterialUpdateContext.AddMaterialInstance(*MaterialIt)
94 Вызывает UE_LOGF(LogConsoleResponse, Display, "")
```

<a id="sym-1326808"></a>

## ReattachMaterials

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 103 · function

```
void ReattachMaterials(const TArray<FString> & Args)
```

AST · строки 103–123

```
105 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
107 Вызывает UE_LOGF(LogConsoleResponse, Display, "Reattach.Materials:")
110 Цикл — for( TObjectIterator<UMaterial> MaterialIt; MaterialIt; ++MaterialIt )
112   Если (Args.Num() == 1)
114     Вызывает UE_LOGF(LogConsoleResponse, Display, "   %ls", *MaterialIt->GetName())
116     Если (MaterialIt->GetName() == Args[0])
118       Вызывает MaterialUpdateContext.AddMaterial(*MaterialIt)
122 Вызывает UE_LOGF(LogConsoleResponse, Display, "")
```

<a id="sym-1326809"></a>

## ReattachComponents

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 132 · function

```
void ReattachComponents(const TArray<FString> & Args)
```

AST · строки 132–164

```
134 Если (Args.Num() != 1)
136   Вызывает UE_LOGF(LogConsoleResponse, Warning, "Reattach.Components: missing class name parameter")
137   Завершает вызов без значения
140 Вызывает UE_LOGF(LogConsoleResponse, Display, "Reattach.Components:")
142 Объявляет — UClass* Class=NULL;
143 Если ( ParseObject<UClass>( *Args[0], TEXT("CLASS="), Class, nullptr ) && Class->IsChildOf(UActorComponent::StaticClass()) )
146   Цикл — for( FThreadSafeObjectIterator It(Class); It; ++It )
148     Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(*It);
149     Если ( ActorComponent )
151       Вызывает UE_LOGF(LogConsoleResponse, Display, "   Component: %ls", *ActorComponent->GetName())
154       Объявляет — FComponentReregisterContext Reregister(ActorComponent);
157   Вызывает UE_LOGF(LogConsoleResponse, Display, "")
159 Иначе
161   Вызывает UE_LOGF(LogConsoleResponse, Warning, "Reattach.Components: No objects with the class name '%ls' found", *Args[0])
```

<a id="sym-1326810"></a>

## ShowWidgetReflector

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 179 · function

```
void ShowWidgetReflector()
```

AST · строки 179–183

```
181 Объявляет — static const FName SlateReflectorModuleName("SlateReflector");
182 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>(SlateReflectorModuleName).DisplayWidgetReflector()
```

<a id="sym-1326811"></a>

## ShowTextureAtlasVisualizer

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 185 · function

```
void ShowTextureAtlasVisualizer()
```

AST · строки 185–189

```
187 Объявляет — static const FName SlateReflectorModuleName("SlateReflector");
188 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>(SlateReflectorModuleName).DisplayTextureAtlasVisualizer()
```

<a id="sym-1326812"></a>

## ShowFontAtlasVisualizer

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 191 · function

```
void ShowFontAtlasVisualizer()
```

AST · строки 191–195

```
193 Объявляет — static const FName SlateReflectorModuleName("SlateReflector");
194 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>(SlateReflectorModuleName).DisplayFontAtlasVisualizer()
```

<a id="sym-1326813"></a>

## __anone1b572320102

Source/Runtime/Engine/Private/EngineGlobals.cpp, строка 223 · function

```
__anone1b572320102()
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — []
224 Объявляет — static const FName TranslationEditorModuleName("TranslationEditor");
225 Вызывает FModuleManager::LoadModuleChecked<FTranslationEditorModule>(TranslationEditorModuleName).OpenTranslationPicker()
```

<a id="sym-1326814"></a>

## UEngineMessage::UEngineMessage

Source/Runtime/Engine/Private/EngineMessage.cpp, строка 12 · function

```
UEngineMessage::UEngineMessage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1326815"></a>

## UEngineMessage::ClientReceive

Source/Runtime/Engine/Private/EngineMessage.cpp, строка 17 · function

```
void UEngineMessage::ClientReceive(const FClientReceiveData & ClientData) const
```

AST · строки 17–85

```
20 Объявляет — FString LocalMessageString = ClientData.MessageString;
23 Если (LocalMessageString.IsEmpty()== true)
26   Выбор ветви — switch (ClientData.MessageIndex)
28     Ветка 1
29       Если (ClientData.RelatedPlayerState_1 == NULL)
31         Записывает в LocalMessageString значение NewPlayerMessage
33       Иначе
35         Записывает в LocalMessageString значение FString::Printf(TEXT("%s%s"), *ClientData.RelatedPlayerState_1->GetPlayerName(), *EnteredMessage)
37       Выходит из ближайшего цикла или switch — break;
38     Ветка 2
39       Если (ClientData.RelatedPlayerState_1 == NULL)
41         Записывает в LocalMessageString значение TEXT("")
43       Иначе
45         Записывает в LocalMessageString значение FString::Printf(TEXT("%s %s %s"), *ClientData.RelatedPlayerState_1->GetOldPlayerName(), *GlobalNameChange, *ClientData.RelatedPlayerState_1->GetPlayerName())
47       Выходит из ближайшего цикла или switch — break;
48     Ветка 4
49       Если (ClientData.RelatedPlayerState_1 == NULL)
51         Записывает в LocalMessageString значение TEXT("")
53       Иначе
55         Записывает в LocalMessageString значение FString::Printf(TEXT("%s%s"), *ClientData.RelatedPlayerState_1->GetPlayerName(), *LeftMessage)
57       Выходит из ближайшего цикла или switch — break;
58     Ветка 7
60       Записывает в LocalMessageString значение MaxedOutMessage
62       Выходит из ближайшего цикла или switch — break;
63     Ветка 16
64       Если (ClientData.RelatedPlayerState_1 == NULL)
66         Записывает в LocalMessageString значение NewSpecMessage
68       Иначе
70         Записывает в LocalMessageString значение FString::Printf(TEXT("%s%s"), *ClientData.RelatedPlayerState_1->GetPlayerName(), *SpecEnteredMessage)
72       Выходит из ближайшего цикла или switch — break;
77 Если (LocalMessageString.IsEmpty() == false && ClientData.LocalPC != NULL && Cast<ULocalPlayer>(ClientData.LocalPC->Player) != NULL && Cast<ULocalPlayer>(ClientData.LocalPC->Player)->ViewportClient != NULL && Cast<ULocalPlayer>(ClientData.LocalPC->Player)->ViewportClient->ViewportConsole != NULL)
83   Вызывает Cast<ULocalPlayer>(ClientData.LocalPC->Player)->ViewportClient->ViewportConsole->OutputText( LocalMessageString )
```

<a id="sym-1326816"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/EngineService.cpp, строка 11 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogEngineService,Log,All)
```

Границы Ctags · строки 11–32

```
20 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FEngineService") .Handling<FEngineServiceAuthDeny>(this, &FEngineService::HandleAuthDenyMessage) .Handling<FEngineServiceAuthGrant>(this, &FEngineService::HandleAuthGrantMessage) .Handling<FEngineServiceExecuteCommand>(this, &FEngineService::HandleExecuteCommandMessage) .Handling<FEngineServicePing>(this, &FEngineService::HandlePingMessage) .Handling<FEngineServiceTerminate>(this, &FEngineService::HandleTerminateMessage) .ReceivingOnThread(ENamedThreads::GameThread)
28 Если (MessageEndpoint.IsValid())
30   Вызывает MessageEndpoint->Subscribe<FEngineServicePing>()
```

<a id="sym-1326817"></a>

## FEngineService::SendNotification

Source/Runtime/Engine/Private/EngineService.cpp, строка 38 · function

```
void FEngineService::SendNotification(const TCHAR * NotificationText,const FMessageAddress & Recipient)
```

AST · строки 38–44

```
40 Если (MessageEndpoint.IsValid())
42   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FEngineServiceNotification>(NotificationText, FPlatformTime::Seconds() - GStartTime), Recipient)
```

<a id="sym-1326818"></a>

## FEngineService::SendPong

Source/Runtime/Engine/Private/EngineService.cpp, строка 47 · function

```
void FEngineService::SendPong(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 47–117

```
49 Если (MessageEndpoint.IsValid())
51   Объявляет — FEngineServicePong* Message = FMessageEndpoint::MakeMessage<FEngineServicePong>();
53   Записывает в Message->EngineVersion значение FNetworkVersion::GetNetworkCompatibleChangelist()
54   Записывает в Message->InstanceId значение FApp::GetInstanceId()
55   Записывает в Message->SessionId значение FApp::GetSessionId()
57   Если (GEngine == nullptr)
59     Записывает в Message->InstanceType значение TEXT("Unknown")
61   Иначе
61     Если (IsRunningDedicatedServer())
63       Записывает в Message->InstanceType значение TEXT("Server")
65     Иначе
65       Если (IsRunningCommandlet())
67         Записывает в Message->InstanceType значение TEXT("Commandlet")
69       Иначе
69         Если (GEngine->IsEditor())
71           Записывает в Message->InstanceType значение TEXT("Editor")
73         Иначе
73           Если ( IsRunningGame() )
75             Записывает в Message->InstanceType значение TEXT("Game")
77           Иначе
79             Записывает в Message->InstanceType значение TEXT("Other")
82   Объявляет — FWorldContext const* ContextToUse = nullptr;
83   Если (GEngine)
90     Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
92       Если (WorldContext.WorldType == EWorldType::Game)
94         Записывает в ContextToUse значение &WorldContext
95         Выходит из ближайшего цикла или switch — break;
97       Иначе
97         Если (WorldContext.WorldType == EWorldType::PIE && (ContextToUse == nullptr || ContextToUse->WorldType != EWorldType::PIE))
99           Записывает в ContextToUse значение &WorldContext
101         Иначе
101           Если (WorldContext.WorldType == EWorldType::Editor && ContextToUse == nullptr)
103             Записывает в ContextToUse значение &WorldContext
108   Если (ContextToUse != nullptr && ContextToUse->World() != nullptr)
110     Записывает в Message->CurrentLevel значение ContextToUse->World()->GetMapName()
111     Записывает в Message->HasBegunPlay значение ContextToUse->World()->HasBegunPlay()
112     Записывает в Message->WorldTimeSeconds значение ContextToUse->World()->TimeSeconds
115   Вызывает MessageEndpoint->Send(Message, Context->GetSender())
```

<a id="sym-1326819"></a>

## FEngineService::HandleAuthGrantMessage

Source/Runtime/Engine/Private/EngineService.cpp, строка 123 · function

```
void FEngineService::HandleAuthGrantMessage(const FEngineServiceAuthGrant & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 123–135

```
125 Если (FApp::IsAuthorizedUser(Message.UserName))
127   Вызывает FApp::AuthorizeUser(Message.UserToGrant)
129   Вызывает UE_LOGF(LogEngineService, Log, "%ls granted remote access to user %ls.", *Message.UserName, *Message.UserToGrant)
131 Иначе
133   Вызывает SendNotification(TEXT("You are not authorized to grant or deny remote access to other users."), Context->GetSender())
```

<a id="sym-1326820"></a>

## FEngineService::HandleAuthDenyMessage

Source/Runtime/Engine/Private/EngineService.cpp, строка 138 · function

```
void FEngineService::HandleAuthDenyMessage(const FEngineServiceAuthDeny & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 138–150

```
140 Если (FApp::IsAuthorizedUser(Message.UserName))
142   Вызывает FApp::DenyUser(Message.UserToDeny)
144   Вызывает UE_LOGF(LogEngineService, Log, "%ls removed remote access from user %ls.", *Message.UserName, *Message.UserToDeny)
146 Иначе
148   Вызывает SendNotification(TEXT("You are not authorized to grant or deny remote access to other users."), Context->GetSender())
```

<a id="sym-1326821"></a>

## FEngineService::HandleExecuteCommandMessage

Source/Runtime/Engine/Private/EngineService.cpp, строка 153 · function

```
void FEngineService::HandleExecuteCommandMessage(const FEngineServiceExecuteCommand & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 153–172

```
155 Если (FApp::IsAuthorizedUser(Message.UserName))
157   Если (GEngine != nullptr)
159     Вызывает GEngine->DeferredCommands.Add(Message.Command)
161     Вызывает UE_LOGF(LogEngineService, Log, "%ls executed the remote command: %ls", *Message.UserName, *Message.Command)
163   Иначе
165     Вызывает SendNotification(TEXT("The command could not be executed because the Engine has not started up yet."), Context->GetSender())
168 Иначе
170   Вызывает SendNotification(TEXT("You are not authorized to execute console commands."), Context->GetSender())
```

<a id="sym-1326822"></a>

## FEngineService::HandlePingMessage

Source/Runtime/Engine/Private/EngineService.cpp, строка 175 · function

```
void FEngineService::HandlePingMessage(const FEngineServicePing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление SendPong с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает SendPong(Context)
```

<a id="sym-1326823"></a>

## FEngineService::HandleTerminateMessage

Source/Runtime/Engine/Private/EngineService.cpp, строка 181 · function

```
void FEngineService::HandleTerminateMessage(const FEngineServiceTerminate & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 181–207

```
183 Если (FApp::IsAuthorizedUser(Message.UserName))
185   Если (GEngine != nullptr)
187     Вызывает UE_LOGF(LogEngineService, Log, "%ls terminated this instance remotely.", *Message.UserName)
189     Если (GEngine->IsEditor())
191       Вызывает GEngine->Exec( nullptr, TEXT("QUIT_EDITOR"), *GLog)
193     Иначе
195       Вызывает GEngine->Exec( nullptr, TEXT("QUIT"), *GLog)
198   Иначе
200     Вызывает SendNotification(TEXT("Termination failed because the Engine has not started up yet or is unavailable."), Context->GetSender())
203 Иначе
205   Вызывает SendNotification(TEXT("You are not authorized to terminate this instance."), Context->GetSender())
```

<a id="sym-1326824"></a>

## FAttachmentTransformRules::KeepRelativeTransform

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 16 · prototype

```
FAttachmentTransformRules FAttachmentTransformRules::KeepRelativeTransform(EAttachmentRule::KeepRelative,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326825"></a>

## FAttachmentTransformRules::KeepWorldTransform

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 17 · prototype

```
FAttachmentTransformRules FAttachmentTransformRules::KeepWorldTransform(EAttachmentRule::KeepWorld,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326826"></a>

## FAttachmentTransformRules::SnapToTargetNotIncludingScale

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 18 · prototype

```
FAttachmentTransformRules FAttachmentTransformRules::SnapToTargetNotIncludingScale(EAttachmentRule::SnapToTarget,EAttachmentRule::SnapToTarget,EAttachmentRule::KeepWorld,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326827"></a>

## FAttachmentTransformRules::SnapToTargetIncludingScale

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 19 · prototype

```
FAttachmentTransformRules FAttachmentTransformRules::SnapToTargetIncludingScale(EAttachmentRule::SnapToTarget,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326828"></a>

## FDetachmentTransformRules::KeepRelativeTransform

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 21 · prototype

```
FDetachmentTransformRules FDetachmentTransformRules::KeepRelativeTransform(EDetachmentRule::KeepRelative,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326829"></a>

## FDetachmentTransformRules::KeepWorldTransform

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 22 · prototype

```
FDetachmentTransformRules FDetachmentTransformRules::KeepWorldTransform(EDetachmentRule::KeepWorld,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1326830"></a>

## UEngineBaseTypes::UEngineBaseTypes

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 24 · function

```
UEngineBaseTypes::UEngineBaseTypes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-1326831"></a>

## UEngineTypes::UEngineTypes

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 29 · function

```
UEngineTypes::UEngineTypes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-1326832"></a>

## UEngineTypes::ConvertToCollisionChannel

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 34 · function

```
ECollisionChannel UEngineTypes::ConvertToCollisionChannel(ETraceTypeQuery TraceType)
```

AST · строки 34–37

```
36 Возвращает UCollisionProfile::Get()->ConvertToCollisionChannel(true, (int32)TraceType)
```

<a id="sym-1326833"></a>

## UEngineTypes::ConvertToCollisionChannel

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 39 · function

```
ECollisionChannel UEngineTypes::ConvertToCollisionChannel(EObjectTypeQuery ObjectType)
```

AST · строки 39–42

```
41 Возвращает UCollisionProfile::Get()->ConvertToCollisionChannel(false, (int32)ObjectType)
```

<a id="sym-1326834"></a>

## UEngineTypes::ConvertToObjectType

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 44 · function

```
EObjectTypeQuery UEngineTypes::ConvertToObjectType(ECollisionChannel CollisionChannel)
```

AST · строки 44–47

```
46 Возвращает UCollisionProfile::Get()->ConvertToObjectType(CollisionChannel)
```

<a id="sym-1326835"></a>

## UEngineTypes::ConvertToTraceType

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 49 · function

```
ETraceTypeQuery UEngineTypes::ConvertToTraceType(ECollisionChannel CollisionChannel)
```

AST · строки 49–52

```
51 Возвращает UCollisionProfile::Get()->ConvertToTraceType(CollisionChannel)
```

<a id="sym-1326836"></a>

## FLightmassDebugOptions::FLightmassDebugOptions

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 54 · function

```
FLightmassDebugOptions::FLightmassDebugOptions()
```

AST · строки 54–71

```
55 Инициализирует — : bDebugMode(false) , bStatsEnabled(false) , bGatherBSPSurfacesAcrossComponents(true) , CoplanarTolerance(0.001f) , bUseImmediateImport(true) , bImmediateProcessMappings(true) , bSortMappings(true) , bDumpBinaryFiles(false) , bDebugMaterials(false) , bPadMappings(true) , bDebugPaddings(false) , bOnlyCalcDebugTexelMappings(false) , bUseRandomColors(false) , bColorBordersGreen(false) , bColorByExecutionTime(false) , ExecutionTimeDivisor(15.0f)
71 Пустое тело функции.
```

<a id="sym-1326837"></a>

## FBaseComponentReference::ExtractComponent

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 74 · function

```
UActorComponent * FBaseComponentReference::ExtractComponent(AActor * SearchActor) const
```

AST · строки 74–108

```
76 Объявляет — UActorComponent* Result = nullptr;
79 Если (OverrideComponent.IsValid())
81   Записывает в Result значение OverrideComponent.Get()
83 Иначе
85   Если (SearchActor)
87     Если (ComponentProperty != NAME_None)
89       Объявляет — FObjectPropertyBase* ObjProp = FindFProperty<FObjectPropertyBase>(SearchActor->GetClass(), ComponentProperty);
90       Если (ObjProp != NULL)
93         Записывает в Result значение Cast<UActorComponent>(ObjProp->GetObjectPropertyValue_InContainer(SearchActor))
96     Иначе
96       Если (!PathToComponent.IsEmpty())
98         Записывает в Result значение FindObject<UActorComponent>(SearchActor, *PathToComponent)
100       Иначе
102         Записывает в Result значение SearchActor->GetRootComponent()
107 Возвращает Result
```

<a id="sym-1326838"></a>

## FComponentReference::GetComponent

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 110 · function

```
UActorComponent * FComponentReference::GetComponent(AActor * OwningActor) const
```

AST · строки 110–114

```
112 Объявляет — AActor* SearchActor = (OtherActor.IsValid()) ? OtherActor.Get() : OwningActor;
113 Возвращает ExtractComponent(SearchActor)
```

<a id="sym-1326839"></a>

## FSoftComponentReference::GetComponent

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 116 · function

```
UActorComponent * FSoftComponentReference::GetComponent(AActor * OwningActor) const
```

AST · строки 116–120

```
118 Объявляет — AActor* SearchActor = (OtherActor.IsValid()) ? OtherActor.Get() : OwningActor;
119 Возвращает ExtractComponent(SearchActor)
```

<a id="sym-1326840"></a>

## FSoftComponentReference::SerializeFromMismatchedTag

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 122 · function

```
bool FSoftComponentReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 122–139

```
124 Объявляет — static const FName ComponentReferenceContextName("ComponentReference");
125 Если (Tag.GetType().IsStruct(ComponentReferenceContextName))
127   Объявляет — FComponentReference Reference;
128   Вызывает FComponentReference::StaticStruct()->SerializeItem(Slot, &Reference, nullptr)
129   Если (Reference.OtherActor.IsValid())
131     Записывает в OtherActor значение Reference.OtherActor.Get()
132     Записывает в ComponentProperty значение Reference.ComponentProperty
133     Записывает в PathToComponent значение Reference.PathToComponent
135   Возвращает true
138 Возвращает false
```

<a id="sym-1326841"></a>

## LexToString

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 141 · function

```
const TCHAR * LexToString(const EWorldType::Type Value)
```

AST · строки 141–164

```
143 Выбор ветви — switch (Value)
145   Ветка EWorldType::Type::Editor
146     Возвращает TEXT("Editor")
147   Ветка EWorldType::Type::EditorPreview
148     Возвращает TEXT("EditorPreview")
149   Ветка EWorldType::Type::Game
150     Возвращает TEXT("Game")
151   Ветка EWorldType::Type::GamePreview
152     Возвращает TEXT("GamePreview")
153   Ветка EWorldType::Type::GameRPC
154     Возвращает TEXT("GameRPC")
155   Ветка EWorldType::Type::Inactive
156     Возвращает TEXT("Inactive")
157   Ветка EWorldType::Type::PIE
158     Возвращает TEXT("PIE")
159   Ветка EWorldType::Type::None
160     Возвращает TEXT("None")
161   Ветка default
162     Возвращает TEXT("Unknown")
```

<a id="sym-1326842"></a>

## SerializeNaniteSettingsForDDC

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 168 · function

```
void SerializeNaniteSettingsForDDC(FArchive & Ar,FMeshNaniteSettings & NaniteSettings,bool bIsNaniteForceEnabled)
```

AST · строки 168–222

```
170 Объявляет — bool bIsEnabled = NaniteSettings.bEnabled || bIsNaniteForceEnabled;
173 Вызывает FArchive_Serialize_BitfieldBool(Ar, bIsEnabled)
174 Вызывает FArchive_Serialize_BitfieldBool(Ar, NaniteSettings.bExplicitTangents)
175 Вызывает FArchive_Serialize_BitfieldBool(Ar, NaniteSettings.bLerpUVs)
176 Операция — Ar << NaniteSettings.ShapePreservation
177 Операция — Ar << NaniteSettings.PositionPrecision
178 Операция — Ar << NaniteSettings.NormalPrecision
179 Операция — Ar << NaniteSettings.TangentPrecision
180 Операция — Ar << NaniteSettings.BoneWeightPrecision
181 Операция — Ar << NaniteSettings.TargetMinimumResidencyInKB
182 Операция — Ar << NaniteSettings.KeepPercentTriangles
183 Операция — Ar << NaniteSettings.TrimRelativeError
184 Операция — Ar << NaniteSettings.FallbackTarget
185 Операция — Ar << NaniteSettings.FallbackPercentTriangles
186 Операция — Ar << NaniteSettings.FallbackRelativeError
187 Операция — Ar << NaniteSettings.MaxEdgeLengthFactor
188 Операция — Ar << NaniteSettings.DisplacementUVChannel
191 Объявляет — TMemoryHasher<FXxHash64Builder, FXxHash64> HashAr;
192 Вызывает HashAr.SetIsPersistent(true)
193 Вызывает NaniteSettings.NaniteAssemblyData.SerializeForDDC(HashAr)
195 Объявляет — uint64 AssemblyDataHash = HashAr.Finalize().Hash;
196 Операция — Ar << AssemblyDataHash
199 Если (NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize)
201   Операция — Ar << NaniteSettings.NumRays
202   Операция — Ar << NaniteSettings.VoxelLevel
203   Операция — Ar << NaniteSettings.RayBackUp
204   Вызывает FArchive_Serialize_BitfieldBool(Ar, NaniteSettings.bSeparable)
205   Вызывает FArchive_Serialize_BitfieldBool(Ar, NaniteSettings.bVoxelNDF)
206   Вызывает FArchive_Serialize_BitfieldBool(Ar, NaniteSettings.bVoxelOpacity)
209 Перебор — for (auto& DisplacementMap : NaniteSettings.DisplacementMaps)
211   Если (IsValid(DisplacementMap.Texture))
213     Объявляет — FGuid TextureId = DisplacementMap.Texture->Source.GetId();
214     Операция — Ar << TextureId
215     Операция — Ar << DisplacementMap.Texture->AddressX
216     Операция — Ar << DisplacementMap.Texture->AddressY
219   Операция — Ar << DisplacementMap.Magnitude
220   Операция — Ar << DisplacementMap.Center
```

<a id="sym-1326843"></a>

## SerializeRayTracingProxySettingsForDDC

Source/Runtime/Engine/Private/EngineTypes.cpp, строка 224 · function

```
void SerializeRayTracingProxySettingsForDDC(FArchive & Ar,FMeshRayTracingProxySettings & Settings)
```

AST · строки 224–231

```
226 Вызывает FArchive_Serialize_BitfieldBool(Ar, Settings.bEnabled)
227 Операция — Ar << Settings.FallbackTarget
228 Операция — Ar << Settings.FallbackPercentTriangles
229 Операция — Ar << Settings.FallbackRelativeError
230 Операция — Ar << Settings.FoliageOverOcclusionBias
```

<a id="sym-1326844"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEngineUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1326845"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 34 · prototype

```
IMPLEMENT_HIT_PROXY(HActor,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1326846"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 36 · prototype

```
IMPLEMENT_HIT_PROXY(HStaticMeshVert,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1326847"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 37 · function

```
IMPLEMENT_HIT_PROXY(HTranslucentActor,HActor)
```

Границы Ctags · строки 37–45

```
43 Вызывает Collector.AddReferencedObject(Actor)
44 Вызывает Collector.AddReferencedObject(PrimComponent)
```

<a id="sym-1326848"></a>

## HActor::GetMouseCursor

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 47 · function

```
EMouseCursor::Type HActor::GetMouseCursor()
```

AST · строки 47–50

```
49 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1326849"></a>

## HActor::GetElementHandle

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 52 · function

```
FTypedElementHandle HActor::GetElementHandle() const
```

AST · строки 52–65

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (PrimComponent)
57     Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(PrimComponent)
59   Если (Actor)
61     Возвращает UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor)
64 Возвращает FTypedElementHandle()
```

<a id="sym-1326850"></a>

## HActor::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 67 · function

```
bool HActor::AlwaysAllowsTranslucentPrimitives() const
```

AST · строки 67–74

```
69 Ветка препроцессора — #if WITH_EDITOR
70   Возвращает PrimComponent && PrimComponent->bAlwaysAllowTranslucentSelect
71   Ветка препроцессора — #else
72     Возвращает false
```

<a id="sym-1326851"></a>

## HTranslucentActor::GetMouseCursor

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 76 · function

```
EMouseCursor::Type HTranslucentActor::GetMouseCursor()
```

AST · строки 76–79

```
78 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1326852"></a>

## HTranslucentActor::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 81 · function

```
bool HTranslucentActor::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-1326853"></a>

## FContentComparisonHelper::FContentComparisonHelper

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 87 · function

```
FContentComparisonHelper::FContentComparisonHelper()
```

AST · строки 87–99

```
89 Объявляет — const FConfigSection* RefTypes = GConfig->GetSection(TEXT("ContentComparisonReferenceTypes"), false, GEngineIni);
90 Если (RefTypes != NULL)
92   Цикл — for( FConfigSectionMap::TConstIterator It(*RefTypes); It; ++It )
94     Объявляет — const FString& RefType = It.Value().GetValue();
95     Вызывает ReferenceClassesOfInterest.Add(RefType, true)
96     Вызывает UE_LOGF(LogEngineUtils, Log, "Adding class of interest: %ls", *RefType)
```

<a id="sym-1326854"></a>

## FContentComparisonHelper::~FContentComparisonHelper

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 101 · function

```
FContentComparisonHelper::~FContentComparisonHelper()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1326855"></a>

## FContentComparisonHelper::CompareClasses

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 105 · function

```
bool FContentComparisonHelper::CompareClasses(const FString & InBaseClassName,int32 InRecursionDepth)
```

AST · строки 105–109

```
107 Объявляет — TArray<FString> EmptyIgnoreList;
108 Возвращает CompareClasses(InBaseClassName, EmptyIgnoreList, InRecursionDepth)
```

<a id="sym-1326856"></a>

## FContentComparisonHelper::CompareClasses

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 111 · function

```
bool FContentComparisonHelper::CompareClasses(const FString & InBaseClassName,const TArray<FString> & InBaseClassesToIgnore,int32 InRecursionDepth)
```

AST · строки 111–287

```
113 Объявляет — TMap<FString,TArray<FContentComparisonAssetInfo> > ClassToAssetsMap;
115 Объявляет — UClass* TheClass = FindFirstObject<UClass>(*InBaseClassName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("FContentComparisonHelper::CompareClasses"));
116 Если (TheClass != NULL)
118   Объявляет — TArray<UClass*> IgnoreBaseClasses;
119   Цикл — for (int32 IgnoreIdx = 0; IgnoreIdx < InBaseClassesToIgnore.Num(); IgnoreIdx++)
121     Объявляет — UClass* IgnoreClass = FindFirstObject<UClass>(*(InBaseClassesToIgnore[IgnoreIdx]), EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("FContentComparisonHelper::CompareClasses"));
122     Если (IgnoreClass != NULL)
124       Вызывает IgnoreBaseClasses.Add(IgnoreClass)
128   Цикл — for( TObjectIterator<UClass> It; It; ++It )
130     Объявляет — UClass* TheAssetClass = *It;
131     Если ((TheAssetClass->IsChildOf(TheClass) == true) && (TheAssetClass->HasAnyClassFlags(CLASS_Abstract) == false))
134       Объявляет — bool bSkipIt = false;
135       Цикл — for (int32 CheckIdx = 0; CheckIdx < IgnoreBaseClasses.Num(); CheckIdx++)
137         Объявляет — UClass* CheckClass = IgnoreBaseClasses[CheckIdx];
138         Если (TheAssetClass->IsChildOf(CheckClass) == true)
142           Записывает в bSkipIt значение true
145       Если (bSkipIt == false)
147         Объявляет — TArray<FContentComparisonAssetInfo>* AssetList = ClassToAssetsMap.Find(TheAssetClass->GetFullName());
148         Если (AssetList == NULL)
150           Объявляет — TArray<FContentComparisonAssetInfo> TempAssetList;
151           Вызывает ClassToAssetsMap.Add(TheAssetClass->GetFullName(), TempAssetList)
152           Записывает в AssetList значение ClassToAssetsMap.Find(TheAssetClass->GetFullName())
154         Вызывает check(AssetList)
157         Объявляет — const int32 MaxRecursionDepth = 6;
158         Записывает в InRecursionDepth значение FMath::Clamp<int32>(InRecursionDepth, 1, MaxRecursionDepth)
159         Объявляет — TMap<UObject*,bool> RecursivelyGatheredReferences;
160         Вызывает RecursiveObjectCollection(TheAssetClass, 0, InRecursionDepth, RecursivelyGatheredReferences)
163         Цикл — for (TMap<UObject*,bool>::TIterator GatheredIt(RecursivelyGatheredReferences); GatheredIt; ++GatheredIt)
165           Объявляет — UObject* Object = GatheredIt.Key();
166           Если (Object)
168             Объявляет — bool bAddIt = true;
169             Если (ReferenceClassesOfInterest.Num() > 0)
171               Объявляет — FString CheckClassName = Object->GetClass()->GetName();
172               Если (ReferenceClassesOfInterest.Find(CheckClassName) == NULL)
174                 Записывает в bAddIt значение false
177             Если (bAddIt == true)
179               Объявляет — int32 NewIndex = AssetList->AddZeroed();
180               Объявляет — FContentComparisonAssetInfo& Info = (*AssetList)[NewIndex];
181               Записывает в Info.AssetName значение Object->GetFullName()
182               Записывает в Info.ResourceSize значение Object->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal)
190 Иначе
192   Вызывает UE_LOGF(LogEngineUtils, Warning, "Failed to find class: %ls", *InBaseClassName)
193   Возвращает false
196 Ветка препроцессора — #if 0
198   Вызывает UE_LOGF(LogEngineUtils, Log, "CompareClasses on %ls", *InBaseClassName)
199   Цикл — for (TMap<FString,TArray<FContentComparisonAssetInfo>>::TIterator It(ClassToAssetsMap); It; ++It)
201     Объявляет — FString ClassName = It.Key();
202     Объявляет — TArray<FContentComparisonAssetInfo>& AssetList = It.Value();
204     Вызывает UE_LOGF(LogEngineUtils, Log, "\t%ls", *ClassName)
205     Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetList.Num(); AssetIdx++)
207       Объявляет — FContentComparisonAssetInfo& Info = AssetList(AssetIdx);
209       Вызывает UE_LOGF(LogEngineUtils, Log, "\t\t%ls,%f", *(Info.AssetName), Info.ResourceSize/1024.0f)
214 Ветка препроцессора — #if ALLOW_DEBUG_FILES
216   Объявляет — FString CurrentTime = FDateTime::Now().ToString();
217   Объявляет — FString Platform(FPlatformProperties::PlatformName());
219   Объявляет — FString BaseCSVName = ( FString("ContentComparison/") + FString::Printf(TEXT("ContentCompare-%s/"), *FEngineVersion::Current().ToString()) + FString::Printf(TEXT("%s"), *InBaseClassName) );
226   Объявляет — FString EditedBaseClassName = InBaseClassName;
227   Объявляет — FString TimeString = *FDateTime::Now().ToString();
228   Объявляет — FString CheckLenName = FString::Printf(TEXT("%s-%s.csv"),*InBaseClassName,*TimeString);
229   Если (CheckLenName.Len() > FPlatformMisc::GetMaxPathLength())
231     Цикл с условием — while (CheckLenName.Len() > FPlatformMisc::GetMaxPathLength())
233       Записывает в EditedBaseClassName значение EditedBaseClassName.Right(EditedBaseClassName.Len() - 1)
234       Записывает в CheckLenName значение FString::Printf(TEXT("%s-%s.csv"),*EditedBaseClassName,*TimeString)
236     Записывает в BaseCSVName значение ( FString("ContentComparison/") + FString::Printf(TEXT("ContentCompare-%s/"), *FEngineVersion::Current().ToString()) + FString::Printf(TEXT("%s"), *EditedBaseClassName) )
243   Объявляет — FDiagnosticTableViewer* AssetTable = new FDiagnosticTableViewer( *FDiagnosticTableViewer::GetUniqueTemporaryFilePath(*BaseCSVName), true);
245   Если ((AssetTable != NULL) && (AssetTable->OutputStreamIsValid() == true))
248     Вызывает AssetTable->AddColumn(TEXT("Class"))
249     Вызывает AssetTable->AddColumn(TEXT("Asset"))
250     Вызывает AssetTable->AddColumn(TEXT("ResourceSize(kB)"))
251     Вызывает AssetTable->CycleRow()
254     Цикл — for (TMap<FString,TArray<FContentComparisonAssetInfo> >::TIterator It(ClassToAssetsMap); It; ++It)
256       Объявляет — FString ClassName = It.Key();
257       Объявляет — TArray<FContentComparisonAssetInfo>& AssetList = It.Value();
259       Вызывает AssetTable->AddColumn(*ClassName)
260       Вызывает AssetTable->CycleRow()
261       Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetList.Num(); AssetIdx++)
263         Объявляет — FContentComparisonAssetInfo& Info = AssetList[AssetIdx];
265         Вызывает AssetTable->AddColumn(TEXT(""))
266         Вызывает AssetTable->AddColumn(*(Info.AssetName))
267         Вызывает AssetTable->AddColumn(TEXT("%f"), Info.ResourceSize/1024.0f)
268         Вызывает AssetTable->CycleRow()
272   Иначе
272     Если (AssetTable != NULL)
275       Вызывает UE_LOGF(LogEngineUtils, Warning, "Failed to open output stream in asset table!")
278   Если (AssetTable != NULL)
281     Вызывает AssetTable->Close()
282     Операция — delete AssetTable
286 Возвращает true
```

<a id="sym-1326857"></a>

## FContentComparisonHelper::RecursiveObjectCollection

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 289 · function

```
void FContentComparisonHelper::RecursiveObjectCollection(UObject * InStartObject,int32 InCurrDepth,int32 InMaxDepth,TMap<UObject *,bool> & OutCollectedReferences)
```

AST · строки 289–313

```
292 Объявляет — TArray<UObject*> LocalCollectedReferences;
293 Объявляет — FReferenceFinder ObjectReferenceCollector( LocalCollectedReferences, NULL, false, true, true, true );
294 Вызывает ObjectReferenceCollector.FindReferences( InStartObject )
296 Если (InCurrDepth < InMaxDepth)
298   Операция — InCurrDepth++
299   Цикл — for (int32 ObjRefIdx = 0; ObjRefIdx < LocalCollectedReferences.Num(); ObjRefIdx++)
301     Объявляет — UObject* InnerObject = LocalCollectedReferences[ObjRefIdx];
302     Если ((InnerObject != NULL) && (InnerObject->IsA(UFunction::StaticClass()) == false) && (InnerObject->IsA(UPackage::StaticClass()) == false) )
307       Вызывает OutCollectedReferences.Add(InnerObject, true)
308       Вызывает RecursiveObjectCollection(InnerObject, InCurrDepth, InMaxDepth, OutCollectedReferences)
311   Операция — InCurrDepth--
```

<a id="sym-1326858"></a>

## EngineUtils::FindOrLoadAssetsByPath

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 316 · function

```
bool EngineUtils::FindOrLoadAssetsByPath(const FString & Path,TArray<UObject * > & OutAssets,EAssetToLoad Type)
```

AST · строки 316–397

```
318 Если ( !FPackageName::IsValidPath(Path))
320   Возвращает false
323 Операция — using FPackageNames = TSet<FName>;
325 Объявляет — auto GetPackageNamesFromPath = [](const FString& InPath, FPackageNames& OutPackageNames) { // There is no filesystem support for packages when using the I/O dispatcher if (FAssetRegistryModule* AssetRegistryModule = FModuleManager::LoadModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"))) { IAssetRegistry& AssetRegistry = AssetRegistryModule->Get(); TArray<FAssetData> Assets; AssetRegistry.GetAssetsByPath(FName(*InPath), Assets, true); for (const FAssetData& Asset : Assets) { // Cull packages containing maps if ((Asset.PackageFlags & PKG_ContainsMap) != PKG_ContainsMap) { OutPackageNames.Emplace(Asset.PackageName); } } } // Convert the package path to a filename with no extension (directory) const FString FilePath = FPackageName::LongPackageNameToFilename(InPath); // Gather the package files in that directory and subdirectories TArray<FString> Filenames; FPackageName::FindPackagesInDirectory(Filenames, FilePath); // Cull out map files for (const FString& Filename : Filenames) { FStringView Extension = FPathViews::GetExtension(Filename, true); if (Extension != FPackageName::GetMapPackageExtension()) { OutPackageNames.Emplace(*FPackageName::FilenameToLongPackageName(Filename)); } } };
363 Объявляет — FPackageNames PackageNames;
364 Вызывает PackageNames.Reserve(16)
365 Вызывает GetPackageNamesFromPath(Path, PackageNames)
366 Объявляет — TCHAR PackageName[FName::StringBufferSize];
368 Перебор — for (const FName& Name : PackageNames)
370   Вызывает Name.ToString(PackageName)
371   Объявляет — UPackage* Package = FindPackage(NULL, PackageName);
373   Если (Package)
375     Вызывает Package->FullyLoad()
377   Иначе
379     Записывает в Package значение LoadPackage(NULL, PackageName, LOAD_None)
382   Если (Package)
384     Вызывает ForEachObjectWithOuter(Package, [Type, &OutAssets](UObject* Object) { const bool bWantedType = ((EAssetToLoad::ATL_Regular == Type) && Object->IsAsset()) || ((EAssetToLoad::ATL_Class == Type) && Object->IsA<UClass>()); if (bWantedType) { OutAssets.Add(Object); } })
396 Возвращает true
```

<a id="sym-1326859"></a>

## EngineUtils::FindOrLoadAssetsByPath::__anoneb76e3bf0102

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 326 · function

```
EngineUtils::FindOrLoadAssetsByPath::__anoneb76e3bf0102(const FString& InPath, FPackageNames& OutPackageNames)
```

Лямбда AST · строки 326–361

```
325 Захват лямбды — []
328 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::LoadModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
330   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule->Get();
332   Объявляет — TArray<FAssetData> Assets;
333   Вызывает AssetRegistry.GetAssetsByPath(FName(*InPath), Assets, true)
335   Перебор — for (const FAssetData& Asset : Assets)
338     Если ((Asset.PackageFlags & PKG_ContainsMap) != PKG_ContainsMap)
340       Вызывает OutPackageNames.Emplace(Asset.PackageName)
346 Объявляет — const FString FilePath = FPackageName::LongPackageNameToFilename(InPath);
349 Объявляет — TArray<FString> Filenames;
350 Вызывает FPackageName::FindPackagesInDirectory(Filenames, FilePath)
353 Перебор — for (const FString& Filename : Filenames)
355   Объявляет — FStringView Extension = FPathViews::GetExtension(Filename, true);
356   Если (Extension != FPackageName::GetMapPackageExtension())
358     Вызывает OutPackageNames.Emplace(*FPackageName::FilenameToLongPackageName(Filename))
```

<a id="sym-1326860"></a>

## EngineUtils::FindOrLoadAssetsByPath::__anoneb76e3bf0202

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 385 · function

```
EngineUtils::FindOrLoadAssetsByPath::__anoneb76e3bf0202(UObject* Object)
```

Лямбда AST · строки 385–393

```
384 Захват лямбды — [Type, &OutAssets]
386 Объявляет — const bool bWantedType = ((EAssetToLoad::ATL_Regular == Type) && Object->IsAsset()) || ((EAssetToLoad::ATL_Class == Type) && Object->IsA<UClass>());
389 Если (bWantedType)
391   Вызывает OutAssets.Add(Object)
```

<a id="sym-1326861"></a>

## GetSubLevelsStatus

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 399 · function

```
TArray<FSubLevelStatus> GetSubLevelsStatus(UWorld * World,bool SortByActorCount)
```

AST · строки 399–547

```
401 Объявляет — TArray<FSubLevelStatus> Result;
402 Объявляет — FWorldContext &Context = GEngine->GetWorldContextFromWorldChecked(World);
404 Вызывает Result.Reserve(World->GetStreamingLevels().Num() + 1)
408 Объявляет — FSubLevelStatus LevelStatus = {};
409 Записывает в LevelStatus.PackageName значение World->GetOutermost()->GetFName()
410 Записывает в LevelStatus.StreamingStatus значение LEVEL_Visible
411 Записывает в LevelStatus.LODIndex значение INDEX_NONE
412 Записывает в LevelStatus.ActorCount значение World->GetActorCount()
414 Если (const IWorldPartitionCell* WorldPartitionCell = World->PersistentLevel->GetWorldPartitionRuntimeCell())
416   Записывает в LevelStatus.LevelLabel значение WorldPartitionCell->GetDebugName()
419 Вызывает Result.Add(LevelStatus)
422 Объявляет — auto SortFunc = [](ULevelStreaming* LevelA, ULevelStreaming* LevelB) { if (!LevelA->GetLoadedLevel()) { return false; } else if (!LevelB->GetLoadedLevel()) { return true; } return LevelA->GetLoadedLevel()->Actors.Num() > LevelB->GetLoadedLevel()->Actors.Num(); };
436 Объявляет — TArray<ULevelStreaming*> SortedStreamingLevels = World->GetStreamingLevels();
438 Если (SortByActorCount)
440   Вызывает Algo::Sort(SortedStreamingLevels, SortFunc)
444 Перебор — for (const ULevelStreaming* LevelStreaming : SortedStreamingLevels)
446   Если ( LevelStreaming && !LevelStreaming->GetWorldAsset().IsNull() && LevelStreaming->GetWorldAsset() != World )
450     Объявляет — FSubLevelStatus LevelStatus = {};
451     Записывает в LevelStatus.PackageName значение LevelStreaming->GetWorldAssetPackageFName()
452     Записывает в LevelStatus.LODIndex значение LevelStreaming->GetLevelLODIndex()
453     Записывает в LevelStatus.StreamingStatus значение LevelStreaming->GetLevelStreamingStatus()
455     Если (LevelStreaming->GetLoadedLevel())
457       Если (const IWorldPartitionCell* WorldPartitionCell = LevelStreaming->GetWorldPartitionCell())
459         Записывает в LevelStatus.LevelLabel значение WorldPartitionCell->GetDebugName()
462       Записывает в LevelStatus.ActorCount значение LevelStreaming->GetLoadedLevel()->Actors.Num()
464       Перебор — for (const AActor* Actor : LevelStreaming->GetLoadedLevel()->Actors)
466         Если (Actor && !Actor->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
468           Объявляет — const UClass* ParentNativeClass = GetParentNativeClass(Actor->GetClass());
469           Объявляет — FName NativeClassName = ParentNativeClass ? ParentNativeClass->GetFName() : NAME_None;
471           Объявляет — FName ActorClassName = Actor->GetClass()->GetFName();
472           Объявляет — FSubLevelActorDetails& ActorDetails = LevelStatus.ActorMapToCount.FindOrAdd(ActorClassName);
473           Операция — ActorDetails.Count++
474           Записывает в ActorDetails.NativeClassName значение NativeClassName
479     Если (SortByActorCount)
481       Вызывает LevelStatus.ActorMapToCount.ValueSort([](const FSubLevelActorDetails& A, const FSubLevelActorDetails& B) { return A.Count > B.Count; })
486     Вызывает Result.Add(LevelStatus)
492 Цикл — for( int32 LevelIndex=0; LevelIndex < Context.LevelsToLoadForPendingMapChange.Num(); LevelIndex++ )
494   Объявляет — const FName LevelName = Context.LevelsToLoadForPendingMapChange[LevelIndex];
496   Объявляет — FSubLevelStatus LevelStatus = {};
497   Записывает в LevelStatus.PackageName значение LevelName
498   Записывает в LevelStatus.StreamingStatus значение LEVEL_Preloading
499   Записывает в LevelStatus.LODIndex значение INDEX_NONE
500   Записывает в LevelStatus.ActorCount значение 0
501   Вызывает Result.Add(LevelStatus)
505 Цикл — for( FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator )
507   Если (APlayerController* PlayerController = Iterator->Get())
509     Если (APawn* PCPawn = PlayerController->GetPawn())
513       Объявляет — FHitResult Hit(1.f);
516       Вызывает PlayerController->GetWorld()->LineTraceSingleByObjectType(Hit, PCPawn->GetActorLocation(), (PCPawn->GetActorLocation() - FVector(0.f, 0.f, 256.f)), FCollisionObjectQueryParams(ECC_WorldStatic), FCollisionQueryParams(SCENE_QUERY_STAT(FindLevel), true, PCPawn))
518       Объявляет — ULevel* LevelPlayerIsIn = nullptr;
520       Если (Hit.HitObjectHandle.IsValid())
522         Записывает в LevelPlayerIsIn значение Hit.HitObjectHandle.GetLevel()
524       Иначе
524         Если (UPrimitiveComponent* HitComponent = Hit.Component.Get())
526           Записывает в LevelPlayerIsIn значение HitComponent->GetComponentLevel()
529       Если (LevelPlayerIsIn)
531         Объявляет — FName LevelName = LevelPlayerIsIn->GetOutermost()->GetFName();
532         Объявляет — FSubLevelStatus* LevelStatusPlayerIn = Result.FindByPredicate([LevelName](const FSubLevelStatus& InLevelStatus) { return InLevelStatus.PackageName == LevelName; });
537         Если (LevelStatusPlayerIn)
539           Записывает в LevelStatusPlayerIn->bPlayerInside значение true
546 Возвращает Result
```

<a id="sym-1326862"></a>

## GetSubLevelsStatus::__anoneb76e3bf0302

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 423 · function

```
GetSubLevelsStatus::__anoneb76e3bf0302(ULevelStreaming* LevelA, ULevelStreaming* LevelB)
```

Лямбда AST · строки 423–434

```
422 Захват лямбды — []
424 Если (!LevelA->GetLoadedLevel())
426   Возвращает false
428 Иначе
428   Если (!LevelB->GetLoadedLevel())
430     Возвращает true
433 Возвращает LevelA->GetLoadedLevel()->Actors.Num() > LevelB->GetLoadedLevel()->Actors.Num()
```

<a id="sym-1326863"></a>

## GetSubLevelsStatus::__anoneb76e3bf0402

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 481 · function

```
GetSubLevelsStatus::__anoneb76e3bf0402(const FSubLevelActorDetails& A, const FSubLevelActorDetails& B)
```

Лямбда AST · строки 481–483

```
481 Захват лямбды — []
482 Возвращает A.Count > B.Count
```

<a id="sym-1326864"></a>

## GetSubLevelsStatus::__anoneb76e3bf0502

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 533 · function

```
GetSubLevelsStatus::__anoneb76e3bf0502(const FSubLevelStatus& InLevelStatus)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [LevelName]
534 Возвращает InLevelStatus.PackageName == LevelName
```

<a id="sym-1326865"></a>

## FConsoleOutputDevice::Serialize

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 552 · function

```
void FConsoleOutputDevice::Serialize(const TCHAR * Text,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 552–580

```
554 Вызывает FStringOutputDevice::Serialize(Text, Verbosity, Category)
555 Вызывает FStringOutputDevice::Serialize(TEXT("\n"), Verbosity, Category)
556 Вызывает GLog->Serialize(Text, Verbosity, Category)
558 Если ( Console != NULL )
560   Объявляет — bool bLogToConsole = true;
562   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("con.MinLogVerbosity"));
564   Если (CVar)
566     Объявляет — int MinVerbosity = CVar->GetValueOnAnyThread(true);
568     Если ((int)Verbosity <= MinVerbosity)
571       Записывает в bLogToConsole значение false
575   Если (bLogToConsole)
577     Вызывает Console->OutputText(Text)
```

<a id="sym-1326866"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 585 · function

```
FStripDataFlags::FStripDataFlags(class FArchive & Ar,uint8 InClassFlags,const FPackageFileVersion & InVersion)
```

AST · строки 585–602

```
587 Вызывает check(InVersion >= VER_UE4_OLDEST_LOADABLE_PACKAGE)
588 Если (Ar.UEVer().IsCompatible(InVersion))
590   Если (Ar.IsCooking())
594     Обновляет GlobalStripFlags операцией |= с Ar.CookingTarget()->HasEditorOnlyData() ? static_cast<uint8>(FStripDataFlags::EStrippedData::None) : static_cast<uint8>(FStripDataFlags::EStrippedData::EditorOnly)
595     Обновляет GlobalStripFlags операцией |= с Ar.CookingTarget()->AllowAudioVisualData() ? static_cast<uint8>(FStripDataFlags::EStrippedData::None) : static_cast<uint8>(FStripDataFlags::EStrippedData::AudioVisual)
596     Обновляет GlobalStripFlags операцией |= с Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::CanCookPackages) ? static_cast<uint8>(FStripDataFlags::EStrippedData::None) : static_cast<uint8>(FStripDataFlags::EStrippedData::NeededForCooking)
597     Записывает в ClassStripFlags значение InClassFlags
599   Операция — Ar << GlobalStripFlags
600   Операция — Ar << ClassStripFlags
```

<a id="sym-1326867"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 604 · function

```
FStripDataFlags::FStripDataFlags(class FArchive & Ar,uint8 InGlobalFlags,uint8 InClassFlags,const FPackageFileVersion & InVersion)
```

AST · строки 604–618

```
606 Вызывает check(InVersion >= VER_UE4_OLDEST_LOADABLE_PACKAGE)
607 Если (Ar.UEVer().IsCompatible(InVersion))
609   Если (Ar.IsCooking())
612     Записывает в GlobalStripFlags значение InGlobalFlags
613     Записывает в ClassStripFlags значение InClassFlags
615   Операция — Ar << GlobalStripFlags
616   Операция — Ar << ClassStripFlags
```

<a id="sym-1326868"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 623 · function

```
FStripDataFlags::FStripDataFlags(FStructuredArchive::FSlot Slot,uint8 InClassFlags,const FPackageFileVersion & InVersion)
```

AST · строки 623–643

```
625 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
626 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
628 Вызывает check(InVersion >= VER_UE4_OLDEST_LOADABLE_PACKAGE)
629 Если (UnderlyingArchive.UEVer().IsCompatible(InVersion))
631   Если (UnderlyingArchive.IsCooking())
635     Обновляет GlobalStripFlags операцией |= с UnderlyingArchive.IsFilterEditorOnly() ? static_cast<uint8>(FStripDataFlags::EStrippedData::EditorOnly) : static_cast<uint8>(FStripDataFlags::EStrippedData::None)
636     Обновляет GlobalStripFlags операцией |= с !UnderlyingArchive.CookingTarget()->AllowAudioVisualData() ? static_cast<uint8>(FStripDataFlags::EStrippedData::AudioVisual) : static_cast<uint8>(FStripDataFlags::EStrippedData::None)
637     Обновляет GlobalStripFlags операцией |= с UnderlyingArchive.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::CanCookPackages) ? static_cast<uint8>(FStripDataFlags::EStrippedData::None) : static_cast<uint8>(FStripDataFlags::EStrippedData::NeededForCooking)
638     Записывает в ClassStripFlags значение InClassFlags
640   Операция — Record << SA_VALUE(TEXT("GlobalStripFlags"), GlobalStripFlags)
641   Операция — Record << SA_VALUE(TEXT("ClassStripFlags"), ClassStripFlags)
```

<a id="sym-1326869"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 645 · function

```
FStripDataFlags::FStripDataFlags(FStructuredArchive::FSlot Slot,uint8 InGlobalFlags,uint8 InClassFlags,const FPackageFileVersion & InVersion)
```

AST · строки 645–662

```
647 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
648 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
650 Вызывает check(InVersion >= VER_UE4_OLDEST_LOADABLE_PACKAGE)
651 Если (UnderlyingArchive.UEVer().IsCompatible(InVersion))
653   Если (UnderlyingArchive.IsCooking())
656     Записывает в GlobalStripFlags значение InGlobalFlags
657     Записывает в ClassStripFlags значение InClassFlags
659   Операция — Record << SA_VALUE(TEXT("GlobalStripFlags"), GlobalStripFlags)
660   Операция — Record << SA_VALUE(TEXT("ClassStripFlags"), ClassStripFlags)
```

<a id="sym-1326870"></a>

## VirtualTextureUtils::CheckAndReportInvalidUsage

Source/Runtime/Engine/Private/EngineUtils.cpp, строка 665 · function

```
void VirtualTextureUtils::CheckAndReportInvalidUsage(const UObject * Owner,const FName & PropertyName,const UTexture * Texture)
```

AST · строки 665–680

```
667 Если (Texture && Texture->VirtualTextureStreaming)
669   Объявляет — FFormatNamedArguments Arguments;
670   Вызывает Arguments.Add(TEXT("TextureName"), FText::FromName(Texture->GetFName()))
671   Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromName(Owner->GetFName()))
672   Вызывает Arguments.Add(TEXT("PropertyName"), FText::FromName(PropertyName))
673   Объявляет — auto Log = FMessageLog("MapCheck");
674   Вызывает Log.Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidVirtualTextureUsage", "{ObjectName} is using a virtual texture ('{TextureName}') on an unsupported property ('{PropertyName}')."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::InvalidVirtualTextureUsage))
678   Вызывает Log.Open()
```

<a id="sym-1326871"></a>

## FEditorContentReferencersArchive::FEditorContentReferencersArchive

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 30 · function

```
FEditorContentReferencersArchive::FEditorContentReferencersArchive(const TArray<UPackage * > & inEditorContentPackages)
```

AST · строки 30–36

```
31 Инициализирует — : EditorContentPackages(inEditorContentPackages)
33 Записывает в ArIsObjectReferenceCollector значение true
34 Вызывает this->SetIsPersistent(true)
35 Записывает в ArIgnoreClassRef значение true
```

<a id="sym-1326872"></a>

## FEditorContentReferencersArchive::operator <<

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 44 · function

```
FArchive & FEditorContentReferencersArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 44–64

```
47 Если ( Object != NULL && !SerializedObjects.Contains(Object) )
49   Вызывает SerializedObjects.Add(Object)
50   Если ( !Object->IsA(UField::StaticClass()) && (Object->NeedsLoadForClient() || Object->NeedsLoadForServer()) )
53     Если (EditorContentPackages.Contains(Object->GetOutermost()) && Object->GetOutermost() != Object )
56       Вызывает ReferencedEditorOnlyObjects.Add(Object)
59     Вызывает Object->Serialize(*this)
63 Возвращает *this
```

<a id="sym-1326873"></a>

## APainCausingVolume::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 81 · function

```
void APainCausingVolume::CheckForErrors()
```

AST · строки 81–94

```
83 Вызывает Super::CheckForErrors()
85 Если ( !DamageType )
87   Объявляет — FFormatNamedArguments Arguments;
88   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
89   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_NoDamageType", "{ActorName} : Causes damage but has no DamageType defined" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::NoDamageType))
```

<a id="sym-1326874"></a>

## ANote::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 96 · function

```
void ANote::CheckForErrors()
```

AST · строки 96–106

```
98 Вызывает Super::CheckForErrors()
100 Если ( Text.Len() > 0 )
102   Вызывает FMessageLog("MapCheck").Info() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create( FText::FromString( Text ) ) )
```

<a id="sym-1326875"></a>

## ABrush::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 108 · function

```
void ABrush::CheckForErrors()
```

AST · строки 108–190

```
110 Вызывает Super::CheckForErrors()
112 Если ( !BrushComponent )
114   Объявляет — FFormatNamedArguments Arguments;
115   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
116   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_BrushComponentNull", "{ActorName} : Brush has NULL BrushComponent property - please delete" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::BrushComponentNull))
121 Иначе
124   Если ( Brush && !FActorEditorUtils::IsABuilderBrush(this) && !IsBrushShape() )
126     Если ( Brush->Polys )
129       Если ( Brush->Polys->Element.Num() == 0 )
131         Объявляет — FFormatNamedArguments Arguments;
132         Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
133         Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_BrushZeroPolygons", "{ActorName} : Brush has zero polygons - please delete" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::BrushZeroPolygons))
140       Цикл — for( int32 x = 0 ; x < Brush->Polys->Element.Num() ; ++x )
142         Объявляет — FPoly* Poly = &(Brush->Polys->Element[x]);
143         Объявляет — bool Coplanar = 1;
145         Цикл — for(int32 VertexIndex = 0;VertexIndex < Poly->Vertices.Num();VertexIndex++)
147           Если (FMath::Abs(FPlane((FVector)Poly->Vertices[0], (FVector)Poly->Normal).PlaneDot((FVector)Poly->Vertices[VertexIndex])) > UE_THRESH_POINT_ON_PLANE)
149             Объявляет — FFormatNamedArguments Arguments;
150             Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
151             Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_NonCoPlanarPolys", "{ActorName} : Brush has non-coplanar polygons" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::NonCoPlanarPolys))
155             Записывает в Coplanar значение 0
156             Выходит из ближайшего цикла или switch — break;
160         Если (!Coplanar)
162           Выходит из ближайшего цикла или switch — break;
166     Иначе
169       Объявляет — FFormatNamedArguments Arguments;
170       Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
171       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_BrushNullPolygons", "{ActorName} : Brush has a NULL polygon reference - please delete" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::BrushZeroPolygons))
179     Если (Brush->Bounds.BoxExtent.Z < UE_SMALL_NUMBER || Brush->Bounds.BoxExtent.Y < UE_SMALL_NUMBER || Brush->Bounds.BoxExtent.X < UE_SMALL_NUMBER)
181       Объявляет — FFormatNamedArguments Arguments;
182       Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
183       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_PlanarBrush", "{ActorName} : Brush is planar" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::PlanarBrush))
```

<a id="sym-1326876"></a>

## AVolume::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 196 · function

```
void AVolume::CheckForErrors()
```

AST · строки 196–223

```
198 Вызывает Super::CheckForErrors()
202 Если (ShouldCheckCollisionComponentForErrors())
204   Если (GetRootComponent() == NULL)
206     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_VolumeActorCollisionComponentNULL", "Volume actor has NULL collision component - please delete"))) ->AddToken(FMapErrorToken::Create(FMapErrors::VolumeActorCollisionComponentNULL))
211   Иначе
213     Если (GetRootComponent()->Bounds.SphereRadius <= UE_SMALL_NUMBER)
215       Объявляет — FFormatNamedArguments Arguments;
216       Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
217       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_VolumeActorZeroRadius", "Volume actor has a collision component with 0 radius - please delete")))
```

<a id="sym-1326877"></a>

## ALight::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 226 · function

```
void ALight::CheckForErrors()
```

AST · строки 226–238

```
228 Вызывает Super::CheckForErrors()
229 Если ( !LightComponent )
231   Объявляет — FFormatNamedArguments Arguments;
232   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
233   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LightComponentNull", "Light actor has NULL LightComponent property - please delete!"))) ->AddToken(FMapErrorToken::Create(FMapErrors::LightComponentNull))
```

<a id="sym-1326878"></a>

## ALevelStreamingVolume::CheckForErrors

Source/Runtime/Engine/Private/ErrorChecking.cpp, строка 240 · function

```
void ALevelStreamingVolume::CheckForErrors()
```

AST · строки 240–275

```
242 Вызывает Super::CheckForErrors()
245 Если ( GetLevel() != GetWorld()->PersistentLevel )
247   Объявляет — FFormatNamedArguments Arguments;
248   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
249   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_LevelStreamingVolume", "{ActorName} : LevelStreamingVolume is not in the persistent level - please delete" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::LevelStreamingVolume))
256 Объявляет — bool bHasAssociatedLevels = false;
257 Перебор — for (ULevelStreaming* LevelStreaming : GetWorld()->GetStreamingLevels())
259   Если (LevelStreaming && LevelStreaming->EditorStreamingVolumes.Contains(this))
261     Записывает в bHasAssociatedLevels значение true
262     Выходит из ближайшего цикла или switch — break;
266 Если ( !bHasAssociatedLevels )
268   Объявляет — FFormatNamedArguments Arguments;
269   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
270   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_NoLevelsAssociatedWithStreamingVolume", "{ActorName} : No levels are associated with streaming volume." ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::NoLevelsAssociated))
```

<a id="sym-1326879"></a>

## UE_DEFINE_ERROR_MODULE

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 5 · prototype

```
UE_DEFINE_ERROR_MODULE(StreamableManager)
```

[Одноимённые определения макроса](macros.md#macro-1932)

<a id="sym-1326880"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 7 · prototype

```
UE_DEFINE_ERROR(StreamableManager,PackageLoadFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326881"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 8 · prototype

```
UE_DEFINE_ERROR(StreamableManager,PackageLoadCanceled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326882"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 9 · prototype

```
UE_DEFINE_ERROR(StreamableManager,DownloadError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326883"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 10 · prototype

```
UE_DEFINE_ERROR(StreamableManager,PackageNameInvalid)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326884"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 11 · prototype

```
UE_DEFINE_ERROR(StreamableManager,IoStoreNotFound)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326885"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 12 · prototype

```
UE_DEFINE_ERROR(StreamableManager,SyncLoadIncomplete)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326886"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 13 · prototype

```
UE_DEFINE_ERROR(StreamableManager,AsyncLoadFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326887"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 14 · prototype

```
UE_DEFINE_ERROR(StreamableManager,AsyncLoadCancelled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326888"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 15 · prototype

```
UE_DEFINE_ERROR(StreamableManager,AsyncLoadUnknownError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326889"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 16 · prototype

```
UE_DEFINE_ERROR(StreamableManager,UnknownError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326890"></a>

## UE_DEFINE_ERROR

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 17 · prototype

```
UE_DEFINE_ERROR(StreamableManager,AsyncLoadNotInstalled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1326891"></a>

## UE_DEFINE_ERROR_CONTEXT

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 19 · prototype

```
UE_DEFINE_ERROR_CONTEXT(StreamableManager,AdditionalContext)
```

[Одноимённые определения макроса](macros.md#macro-1931)

<a id="sym-1326892"></a>

## StreamableManager::GetStreamableError

Source/Runtime/Engine/Private/Experimental/StreamableManagerError.cpp, строка 25 · function

```
UE::UnifiedError::FError StreamableManager::GetStreamableError(EAsyncLoadingResult::Type Result)
```

AST · строки 25–42

```
27 Выбор ветви — switch (Result)
29   Ветка EAsyncLoadingResult::Failed
30   Ветка EAsyncLoadingResult::FailedMissing
31   Ветка EAsyncLoadingResult::FailedLinker
34     Возвращает ::StreamableManager::AsyncLoadFailed()
35   Ветка EAsyncLoadingResult::FailedNotInstalled
36     Возвращает ::StreamableManager::AsyncLoadNotInstalled()
37   Ветка EAsyncLoadingResult::Canceled
38     Возвращает ::StreamableManager::AsyncLoadCancelled()
41 Возвращает ::StreamableManager::AsyncLoadUnknownError((int32)Result)
```

<a id="sym-1326893"></a>

## FExternalActorAssetDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/ExternalActorAssetDependencyGatherer.cpp, строка 11 · function

```
void FExternalActorAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

AST · строки 11–32

```
13 Если (ULevel::GetIsLevelUsingExternalActorsFromAsset(Context.GetAssetData()))
15   Объявляет — const FString ExternalActorsPath = ULevel::GetExternalActorsPath(Context.GetAssetData().PackageName.ToString());
16   Вызывает Context.GetOutDependencyDirectories().Add(ExternalActorsPath)
18   Объявляет — FARFilter Filter;
19   Записывает в Filter.bRecursivePaths значение true
20   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
21   Вызывает Filter.PackagePaths.Add(*ExternalActorsPath)
23   Объявляет — TArray<FAssetData> FilteredAssets;
24   Вызывает Context.GetAssetRegistryState().GetAssets(Context.CompileFilter(Filter), {}, FilteredAssets, true)
26   Перебор — for (const FAssetData& FilteredAsset : FilteredAssets)
28     Вызывает Context.GetOutDependencies().Emplace(IAssetDependencyGatherer::FGathereredDependency{ FilteredAsset.PackageName, UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build })
```

<a id="sym-1326894"></a>

## FExternalActorAssetDependencyGatherer::FExternalActorAssetDependencyGatherer

Source/Runtime/Engine/Private/ExternalActorAssetDependencyGatherer.h, строка 15 · prototype

```
FExternalActorAssetDependencyGatherer::FExternalActorAssetDependencyGatherer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1326895"></a>

## FExternalActorAssetDependencyGatherer::~FExternalActorAssetDependencyGatherer

Source/Runtime/Engine/Private/ExternalActorAssetDependencyGatherer.h, строка 16 · prototype

```
FExternalActorAssetDependencyGatherer::~FExternalActorAssetDependencyGatherer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1326896"></a>

## FExternalActorAssetDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/ExternalActorAssetDependencyGatherer.h, строка 18 · prototype

```
void FExternalActorAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326893)

<a id="sym-1326897"></a>

## FExternalAssetDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/ExternalAssetDependencyGatherer.cpp, строка 10 · function

```
void FExternalAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

AST · строки 10–27

```
12 Объявляет — const FString ExternalObjectsPath = FExternalPackageHelper::GetExternalObjectsPath(Context.GetAssetData().PackageName.ToString());
13 Вызывает Context.GetOutDependencyDirectories().Add(ExternalObjectsPath)
15 Объявляет — FARFilter Filter;
16 Записывает в Filter.bRecursivePaths значение true
17 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
18 Вызывает Filter.PackagePaths.Add(*ExternalObjectsPath)
20 Объявляет — TArray<FAssetData> FilteredAssets;
21 Вызывает Context.GetAssetRegistryState().GetAssets(Context.CompileFilter(Filter), {}, FilteredAssets, true)
23 Перебор — for (const FAssetData& FilteredAsset : FilteredAssets)
25   Вызывает Context.GetOutDependencies().Emplace(IAssetDependencyGatherer::FGathereredDependency{ FilteredAsset.PackageName, UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build })
```

<a id="sym-1326898"></a>

## FExternalObjectAndActorDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Private/ExternalObjectAndActorDependencyGatherer.cpp, строка 10 · function

```
void FExternalObjectAndActorDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Params) const
```

AST · строки 10–30

```
12 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExternalObjectAndActorDependencyGatherer::GatherDependencies)
14 Если (ExternalPathsProvider)
16   Объявляет — IExternalAssetPathsProvider::FUpdateCacheContext UpdateContext{Params.GetAssetRegistryState(), Params.GetCachedPathTree(), Params.GetCompileFilterFunc() };
17   Вызывает ExternalPathsProvider->UpdateCache(UpdateContext)
20 Объявляет — FARFilter Filter = GetQueryFilter(Params.GetAssetData().PackageName, &Params.GetOutDependencyDirectories());
22 Объявляет — TArray<FAssetData> FilteredAssets;
23 Вызывает Params.GetAssetRegistryState().GetAssets(Params.CompileFilter(Filter), {}, FilteredAssets, true)
25 Вызывает Params.GetOutDependencies().Reserve(FilteredAssets.Num())
26 Перебор — for (const FAssetData& FilteredAsset : FilteredAssets)
28   Вызывает Params.GetOutDependencies().Emplace(IAssetDependencyGatherer::FGathereredDependency{ FilteredAsset.PackageName, UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build })
```

<a id="sym-1326899"></a>

## FExternalObjectAndActorDependencyGatherer::GetQueryFilter

Source/Runtime/Engine/Private/ExternalObjectAndActorDependencyGatherer.cpp, строка 32 · function

```
FARFilter FExternalObjectAndActorDependencyGatherer::GetQueryFilter(FName PackageName,TArray<FString> * OutQueryDirectories)
```

AST · строки 32–64

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExternalObjectAndActorDependencyGatherer::GetQueryFilter)
36 Объявляет — const FString ExternalActorsPath = ULevel::GetExternalActorsPath(PackageName.ToString());
37 Объявляет — const FString ExternalObjectPath = FExternalPackageHelper::GetExternalObjectsPath(PackageName.ToString());
38 Если (OutQueryDirectories)
40   Вызывает OutQueryDirectories->Add(ExternalActorsPath)
41   Вызывает OutQueryDirectories->Add(ExternalObjectPath)
44 Объявляет — FARFilter Filter;
45 Записывает в Filter.bRecursivePaths значение true
46 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
47 Вызывает Filter.PackagePaths.Add(FName(ExternalActorsPath))
48 Вызывает Filter.PackagePaths.Add(FName(ExternalObjectPath))
50 Если (ExternalPathsProvider && IsRunningCookCommandlet())
52   Объявляет — TArray<FName> ExternalPaths = ExternalPathsProvider->GetPathsForPackage(PackageName);
53   Перебор — for (FName ExternalPath : ExternalPaths)
55     Вызывает Filter.PackagePaths.Add(ExternalPath)
56     Если (OutQueryDirectories)
58       Вызывает OutQueryDirectories->Add(ExternalPath.ToString())
63 Возвращает Filter
```

<a id="sym-1326900"></a>

## FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider

Source/Runtime/Engine/Private/ExternalObjectAndActorDependencyGatherer.cpp, строка 66 · function

```
void FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider(IExternalAssetPathsProvider * InProvider)
```

AST · строки 66–72

```
69 Вызывает check(!InProvider || !ExternalPathsProvider)
71 Записывает в ExternalPathsProvider значение InProvider
```

<a id="sym-1326901"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Source/Runtime/Engine/Private/ExternalObjectAndActorDependencyGatherer.cpp, строка 76 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FExternalObjectAndActorDependencyGatherer,UWorld)
```

[Одноимённые определения макроса](macros.md#macro-1716)

<a id="sym-1326902"></a>

## FExternalPackageHelper::GetDefaultExternalPackageFlags

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 16 · function

```
EPackageFlags FExternalPackageHelper::GetDefaultExternalPackageFlags()
```

AST · строки 16–19

```
18 Возвращает (PKG_EditorOnly | PKG_ContainsMapData | PKG_NewlyCreated)
```

<a id="sym-1326903"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 21 · function

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext(const UObject * SourceObject,ERenameFlags Flags)
```

Границы Ctags · строки 21–31

```
23 Если (GIsEditor && ((Flags & REN_Test) == 0))
25   Вызывает check(SourceObject)
26   Объявляет — const UPackage* Package = SourceObject->GetPackage();
27   Вызывает check(Package)
28   Записывает в SourcePackage значение Package
29   Записывает в OldObject значение SourceObject
```

<a id="sym-1326904"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 33 · function

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext()
```

Границы Ctags с фрагментами · строки 33–56

```
35 Если (GIsEditor && OldObject && (OldObject->GetPackage() != SourcePackage))
38   Объявляет — const TArray<UPackage*>& ExternalObjectPackages = OldObject->GetPackage()->GetExternalPackages();
39   Перебор — for (const UPackage* ExternalPackage : ExternalObjectPackages)
41     Объявляет — TArray<UObject*> DependantObjects;
42     Вызывает ForEachObjectWithPackage(ExternalPackage, [&DependantObjects](UObject* Object) { check(Object) DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None)
49     Перебор — for (UObject* Object : DependantObjects)
51       Вызывает FExternalPackageHelper::SetPackagingMode(Object, nullptr, false)
52       Вызывает FExternalPackageHelper::SetPackagingMode(Object, OldObject, true)
```

<a id="sym-1326905"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext::__anon0b345dc70102

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 43 · function

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext::__anon0b345dc70102(UObject* Object)
```

Лямбда AST с фрагментами · строки 43–47

```
42 Захват лямбды — [&DependantObjects]
44 Вызывает check(Object)
45 Вызывает DependantObjects.Add(Object)
46 Возвращает true
```

<a id="sym-1326906"></a>

## FExternalPackageHelper::DuplicateExternalPackages

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 58 · function

```
void FExternalPackageHelper::DuplicateExternalPackages(const UObject * InObject,FObjectDuplicationParameters & InDuplicationParameters,EActorPackagingScheme ActorPackagingScheme)
```

AST · строки 58–102

```
60 Если (InDuplicationParameters.DuplicateMode != EDuplicateMode::PIE && InDuplicationParameters.bAssignExternalPackages)
62   Объявляет — const UPackage* SourcePackage = InObject->GetPackage();
63   Объявляет — const FString SourcePackageName = SourcePackage->GetName();
64   Объявляет — const FString SourcePackageExternalActorsPath = ULevel::GetExternalActorsPath(SourcePackageName);
65   Объявляет — const FString SourcePackageExternalObjectsPath = GetExternalObjectsPath(SourcePackageName);
66   Объявляет — UPackage* DestinationPackage = InDuplicationParameters.DestOuter->GetPackage();
68   Объявляет — FString ReplaceFrom = FPaths::GetBaseFilename(*SourcePackage->GetName());
69   Записывает в ReplaceFrom значение FString::Printf(TEXT("%s.%s:"), *ReplaceFrom, *ReplaceFrom)
71   Объявляет — FString ReplaceTo = FPaths::GetBaseFilename(*DestinationPackage->GetName());
72   Записывает в ReplaceTo значение FString::Printf(TEXT("%s.%s:"), *ReplaceTo, *ReplaceTo)
74   Вызывает ForEachObjectWithOuter(InObject, [&ReplaceFrom, &ReplaceTo, &InDuplicationParameters, SourcePackage, DestinationPackage, ActorPackagingScheme](const UObject* Object) { if (UPackage* Package = Object ? Object->GetExternalPackage() : nullptr) { const FString PackageName = Package->GetName(); FString SplitPackageRoot; FString SplitPackagePath; FString SplitPackageName; if (FPackageName::SplitLongPackageName(PackageName, SplitPackageRoot, SplitPackagePath, SplitPackageName)) { if (SplitPackagePath.StartsWith(FPackagePath::GetExternalActorsFolderName()) || SplitPackagePath.StartsWith(FPackagePath::GetExternalObjectsFolderName())) { FString Path = Object->GetPathName(); if (DestinationPackage != SourcePackage) { Path = Path.Replace(*ReplaceFrom, *ReplaceTo); } UPackage* DupPackage = Object->IsA<AActor>() ? ULevel::CreateActorPackage(DestinationPackage, ActorPackagingScheme, Path, Object) : FExternalPackageHelper::CreateExternalPackage(DestinationPackage, Path); DupPackage->MarkAsFullyLoaded(); DupPackage->MarkPackageDirty(); InDuplicationParameters.DuplicationSeed.Add(Package, DupPackage); } } } }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1326907"></a>

## FExternalPackageHelper::DuplicateExternalPackages::__anon0b345dc70202

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 75 · function

```
FExternalPackageHelper::DuplicateExternalPackages::__anon0b345dc70202(const UObject* Object)
```

Лямбда AST · строки 75–100

```
74 Захват лямбды — [&ReplaceFrom, &ReplaceTo, &InDuplicationParameters, SourcePackage, DestinationPackage, ActorPackagingScheme]
76 Если (UPackage* Package = Object ? Object->GetExternalPackage() : nullptr)
78   Объявляет — const FString PackageName = Package->GetName();
80   Объявляет — FString SplitPackageRoot;
81   Объявляет — FString SplitPackagePath;
82   Объявляет — FString SplitPackageName;
83   Если (FPackageName::SplitLongPackageName(PackageName, SplitPackageRoot, SplitPackagePath, SplitPackageName))
85     Если (SplitPackagePath.StartsWith(FPackagePath::GetExternalActorsFolderName()) || SplitPackagePath.StartsWith(FPackagePath::GetExternalObjectsFolderName()))
87       Объявляет — FString Path = Object->GetPathName();
88       Если (DestinationPackage != SourcePackage)
90         Записывает в Path значение Path.Replace(*ReplaceFrom, *ReplaceTo)
92       Объявляет — UPackage* DupPackage = Object->IsA<AActor>() ? ULevel::CreateActorPackage(DestinationPackage, ActorPackagingScheme, Path, Object) : FExternalPackageHelper::CreateExternalPackage(DestinationPackage, Path);
93       Вызывает DupPackage->MarkAsFullyLoaded()
94       Вызывает DupPackage->MarkPackageDirty()
96       Вызывает InDuplicationParameters.DuplicationSeed.Add(Package, DupPackage)
```

<a id="sym-1326908"></a>

## FExternalPackageHelper::CreateExternalPackage

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 104 · function

```
UPackage * FExternalPackageHelper::CreateExternalPackage(const UObject * InObjectOuter,const FString & InObjectPath,EPackageFlags InFlags,const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 104–112

```
106 Объявляет — const UPackage* OutermostPackage = InObjectOuter->IsA<UPackage>() ? CastChecked<UPackage>(InObjectOuter) : InObjectOuter->GetOutermostObject()->GetPackage();
107 Объявляет — const FString RootPath = InExternalDataLayerAsset ? FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(InExternalDataLayerAsset, OutermostPackage->GetName()) : OutermostPackage->GetName();
108 Объявляет — const FString ExternalObjectPackageName = FExternalPackageHelper::GetExternalPackageName(RootPath, InObjectPath);
109 Объявляет — UPackage* Package = CreatePackage(*ExternalObjectPackageName);
110 Вызывает Package->SetPackageFlags(InFlags)
111 Возвращает Package
```

<a id="sym-1326909"></a>

## FExternalPackageHelper::SetPackagingMode

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 114 · function

```
void FExternalPackageHelper::SetPackagingMode(UObject * InObject,const UObject * InObjectOuter,bool bInIsPackageExternal,bool bInShouldDirty,EPackageFlags InExternalPackageFlags)
```

AST · строки 114–143

```
116 Если (bInIsPackageExternal == InObject->IsPackageExternal())
118   Завершает вызов без значения
122 Вызывает InObject->Modify(bInShouldDirty)
124 Если (bInIsPackageExternal)
126   Объявляет — const IDataLayerInstanceProvider* DataLayerInstanceProvider = InObject->GetImplementingOuter<IDataLayerInstanceProvider>();
127   Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = DataLayerInstanceProvider ? DataLayerInstanceProvider->GetRootExternalDataLayerAsset() : nullptr;
128   Объявляет — UPackage* NewObjectPackage = FExternalPackageHelper::CreateExternalPackage(InObjectOuter, InObject->GetPathName(), InExternalPackageFlags, ExternalDataLayerAsset);
129   Вызывает InObject->SetExternalPackage(NewObjectPackage)
131 Иначе
133   Объявляет — UPackage* ObjectPackage = InObject->GetExternalPackage();
135   Вызывает ResetLinkerExports(ObjectPackage)
136   Вызывает InObject->SetExternalPackage(nullptr)
139 Вызывает OnObjectPackagingModeChanged.Broadcast(InObject, bInIsPackageExternal)
142 Вызывает InObject->MarkPackageDirty()
```

<a id="sym-1326910"></a>

## FExternalPackageHelper::GetExternalObjectsPath

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 145 · function

```
FString FExternalPackageHelper::GetExternalObjectsPath(const FString & InOuterPackageName,const FString & InPackageShortName)
```

AST · строки 145–178

```
148 Объявляет — FString ExternalObjectsPath;
150 Объявляет — auto TrySplitLongPackageName = [&InPackageShortName](const FString& InOuterPackageName, FString& OutExternalObjectsPath) { FString MountPoint, PackagePath, ShortName; if (FPackageName::SplitLongPackageName(InOuterPackageName, MountPoint, PackagePath, ShortName)) { OutExternalObjectsPath = FString::Printf(TEXT("%s%s/%s%s"), *MountPoint, FPackagePath::GetExternalObjectsFolderName(), *PackagePath, InPackageShortName.IsEmpty() ? *ShortName : *InPackageShortName); return true; } return false; };
163 Если (InOuterPackageName.StartsWith(TEXT("/Temp")))
165   Объявляет — FString BaseOuterPackageName = InOuterPackageName.Mid(5);
166   Если (TrySplitLongPackageName(BaseOuterPackageName, ExternalObjectsPath))
168     Возвращает ExternalObjectsPath
172 Если (TrySplitLongPackageName(InOuterPackageName, ExternalObjectsPath))
174   Возвращает ExternalObjectsPath
177 Возвращает FString()
```

<a id="sym-1326911"></a>

## FExternalPackageHelper::GetExternalObjectsPath::__anon0b345dc70302

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 151 · function

```
FExternalPackageHelper::GetExternalObjectsPath::__anon0b345dc70302(const FString& InOuterPackageName, FString& OutExternalObjectsPath)
```

Лямбда AST · строки 151–159

```
150 Захват лямбды — [&InPackageShortName]
152 Объявляет — FString MountPoint, PackagePath, ShortName;
153 Если (FPackageName::SplitLongPackageName(InOuterPackageName, MountPoint, PackagePath, ShortName))
155   Записывает в OutExternalObjectsPath значение FString::Printf(TEXT("%s%s/%s%s"), *MountPoint, FPackagePath::GetExternalObjectsFolderName(), *PackagePath, InPackageShortName.IsEmpty() ? *ShortName : *InPackageShortName)
156   Возвращает true
158 Возвращает false
```

<a id="sym-1326912"></a>

## FExternalPackageHelper::GetExternalObjectsPath

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 180 · function

```
FString FExternalPackageHelper::GetExternalObjectsPath(UPackage * InPackage,const FString & InPackageShortName,bool bTryUsingPackageLoadedPath)
```

AST · строки 180–190

```
182 Вызывает check(InPackage)
183 Если (bTryUsingPackageLoadedPath && !InPackage->GetLoadedPath().IsEmpty())
185   Возвращает FExternalPackageHelper::GetExternalObjectsPath(InPackage->GetLoadedPath().GetPackageName())
189 Возвращает FExternalPackageHelper::GetExternalObjectsPath(InPackage->GetName(), InPackageShortName)
```

<a id="sym-1326913"></a>

## FExternalPackageHelper::GetExternalPackageName

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 192 · function

```
FString FExternalPackageHelper::GetExternalPackageName(const FString & InOuterPackageName,const FString & InObjectPath)
```

AST · строки 192–217

```
195 Объявляет — FString ObjectPath = InObjectPath.ToLower();
197 Объявляет — FArchiveMD5 ArMD5;
198 Операция — ArMD5 << ObjectPath
200 Объявляет — FGuid PackageGuid = ArMD5.GetGuidFromHash();
201 Вызывает check(PackageGuid.IsValid())
203 Объявляет — FString GuidBase36 = PackageGuid.ToString(EGuidFormats::Base36Encoded);
204 Вызывает check(GuidBase36.Len())
206 Объявляет — FString BaseDir = FExternalPackageHelper::GetExternalObjectsPath(InOuterPackageName);
208 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ObjectPackageName;
209 Вызывает ObjectPackageName.Append(BaseDir)
210 Вызывает ObjectPackageName.Append(TEXT("/"))
211 Вызывает ObjectPackageName.Append(*GuidBase36, 1)
212 Вызывает ObjectPackageName.Append(TEXT("/"))
213 Вызывает ObjectPackageName.Append(*GuidBase36 + 1, 2)
214 Вызывает ObjectPackageName.Append(TEXT("/"))
215 Вызывает ObjectPackageName.Append(*GuidBase36 + 3)
216 Возвращает ObjectPackageName.ToString()
```

<a id="sym-1326914"></a>

## FExternalPackageHelper::GetExternalObjectPackageInstanceName

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 219 · function

```
FString FExternalPackageHelper::GetExternalObjectPackageInstanceName(const FString & OuterPackageName,const FString & ObjectPackageName)
```

Возвращает результат FLinkerInstancingContext::GetInstancedPackageName с аргументами OuterPackageName, ObjectPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FLinkerInstancingContext::GetInstancedPackageName(OuterPackageName, ObjectPackageName)
```

<a id="sym-1326915"></a>

## FExternalPackageHelper::GetExternalSaveableObjects

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 224 · function

```
void FExternalPackageHelper::GetExternalSaveableObjects(UObject * InOuter,TArray<UObject * > & OutObjects,EGetExternalSaveableObjectsFlags InFlags)
```

AST · строки 224–242

```
227 Объявляет — TSet<UPackage*> ExternalObjectPackages;
228 Вызывает ExternalObjectPackages.Append(InOuter->GetPackage()->GetExternalPackages())
231 Перебор — for (UPackage* ExternalPackage : ExternalObjectPackages)
233   Объявляет — const bool bPassesDirtyCheck = !EnumHasAnyFlags(InFlags, EGetExternalSaveableObjectsFlags::CheckDirty) || ExternalPackage->IsDirty();
234   Если (bPassesDirtyCheck && FPackageName::IsValidLongPackageName(ExternalPackage->GetName()))
236     Если (UObject* Asset = ExternalPackage->FindAssetInPackage())
238       Вызывает OutObjects.Add(Asset)
```

<a id="sym-1326916"></a>

## FExternalPackageHelper::GetObjectsExternalPackageFilePath

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 244 · function

```
TArray<FString> FExternalPackageHelper::GetObjectsExternalPackageFilePath(const TArray<const UObject * > & InObjects)
```

AST · строки 244–259

```
246 Объявляет — TArray<FString> PackageFilePaths;
247 Перебор — for (const UObject* Object : InObjects)
249   Если (Object && Object->IsPackageExternal())
251     Объявляет — const FString LocalFullPath(Object->GetExternalPackage()->GetLoadedPath().GetLocalFullPath());
252     Если (!LocalFullPath.IsEmpty())
254       Вызывает PackageFilePaths.Add(FPaths::ConvertRelativePathToFull(LocalFullPath))
258 Возвращает PackageFilePaths
```

<a id="sym-1326917"></a>

## FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 261 · function

```
void FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard(const TArray<const UObject * > & InObjects)
```

AST · строки 261–274

```
263 Объявляет — TArray<FString> PackageFilePaths = GetObjectsExternalPackageFilePath(InObjects);
264 Если (!PackageFilePaths.IsEmpty())
266   Перебор — for (FString& PackageFilePath : PackageFilePaths)
268     Вызывает FPaths::MakePlatformFilename(PackageFilePath)
270   Объявляет — FString Result = FString::Join(PackageFilePaths, LINE_TERMINATOR);
271   Вызывает check(Result.Len())
272   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Result)
```

<a id="sym-1326918"></a>

## FExternalPackageHelper::GetSortedAssets

Source/Runtime/Engine/Private/ExternalPackageHelper.cpp, строка 276 · function

```
void FExternalPackageHelper::GetSortedAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssets)
```

AST · строки 276–281

```
278 Вызывает OutAssets.Reset()
279 Вызывает IAssetRegistry::GetChecked().GetAssets(Filter, OutAssets)
280 Вызывает OutAssets.Sort()
```

<a id="sym-1326919"></a>

## FExternalTextureRegistry::Get

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 14 · function

```
FExternalTextureRegistry & FExternalTextureRegistry::Get()
```

Границы Ctags · строки 14–24

```
16 Вызывает check(IsInParallelRenderingThread())
18 Если (Singleton == nullptr)
20   Записывает в Singleton значение new FExternalTextureRegistry()
23 Возвращает *Singleton
```

<a id="sym-1326920"></a>

## FExternalTextureRegistry::RegisterExternalTexture

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 27 · function

```
void FExternalTextureRegistry::RegisterExternalTexture(const FGuid & InGuid,FTextureRHIRef & InTextureRHI,FSamplerStateRHIRef & InSamplerStateRHI,const FLinearColor & InCoordinateScaleRotation,const FLinearColor & InCoordinateOffset)
```

AST · строки 27–37

```
29 Вызывает check(IsInRenderingThread())
30 Объявляет — FScopeLock Lock(&CriticalSection);
31 Вызывает TextureEntries.Add(InGuid, FExternalTextureEntry(InTextureRHI, InSamplerStateRHI, InCoordinateScaleRotation, InCoordinateOffset))
33 Перебор — for (const FMaterialRenderProxy* MaterialRenderProxy : ReferencingMaterialRenderProxies)
35   Вызывает const_cast<FMaterialRenderProxy*>(MaterialRenderProxy)->CacheUniformExpressions(FRHICommandListImmediate::Get(), false)
```

<a id="sym-1326921"></a>

## FExternalTextureRegistry::UnregisterExternalTexture

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 40 · function

```
void FExternalTextureRegistry::UnregisterExternalTexture(const FGuid & InGuid)
```

AST · строки 40–50

```
42 Вызывает check(IsInRenderingThread())
43 Объявляет — FScopeLock Lock(&CriticalSection);
44 Вызывает TextureEntries.Remove(InGuid)
46 Перебор — for (const FMaterialRenderProxy* MaterialRenderProxy : ReferencingMaterialRenderProxies)
48   Вызывает const_cast<FMaterialRenderProxy*>(MaterialRenderProxy)->CacheUniformExpressions(FRHICommandListImmediate::Get(), false)
```

<a id="sym-1326922"></a>

## FExternalTextureRegistry::RemoveMaterialRenderProxyReference

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 53 · function

```
void FExternalTextureRegistry::RemoveMaterialRenderProxyReference(const FMaterialRenderProxy * MaterialRenderProxy)
```

AST · строки 53–57

```
55 Объявляет — FScopeLock Lock(&CriticalSection);
56 Вызывает ReferencingMaterialRenderProxies.Remove(MaterialRenderProxy)
```

<a id="sym-1326923"></a>

## FExternalTextureRegistry::GetExternalTexture

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 60 · function

```
bool FExternalTextureRegistry::GetExternalTexture(const FMaterialRenderProxy * MaterialRenderProxy,const FGuid & InGuid,FTextureRHIRef & OutTextureRHI,FSamplerStateRHIRef & OutSamplerStateRHI)
```

AST · строки 60–105

```
62 Ветка препроцессора — #if EXTERNALTEXTURE_TRACE_REGISTRY
63   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("GetExternalTexture: Guid = %s"), *InGuid.ToString())
65 Объявляет — FScopeLock Lock(&CriticalSection);
67 Если ((MaterialRenderProxy != nullptr) && MaterialRenderProxy->IsMarkedForGarbageCollection())
69   Вызывает UE_LOGF(LogMaterial, Fatal, "FMaterialRenderProxy was already marked for garbage collection")
73 Если ((MaterialRenderProxy != nullptr) && MaterialRenderProxy->IsInitialized())
75   Вызывает ReferencingMaterialRenderProxies.Add(MaterialRenderProxy)
81 Если (!InGuid.IsValid())
83   Возвращает false
86 Объявляет — FExternalTextureEntry* Entry = TextureEntries.Find(InGuid);
88 Если (Entry == nullptr)
90   Ветка препроцессора — #if EXTERNALTEXTURE_TRACE_REGISTRY
91     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("GetExternalTexture: NOT FOUND!"))
94   Возвращает false
97 Ветка препроцессора — #if EXTERNALTEXTURE_TRACE_REGISTRY
98   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("GetExternalTexture: Found"))
101 Записывает в OutTextureRHI значение Entry->TextureRHI
102 Записывает в OutSamplerStateRHI значение Entry->SamplerStateRHI
104 Возвращает true
```

<a id="sym-1326924"></a>

## FExternalTextureRegistry::GetExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 108 · function

```
bool FExternalTextureRegistry::GetExternalTextureCoordinateScaleRotation(const FGuid & InGuid,FLinearColor & OutCoordinateScaleRotation)
```

AST · строки 108–122

```
110 Объявляет — FScopeLock Lock(&CriticalSection);
112 Объявляет — FExternalTextureEntry* Entry = TextureEntries.Find(InGuid);
114 Если (Entry == nullptr)
116   Возвращает false
119 Записывает в OutCoordinateScaleRotation значение Entry->CoordinateScaleRotation
121 Возвращает true
```

<a id="sym-1326925"></a>

## FExternalTextureRegistry::GetExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/ExternalTexture.cpp, строка 125 · function

```
bool FExternalTextureRegistry::GetExternalTextureCoordinateOffset(const FGuid & InGuid,FLinearColor & OutCoordinateOffset)
```

AST · строки 125–139

```
127 Объявляет — FScopeLock Lock(&CriticalSection);
129 Объявляет — FExternalTextureEntry* Entry = TextureEntries.Find(InGuid);
131 Если (Entry == nullptr)
133   Возвращает false
136 Записывает в OutCoordinateOffset значение Entry->CoordinateOffset
138 Возвращает true
```

<a id="sym-1326926"></a>

## UE::FieldNotification::Private::SetPropertyValueAndBroadcast

Source/Runtime/Engine/Private/FieldNotification/FieldNotificationLibrary.cpp, строка 17 · function

```
bool UE::FieldNotification::Private::SetPropertyValueAndBroadcast(void * SourceValuePtr,void * TargetValuePtr,FProperty * TargetProperty,UObject * Self,UObject * NetOwner,bool bHasLocalRepNotify,bool bShouldFlushDormancyOnSet,bool bIsNetProperty,TArrayView<FFieldNotificationId> FieldIds,const UObject * ActiveObject,FFrame & StackFrame)
```

AST · строки 17–104

```
21 Объявляет — TScriptInterface<INotifyFieldValueChanged> NotifyFieldSelf = Self;
22 Если (NotifyFieldSelf.GetObject() == nullptr || NotifyFieldSelf.GetInterface() == nullptr || TargetProperty == nullptr)
24   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingInputProperty", "Failed to resolve the input parameter for SetPropertyValueAndBroadcast.") );
28   Вызывает FBlueprintCoreDelegates::ThrowScriptException(ActiveObject, StackFrame, ExceptionInfo)
29   Возвращает false
32 Вызывает check(SourceValuePtr)
33 Вызывает check(TargetValuePtr)
34 Вызывает check(Self)
42 Объявляет — bool bResult = !TargetProperty->Identical(TargetValuePtr, SourceValuePtr);
43 Если (bResult)
46   Если (bShouldFlushDormancyOnSet)
49     Если (AActor* ReplicationOwner = Cast<AActor>(NetOwner))
51       Вызывает ReplicationOwner->FlushNetDormancy()
56   Вызывает TargetProperty->SetValue_InContainer(Self, SourceValuePtr)
58   Объявляет — bool bCallBroadcastFieldValueChanged = true;
59   Если (bIsNetProperty)
62     Если (TargetProperty->RepIndex != INDEX_NONE)
64       Вызывает UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex(Self, TargetProperty->RepIndex, TargetProperty->GetFName())
68     Если (bHasLocalRepNotify && !TargetProperty->RepNotifyFunc.IsNone())
70       Если (UFunction* Function = Self->GetClass()->FindFunctionByName(TargetProperty->RepNotifyFunc))
72         Если (Function->NumParms == 0 && Function->GetReturnProperty() == nullptr)
74           Вызывает Self->ProcessEvent(Function, nullptr)
75           Записывает в bCallBroadcastFieldValueChanged значение false
82   Если (bCallBroadcastFieldValueChanged)
84     Перебор — for (FFieldNotificationId FieldNotificationId : FieldIds)
86       Объявляет — UE::FieldNotification::FFieldId FieldId = NotifyFieldSelf->GetFieldNotificationDescriptor().GetField(Self->GetClass(), FieldNotificationId.GetFieldName());
87       Если (ensureMsgf(FieldId.IsValid(), TEXT("BroadcastFieldValueChanged: Field '%s' could not be resolved in the FieldNotificationDescriptor for class '%s' (object: '%s') " "while setting TargetProperty '%s'. " "This usually means the field was removed or renamed after the Blueprint node was compiled. " "Re-open and recompile the Blueprint that calls this node, or verify the field still exists on the class."), *FieldNotificationId.GetFieldName().ToString(), *Self->GetClass()->GetPathName(), *Self->GetName(), *TargetProperty->GetPathName()))
97         Вызывает NotifyFieldSelf->BroadcastFieldValueChanged(FieldId)
103 Возвращает bResult
```

<a id="sym-1326927"></a>

## UFieldNotificationLibrary::BroadcastFieldValueChanged

Source/Runtime/Engine/Private/FieldNotification/FieldNotificationLibrary.cpp, строка 107 · function

```
void UFieldNotificationLibrary::BroadcastFieldValueChanged(UObject * Object,FFieldNotificationId InFieldNotificationId)
```

AST · строки 107–118

```
109 Объявляет — TScriptInterface<INotifyFieldValueChanged> NotifyFieldSelf = Object;
110 Если (NotifyFieldSelf.GetObject() != nullptr && NotifyFieldSelf.GetInterface() != nullptr && InFieldNotificationId.IsValid())
112   Объявляет — const UE::FieldNotification::FFieldId FieldId = NotifyFieldSelf->GetFieldNotificationDescriptor().GetField(Object->GetClass(), InFieldNotificationId.GetFieldName());
113   Если (FieldId.IsValid())
115     Вызывает NotifyFieldSelf->BroadcastFieldValueChanged(FieldId)
```

<a id="sym-1326928"></a>

## UFieldNotificationLibrary::BroadcastFieldsValueChanged

Source/Runtime/Engine/Private/FieldNotification/FieldNotificationLibrary.cpp, строка 120 · function

```
void UFieldNotificationLibrary::BroadcastFieldsValueChanged(UObject * Object,TArray<FFieldNotificationId> InFieldNotificationIds)
```

AST · строки 120–137

```
122 Объявляет — TScriptInterface<INotifyFieldValueChanged> NotifyFieldSelf = Object;
123 Если (NotifyFieldSelf.GetObject() != nullptr && NotifyFieldSelf.GetInterface() != nullptr)
125   Перебор — for (FFieldNotificationId FieldNotificationId : InFieldNotificationIds)
127     Если (FieldNotificationId.IsValid())
129       Объявляет — const UE::FieldNotification::FFieldId FieldId = NotifyFieldSelf->GetFieldNotificationDescriptor().GetField(Object->GetClass(), FieldNotificationId.GetFieldName());
130       Если (FieldId.IsValid())
132         Вызывает NotifyFieldSelf->BroadcastFieldValueChanged(FieldId)
```

<a id="sym-1326929"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/FieldNotification/FieldNotificationLibrary.cpp, строка 139 · function

```
DEFINE_FUNCTION(UFieldNotificationLibrary::execSetPropertyValueAndBroadcast)
```

AST с фрагментами · строки 139–204

```
141 Вызывает P_GET_UBOOL(NewValueByRef)
144 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
145 Объявляет — FProperty* TargetProperty = Stack.MostRecentProperty;
146 Объявляет — void* TargetValuePtr = Stack.MostRecentPropertyAddress;
149 Объявляет — void* SourceValuePtr = nullptr;
150 Если (NewValueByRef)
153   Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
154   Записывает в SourceValuePtr значение Stack.MostRecentPropertyAddress
156 Иначе
156   Если (TargetProperty)
162     Записывает в SourceValuePtr значение FMemory_Alloca_Aligned(TargetProperty->GetSize(), TargetProperty->GetMinAlignment())
163     Вызывает TargetProperty->InitializeValue(SourceValuePtr)
164     Вызывает Stack.Step(Stack.Object, SourceValuePtr)
166   Иначе
169     Записывает в Stack.bArrayContextFailed значение true
170     Завершает вызов без значения
173 Вызывает P_GET_OBJECT(UObject, Self)
174 Вызывает P_GET_OBJECT(UObject, NetOwner)
175 Вызывает P_GET_UBOOL(bHasLocalRepNotify)
176 Вызывает P_GET_UBOOL(bShouldFlushDormancyOnSet)
177 Вызывает P_GET_UBOOL(bIsNetProperty)
179 Операция — P_FINISH
181 Записывает в *(bool*)RESULT_PARAM значение false
182 Если (Self == nullptr || SourceValuePtr == nullptr)
184   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingInputProperty", "Failed to resolve the input parameter for SetPropertyValueAndBroadcast.") );
188   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
190 Иначе
190   Если (TargetValuePtr)
192     Объявляет — P_NATIVE_BEGIN FFieldNotificationId FieldNotify = FFieldNotificationId(TargetProperty->GetFName());
194     Объявляет — bool bResult = UE::FieldNotification::Private::SetPropertyValueAndBroadcast(SourceValuePtr, TargetValuePtr, TargetProperty, Self , NetOwner, bHasLocalRepNotify, bShouldFlushDormancyOnSet, bIsNetProperty, TArrayView<FFieldNotificationId>(&FieldNotify, 1), P_THIS, Stack);
196     Записывает в *(bool*)RESULT_PARAM значение bResult
197     Операция — P_NATIVE_END
200 Если (!NewValueByRef && SourceValuePtr)
202   Вызывает TargetProperty->DestroyValue(SourceValuePtr)
```

<a id="sym-1326930"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/FieldNotification/FieldNotificationLibrary.cpp, строка 206 · function

```
DEFINE_FUNCTION(UFieldNotificationLibrary::execSetPropertyValueAndBroadcastFields)
```

AST с фрагментами · строки 206–267

```
208 Вызывает P_GET_UBOOL(NewValueByRef)
210 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
211 Объявляет — FProperty* TargetProperty = Stack.MostRecentProperty;
212 Объявляет — void* TargetValuePtr = Stack.MostRecentPropertyAddress;
214 Объявляет — void* SourceValuePtr = nullptr;
215 Если (NewValueByRef)
217   Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
218   Записывает в SourceValuePtr значение Stack.MostRecentPropertyAddress
220 Иначе
220   Если (TargetProperty)
223     Записывает в SourceValuePtr значение FMemory_Alloca_Aligned(TargetProperty->GetSize(), TargetProperty->GetMinAlignment())
224     Вызывает TargetProperty->InitializeValue(SourceValuePtr)
225     Вызывает Stack.Step(Stack.Object, SourceValuePtr)
227   Иначе
230     Записывает в Stack.bArrayContextFailed значение true
231     Завершает вызов без значения
234 Вызывает P_GET_OBJECT(UObject, Self)
235 Вызывает P_GET_OBJECT(UObject, NetOwner)
236 Вызывает P_GET_UBOOL(bHasLocalRepNotify)
237 Вызывает P_GET_UBOOL(bShouldFlushDormancyOnSet)
238 Вызывает P_GET_UBOOL(bIsNetProperty)
239 Вызывает P_GET_TARRAY(FFieldNotificationId, FieldNotifies)
241 Операция — P_FINISH
243 Записывает в *(bool*)RESULT_PARAM значение false
244 Если (Self == nullptr || SourceValuePtr == nullptr)
246   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingInputProperty", "Failed to resolve the input parameter for SetPropertyValueAndBroadcast.") );
250   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
253 Иначе
253   Если (SourceValuePtr && TargetValuePtr)
255     Объявляет — P_NATIVE_BEGIN FieldNotifies.AddUnique(FFieldNotificationId(TargetProperty->GetFName()));
257     Объявляет — bool bResult = UE::FieldNotification::Private::SetPropertyValueAndBroadcast(SourceValuePtr, TargetValuePtr, TargetProperty, Self , NetOwner, bHasLocalRepNotify, bShouldFlushDormancyOnSet, bIsNetProperty, FieldNotifies, P_THIS, Stack);
259     Записывает в *(bool*)RESULT_PARAM значение bResult
260     Операция — P_NATIVE_END
263 Если (!NewValueByRef && SourceValuePtr)
265   Вызывает TargetProperty->DestroyValue(SourceValuePtr)
```

<a id="sym-1326931"></a>

## UFloatingPawnMovement::UFloatingPawnMovement

Source/Runtime/Engine/Private/FloatingPawnMovement.cpp, строка 11 · function

```
UFloatingPawnMovement::UFloatingPawnMovement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в MaxSpeed значение 1200.f
15 Записывает в Acceleration значение 4000.f
16 Записывает в Deceleration значение 8000.f
17 Записывает в TurningBoost значение 8.0f
18 Записывает в bPositionCorrected значение false
20 Вызывает ResetMoveState()
```

<a id="sym-1326932"></a>

## UFloatingPawnMovement::TickComponent

Source/Runtime/Engine/Private/FloatingPawnMovement.cpp, строка 23 · function

```
void UFloatingPawnMovement::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 23–85

```
25 Если (ShouldSkipUpdate(DeltaTime))
27   Завершает вызов без значения
30 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
32 Если (!PawnOwner || !UpdatedComponent)
34   Завершает вызов без значения
37 Объявляет — const AController* Controller = PawnOwner->GetController();
38 Если (Controller && Controller->IsLocalController())
41   Если (Controller->IsLocalPlayerController() == true || Controller->IsFollowingAPath() == false || NavMovementProperties.bUseAccelerationForPaths)
43     Вызывает ApplyControlInputToVelocity(DeltaTime)
47   Иначе
47     Если (IsExceedingMaxSpeed(MaxSpeed) == true)
49       Записывает в Velocity значение Velocity.GetUnsafeNormal() * MaxSpeed
52   Вызывает LimitWorldBounds()
53   Записывает в bPositionCorrected значение false
56   Объявляет — FVector Delta = Velocity * DeltaTime;
58   Если (!Delta.IsNearlyZero(1e-6f))
60     Объявляет — const FVector OldLocation = UpdatedComponent->GetComponentLocation();
61     Объявляет — const FQuat Rotation = UpdatedComponent->GetComponentQuat();
63     Объявляет — FHitResult Hit(1.f);
64     Вызывает SafeMoveUpdatedComponent(Delta, Rotation, true, Hit)
66     Если (Hit.IsValidBlockingHit())
68       Вызывает HandleImpact(Hit, DeltaTime, Delta)
70       Вызывает SlideAlongSurface(Delta, 1.f-Hit.Time, Hit.Normal, Hit, true)
75     Если (!bPositionCorrected)
77       Объявляет — const FVector NewLocation = UpdatedComponent->GetComponentLocation();
78       Записывает в Velocity значение ((NewLocation - OldLocation) / DeltaTime)
83   Вызывает UpdateComponentVelocity()
```

<a id="sym-1326933"></a>

## UFloatingPawnMovement::LimitWorldBounds

Source/Runtime/Engine/Private/FloatingPawnMovement.cpp, строка 87 · function

```
bool UFloatingPawnMovement::LimitWorldBounds()
```

AST · строки 87–103

```
89 Объявляет — AWorldSettings* WorldSettings = PawnOwner ? PawnOwner->GetWorldSettings() : NULL;
90 Если (!WorldSettings || !WorldSettings->AreWorldBoundsChecksEnabled() || !UpdatedComponent)
92   Возвращает false
95 Объявляет — const FVector CurrentLocation = UpdatedComponent->GetComponentLocation();
96 Если ( CurrentLocation.Z < WorldSettings->KillZ )
98   Записывает в Velocity.Z значение FMath::Min<FVector::FReal>(GetMaxSpeed(), WorldSettings->KillZ - CurrentLocation.Z + 2.0f)
99   Возвращает true
102 Возвращает false
```

<a id="sym-1326934"></a>

## UFloatingPawnMovement::ApplyControlInputToVelocity

Source/Runtime/Engine/Private/FloatingPawnMovement.cpp, строка 105 · function

```
void UFloatingPawnMovement::ApplyControlInputToVelocity(float DeltaTime)
```

AST · строки 105–146

```
107 Объявляет — const FVector ControlAcceleration = GetPendingInputVector().GetClampedToMaxSize(1.f);
109 Объявляет — const float AnalogInputModifier = (ControlAcceleration.SizeSquared() > 0.f ? ControlAcceleration.Size() : 0.f);
110 Объявляет — const float MaxPawnSpeed = GetMaxSpeed() * AnalogInputModifier;
111 Объявляет — const bool bExceedingMaxSpeed = IsExceedingMaxSpeed(MaxPawnSpeed);
113 Если (AnalogInputModifier > 0.f && !bExceedingMaxSpeed)
116   Если (Velocity.SizeSquared() > 0.f)
119     Объявляет — const float TimeScale = FMath::Clamp(DeltaTime * TurningBoost, 0.f, 1.f);
120     Записывает в Velocity значение Velocity + (ControlAcceleration * Velocity.Size() - Velocity) * TimeScale
123 Иначе
126   Если (Velocity.SizeSquared() > 0.f)
128     Объявляет — const FVector OldVelocity = Velocity;
129     Объявляет — const float VelSize = FMath::Max(Velocity.Size() - FMath::Abs(Deceleration) * DeltaTime, 0.f);
130     Записывает в Velocity значение Velocity.GetSafeNormal() * VelSize
133     Если (bExceedingMaxSpeed && Velocity.SizeSquared() < FMath::Square(MaxPawnSpeed))
135       Записывает в Velocity значение OldVelocity.GetSafeNormal() * MaxPawnSpeed
141 Объявляет — const float NewMaxSpeed = (IsExceedingMaxSpeed(MaxPawnSpeed)) ? Velocity.Size() : MaxPawnSpeed;
142 Обновляет Velocity операцией += с ControlAcceleration * FMath::Abs(Acceleration) * DeltaTime
143 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxSpeed)
145 Вызывает ConsumeInputVector()
```

<a id="sym-1326935"></a>

## UFloatingPawnMovement::ResolvePenetrationImpl

Source/Runtime/Engine/Private/FloatingPawnMovement.cpp, строка 148 · function

```
bool UFloatingPawnMovement::ResolvePenetrationImpl(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotationQuat)
```

AST · строки 148–152

```
150 Обновляет bPositionCorrected операцией |= с Super::ResolvePenetrationImpl(Adjustment, Hit, NewRotationQuat)
151 Возвращает bPositionCorrected
```

<a id="sym-1326936"></a>

## FFolder::GetInvalidFolder

Source/Runtime/Engine/Private/Folder.cpp, строка 17 · function

```
const FFolder & FFolder::GetInvalidFolder()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FFolder InvalidFolder;
20 Возвращает InvalidFolder
```

<a id="sym-1326937"></a>

## FFolder::GetInvalidRootObject

Source/Runtime/Engine/Private/Folder.cpp, строка 23 · function

```
const FFolder::FRootObject & FFolder::GetInvalidRootObject()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FRootObject InvalidRootObject;
26 Возвращает InvalidRootObject
```

<a id="sym-1326938"></a>

## FFolder::IsRootObjectPersistentLevel

Source/Runtime/Engine/Private/Folder.cpp, строка 29 · function

```
bool FFolder::IsRootObjectPersistentLevel(const FRootObject & Key)
```

AST · строки 29–33

```
31 Объявляет — ULevel* Level = GetRootObjectAssociatedLevel(Key);
32 Возвращает Level && Level->IsPersistentLevel()
```

<a id="sym-1326939"></a>

## FFolder::GetOptionalFolderRootObject

Source/Runtime/Engine/Private/Folder.cpp, строка 35 · function

```
TOptional<FFolder::FRootObject> FFolder::GetOptionalFolderRootObject(const ULevel * InLevel)
```

AST · строки 35–50

```
37 Объявляет — TOptional<FFolder::FRootObject> Result;
38 Если (ensure(InLevel))
40   Если (InLevel->IsPersistentLevel())
42     Записывает в Result значение FFolder::FRootObject(InLevel)
44   Иначе
44     Если (ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(InLevel))
46       Записывает в Result значение LevelStreaming->GetFolderRootObject()
49 Возвращает Result
```

<a id="sym-1326940"></a>

## FFolder::GetRootObjectAssociatedLevel

Source/Runtime/Engine/Private/Folder.cpp, строка 52 · function

```
ULevel * FFolder::GetRootObjectAssociatedLevel(const FRootObject & Key)
```

AST · строки 52–73

```
54 Если (const UObject* RootObjectPtr = FFolder::GetRootObjectPtr(Key))
56   Если (const UWorld* WorldPtr = Cast<UWorld>(RootObjectPtr))
58     Возвращает WorldPtr->PersistentLevel
60   Иначе
60     Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(RootObjectPtr))
62       Возвращает LevelInstance->GetLoadedLevel()
64     Иначе
64       Если (const ULevel* Level = Cast<ULevel>(RootObjectPtr))
66         Если (UWorld* OuterWorld = Level->GetTypedOuter<UWorld>())
68           Возвращает OuterWorld->PersistentLevel
72 Возвращает nullptr
```

<a id="sym-1326941"></a>

## FFolder::GetWorldRootFolder

Source/Runtime/Engine/Private/Folder.cpp, строка 75 · function

```
FFolder FFolder::GetWorldRootFolder(UWorld * InWorld)
```

AST · строки 75–82

```
77 Если (InWorld)
79   Возвращает FFolder::GetOptionalFolderRootObject(InWorld->PersistentLevel).Get(FFolder::GetInvalidRootObject())
81 Возвращает FFolder::GetInvalidFolder()
```

<a id="sym-1326942"></a>

## FFolder::GetFolderPathsAndCommonRootObject

Source/Runtime/Engine/Private/Folder.cpp, строка 84 · function

```
bool FFolder::GetFolderPathsAndCommonRootObject(const TArray<FFolder> & InFolders,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject)
```

AST · строки 84–106

```
86 Вызывает OutFolders.Reset()
88 Объявляет — TOptional<FFolder::FRootObject> CommonRootObject;
89 Перебор — for (const FFolder& Folder : InFolders)
91   Вызывает OutFolders.Add(Folder.GetPath())
92   Если (!CommonRootObject.IsSet())
94     Записывает в CommonRootObject значение Folder.GetRootObject()
96   Иначе
96     Если (CommonRootObject.GetValue() != Folder.GetRootObject())
98       Вызывает OutFolders.Reset()
99       Вызывает CommonRootObject.Reset()
100       Выходит из ближайшего цикла или switch — break;
102 Операция — ;
104 Записывает в OutCommonRootObject значение CommonRootObject.Get(FFolder::GetInvalidRootObject())
105 Возвращает CommonRootObject.IsSet()
```

<a id="sym-1326943"></a>

## FFolder::GetPath

Source/Runtime/Engine/Private/Folder.cpp, строка 112 · function

```
const FName FFolder::GetPath() const
```

AST · строки 112–128

```
114 Объявляет — UActorFolder* ActorFolder = nullptr;
115 Если (!bPathInitialized)
117   Вызывает check(Path.IsNone())
118   Вызывает check(ActorFolderGuid.IsValid())
119   Записывает в ActorFolder значение GetActorFolder()
120   Если (ActorFolder)
123     Записывает в Path значение ActorFolder->GetPath()
125   Записывает в bPathInitialized значение true
127 Возвращает Path
```

<a id="sym-1326944"></a>

## FFolder::GetParent

Source/Runtime/Engine/Private/Folder.cpp, строка 130 · function

```
FFolder FFolder::GetParent() const
```

AST · строки 130–140

```
132 Если (UActorFolder* ActorFolder = GetActorFolder())
134   Объявляет — UActorFolder* ParentActorFolder = ActorFolder->GetParent();
135   Возвращает ParentActorFolder ? ParentActorFolder->GetFolder() : FFolder(GetRootObject())
138 Объявляет — const FName ParentPath(*FPaths::GetPath(Path.ToString()));
139 Возвращает FFolder(RootObject, ParentPath)
```

<a id="sym-1326945"></a>

## FFolder::GetActorFolder

Source/Runtime/Engine/Private/Folder.cpp, строка 142 · function

```
UActorFolder * FFolder::GetActorFolder() const
```

AST · строки 142–161

```
144 Объявляет — ULevel* Level = GetRootObjectAssociatedLevel();
145 Если (Level && Level->IsUsingActorFolders())
147   Объявляет — UActorFolder* ActorFolder = Level->GetActorFolder(ActorFolderGuid, /*bSkipDeleted*/ false);
148   Если (ActorFolder)
150     Возвращает ActorFolder
152   Записывает в ActorFolder значение Level->GetActorFolder(Path)
153   Если (ActorFolder)
156     Записывает в ActorFolderGuid значение ActorFolder->GetGuid()
157     Возвращает ActorFolder
160 Возвращает nullptr
```

<a id="sym-1326946"></a>

## UFontImportOptions::UFontImportOptions

Source/Runtime/Engine/Private/Font.cpp, строка 18 · function

```
UFontImportOptions::UFontImportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1326947"></a>

## UFont::UFont

Source/Runtime/Engine/Private/Font.cpp, строка 23 · function

```
UFont::UFont(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–28

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в ScalingFactor значение 1.0f
27 Записывает в LegacyFontSize значение 9
```

<a id="sym-1326948"></a>

## UFont::BeginDestroy

Source/Runtime/Engine/Private/Font.cpp, строка 30 · function

```
void UFont::BeginDestroy()
```

AST · строки 30–44

```
32 Если (FontCacheType == EFontCacheType::Runtime && FSlateApplication::IsInitialized())
34   Объявляет — FSlateRenderer* SlateRenderer = FSlateApplication::Get().GetRenderer();
35   Если (SlateRenderer)
37     Объявляет — TSharedRef<FSlateFontCache> FontCache = SlateRenderer->GetFontCache();
38     Вызывает FontCache->FlushCompositeFont(GetInternalCompositeFont())
39     Вызывает FontCache->FlushObject(this)
43 Вызывает Super::BeginDestroy()
```

<a id="sym-1326949"></a>

## UFont::Serialize

Source/Runtime/Engine/Private/Font.cpp, строка 46 · function

```
void UFont::Serialize(FArchive & Ar)
```

AST · строки 46–50

```
48 Вызывает Super::Serialize( Ar )
49 Операция — Ar << CharRemap
```

<a id="sym-1326950"></a>

## UFont::PostLoad

Source/Runtime/Engine/Private/Font.cpp, строка 52 · function

```
void UFont::PostLoad()
```

AST · строки 52–137

```
54 Вызывает Super::PostLoad()
57 Вызывает CacheCharacterCountAndMaxCharHeight()
59 Ветка препроцессора — #if WITH_EDITOR
60   Цикл — for( int32 TextureIndex = 0 ; TextureIndex < Textures.Num() ; ++TextureIndex )
62     Объявляет — UTexture2D* Texture = Textures[TextureIndex];
63     Если ( Texture )
65       Вызывает Texture->SetFlags(RF_Public)
69       Объявляет — bool bTextureChanged = false;
70       Если ( Texture->LODGroup != TEXTUREGROUP_UI )
72         Записывает в bTextureChanged значение true
73         Вызывает Texture->PreEditChange(nullptr)
75         Записывает в Texture->LODGroup значение TEXTUREGROUP_UI
79       Если (Texture->CompressionSettings == TC_Displacementmap && !Texture->SRGB)
81         Если ( ! bTextureChanged )
83           Записывает в bTextureChanged значение true
84           Вызывает Texture->PreEditChange(nullptr)
87         Записывает в Texture->CompressionSettings значение TC_DistanceFieldFont
90       Если ( bTextureChanged )
92         Вызывает Texture->PostEditChange()
98 Ветка препроцессора — #if WITH_EDITORONLY_DATA
99   Если (FontCacheType == EFontCacheType::Runtime)
101     Объявляет — auto UpgradeLegacyData = [this](const int32 InTypefaceIndex, const FName InTypefaceName, FFontData& InFontData) { if (!InFontData.HasLegacyData()) { return; } // Need to give these things useful and unique names, as they will be used as the .ufont name when cooking const FString FontFaceObjectDisplayName = FString::Printf(TEXT("%s_%d_%s"), *GetName(), InTypefaceIndex, *InTypefaceName.ToString()); FName FontFaceObjectName = MakeObjectNameFromDisplayLabel(FontFaceObjectDisplayName, NAME_None); if (FindObject<UFontFace>(this, *FontFaceObjectName.ToString())) { FontFaceObjectName = MakeUniqueObjectName(this, UFontFace::StaticClass(), FontFaceObjectName); } InFontData.ConditionalUpgradeFontDataToBulkData(this); InFontData.ConditionalUpgradeBulkDataToFontFace(this, UFontFace::StaticClass(), FontFaceObjectName); };
120     Объявляет — int32 TypefaceIndex = 0;
121     Объявляет — FCompositeFont& MutableInternalCompositeFont = GetMutableInternalCompositeFont();
122     Перебор — for (FTypefaceEntry& TypefaceEntry : MutableInternalCompositeFont.DefaultTypeface.Fonts)
124       Вызывает UpgradeLegacyData(TypefaceIndex, TypefaceEntry.Name, TypefaceEntry.Font)
127     Перебор — for (FCompositeSubFont& SubFont : MutableInternalCompositeFont.SubTypefaces)
129       Операция — ++TypefaceIndex
130       Перебор — for (FTypefaceEntry& TypefaceEntry : SubFont.Typeface.Fonts)
132         Вызывает UpgradeLegacyData(TypefaceIndex, TypefaceEntry.Name, TypefaceEntry.Font)
```

<a id="sym-1326951"></a>

## UFont::PostLoad::__anon3ee9064f0102

Source/Runtime/Engine/Private/Font.cpp, строка 102 · function

```
UFont::PostLoad::__anon3ee9064f0102(const int32 InTypefaceIndex, const FName InTypefaceName, FFontData& InFontData)
```

Лямбда AST · строки 102–118

```
101 Захват лямбды — [this]
103 Если (!InFontData.HasLegacyData())
105   Завершает вызов без значения
109 Объявляет — const FString FontFaceObjectDisplayName = FString::Printf(TEXT("%s_%d_%s"), *GetName(), InTypefaceIndex, *InTypefaceName.ToString());
110 Объявляет — FName FontFaceObjectName = MakeObjectNameFromDisplayLabel(FontFaceObjectDisplayName, NAME_None);
111 Если (FindObject<UFontFace>(this, *FontFaceObjectName.ToString()))
113   Записывает в FontFaceObjectName значение MakeUniqueObjectName(this, UFontFace::StaticClass(), FontFaceObjectName)
116 Вызывает InFontData.ConditionalUpgradeFontDataToBulkData(this)
117 Вызывает InFontData.ConditionalUpgradeBulkDataToFontFace(this, UFontFace::StaticClass(), FontFaceObjectName)
```

<a id="sym-1326952"></a>

## UFont::CacheCharacterCountAndMaxCharHeight

Source/Runtime/Engine/Private/Font.cpp, строка 139 · function

```
void UFont::CacheCharacterCountAndMaxCharHeight()
```

AST · строки 139–155

```
143 Записывает в NumCharacters значение Characters.Num()
146 Вызывает MaxCharHeight.Reset()
147 Объявляет — int32 MaxCharHeightForThisFont = 1;
148 Цикл — for( int32 CurCharNum = 0; CurCharNum < NumCharacters; ++CurCharNum )
150   Записывает в MaxCharHeightForThisFont значение FMath::Max( MaxCharHeightForThisFont, Characters[ CurCharNum ].VSize )
154 Вызывает MaxCharHeight.Add( MaxCharHeightForThisFont )
```

<a id="sym-1326953"></a>

## UFont::RemapChar

Source/Runtime/Engine/Private/Font.cpp, строка 157 · function

```
TCHAR UFont::RemapChar(TCHAR CharCode) const
```

AST · строки 157–189

```
159 Объявляет — const uint16 UCode = CharCast<UCS2CHAR>(CharCode);
160 Если ( IsRemapped )
166   Объявляет — const uint16* FontChar = CharRemap.Find(UCode);
167   Если ( FontChar == NULL )
168     Возвращает NULLCHARACTER
170   Возвращает (TCHAR)*FontChar
176 Если ( UCode >= NumCharacters )
178   Возвращает NULLCHARACTER
183 Если ( !Characters.IsValidIndex(UCode) || (Characters[UCode].VSize == 0 && UCode >= TEXT(' ')) )
185   Возвращает NULLCHARACTER
188 Возвращает CharCode
```

<a id="sym-1326954"></a>

## UFont::GetCharSize

Source/Runtime/Engine/Private/Font.cpp, строка 191 · function

```
void UFont::GetCharSize(TCHAR InCh,float & Width,float & Height) const
```

AST · строки 191–240

```
193 Записывает в Width значение Height = 0.f
195 Выбор ветви — switch(FontCacheType)
197   Ветка EFontCacheType::Offline
199     Объявляет — const int32 Ch = (int32)RemapChar(InCh);
200     Если ( Ch < Characters.Num() )
202       Объявляет — const FFontCharacter& Char = Characters[Ch];
203       Если ( Char.TextureIndex < Textures.Num() && Textures[Char.TextureIndex] != NULL )
205         Записывает в Width значение Char.USize
211         Объявляет — const int32 MultiFontIndex = Ch / NumCharacters;
212         Записывает в Height значение MaxCharHeight[ MultiFontIndex ]
216     Выходит из ближайшего цикла или switch — break;
218   Ветка EFontCacheType::Runtime
220     Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
222     Если (FontCache.IsValid())
224       Объявляет — const float FontScale = 1.0f;
225       Объявляет — const FSlateFontInfo LegacyFontInfo = GetLegacySlateFontInfo();
226       Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList(LegacyFontInfo, FontScale);
227       Объявляет — const FCharacterEntry& Entry = CharacterList.GetCharacter(InCh, LegacyFontInfo.FontFallback);
229       Записывает в Width значение Entry.XAdvance
232       Записывает в Height значение CharacterList.GetMaxHeight()
235     Выходит из ближайшего цикла или switch — break;
237   Ветка default
238     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1326955"></a>

## UFont::GetCharKerning

Source/Runtime/Engine/Private/Font.cpp, строка 242 · function

```
int8 UFont::GetCharKerning(TCHAR First,TCHAR Second) const
```

AST · строки 242–271

```
244 Выбор ветви — switch(FontCacheType)
246   Ветка EFontCacheType::Offline
248     Возвращает static_cast<int8>(Kerning)
251   Ветка EFontCacheType::Runtime
253     Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
255     Если (FontCache.IsValid())
257       Объявляет — const float FontScale = 1.0f;
258       Объявляет — const FSlateFontInfo LegacyFontInfo = GetLegacySlateFontInfo();
259       Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList(LegacyFontInfo, FontScale);
261       Возвращает CharacterList.GetKerning(First, Second, LegacyFontInfo.FontFallback)
264     Выходит из ближайшего цикла или switch — break;
266   Ветка default
267     Выходит из ближайшего цикла или switch — break;
270 Возвращает 0
```

<a id="sym-1326956"></a>

## UFont::GetCharHorizontalOffset

Source/Runtime/Engine/Private/Font.cpp, строка 273 · function

```
int16 UFont::GetCharHorizontalOffset(TCHAR InCh) const
```

AST · строки 273–291

```
275 Если (FontCacheType == EFontCacheType::Runtime)
277   Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
279   Если (FontCache.IsValid())
281     Объявляет — const float FontScale = 1.0f;
282     Объявляет — const FSlateFontInfo LegacyFontInfo = GetLegacySlateFontInfo();
283     Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList(LegacyFontInfo, FontScale);
284     Объявляет — const FCharacterEntry& Entry = CharacterList.GetCharacter(InCh, LegacyFontInfo.FontFallback);
286     Возвращает Entry.HorizontalOffset
290 Возвращает 0
```

<a id="sym-1326957"></a>

## UFont::GetStringSize

Source/Runtime/Engine/Private/Font.cpp, строка 293 · function

```
int32 UFont::GetStringSize(const TCHAR * Text) const
```

AST · строки 293–298

```
295 Объявляет — int32 Width, Height;
296 Вызывает GetStringHeightAndWidth( Text, Height, Width )
297 Возвращает Width
```

<a id="sym-1326958"></a>

## UFont::GetStringHeightSize

Source/Runtime/Engine/Private/Font.cpp, строка 300 · function

```
int32 UFont::GetStringHeightSize(const TCHAR * Text) const
```

AST · строки 300–305

```
302 Объявляет — int32 Width, Height;
303 Вызывает GetStringHeightAndWidth( Text, Height, Width )
304 Возвращает Height
```

<a id="sym-1326959"></a>

## UFont::GetMaxCharHeight

Source/Runtime/Engine/Private/Font.cpp, строка 307 · function

```
float UFont::GetMaxCharHeight() const
```

AST · строки 307–346

```
309 Объявляет — float MaxHeight = 0.0f;
311 Выбор ветви — switch(FontCacheType)
313   Ветка EFontCacheType::Offline
317     Объявляет — int32 MaxCharHeightForAllMultiFonts = 1;
318     Цикл — for( int32 CurMultiFontIndex = 0; CurMultiFontIndex < MaxCharHeight.Num(); ++CurMultiFontIndex )
320       Записывает в MaxCharHeightForAllMultiFonts значение FMath::Max( MaxCharHeightForAllMultiFonts, MaxCharHeight[ CurMultiFontIndex ] )
322     Записывает в MaxHeight значение MaxCharHeightForAllMultiFonts
324     Выходит из ближайшего цикла или switch — break;
326   Ветка EFontCacheType::Runtime
328     Объявляет — TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
330     Если (FontCache.IsValid())
332       Объявляет — const float FontScale = 1.0f;
333       Объявляет — const FSlateFontInfo LegacyFontInfo(this, LegacyFontSize);
334       Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList(LegacyFontInfo, FontScale);
336       Записывает в MaxHeight значение CharacterList.GetMaxHeight()
339     Выходит из ближайшего цикла или switch — break;
341   Ветка default
342     Выходит из ближайшего цикла или switch — break;
345 Возвращает MaxHeight
```

<a id="sym-1326960"></a>

## UFont::GetStringHeightAndWidth

Source/Runtime/Engine/Private/Font.cpp, строка 348 · function

```
void UFont::GetStringHeightAndWidth(const FString & InString,int32 & Height,int32 & Width) const
```

Передаёт управление GetStringHeightAndWidth с аргументами  *InString, Height, Width . Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает GetStringHeightAndWidth( *InString, Height, Width )
```

<a id="sym-1326961"></a>

## UFont::GetStringHeightAndWidth

Source/Runtime/Engine/Private/Font.cpp, строка 353 · function

```
void UFont::GetStringHeightAndWidth(const TCHAR * Text,int32 & Height,int32 & Width) const
```

AST · строки 353–377

```
355 Объявляет — float TotalWidth = 0.0f;
356 Объявляет — float TotalHeight = 0.0f;
357 Объявляет — const TCHAR* PrevChar = nullptr;
358 Цикл с условием — while( *Text )
360   Объявляет — float TmpWidth, TmpHeight;
361   Вызывает GetCharSize( *Text, TmpWidth, TmpHeight )
363   Объявляет — int8 CharKerning = 0;
364   Если (PrevChar)
366     Записывает в CharKerning значение GetCharKerning( *PrevChar, *Text )
369   Обновляет TotalWidth операцией += с TmpWidth + CharKerning
370   Записывает в TotalHeight значение FMath::Max( TotalHeight, TmpHeight )
372   Записывает в PrevChar значение Text++
375 Записывает в Width значение FMath::CeilToInt( TotalWidth )
376 Записывает в Height значение FMath::CeilToInt( TotalHeight )
```

<a id="sym-1326962"></a>

## UFont::GetLegacySlateFontInfo

Source/Runtime/Engine/Private/Font.cpp, строка 379 · function

```
FSlateFontInfo UFont::GetLegacySlateFontInfo() const
```

AST · строки 379–382

```
381 Возвращает FSlateFontInfo(this, static_cast<float>(LegacyFontSize), LegacyFontName)
```

<a id="sym-1326963"></a>

## UFont::GetResourceSizeEx

Source/Runtime/Engine/Private/Font.cpp, строка 384 · function

```
void UFont::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 384–417

```
386 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
391 Если (FontCacheType == EFontCacheType::Runtime && CumulativeResourceSize.GetResourceSizeMode() == EResourceSizeMode::EstimatedTotal)
393   Объявляет — auto GetTypefaceResourceSize = [&CumulativeResourceSize](const FTypeface& Typeface) { for (const FTypefaceEntry& TypefaceEntry : Typeface.Fonts) { const UFontFace* FontFace = Cast<const UFontFace>(TypefaceEntry.Font.GetFontFaceAsset()); if (!FontFace && TypefaceEntry.Font.GetLoadingPolicy() == EFontLoadingPolicy::LazyLoad) { const int64 FileSize = IFileManager::Get().FileSize(*TypefaceEntry.Font.GetFontFilename()); if (FileSize > 0) { CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FileSize); } } } };
410   Объявляет — const FCompositeFont& InternalCompositeFont = GetInternalCompositeFont();
411   Вызывает GetTypefaceResourceSize(InternalCompositeFont.DefaultTypeface)
412   Перебор — for (const FCompositeSubFont& SubTypeface : InternalCompositeFont.SubTypefaces)
414     Вызывает GetTypefaceResourceSize(SubTypeface.Typeface)
```

<a id="sym-1326964"></a>

## UFont::GetResourceSizeEx::__anon3ee9064f0202

Source/Runtime/Engine/Private/Font.cpp, строка 394 · function

```
UFont::GetResourceSizeEx::__anon3ee9064f0202(const FTypeface& Typeface)
```

Лямбда AST · строки 394–407

```
393 Захват лямбды — [&CumulativeResourceSize]
395 Перебор — for (const FTypefaceEntry& TypefaceEntry : Typeface.Fonts)
397   Объявляет — const UFontFace* FontFace = Cast<const UFontFace>(TypefaceEntry.Font.GetFontFaceAsset());
398   Если (!FontFace && TypefaceEntry.Font.GetLoadingPolicy() == EFontLoadingPolicy::LazyLoad)
400     Объявляет — const int64 FileSize = IFileManager::Get().FileSize(*TypefaceEntry.Font.GetFontFilename());
401     Если (FileSize > 0)
403       Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FileSize)
```

<a id="sym-1326965"></a>

## UFont::GetCompositeFont

Source/Runtime/Engine/Private/Font.cpp, строка 419 · function

```
const FCompositeFont * UFont::GetCompositeFont() const
```

AST · строки 419–438

```
421 Если (FontCacheType == EFontCacheType::Runtime)
423   Выбор ветви — switch (RuntimeFontSource)
425     Ветка ERuntimeFontSource::Asset
426       Возвращает &GetInternalCompositeFont()
428     Ветка ERuntimeFontSource::CoreStyleDefault
430       Возвращает &FCoreStyle::GetDefaultFont().Get()
432     Ветка default
433       Выходит из ближайшего цикла или switch — break;
437 Возвращает nullptr
```

<a id="sym-1326966"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/FontFace.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFontFace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1326967"></a>

## UE::Private::FontFace::GetStandaloneFontFaceDirectory

Source/Runtime/Engine/Private/FontFace.cpp, строка 24 · function

```
const FString & UE::Private::FontFace::GetStandaloneFontFaceDirectory()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FString FontFaceDirectory = FPaths::Combine(FPaths::ProjectIntermediateDir(), TEXT("FontFaces"));
27 Возвращает FontFaceDirectory
```

<a id="sym-1326968"></a>

## GetDeviceFontFaceDistanceFieldRasterizationMode

Source/Runtime/Engine/Private/FontFace.cpp, строка 49 · function

```
EFontRasterizationMode GetDeviceFontFaceDistanceFieldRasterizationMode()
```

AST · строки 49–58

```
51 Объявляет — const int64 EnumVal = StaticEnum<EFontRasterizationMode>()->GetValueByNameString(CVarFontFaceDistanceFieldRasterizationMode.GetValueOnAnyThread());
52 Если (EnumVal != INDEX_NONE)
54   Возвращает (EFontRasterizationMode) EnumVal
56 Вызывает UE_LOGF(LogFontFace, Warning, "Unexpected value of CVar UI.SlateSDFText.RasterizationMode - falling back to Bitmap.")
57 Возвращает EFontRasterizationMode::Bitmap
```

<a id="sym-1326969"></a>

## UFontFace::UFontFace

Source/Runtime/Engine/Private/FontFace.cpp, строка 60 · function

```
UFontFace::UFontFace()
```

AST · строки 60–69

```
61 Инициализирует — : AscendOverriddenValue(0) , bIsAscendOverridden(false) , DescendOverriddenValue(0) , bIsDescendOverridden(false) , StrikeBrushHeightPercentage(60) , FontFaceData(FFontFaceData::MakeFontFaceData())
68 Пустое тело функции.
```

<a id="sym-1326970"></a>

## UFontFace::Serialize

Source/Runtime/Engine/Private/FontFace.cpp, строка 71 · function

```
void UFontFace::Serialize(FArchive & Ar)
```

AST · строки 71–135

```
73 Вызывает LLM_SCOPE_BYNAME(TEXT("FontFaceData"))
74 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
75 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
77 Вызывает Super::Serialize(Ar)
79 Объявляет — bool bCooked = Ar.IsCooking();
80 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::AddedCookedBoolFontFaceAssets)
82   Операция — Ar << bCooked
85 Если (Ar.IsLoading())
87   Если (FPlatformProperties::RequiresCookedData() || bCooked)
89     Записывает в SourceFilename значение GetCookedFilename()
92   Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::AddedInlineFontFaceAssets)
94     Ветка препроцессора — #if WITH_EDITORONLY_DATA
96       Вызывает FontFaceData->SetData(MoveTemp(FontFaceData_DEPRECATED))
99   Иначе
101     Объявляет — bool bLoadInlineData = false;
102     Операция — Ar << bLoadInlineData
104     Если (bLoadInlineData)
106       Если (FontFaceData->HasData())
109         Записывает в FontFaceData значение FFontFaceData::MakeFontFaceData()
111       Вызывает FontFaceData->Serialize(Ar)
115   Ветка препроцессора — #if WITH_EDITORONLY_DATA
118     Если (!HasAnyFlags(RF_NeedPostLoad))
120       Вызывает CacheSubFaces()
124 Иначе
127   Объявляет — bool bSaveInlineData = LoadingPolicy == EFontLoadingPolicy::Inline || !Ar.IsCooking();
128   Операция — Ar << bSaveInlineData
130   Если (bSaveInlineData)
132     Вызывает FontFaceData->Serialize(Ar)
```

<a id="sym-1326971"></a>

## UFontFace::GetResourceSizeEx

Source/Runtime/Engine/Private/FontFace.cpp, строка 137 · function

```
void UFontFace::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 137–153

```
139 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
141 Объявляет — const bool bCountInlineData = WITH_EDITORONLY_DATA || LoadingPolicy == EFontLoadingPolicy::Inline;
143 Если (bCountInlineData)
145   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FontFaceData->GetData().GetAllocatedSize())
148 Иначе
148   Если (LoadingPolicy == EFontLoadingPolicy::LazyLoad && FSlateApplication::IsInitialized())
150     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FSlateApplication::Get().GetRenderer()->GetFontCache()->GetFontDataAssetResidentMemory(this))
```

<a id="sym-1326972"></a>

## UFontFace::PostLoad

Source/Runtime/Engine/Private/FontFace.cpp, строка 155 · function

```
void UFontFace::PostLoad()
```

AST · строки 155–200

```
157 Вызывает Super::PostLoad()
159 Ветка препроцессора — #if WITH_EDITORONLY_DATA
160   Вызывает CacheSubFaces()
163 Вызывает UpdateDeviceRasterizationSettings()
165 Ветка препроцессора — #if WITH_EDITOR
169   Если (!GIsEditor && !GIsServer && GSimulateCookedFontFilesInStandalone && LoadingPolicy == EFontLoadingPolicy::LazyLoad)
171     Если (FontFaceData->HasData())
173       Объявляет — FString Filename = GetStandaloneFilename();
174       Объявляет — FString DirectoryPath = FPaths::GetPath(Filename);
175       Если (!IPlatformFile::GetPlatformPhysical().DirectoryExists(*DirectoryPath))
177         Вызывает UE_LOGF(LogFontFace, Display, "Standalone font face directory '%ls' does not exist. Creating directory.", *DirectoryPath)
178         Если (!IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*DirectoryPath))
180           Вызывает UE_LOGF(LogFontFace, Warning, "Unable to create standalone font face directory '%ls'. Font face '%ls' will not be written and async font loading of font face will be skipped.", *DirectoryPath, *Filename)
181           Завершает вызов без значения
185       Если (FFileHelper::SaveArrayToFile(FontFaceData->GetData(), *Filename))
187         Вызывает UE_LOGF(LogFontFace, Display, "Written font face file '%ls' to simulate loading of cooked font files in standalone mode.", *Filename)
188         Записывает в SourceFilename значение MoveTemp(Filename)
190         Объявляет — TArray<uint8> EmptyData;
191         Вызывает FontFaceData->SetData(MoveTemp(EmptyData))
193       Иначе
195         Вызывает UE_LOGF(LogFontFace, Warning, "Failed to write font face file '%ls' to simulate loading of cooked font files in standalone mode.", *Filename)
```

<a id="sym-1326973"></a>

## UFontFace::GetStandaloneFilename

Source/Runtime/Engine/Private/FontFace.cpp, строка 203 · function

```
FString UFontFace::GetStandaloneFilename() const
```

AST · строки 203–212

```
206 Вызывает ensure(!GIsEditor)
208 Объявляет — FString PackageName = GetOutermost()->GetName();
209 Записывает в PackageName значение FPackageName::GetLocalizedPackagePath(PackageName)
211 Возвращает FPaths::Combine(UE::Private::FontFace::GetStandaloneFontFaceDirectory(), PackageName) / GetName() + TEXT(".ufont")
```

<a id="sym-1326974"></a>

## UFontFace::PostEditChangeProperty

Source/Runtime/Engine/Private/FontFace.cpp, строка 214 · function

```
void UFontFace::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 214–225

```
216 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
218 Вызывает UpdateDeviceRasterizationSettings()
220 Ветка препроцессора — #if WITH_EDITORONLY_DATA
221   Вызывает CacheSubFaces()
224 Вызывает FSlateApplication::Get().GetRenderer()->FlushFontCache(TEXT("UFontFace::PostEditChangeProperty"))
```

<a id="sym-1326975"></a>

## UFontFace::PostEditUndo

Source/Runtime/Engine/Private/FontFace.cpp, строка 227 · function

```
void UFontFace::PostEditUndo()
```

AST · строки 227–236

```
229 Вызывает Super::PostEditUndo()
231 Ветка препроцессора — #if WITH_EDITORONLY_DATA
232   Вызывает CacheSubFaces()
235 Вызывает FSlateApplication::Get().GetRenderer()->FlushFontCache(TEXT("UFontFace::PostEditUndo"))
```

<a id="sym-1326976"></a>

## UFontFace::GetAssetRegistryTags

Source/Runtime/Engine/Private/FontFace.cpp, строка 238 · function

```
void UFontFace::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 238–243

```
240 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
241 Вызывает Super::GetAssetRegistryTags(OutTags)
242 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1326977"></a>

## UFontFace::GetAssetRegistryTags

Source/Runtime/Engine/Private/FontFace.cpp, строка 245 · function

```
void UFontFace::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 245–252

```
247 Вызывает Super::GetAssetRegistryTags(Context)
249 Объявляет — FAssetImportInfo ImportInfo;
250 Вызывает ImportInfo.Insert(FAssetImportInfo::FSourceFile(SourceFilename))
251 Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), ImportInfo.ToJson(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1326978"></a>

## UFontFace::CookAdditionalFilesOverride

Source/Runtime/Engine/Private/FontFace.cpp, строка 254 · function

```
void UFontFace::CookAdditionalFilesOverride(const TCHAR * PackageFilename,const ITargetPlatform * TargetPlatform,TFunctionRef<void (const TCHAR * Filename,void * Data,int64 Size)> WriteAdditionalFile)
```

AST · строки 254–279

```
257 Если (LoadingPolicy != EFontLoadingPolicy::Inline)
260   Если (UFont* OuterFont = GetTypedOuter<UFont>())
262     Вызывает UE_LOGF(LogFontFace, Warning, "The font asset '%ls' contains nested font faces which can cause issues for iterative cook-on-the-fly." "Please edit the font asset and split the font faces into their own assets.", *OuterFont->GetPathName())
270   Объявляет — const FString CookedFontFilename = FPaths::GetPath(PackageFilename) / GetName() + TEXT(".ufont");
272   Объявляет — TArray<uint8> Data;
273   Объявляет — FMemoryWriter Ar(Data, true);
274   Вызывает FontFaceData->Serialize(Ar)
276   Объявляет — const int32 NumBytes = Data.Num() * Data.GetTypeSize();
277   Вызывает WriteAdditionalFile(*CookedFontFilename, (void*)Data.GetData(), NumBytes)
```

<a id="sym-1326979"></a>

## UFontFace::CacheSubFaces

Source/Runtime/Engine/Private/FontFace.cpp, строка 283 · function

```
void UFontFace::CacheSubFaces()
```

AST · строки 283–295

```
285 Если (FSlateApplication::IsInitialized())
287   Записывает в SubFaces значение FSlateApplication::Get().GetRenderer()->GetFontCache()->GetAvailableFontSubFaces(FontFaceData)
288   Ветка препроцессора — #if WITH_EDITOR && WITH_FREETYPE
289     Если (bEnableDistanceFieldRendering && GetDefault<UUserInterfaceSettings>()->bEnableDistanceFieldFontRasterization && IsSlateSdfTextFeatureEnabled())
291       Вызывает FSlateApplication::Get().GetRenderer()->GetFontCache()->EnsurePreprocessedFontGeometry(FontFaceData)
```

<a id="sym-1326980"></a>

## UFontFace::InitializeFromBulkData

Source/Runtime/Engine/Private/FontFace.cpp, строка 299 · function

```
void UFontFace::InitializeFromBulkData(const FString & InFilename,const EFontHinting InHinting,const void * InBulkDataPtr,const int32 InBulkDataSizeBytes)
```

AST · строки 299–312

```
301 Вызывает check(InBulkDataPtr && InBulkDataSizeBytes > 0 && !FontFaceData->HasData())
303 Записывает в SourceFilename значение InFilename
304 Записывает в Hinting значение InHinting
305 Записывает в LoadingPolicy значение EFontLoadingPolicy::LazyLoad
307 Объявляет — TArray<uint8> FontData;
308 Вызывает FontData.Append(static_cast<const uint8*>(InBulkDataPtr), InBulkDataSizeBytes)
309 Вызывает FontFaceData->SetData(MoveTemp(FontData))
311 Вызывает CacheSubFaces()
```

<a id="sym-1326981"></a>

## UFontFace::GetFontFilename

Source/Runtime/Engine/Private/FontFace.cpp, строка 315 · function

```
const FString & UFontFace::GetFontFilename() const
```

Границы Ctags · строки 315–318

```
317 Возвращает SourceFilename
```

<a id="sym-1326982"></a>

## UFontFace::GetHinting

Source/Runtime/Engine/Private/FontFace.cpp, строка 320 · function

```
EFontHinting UFontFace::GetHinting() const
```

AST · строки 320–323

```
322 Возвращает Hinting
```

<a id="sym-1326983"></a>

## UFontFace::GetLoadingPolicy

Source/Runtime/Engine/Private/FontFace.cpp, строка 325 · function

```
EFontLoadingPolicy UFontFace::GetLoadingPolicy() const
```

AST · строки 325–328

```
327 Возвращает LoadingPolicy
```

<a id="sym-1326984"></a>

## UFontFace::GetLayoutMethod

Source/Runtime/Engine/Private/FontFace.cpp, строка 330 · function

```
EFontLayoutMethod UFontFace::GetLayoutMethod() const
```

AST · строки 330–333

```
332 Возвращает LayoutMethod
```

<a id="sym-1326985"></a>

## UFontFace::IsAscendOverridden

Source/Runtime/Engine/Private/FontFace.cpp, строка 335 · function

```
bool UFontFace::IsAscendOverridden() const
```

AST · строки 335–338

```
337 Возвращает bIsAscendOverridden
```

<a id="sym-1326986"></a>

## UFontFace::GetAscendOverriddenValue

Source/Runtime/Engine/Private/FontFace.cpp, строка 340 · function

```
int32 UFontFace::GetAscendOverriddenValue() const
```

AST · строки 340–343

```
342 Возвращает AscendOverriddenValue
```

<a id="sym-1326987"></a>

## UFontFace::IsDescendOverridden

Source/Runtime/Engine/Private/FontFace.cpp, строка 345 · function

```
bool UFontFace::IsDescendOverridden() const
```

AST · строки 345–348

```
347 Возвращает bIsDescendOverridden
```

<a id="sym-1326988"></a>

## UFontFace::GetDescendOverriddenValue

Source/Runtime/Engine/Private/FontFace.cpp, строка 350 · function

```
int32 UFontFace::GetDescendOverriddenValue() const
```

AST · строки 350–353

```
352 Возвращает DescendOverriddenValue
```

<a id="sym-1326989"></a>

## UFontFace::GetStrikeBrushHeightPercentage

Source/Runtime/Engine/Private/FontFace.cpp, строка 355 · function

```
int32 UFontFace::GetStrikeBrushHeightPercentage() const
```

AST · строки 355–358

```
357 Возвращает StrikeBrushHeightPercentage
```

<a id="sym-1326990"></a>

## UFontFace::GetFontFaceData

Source/Runtime/Engine/Private/FontFace.cpp, строка 360 · function

```
FFontFaceDataConstRef UFontFace::GetFontFaceData() const
```

AST · строки 360–363

```
362 Возвращает FontFaceData
```

<a id="sym-1326991"></a>

## UFontFace::GetRasterizationSettings

Source/Runtime/Engine/Private/FontFace.cpp, строка 365 · function

```
FFontRasterizationSettings UFontFace::GetRasterizationSettings() const
```

AST · строки 365–368

```
367 Возвращает DeviceRasterizationSettings
```

<a id="sym-1326992"></a>

## UFontFace::GetCookedFilename

Source/Runtime/Engine/Private/FontFace.cpp, строка 370 · function

```
FString UFontFace::GetCookedFilename() const
```

AST · строки 370–382

```
373 Объявляет — FString PackageName = GetOutermost()->GetName();
374 Если (!GIsEditor)
376   Записывает в PackageName значение FPackageName::GetLocalizedPackagePath(PackageName)
380 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(PackageName, TEXT(".uasset"));
381 Возвращает FPaths::GetPath(PackageFilename) / GetName() + TEXT(".ufont")
```

<a id="sym-1326993"></a>

## UFontFace::UpdateDeviceRasterizationSettings

Source/Runtime/Engine/Private/FontFace.cpp, строка 384 · function

```
void UFontFace::UpdateDeviceRasterizationSettings()
```

AST · строки 384–426

```
386 Записывает в DeviceRasterizationSettings значение FFontRasterizationSettings()
387 Если (bEnableDistanceFieldRendering && GetDefault<UUserInterfaceSettings>()->bEnableDistanceFieldFontRasterization)
389   Записывает в DeviceRasterizationSettings.Mode значение GetDeviceFontFaceDistanceFieldRasterizationMode()
390   Если (PlatformRasterizationModeOverrides.IsSet())
392     Выбор ветви — switch (DeviceRasterizationSettings.Mode)
394       Ветка default
395         Вызывает checkNoEntry()
396         Выходит из ближайшего цикла или switch — break;
397       Ветка EFontRasterizationMode::Bitmap
398         Выходит из ближайшего цикла или switch — break;
399       Ветка EFontRasterizationMode::Msdf
400         Записывает в DeviceRasterizationSettings.Mode значение PlatformRasterizationModeOverrides->MsdfOverride
401         Выходит из ближайшего цикла или switch — break;
402       Ветка EFontRasterizationMode::Sdf
403         Записывает в DeviceRasterizationSettings.Mode значение PlatformRasterizationModeOverrides->SdfOverride
404         Выходит из ближайшего цикла или switch — break;
405       Ветка EFontRasterizationMode::SdfApproximation
406         Записывает в DeviceRasterizationSettings.Mode значение PlatformRasterizationModeOverrides->SdfApproximationOverride
407         Выходит из ближайшего цикла или switch — break;
411   Объявляет — const bool bMultiChannel = DeviceRasterizationSettings.Mode == EFontRasterizationMode::Msdf;
412   Объявляет — const int32 DeviceResolutionLevel = CVarFontFaceDistanceFieldResolutionLevel.GetValueOnAnyThread();
413   Если (DeviceResolutionLevel <= 1)
415     Записывает в DeviceRasterizationSettings.DistanceFieldPpem значение bMultiChannel ? MinMultiDistanceFieldPpem : MinDistanceFieldPpem
417   Иначе
417     Если (DeviceResolutionLevel >= 3)
419       Записывает в DeviceRasterizationSettings.DistanceFieldPpem значение bMultiChannel ? MaxMultiDistanceFieldPpem : MaxDistanceFieldPpem
421     Иначе
423       Записывает в DeviceRasterizationSettings.DistanceFieldPpem значение bMultiChannel ? MidMultiDistanceFieldPpem : MidDistanceFieldPpem
```

<a id="sym-1326994"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 37 · prototype

```
FBitonicSortParameters, SHADER_PARAMETER(uint32,BitonicSort_Count)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1326995"></a>

## UseWaveOps

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 49 · function

```
bool UseWaveOps(EShaderPlatform ShaderPlatform)
```

AST · строки 49–59

```
51 Если ((GRHIGlobals.MinimumWaveSize > 32) || (GRHIGlobals.MaximumWaveSize < 32))
53   Возвращает false
56 Объявляет — const ERHIFeatureSupport WaveOpsSupport = FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(ShaderPlatform);
57 Возвращает (GRHISupportsWaveOperations && WaveOpsSupport == ERHIFeatureSupport::RuntimeDependent) || (WaveOpsSupport == ERHIFeatureSupport::RuntimeGuaranteed)
```

<a id="sym-1326996"></a>

## SetBitonicSortShaderCompilerEnvironment

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 61 · function

```
void SetBitonicSortShaderCompilerEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 61–74

```
63 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_THREAD_COUNT"), BITONIC_THREAD_COUNT)
64 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_ELEMENTS_PER_THREAD"), BITONIC_ELEMENTS_PER_THREAD)
65 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_StandardOptimization)
68 Операция — using FPermDomain = TShaderPermutationDomain<FBitonicUseWaveOps>;
69 Объявляет — const bool bUseWaveOps = FPermDomain(Parameters.PermutationId).Get<FBitonicUseWaveOps>();
70 Если (bUseWaveOps)
72   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WaveOperations)
```

<a id="sym-1326997"></a>

## FBitonicSortLocalSortCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 78 · prototype

```
FBitonicSortLocalSortCS::DECLARE_SHADER_TYPE(FBitonicSortLocalSortCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1326998"></a>

## FBitonicSortLocalSortCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 84 · function

```
bool FBitonicSortLocalSortCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 84–103

```
86 Объявляет — const ERHIFeatureSupport WaveOpsSupport = FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(Parameters.Platform);
87 Объявляет — const bool bWaveOpsPermutation = FPermutationDomain(Parameters.PermutationId).Get<FBitonicUseWaveOps>();
88 Если (bWaveOpsPermutation)
90   Если (WaveOpsSupport == ERHIFeatureSupport::Unsupported)
92     Возвращает false
95 Иначе
95   Если ((WaveOpsSupport == ERHIFeatureSupport::RuntimeGuaranteed) && (FDataDrivenShaderPlatformInfo::GetMinimumWaveSize(Parameters.Platform) == 32) && (FDataDrivenShaderPlatformInfo::GetMaximumWaveSize(Parameters.Platform) == 32))
99     Возвращает false
102 Возвращает true
```

<a id="sym-1326999"></a>

## FBitonicSortLocalSortCS::ShouldPrecachePermutation

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 105 · function

```
EShaderPermutationPrecacheRequest FBitonicSortLocalSortCS::ShouldPrecachePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 105–114

```
107 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
108 Если (PermutationVector.Get<FBitonicUseWaveOps>() && !UseWaveOps(GMaxRHIShaderPlatform))
110   Возвращает EShaderPermutationPrecacheRequest::NotUsed
113 Возвращает EShaderPermutationPrecacheRequest::Precached
```

<a id="sym-1327000"></a>

## FBitonicSortLocalSortCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/GPUBitonicSort.cpp, строка 116 · function

```
void FBitonicSortLocalSortCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 116–121

```
118 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
119 Вызывает OutEnvironment.SetDefine(TEXT("BITONIC_LOCAL_SORT"), 1)
120 Вызывает SetBitonicSortShaderCompilerEnvironment(Parameters, OutEnvironment)
```

