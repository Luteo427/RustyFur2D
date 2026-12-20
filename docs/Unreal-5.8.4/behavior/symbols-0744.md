# Записи 743001–744000

[По модулям](README.md) · [Предыдущий том](symbols-0743.md) · [Следующий том](symbols-0745.md)

<a id="sym-743001"></a>

## FRigVMVariableDetailCustomization::OnVarTypeChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 56 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnVarTypeChanged(const FEdGraphPinType & NewPinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740666)

<a id="sym-743002"></a>

## FRigVMVariableDetailCustomization::OnBrowseToVarType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 58 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnBrowseToVarType() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740667)

<a id="sym-743003"></a>

## FRigVMVariableDetailCustomization::CanBrowseToVarType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 59 · prototype

```
UE_API bool FRigVMVariableDetailCustomization::CanBrowseToVarType() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740668)

<a id="sym-743004"></a>

## FRigVMVariableDetailCustomization::OnGetTooltipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 62 · prototype

```
UE_API FText FRigVMVariableDetailCustomization::OnGetTooltipText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740669)

<a id="sym-743005"></a>

## FRigVMVariableDetailCustomization::OnTooltipTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 63 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740670)

<a id="sym-743006"></a>

## FRigVMVariableDetailCustomization::IsToolTipVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 64 · prototype

```
UE_API EVisibility FRigVMVariableDetailCustomization::IsToolTipVisible() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740671)

<a id="sym-743007"></a>

## FRigVMVariableDetailCustomization::OnGetCategoryText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 66 · prototype

```
UE_API FText FRigVMVariableDetailCustomization::OnGetCategoryText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740672)

<a id="sym-743008"></a>

## FRigVMVariableDetailCustomization::OnCategoryTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 67 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740673)

<a id="sym-743009"></a>

## FRigVMVariableDetailCustomization::MakeCategoryViewWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 68 · prototype

```
UE_API TSharedRef<ITableRow> FRigVMVariableDetailCustomization::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0741.md#sym-740674)

<a id="sym-743010"></a>

## FRigVMVariableDetailCustomization::OnCategorySelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 69 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0741.md#sym-740675)

<a id="sym-743011"></a>

## FRigVMVariableDetailCustomization::OnGetExposedToSpawnCheckboxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 72 · prototype

```
UE_API ECheckBoxState FRigVMVariableDetailCustomization::OnGetExposedToSpawnCheckboxState() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740676)

<a id="sym-743012"></a>

## FRigVMVariableDetailCustomization::OnExposedToSpawnChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 73 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnExposedToSpawnChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740677)

<a id="sym-743013"></a>

## FRigVMVariableDetailCustomization::OnGetPublicCheckboxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 75 · prototype

```
UE_API ECheckBoxState FRigVMVariableDetailCustomization::OnGetPublicCheckboxState() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740678)

<a id="sym-743014"></a>

## FRigVMVariableDetailCustomization::OnPublicChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 76 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnPublicChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740679)

<a id="sym-743015"></a>

## FRigVMVariableDetailCustomization::OnGetExposedToCinematicsCheckboxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 78 · prototype

```
UE_API ECheckBoxState FRigVMVariableDetailCustomization::OnGetExposedToCinematicsCheckboxState() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740680)

<a id="sym-743016"></a>

## FRigVMVariableDetailCustomization::OnExposedToCinematicsChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 79 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnExposedToCinematicsChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740681)

<a id="sym-743017"></a>

## FRigVMVariableDetailCustomization::OnGetMetaKeyValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 82 · prototype

```
UE_API FText FRigVMVariableDetailCustomization::OnGetMetaKeyValue(FName Key) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740682)

<a id="sym-743018"></a>

## FRigVMVariableDetailCustomization::OnMetaKeyValueChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 83 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnMetaKeyValueChanged(const FText & NewMinValue,ETextCommit::Type CommitInfo,FName Key)
```

[Разбор связанной реализации](symbols-0741.md#sym-740683)

<a id="sym-743019"></a>

## FRigVMVariableDetailCustomization::RangeVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 84 · prototype

```
UE_API EVisibility FRigVMVariableDetailCustomization::RangeVisibility() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740684)

<a id="sym-743020"></a>

## FRigVMVariableDetailCustomization::OnPostEditorRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 89 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnPostEditorRefresh()
```

[Разбор связанной реализации](symbols-0741.md#sym-740661)

Комментарий исходника

```
Refreshes cached data that changes after a Blueprint recompile
```

<a id="sym-743021"></a>

## FRigVMVariantDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FRigVMVariantDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRigVMVariantDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FRigVMVariantDetailCustomization)
```

<a id="sym-743022"></a>

## FRigVMVariantDetailCustomization::CustomizeHeader

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 23 · prototype

```
void FRigVMVariantDetailCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740685)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-743023"></a>

## FRigVMVariantDetailCustomization::CustomizeChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 24 · prototype

```
void FRigVMVariantDetailCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740686)

<a id="sym-743024"></a>

## FRigVMVariantDetailCustomization::GetVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 26 · prototype

```
FRigVMVariant FRigVMVariantDetailCustomization::GetVariant() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740687)

<a id="sym-743025"></a>

## FRigVMVariantDetailCustomization::GetSubjectVariantRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 27 · prototype

```
FRigVMVariantRef FRigVMVariantDetailCustomization::GetSubjectVariantRef() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740688)

<a id="sym-743026"></a>

## FRigVMVariantDetailCustomization::GetVariantRefs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 28 · prototype

```
TArray<FRigVMVariantRef> FRigVMVariantDetailCustomization::GetVariantRefs() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740689)

<a id="sym-743027"></a>

## FRigVMVariantDetailCustomization::OnVariantChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 32 · prototype

```
void FRigVMVariantDetailCustomization::OnVariantChanged(const FRigVMVariant & InNewVariant)
```

[Разбор связанной реализации](symbols-0741.md#sym-740691)

<a id="sym-743028"></a>

## FRigVMVariantDetailCustomization::OnBrowseVariantRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 33 · prototype

```
void FRigVMVariantDetailCustomization::OnBrowseVariantRef(const FRigVMVariantRef & InVariantRef)
```

[Разбор связанной реализации](symbols-0741.md#sym-740692)

<a id="sym-743029"></a>

## FRigVMVariantDetailCustomization::OnGetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 34 · prototype

```
TArray<FRigVMTag> FRigVMVariantDetailCustomization::OnGetTags() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740693)

<a id="sym-743030"></a>

## FRigVMVariantDetailCustomization::OnAddTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 35 · prototype

```
void FRigVMVariantDetailCustomization::OnAddTag(const FName & InTagName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740694)

<a id="sym-743031"></a>

## FRigVMVariantDetailCustomization::OnRemoveTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariantDetailCustomization.h, строка 36 · prototype

```
void FRigVMVariantDetailCustomization::OnRemoveTag(const FName & InTagName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740696)

<a id="sym-743032"></a>

## FRigVMAction_PromoteVariable::FRigVMAction_PromoteVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 33 · function

```
FRigVMAction_PromoteVariable::FRigVMAction_PromoteVariable(bool bInToMemberVariable)
```

AST · строки 33–40

```
34 Инициализирует — : FEdGraphSchemaAction( FText(), bInToMemberVariable? LOCTEXT("PromoteToVariable", "Promote to variable") : LOCTEXT("PromoteToLocalVariable", "Promote to local variable"), bInToMemberVariable ? LOCTEXT("PromoteToVariable", "Promote to variable") : LOCTEXT("PromoteToLocalVariable", "Promote to local variable"), 1) , bToMemberVariable(bInToMemberVariable)
39 Пустое тело функции.
```

<a id="sym-743033"></a>

## FRigVMAction_PromoteVariable::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 43 · function

```
UEdGraphNode * FRigVMAction_PromoteVariable::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

AST · строки 43–62

```
45 Если ( ( ParentGraph != NULL ) && ( FromPin != NULL ) )
47   Если (FRigVMEditorAssetInterfacePtr RigVMBlueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph))
49     Если (URigVMController* Controller = RigVMBlueprint->GetController(ParentGraph))
51       Если (const URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(FromPin->GetOwningNode()))
53         Если (const URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(FromPin->GetName()))
55           Вызывает Controller->PromotePinToVariable(ModelPin->GetPinPath(), true, FDeprecateSlateVector2D(Location), true, true)
61 Возвращает NULL
```

<a id="sym-743034"></a>

## SRigVMActionMenu::~SRigVMActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 77 · function

```
SRigVMActionMenu::~SRigVMActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
79 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-743035"></a>

## FRigVMGraphSchemaAction_NewNode::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 83 · function

```
UEdGraphNode * FRigVMGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 83–109

```
85 Если (URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(ParentGraph))
87   Если (URigVMEdGraphNode* NewNode = NodeSpawner->Invoke(RigVMEdGraph, FVector2D(Location)))
89     Если (FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph))
91       Возвращает NewNode
94     Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
95     Объявляет — URigVMController* Controller = Blueprint->GetController(ParentGraph);
96     Если (FromPin)
98       Вызывает RigVMEdGraph->GetRigVMEdGraphSchema()->AutowireNewNode(NewNode, FromPin)
101     Если (bSelectNewNode)
103       Вызывает Controller->SelectNode(NewNode->GetModelNode(), true)
108 Возвращает nullptr
```

<a id="sym-743036"></a>

## SRigVMActionMenu::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 111 · function

```
void SRigVMActionMenu::Construct(const FArguments & InArgs,TSharedPtr<IRigVMEditor> InEditor)
```

AST · строки 111–233

```
113 Записывает в bActionExecuted значение false
115 Записывает в this->GraphObj значение InArgs._GraphObj
116 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
117 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
118 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
119 Записывает в this->EditorPtr значение InEditor
123 Объявляет — FSlateColor TypeColor;
124 Объявляет — FString TypeOfDisplay;
125 Объявляет — const FSlateBrush* ContextIcon = nullptr;
127 Если (DraggedFromPins.Num() == 1)
129   Объявляет — UEdGraphPin* OnePin = DraggedFromPins[0];
131   Объявляет — const UEdGraphSchema* Schema = OnePin->GetSchema();
132   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
134   Если (!Schema->IsA(UEdGraphSchema_K2::StaticClass()) || !K2Schema->IsExecPin(*OnePin))
137     Записывает в TypeColor значение Schema->GetPinTypeColor(OnePin->PinType)
138     Записывает в ContextIcon значение FAppStyle::GetBrush( OnePin->PinType.IsArray() ? TEXT("Graph.ArrayPin.Connected") : TEXT("Graph.Pin.Connected") )
143 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5.0f) [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) // TYPE OF SEARCH INDICATOR +SVerticalBox::Slot() .AutoHeight() .Padding(2, 2, 2, 5) [ SNew(SHorizontalBox) // Search context description +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SRigVMActionMenu::GetSearchContextDesc) .Font(FAppStyle::GetFontStyle(FName("RigVMEditor.ActionMenu.ContextDescriptionFont"))) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("RigVMActionMenuContextTextTooltip", "Describes the current context of the action list"), NULL, TEXT("Shared/Editors/RigVMEditor"), TEXT("RigVMActionMenuContextText"))) .AutoWrapText(true) ] // Context Toggle +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SRigVMActionMenu::OnContextToggleChanged) .IsChecked(this, &SRigVMActionMenu::ContextToggleIsChecked) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("RigVMActionMenuContextToggleTooltip", "Should the list be filtered to only actions that make sense in the current context?"), NULL, TEXT("Shared/Editors/RigVMEditor"), TEXT("RigVMActionMenuContextToggle"))) [ SNew(STextBlock) .Text(LOCTEXT("RigVMActionMenuContextToggle", "Context Sensitive")) ] ] ] // ACTION LIST +SVerticalBox::Slot() [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SRigVMActionMenu::OnActionSelected) .OnActionDoubleClicked(this, &SRigVMActionMenu::OnActionSelected, ESelectInfo::OnMouseClick) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SRigVMActionMenu::OnCreateWidgetForAction)) .OnGetActionList(this, &SRigVMActionMenu::OnGetActionList) .DraggedFromPins(DraggedFromPins) .GraphObj(GraphObj) ] // PROGRESS BAR +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(2.f) .Visibility_Lambda([this]() { return ContextMenuBuilder.IsValid() && ContextMenuBuilder->GetNumPendingActions() > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) [ SNew(SProgressBar) .BorderPadding(FVector2D(0, 0)) .Percent_Lambda([this]() { return ContextMenuBuilder.IsValid() ? ContextMenuBuilder->GetPendingActionsProgress() : 0.0f; }) ] ] ] ] )
```

<a id="sym-743037"></a>

## SRigVMActionMenu::Construct::__anon4f64f9980102

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 218 · function

```
SRigVMActionMenu::Construct::__anon4f64f9980102()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this]
219 Возвращает ContextMenuBuilder.IsValid() && ContextMenuBuilder->GetNumPendingActions() > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-743038"></a>

## SRigVMActionMenu::Construct::__anon4f64f9980202

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 225 · function

```
SRigVMActionMenu::Construct::__anon4f64f9980202()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [this]
226 Возвращает ContextMenuBuilder.IsValid() ? ContextMenuBuilder->GetPendingActionsProgress() : 0.0f
```

<a id="sym-743039"></a>

## SRigVMActionMenu::GetSearchContextDesc

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 235 · function

```
FText SRigVMActionMenu::GetSearchContextDesc() const
```

AST · строки 235–280

```
237 Объявляет — bool bIsContextSensitive = EditorPtr.Pin()->GetIsContextSensitive();
238 Объявляет — bool bHasPins = DraggedFromPins.Num() > 0;
239 Если (!bIsContextSensitive)
241   Возвращает LOCTEXT("MenuPrompt_AllPins", "All Possible Actions")
243 Иначе
243   Если (!bHasPins)
245     Возвращает LOCTEXT("MenuPrompt_BlueprintActions", "All Actions for this Blueprint")
247   Иначе
247     Если (DraggedFromPins.Num() == 1)
249       Объявляет — UEdGraphPin* OnePin = DraggedFromPins[0];
251       Объявляет — const UEdGraphSchema* Schema = OnePin->GetSchema();
252       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
254       Если (Schema->IsA(UEdGraphSchema_K2::StaticClass()) && K2Schema->IsExecPin(*OnePin))
256         Возвращает LOCTEXT("MenuPrompt_ExecPin", "Executable actions")
258       Иначе
261         Объявляет — const FString TypeStringRaw = UEdGraphSchema_K2::TypeToText(OnePin->PinType).ToString();
264         Объявляет — const FString TypeString = (TypeStringRaw.Replace(TEXT("'"), TEXT(" "))).TrimEnd();
266         Если (OnePin->Direction == EGPD_Input)
268           Возвращает FText::Format(LOCTEXT("MenuPrompt_InputPin", "Actions providing a(n) {0}"), FText::FromString(TypeString))
270         Иначе
272           Возвращает FText::Format(LOCTEXT("MenuPrompt_OutputPin", "Actions taking a(n) {0}"), FText::FromString(TypeString))
276     Иначе
278       Возвращает FText::Format(LOCTEXT("MenuPrompt_ManyPins", "Actions for {0} pins"), FText::AsNumber(DraggedFromPins.Num()))
```

<a id="sym-743040"></a>

## SRigVMActionMenu::OnContextToggleChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 282 · function

```
void SRigVMActionMenu::OnContextToggleChanged(ECheckBoxState CheckState)
```

AST · строки 282–286

```
284 Вызывает EditorPtr.Pin()->SetIsContextSensitive(CheckState == ECheckBoxState::Checked)
285 Вызывает GraphActionMenu->RefreshAllActions(true, false)
```

<a id="sym-743041"></a>

## SRigVMActionMenu::ContextToggleIsChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 288 · function

```
ECheckBoxState SRigVMActionMenu::ContextToggleIsChecked() const
```

AST · строки 288–291

```
290 Возвращает EditorPtr.Pin()->GetIsContextSensitive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-743042"></a>

## SRigVMActionMenu::OnGetActionList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 293 · function

```
TSharedRef<FGraphActionListBuilderBase> SRigVMActionMenu::OnGetActionList()
```

AST · строки 293–347

```
295 Вызывает check(EditorPtr.IsValid())
296 Объявляет — TSharedPtr<IRigVMEditor> BlueprintEditor = EditorPtr.Pin();
297 Объявляет — bool const bIsContextSensitive = BlueprintEditor->GetIsContextSensitive();
299 Объявляет — uint32 ContextTargetMask = 0;
300 Объявляет — FBlueprintActionContext FilterContext;
301 Вызывает ConstructActionContext(FilterContext)
303 Объявляет — FRigVMActionMenuBuilder::EConfigFlags ConfigFlags = FRigVMActionMenuBuilder::DefaultConfig;
304 Если (GetDefault<URigVMEditorSettings>()->bEnableContextMenuTimeSlicing)
306   Обновляет ConfigFlags операцией |= с FRigVMActionMenuBuilder::UseTimeSlicing
309 Записывает в ContextMenuBuilder значение MakeShared<FRigVMActionMenuBuilder>(ConfigFlags)
310 Объявляет — FRigVMEditorAssetInterfacePtr Asset = BlueprintEditor->GetRigVMAssetInterface();
311 Если (IRigVMEditorModule* RigVMEditorModule = Asset->GetEditorModule())
313   Объявляет — TArray<TSharedRef<URigVMEdGraphNodeSpawner>> NodeSpawners;
314   Вызывает RigVMEditorModule->GetTypeActions(Asset, NodeSpawners)
315   Вызывает RigVMEditorModule->GetInstanceActions(Asset, NodeSpawners)
317   Перебор — for (TSharedRef<URigVMEdGraphNodeSpawner>& NodeSpawner : NodeSpawners)
319     Объявляет — TSharedPtr<FRigVMGraphSchemaAction_NewNode> NewNodeAction(new FRigVMGraphSchemaAction_NewNode( NodeSpawner->GetMenuCategory(), NodeSpawner->GetMenuName(), NodeSpawner->GetMenuTooltip(), 0 ));
325     Записывает в NewNodeAction->NodeSpawner значение NodeSpawner
327     Вызывает ContextMenuBuilder->AddAction(NewNodeAction)
332 Если (!UE::IsSavingPackage() && !IsGarbageCollecting() && FilterContext.Blueprints.Num() > 0)
334   Вызывает FRigVMActionMenuUtils::MakeContextMenu(FilterContext, bIsContextSensitive, ContextTargetMask, *ContextMenuBuilder)
341 Если (const URigVMEdGraphSchema* Schema = Cast<const URigVMEdGraphSchema>(GraphObj->GetSchema()))
343   Вызывает Schema->InsertAdditionalActions({Asset}, FilterContext.Graphs, FilterContext.Pins, *ContextMenuBuilder)
346 Возвращает ContextMenuBuilder.ToSharedRef()
```

<a id="sym-743043"></a>

## SRigVMActionMenu::ConstructActionContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 349 · function

```
void SRigVMActionMenu::ConstructActionContext(FBlueprintActionContext & ContextDescOut)
```

AST · строки 349–377

```
351 Вызывает check(EditorPtr.IsValid())
352 Объявляет — TSharedPtr<IRigVMEditor> BlueprintEditor = EditorPtr.Pin();
353 Объявляет — bool const bIsContextSensitive = BlueprintEditor->GetIsContextSensitive();
359 Вызывает ContextDescOut.Graphs.Add(GraphObj)
361 Если (UBlueprint* Blueprint = Cast<UBlueprint>(BlueprintEditor->GetRigVMAssetInterface().GetObject()))
363   Объявляет — const bool bBlueprintIsValid = IsValid(Blueprint) && Blueprint->GeneratedClass && (Blueprint->GeneratedClass->ClassGeneratedBy == Blueprint);
364   Если (!ensure(bBlueprintIsValid))
366     Завершает вызов без значения
370   Вызывает ContextDescOut.Blueprints.Add(Blueprint)
373 Если (bIsContextSensitive)
375   Записывает в ContextDescOut.Pins значение DraggedFromPins
```

<a id="sym-743044"></a>

## SRigVMActionMenu::GetFilterTextBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 379 · function

```
TSharedRef<SEditableTextBox> SRigVMActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-743045"></a>

## SRigVMActionMenu::OnCreateWidgetForAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 385 · function

```
TSharedRef<SWidget> SRigVMActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 385–503

```
389 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
390 Объявляет — TWeakPtr<FEdGraphSchemaAction> WeakGraphAction = GraphAction;
393 Объявляет — FSlateBrush const* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
394 Объявляет — FSlateBrush const* SecondaryBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
395 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
396 Объявляет — FSlateColor SecondaryIconColor = FSlateColor::UseForeground();
397 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
398 Объявляет — FString IconDocLink, IconDocExcerpt;
403 Записывает в IconToolTip значение GraphAction->GetTooltipDescription().IsEmpty() ? GraphAction->GetMenuDescription() : GraphAction->GetTooltipDescription()
405 Если (GraphAction->GetTypeId() == FRigVMActionMenuItem::StaticGetTypeId())
407   Объявляет — FRigVMActionMenuItem* NodeSpawnerAction = (FRigVMActionMenuItem*)GraphAction.Get();
408   Записывает в IconBrush значение NodeSpawnerAction->GetMenuIcon(IconColor)
410   Объявляет — TSubclassOf<UEdGraphNode> VarNodeClass = NodeSpawnerAction->GetRawAction()->NodeClass;
413   Если (*VarNodeClass && VarNodeClass->IsChildOf(UK2Node_Variable::StaticClass()))
415     Объявляет — const UK2Node_Variable* TemplateNode = Cast<UK2Node_Variable>(NodeSpawnerAction->GetRawAction()->GetTemplateNode());
416     Объявляет — FProperty* Property = TemplateNode->GetPropertyForVariable();
417     Записывает в IconBrush значение FRigVMEditorBase::GetVarIconAndColorFromProperty(Property, IconColor, SecondaryBrush, SecondaryIconColor)
420 Иначе
420   Если (GraphAction->GetTypeId() == FRigVMGraphSchemaAction_NewNode::StaticGetTypeId())
422     Объявляет — FRigVMGraphSchemaAction_NewNode* NodeSpawnerAction = (FRigVMGraphSchemaAction_NewNode*)GraphAction.Get();
423     Записывает в IconBrush значение NodeSpawnerAction->NodeSpawner->GetMenuIcon().GetOptionalIcon()
426 Объявляет — TSharedRef<SWidget> IconWidget = SPinTypeSelector::ConstructPinTypeImage( IconBrush, IconColor, SecondaryBrush, SecondaryIconColor, IDocumentation::Get()->CreateToolTip(IconToolTip, NULL, IconDocLink, IconDocExcerpt));
434 Объявляет — auto ConstructToolTipWidget = [&]() { TSharedPtr<FEdGraphSchemaAction> PaletteAction = GraphAction; UEdGraphNode const* const NodeTemplate = FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(PaletteAction); //FRigVMActionMenuItem::FDocExcerptRef DocExcerptRef; FString DocExcerptLink; FString DocExcerptName; FText NodeToolTipText = PaletteAction->GetTooltipDescription().IsEmpty() ? PaletteAction->GetMenuDescription() : PaletteAction->GetTooltipDescription(); if (PaletteAction.IsValid()) { if (NodeTemplate != nullptr) { // Take rich tooltip from node DocExcerptLink = NodeTemplate->GetDocumentationLink(); DocExcerptName = NodeTemplate->GetDocumentationExcerptName(); NodeToolTipText = NodeTemplate->GetTooltipText(); } } // If the node wants to create tooltip text, use that instead, because its probably more detailed return IDocumentation::Get()->CreateToolTip(NodeToolTipText, nullptr, DocExcerptLink, DocExcerptName); };
458 Объявляет — TSharedRef<SToolTip> ToolTipWidget = ConstructToolTipWidget();
460 Объявляет — auto CreateTextSlotWidget = [&]() -> TSharedRef<SWidget> { TSharedPtr<SOverlay> DisplayWidget; TSharedPtr<SInlineEditableTextBlock> EditableTextElement; FText MenuDesc = GraphAction->GetMenuDescription(); SAssignNew(DisplayWidget, SOverlay) +SOverlay::Slot() [ SAssignNew(EditableTextElement, SInlineEditableTextBlock) .Text_Lambda([MenuDesc](){return MenuDesc;}) .HighlightText(InCreateData->HighlightText) .ToolTip(ToolTipWidget) //.IsSelected(InCreateData->IsRowSelectedDelegate) .IsReadOnly(true) ]; return DisplayWidget.ToSharedRef(); };
480 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget( );
483 Объявляет — TSharedRef<SHorizontalBox> ActionBox = SNew(SHorizontalBox);
485 Операция — ActionBox.Get().AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ IconWidget ]
492 Операция — ActionBox.Get().AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(/* horizontal */ 3.0f, /* vertical */ 3.0f) [ NameSlotWidget ]
502 Возвращает ActionBox
```

<a id="sym-743046"></a>

## SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980302

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 435 · function

```
SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980302()
```

Лямбда AST · строки 435–457

```
434 Захват лямбды — [&]
436 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = GraphAction;
437 Объявляет — UEdGraphNode const* const NodeTemplate = FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(PaletteAction);
440 Объявляет — FString DocExcerptLink;
441 Объявляет — FString DocExcerptName;
442 Объявляет — FText NodeToolTipText = PaletteAction->GetTooltipDescription().IsEmpty() ? PaletteAction->GetMenuDescription() : PaletteAction->GetTooltipDescription();
444 Если (PaletteAction.IsValid())
446   Если (NodeTemplate != nullptr)
449     Записывает в DocExcerptLink значение NodeTemplate->GetDocumentationLink()
450     Записывает в DocExcerptName значение NodeTemplate->GetDocumentationExcerptName()
451     Записывает в NodeToolTipText значение NodeTemplate->GetTooltipText()
456 Возвращает IDocumentation::Get()->CreateToolTip(NodeToolTipText, nullptr, DocExcerptLink, DocExcerptName)
```

<a id="sym-743047"></a>

## SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980402

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 461 · function

```
TSharedRef<SWidget> SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980402()
```

Лямбда AST · строки 461–477

```
460 Захват лямбды — [&]
463 Объявляет — TSharedPtr<SOverlay> DisplayWidget;
464 Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableTextElement;
465 Объявляет — FText MenuDesc = GraphAction->GetMenuDescription();
466 Операция — SAssignNew(DisplayWidget, SOverlay) +SOverlay::Slot() [ SAssignNew(EditableTextElement, SInlineEditableTextBlock) .Text_Lambda([MenuDesc](){return MenuDesc;}) .HighlightText(InCreateData->HighlightText) .ToolTip(ToolTipWidget) //.IsSelected(InCreateData->IsRowSelectedDelegate) .IsReadOnly(true) ]
476 Возвращает DisplayWidget.ToSharedRef()
```

<a id="sym-743048"></a>

## SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980402::__anon4f64f9980502

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 470 · function

```
SRigVMActionMenu::OnCreateWidgetForAction::__anon4f64f9980402::__anon4f64f9980502()
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [MenuDesc]
470 Возвращает MenuDesc
```

<a id="sym-743049"></a>

## SRigVMActionMenu::OnActionSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 505 · function

```
void SRigVMActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 505–529

```
507 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedAction.Num() == 0)
509   Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedAction.Num(); ActionIndex++ )
511     Если ( SelectedAction[ActionIndex].IsValid() && GraphObj != nullptr )
514       Если ( !bActionExecuted && (SelectedAction[ActionIndex]->GetTypeId() != FEdGraphSchemaAction_Dummy::StaticGetTypeId()))
516         Вызывает FSlateApplication::Get().DismissAllMenus()
517         Записывает в bActionExecuted значение true
520       Объявляет — UEdGraphNode* ResultNode = SelectedAction[ActionIndex]->PerformAction(GraphObj, DraggedFromPins, NewNodePosition);
522       Если ( ResultNode != nullptr )
524         Обновляет NewNodePosition.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight( ResultNode )
```

<a id="sym-743050"></a>

## SRigVMActionMenu::TryInsertPromoteToVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 531 · function

```
void SRigVMActionMenu::TryInsertPromoteToVariable(FBlueprintActionContext const & MenuContext,FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 531–551

```
534 Объявляет — const URigVMEdGraphSchema* Schema = Cast<const URigVMEdGraphSchema>(GraphObj->GetSchema());
535 Если ((Schema != nullptr) && (MenuContext.Pins.Num() > 0))
537   Если (Schema->CanPromotePinToVariable(*MenuContext.Pins[0], true))
539     Объявляет — TSharedPtr<FRigVMAction_PromoteVariable> PromoteAction = TSharedPtr<FRigVMAction_PromoteVariable>(new FRigVMAction_PromoteVariable(true));
540     Записывает в PromoteAction->MyBlueprintEditor значение EditorPtr
541     Вызывает OutAllActions.AddAction(PromoteAction)
544   Если (MenuContext.Graphs.Num() == 1 && FBlueprintEditorUtils::DoesSupportLocalVariables(MenuContext.Graphs[0]) && Schema->CanPromotePinToVariable(*MenuContext.Pins[0], false))
546     Объявляет — TSharedPtr<FRigVMAction_PromoteVariable> LocalPromoteAction = TSharedPtr<FRigVMAction_PromoteVariable>(new FRigVMAction_PromoteVariable(false));
547     Записывает в LocalPromoteAction->MyBlueprintEditor значение EditorPtr
548     Вызывает OutAllActions.AddAction( LocalPromoteAction )
```

<a id="sym-743051"></a>

## SRigVMActionMenu::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.cpp, строка 553 · function

```
void SRigVMActionMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 553–562

```
555 Вызывает SBorder::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
557 Объявляет — int32 NewIdxStart = ContextMenuBuilder->GetNumActions();
558 Если (ContextMenuBuilder.IsValid() && ContextMenuBuilder->ProcessPendingActions())
560   Вызывает GraphActionMenu->UpdateForNewActions(NewIdxStart)
```

<a id="sym-743052"></a>

## FRigVMGraphSchemaAction_NewNode::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 27 · function

```
FName FRigVMGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 27–27

```
27 Объявляет — static FName Type("FRigVMGraphSchemaAction_NewNode");
27 Возвращает Type
```

<a id="sym-743053"></a>

## FRigVMGraphSchemaAction_NewNode::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 28 · function

```
FName FRigVMGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает StaticGetTypeId()
```

<a id="sym-743054"></a>

## FRigVMGraphSchemaAction_NewNode::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 31 · prototype

```
UEdGraphNode * FRigVMGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0744.md#sym-743035)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-743055"></a>

## SRigVMActionMenu::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 42 · function

```
SRigVMActionMenu::SLATE_BEGIN_ARGS(SRigVMActionMenu)
```

AST · строки 42–45

```
43 Инициализирует — : _GraphObj( nullptr ) , _NewNodePosition( FVector2f::ZeroVector )
45 Пустое тело функции.
```

<a id="sym-743056"></a>

## SRigVMActionMenu::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 47 · prototype

```
SRigVMActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743057"></a>

## SRigVMActionMenu::~SRigVMActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 55 · prototype

```
SRigVMActionMenu::~SRigVMActionMenu()
```

[Разбор связанной реализации](symbols-0744.md#sym-743034)

<a id="sym-743058"></a>

## SRigVMActionMenu::GetFilterTextBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 57 · prototype

```
TSharedRef<SEditableTextBox> SRigVMActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0744.md#sym-743044)

<a id="sym-743059"></a>

## SRigVMActionMenu::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 60 · prototype

```
void SRigVMActionMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0744.md#sym-743051)

Комментарий исходника

```
SWidget interface
```

<a id="sym-743060"></a>

## SRigVMActionMenu::GetSearchContextDesc

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 65 · prototype

```
FText SRigVMActionMenu::GetSearchContextDesc() const
```

[Разбор связанной реализации](symbols-0744.md#sym-743039)

Комментарий исходника

```
UI Callback functions
```

<a id="sym-743061"></a>

## SRigVMActionMenu::OnContextToggleChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 66 · prototype

```
void SRigVMActionMenu::OnContextToggleChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-0744.md#sym-743040)

<a id="sym-743062"></a>

## SRigVMActionMenu::ContextToggleIsChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 67 · prototype

```
ECheckBoxState SRigVMActionMenu::ContextToggleIsChecked() const
```

[Разбор связанной реализации](symbols-0744.md#sym-743041)

<a id="sym-743063"></a>

## SRigVMActionMenu::OnActionSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 69 · prototype

```
void SRigVMActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0744.md#sym-743049)

<a id="sym-743064"></a>

## SRigVMActionMenu::OnCreateWidgetForAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 71 · prototype

```
TSharedRef<SWidget> SRigVMActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0744.md#sym-743045)

<a id="sym-743065"></a>

## SRigVMActionMenu::OnGetActionList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 74 · prototype

```
TSharedRef<FGraphActionListBuilderBase> SRigVMActionMenu::OnGetActionList()
```

[Разбор связанной реализации](symbols-0744.md#sym-743042)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-743066"></a>

## SRigVMActionMenu::ConstructActionContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 77 · prototype

```
void SRigVMActionMenu::ConstructActionContext(FBlueprintActionContext & ContextDescOut)
```

[Разбор связанной реализации](symbols-0744.md#sym-743043)

<a id="sym-743067"></a>

## SRigVMActionMenu::TryInsertPromoteToVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMActionMenu.h, строка 80 · prototype

```
void SRigVMActionMenu::TryInsertPromoteToVariable(FBlueprintActionContext const & Context,FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0744.md#sym-743050)

Комментарий исходника

```
Function to try to insert a promote to variable entry if it is possible to do so.
```

<a id="sym-743068"></a>

## SRigVMDetailsInspector::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 50 · function

```
SRigVMDetailsInspector::SLATE_BEGIN_ARGS(SRigVMDetailsInspector)
```

AST · строки 50–58

```
51 Инициализирует — : _ShowPublicViewControl(false) , _HideNameArea(true) , _SetNotifyHook(true) , _ShowTitleArea(false) , _ShowLocalVariables(false) , _ScrollbarAlignment(HAlign_Right) , _ShowSectionSelector(false)
58 Пустое тело функции.
```

<a id="sym-743069"></a>

## SRigVMDetailsInspector::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 60 · prototype

```
SRigVMDetailsInspector::SLATE_ARGUMENT(TWeakPtr<IRigVMEditor>,Editor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743070"></a>

## SRigVMDetailsInspector::FShowDetailsOptions::FShowDetailsOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 85 · function

```
SRigVMDetailsInspector::FShowDetailsOptions::FShowDetailsOptions()
```

AST · строки 85–90

```
86 Инициализирует — :ForcedTitle() ,bForceRefresh(false) ,bShowComponents(true) ,bHideFilterArea(false)
90 Пустое тело функции.
```

<a id="sym-743071"></a>

## SRigVMDetailsInspector::FShowDetailsOptions::FShowDetailsOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 92 · function

```
SRigVMDetailsInspector::FShowDetailsOptions::FShowDetailsOptions(const FText & InForcedTitle,bool bInForceRefresh=false)
```

AST · строки 92–97

```
93 Инициализирует — :ForcedTitle(InForcedTitle) ,bForceRefresh(bInForceRefresh) ,bShowComponents(true) ,bHideFilterArea(false)
97 Пустое тело функции.
```

<a id="sym-743072"></a>

## SRigVMDetailsInspector::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 101 · prototype

```
UE_API void SRigVMDetailsInspector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0741.md#sym-740699)

Комментарий исходника

```
SWidget interface
```

<a id="sym-743073"></a>

## SRigVMDetailsInspector::ShowDetailsForSingleObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 105 · prototype

```
UE_API void SRigVMDetailsInspector::ShowDetailsForSingleObject(UObject * Object,const FShowDetailsOptions & Options=FShowDetailsOptions ())
```

[Разбор связанной реализации](symbols-0741.md#sym-740710)

Комментарий исходника

```
Update the inspector window to show information on the supplied object
```

<a id="sym-743074"></a>

## SRigVMDetailsInspector::ShowDetailsForObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 108 · prototype

```
UE_API void SRigVMDetailsInspector::ShowDetailsForObjects(const TArray<UObject * > & PropertyObjects,const FShowDetailsOptions & Options=FShowDetailsOptions ())
```

[Разбор связанной реализации](symbols-0741.md#sym-740711)

Комментарий исходника

```
Update the inspector window to show information on the supplied objects
```

<a id="sym-743075"></a>

## SRigVMDetailsInspector::ShowSingleStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 111 · prototype

```
UE_API void SRigVMDetailsInspector::ShowSingleStruct(TSharedPtr<FStructOnScope> InStructToDisplay)
```

[Разбор связанной реализации](symbols-0741.md#sym-740712)

Комментарий исходника

```
Update the inspector window to show single struct. This invalidates ShowDetailsForObjects
```

<a id="sym-743076"></a>

## SRigVMDetailsInspector::IsPropertyVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 114 · prototype

```
UE_API bool SRigVMDetailsInspector::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740718)

Комментарий исходника

```
Used to control visibility of a property in the property window
```

<a id="sym-743077"></a>

## SRigVMDetailsInspector::GetPropertyView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 117 · function

```
TSharedPtr<class IDetailsView> SRigVMDetailsInspector::GetPropertyView() const
```

AST · строки 117–117

```
117 Возвращает PropertyView
```

<a id="sym-743078"></a>

## SRigVMDetailsInspector::GetOwnerTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 119 · prototype

```
UE_API TSharedPtr<SDockTab> SRigVMDetailsInspector::GetOwnerTab() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740702)

<a id="sym-743079"></a>

## SRigVMDetailsInspector::SetOwnerTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 120 · prototype

```
UE_API void SRigVMDetailsInspector::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0741.md#sym-740703)

<a id="sym-743080"></a>

## SRigVMDetailsInspector::GetSelectedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 124 · prototype

```
UE_API const TArray<TWeakObjectPtr<UObject>> & SRigVMDetailsInspector::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740704)

Комментарий исходника

```
returns the list of selected objects
```

<a id="sym-743081"></a>

## SRigVMDetailsInspector::OnEditorClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 126 · prototype

```
UE_API void SRigVMDetailsInspector::OnEditorClose(const IRigVMEditor * RigVMEditorBase,FRigVMEditorAssetInterfacePtr RigVMBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740705)

<a id="sym-743082"></a>

## SRigVMDetailsInspector::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 128 · prototype

```
UE_API void SRigVMDetailsInspector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0741.md#sym-740706)

<a id="sym-743083"></a>

## SRigVMDetailsInspector::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 129 · prototype

```
UE_API FString SRigVMDetailsInspector::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740707)

<a id="sym-743084"></a>

## SRigVMDetailsInspector::UpdateFromObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 133 · prototype

```
UE_API void SRigVMDetailsInspector::UpdateFromObjects(const TArray<UObject * > & PropertyObjects,TArray<UObject * > & SelectionInfo,const FShowDetailsOptions & Options)
```

[Разбор связанной реализации](symbols-0741.md#sym-740715)

Комментарий исходника

```
Update the inspector window to show information on the supplied objects
```

<a id="sym-743085"></a>

## SRigVMDetailsInspector::AddPropertiesRecursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 136 · prototype

```
UE_API void SRigVMDetailsInspector::AddPropertiesRecursive(FProperty * Property)
```

[Разбор связанной реализации](symbols-0741.md#sym-740713)

Комментарий исходника

```
Add this property and all its child properties to SelectedObjectProperties
```

<a id="sym-743086"></a>

## SRigVMDetailsInspector::UpdateFromSingleStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 193 · prototype

```
UE_API void SRigVMDetailsInspector::UpdateFromSingleStruct(const TSharedPtr<FStructOnScope> & InStructToDisplay)
```

[Разбор связанной реализации](symbols-0741.md#sym-740714)

Комментарий исходника

```
Update the inspector window to show information on the single struct
```

<a id="sym-743087"></a>

## SRigVMDetailsInspector::IsStructViewPropertyReadOnly

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 196 · prototype

```
UE_API bool SRigVMDetailsInspector::IsStructViewPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740716)

Комментарий исходника

```
Is struct view property read only
```

<a id="sym-743088"></a>

## SRigVMDetailsInspector::GetPropertyViewVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 201 · prototype

```
UE_API EVisibility SRigVMDetailsInspector::GetPropertyViewVisibility() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740720)

Комментарий исходника

```
Returns whether the property view be visible
```

<a id="sym-743089"></a>

## SRigVMDetailsInspector::IsPropertyEditingEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 204 · prototype

```
UE_API bool SRigVMDetailsInspector::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740721)

Комментарий исходника

```
Returns whether the properties in the view should be editable
```

<a id="sym-743090"></a>

## SRigVMDetailsInspector::MakeContextualEditingWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 210 · prototype

```
UE_API TSharedRef<SWidget> SRigVMDetailsInspector::MakeContextualEditingWidget(TArray<UObject * > & SelectionInfo,const FShowDetailsOptions & Options)
```

[Разбор связанной реализации](symbols-0741.md#sym-740700)

Комментарий исходника

```
Generates a widget that is used to edit the specified object array contextually.  This widget
will be displayed along with a property view in the level editor
```

<a id="sym-743091"></a>

## SRigVMDetailsInspector::GetContextualEditingWidgetTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 215 · prototype

```
UE_API FText SRigVMDetailsInspector::GetContextualEditingWidgetTitle() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740708)

Комментарий исходника

```
Generates the text for the title in the contextual editing widget
```

<a id="sym-743092"></a>

## SRigVMDetailsInspector::GetPublicViewCheckboxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 217 · prototype

```
UE_API ECheckBoxState SRigVMDetailsInspector::GetPublicViewCheckboxState() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740722)

<a id="sym-743093"></a>

## SRigVMDetailsInspector::SetPublicViewCheckboxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 218 · prototype

```
UE_API void SRigVMDetailsInspector::SetPublicViewCheckboxState(ECheckBoxState InIsChecked)
```

[Разбор связанной реализации](symbols-0741.md#sym-740723)

<a id="sym-743094"></a>

## SRigVMDetailsInspector::IsAnyParentOrContainerSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 220 · prototype

```
UE_API bool SRigVMDetailsInspector::IsAnyParentOrContainerSelected(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740717)

<a id="sym-743095"></a>

## SRigVMDetailsInspector::OnFinishedChangingProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/SRigVMDetailsInspector.h, строка 223 · prototype

```
UE_API void SRigVMDetailsInspector::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740724)

Комментарий исходника

```
Callback invoked after a value change on the selected object(s)
```

<a id="sym-743096"></a>

## FRigVMBlueprintLoadLogEntry::FRigVMBlueprintLoadLogEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 30 · function

```
FRigVMBlueprintLoadLogEntry::FRigVMBlueprintLoadLogEntry()
```

AST · строки 30–33

```
31 Инициализирует — : Severity(ERigVMBlueprintLoadLogSeverity::Display) , Subject(nullptr)
33 Пустое тело функции.
```

<a id="sym-743097"></a>

## FRigVMBlueprintLoadLogEntry::FRigVMBlueprintLoadLogEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 35 · function

```
FRigVMBlueprintLoadLogEntry::FRigVMBlueprintLoadLogEntry(ERigVMBlueprintLoadLogSeverity InSeverity,UObject * InSubject,const FString & InMessage)
```

AST · строки 35–39

```
36 Инициализирует — : Severity(InSeverity) , Subject(InSubject) , Message(InMessage)
39 Пустое тело функции.
```

<a id="sym-743098"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 51 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigVMAssetDataFilter,const FAssetData &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMAssetDataFilter,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743099"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMBlueprintFilter,const URigVMBlueprint *,const TArray<FRigVMBlueprintLoadLogEntry> &)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMBlueprintFilter,const URigVMBlueprint *,const TArray<FRigVMBlueprintLoadLogEntry> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743100"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 53 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMNodeFilter,const URigVMBlueprint *,const URigVMNode *)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMNodeFilter,const URigVMBlueprint *,const URigVMNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743101"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 54 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FRigVMAssetDataFilterDynamic,FAssetData,AssetData)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMAssetDataFilterDynamic,FAssetData,AssetData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-743102"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 55 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FRigVMBlueprintFilterDynamic,const URigVMBlueprint *,Blueprint,TArray<FRigVMBlueprintLoadLogEntry>,LogDuringLoad)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMBlueprintFilterDynamic,const URigVMBlueprint *,Blueprint,TArray<FRigVMBlueprintLoadLogEntry>,LogDuringLoad). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-743103"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 56 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FRigVMNodeFilterDynamic,const URigVMBlueprint *,Blueprint,const URigVMNode *,Node)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMNodeFilterDynamic,const URigVMBlueprint *,Blueprint,const URigVMNode *,Node). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-743104"></a>

## URigVMEditorBlueprintLibrary::RecompileVM

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 66 · prototype

```
UE_API void URigVMEditorBlueprintLibrary::RecompileVM(URigVMBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740753)

<a id="sym-743105"></a>

## URigVMEditorBlueprintLibrary::RecompileVMIfRequired

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 69 · prototype

```
UE_API void URigVMEditorBlueprintLibrary::RecompileVMIfRequired(URigVMBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740754)

<a id="sym-743106"></a>

## URigVMEditorBlueprintLibrary::RequestAutoVMRecompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 72 · prototype

```
UE_API void URigVMEditorBlueprintLibrary::RequestAutoVMRecompilation(URigVMBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740755)

<a id="sym-743107"></a>

## URigVMEditorBlueprintLibrary::GetModel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 75 · prototype

```
UE_API URigVMGraph * URigVMEditorBlueprintLibrary::GetModel(URigVMBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740756)

<a id="sym-743108"></a>

## URigVMEditorBlueprintLibrary::GetController

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 78 · prototype

```
UE_API URigVMController * URigVMEditorBlueprintLibrary::GetController(URigVMBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740757)

<a id="sym-743109"></a>

## URigVMEditorBlueprintLibrary::LoadAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 81 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssets()
```

[Разбор связанной реализации](symbols-0741.md#sym-740758)

<a id="sym-743110"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsByClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 84 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsByClass(TSubclassOf<URigVMBlueprint> InClass)
```

[Разбор связанной реализации](symbols-0741.md#sym-740759)

<a id="sym-743111"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithBlueprintFilter_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 87 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithBlueprintFilter_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMBlueprintFilterDynamic InBlueprintFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740760)

<a id="sym-743112"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataFilter_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 92 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataFilter_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilterDynamic InAssetDataFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740762)

<a id="sym-743113"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithNodeFilter_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 97 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithNodeFilter_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMNodeFilterDynamic InNodeFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740764)

<a id="sym-743114"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithNodeFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 101 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithNodeFilter(TSubclassOf<URigVMBlueprint> InClass,FRigVMNodeFilter InNodeFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740766)

<a id="sym-743115"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndBlueprintFilters_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 106 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndBlueprintFilters_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilterDynamic InAssetDataFilter,FRigVMBlueprintFilterDynamic InBlueprintFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740767)

<a id="sym-743116"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndBlueprintFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 111 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndBlueprintFilters(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilter InAssetDataFilter,FRigVMBlueprintFilter InBlueprintFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740770)

<a id="sym-743117"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndNodeFilters_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 117 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndNodeFilters_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilterDynamic InAssetDataFilter,FRigVMNodeFilterDynamic InNodeFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740773)

<a id="sym-743118"></a>

## URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndNodeFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 122 · prototype

```
UE_API TArray<URigVMBlueprint * > URigVMEditorBlueprintLibrary::LoadAssetsWithAssetDataAndNodeFilters(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilter InAssetDataFilter,FRigVMNodeFilter InNodeFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740776)

<a id="sym-743119"></a>

## URigVMEditorBlueprintLibrary::GetAssetsWithFilter_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 128 · prototype

```
UE_API TArray<FAssetData> URigVMEditorBlueprintLibrary::GetAssetsWithFilter_ForBlueprint(TSubclassOf<URigVMBlueprint> InClass,FRigVMAssetDataFilterDynamic InAssetDataFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740778)

<a id="sym-743120"></a>

## URigVMEditorBlueprintLibrary::GetAssetsWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 132 · prototype

```
UE_API TArray<FAssetData> URigVMEditorBlueprintLibrary::GetAssetsWithFilter(UClass * InClass,FRigVMAssetDataFilter InAssetDataFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740780)

<a id="sym-743121"></a>

## URigVMEditorBlueprintLibrary::RenderRigVMSubjectToPNG

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 137 · prototype

```
UE_API bool URigVMEditorBlueprintLibrary::RenderRigVMSubjectToPNG(UObject * InUnitOrDispatchStructOrLibraryNode,const FString & OutFileName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740783)

<a id="sym-743122"></a>

## URigVMEditorBlueprintLibrary::RenderRigVMTemplateToPNG

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 140 · prototype

```
UE_API bool URigVMEditorBlueprintLibrary::RenderRigVMTemplateToPNG(FName InTemplateNotation,const FString & OutFileName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740784)

<a id="sym-743123"></a>

## URigVMEditorBlueprintLibrary::RenderModelNodeToPNG

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 142 · prototype

```
UE_API bool URigVMEditorBlueprintLibrary::RenderModelNodeToPNG(URigVMEditorAsset * EditorAsset,URigVMNode * InModelNode,const FString & OutFileName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740785)

<a id="sym-743124"></a>

## URigVMEditorBlueprintLibrary::MakeRigVMAssetForSubject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorBlueprintLibrary.h, строка 143 · prototype

```
UE_API UObject * URigVMEditorBlueprintLibrary::MakeRigVMAssetForSubject(UObject * InUnitOrDispatchStructOrLibraryNode,const URigVMSchema * & OutSchema)
```

[Разбор связанной реализации](symbols-0741.md#sym-740787)

<a id="sym-743125"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 41 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigVMEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-743126"></a>

## UE::RigVMEditor::FRigVMEditorFindNodeReferencesParams::FRigVMEditorFindNodeReferencesParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 62 · function

```
UE::RigVMEditor::FRigVMEditorFindNodeReferencesParams::FRigVMEditorFindNodeReferencesParams(const TWeakInterfacePtr<IRigVMEditorAssetInterface> InRigVMAsset,const TWeakObjectPtr<const URigVMEdGraphNode> InEdGraphNode,const bool bInSearchInAllBlueprints)
```

AST · строки 62–69

```
66 Инициализирует — : WeakRigVMAsset(InRigVMAsset) , WeakEdGraphNode(InEdGraphNode) , bSearchInAllBlueprints(bInSearchInAllBlueprints)
69 Пустое тело функции.
```

<a id="sym-743127"></a>

## UE::RigVMEditor::DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 81 · prototype

```
UE::RigVMEditor::DECLARE_EVENT_OneParam(IRigVMEditorModule,FRigVMEditorOnRequestFindNodeReferencesDelegate,FRigVMEditorFindNodeReferencesParams)
```

Явное объявление · строки 81–81

```
Объявляет событие. Аргументы объявления — (IRigVMEditorModule,FRigVMEditorOnRequestFindNodeReferencesDelegate,FRigVMEditorFindNodeReferencesParams). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-743128"></a>

## IRigVMEditorModule::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 89 · function

```
IRigVMEditorModule & IRigVMEditorModule::Get()
```

Границы Ctags · строки 89–92

```
91 Возвращает FModuleManager::LoadModuleChecked< IRigVMEditorModule >(TEXT("RigVMEditor"))
```

<a id="sym-743129"></a>

## IRigVMEditorModule::GetContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 94 · prototype

```
void IRigVMEditorModule::GetContextMenuActions(const URigVMEdGraphSchema * Schema,class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743130"></a>

## IRigVMEditorModule::GetTypeActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 95 · prototype

```
void IRigVMEditorModule::GetTypeActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743131"></a>

## IRigVMEditorModule::GetTypeActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 96 · prototype

```
void IRigVMEditorModule::GetTypeActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,TArray<TSharedRef<URigVMEdGraphNodeSpawner>> & OutGraphNodeSpawners)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743132"></a>

## IRigVMEditorModule::GetInstanceActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 97 · prototype

```
void IRigVMEditorModule::GetInstanceActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743133"></a>

## IRigVMEditorModule::GetInstanceActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 98 · prototype

```
void IRigVMEditorModule::GetInstanceActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,TArray<TSharedRef<URigVMEdGraphNodeSpawner>> & OutGraphNodeSpawners)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743134"></a>

## IRigVMEditorModule::GetNodeContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 99 · prototype

```
void IRigVMEditorModule::GetNodeContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,class UToolMenu * Menu) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743135"></a>

## IRigVMEditorModule::GetPinContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 100 · prototype

```
void IRigVMEditorModule::GetPinContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,class UToolMenu * Menu) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743136"></a>

## IRigVMEditorModule::CreateConnectionDrawingPolicy

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 101 · prototype

```
FConnectionDrawingPolicy * IRigVMEditorModule::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743137"></a>

## IRigVMEditorModule::AssetsPublicFunctionsAllowed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 102 · prototype

```
bool IRigVMEditorModule::AssetsPublicFunctionsAllowed(const FAssetData & InAssetData) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-743138"></a>

## FRigVMEditorModule::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 109 · prototype

```
UE_API FRigVMEditorModule & FRigVMEditorModule::Get()
```

[Разбор связанной реализации](symbols-0741.md#sym-740790)

<a id="sym-743139"></a>

## FRigVMEditorModule::StartupModule

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 112 · prototype

```
UE_API void FRigVMEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0741.md#sym-740791)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-743140"></a>

## FRigVMEditorModule::ShutdownModule

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 113 · prototype

```
UE_API void FRigVMEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0741.md#sym-740795)

<a id="sym-743141"></a>

## FRigVMEditorModule::StartupModuleCommon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 115 · prototype

```
UE_API void FRigVMEditorModule::StartupModuleCommon()
```

[Разбор связанной реализации](symbols-0741.md#sym-740794)

<a id="sym-743142"></a>

## FRigVMEditorModule::ShutdownModuleCommon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 116 · prototype

```
UE_API void FRigVMEditorModule::ShutdownModuleCommon()
```

[Разбор связанной реализации](symbols-0741.md#sym-740796)

<a id="sym-743143"></a>

## FRigVMEditorModule::GetRigVMBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 120 · function

```
UClass * FRigVMEditorModule::GetRigVMBlueprintClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 120–120

```
120 Возвращает nullptr
```

<a id="sym-743144"></a>

## FRigVMEditorModule::GetRigVMBlueprintCDO

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 122 · function

```
const URigVMBlueprint * FRigVMEditorModule::GetRigVMBlueprintCDO() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–122

```
122 Возвращает nullptr
```

<a id="sym-743145"></a>

## FRigVMEditorModule::GetTypeActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 123 · prototype

```
UE_API void FRigVMEditorModule::GetTypeActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar)
```

[Разбор связанной реализации](symbols-0741.md#sym-740797)

<a id="sym-743146"></a>

## FRigVMEditorModule::GetTypeActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 124 · prototype

```
UE_API void FRigVMEditorModule::GetTypeActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,TArray<TSharedRef<URigVMEdGraphNodeSpawner>> & OutGraphNodeSpawners)
```

[Разбор связанной реализации](symbols-0741.md#sym-740798)

<a id="sym-743147"></a>

## FRigVMEditorModule::GetInstanceActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 125 · prototype

```
UE_API void FRigVMEditorModule::GetInstanceActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar)
```

[Разбор связанной реализации](symbols-0741.md#sym-740800)

<a id="sym-743148"></a>

## FRigVMEditorModule::GetInstanceActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 126 · prototype

```
UE_API void FRigVMEditorModule::GetInstanceActions(FRigVMEditorAssetInterfacePtr RigVMBlueprint,TArray<TSharedRef<URigVMEdGraphNodeSpawner>> & OutGraphNodeSpawners)
```

[Разбор связанной реализации](symbols-0741.md#sym-740801)

<a id="sym-743149"></a>

## FRigVMEditorModule::GetNodeContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 127 · prototype

```
UE_API void FRigVMEditorModule::GetNodeContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,class UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740803)

<a id="sym-743150"></a>

## FRigVMEditorModule::GetPinContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 128 · prototype

```
UE_API void FRigVMEditorModule::GetPinContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,class UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740857)

<a id="sym-743151"></a>

## FRigVMEditorModule::AssetsPublicFunctionsAllowed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 129 · function

```
bool FRigVMEditorModule::AssetsPublicFunctionsAllowed(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-743152"></a>

## FRigVMEditorModule::GetMenuExtensibilityManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 132 · function

```
TSharedPtr<FExtensibilityManager> FRigVMEditorModule::GetMenuExtensibilityManager()
```

AST · строки 132–132

```
132 Возвращает MenuExtensibilityManager
```

<a id="sym-743153"></a>

## FRigVMEditorModule::GetToolBarExtensibilityManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 135 · function

```
TSharedPtr<FExtensibilityManager> FRigVMEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 135–135

```
135 Возвращает ToolBarExtensibilityManager
```

<a id="sym-743154"></a>

## FRigVMEditorModule::PreChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 138 · prototype

```
UE_API void FRigVMEditorModule::PreChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740894)

Комментарий исходника

```
FStructureEditorUtils::INotifyOnStructChanged Interface, used to respond to changes to user defined structs
```

<a id="sym-743155"></a>

## FRigVMEditorModule::PostChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 139 · prototype

```
UE_API void FRigVMEditorModule::PostChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740897)

<a id="sym-743156"></a>

## FRigVMEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 142 · prototype

```
FRigVMEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FRigVMEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<FRigVMEditorBase>)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FRigVMEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<FRigVMEditorBase>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743157"></a>

## FRigVMEditorModule::GetAllRigVMEditorToolbarExtenders

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 143 · prototype

```
UE_API TArray<FRigVMEditorToolbarExtender> & FRigVMEditorModule::GetAllRigVMEditorToolbarExtenders()
```

Реализация для этой записи пока не установлена.

<a id="sym-743158"></a>

## FRigVMEditorModule::GetContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 145 · prototype

```
UE_API void FRigVMEditorModule::GetContextMenuActions(const URigVMEdGraphSchema * Schema,class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740893)

<a id="sym-743159"></a>

## FRigVMEditorModule::CreateRootGraphIfRequired

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 148 · prototype

```
UE_API void FRigVMEditorModule::CreateRootGraphIfRequired(FRigVMEditorAssetInterfacePtr InBlueprint) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740899)

Комментарий исходника

```
Make sure to create the root graph for a given blueprint
```

<a id="sym-743160"></a>

## FRigVMEditorModule::CreateConnectionDrawingPolicy

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 150 · prototype

```
UE_API FConnectionDrawingPolicy * FRigVMEditorModule::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740902)

<a id="sym-743161"></a>

## FRigVMEditorModule::GetOnRequestFindNodeReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 153 · function

```
UE::RigVMEditor::FRigVMEditorOnRequestFindNodeReferencesDelegate & FRigVMEditorModule::GetOnRequestFindNodeReferences()
```

Границы Ctags · строки 153–153

```
153 Возвращает OnRequestFindNodeReferences
```

<a id="sym-743162"></a>

## FRigVMEditorModule::IsRigVMEditorModuleBase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 157 · prototype

```
UE_API bool FRigVMEditorModule::IsRigVMEditorModuleBase() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740903)

<a id="sym-743163"></a>

## FRigVMEditorModule::GetRigVMLegacyBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 158 · function

```
UClass * FRigVMEditorModule::GetRigVMLegacyBlueprintClass() const
```

Возвращает результат URigVMBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает URigVMBlueprint::StaticClass()
```

<a id="sym-743164"></a>

## FRigVMEditorModule::GetRigVMAssetClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 159 · function

```
UClass * FRigVMEditorModule::GetRigVMAssetClass() const
```

Возвращает результат URigVMEditorAssetInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает URigVMEditorAssetInterface::StaticClass()
```

<a id="sym-743165"></a>

## FRigVMEditorModule::GetRigVMEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 160 · function

```
UClass * FRigVMEditorModule::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат URigVMEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает URigVMEdGraphSchema::StaticClass()
```

<a id="sym-743166"></a>

## FRigVMEditorModule::GetRigVMExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 161 · function

```
UScriptStruct * FRigVMEditorModule::GetRigVMExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-743167"></a>

## FRigVMEditorModule::GetNodeActionsContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 164 · prototype

```
UE_API void FRigVMEditorModule::GetNodeActionsContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740804)

Комментарий исходника

```
Specific section callbacks for the context menu
```

<a id="sym-743168"></a>

## FRigVMEditorModule::GetNodeWorkflowContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 165 · prototype

```
UE_API void FRigVMEditorModule::GetNodeWorkflowContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740810)

<a id="sym-743169"></a>

## FRigVMEditorModule::GetNodeEventsContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 166 · prototype

```
UE_API void FRigVMEditorModule::GetNodeEventsContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740812)

<a id="sym-743170"></a>

## FRigVMEditorModule::GetNodeDefaultValueContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 167 · prototype

```
UE_API void FRigVMEditorModule::GetNodeDefaultValueContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740817)

<a id="sym-743171"></a>

## FRigVMEditorModule::GetNodeConversionContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 168 · prototype

```
UE_API void FRigVMEditorModule::GetNodeConversionContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740820)

<a id="sym-743172"></a>

## FRigVMEditorModule::GetNodeDebugContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 169 · prototype

```
UE_API void FRigVMEditorModule::GetNodeDebugContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740822)

<a id="sym-743173"></a>

## FRigVMEditorModule::GetNodeVariablesContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 170 · prototype

```
UE_API void FRigVMEditorModule::GetNodeVariablesContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740826)

<a id="sym-743174"></a>

## FRigVMEditorModule::GetNodeTemplatesContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 171 · prototype

```
UE_API void FRigVMEditorModule::GetNodeTemplatesContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740829)

<a id="sym-743175"></a>

## FRigVMEditorModule::GetNodeOrganizationContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 172 · prototype

```
UE_API void FRigVMEditorModule::GetNodeOrganizationContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740831)

<a id="sym-743176"></a>

## FRigVMEditorModule::GetNodeVariantContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 173 · prototype

```
UE_API void FRigVMEditorModule::GetNodeVariantContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740847)

<a id="sym-743177"></a>

## FRigVMEditorModule::GetNodeTestContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 174 · prototype

```
UE_API void FRigVMEditorModule::GetNodeTestContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740850)

<a id="sym-743178"></a>

## FRigVMEditorModule::GetNodeDisplayContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 175 · prototype

```
UE_API void FRigVMEditorModule::GetNodeDisplayContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const URigVMEdGraphNode * EdGraphNode,URigVMNode * ModelNode,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740852)

<a id="sym-743179"></a>

## FRigVMEditorModule::GetExposedPinContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 176 · prototype

```
UE_API void FRigVMEditorModule::GetExposedPinContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740858)

<a id="sym-743180"></a>

## FRigVMEditorModule::GetPinWorkflowContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 177 · prototype

```
UE_API void FRigVMEditorModule::GetPinWorkflowContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740860)

<a id="sym-743181"></a>

## FRigVMEditorModule::GetPinDebugContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 178 · prototype

```
UE_API void FRigVMEditorModule::GetPinDebugContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740862)

<a id="sym-743182"></a>

## FRigVMEditorModule::GetPinArrayContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 179 · prototype

```
UE_API void FRigVMEditorModule::GetPinArrayContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740863)

<a id="sym-743183"></a>

## FRigVMEditorModule::GetPinSequenceContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 180 · prototype

```
UE_API void FRigVMEditorModule::GetPinSequenceContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740867)

<a id="sym-743184"></a>

## FRigVMEditorModule::GetPinAggregateContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 181 · prototype

```
UE_API void FRigVMEditorModule::GetPinAggregateContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740869)

<a id="sym-743185"></a>

## FRigVMEditorModule::GetPinTemplateContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 182 · prototype

```
UE_API void FRigVMEditorModule::GetPinTemplateContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740871)

<a id="sym-743186"></a>

## FRigVMEditorModule::GetPinConversionContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 183 · prototype

```
UE_API void FRigVMEditorModule::GetPinConversionContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740874)

<a id="sym-743187"></a>

## FRigVMEditorModule::GetPinVariableContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 184 · prototype

```
UE_API void FRigVMEditorModule::GetPinVariableContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740878)

<a id="sym-743188"></a>

## FRigVMEditorModule::GetPinResetDefaultContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 185 · prototype

```
UE_API void FRigVMEditorModule::GetPinResetDefaultContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740881)

<a id="sym-743189"></a>

## FRigVMEditorModule::GetPinInjectedNodesContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 186 · prototype

```
UE_API void FRigVMEditorModule::GetPinInjectedNodesContextMenuActions(TScriptInterface<IRigVMClientHost> RigVMClientHost,const UEdGraphPin * EdGraphPin,URigVMPin * ModelPin,UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740884)

<a id="sym-743190"></a>

## FRigVMEditorModule::HandleNewBlueprintCreated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 217 · prototype

```
UE_API void FRigVMEditorModule::HandleNewBlueprintCreated(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740900)

<a id="sym-743191"></a>

## FRigVMEditorModule::ShowWorkflowOptionsDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 219 · prototype

```
UE_API bool FRigVMEditorModule::ShowWorkflowOptionsDialog(URigVMUserWorkflowOptions * InOptions) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740901)

<a id="sym-743192"></a>

## FRigVMEditorModule::HandleAssetsPreDelete

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/RigVMEditorModule.h, строка 225 · prototype

```
void FRigVMEditorModule::HandleAssetsPreDelete(const TArray<UObject * > & InAssetsToDelete)
```

[Разбор связанной реализации](symbols-0741.md#sym-740904)

<a id="sym-743193"></a>

## FRigVMTraceModule::~FRigVMTraceModule

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 26 · prototype

```
FRigVMTraceModule::~FRigVMTraceModule()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-743194"></a>

## FRigVMTraceModule::GetModuleInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 29 · prototype

```
UE_API void FRigVMTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0741.md#sym-740912)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-743195"></a>

## FRigVMTraceModule::OnAnalysisBegin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 30 · prototype

```
UE_API void FRigVMTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0741.md#sym-740913)

<a id="sym-743196"></a>

## FRigVMTraceModule::GetLoggers

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 31 · prototype

```
UE_API void FRigVMTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0741.md#sym-740914)

<a id="sym-743197"></a>

## FRigVMTraceModule::GenerateReports

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 32 · prototype

```
UE_API void FRigVMTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740915)

<a id="sym-743198"></a>

## FRigVMTraceModule::GetCommandLineArgument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 33 · function

```
const TCHAR * FRigVMTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "rigvm". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("rigvm")
```

<a id="sym-743199"></a>

## FRewindDebuggerForRigVM::FRewindDebuggerForRigVM

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 42 · function

```
FRewindDebuggerForRigVM::FRewindDebuggerForRigVM()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-743200"></a>

## FRewindDebuggerForRigVM::~FRewindDebuggerForRigVM

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 43 · prototype

```
FRewindDebuggerForRigVM::~FRewindDebuggerForRigVM()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-743201"></a>

## FRewindDebuggerForRigVM::Update

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 45 · prototype

```
UE_API void FRewindDebuggerForRigVM::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0741.md#sym-740916)

<a id="sym-743202"></a>

## FRewindDebuggerForRigVM::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceModule.h, строка 46 · function

```
FString FRewindDebuggerForRigVM::GetName()
```

Возвращает результат TEXT с аргументами "RigVMDebugger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("RigVMDebugger")
```

<a id="sym-743203"></a>

## FRewindDebuggerRigVMExecuteTrack::FRewindDebuggerRigVMExecuteTrack

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 24 · prototype

```
FRewindDebuggerRigVMExecuteTrack::FRewindDebuggerRigVMExecuteTrack(uint64 InHostId)
```

[Разбор связанной реализации](symbols-0741.md#sym-740939)

<a id="sym-743204"></a>

## FRewindDebuggerRigVMExecuteTrack::UpdateInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 28 · prototype

```
bool FRewindDebuggerRigVMExecuteTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0741.md#sym-740942)

<a id="sym-743205"></a>

## FRewindDebuggerRigVMExecuteTrack::GetDetailsViewInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 29 · prototype

```
TSharedPtr<SWidget> FRewindDebuggerRigVMExecuteTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0741.md#sym-740948)

<a id="sym-743206"></a>

## FRewindDebuggerRigVMExecuteTrack::GetTimelineViewInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 30 · prototype

```
TSharedPtr<SWidget> FRewindDebuggerRigVMExecuteTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0741.md#sym-740949)

<a id="sym-743207"></a>

## FRewindDebuggerRigVMExecuteTrack::GetIconInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 32 · function

```
FSlateIcon FRewindDebuggerRigVMExecuteTrack::GetIconInternal()
```

AST · строки 32–35

```
34 Возвращает Icon
```

<a id="sym-743208"></a>

## FRewindDebuggerRigVMExecuteTrack::GetObjectIdInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 37 · function

```
uint64 FRewindDebuggerRigVMExecuteTrack::GetObjectIdInternal() const
```

AST · строки 37–40

```
39 Возвращает HostId
```

<a id="sym-743209"></a>

## FRewindDebuggerRigVMExecuteTrack::GetNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 42 · function

```
FName FRewindDebuggerRigVMExecuteTrack::GetNameInternal() const
```

AST · строки 42–42

```
42 Возвращает "RigVMExecute"
```

<a id="sym-743210"></a>

## FRewindDebuggerRigVMExecuteTrack::GetDisplayNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 43 · function

```
FText FRewindDebuggerRigVMExecuteTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "RigVMExecuteTrackName", "Execute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает NSLOCTEXT("RewindDebugger", "RigVMExecuteTrackName", "Execute")
```

<a id="sym-743211"></a>

## FRewindDebuggerRigVMExecuteTrack::GetEventData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 45 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> FRewindDebuggerRigVMExecuteTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740951)

<a id="sym-743212"></a>

## FRewindDebuggerRigVMTrack::FRewindDebuggerRigVMTrack

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 69 · prototype

```
FRewindDebuggerRigVMTrack::FRewindDebuggerRigVMTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0741.md#sym-740952)

<a id="sym-743213"></a>

## FRewindDebuggerRigVMTrack::UpdateInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 71 · prototype

```
bool FRewindDebuggerRigVMTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0741.md#sym-740954)

<a id="sym-743214"></a>

## FRewindDebuggerRigVMTrack::GetDetailsViewInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 72 · prototype

```
TSharedPtr<SWidget> FRewindDebuggerRigVMTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0741.md#sym-740953)

<a id="sym-743215"></a>

## FRewindDebuggerRigVMTrack::GetIconInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 74 · function

```
FSlateIcon FRewindDebuggerRigVMTrack::GetIconInternal()
```

AST · строки 74–74

```
74 Возвращает Icon
```

<a id="sym-743216"></a>

## FRewindDebuggerRigVMTrack::GetNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 75 · function

```
FName FRewindDebuggerRigVMTrack::GetNameInternal() const
```

AST · строки 75–75

```
75 Возвращает "RigVM"
```

<a id="sym-743217"></a>

## FRewindDebuggerRigVMTrack::GetDisplayNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 76 · function

```
FText FRewindDebuggerRigVMTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "RigVMTrackName", "RigVM". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает NSLOCTEXT("RewindDebugger", "RigVMTrackName", "RigVM")
```

<a id="sym-743218"></a>

## FRewindDebuggerRigVMTrack::GetObjectIdInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 77 · function

```
uint64 FRewindDebuggerRigVMTrack::GetObjectIdInternal() const
```

AST · строки 77–77

```
77 Возвращает HostId
```

<a id="sym-743219"></a>

## FRewindDebuggerRigVMTrack::GetChildrenInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 78 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> FRewindDebuggerRigVMTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-743220"></a>

## FRewindDebuggerRigVMTrackCreator::GetTargetTypeNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 93 · prototype

```
FName FRewindDebuggerRigVMTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740958)

<a id="sym-743221"></a>

## FRewindDebuggerRigVMTrackCreator::GetNameInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 94 · prototype

```
FName FRewindDebuggerRigVMTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740959)

<a id="sym-743222"></a>

## FRewindDebuggerRigVMTrackCreator::GetTrackTypesInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 95 · prototype

```
void FRewindDebuggerRigVMTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740960)

<a id="sym-743223"></a>

## FRewindDebuggerRigVMTrackCreator::CreateTrackInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 96 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> FRewindDebuggerRigVMTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740961)

<a id="sym-743224"></a>

## FRewindDebuggerRigVMTrackCreator::HasDebugInfoInternal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Trace/RigVMTraceTrack.h, строка 97 · prototype

```
bool FRewindDebuggerRigVMTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740962)

<a id="sym-743225"></a>

## FRigVMTreeContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 21 · prototype

```
FRigVMTreeContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeContext,FRigVMTreeElement)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743226"></a>

## FRigVMTreeContext::FiltersNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 24 · prototype

```
bool FRigVMTreeContext::FiltersNode(TSharedRef<FRigVMTreeNode> InNode) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741016)

<a id="sym-743227"></a>

## FRigVMTreeContext::FindAssetFromAnyPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 28 · prototype

```
FAssetData FRigVMTreeContext::FindAssetFromAnyPath(const FString & InPartialOrFullPath,bool bUseRootPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741017)

<a id="sym-743228"></a>

## FRigVMTreeContext::DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 30 · prototype

```
FRigVMTreeContext::DECLARE_EVENT_OneParam(FRigVMTreeContext,FLogTokenizedMessage,const TSharedRef<FTokenizedMessage> &)
```

Явное объявление · строки 30–30

```
Объявляет событие. Аргументы объявления — (FRigVMTreeContext,FLogTokenizedMessage,const TSharedRef<FTokenizedMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-743229"></a>

## FRigVMTreeContext::LogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 32 · prototype

```
void FRigVMTreeContext::LogMessage(const FText & InText) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741019)

<a id="sym-743230"></a>

## FRigVMTreeContext::LogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 33 · prototype

```
void FRigVMTreeContext::LogMessage(const FString & InString) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741020)

<a id="sym-743231"></a>

## FRigVMTreeContext::LogWarning

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 34 · prototype

```
void FRigVMTreeContext::LogWarning(const FText & InText) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741021)

<a id="sym-743232"></a>

## FRigVMTreeContext::LogWarning

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 35 · prototype

```
void FRigVMTreeContext::LogWarning(const FString & InString) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741022)

<a id="sym-743233"></a>

## FRigVMTreeContext::LogError

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 36 · prototype

```
void FRigVMTreeContext::LogError(const FText & InText) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741023)

<a id="sym-743234"></a>

## FRigVMTreeContext::LogError

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 37 · prototype

```
void FRigVMTreeContext::LogError(const FString & InString) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741024)

<a id="sym-743235"></a>

## FRigVMTreePhase::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 56 · prototype

```
FRigVMTreePhase::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreePhase,FRigVMTreeElement)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743236"></a>

## FRigVMTreePhase::GetID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 63 · function

```
int32 FRigVMTreePhase::GetID() const
```

AST · строки 63–66

```
65 Возвращает ID
```

<a id="sym-743237"></a>

## FRigVMTreePhase::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 68 · function

```
const FString & FRigVMTreePhase::GetName() const
```

Границы Ctags · строки 68–71

```
70 Возвращает Name
```

<a id="sym-743238"></a>

## FRigVMTreePhase::IsActive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 73 · function

```
bool FRigVMTreePhase::IsActive() const
```

AST · строки 73–76

```
75 Возвращает bIsActive
```

<a id="sym-743239"></a>

## FRigVMTreePhase::AllowsMultiSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 78 · function

```
bool FRigVMTreePhase::AllowsMultiSelection() const
```

AST · строки 78–81

```
80 Возвращает bAllowsMultiSelection
```

<a id="sym-743240"></a>

## FRigVMTreePhase::SetAllowsMultiSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 83 · function

```
void FRigVMTreePhase::SetAllowsMultiSelection(bool InAllowsMultiSelection)
```

Выполняет присваивание bAllowsMultiSelection из InAllowsMultiSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в bAllowsMultiSelection значение InAllowsMultiSelection
```

<a id="sym-743241"></a>

## FRigVMTreePhase::IsCancelButtonVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 88 · function

```
TAttribute<bool> & FRigVMTreePhase::IsCancelButtonVisible()
```

Границы Ctags · строки 88–91

```
90 Возвращает IsCancelButtonVisibleAttribute
```

<a id="sym-743242"></a>

## FRigVMTreePhase::IsCancelButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 93 · function

```
TAttribute<bool> & FRigVMTreePhase::IsCancelButtonEnabled()
```

Границы Ctags · строки 93–96

```
95 Возвращает IsCancelButtonEnabledAttribute
```

<a id="sym-743243"></a>

## FRigVMTreePhase::OnCancel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 98 · function

```
FReplyDelegate & FRigVMTreePhase::OnCancel()
```

Границы Ctags · строки 98–101

```
100 Возвращает OnCancelDelegate
```

<a id="sym-743244"></a>

## FRigVMTreePhase::Cancel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 103 · function

```
FReply FRigVMTreePhase::Cancel() const
```

AST · строки 103–110

```
105 Если (OnCancelDelegate.IsBound())
107   Возвращает OnCancelDelegate.Execute()
109 Возвращает FReply::Unhandled()
```

<a id="sym-743245"></a>

## FRigVMTreePhase::IsPrimaryButtonVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 112 · function

```
TAttribute<bool> & FRigVMTreePhase::IsPrimaryButtonVisible()
```

Границы Ctags · строки 112–115

```
114 Возвращает IsPrimaryButtonVisibleAttribute
```

<a id="sym-743246"></a>

## FRigVMTreePhase::IsPrimaryButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 117 · function

```
TAttribute<bool> & FRigVMTreePhase::IsPrimaryButtonEnabled()
```

Границы Ctags · строки 117–120

```
119 Возвращает IsPrimaryButtonEnabledAttribute
```

<a id="sym-743247"></a>

## FRigVMTreePhase::PrimaryButtonText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 122 · function

```
TAttribute<FText> & FRigVMTreePhase::PrimaryButtonText()
```

Границы Ctags · строки 122–125

```
124 Возвращает PrimaryButtonTextAttribute
```

<a id="sym-743248"></a>

## FRigVMTreePhase::OnPrimaryAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 127 · function

```
FReplyDelegate & FRigVMTreePhase::OnPrimaryAction()
```

Границы Ctags · строки 127–130

```
129 Возвращает OnPrimaryActionDelegate
```

<a id="sym-743249"></a>

## FRigVMTreePhase::PrimaryAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 132 · function

```
FReply FRigVMTreePhase::PrimaryAction() const
```

AST · строки 132–139

```
134 Если (OnPrimaryActionDelegate.IsBound())
136   Возвращает OnPrimaryActionDelegate.Execute()
138 Возвращает FReply::Unhandled()
```

<a id="sym-743250"></a>

## FRigVMTreePhase::GetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 141 · function

```
TSharedRef<FRigVMTreeContext> FRigVMTreePhase::GetContext() const
```

AST · строки 141–144

```
143 Возвращает Context
```

<a id="sym-743251"></a>

## FRigVMTreePhase::IncrementContextHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 146 · prototype

```
void FRigVMTreePhase::IncrementContextHash()
```

[Разбор связанной реализации](symbols-0742.md#sym-741026)

<a id="sym-743252"></a>

## FRigVMTreePhase::GetAllNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 148 · prototype

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreePhase::GetAllNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741027)

<a id="sym-743253"></a>

## FRigVMTreePhase::GetVisibleNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 150 · prototype

```
const TArray<TSharedRef<FRigVMTreeNode>> & FRigVMTreePhase::GetVisibleNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741028)

<a id="sym-743254"></a>

## FRigVMTreePhase::FindVisibleNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 152 · prototype

```
TSharedPtr<FRigVMTreeNode> FRigVMTreePhase::FindVisibleNode(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741032)

<a id="sym-743255"></a>

## FRigVMTreePhase::AddNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 154 · prototype

```
void FRigVMTreePhase::AddNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741029)

<a id="sym-743256"></a>

## FRigVMTreePhase::RemoveNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 155 · prototype

```
void FRigVMTreePhase::RemoveNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741030)

<a id="sym-743257"></a>

## FRigVMTreePhase::SetNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 156 · prototype

```
void FRigVMTreePhase::SetNodes(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes)
```

[Разбор связанной реализации](symbols-0742.md#sym-741031)

<a id="sym-743258"></a>

## FRigVMTreePhase::OnQueueTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 158 · function

```
FQueueTasksDelegate & FRigVMTreePhase::OnQueueTasks()
```

Границы Ctags · строки 158–161

```
160 Возвращает QueueTasksDelegate
```

<a id="sym-743259"></a>

## FRigVMTreePhase::QueueTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitContext.h, строка 163 · function

```
void FRigVMTreePhase::QueueTasks(const TArray<TSharedRef<FRigVMTreeTask>> & InTasks) const
```

AST · строки 163–166

```
165 Операция — (void)QueueTasksDelegate.ExecuteIfBound(InTasks)
```

<a id="sym-743260"></a>

## FRigVMTreeElement::GetType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 63 · function

```
FName FRigVMTreeElement::GetType() const
```

AST · строки 63–66

```
65 Возвращает Type
```

<a id="sym-743261"></a>

## FRigVMTreeElement::IsOfType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 68 · function

```
bool FRigVMTreeElement::IsOfType(const FName & InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда Type.

AST · строки 68–71

```
70 Возвращает InType == Type
```

<a id="sym-743262"></a>

## FRigVMTreeElement::IsA

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 74 · function

```
bool FRigVMTreeElement::IsA() const
```

Возвращает результат IsOfType с аргументами T::Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает IsOfType(T::Type)
```

<a id="sym-743263"></a>

## FRigVMTreeElement::~FRigVMTreeElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 79 · prototype

```
FRigVMTreeElement::~FRigVMTreeElement()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-743264"></a>

## FRigVMTreeElement::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 81 · function

```
void FRigVMTreeElement::Initialize()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-743265"></a>

## FRigVMTreeElement::FRigVMTreeElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitDefines.h, строка 86 · function

```
FRigVMTreeElement::FRigVMTreeElement()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-743266"></a>

## FRigVMTreeFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 18 · function

```
FRigVMTreeFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFilter,FRigVMTreeElement)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 18–23

```
22 Возвращает false
```

<a id="sym-743267"></a>

## FRigVMTreeFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 25 · function

```
bool FRigVMTreeFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-743268"></a>

## FRigVMTreeFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 30 · function

```
FText FRigVMTreeFilter::GetLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FText()
```

<a id="sym-743269"></a>

## FRigVMTreeFilter::GetToolTip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 35 · function

```
FText FRigVMTreeFilter::GetToolTip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FText()
```

<a id="sym-743270"></a>

## FRigVMTreeFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 40 · prototype

```
bool FRigVMTreeFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741033)

<a id="sym-743271"></a>

## FRigVMTreeFilter::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 42 · prototype

```
uint32 FRigVMTreeFilter::GetVisibleChildrenHash() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741034)

<a id="sym-743272"></a>

## FRigVMTreeFilter::IsEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 44 · function

```
bool FRigVMTreeFilter::IsEnabled() const
```

AST · строки 44–47

```
46 Возвращает bEnabled
```

<a id="sym-743273"></a>

## FRigVMTreeFilter::SetEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 49 · function

```
void FRigVMTreeFilter::SetEnabled(bool InEnabled)
```

Выполняет присваивание bEnabled из InEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bEnabled значение InEnabled
```

<a id="sym-743274"></a>

## FRigVMTreePathFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 65 · prototype

```
FRigVMTreePathFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreePathFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743275"></a>

## FRigVMTreePathFilter::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 69 · prototype

```
uint32 FRigVMTreePathFilter::GetVisibleChildrenHash() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741036)

<a id="sym-743276"></a>

## FRigVMTreePathFilter::GetFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 71 · function

```
const FString & FRigVMTreePathFilter::GetFilterText() const
```

Границы Ctags · строки 71–74

```
73 Возвращает FilterText
```

<a id="sym-743277"></a>

## FRigVMTreePathFilter::SetFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 75 · function

```
void FRigVMTreePathFilter::SetFilterText(const FString & InFilterText)
```

Выполняет присваивание FilterText из InFilterText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в FilterText значение InFilterText
```

<a id="sym-743278"></a>

## FRigVMTreeEngineContentFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 91 · function

```
FRigVMTreeEngineContentFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeEngineContentFilter,FRigVMTreeFilter)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 91–96

```
95 Возвращает true
```

<a id="sym-743279"></a>

## FRigVMTreeEngineContentFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 98 · function

```
bool FRigVMTreeEngineContentFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-743280"></a>

## FRigVMTreeEngineContentFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 103 · prototype

```
FText FRigVMTreeEngineContentFilter::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741037)

<a id="sym-743281"></a>

## FRigVMTreeEngineContentFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 105 · prototype

```
bool FRigVMTreeEngineContentFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741038)

<a id="sym-743282"></a>

## FRigVMTreeDeveloperContentFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 115 · function

```
FRigVMTreeDeveloperContentFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeDeveloperContentFilter,FRigVMTreeFilter)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 115–120

```
119 Возвращает true
```

<a id="sym-743283"></a>

## FRigVMTreeDeveloperContentFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 122 · function

```
bool FRigVMTreeDeveloperContentFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-743284"></a>

## FRigVMTreeDeveloperContentFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 127 · prototype

```
FText FRigVMTreeDeveloperContentFilter::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741039)

<a id="sym-743285"></a>

## FRigVMTreeDeveloperContentFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitFilter.h, строка 129 · prototype

```
bool FRigVMTreeDeveloperContentFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741040)

<a id="sym-743286"></a>

## FRigVMTreeNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 20 · function

```
FRigVMTreeNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeNode,FRigVMTreeElement)
```

Границы Ctags · строки 20–25

```
24 Пустое тело функции.
```

<a id="sym-743287"></a>

## FRigVMTreeNode::GetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 27 · function

```
const FString & FRigVMTreeNode::GetPath() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Path
```

<a id="sym-743288"></a>

## FRigVMTreeNode::GetAssetData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 32 · prototype

```
FAssetData FRigVMTreeNode::GetAssetData() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741041)

<a id="sym-743289"></a>

## FRigVMTreeNode::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 34 · function

```
URigVMBlueprint * FRigVMTreeNode::GetBlueprint() const
```

AST · строки 34–34

```
34 Возвращает Cast<URigVMBlueprint>(GetAsset()->GetObject())
```

<a id="sym-743290"></a>

## FRigVMTreeNode::GetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 35 · prototype

```
IRigVMEditorAssetInterface * FRigVMTreeNode::GetAsset() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741042)

<a id="sym-743291"></a>

## FRigVMTreeNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 37 · prototype

```
FText FRigVMTreeNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741043)

<a id="sym-743292"></a>

## FRigVMTreeNode::GetContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 39 · function

```
void FRigVMTreeNode::GetContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-743293"></a>

## FRigVMTreeNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 43 · function

```
bool FRigVMTreeNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-743294"></a>

## FRigVMTreeNode::GetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 48 · prototype

```
ECheckBoxState FRigVMTreeNode::GetCheckState() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741044)

<a id="sym-743295"></a>

## FRigVMTreeNode::SetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 50 · prototype

```
void FRigVMTreeNode::SetCheckState(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0742.md#sym-741045)

<a id="sym-743296"></a>

## FRigVMTreeNode::ResetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 51 · prototype

```
void FRigVMTreeNode::ResetCheckState()
```

[Разбор связанной реализации](symbols-0742.md#sym-741046)

<a id="sym-743297"></a>

## FRigVMTreeNode::ShouldExpandByDefault

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 53 · function

```
bool FRigVMTreeNode::ShouldExpandByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-743298"></a>

## FRigVMTreeNode::GetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 58 · function

```
const TArray<FRigVMTag> & FRigVMTreeNode::GetTags() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Tags
```

<a id="sym-743299"></a>

## FRigVMTreeNode::GetDepth

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 63 · prototype

```
int32 FRigVMTreeNode::GetDepth() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741047)

<a id="sym-743300"></a>

## FRigVMTreeNode::GetParent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 65 · function

```
TSharedPtr<FRigVMTreeNode> FRigVMTreeNode::GetParent() const
```

AST · строки 65–72

```
67 Если (Parent)
69   Возвращает Parent->ToSharedPtr()
71 Возвращает nullptr
```

<a id="sym-743301"></a>

## FRigVMTreeNode::GetRoot

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 74 · prototype

```
TSharedRef<FRigVMTreeNode> FRigVMTreeNode::GetRoot() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741048)

<a id="sym-743302"></a>

## FRigVMTreeNode::GetVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 76 · function

```
const TArray<TSharedRef<FRigVMTreeNode>> & FRigVMTreeNode::GetVisibleChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

Границы Ctags · строки 76–80

```
78 Вызывает UpdateVisibleChildren(InContext)
79 Возвращает VisibleChildren
```

<a id="sym-743303"></a>

## FRigVMTreeNode::GetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 82 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeNode::GetChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 82–86

```
84 Вызывает UpdateChildren(InContext)
85 Возвращает Children.Get(TArray<TSharedRef<FRigVMTreeNode>>())
```

<a id="sym-743304"></a>

## FRigVMTreeNode::HasVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 88 · function

```
bool FRigVMTreeNode::HasVisibleChildren() const
```

AST · строки 88–91

```
90 Возвращает !VisibleChildren.IsEmpty()
```

<a id="sym-743305"></a>

## FRigVMTreeNode::FindVisibleChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 93 · prototype

```
TSharedPtr<FRigVMTreeNode> FRigVMTreeNode::FindVisibleChild(const FString & InFullPath,const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741049)

<a id="sym-743306"></a>

## FRigVMTreeNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 95 · prototype

```
void FRigVMTreeNode::DirtyChildren()
```

[Разбор связанной реализации](symbols-0742.md#sym-741050)

<a id="sym-743307"></a>

## FRigVMTreeNode::DirtyVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 96 · prototype

```
void FRigVMTreeNode::DirtyVisibleChildren()
```

[Разбор связанной реализации](symbols-0742.md#sym-741051)

<a id="sym-743308"></a>

## FRigVMTreeNode::RequestRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 97 · prototype

```
void FRigVMTreeNode::RequestRefresh(bool bForce=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741053)

<a id="sym-743309"></a>

## FRigVMTreeNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 99 · function

```
const FSlateBrush * FRigVMTreeNode::GetIconAndTint(FLinearColor & OutColor) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–102

```
101 Возвращает nullptr
```

<a id="sym-743310"></a>

## FRigVMTreeNode::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 103 · prototype

```
const FSlateBrush * FRigVMTreeNode::GetBackgroundImage(bool bIsHovered,bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741054)

<a id="sym-743311"></a>

## FRigVMTreeNode::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 104 · prototype

```
FSlateColor FRigVMTreeNode::GetBackgroundColor(bool bIsHovered,bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741055)

<a id="sym-743312"></a>

## FRigVMTreeNode::IsLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 106 · prototype

```
bool FRigVMTreeNode::IsLoaded() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741056)

<a id="sym-743313"></a>

## FRigVMTreeNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 109 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 109–112

```
111 Возвращает Children.Get(TArray<TSharedRef<FRigVMTreeNode>>())
```

<a id="sym-743314"></a>

## FRigVMTreeNode::AddChildImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 113 · prototype

```
void FRigVMTreeNode::AddChildImpl(const TSharedRef<FRigVMTreeNode> & InChild) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741057)

<a id="sym-743315"></a>

## FRigVMTreeNode::UpdateChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 114 · prototype

```
void FRigVMTreeNode::UpdateChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741058)

<a id="sym-743316"></a>

## FRigVMTreeNode::UpdateVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 115 · prototype

```
void FRigVMTreeNode::UpdateVisibleChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741060)

<a id="sym-743317"></a>

## FRigVMTreeNode::DirtyVisibleParent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 116 · prototype

```
void FRigVMTreeNode::DirtyVisibleParent() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741052)

<a id="sym-743318"></a>

## FRigVMTreeNode::ContainsAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 117 · prototype

```
bool FRigVMTreeNode::ContainsAnyVisibleCheckedNode() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741063)

<a id="sym-743319"></a>

## FRigVMTreeNode::FindVisibleNodeInSet

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 119 · prototype

```
TSharedPtr<FRigVMTreeNode> FRigVMTreeNode::FindVisibleNodeInSet(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes,const FString & InPath,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741064)

<a id="sym-743320"></a>

## FRigVMTreeNode::DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 130 · prototype

```
FRigVMTreeNode::DECLARE_DELEGATE_OneParam(FRefreshDelegate,bool)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (FRefreshDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743321"></a>

## FRigVMTreeRootNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 147 · prototype

```
FRigVMTreeRootNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeRootNode,FRigVMTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743322"></a>

## FRigVMTreeRootNode::AddChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 151 · prototype

```
void FRigVMTreeRootNode::AddChild(const TSharedRef<FRigVMTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741066)

<a id="sym-743323"></a>

## FRigVMTreeRootNode::RemoveChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 152 · prototype

```
void FRigVMTreeRootNode::RemoveChild(const TSharedRef<FRigVMTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741067)

<a id="sym-743324"></a>

## FRigVMTreeRootNode::SetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 153 · prototype

```
void FRigVMTreeRootNode::SetChildren(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes)
```

[Разбор связанной реализации](symbols-0742.md#sym-741068)

<a id="sym-743325"></a>

## FRigVMTreeCategoryNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 163 · function

```
FRigVMTreeCategoryNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeCategoryNode,FRigVMTreeNode)
```

Границы Ctags · строки 163–168

```
167 Пустое тело функции.
```

<a id="sym-743326"></a>

## FRigVMTreeCategoryNode::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 170 · prototype

```
const FSlateBrush * FRigVMTreeCategoryNode::GetBackgroundImage(bool bIsHovered,bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741069)

<a id="sym-743327"></a>

## FRigVMTreeCategoryNode::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 171 · prototype

```
FSlateColor FRigVMTreeCategoryNode::GetBackgroundColor(bool bIsHovered,bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741070)

<a id="sym-743328"></a>

## FRigVMTreePackageNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 181 · prototype

```
FRigVMTreePackageNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreePackageNode,FRigVMTreeCategoryNode)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743329"></a>

## FRigVMTreePackageNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 185 · prototype

```
const FSlateBrush * FRigVMTreePackageNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741076)

<a id="sym-743330"></a>

## FRigVMTreePackageNode::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 186 · prototype

```
void FRigVMTreePackageNode::Initialize()
```

[Разбор связанной реализации](symbols-0742.md#sym-741072)

<a id="sym-743331"></a>

## FRigVMTreePackageNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 188 · prototype

```
FText FRigVMTreePackageNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741073)

<a id="sym-743332"></a>

## FRigVMTreePackageNode::IsLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 189 · prototype

```
bool FRigVMTreePackageNode::IsLoaded() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741074)

<a id="sym-743333"></a>

## FRigVMTreePackageNode::GetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 190 · prototype

```
const TArray<FRigVMTag> & FRigVMTreePackageNode::GetTags() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741075)

<a id="sym-743334"></a>

## FRigVMTreePackageNode::GetPackagePath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 192 · function

```
const FSoftObjectPath & FRigVMTreePackageNode::GetPackagePath() const
```

Границы Ctags · строки 192–192

```
192 Возвращает SoftObjectPath
```

<a id="sym-743335"></a>

## FRigVMTreePackageNode::HandleAssetLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitNode.h, строка 195 · prototype

```
void FRigVMTreePackageNode::HandleAssetLoaded(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0742.md#sym-741077)

<a id="sym-743336"></a>

## FRigVMTreeTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 19 · function

```
FRigVMTreeTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeTask,FRigVMTreeElement)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 19–24

```
23 Возвращает false
```

<a id="sym-743337"></a>

## FRigVMTreeTask::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 27 · function

```
URigVMBlueprint * FRigVMTreeTask::GetBlueprint(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-743338"></a>

## FRigVMTreeTask::GetRigVMAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 32 · function

```
FRigVMEditorAssetInterfacePtr FRigVMTreeTask::GetRigVMAsset(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–35

```
34 Возвращает nullptr
```

<a id="sym-743339"></a>

## FRigVMTreeTask::RequiresRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 37 · function

```
bool FRigVMTreeTask::RequiresRefresh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-743340"></a>

## FRigVMTreeTask::RequiresUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 42 · function

```
bool FRigVMTreeTask::RequiresUndo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-743341"></a>

## FRigVMTreeTask::GetAffectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 47 · function

```
TArray<FString> FRigVMTreeTask::GetAffectedNodes() const
```

AST · строки 47–50

```
49 Возвращает {}
```

<a id="sym-743342"></a>

## FRigVMTreeTask::SetEnableUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 52 · function

```
void FRigVMTreeTask::SetEnableUndo(bool bEnabled)
```

Выполняет присваивание bEnableUndo из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bEnableUndo значение bEnabled
```

<a id="sym-743343"></a>

## FRigVMTreeTask::IsUndoEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 57 · function

```
bool FRigVMTreeTask::IsUndoEnabled() const
```

AST · строки 57–60

```
59 Возвращает bEnableUndo
```

<a id="sym-743344"></a>

## FRigVMTreeLoadPackageForNodeTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 73 · prototype

```
FRigVMTreeLoadPackageForNodeTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeLoadPackageForNodeTask,FRigVMTreeTask)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743345"></a>

## FRigVMTreeLoadPackageForNodeTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 77 · prototype

```
bool FRigVMTreeLoadPackageForNodeTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741079)

<a id="sym-743346"></a>

## FRigVMTreeLoadPackageForNodeTask::RequiresRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 79 · function

```
bool FRigVMTreeLoadPackageForNodeTask::RequiresRefresh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-743347"></a>

## FRigVMCompileBlueprintTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 95 · prototype

```
FRigVMCompileBlueprintTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMCompileBlueprintTask,FRigVMTreeTask)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-743348"></a>

## FRigVMCompileBlueprintTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 99 · prototype

```
bool FRigVMCompileBlueprintTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741081)

<a id="sym-743349"></a>

## FRigVMCompileBlueprintTask::RequiresRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/RigVMTreeToolkitTask.h, строка 101 · function

```
bool FRigVMCompileBlueprintTask::RequiresRefresh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-743350"></a>

## SRigVMBulkEditDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 15 · function

```
SRigVMBulkEditDialog::SLATE_BEGIN_ARGS(SRigVMBulkEditDialog)
```

AST · строки 15–17

```
16 Инициализирует — : _WindowSize(1200.0f, 1000.0f)
17 Пустое тело функции.
```

<a id="sym-743351"></a>

## SRigVMBulkEditDialog::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 18 · prototype

```
SRigVMBulkEditDialog::SLATE_ARGUMENT(FVector2D,WindowSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743352"></a>

## SRigVMBulkEditDialog::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 20 · function

```
SRigVMBulkEditDialog::SLATE_END_ARGS()
```

Возвращает результат Widget->GetBulkEditWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–25

```
24 Возвращает Widget->GetBulkEditWidget()
```

<a id="sym-743353"></a>

## SRigVMBulkEditDialog::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 27 · function

```
void SRigVMBulkEditDialog::Construct(const FArguments & InArgs)
```

AST · строки 27–55

```
29 Записывает в Widget значение SArgumentNew(InArgs._WidgetArgs, InWidgetType)
30 Вызывает SWindow::Construct(SWindow::FArguments() .Title(this, &SRigVMBulkEditDialog::GetDialogTitle) .SizingRule( ESizingRule::UserSized ) .ClientSize(InArgs._WindowSize) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(2) [ GetBulkEditWidget() ] ] ] )
```

<a id="sym-743354"></a>

## SRigVMBulkEditDialog::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 57 · function

```
FText SRigVMBulkEditDialog::GetDialogTitle() const
```

AST · строки 57–60

```
59 Возвращает GetBulkEditWidget()->GetDialogTitle()
```

<a id="sym-743355"></a>

## SRigVMBulkEditDialog::ShowNormal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditDialog.h, строка 62 · function

```
void SRigVMBulkEditDialog::ShowNormal()
```

AST · строки 62–84

```
64 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelRegularWindow();
66 Если ( !ParentWindow.IsValid() )
69   Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
71     Объявляет — const IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
72     Записывает в ParentWindow значение MainFrame.GetParentWindow()
76 Если (ParentWindow.IsValid())
78   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(SharedThis(this), ParentWindow.ToSharedRef(), true)
80 Иначе
82   Вызывает FSlateApplication::Get().AddWindow(SharedThis(this), true)
```

<a id="sym-743356"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPhaseActivated,TSharedRef<FRigVMTreePhase>)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPhaseActivated,TSharedRef<FRigVMTreePhase>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743357"></a>

## SRigVMBulkEditWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 20 · function

```
SRigVMBulkEditWidget::SLATE_BEGIN_ARGS(SRigVMBulkEditWidget)
```

AST · строки 20–25

```
21 Инициализирует — : _EnableUndo(false) , _CloseOnSuccess(false) , _PhaseToActivate(INDEX_NONE) , _BulkEditConfirmIniField(TEXT("BulkEdit_Warning"))
25 Пустое тело функции.
```

<a id="sym-743358"></a>

## SRigVMBulkEditWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 26 · prototype

```
SRigVMBulkEditWidget::SLATE_ARGUMENT(bool,EnableUndo)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743359"></a>

## SRigVMBulkEditWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 44 · prototype

```
UE_API void SRigVMBulkEditWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741083)

<a id="sym-743360"></a>

## SRigVMBulkEditWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 46 · prototype

```
UE_API void SRigVMBulkEditWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741086)

<a id="sym-743361"></a>

## SRigVMBulkEditWidget::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 48 · prototype

```
UE_API FText SRigVMBulkEditWidget::GetDialogTitle() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741091)

<a id="sym-743362"></a>

## SRigVMBulkEditWidget::QueueTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 50 · prototype

```
UE_API void SRigVMBulkEditWidget::QueueTasks(const TArray<TSharedRef<FRigVMTreeTask>> & InTasks)
```

[Разбор связанной реализации](symbols-0742.md#sym-741109)

<a id="sym-743363"></a>

## SRigVMBulkEditWidget::CancelTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 51 · prototype

```
UE_API void SRigVMBulkEditWidget::CancelTasks()
```

[Разбор связанной реализации](symbols-0742.md#sym-741111)

<a id="sym-743364"></a>

## SRigVMBulkEditWidget::GetBulkEditWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 53 · function

```
TSharedRef<SRigVMBulkEditWidget> SRigVMBulkEditWidget::GetBulkEditWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SharedThis(this)
```

<a id="sym-743365"></a>

## SRigVMBulkEditWidget::GetTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 58 · function

```
TSharedPtr<SRigVMChangesTreeView> SRigVMBulkEditWidget::GetTreeView()
```

AST · строки 58–61

```
60 Возвращает TreeView
```

<a id="sym-743366"></a>

## SRigVMBulkEditWidget::GetLogWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 63 · function

```
TSharedPtr<SRigVMLogWidget> SRigVMBulkEditWidget::GetLogWidget()
```

AST · строки 63–66

```
65 Возвращает BulkEditLogWidget
```

<a id="sym-743367"></a>

## SRigVMBulkEditWidget::GetActivePhasePtr

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 68 · prototype

```
UE_API TSharedPtr<FRigVMTreePhase> SRigVMBulkEditWidget::GetActivePhasePtr() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741112)

<a id="sym-743368"></a>

## SRigVMBulkEditWidget::GetActivePhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 69 · prototype

```
UE_API TSharedRef<FRigVMTreePhase> SRigVMBulkEditWidget::GetActivePhase() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741113)

<a id="sym-743369"></a>

## SRigVMBulkEditWidget::FindPhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 70 · prototype

```
UE_API TSharedPtr<FRigVMTreePhase> SRigVMBulkEditWidget::FindPhase(int32 InID) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741114)

<a id="sym-743370"></a>

## SRigVMBulkEditWidget::ActivatePhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 71 · prototype

```
UE_API bool SRigVMBulkEditWidget::ActivatePhase(int32 InID)
```

[Разбор связанной реализации](symbols-0742.md#sym-741115)

<a id="sym-743371"></a>

## SRigVMBulkEditWidget::GetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 72 · prototype

```
UE_API TSharedRef<FRigVMTreeContext> SRigVMBulkEditWidget::GetContext() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741116)

<a id="sym-743372"></a>

## SRigVMBulkEditWidget::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 74 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMBulkEditWidget::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741117)

<a id="sym-743373"></a>

## SRigVMBulkEditWidget::HasAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 75 · prototype

```
UE_API bool SRigVMBulkEditWidget::HasAnyVisibleCheckedNode() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741118)

<a id="sym-743374"></a>

## SRigVMBulkEditWidget::GetCheckedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 76 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMBulkEditWidget::GetCheckedNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741119)

<a id="sym-743375"></a>

## SRigVMBulkEditWidget::OnBackButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 78 · prototype

```
UE_API FReply SRigVMBulkEditWidget::OnBackButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741100)

<a id="sym-743376"></a>

## SRigVMBulkEditWidget::OnCancelButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 79 · prototype

```
UE_API FReply SRigVMBulkEditWidget::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741103)

<a id="sym-743377"></a>

## SRigVMBulkEditWidget::OnPrimaryButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 80 · prototype

```
UE_API FReply SRigVMBulkEditWidget::OnPrimaryButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741108)

<a id="sym-743378"></a>

## SRigVMBulkEditWidget::CloseDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 82 · prototype

```
UE_API void SRigVMBulkEditWidget::CloseDialog()
```

[Разбор связанной реализации](symbols-0742.md#sym-741097)

<a id="sym-743379"></a>

## SRigVMBulkEditWidget::AreTasksInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 98 · prototype

```
UE_API bool SRigVMBulkEditWidget::AreTasksInProgress() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741092)

<a id="sym-743380"></a>

## SRigVMBulkEditWidget::GetTasksProgressVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 99 · prototype

```
UE_API EVisibility SRigVMBulkEditWidget::GetTasksProgressVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741093)

<a id="sym-743381"></a>

## SRigVMBulkEditWidget::GetTasksProgressPercentage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 100 · prototype

```
UE_API TOptional<float> SRigVMBulkEditWidget::GetTasksProgressPercentage() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741094)

<a id="sym-743382"></a>

## SRigVMBulkEditWidget::OnLogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 102 · prototype

```
UE_API void SRigVMBulkEditWidget::OnLogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741095)

<a id="sym-743383"></a>

## SRigVMBulkEditWidget::OnScriptException

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 103 · prototype

```
UE_API void SRigVMBulkEditWidget::OnScriptException(ELogVerbosity::Type InVerbosity,const TCHAR * InMessage,const TCHAR * InStackMessage)
```

[Разбор связанной реализации](symbols-0742.md#sym-741096)

<a id="sym-743384"></a>

## SRigVMBulkEditWidget::GetBackButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 114 · prototype

```
UE_API EVisibility SRigVMBulkEditWidget::GetBackButtonVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741098)

<a id="sym-743385"></a>

## SRigVMBulkEditWidget::IsBackButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 115 · prototype

```
UE_API bool SRigVMBulkEditWidget::IsBackButtonEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741099)

<a id="sym-743386"></a>

## SRigVMBulkEditWidget::GetCancelButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 116 · prototype

```
UE_API EVisibility SRigVMBulkEditWidget::GetCancelButtonVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741101)

<a id="sym-743387"></a>

## SRigVMBulkEditWidget::IsCancelButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 117 · prototype

```
UE_API bool SRigVMBulkEditWidget::IsCancelButtonEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741102)

<a id="sym-743388"></a>

## SRigVMBulkEditWidget::GetPrimaryButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 118 · prototype

```
UE_API EVisibility SRigVMBulkEditWidget::GetPrimaryButtonVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741104)

<a id="sym-743389"></a>

## SRigVMBulkEditWidget::IsPrimaryButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 119 · prototype

```
UE_API bool SRigVMBulkEditWidget::IsPrimaryButtonEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741105)

<a id="sym-743390"></a>

## SRigVMBulkEditWidget::GetPrimaryButtonText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 120 · prototype

```
UE_API FText SRigVMBulkEditWidget::GetPrimaryButtonText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741106)

<a id="sym-743391"></a>

## SRigVMBulkEditWidget::IsReadyToClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMBulkEditWidget.h, строка 121 · prototype

```
UE_API bool SRigVMBulkEditWidget::IsReadyToClose() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741107)

<a id="sym-743392"></a>

## SRigVMChangesTreeRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 22 · function

```
SRigVMChangesTreeRow::SLATE_BEGIN_ARGS(SRigVMChangesTreeRow)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-743393"></a>

## SRigVMChangesTreeRow::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 24 · prototype

```
SRigVMChangesTreeRow::SLATE_ARGUMENT(TSharedPtr<FRigVMTreeNode>,Node)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743394"></a>

## SRigVMChangesTreeRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 29 · prototype

```
UE_API void SRigVMChangesTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0742.md#sym-741121)

<a id="sym-743395"></a>

## SRigVMChangesTreeRow::GetCheckBoxVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 33 · prototype

```
UE_API EVisibility SRigVMChangesTreeRow::GetCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741133)

<a id="sym-743396"></a>

## SRigVMChangesTreeRow::GetCheckBoxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 34 · prototype

```
UE_API ECheckBoxState SRigVMChangesTreeRow::GetCheckBoxState() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741134)

<a id="sym-743397"></a>

## SRigVMChangesTreeRow::OnCheckBoxStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 35 · prototype

```
UE_API void SRigVMChangesTreeRow::OnCheckBoxStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0742.md#sym-741135)

<a id="sym-743398"></a>

## SRigVMChangesTreeRow::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 36 · prototype

```
UE_API const FSlateBrush * SRigVMChangesTreeRow::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741122)

<a id="sym-743399"></a>

## SRigVMChangesTreeRow::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 37 · prototype

```
UE_API FSlateColor SRigVMChangesTreeRow::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741123)

<a id="sym-743400"></a>

## SRigVMChangesTreeRow::GetIndentWidth

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 38 · prototype

```
UE_API FOptionalSize SRigVMChangesTreeRow::GetIndentWidth() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741124)

<a id="sym-743401"></a>

## SRigVMChangesTreeRow::GetTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 39 · prototype

```
UE_API FSlateColor SRigVMChangesTreeRow::GetTextColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741125)

<a id="sym-743402"></a>

## SRigVMChangesTreeRow::GetIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 40 · prototype

```
UE_API const FSlateBrush * SRigVMChangesTreeRow::GetIcon() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741126)

<a id="sym-743403"></a>

## SRigVMChangesTreeRow::GetIconColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 41 · prototype

```
UE_API FSlateColor SRigVMChangesTreeRow::GetIconColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741127)

<a id="sym-743404"></a>

## SRigVMChangesTreeRow::GetExpanderImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 42 · prototype

```
UE_API const FSlateBrush * SRigVMChangesTreeRow::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741128)

<a id="sym-743405"></a>

## SRigVMChangesTreeRow::OnExpanderMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 43 · prototype

```
UE_API FReply SRigVMChangesTreeRow::OnExpanderMouseButtonDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741129)

<a id="sym-743406"></a>

## SRigVMChangesTreeRow::GetExpanderVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 44 · prototype

```
UE_API EVisibility SRigVMChangesTreeRow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741130)

<a id="sym-743407"></a>

## SRigVMChangesTreeRow::GetVariantTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 45 · prototype

```
UE_API TArray<FRigVMTag> SRigVMChangesTreeRow::GetVariantTags() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741131)

<a id="sym-743408"></a>

## SRigVMChangesTreeRow::RequestRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 46 · prototype

```
UE_API void SRigVMChangesTreeRow::RequestRefresh(bool bForce)
```

[Разбор связанной реализации](symbols-0742.md#sym-741132)

<a id="sym-743409"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 53 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnRigVMTreeNodeSelected,TSharedRef<FRigVMTreeNode>)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnRigVMTreeNodeSelected,TSharedRef<FRigVMTreeNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743410"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 54 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnRigVMTreeNodeDoubleClicked,TSharedRef<FRigVMTreeNode>)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnRigVMTreeNodeDoubleClicked,TSharedRef<FRigVMTreeNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743411"></a>

## SRigVMChangesTreeView::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 59 · function

```
SRigVMChangesTreeView::SLATE_BEGIN_ARGS(SRigVMChangesTreeView)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-743412"></a>

## SRigVMChangesTreeView::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 61 · prototype

```
SRigVMChangesTreeView::SLATE_ATTRIBUTE(TSharedPtr<FRigVMTreePhase>,Phase)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-743413"></a>

## SRigVMChangesTreeView::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 68 · prototype

```
UE_API void SRigVMChangesTreeView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741137)

<a id="sym-743414"></a>

## SRigVMChangesTreeView::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 70 · prototype

```
UE_API void SRigVMChangesTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741139)

<a id="sym-743415"></a>

## SRigVMChangesTreeView::GetPathFilterVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 72 · prototype

```
UE_API EVisibility SRigVMChangesTreeView::GetPathFilterVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741155)

<a id="sym-743416"></a>

## SRigVMChangesTreeView::OnPathFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 73 · prototype

```
UE_API void SRigVMChangesTreeView::OnPathFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741156)

<a id="sym-743417"></a>

## SRigVMChangesTreeView::OnPathFilterTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 74 · prototype

```
UE_API void SRigVMChangesTreeView::OnPathFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741157)

<a id="sym-743418"></a>

## SRigVMChangesTreeView::RequestRefresh_AnyThread

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 76 · prototype

```
UE_API void SRigVMChangesTreeView::RequestRefresh_AnyThread(bool bForce=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741159)

<a id="sym-743419"></a>

## SRigVMChangesTreeView::RefreshFilteredNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 77 · prototype

```
UE_API void SRigVMChangesTreeView::RefreshFilteredNodes(bool bForce=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741160)

<a id="sym-743420"></a>

## SRigVMChangesTreeView::RefreshFilteredNodesIfRequired

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 78 · prototype

```
UE_API void SRigVMChangesTreeView::RefreshFilteredNodesIfRequired()
```

[Разбор связанной реализации](symbols-0742.md#sym-741161)

<a id="sym-743421"></a>

## SRigVMChangesTreeView::OnPhaseChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 80 · prototype

```
UE_API void SRigVMChangesTreeView::OnPhaseChanged()
```

[Разбор связанной реализации](symbols-0742.md#sym-741162)

<a id="sym-743422"></a>

## SRigVMChangesTreeView::SetSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 81 · prototype

```
UE_API void SRigVMChangesTreeView::SetSelection(const TSharedPtr<FRigVMTreeNode> & InNode,bool bRequestScrollIntoView=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741163)

<a id="sym-743423"></a>

## SRigVMChangesTreeView::GetTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 83 · function

```
TSharedPtr<STreeView<TSharedRef<FRigVMTreeNode>>> SRigVMChangesTreeView::GetTreeView()
```

AST · строки 83–86

```
85 Возвращает TreeView
```

<a id="sym-743424"></a>

## SRigVMChangesTreeView::GetPhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 88 · prototype

```
UE_API TSharedRef<FRigVMTreePhase> SRigVMChangesTreeView::GetPhase() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741164)

<a id="sym-743425"></a>

## SRigVMChangesTreeView::GetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 89 · prototype

```
UE_API TSharedRef<FRigVMTreeContext> SRigVMChangesTreeView::GetContext() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741165)

<a id="sym-743426"></a>

## SRigVMChangesTreeView::GetPathFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 90 · prototype

```
UE_API TSharedPtr<FRigVMTreePathFilter> SRigVMChangesTreeView::GetPathFilter() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741166)

<a id="sym-743427"></a>

## SRigVMChangesTreeView::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 92 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMChangesTreeView::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741167)

<a id="sym-743428"></a>

## SRigVMChangesTreeView::HasAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 93 · prototype

```
UE_API bool SRigVMChangesTreeView::HasAnyVisibleCheckedNode() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741168)

<a id="sym-743429"></a>

## SRigVMChangesTreeView::GetCheckedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 94 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMChangesTreeView::GetCheckedNodes() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741169)

<a id="sym-743430"></a>

## SRigVMChangesTreeView::GetPathFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 101 · prototype

```
UE_API FText SRigVMChangesTreeView::GetPathFilterText()
```

[Разбор связанной реализации](symbols-0742.md#sym-741158)

<a id="sym-743431"></a>

## SRigVMChangesTreeView::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 113 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMChangesTreeView::MakeTreeRowWidget(TSharedRef<FRigVMTreeNode> InNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741140)

<a id="sym-743432"></a>

## SRigVMChangesTreeView::GetChildrenForNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 115 · prototype

```
UE_API void SRigVMChangesTreeView::GetChildrenForNode(TSharedRef<FRigVMTreeNode> InNode,TArray<TSharedRef<FRigVMTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741141)

<a id="sym-743433"></a>

## SRigVMChangesTreeView::OnSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 116 · prototype

```
UE_API void SRigVMChangesTreeView::OnSelectionChanged(TSharedPtr<FRigVMTreeNode> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741142)

<a id="sym-743434"></a>

## SRigVMChangesTreeView::OnTreeElementDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 117 · prototype

```
UE_API void SRigVMChangesTreeView::OnTreeElementDoubleClicked(TSharedRef<FRigVMTreeNode> InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741143)

<a id="sym-743435"></a>

## SRigVMChangesTreeView::GetSelectionMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 118 · prototype

```
UE_API ESelectionMode::Type SRigVMChangesTreeView::GetSelectionMode() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741144)

<a id="sym-743436"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 120 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMChangesTreeView::OnGetNodeContextMenuContent()
```

[Разбор связанной реализации](symbols-0742.md#sym-741145)

<a id="sym-743437"></a>

## SRigVMChangesTreeView::GetSettingsButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 122 · prototype

```
UE_API EVisibility SRigVMChangesTreeView::GetSettingsButtonVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741150)

<a id="sym-743438"></a>

## SRigVMChangesTreeView::OnSettingsButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMChangesTreeView.h, строка 123 · prototype

```
UE_API FReply SRigVMChangesTreeView::OnSettingsButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741152)

<a id="sym-743439"></a>

## FRigVMGraphExplorerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 36 · prototype

```
FRigVMGraphExplorerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FRigVMExplorerDragDropOp,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-743440"></a>

## FRigVMGraphExplorerDragDropOp::New

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 40 · prototype

```
TSharedRef<FRigVMGraphExplorerDragDropOp> FRigVMGraphExplorerDragDropOp::New(const FRigVMExplorerElementKey & InElement,FRigVMEditorAssetInterfacePtr InBlueprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-743441"></a>

## FRigVMGraphExplorerDragDropOp::GetElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 42 · function

```
const FRigVMExplorerElementKey & FRigVMGraphExplorerDragDropOp::GetElement() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Element
```

<a id="sym-743442"></a>

## FRigVMGraphExplorerDragDropOp::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 48 · function

```
TObjectPtr<URigVMBlueprint> FRigVMGraphExplorerDragDropOp::GetBlueprint() const
```

AST · строки 48–51

```
50 Возвращает Cast<URigVMBlueprint>(GetRigVMAssetInterface().GetObject())
```

<a id="sym-743443"></a>

## FRigVMGraphExplorerDragDropOp::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 53 · function

```
FRigVMEditorAssetInterfacePtr FRigVMGraphExplorerDragDropOp::GetRigVMAssetInterface() const
```

AST · строки 53–56

```
55 Возвращает SourceBlueprint
```

<a id="sym-743444"></a>

## FRigVMGraphExplorerDragDropOp::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 58 · prototype

```
void FRigVMGraphExplorerDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0742.md#sym-741173)

<a id="sym-743445"></a>

## FRigVMGraphExplorerDragDropOp::DroppedOnPanel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 60 · prototype

```
FReply FRigVMGraphExplorerDragDropOp::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-0742.md#sym-741174)

<a id="sym-743446"></a>

## FRigVMGraphExplorerDragDropOp::DroppedOnPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 61 · prototype

```
FReply FRigVMGraphExplorerDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0742.md#sym-741175)

<a id="sym-743447"></a>

## FRigVMEditorGraphExplorerCommands::FRigVMEditorGraphExplorerCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 72 · prototype

```
FRigVMEditorGraphExplorerCommands::FRigVMEditorGraphExplorerCommands()
```

[Разбор связанной реализации](symbols-0742.md#sym-741176)

<a id="sym-743448"></a>

## FRigVMEditorGraphExplorerCommands::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 88 · prototype

```
void FRigVMEditorGraphExplorerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0742.md#sym-741177)

<a id="sym-743449"></a>

## SRigVMEditorGraphExplorer::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 97 · function

```
SRigVMEditorGraphExplorer::SLATE_BEGIN_ARGS(SRigVMEditorGraphExplorer)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-743450"></a>

## SRigVMEditorGraphExplorer::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 98 · prototype

```
SRigVMEditorGraphExplorer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743451"></a>

## SRigVMEditorGraphExplorer::Refresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 103 · prototype

```
void SRigVMEditorGraphExplorer::Refresh()
```

[Разбор связанной реализации](symbols-0742.md#sym-741179)

Комментарий исходника

```
Refresh the graph action menu.
```

<a id="sym-743452"></a>

## SRigVMEditorGraphExplorer::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 106 · prototype

```
void SRigVMEditorGraphExplorer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741180)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-743453"></a>

## SRigVMEditorGraphExplorer::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 107 · prototype

```
FReply SRigVMEditorGraphExplorer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741185)

<a id="sym-743454"></a>

## SRigVMEditorGraphExplorer::SetLastPinTypeUsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 109 · function

```
void SRigVMEditorGraphExplorer::SetLastPinTypeUsed(const FEdGraphPinType & InType)
```

Выполняет присваивание LastPinType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в LastPinType значение InType
```

<a id="sym-743455"></a>

## SRigVMEditorGraphExplorer::GetLastPinTypeUsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 110 · function

```
FEdGraphPinType SRigVMEditorGraphExplorer::GetLastPinTypeUsed() const
```

AST · строки 110–110

```
110 Возвращает LastPinType
```

<a id="sym-743456"></a>

## SRigVMEditorGraphExplorer::GetSelectedVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 112 · prototype

```
FName SRigVMEditorGraphExplorer::GetSelectedVariableName() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741181)

<a id="sym-743457"></a>

## SRigVMEditorGraphExplorer::GetSelectedType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 113 · prototype

```
ERigVMExplorerElementType::Type SRigVMEditorGraphExplorer::GetSelectedType() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741182)

<a id="sym-743458"></a>

## SRigVMEditorGraphExplorer::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 115 · prototype

```
void SRigVMEditorGraphExplorer::ClearSelection()
```

[Разбор связанной реализации](symbols-0742.md#sym-741183)

<a id="sym-743459"></a>

## SRigVMEditorGraphExplorer::GetEdGraphNodeFunctionRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 118 · function

```
const TSharedPtr<FRigVMEdGraphNodeRegistry> & SRigVMEditorGraphExplorer::GetEdGraphNodeFunctionRegistry() const
```

Границы Ctags · строки 118–118

```
118 Возвращает EdGraphNodeFunctionRegistry
```

<a id="sym-743460"></a>

## SRigVMEditorGraphExplorer::GetEdGraphNodeVariableRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 121 · function

```
const TSharedPtr<FRigVMEdGraphNodeRegistry> & SRigVMEditorGraphExplorer::GetEdGraphNodeVariableRegistry() const
```

Границы Ctags · строки 121–121

```
121 Возвращает EdGraphNodeVariableRegistry
```

<a id="sym-743461"></a>

## SRigVMEditorGraphExplorer::HandleGraphModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 123 · prototype

```
void SRigVMEditorGraphExplorer::HandleGraphModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0742.md#sym-741184)

<a id="sym-743462"></a>

## SRigVMEditorGraphExplorer::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 133 · prototype

```
void SRigVMEditorGraphExplorer::RegisterCommands()
```

[Разбор связанной реализации](symbols-0742.md#sym-741186)

<a id="sym-743463"></a>

## SRigVMEditorGraphExplorer::CreateWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 134 · prototype

```
void SRigVMEditorGraphExplorer::CreateWidgets()
```

[Разбор связанной реализации](symbols-0742.md#sym-741187)

<a id="sym-743464"></a>

## SRigVMEditorGraphExplorer::CreateAddNewMenuWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 137 · prototype

```
TSharedRef<SWidget> SRigVMEditorGraphExplorer::CreateAddNewMenuWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741189)

Комментарий исходника

```
Add new menu
```

<a id="sym-743465"></a>

## SRigVMEditorGraphExplorer::BuildAddNewMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 138 · prototype

```
void SRigVMEditorGraphExplorer::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0742.md#sym-741190)

<a id="sym-743466"></a>

## SRigVMEditorGraphExplorer::GetRootGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 140 · prototype

```
TArray<const URigVMGraph * > SRigVMEditorGraphExplorer::GetRootGraphs() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741191)

<a id="sym-743467"></a>

## SRigVMEditorGraphExplorer::GetChildrenGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 141 · prototype

```
TArray<const URigVMGraph * > SRigVMEditorGraphExplorer::GetChildrenGraphs(const FString & InParentGraphPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741192)

<a id="sym-743468"></a>

## SRigVMEditorGraphExplorer::GetEventNodesInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 142 · prototype

```
TArray<URigVMNode * > SRigVMEditorGraphExplorer::GetEventNodesInGraph(const FString & InParentGraphPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741193)

<a id="sym-743469"></a>

## SRigVMEditorGraphExplorer::GetFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 143 · prototype

```
TArray<URigVMLibraryNode * > SRigVMEditorGraphExplorer::GetFunctions() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741194)

<a id="sym-743470"></a>

## SRigVMEditorGraphExplorer::GetVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 144 · prototype

```
TArray<FRigVMGraphVariableDescription> SRigVMEditorGraphExplorer::GetVariables() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741195)

<a id="sym-743471"></a>

## SRigVMEditorGraphExplorer::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 145 · prototype

```
TArray<FRigVMGraphVariableDescription> SRigVMEditorGraphExplorer::GetLocalVariables() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741196)

<a id="sym-743472"></a>

## SRigVMEditorGraphExplorer::GetGraphDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 146 · prototype

```
FText SRigVMEditorGraphExplorer::GetGraphDisplayName(const FString & InGraphPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741197)

<a id="sym-743473"></a>

## SRigVMEditorGraphExplorer::GetEventDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 147 · prototype

```
FText SRigVMEditorGraphExplorer::GetEventDisplayName(const FString & InNodePath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741198)

<a id="sym-743474"></a>

## SRigVMEditorGraphExplorer::GetGraphIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 148 · prototype

```
const FSlateBrush * SRigVMEditorGraphExplorer::GetGraphIcon(const FString & InGraphPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741199)

<a id="sym-743475"></a>

## SRigVMEditorGraphExplorer::GetGraphTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 149 · prototype

```
FText SRigVMEditorGraphExplorer::GetGraphTooltip(const FString & InGraphPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741200)

<a id="sym-743476"></a>

## SRigVMEditorGraphExplorer::OnGraphClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 150 · prototype

```
void SRigVMEditorGraphExplorer::OnGraphClicked(const FString & InGraphPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741201)

<a id="sym-743477"></a>

## SRigVMEditorGraphExplorer::OnEventClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 151 · prototype

```
void SRigVMEditorGraphExplorer::OnEventClicked(const FString & InEventPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741202)

<a id="sym-743478"></a>

## SRigVMEditorGraphExplorer::OnFunctionClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 152 · prototype

```
void SRigVMEditorGraphExplorer::OnFunctionClicked(const FString & InFunctionPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741203)

<a id="sym-743479"></a>

## SRigVMEditorGraphExplorer::OnVariableClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 153 · prototype

```
void SRigVMEditorGraphExplorer::OnVariableClicked(const FRigVMExplorerElementKey & InVariable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741204)

<a id="sym-743480"></a>

## SRigVMEditorGraphExplorer::OnGraphDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 154 · prototype

```
void SRigVMEditorGraphExplorer::OnGraphDoubleClicked(const FString & InGraphPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741205)

<a id="sym-743481"></a>

## SRigVMEditorGraphExplorer::OnEventDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 155 · prototype

```
void SRigVMEditorGraphExplorer::OnEventDoubleClicked(const FString & InEventPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741206)

<a id="sym-743482"></a>

## SRigVMEditorGraphExplorer::OnFunctionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 156 · prototype

```
void SRigVMEditorGraphExplorer::OnFunctionDoubleClicked(const FString & InFunctionPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741207)

<a id="sym-743483"></a>

## SRigVMEditorGraphExplorer::OnSetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 157 · prototype

```
bool SRigVMEditorGraphExplorer::OnSetFunctionCategory(const FString & InFunctionPath,const FString & InCategory)
```

[Разбор связанной реализации](symbols-0742.md#sym-741208)

<a id="sym-743484"></a>

## SRigVMEditorGraphExplorer::OnGetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 158 · prototype

```
FString SRigVMEditorGraphExplorer::OnGetFunctionCategory(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741209)

<a id="sym-743485"></a>

## SRigVMEditorGraphExplorer::OnGetFunctionTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 159 · prototype

```
FText SRigVMEditorGraphExplorer::OnGetFunctionTooltip(const FString & InFunctionPath) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741210)

<a id="sym-743486"></a>

## SRigVMEditorGraphExplorer::OnGetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 160 · prototype

```
FText SRigVMEditorGraphExplorer::OnGetVariableTooltip(const FString & InVariable) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741211)

<a id="sym-743487"></a>

## SRigVMEditorGraphExplorer::OnSetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 161 · prototype

```
bool SRigVMEditorGraphExplorer::OnSetVariableCategory(const FString & InVariable,const FString & InCategory)
```

[Разбор связанной реализации](symbols-0742.md#sym-741212)

<a id="sym-743488"></a>

## SRigVMEditorGraphExplorer::OnGetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 162 · prototype

```
FString SRigVMEditorGraphExplorer::OnGetVariableCategory(const FString & InVariable) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741213)

<a id="sym-743489"></a>

## SRigVMEditorGraphExplorer::OnGetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 163 · prototype

```
FEdGraphPinType SRigVMEditorGraphExplorer::OnGetVariablePinType(const FRigVMExplorerElementKey & InVariable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741214)

<a id="sym-743490"></a>

## SRigVMEditorGraphExplorer::OnSetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 164 · prototype

```
bool SRigVMEditorGraphExplorer::OnSetVariablePinType(const FRigVMExplorerElementKey & InVariable,const FEdGraphPinType & InType)
```

[Разбор связанной реализации](symbols-0742.md#sym-741215)

<a id="sym-743491"></a>

## SRigVMEditorGraphExplorer::OnIsVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 165 · prototype

```
bool SRigVMEditorGraphExplorer::OnIsVariablePublic(const FString & InVariableName) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741216)

<a id="sym-743492"></a>

## SRigVMEditorGraphExplorer::OnToggleVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 166 · prototype

```
bool SRigVMEditorGraphExplorer::OnToggleVariablePublic(const FString & InVariableName) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741217)

<a id="sym-743493"></a>

## SRigVMEditorGraphExplorer::IsFunctionFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 167 · prototype

```
bool SRigVMEditorGraphExplorer::IsFunctionFocused() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741218)

<a id="sym-743494"></a>

## SRigVMEditorGraphExplorer::GetCustomPinFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 168 · prototype

```
TArray<TSharedPtr<IPinTypeSelectorFilter>> SRigVMEditorGraphExplorer::GetCustomPinFilters() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741219)

<a id="sym-743495"></a>

## SRigVMEditorGraphExplorer::OnContextMenuOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 170 · prototype

```
TSharedPtr<SWidget> SRigVMEditorGraphExplorer::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0742.md#sym-741220)

<a id="sym-743496"></a>

## SRigVMEditorGraphExplorer::OnDragDetected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 171 · prototype

```
FReply SRigVMEditorGraphExplorer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741221)

<a id="sym-743497"></a>

## SRigVMEditorGraphExplorer::OnCopy

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 173 · prototype

```
void SRigVMEditorGraphExplorer::OnCopy()
```

[Разбор связанной реализации](symbols-0742.md#sym-741222)

<a id="sym-743498"></a>

## SRigVMEditorGraphExplorer::CanCopy

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 174 · prototype

```
bool SRigVMEditorGraphExplorer::CanCopy() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741223)

<a id="sym-743499"></a>

## SRigVMEditorGraphExplorer::OnCut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 175 · prototype

```
void SRigVMEditorGraphExplorer::OnCut()
```

[Разбор связанной реализации](symbols-0742.md#sym-741224)

<a id="sym-743500"></a>

## SRigVMEditorGraphExplorer::CanCut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 176 · prototype

```
bool SRigVMEditorGraphExplorer::CanCut() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741225)

<a id="sym-743501"></a>

## SRigVMEditorGraphExplorer::OnDuplicate

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 177 · prototype

```
void SRigVMEditorGraphExplorer::OnDuplicate()
```

[Разбор связанной реализации](symbols-0742.md#sym-741226)

<a id="sym-743502"></a>

## SRigVMEditorGraphExplorer::CanDuplicate

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 178 · prototype

```
bool SRigVMEditorGraphExplorer::CanDuplicate() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741227)

<a id="sym-743503"></a>

## SRigVMEditorGraphExplorer::OnPasteGeneric

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 179 · prototype

```
void SRigVMEditorGraphExplorer::OnPasteGeneric()
```

[Разбор связанной реализации](symbols-0742.md#sym-741228)

<a id="sym-743504"></a>

## SRigVMEditorGraphExplorer::CanPasteGeneric

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 180 · prototype

```
bool SRigVMEditorGraphExplorer::CanPasteGeneric() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741229)

<a id="sym-743505"></a>

## SRigVMEditorGraphExplorer::OnPasteFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 181 · prototype

```
void SRigVMEditorGraphExplorer::OnPasteFunction()
```

[Разбор связанной реализации](symbols-0742.md#sym-741230)

<a id="sym-743506"></a>

## SRigVMEditorGraphExplorer::CanPasteFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 182 · prototype

```
bool SRigVMEditorGraphExplorer::CanPasteFunction() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741231)

<a id="sym-743507"></a>

## SRigVMEditorGraphExplorer::OnPasteVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 183 · prototype

```
void SRigVMEditorGraphExplorer::OnPasteVariable()
```

[Разбор связанной реализации](symbols-0742.md#sym-741232)

<a id="sym-743508"></a>

## SRigVMEditorGraphExplorer::CanPasteVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 184 · prototype

```
bool SRigVMEditorGraphExplorer::CanPasteVariable() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741233)

<a id="sym-743509"></a>

## SRigVMEditorGraphExplorer::OnPasteLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 185 · prototype

```
void SRigVMEditorGraphExplorer::OnPasteLocalVariable()
```

[Разбор связанной реализации](symbols-0742.md#sym-741234)

<a id="sym-743510"></a>

## SRigVMEditorGraphExplorer::CanPasteLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 186 · prototype

```
bool SRigVMEditorGraphExplorer::CanPasteLocalVariable() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741235)

<a id="sym-743511"></a>

## SRigVMEditorGraphExplorer::OnToggleShowEmptySections

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 191 · prototype

```
void SRigVMEditorGraphExplorer::OnToggleShowEmptySections()
```

[Разбор связанной реализации](symbols-0742.md#sym-741236)

Комментарий исходника

```
Support functions for view options for Show Empty Sections
```

<a id="sym-743512"></a>

## SRigVMEditorGraphExplorer::IsShowingEmptySections

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 192 · prototype

```
bool SRigVMEditorGraphExplorer::IsShowingEmptySections() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741237)

<a id="sym-743513"></a>

## SRigVMEditorGraphExplorer::OnOpenGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 195 · prototype

```
void SRigVMEditorGraphExplorer::OnOpenGraph(bool bOnNewTab=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741238)

Комментарий исходника

```
Command functions
```

<a id="sym-743514"></a>

## SRigVMEditorGraphExplorer::CanOpenGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 196 · prototype

```
bool SRigVMEditorGraphExplorer::CanOpenGraph() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741239)

<a id="sym-743515"></a>

## SRigVMEditorGraphExplorer::OnCreateGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 198 · prototype

```
void SRigVMEditorGraphExplorer::OnCreateGraph()
```

[Разбор связанной реализации](symbols-0742.md#sym-741240)

<a id="sym-743516"></a>

## SRigVMEditorGraphExplorer::CanCreateGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 199 · prototype

```
bool SRigVMEditorGraphExplorer::CanCreateGraph() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741241)

<a id="sym-743517"></a>

## SRigVMEditorGraphExplorer::OnCreateFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 201 · prototype

```
void SRigVMEditorGraphExplorer::OnCreateFunction()
```

[Разбор связанной реализации](symbols-0742.md#sym-741242)

<a id="sym-743518"></a>

## SRigVMEditorGraphExplorer::CanCreateFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 202 · prototype

```
bool SRigVMEditorGraphExplorer::CanCreateFunction() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741243)

<a id="sym-743519"></a>

## SRigVMEditorGraphExplorer::OnCreateVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 204 · prototype

```
void SRigVMEditorGraphExplorer::OnCreateVariable()
```

[Разбор связанной реализации](symbols-0742.md#sym-741244)

<a id="sym-743520"></a>

## SRigVMEditorGraphExplorer::CanCreateVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 205 · prototype

```
bool SRigVMEditorGraphExplorer::CanCreateVariable() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741245)

<a id="sym-743521"></a>

## SRigVMEditorGraphExplorer::OnCreateLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 207 · prototype

```
void SRigVMEditorGraphExplorer::OnCreateLocalVariable()
```

[Разбор связанной реализации](symbols-0742.md#sym-741246)

<a id="sym-743522"></a>

## SRigVMEditorGraphExplorer::CanCreateLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 208 · prototype

```
bool SRigVMEditorGraphExplorer::CanCreateLocalVariable() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741247)

<a id="sym-743523"></a>

## SRigVMEditorGraphExplorer::OnAddFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 210 · prototype

```
void SRigVMEditorGraphExplorer::OnAddFunctionVariant()
```

[Разбор связанной реализации](symbols-0742.md#sym-741248)

<a id="sym-743524"></a>

## SRigVMEditorGraphExplorer::CanAddFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 211 · prototype

```
bool SRigVMEditorGraphExplorer::CanAddFunctionVariant() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741249)

<a id="sym-743525"></a>

## SRigVMEditorGraphExplorer::OnDeleteEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 213 · prototype

```
void SRigVMEditorGraphExplorer::OnDeleteEntry()
```

[Разбор связанной реализации](symbols-0742.md#sym-741250)

<a id="sym-743526"></a>

## SRigVMEditorGraphExplorer::CanDeleteEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 214 · prototype

```
bool SRigVMEditorGraphExplorer::CanDeleteEntry() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741251)

<a id="sym-743527"></a>

## SRigVMEditorGraphExplorer::OnRenameEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 216 · prototype

```
void SRigVMEditorGraphExplorer::OnRenameEntry()
```

[Разбор связанной реализации](symbols-0742.md#sym-741252)

<a id="sym-743528"></a>

## SRigVMEditorGraphExplorer::CanRenameEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 217 · prototype

```
bool SRigVMEditorGraphExplorer::CanRenameEntry() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741253)

<a id="sym-743529"></a>

## SRigVMEditorGraphExplorer::OnRenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 218 · prototype

```
bool SRigVMEditorGraphExplorer::OnRenameGraph(const FString & InOldPath,const FString & InNewPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741254)

<a id="sym-743530"></a>

## SRigVMEditorGraphExplorer::OnCanRenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 219 · prototype

```
bool SRigVMEditorGraphExplorer::OnCanRenameGraph(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741255)

<a id="sym-743531"></a>

## SRigVMEditorGraphExplorer::OnRenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 220 · prototype

```
bool SRigVMEditorGraphExplorer::OnRenameFunction(const FString & InOldPath,const FString & InNewPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741256)

<a id="sym-743532"></a>

## SRigVMEditorGraphExplorer::OnCanRenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 221 · prototype

```
bool SRigVMEditorGraphExplorer::OnCanRenameFunction(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741257)

<a id="sym-743533"></a>

## SRigVMEditorGraphExplorer::OnRenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 222 · prototype

```
bool SRigVMEditorGraphExplorer::OnRenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741258)

<a id="sym-743534"></a>

## SRigVMEditorGraphExplorer::OnCanRenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 223 · prototype

```
bool SRigVMEditorGraphExplorer::OnCanRenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741262)

<a id="sym-743535"></a>

## SRigVMEditorGraphExplorer::OnReorderVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 224 · prototype

```
bool SRigVMEditorGraphExplorer::OnReorderVariable(const FRigVMExplorerElementKey & InVariable,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0742.md#sym-741259)

<a id="sym-743536"></a>

## SRigVMEditorGraphExplorer::OnReorderLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 225 · prototype

```
bool SRigVMEditorGraphExplorer::OnReorderLocalVariable(const FRigVMExplorerElementKey & InVariable,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0742.md#sym-741260)

<a id="sym-743537"></a>

## SRigVMEditorGraphExplorer::OnFindReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 227 · prototype

```
void SRigVMEditorGraphExplorer::OnFindReferences(const bool bSearchAllBlueprints)
```

[Разбор связанной реализации](symbols-0742.md#sym-741263)

<a id="sym-743538"></a>

## SRigVMEditorGraphExplorer::CanFindReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 228 · prototype

```
bool SRigVMEditorGraphExplorer::CanFindReferences() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741264)

<a id="sym-743539"></a>

## SRigVMEditorGraphExplorer::OnRemoveUnusedFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 230 · prototype

```
void SRigVMEditorGraphExplorer::OnRemoveUnusedFunctions()
```

[Разбор связанной реализации](symbols-0742.md#sym-741265)

<a id="sym-743540"></a>

## SRigVMEditorGraphExplorer::CanRemoveUnusedFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 231 · prototype

```
bool SRigVMEditorGraphExplorer::CanRemoveUnusedFunctions() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741266)

<a id="sym-743541"></a>

## SRigVMEditorGraphExplorer::OnRemoveUnusedVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 232 · prototype

```
void SRigVMEditorGraphExplorer::OnRemoveUnusedVariables()
```

[Разбор связанной реализации](symbols-0742.md#sym-741267)

<a id="sym-743542"></a>

## SRigVMEditorGraphExplorer::CanRemoveUnusedVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorer.h, строка 233 · prototype

```
bool SRigVMEditorGraphExplorer::CanRemoveUnusedVariables() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741268)

<a id="sym-743543"></a>

## FRigVMExplorerElementKey::FRigVMExplorerElementKey

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 49 · function

```
FRigVMExplorerElementKey::FRigVMExplorerElementKey()
```

AST · строки 49–50

```
50 Инициализирует — : Type(ERigVMExplorerElementType::Invalid), Name(FString())
50 Пустое тело функции.
```

<a id="sym-743544"></a>

## FRigVMExplorerElementKey::FRigVMExplorerElementKey

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 52 · function

```
FRigVMExplorerElementKey::FRigVMExplorerElementKey(const ERigVMExplorerElementType::Type & InType,const FString & InName)
```

AST · строки 52–53

```
53 Инициализирует — : Type(InType), Name(InName)
53 Пустое тело функции.
```

<a id="sym-743545"></a>

## operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 58 · function

```
bool operator ==(const FRigVMExplorerElementKey & A,const FRigVMExplorerElementKey & B)
```

AST · строки 58–61

```
60 Возвращает A.Type == B.Type && A.Name == B.Name
```

<a id="sym-743546"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 63 · function

```
uint32 GetTypeHash(const FRigVMExplorerElementKey & Key)
```

AST · строки 63–66

```
65 Возвращает HashCombine(GetTypeHash(Key.Type), GetTypeHash(Key.Name))
```

<a id="sym-743547"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 70 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<const URigVMGraph * >,FRigVMGraphExplorer_OnGetRootGraphs)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<const URigVMGraph * >,FRigVMGraphExplorer_OnGetRootGraphs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743548"></a>

## DECLARE_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 71 · prototype

```
DECLARE_DELEGATE(FRigVMGraphExplorer_OnCreateGraph)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnCreateGraph). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-743549"></a>

## DECLARE_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 72 · prototype

```
DECLARE_DELEGATE(FRigVMGraphExplorer_OnCreateFunction)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnCreateFunction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-743550"></a>

## DECLARE_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 73 · prototype

```
DECLARE_DELEGATE(FRigVMGraphExplorer_OnCreateVariable)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnCreateVariable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-743551"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 74 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TArray<const URigVMGraph * >,FRigVMGraphExplorer_OnGetChildrenGraphs,const FString &)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<const URigVMGraph * >,FRigVMGraphExplorer_OnGetChildrenGraphs,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743552"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 75 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TArray<URigVMNode * >,FRigVMGraphExplorer_OnGetEventNodesInGraph,const FString &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<URigVMNode * >,FRigVMGraphExplorer_OnGetEventNodesInGraph,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743553"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 76 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<URigVMLibraryNode * >,FRigVMGraphExplorer_OnGetFunctions)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<URigVMLibraryNode * >,FRigVMGraphExplorer_OnGetFunctions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743554"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 77 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FRigVMGraphVariableDescription>,FRigVMGraphExplorer_OnGetVariables)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FRigVMGraphVariableDescription>,FRigVMGraphExplorer_OnGetVariables). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743555"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 78 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FRigVMGraphExplorer_OnIsFunctionFocused)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnIsFunctionFocused). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743556"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 79 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FRigVMGraphExplorer_OnGetGraphDisplayName,const FString &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FRigVMGraphExplorer_OnGetGraphDisplayName,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743557"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 80 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FRigVMGraphExplorer_OnGetEventDisplayName,const FString &)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FRigVMGraphExplorer_OnGetEventDisplayName,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743558"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 81 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FRigVMGraphExplorer_OnGetGraphTooltip,const FString &)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FRigVMGraphExplorer_OnGetGraphTooltip,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743559"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 82 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(const FSlateBrush *,FRigVMGraphExplorer_OnGetGraphIcon,const FString &)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FRigVMGraphExplorer_OnGetGraphIcon,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743560"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 83 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnGraphClicked,const FString &)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnGraphClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743561"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 84 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnEventClicked,const FString &)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnEventClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743562"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 85 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnFunctionClicked,const FString &)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnFunctionClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743563"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 86 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnVariableClicked,const FRigVMExplorerElementKey &)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnVariableClicked,const FRigVMExplorerElementKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743564"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 87 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnGraphDoubleClicked,const FString &)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnGraphDoubleClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743565"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 88 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnEventDoubleClicked,const FString &)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnEventDoubleClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743566"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 89 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMGraphExplorer_OnFunctionDoubleClicked,const FString &)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMGraphExplorer_OnFunctionDoubleClicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743567"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 90 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnRenameGraph,const FString &,const FString &)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnRenameGraph,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743568"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 91 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnRenameFunction,const FString &,const FString &)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnRenameFunction,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743569"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 92 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnRenameVariable,const FRigVMExplorerElementKey &,const FString &)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnRenameVariable,const FRigVMExplorerElementKey &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743570"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 93 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FRigVMGraphExplorer_OnCanRenameGraph,const FString &,const FString &,FText &)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnCanRenameGraph,const FString &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743571"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 94 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FRigVMGraphExplorer_OnCanRenameFunction,const FString &,const FString &,FText &)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnCanRenameFunction,const FString &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743572"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 95 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FRigVMGraphExplorer_OnCanRenameVariable,const FRigVMExplorerElementKey &,const FString &,FText &)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnCanRenameVariable,const FRigVMExplorerElementKey &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743573"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 96 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnSetFunctionCategory,const FString &,const FString &)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnSetFunctionCategory,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743574"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 97 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FRigVMGraphExplorer_OnGetFunctionCategory,const FString &)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FRigVMGraphExplorer_OnGetFunctionCategory,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743575"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 98 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FRigVMGraphExplorer_OnGetFunctionTooltip,const FString &)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FRigVMGraphExplorer_OnGetFunctionTooltip,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743576"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 99 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FRigVMGraphExplorer_OnGetVariableTooltip,const FString &)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FRigVMGraphExplorer_OnGetVariableTooltip,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743577"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 100 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnSetVariableCategory,const FString &,const FString &)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnSetVariableCategory,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743578"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 101 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FRigVMGraphExplorer_OnGetVariableCategory,const FString &)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FRigVMGraphExplorer_OnGetVariableCategory,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743579"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 102 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<SWidget>,FRigVMGraphExplorer_OnRequestContextMenu)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FRigVMGraphExplorer_OnRequestContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743580"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 103 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FEdGraphPinType,FRigVMGraphExplorer_OnGetVariablePinType,const FRigVMExplorerElementKey &)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (FEdGraphPinType,FRigVMGraphExplorer_OnGetVariablePinType,const FRigVMExplorerElementKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743581"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 104 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnSetVariablePinType,const FRigVMExplorerElementKey &,const FEdGraphPinType &)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnSetVariablePinType,const FRigVMExplorerElementKey &,const FEdGraphPinType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743582"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 105 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigVMGraphExplorer_OnIsVariablePublic,const FString &)
```

Явное объявление · строки 105–105

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnIsVariablePublic,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743583"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 106 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigVMGraphExplorer_OnToggleVariablePublic,const FString &)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnToggleVariablePublic,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743584"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 107 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<TSharedPtr<IPinTypeSelectorFilter>>,FRigVMGraphExplorer_OnGetCustomPinFilters)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<TSharedPtr<IPinTypeSelectorFilter>>,FRigVMGraphExplorer_OnGetCustomPinFilters). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743585"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 108 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMGraphExplorer_OnReorderVariable,const FRigVMExplorerElementKey &,int32)
```

Явное объявление · строки 108–108

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMGraphExplorer_OnReorderVariable,const FRigVMExplorerElementKey &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-743586"></a>

## FRigVMEditorGraphExplorerTreeDelegates::FRigVMEditorGraphExplorerTreeDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 161 · function

```
FRigVMEditorGraphExplorerTreeDelegates::FRigVMEditorGraphExplorerTreeDelegates()
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-743587"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetRootGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 165 · function

```
TArray<const URigVMGraph * > FRigVMEditorGraphExplorerTreeDelegates::GetRootGraphs() const
```

AST · строки 165–172

```
167 Если (OnGetRootGraphs.IsBound())
169   Возвращает OnGetRootGraphs.Execute()
171 Возвращает TArray<const URigVMGraph*>()
```

<a id="sym-743588"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetChildrenGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 174 · function

```
TArray<const URigVMGraph * > FRigVMEditorGraphExplorerTreeDelegates::GetChildrenGraphs(const FString & InParentPath) const
```

AST · строки 174–181

```
176 Если (OnGetChildrenGraphs.IsBound())
178   Возвращает OnGetChildrenGraphs.Execute(InParentPath)
180 Возвращает TArray<const URigVMGraph*>()
```

<a id="sym-743589"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetEventNodesInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 183 · function

```
TArray<URigVMNode * > FRigVMEditorGraphExplorerTreeDelegates::GetEventNodesInGraph(const FString & InParentPath) const
```

AST · строки 183–190

```
185 Если (OnGetEventNodesInGraph.IsBound())
187   Возвращает OnGetEventNodesInGraph.Execute(InParentPath)
189 Возвращает TArray<URigVMNode*>()
```

<a id="sym-743590"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 192 · function

```
TArray<URigVMLibraryNode * > FRigVMEditorGraphExplorerTreeDelegates::GetFunctions() const
```

AST · строки 192–199

```
194 Если (OnGetFunctions.IsBound())
196   Возвращает OnGetFunctions.Execute()
198 Возвращает TArray<URigVMLibraryNode*>()
```

<a id="sym-743591"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 201 · function

```
TArray<FRigVMGraphVariableDescription> FRigVMEditorGraphExplorerTreeDelegates::GetVariables() const
```

AST · строки 201–208

```
203 Если (OnGetVariables.IsBound())
205   Возвращает OnGetVariables.Execute()
207 Возвращает TArray<FRigVMGraphVariableDescription>()
```

<a id="sym-743592"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 210 · function

```
TArray<FRigVMGraphVariableDescription> FRigVMEditorGraphExplorerTreeDelegates::GetLocalVariables() const
```

AST · строки 210–217

```
212 Если (OnGetLocalVariables.IsBound())
214   Возвращает OnGetLocalVariables.Execute()
216 Возвращает TArray<FRigVMGraphVariableDescription>()
```

<a id="sym-743593"></a>

## FRigVMEditorGraphExplorerTreeDelegates::IsFunctionFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 219 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::IsFunctionFocused() const
```

AST · строки 219–226

```
221 Если (OnIsFunctionFocused.IsBound())
223   Возвращает OnIsFunctionFocused.Execute()
225 Возвращает false
```

<a id="sym-743594"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetGraphDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 228 · function

```
FText FRigVMEditorGraphExplorerTreeDelegates::GetGraphDisplayName(const FString & InPath) const
```

AST · строки 228–235

```
230 Если (OnGetGraphDisplayName.IsBound())
232   Возвращает OnGetGraphDisplayName.Execute(InPath)
234 Возвращает FText()
```

<a id="sym-743595"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetEventDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 237 · function

```
FText FRigVMEditorGraphExplorerTreeDelegates::GetEventDisplayName(const FString & InPath) const
```

AST · строки 237–244

```
239 Если (OnGetEventDisplayName.IsBound())
241   Возвращает OnGetEventDisplayName.Execute(InPath)
243 Возвращает FText()
```

<a id="sym-743596"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetGraphTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 246 · function

```
FText FRigVMEditorGraphExplorerTreeDelegates::GetGraphTooltip(const FString & InPath) const
```

AST · строки 246–253

```
248 Если (OnGetGraphTooltip.IsBound())
250   Возвращает OnGetGraphTooltip.Execute(InPath)
252 Возвращает FText()
```

<a id="sym-743597"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetGraphIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 255 · function

```
const FSlateBrush * FRigVMEditorGraphExplorerTreeDelegates::GetGraphIcon(const FString & InPath) const
```

AST · строки 255–262

```
257 Если (OnGetGraphIcon.IsBound())
259   Возвращает OnGetGraphIcon.Execute(InPath)
261 Возвращает nullptr
```

<a id="sym-743598"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GraphClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 264 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::GraphClicked(const FString & InPath) const
```

AST · строки 264–270

```
266 Если (OnGraphClicked.IsBound())
268   Вызывает OnGraphClicked.Execute(InPath)
```

<a id="sym-743599"></a>

## FRigVMEditorGraphExplorerTreeDelegates::EventClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 272 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::EventClicked(const FString & InPath) const
```

AST · строки 272–278

```
274 Если (OnEventClicked.IsBound())
276   Вызывает OnEventClicked.Execute(InPath)
```

<a id="sym-743600"></a>

## FRigVMEditorGraphExplorerTreeDelegates::FunctionClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 280 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::FunctionClicked(const FString & InPath) const
```

AST · строки 280–286

```
282 Если (OnFunctionClicked.IsBound())
284   Вызывает OnFunctionClicked.Execute(InPath)
```

<a id="sym-743601"></a>

## FRigVMEditorGraphExplorerTreeDelegates::VariableClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 288 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::VariableClicked(const FRigVMExplorerElementKey & InVariable) const
```

AST · строки 288–294

```
290 Если (OnVariableClicked.IsBound())
292   Вызывает OnVariableClicked.Execute(InVariable)
```

<a id="sym-743602"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GraphDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 296 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::GraphDoubleClicked(const FString & InPath) const
```

AST · строки 296–302

```
298 Если (OnGraphDoubleClicked.IsBound())
300   Вызывает OnGraphDoubleClicked.Execute(InPath)
```

<a id="sym-743603"></a>

## FRigVMEditorGraphExplorerTreeDelegates::EventDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 304 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::EventDoubleClicked(const FString & InPath) const
```

AST · строки 304–310

```
306 Если (OnEventDoubleClicked.IsBound())
308   Вызывает OnEventDoubleClicked.Execute(InPath)
```

<a id="sym-743604"></a>

## FRigVMEditorGraphExplorerTreeDelegates::FunctionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 312 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::FunctionDoubleClicked(const FString & InPath) const
```

AST · строки 312–318

```
314 Если (OnFunctionDoubleClicked.IsBound())
316   Вызывает OnFunctionDoubleClicked.Execute(InPath)
```

<a id="sym-743605"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CreateGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 320 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::CreateGraph() const
```

AST · строки 320–326

```
322 Если (OnCreateGraph.IsBound())
324   Вызывает OnCreateGraph.Execute()
```

<a id="sym-743606"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CreateFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 328 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::CreateFunction() const
```

AST · строки 328–334

```
330 Если (OnCreateFunction.IsBound())
332   Вызывает OnCreateFunction.Execute()
```

<a id="sym-743607"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CreateVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 336 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::CreateVariable() const
```

AST · строки 336–342

```
338 Если (OnCreateVariable.IsBound())
340   Вызывает OnCreateVariable.Execute()
```

<a id="sym-743608"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CreateLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 344 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::CreateLocalVariable() const
```

AST · строки 344–350

```
346 Если (OnCreateLocalVariable.IsBound())
348   Вызывает OnCreateLocalVariable.Execute()
```

<a id="sym-743609"></a>

## FRigVMEditorGraphExplorerTreeDelegates::RenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 352 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::RenameGraph(const FString & InOldPath,const FString & InNewPath) const
```

AST · строки 352–358

```
354 Если (OnRenameGraph.IsBound())
356   Вызывает OnRenameGraph.Execute(InOldPath, InNewPath)
```

<a id="sym-743610"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CanRenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 360 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::CanRenameGraph(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

AST · строки 360–367

```
362 Если (OnCanRenameGraph.IsBound())
364   Возвращает OnCanRenameGraph.Execute(InOldPath, InNewPath, OutErrorMessage)
366 Возвращает false
```

<a id="sym-743611"></a>

## FRigVMEditorGraphExplorerTreeDelegates::RenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 369 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::RenameFunction(const FString & InOldPath,const FString & InNewPath) const
```

AST · строки 369–375

```
371 Если (OnRenameFunction.IsBound())
373   Вызывает OnRenameFunction.Execute(InOldPath, InNewPath)
```

<a id="sym-743612"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CanRenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 377 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::CanRenameFunction(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

AST · строки 377–384

```
379 Если (OnCanRenameFunction.IsBound())
381   Возвращает OnCanRenameFunction.Execute(InOldPath, InNewPath, OutErrorMessage)
383 Возвращает false
```

<a id="sym-743613"></a>

## FRigVMEditorGraphExplorerTreeDelegates::RenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 386 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::RenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName) const
```

AST · строки 386–392

```
388 Если (OnRenameVariable.IsBound())
390   Вызывает OnRenameVariable.Execute(InOldKey, InNewName)
```

<a id="sym-743614"></a>

## FRigVMEditorGraphExplorerTreeDelegates::CanRenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 394 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::CanRenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName,FText & OutErrorMessage) const
```

AST · строки 394–401

```
396 Если (OnCanRenameVariable.IsBound())
398   Возвращает OnCanRenameVariable.Execute(InOldKey, InNewName, OutErrorMessage)
400 Возвращает false
```

<a id="sym-743615"></a>

## FRigVMEditorGraphExplorerTreeDelegates::SetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 403 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::SetFunctionCategory(const FString & InPath,const FString & InCategory) const
```

AST · строки 403–409

```
405 Если (OnSetFunctionCategory.IsBound())
407   Вызывает OnSetFunctionCategory.Execute(InPath, InCategory)
```

<a id="sym-743616"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 411 · function

```
FString FRigVMEditorGraphExplorerTreeDelegates::GetFunctionCategory(const FString & InPath) const
```

AST · строки 411–418

```
413 Если (OnGetFunctionCategory.IsBound())
415   Возвращает OnGetFunctionCategory.Execute(InPath)
417 Возвращает FString()
```

<a id="sym-743617"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetFunctionTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 420 · function

```
FText FRigVMEditorGraphExplorerTreeDelegates::GetFunctionTooltip(const FString & InPath) const
```

AST · строки 420–427

```
422 Если (OnGetFunctionTooltip.IsBound())
424   Возвращает OnGetFunctionTooltip.Execute(InPath)
426 Возвращает FText()
```

<a id="sym-743618"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 429 · function

```
FText FRigVMEditorGraphExplorerTreeDelegates::GetVariableTooltip(const FString & InPath) const
```

AST · строки 429–436

```
431 Если (OnGetVariableTooltip.IsBound())
433   Возвращает OnGetVariableTooltip.Execute(InPath)
435 Возвращает FText()
```

<a id="sym-743619"></a>

## FRigVMEditorGraphExplorerTreeDelegates::SetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 438 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::SetVariableCategory(const FString & InPath,const FString & InCategory) const
```

AST · строки 438–444

```
440 Если (OnSetVariableCategory.IsBound())
442   Вызывает OnSetVariableCategory.Execute(InPath, InCategory)
```

<a id="sym-743620"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 446 · function

```
FString FRigVMEditorGraphExplorerTreeDelegates::GetVariableCategory(const FString & InPath) const
```

AST · строки 446–453

```
448 Если (OnGetVariableCategory.IsBound())
450   Возвращает OnGetVariableCategory.Execute(InPath)
452 Возвращает FString()
```

<a id="sym-743621"></a>

## FRigVMEditorGraphExplorerTreeDelegates::HandleSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 455 · function

```
void FRigVMEditorGraphExplorerTreeDelegates::HandleSelectionChanged(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 455–463

```
457 Если (bSuspendSelectionDelegate)
459   Завершает вызов без значения
461 Объявляет — TGuardValue<bool> Guard(bSuspendSelectionDelegate, true);
462 Операция — (void)OnSelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-743622"></a>

## FRigVMEditorGraphExplorerTreeDelegates::RequestContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 465 · function

```
TSharedPtr<SWidget> FRigVMEditorGraphExplorerTreeDelegates::RequestContextMenu()
```

AST · строки 465–472

```
467 Если (OnRequestContextMenu.IsBound())
469   Возвращает OnRequestContextMenu.Execute()
471 Возвращает nullptr
```

<a id="sym-743623"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 474 · function

```
FEdGraphPinType FRigVMEditorGraphExplorerTreeDelegates::GetVariablePinType(const FRigVMExplorerElementKey & InVariableKey)
```

AST · строки 474–481

```
476 Если (OnGetVariablePinType.IsBound())
478   Возвращает OnGetVariablePinType.Execute(InVariableKey)
480 Возвращает FEdGraphPinType()
```

<a id="sym-743624"></a>

## FRigVMEditorGraphExplorerTreeDelegates::SetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 483 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::SetVariablePinType(const FRigVMExplorerElementKey & InVariableKey,const FEdGraphPinType & InType)
```

AST · строки 483–490

```
485 Если (OnSetVariablePinType.IsBound())
487   Возвращает OnSetVariablePinType.Execute(InVariableKey, InType)
489 Возвращает false
```

<a id="sym-743625"></a>

## FRigVMEditorGraphExplorerTreeDelegates::IsVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 492 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::IsVariablePublic(const FString & InVariable)
```

AST · строки 492–499

```
494 Если (OnIsVariablePublic.IsBound())
496   Возвращает OnIsVariablePublic.Execute(InVariable)
498 Возвращает false
```

<a id="sym-743626"></a>

## FRigVMEditorGraphExplorerTreeDelegates::ToggleVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 501 · function

```
bool FRigVMEditorGraphExplorerTreeDelegates::ToggleVariablePublic(const FString & InVariable)
```

AST · строки 501–508

```
503 Если (OnToggleVariablePublic.IsBound())
505   Возвращает OnToggleVariablePublic.Execute(InVariable)
507 Возвращает false
```

<a id="sym-743627"></a>

## FRigVMEditorGraphExplorerTreeDelegates::GetCustomPinFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 510 · function

```
TArray<TSharedPtr<IPinTypeSelectorFilter>> FRigVMEditorGraphExplorerTreeDelegates::GetCustomPinFilters()
```

AST · строки 510–517

```
512 Если (OnGetCustomPinFilters.IsBound())
514   Возвращает OnGetCustomPinFilters.Execute()
516 Возвращает TArray<TSharedPtr<IPinTypeSelectorFilter>>()
```

<a id="sym-743628"></a>

## SRigVMEditorGraphExplorerItem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 528 · prototype

```
SRigVMEditorGraphExplorerItem::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnAddClickedOnSection,const FRigVMExplorerElementKey &)
```

Явное объявление · строки 528–528

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnAddClickedOnSection,const FRigVMExplorerElementKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743629"></a>

## SRigVMEditorGraphExplorerItem::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 533 · function

```
SRigVMEditorGraphExplorerItem::SLATE_BEGIN_ARGS(SRigVMEditorGraphExplorerItem)
```

AST · строки 533–534

```
534 Пустое тело функции.
```

<a id="sym-743630"></a>

## SRigVMEditorGraphExplorerItem::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 535 · prototype

```
SRigVMEditorGraphExplorerItem::SLATE_EVENT(FOnAddClickedOnSection,OnAddClickedOnSection)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-743631"></a>

## SRigVMEditorGraphExplorerItem::CreateIconWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 543 · prototype

```
TSharedRef<SWidget> SRigVMEditorGraphExplorerItem::CreateIconWidget(const FRigVMExplorerElementKey & Key)
```

[Разбор связанной реализации](symbols-0742.md#sym-741276)

<a id="sym-743632"></a>

## SRigVMEditorGraphExplorerItem::CreateTextSlotWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 544 · prototype

```
TSharedRef<SWidget> SRigVMEditorGraphExplorerItem::CreateTextSlotWidget(const FRigVMExplorerElementKey & Key,const FText & InHighlightText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741277)

<a id="sym-743633"></a>

## SRigVMEditorGraphExplorerItem::GetDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 545 · prototype

```
FText SRigVMEditorGraphExplorerItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741280)

<a id="sym-743634"></a>

## SRigVMEditorGraphExplorerItem::GetItemTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 546 · prototype

```
FText SRigVMEditorGraphExplorerItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741281)

<a id="sym-743635"></a>

## SRigVMEditorGraphExplorerItem::OnVerifyNameChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 547 · prototype

```
bool SRigVMEditorGraphExplorerItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0742.md#sym-741282)

<a id="sym-743636"></a>

## SRigVMEditorGraphExplorerItem::OnNameCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 548 · prototype

```
void SRigVMEditorGraphExplorerItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741283)

<a id="sym-743637"></a>

## SRigVMEditorGraphExplorerItem::OnAddButtonClickedOnSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 549 · prototype

```
FReply SRigVMEditorGraphExplorerItem::OnAddButtonClickedOnSection(TSharedRef<FRigVMEditorGraphExplorerTreeElement> InElement)
```

[Разбор связанной реализации](symbols-0742.md#sym-741284)

<a id="sym-743638"></a>

## SRigVMEditorGraphExplorerItem::OnCanAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 552 · prototype

```
TOptional<EItemDropZone> SRigVMEditorGraphExplorerItem::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigVMEditorGraphExplorerTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741285)

Комментарий исходника

```
Drag and drop support for reordering
```

<a id="sym-743639"></a>

## SRigVMEditorGraphExplorerItem::OnAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 553 · prototype

```
FReply SRigVMEditorGraphExplorerItem::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigVMEditorGraphExplorerTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741286)

<a id="sym-743640"></a>

## SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 557 · prototype

```
void SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph()
```

[Разбор связанной реализации](symbols-0742.md#sym-741287)

Комментарий исходника

```
Updates OptionalIsUsedInGraph
```

<a id="sym-743641"></a>

## SRigVMEditorGraphExplorerItem::GetEdGraphNodeRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 560 · prototype

```
TSharedPtr<FRigVMEdGraphNodeRegistry> SRigVMEditorGraphExplorerItem::GetEdGraphNodeRegistry() const
```

Комментарий исходника

```
Returns a registry for ed graph nodes this item uses, or nullptr if no registry exists
```

<a id="sym-743642"></a>

## FRigVMEditorGraphExplorerTreeElement::FRigVMEditorGraphExplorerTreeElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 578 · function

```
FRigVMEditorGraphExplorerTreeElement::FRigVMEditorGraphExplorerTreeElement(const FRigVMExplorerElementKey & InKey,TWeakPtr<SRigVMEditorGraphExplorerTreeView> InTreeView)
```

AST · строки 578–579

```
579 Инициализирует — : Key(InKey)
579 Пустое тело функции.
```

<a id="sym-743643"></a>

## FRigVMEditorGraphExplorerTreeElement::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 584 · prototype

```
TSharedRef<ITableRow> FRigVMEditorGraphExplorerTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigVMEditorGraphExplorerTreeElement> InRigTreeElement,TSharedPtr<SRigVMEditorGraphExplorerTreeView> InTreeView)
```

[Разбор связанной реализации](symbols-0742.md#sym-741290)

<a id="sym-743644"></a>

## FRigVMEditorGraphExplorerTreeElement::RequestRename

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 586 · prototype

```
void FRigVMEditorGraphExplorerTreeElement::RequestRename()
```

[Разбор связанной реализации](symbols-0742.md#sym-741291)

<a id="sym-743645"></a>

## FRigVMEditorGraphExplorerTreeElement::DECLARE_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 589 · prototype

```
FRigVMEditorGraphExplorerTreeElement::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 589–589

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-743646"></a>

## SRigVMEditorGraphExplorerTreeView::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 600 · function

```
SRigVMEditorGraphExplorerTreeView::SLATE_BEGIN_ARGS(SRigVMEditorGraphExplorerTreeView)
```

AST · строки 600–601

```
601 Пустое тело функции.
```

<a id="sym-743647"></a>

## SRigVMEditorGraphExplorerTreeView::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 602 · prototype

```
SRigVMEditorGraphExplorerTreeView::SLATE_ARGUMENT(FRigVMEditorGraphExplorerTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743648"></a>

## SRigVMEditorGraphExplorerTreeView::~SRigVMEditorGraphExplorerTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 606 · prototype

```
SRigVMEditorGraphExplorerTreeView::~SRigVMEditorGraphExplorerTreeView()
```

Явное объявление · строки 606–606

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-743649"></a>

## SRigVMEditorGraphExplorerTreeView::SaveAndClearSparseItemInfos

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 609 · function

```
void SRigVMEditorGraphExplorerTreeView::SaveAndClearSparseItemInfos()
```

AST · строки 609–617

```
612 Если (!SparseItemInfos.IsEmpty())
614   Записывает в OldSparseItemInfos значение SparseItemInfos
616 Вызывает ClearExpandedItems()
```

<a id="sym-743650"></a>

## SRigVMEditorGraphExplorerTreeView::RestoreSparseItemInfos

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 620 · function

```
void SRigVMEditorGraphExplorerTreeView::RestoreSparseItemInfos(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> ItemPtr)
```

AST · строки 620–631

```
622 Перебор — for (const auto& Pair : OldSparseItemInfos)
624   Если (Pair.Key->Key == ItemPtr->Key)
627     Вызывает SparseItemInfos.Add(ItemPtr, Pair.Value)
628     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-743651"></a>

## SRigVMEditorGraphExplorerTreeView::RefreshTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 633 · prototype

```
void SRigVMEditorGraphExplorerTreeView::RefreshTreeView(bool bRebuildContent=true)
```

[Разбор связанной реализации](symbols-0742.md#sym-741294)

<a id="sym-743652"></a>

## SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 634 · prototype

```
TSharedRef<ITableRow> SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741297)

<a id="sym-743653"></a>

## SRigVMEditorGraphExplorerTreeView::CreateContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 635 · prototype

```
TSharedPtr<SWidget> SRigVMEditorGraphExplorerTreeView::CreateContextMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-743654"></a>

## SRigVMEditorGraphExplorerTreeView::SetExpansionRecursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 636 · prototype

```
void SRigVMEditorGraphExplorerTreeView::SetExpansionRecursive(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0742.md#sym-741298)

<a id="sym-743655"></a>

## SRigVMEditorGraphExplorerTreeView::HandleGetChildrenForTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 637 · prototype

```
void SRigVMEditorGraphExplorerTreeView::HandleGetChildrenForTree(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InItem,TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741299)

<a id="sym-743656"></a>

## SRigVMEditorGraphExplorerTreeView::GetKeys

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 638 · prototype

```
TArray<FRigVMExplorerElementKey> SRigVMEditorGraphExplorerTreeView::GetKeys() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741300)

<a id="sym-743657"></a>

## SRigVMEditorGraphExplorerTreeView::GetSelectedKeys

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 639 · prototype

```
TArray<FRigVMExplorerElementKey> SRigVMEditorGraphExplorerTreeView::GetSelectedKeys() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741301)

<a id="sym-743658"></a>

## SRigVMEditorGraphExplorerTreeView::SetSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 640 · prototype

```
void SRigVMEditorGraphExplorerTreeView::SetSelection(TArray<FRigVMExplorerElementKey> & InSelectedKeys)
```

[Разбор связанной реализации](symbols-0742.md#sym-741302)

<a id="sym-743659"></a>

## SRigVMEditorGraphExplorerTreeView::FindElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 641 · prototype

```
TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SRigVMEditorGraphExplorerTreeView::FindElement(const FRigVMExplorerElementKey & Key)
```

[Разбор связанной реализации](symbols-0742.md#sym-741303)

<a id="sym-743660"></a>

## SRigVMEditorGraphExplorerTreeView::GetRootElements

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 643 · function

```
const TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> & SRigVMEditorGraphExplorerTreeView::GetRootElements() const
```

Границы Ctags · строки 643–643

```
643 Возвращает RootElements
```

<a id="sym-743661"></a>

## SRigVMEditorGraphExplorerTreeView::GetRigTreeDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 644 · function

```
FRigVMEditorGraphExplorerTreeDelegates & SRigVMEditorGraphExplorerTreeView::GetRigTreeDelegates()
```

Границы Ctags · строки 644–644

```
644 Возвращает Delegates
```

<a id="sym-743662"></a>

## SRigVMEditorGraphExplorerTreeView::OnItemClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 645 · prototype

```
void SRigVMEditorGraphExplorerTreeView::OnItemClicked(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement)
```

[Разбор связанной реализации](symbols-0742.md#sym-741304)

<a id="sym-743663"></a>

## SRigVMEditorGraphExplorerTreeView::OnItemDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 646 · prototype

```
void SRigVMEditorGraphExplorerTreeView::OnItemDoubleClicked(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement)
```

[Разбор связанной реализации](symbols-0742.md#sym-741305)

<a id="sym-743664"></a>

## SRigVMEditorGraphExplorerTreeView::OnAddButtonClickedOnSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 647 · prototype

```
FReply SRigVMEditorGraphExplorerTreeView::OnAddButtonClickedOnSection(const FRigVMExplorerElementKey & InSectionKey)
```

[Разбор связанной реализации](symbols-0742.md#sym-741306)

<a id="sym-743665"></a>

## SRigVMEditorGraphExplorerTreeView::GetSectionType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 650 · prototype

```
ERigVMGraphExplorerSectionType SRigVMEditorGraphExplorerTreeView::GetSectionType(const FRigVMExplorerElementKey & Key) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741307)

Комментарий исходника

```
Returns the type of section the key references, or ERigVMGraphExplorerSectionType::None if the key doesn't reference a section.
```

<a id="sym-743666"></a>

## SRigVMEditorGraphExplorerTreeView::GetGraphExplorer

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 653 · prototype

```
TSharedPtr<SRigVMEditorGraphExplorer> SRigVMEditorGraphExplorerTreeView::GetGraphExplorer() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741308)

Комментарий исходника

```
Returns the outer graph explorer or nullptr if there is no valid outer graph explorer
```

<a id="sym-743667"></a>

## SRigVMEditorGraphExplorerTreeView::IsVariableElementUsedInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorGraphExplorerTreeView.h, строка 658 · prototype

```
bool SRigVMEditorGraphExplorerTreeView::IsVariableElementUsedInGraph(const TSharedRef<FRigVMEditorGraphExplorerTreeElement> & Element) const
```

Комментарий исходника

```
Returns true if the eleemnt refers to a variable used in the graph. The element's key type has to correspond to a variable (ensured)
```

<a id="sym-743668"></a>

## FRigVMDebugObjectInstance::FRigVMDebugObjectInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 24 · function

```
FRigVMDebugObjectInstance::FRigVMDebugObjectInstance(TWeakObjectPtr<UObject> InPtr,const FString & InLabel)
```

AST · строки 24–28

```
25 Инициализирует — : ObjectPtr(InPtr) , ObjectLabel(InLabel)
27 Пустое тело функции.
```

<a id="sym-743669"></a>

## FRigVMDebugObjectInstance::IsEmptyObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 31 · function

```
bool FRigVMDebugObjectInstance::IsEmptyObject() const
```

Возвращает результат ObjectPath.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ObjectPath.IsEmpty()
```

<a id="sym-743670"></a>

## FRigVMDebugObjectInstance::IsSpawnedObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 37 · function

```
bool FRigVMDebugObjectInstance::IsSpawnedObject() const
```

AST · строки 37–40

```
39 Возвращает !ObjectPath.IsEmpty() && EditorObjectPath.IsEmpty()
```

<a id="sym-743671"></a>

## FRigVMDebugObjectInstance::IsEditorObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 43 · function

```
bool FRigVMDebugObjectInstance::IsEditorObject() const
```

AST · строки 43–46

```
45 Возвращает !ObjectPath.IsEmpty() && ObjectPath.Len() == EditorObjectPath.Len()
```

<a id="sym-743672"></a>

## SRigVMEditorSelectedDebugObjectWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 52 · function

```
SRigVMEditorSelectedDebugObjectWidget::SLATE_BEGIN_ARGS(SRigVMEditorSelectedDebugObjectWidget)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-743673"></a>

## SRigVMEditorSelectedDebugObjectWidget::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 53 · prototype

```
SRigVMEditorSelectedDebugObjectWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743674"></a>

## SRigVMEditorSelectedDebugObjectWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 58 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741310)

Комментарий исходника

```
SWidget interface
```

<a id="sym-743675"></a>

## SRigVMEditorSelectedDebugObjectWidget::AddDebugObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 62 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::AddDebugObject(UObject * TestObject,const FString & TestObjectName=FString ())
```

[Разбор связанной реализации](symbols-0742.md#sym-741326)

Комментарий исходника

```
Adds an object to the list of debug choices
```

<a id="sym-743676"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 65 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr SRigVMEditorSelectedDebugObjectWidget::GetRigVMAssetInterface() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741327)

<a id="sym-743677"></a>

## SRigVMEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 68 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances(bool bRestoreSelection)
```

[Разбор связанной реализации](symbols-0742.md#sym-741315)

Комментарий исходника

```
Creates a list of all debug objects *
```

<a id="sym-743678"></a>

## SRigVMEditorSelectedDebugObjectWidget::GenerateDebugWorldNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 71 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::GenerateDebugWorldNames(bool bRestoreSelection)
```

[Разбор связанной реализации](symbols-0742.md#sym-741314)

Комментарий исходника

```
Generate list of active PIE worlds to debug *
```

<a id="sym-743679"></a>

## SRigVMEditorSelectedDebugObjectWidget::OnRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 74 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::OnRefresh()
```

[Разбор связанной реализации](symbols-0742.md#sym-741313)

Комментарий исходника

```
Refresh the widget. *
```

<a id="sym-743680"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugObjectInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 77 · prototype

```
UE_API TSharedPtr<FRigVMDebugObjectInstance> SRigVMEditorSelectedDebugObjectWidget::GetDebugObjectInstance() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741316)

Комментарий исходника

```
Returns the entry for the current debug actor
```

<a id="sym-743681"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugWorldName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 80 · prototype

```
UE_API TSharedPtr<FString> SRigVMEditorSelectedDebugObjectWidget::GetDebugWorldName() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741317)

Комментарий исходника

```
Returns the name of the current debug actor
```

<a id="sym-743682"></a>

## SRigVMEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 83 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged(TSharedPtr<FRigVMDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741319)

Комментарий исходника

```
Handles the selection changed event for the debug actor combo box
```

<a id="sym-743683"></a>

## SRigVMEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 85 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741318)

<a id="sym-743684"></a>

## SRigVMEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 88 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741321)

Комментарий исходника

```
Called when user clicks button to select the current object being debugged
```

<a id="sym-743685"></a>

## SRigVMEditorSelectedDebugObjectWidget::IsDebugObjectSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 91 · prototype

```
UE_API bool SRigVMEditorSelectedDebugObjectWidget::IsDebugObjectSelected() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741320)

Комментарий исходника

```
Returns true if a debug actor is currently selected
```

<a id="sym-743686"></a>

## SRigVMEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 93 · prototype

```
UE_API EVisibility SRigVMEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741322)

<a id="sym-743687"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetNoDebugString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 96 · prototype

```
UE_API const FString & SRigVMEditorSelectedDebugObjectWidget::GetNoDebugString() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741311)

Комментарий исходника

```
Returns the string to indicate no debug object is selected
```

<a id="sym-743688"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugAllWorldsString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 98 · prototype

```
UE_API const FString & SRigVMEditorSelectedDebugObjectWidget::GetDebugAllWorldsString() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741312)

<a id="sym-743689"></a>

## SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 101 · prototype

```
UE_API FString SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel(UObject * TestObject,bool bAddContextIfSelectedInEditor,bool bAddSpawnedContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741323)

Комментарий исходника

```
Helper method to construct a debug object label string
```

<a id="sym-743690"></a>

## SRigVMEditorSelectedDebugObjectWidget::FillDebugObjectInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 104 · prototype

```
UE_API void SRigVMEditorSelectedDebugObjectWidget::FillDebugObjectInstance(TSharedPtr<FRigVMDebugObjectInstance> Instance)
```

[Разбор связанной реализации](symbols-0742.md#sym-741325)

Комментарий исходника

```
Fills in data for a specific instance
```

<a id="sym-743691"></a>

## SRigVMEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 107 · prototype

```
UE_API TSharedRef<SWidget> SRigVMEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget(TSharedPtr<FRigVMDebugObjectInstance> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741328)

Комментарий исходника

```
Called to create a widget for each debug object item
```

<a id="sym-743692"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMEditorSelectedDebugObjectWidget.h, строка 110 · prototype

```
UE_API FText SRigVMEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741329)

Комментарий исходника

```
Returns the combo button label to use for the currently-selected debug object item
```

<a id="sym-743693"></a>

## FRigStackEntry::FRigStackEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 37 · prototype

```
UE_API FRigStackEntry::FRigStackEntry(int32 InEntryIndex,ERigStackEntry::Type InEntryType,int32 InSubjectIndex,ERigVMOpCode InOpCode,const FString & InLabel,const FRigVMASTProxy & InProxy)
```

[Разбор связанной реализации](symbols-0742.md#sym-741330)

<a id="sym-743694"></a>

## FRigStackEntry::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 40 · prototype

```
UE_API TSharedRef<ITableRow> FRigStackEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigStackEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SRigVMExecutionStackView> InStackView,TWeakObjectPtr<UObject> InBlueprint)
```

[Разбор связанной реализации](symbols-0742.md#sym-741331)

<a id="sym-743695"></a>

## FRigStackEntry::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 41 · prototype

```
UE_API TSharedRef<ITableRow> FRigStackEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigStackEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SRigVMExecutionStackView> InStackView,TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

[Разбор связанной реализации](symbols-0742.md#sym-741332)

<a id="sym-743696"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 44 · function

```
uint32 GetTypeHash(const FRigStackEntry & InEntry)
```

AST · строки 44–52

```
46 Возвращает HashCombine( GetTypeHash(InEntry.EntryType), GetTypeHash(InEntry.SubjectIndex), GetTypeHash(InEntry.OpCode), GetTypeHash(InEntry.Label) )
```

<a id="sym-743697"></a>

## FRigStackEntry::FilterChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 54 · prototype

```
void FRigStackEntry::FilterChildren(const FString & InSearchText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741333)

<a id="sym-743698"></a>

## FRigStackEntry::MatchesFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 55 · prototype

```
bool FRigStackEntry::MatchesFilter(const FString & InSearchText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741335)

<a id="sym-743699"></a>

## SRigStackItem::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 75 · function

```
SRigStackItem::SLATE_BEGIN_ARGS(SRigStackItem)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-743700"></a>

## SRigStackItem::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 76 · prototype

```
SRigStackItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743701"></a>

## SRigStackItem::GetIndexText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 85 · prototype

```
FText SRigStackItem::GetIndexText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741337)

<a id="sym-743702"></a>

## SRigStackItem::GetLabelText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 86 · prototype

```
FText SRigStackItem::GetLabelText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741338)

<a id="sym-743703"></a>

## SRigStackItem::GetLabelColorAndOpacity

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 87 · prototype

```
FSlateColor SRigStackItem::GetLabelColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741339)

<a id="sym-743704"></a>

## SRigStackItem::GetTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 88 · prototype

```
FText SRigStackItem::GetTooltip() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741340)

<a id="sym-743705"></a>

## SRigStackItem::GetVisitedCountText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 89 · prototype

```
FText SRigStackItem::GetVisitedCountText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741341)

<a id="sym-743706"></a>

## SRigStackItem::GetDurationText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 90 · prototype

```
FText SRigStackItem::GetDurationText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741342)

<a id="sym-743707"></a>

## SRigVMExecutionStackTreeView::SaveAndClearSparseItemInfos

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 100 · function

```
void SRigVMExecutionStackTreeView::SaveAndClearSparseItemInfos()
```

AST · строки 100–116

```
103 Если (!BaseView::SparseItemInfos.IsEmpty())
105   Записывает в OldSparseItemInfos значение BaseView::SparseItemInfos
108   Вызывает OldSparseItemInfosByHash.Reset()
109   Вызывает OldSparseItemInfosByHash.Reserve(OldSparseItemInfos.Num())
110   Перебор — for (const auto& Pair : OldSparseItemInfos)
112     Вызывает OldSparseItemInfosByHash.Add(GetTypeHash(*Pair.Key.Get()), Pair.Value)
115 Вызывает ClearExpandedItems()
```

<a id="sym-743708"></a>

## SRigVMExecutionStackTreeView::RestoreSparseItemInfos

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 119 · function

```
void SRigVMExecutionStackTreeView::RestoreSparseItemInfos(TSharedPtr<FRigStackEntry> EntryPtr)
```

AST · строки 119–132

```
121 Объявляет — const uint32 NewHash = GetTypeHash(*EntryPtr.Get());
122 Если (const FSparseItemInfo* Found = OldSparseItemInfosByHash.Find(NewHash))
125   Вызывает BaseView::SparseItemInfos.Add(EntryPtr, *Found)
127 Иначе
130   Вызывает BaseView::SparseItemInfos.Add(EntryPtr, FSparseItemInfo(true, false))
```

<a id="sym-743709"></a>

## SRigVMExecutionStackView::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 142 · function

```
SRigVMExecutionStackView::SLATE_BEGIN_ARGS(SRigVMExecutionStackView)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-743710"></a>

## SRigVMExecutionStackView::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 143 · prototype

```
SRigVMExecutionStackView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743711"></a>

## SRigVMExecutionStackView::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 147 · prototype

```
UE_API void SRigVMExecutionStackView::Construct(const FArguments & InArgs,TSharedRef<IRigVMEditor> InRigVMEditor)
```

[Разбор связанной реализации](symbols-0742.md#sym-741344)

<a id="sym-743712"></a>

## SRigVMExecutionStackView::OnSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 150 · prototype

```
UE_API void SRigVMExecutionStackView::OnSelectionChanged(TSharedPtr<FRigStackEntry> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741345)

Комментарий исходника

```
Set Selection Changed
```

<a id="sym-743713"></a>

## SRigVMExecutionStackView::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 152 · prototype

```
FReply SRigVMExecutionStackView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741346)

<a id="sym-743714"></a>

## SRigVMExecutionStackView::CreateContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 154 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMExecutionStackView::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0742.md#sym-741361)

<a id="sym-743715"></a>

## SRigVMExecutionStackView::RefreshTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 159 · prototype

```
UE_API void SRigVMExecutionStackView::RefreshTreeView(URigVM * InVM,FRigVMExtendedExecuteContext * InVMContext,bool bRebuildEntries)
```

[Разбор связанной реализации](symbols-0742.md#sym-741359)

Комментарий исходника

```
Rebuild the tree view
```

<a id="sym-743716"></a>

## SRigVMExecutionStackView::BindCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 164 · prototype

```
UE_API void SRigVMExecutionStackView::BindCommands()
```

[Разбор связанной реализации](symbols-0742.md#sym-741347)

Комментарий исходника

```
Bind commands that this widget handles
```

<a id="sym-743717"></a>

## SRigVMExecutionStackView::MakeTableRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 167 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMExecutionStackView::MakeTableRowWidget(TSharedPtr<FRigStackEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable,TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

[Разбор связанной реализации](symbols-0742.md#sym-741348)

Комментарий исходника

```
Make a row widget for the table
```

<a id="sym-743718"></a>

## SRigVMExecutionStackView::HandleGetChildrenForTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 170 · prototype

```
UE_API void SRigVMExecutionStackView::HandleGetChildrenForTree(TSharedPtr<FRigStackEntry> InItem,TArray<TSharedPtr<FRigStackEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741349)

Комментарий исходника

```
Get children for the tree
```

<a id="sym-743719"></a>

## SRigVMExecutionStackView::HandleFocusOnSelectedGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 173 · prototype

```
UE_API void SRigVMExecutionStackView::HandleFocusOnSelectedGraphNode()
```

[Разбор связанной реализации](symbols-0742.md#sym-741363)

Комментарий исходника

```
Focus on the selected operator in the graph
```

<a id="sym-743720"></a>

## SRigVMExecutionStackView::HandleGoToInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 176 · prototype

```
UE_API void SRigVMExecutionStackView::HandleGoToInstruction()
```

[Разбор связанной реализации](symbols-0742.md#sym-741364)

Комментарий исходника

```
Offers a dialog to move to a specific instruction
```

<a id="sym-743721"></a>

## SRigVMExecutionStackView::HandleSelectTargetInstructions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 179 · prototype

```
UE_API void SRigVMExecutionStackView::HandleSelectTargetInstructions()
```

[Разбор связанной реализации](symbols-0742.md#sym-741366)

Комментарий исходника

```
Selects the target instructions for the current selection
```

<a id="sym-743722"></a>

## SRigVMExecutionStackView::HandleToggleEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 182 · prototype

```
UE_API void SRigVMExecutionStackView::HandleToggleEarlyExitInstruction()
```

[Разбор связанной реализации](symbols-0742.md#sym-741367)

Комментарий исходника

```
Sets or unsets the preview here early exit instruction
```

<a id="sym-743723"></a>

## SRigVMExecutionStackView::HandleStepEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 185 · prototype

```
UE_API void SRigVMExecutionStackView::HandleStepEarlyExitInstruction()
```

[Разбор связанной реализации](symbols-0742.md#sym-741368)

Комментарий исходника

```
Steps to the next early exist instruction
```

<a id="sym-743724"></a>

## SRigVMExecutionStackView::GetTargetItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 187 · prototype

```
UE_API TArray<TSharedPtr<FRigStackEntry>> SRigVMExecutionStackView::GetTargetItems(const TArray<TSharedPtr<FRigStackEntry>> & InItems) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741369)

<a id="sym-743725"></a>

## SRigVMExecutionStackView::UpdateTargetItemHighlighting

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 189 · prototype

```
UE_API void SRigVMExecutionStackView::UpdateTargetItemHighlighting()
```

[Разбор связанной реализации](symbols-0742.md#sym-741370)

<a id="sym-743726"></a>

## SRigVMExecutionStackView::OnVMCompiled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 191 · prototype

```
UE_API void SRigVMExecutionStackView::OnVMCompiled(UObject * InCompiledObject,URigVM * InCompiledVM,FRigVMExtendedExecuteContext & InVMContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741371)

<a id="sym-743727"></a>

## SRigVMExecutionStackView::OnObjectBeingDebuggedChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 192 · prototype

```
UE_API void SRigVMExecutionStackView::OnObjectBeingDebuggedChanged(UObject * InObjectBeingDebugged)
```

[Разбор связанной реализации](symbols-0742.md#sym-741372)

<a id="sym-743728"></a>

## SRigVMExecutionStackView::OnFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 197 · prototype

```
UE_API void SRigVMExecutionStackView::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741373)

<a id="sym-743729"></a>

## SRigVMExecutionStackView::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 202 · prototype

```
UE_API void SRigVMExecutionStackView::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0742.md#sym-741374)

<a id="sym-743730"></a>

## SRigVMExecutionStackView::HandleHostInitializedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 203 · prototype

```
UE_API void SRigVMExecutionStackView::HandleHostInitializedEvent(URigVMHost * InHost,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741375)

<a id="sym-743731"></a>

## SRigVMExecutionStackView::HandleHostExecutedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 204 · prototype

```
UE_API void SRigVMExecutionStackView::HandleHostExecutedEvent(URigVMHost * InHost,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741377)

<a id="sym-743732"></a>

## SRigVMExecutionStackView::HandlePreviewHostUpdated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 205 · prototype

```
UE_API void SRigVMExecutionStackView::HandlePreviewHostUpdated(IRigVMEditor * InEditor)
```

[Разбор связанной реализации](symbols-0742.md#sym-741379)

<a id="sym-743733"></a>

## SRigVMExecutionStackView::HandleItemMouseDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 206 · prototype

```
UE_API void SRigVMExecutionStackView::HandleItemMouseDoubleClick(TSharedPtr<FRigStackEntry> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741380)

<a id="sym-743734"></a>

## SRigVMExecutionStackView::PopulateStackView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 209 · prototype

```
UE_API void SRigVMExecutionStackView::PopulateStackView(URigVM * InVM,FRigVMExtendedExecuteContext * InVMContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741350)

Комментарий исходника

```
Populate the execution stack with descriptive names for each instruction
```

<a id="sym-743735"></a>

## SRigVMExecutionStackView::BindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 211 · prototype

```
void SRigVMExecutionStackView::BindHostDelegates()
```

[Разбор связанной реализации](symbols-0742.md#sym-741354)

<a id="sym-743736"></a>

## SRigVMExecutionStackView::BindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 212 · prototype

```
void SRigVMExecutionStackView::BindHostDelegates(UObject * InObjectBeingDebugged)
```

[Разбор связанной реализации](symbols-0742.md#sym-741355)

<a id="sym-743737"></a>

## SRigVMExecutionStackView::UnbindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 213 · prototype

```
void SRigVMExecutionStackView::UnbindHostDelegates()
```

[Разбор связанной реализации](symbols-0742.md#sym-741356)

<a id="sym-743738"></a>

## SRigVMExecutionStackView::UnbindAssetDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 214 · prototype

```
void SRigVMExecutionStackView::UnbindAssetDelegates()
```

[Разбор связанной реализации](symbols-0742.md#sym-741357)

<a id="sym-743739"></a>

## SRigVMExecutionStackView::MakeEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMExecutionStackView.h, строка 216 · prototype

```
TSharedPtr<FRigStackEntry> SRigVMExecutionStackView::MakeEntry(ERigStackEntry::Type InEntryType,int32 InSubjectIndex,ERigVMOpCode InOpCode,const FString & InLabel,const FRigVMASTProxy & InProxy)
```

[Разбор связанной реализации](symbols-0742.md#sym-741358)

<a id="sym-743740"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMOnFocusOnLinkRequestedDelegate,URigVMLink *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMOnFocusOnLinkRequestedDelegate,URigVMLink *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743741"></a>

## SRigVMGraphBreakLinksWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 20 · function

```
SRigVMGraphBreakLinksWidget::SLATE_BEGIN_ARGS(SRigVMGraphBreakLinksWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-743742"></a>

## SRigVMGraphBreakLinksWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 21 · prototype

```
SRigVMGraphBreakLinksWidget::SLATE_ARGUMENT(FRigVMOnFocusOnLinkRequestedDelegate,OnFocusOnLink)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743743"></a>

## SRigVMGraphBreakLinksWidget::OnLinkDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 29 · prototype

```
UE_API void SRigVMGraphBreakLinksWidget::OnLinkDoubleClicked(const URigVMLink * InLink,EAssetTypeActivationMethod::Type ActivationMethod)
```

Комментарий исходника

```
Handler for when the user double clicks, presses enter, or presses space on an asset
```

<a id="sym-743744"></a>

## SRigVMGraphBreakLinksWidget::GenerateItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 31 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMGraphBreakLinksWidget::GenerateItemRow(URigVMLink * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741385)

<a id="sym-743745"></a>

## SRigVMGraphBreakLinksWidget::HandleItemMouseDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 36 · prototype

```
UE_API void SRigVMGraphBreakLinksWidget::HandleItemMouseDoubleClick(URigVMLink * InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741386)

<a id="sym-743746"></a>

## SRigVMGraphBreakLinksDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 45 · function

```
SRigVMGraphBreakLinksDialog::SLATE_BEGIN_ARGS(SRigVMGraphBreakLinksDialog)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-743747"></a>

## SRigVMGraphBreakLinksDialog::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 49 · prototype

```
SRigVMGraphBreakLinksDialog::SLATE_ARGUMENT(TArray<URigVMLink * >,Links)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743748"></a>

## SRigVMGraphBreakLinksDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 55 · prototype

```
UE_API EAppReturnType::Type SRigVMGraphBreakLinksDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0742.md#sym-741389)

<a id="sym-743749"></a>

## SRigVMGraphBreakLinksDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 61 · prototype

```
UE_API FReply SRigVMGraphBreakLinksDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0742.md#sym-741388)

<a id="sym-743750"></a>

## SRigVMGraphBreakLinksDialog::IsOkButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphBreakLinksWidget.h, строка 62 · prototype

```
UE_API bool SRigVMGraphBreakLinksDialog::IsOkButtonEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-743751"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTypeSelected,TRigVMTypeIndex)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTypeSelected,TRigVMTypeIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-743752"></a>

## SRigVMGraphChangePinType::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 21 · function

```
SRigVMGraphChangePinType::SLATE_BEGIN_ARGS(SRigVMGraphChangePinType)
```

AST · строки 21–24

```
22 Инициализирует — : _Types() , _OnTypeSelected(nullptr)
24 Пустое тело функции.
```

<a id="sym-743753"></a>

## SRigVMGraphChangePinType::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 26 · prototype

```
SRigVMGraphChangePinType::SLATE_ARGUMENT(TArray<TRigVMTypeIndex>,Types)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743754"></a>

## SRigVMGraphChangePinType::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 35 · prototype

```
UE_API FText SRigVMGraphChangePinType::GetBindingText(const FRigVMTemplateArgumentType & InType)
```

[Разбор связанной реализации](symbols-0742.md#sym-741393)

<a id="sym-743755"></a>

## SRigVMGraphChangePinType::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 36 · prototype

```
UE_API FText SRigVMGraphChangePinType::GetBindingText(URigVMPin * ModelPin) const
```

Реализация для этой записи пока не установлена.

<a id="sym-743756"></a>

## SRigVMGraphChangePinType::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 37 · prototype

```
UE_API FText SRigVMGraphChangePinType::GetBindingText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741394)

<a id="sym-743757"></a>

## SRigVMGraphChangePinType::GetBindingImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 38 · prototype

```
UE_API const FSlateBrush * SRigVMGraphChangePinType::GetBindingImage() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741395)

<a id="sym-743758"></a>

## SRigVMGraphChangePinType::GetBindingColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 39 · prototype

```
UE_API FLinearColor SRigVMGraphChangePinType::GetBindingColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741396)

<a id="sym-743759"></a>

## SRigVMGraphChangePinType::OnCanBindProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 40 · prototype

```
UE_API bool SRigVMGraphChangePinType::OnCanBindProperty(FProperty * InProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-743760"></a>

## SRigVMGraphChangePinType::OnCanBindToClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 41 · prototype

```
UE_API bool SRigVMGraphChangePinType::OnCanBindToClass(UClass * InClass) const
```

Реализация для этой записи пока не установлена.

<a id="sym-743761"></a>

## SRigVMGraphChangePinType::OnAddBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 42 · prototype

```
UE_API void SRigVMGraphChangePinType::OnAddBinding(FName InPropertyName,const TArray<FBindingChainElement> & InBindingChain)
```

Реализация для этой записи пока не установлена.

<a id="sym-743762"></a>

## SRigVMGraphChangePinType::FillPinTypeMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 43 · prototype

```
UE_API void SRigVMGraphChangePinType::FillPinTypeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0742.md#sym-741397)

<a id="sym-743763"></a>

## SRigVMGraphChangePinType::HandlePinTypeChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphChangePinType.h, строка 44 · prototype

```
UE_API void SRigVMGraphChangePinType::HandlePinTypeChanged(FRigVMTemplateArgumentType InType)
```

[Разбор связанной реализации](symbols-0742.md#sym-741401)

<a id="sym-743764"></a>

## SRigVMGraphFunctionBulkEditWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 18 · function

```
SRigVMGraphFunctionBulkEditWidget::SLATE_BEGIN_ARGS(SRigVMGraphFunctionBulkEditWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-743765"></a>

## SRigVMGraphFunctionBulkEditWidget::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 19 · prototype

```
SRigVMGraphFunctionBulkEditWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743766"></a>

## SRigVMGraphFunctionBulkEditWidget::OnGetAssetContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 26 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMGraphFunctionBulkEditWidget::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0742.md#sym-741403)

Комментарий исходника

```
Handler for when an asset context menu has been requested.
```

<a id="sym-743767"></a>

## SRigVMGraphFunctionBulkEditWidget::OnAssetsActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 29 · prototype

```
UE_API void SRigVMGraphFunctionBulkEditWidget::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-0742.md#sym-741404)

Комментарий исходника

```
Handler for when the user double clicks, presses enter, or presses space on an asset
```

<a id="sym-743768"></a>

## SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 32 · prototype

```
UE_API void SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets()
```

[Разбор связанной реализации](symbols-0742.md#sym-741405)

Комментарий исходника

```
Show a progress bar and load all of the assets
```

<a id="sym-743769"></a>

## SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 39 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets()
```

[Разбор связанной реализации](symbols-0742.md#sym-741407)

<a id="sym-743770"></a>

## SRigVMGraphFunctionBulkEditDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 48 · function

```
SRigVMGraphFunctionBulkEditDialog::SLATE_BEGIN_ARGS(SRigVMGraphFunctionBulkEditDialog)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-743771"></a>

## SRigVMGraphFunctionBulkEditDialog::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 52 · prototype

```
SRigVMGraphFunctionBulkEditDialog::SLATE_ARGUMENT(FRigVMEditorAssetInterfacePtr,Blueprint)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743772"></a>

## SRigVMGraphFunctionBulkEditDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 60 · prototype

```
UE_API EAppReturnType::Type SRigVMGraphFunctionBulkEditDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0742.md#sym-741411)

<a id="sym-743773"></a>

## SRigVMGraphFunctionBulkEditDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 66 · prototype

```
UE_API FReply SRigVMGraphFunctionBulkEditDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0742.md#sym-741410)

<a id="sym-743774"></a>

## SRigVMGraphFunctionBulkEditDialog::IsOkButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionBulkEditWidget.h, строка 67 · prototype

```
UE_API bool SRigVMGraphFunctionBulkEditDialog::IsOkButtonEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-743775"></a>

## SRigVMGraphFunctionLocalizationItem::SRigVMGraphFunctionLocalizationItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 18 · prototype

```
UE_API SRigVMGraphFunctionLocalizationItem::SRigVMGraphFunctionLocalizationItem(const FRigVMGraphFunctionIdentifier & InFunction)
```

[Разбор связанной реализации](symbols-0742.md#sym-741412)

<a id="sym-743776"></a>

## SRigVMGraphFunctionLocalizationTableRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 27 · function

```
SRigVMGraphFunctionLocalizationTableRow::SLATE_BEGIN_ARGS(SRigVMGraphFunctionLocalizationTableRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-743777"></a>

## SRigVMGraphFunctionLocalizationTableRow::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 28 · prototype

```
SRigVMGraphFunctionLocalizationTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743778"></a>

## SRigVMGraphFunctionLocalizationWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 36 · function

```
SRigVMGraphFunctionLocalizationWidget::SLATE_BEGIN_ARGS(SRigVMGraphFunctionLocalizationWidget)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-743779"></a>

## SRigVMGraphFunctionLocalizationWidget::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 37 · prototype

```
SRigVMGraphFunctionLocalizationWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743780"></a>

## SRigVMGraphFunctionLocalizationWidget::GenerateFunctionListRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 41 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMGraphFunctionLocalizationWidget::GenerateFunctionListRow(TSharedPtr<SRigVMGraphFunctionLocalizationItem> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741416)

<a id="sym-743781"></a>

## SRigVMGraphFunctionLocalizationWidget::IsFunctionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 42 · prototype

```
UE_API ECheckBoxState SRigVMGraphFunctionLocalizationWidget::IsFunctionEnabled(const FRigVMGraphFunctionIdentifier InFunction) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741417)

<a id="sym-743782"></a>

## SRigVMGraphFunctionLocalizationWidget::SetFunctionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 43 · prototype

```
UE_API void SRigVMGraphFunctionLocalizationWidget::SetFunctionEnabled(ECheckBoxState NewState,const FRigVMGraphFunctionIdentifier InFunction)
```

[Разбор связанной реализации](symbols-0742.md#sym-741418)

<a id="sym-743783"></a>

## SRigVMGraphFunctionLocalizationWidget::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 44 · prototype

```
UE_API bool SRigVMGraphFunctionLocalizationWidget::IsFunctionPublic(const FRigVMGraphFunctionIdentifier InFunction) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741419)

<a id="sym-743784"></a>

## SRigVMGraphFunctionLocalizationDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 60 · function

```
SRigVMGraphFunctionLocalizationDialog::SLATE_BEGIN_ARGS(SRigVMGraphFunctionLocalizationDialog)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-743785"></a>

## SRigVMGraphFunctionLocalizationDialog::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 64 · prototype

```
SRigVMGraphFunctionLocalizationDialog::SLATE_ARGUMENT(FRigVMGraphFunctionIdentifier,Function)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743786"></a>

## SRigVMGraphFunctionLocalizationDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 70 · prototype

```
UE_API EAppReturnType::Type SRigVMGraphFunctionLocalizationDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0742.md#sym-741423)

<a id="sym-743787"></a>

## SRigVMGraphFunctionLocalizationDialog::GetFunctionsToLocalize

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 71 · prototype

```
UE_API TArray<FRigVMGraphFunctionIdentifier> & SRigVMGraphFunctionLocalizationDialog::GetFunctionsToLocalize()
```

[Разбор связанной реализации](symbols-0742.md#sym-741424)

<a id="sym-743788"></a>

## SRigVMGraphFunctionLocalizationDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 77 · prototype

```
UE_API FReply SRigVMGraphFunctionLocalizationDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0742.md#sym-741421)

<a id="sym-743789"></a>

## SRigVMGraphFunctionLocalizationDialog::IsOkButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphFunctionLocalizationWidget.h, строка 78 · prototype

```
UE_API bool SRigVMGraphFunctionLocalizationDialog::IsOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741422)

<a id="sym-743790"></a>

## SRigVMGraphPinReorderHandle::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 28 · prototype

```
SRigVMGraphPinReorderHandle::DECLARE_DELEGATE_RetVal_ThreeParams(int32,FCanReorderDelegate,const URigVMPin *,const URigVMPin *,EItemDropZone)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FCanReorderDelegate,const URigVMPin *,const URigVMPin *,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743791"></a>

## SRigVMGraphPinReorderHandle::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 29 · prototype

```
SRigVMGraphPinReorderHandle::DECLARE_DELEGATE_ThreeParams(FReorderDelegate,const URigVMPin *,const URigVMPin *,EItemDropZone)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FReorderDelegate,const URigVMPin *,const URigVMPin *,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743792"></a>

## SRigVMGraphPinReorderHandle::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 31 · function

```
SRigVMGraphPinReorderHandle::SLATE_BEGIN_ARGS(SRigVMGraphPinReorderHandle)
```

AST · строки 31–36

```
32 Инициализирует — : _bIsInput(true) , _Width(50.f) , _Height(24.f) , _LineExtension(0.f)
36 Пустое тело функции.
```

<a id="sym-743793"></a>

## SRigVMGraphPinReorderHandle::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 37 · prototype

```
SRigVMGraphPinReorderHandle::SLATE_ARGUMENT(bool,bIsInput)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743794"></a>

## SRigVMGraphPinReorderHandle::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 49 · prototype

```
FReply SRigVMGraphPinReorderHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741428)

<a id="sym-743795"></a>

## SRigVMGraphPinReorderHandle::OnDragDetected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 50 · prototype

```
FReply SRigVMGraphPinReorderHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741429)

<a id="sym-743796"></a>

## SRigVMGraphPinReorderHandle::OnDragOver

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 51 · prototype

```
FReply SRigVMGraphPinReorderHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741430)

<a id="sym-743797"></a>

## SRigVMGraphPinReorderHandle::OnDragLeave

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 52 · prototype

```
void SRigVMGraphPinReorderHandle::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741431)

<a id="sym-743798"></a>

## SRigVMGraphPinReorderHandle::OnDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 53 · prototype

```
FReply SRigVMGraphPinReorderHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741432)

<a id="sym-743799"></a>

## SRigVMGraphPinReorderHandle::OnPaint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 55 · prototype

```
int32 SRigVMGraphPinReorderHandle::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741434)

<a id="sym-743800"></a>

## SRigVMGraphNode::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 73 · function

```
SRigVMGraphNode::SLATE_BEGIN_ARGS(SRigVMGraphNode)
```

AST · строки 73–77

```
74 Инициализирует — : _GraphNodeObj(nullptr) , _Enabled(true) , _PinDragDropEnabled(true)
77 Пустое тело функции.
```

<a id="sym-743801"></a>

## SRigVMGraphNode::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 79 · prototype

```
SRigVMGraphNode::SLATE_ARGUMENT(URigVMEdGraphNode *,GraphNodeObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743802"></a>

## SRigVMGraphNode::CreateTitleWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 88 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

[Разбор связанной реализации](symbols-0742.md#sym-741464)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-743803"></a>

## SRigVMGraphNode::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 90 · prototype

```
UE_API void SRigVMGraphNode::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741454)

<a id="sym-743804"></a>

## SRigVMGraphNode::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 91 · prototype

```
UE_API void SRigVMGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0742.md#sym-741455)

<a id="sym-743805"></a>

## SRigVMGraphNode::AddPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 92 · prototype

```
UE_API void SRigVMGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0742.md#sym-741456)

<a id="sym-743806"></a>

## SRigVMGraphNode::CreateStandardPinWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 93 · prototype

```
UE_API void SRigVMGraphNode::CreateStandardPinWidget(UEdGraphPin * CurPin)
```

[Разбор связанной реализации](symbols-0742.md#sym-741458)

<a id="sym-743807"></a>

## SRigVMGraphNode::SetDefaultTitleAreaWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 94 · function

```
void SRigVMGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

Выполняет присваивание TitleAreaWidget из DefaultTitleAreaWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в TitleAreaWidget значение DefaultTitleAreaWidget
```

<a id="sym-743808"></a>

## SRigVMGraphNode::GetNodeBodyBrush

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 98 · prototype

```
UE_API const FSlateBrush * SRigVMGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741459)

<a id="sym-743809"></a>

## SRigVMGraphNode::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 99 · prototype

```
UE_API FReply SRigVMGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741460)

<a id="sym-743810"></a>

## SRigVMGraphNode::OnMouseButtonDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 100 · prototype

```
UE_API FReply SRigVMGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741461)

<a id="sym-743811"></a>

## SRigVMGraphNode::CreateNodeContentArea

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 102 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0742.md#sym-741440)

<a id="sym-743812"></a>

## SRigVMGraphNode::GetNodeInfoPopups

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 103 · prototype

```
UE_API void SRigVMGraphNode::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741470)

<a id="sym-743813"></a>

## SRigVMGraphNode::GetOverlayWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 104 · prototype

```
UE_API TArray<FOverlayWidgetInfo> SRigVMGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741471)

<a id="sym-743814"></a>

## SRigVMGraphNode::OnFocusLost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 105 · prototype

```
UE_API void SRigVMGraphNode::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741472)

<a id="sym-743815"></a>

## SRigVMGraphNode::RefreshErrorInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 107 · prototype

```
UE_API void SRigVMGraphNode::RefreshErrorInfo()
```

[Разбор связанной реализации](symbols-0742.md#sym-741473)

<a id="sym-743816"></a>

## SRigVMGraphNode::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 108 · prototype

```
UE_API void SRigVMGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741474)

<a id="sym-743817"></a>

## SRigVMGraphNode::IsHidingPinWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 109 · function

```
bool SRigVMGraphNode::IsHidingPinWidgets() const
```

Возвращает результат UseLowDetailNodeContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает UseLowDetailNodeContent()
```

<a id="sym-743818"></a>

## SRigVMGraphNode::UseLowDetailPinNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 110 · prototype

```
UE_API bool SRigVMGraphNode::UseLowDetailPinNames() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741441)

<a id="sym-743819"></a>

## SRigVMGraphNode::UpdateGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 111 · prototype

```
UE_API void SRigVMGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0742.md#sym-741442)

<a id="sym-743820"></a>

## SRigVMGraphNode::UpdateStandardNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 112 · prototype

```
UE_API void SRigVMGraphNode::UpdateStandardNode()
```

[Разбор связанной реализации](symbols-0742.md#sym-741443)

<a id="sym-743821"></a>

## SRigVMGraphNode::UpdateCompactNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 113 · prototype

```
UE_API void SRigVMGraphNode::UpdateCompactNode()
```

[Разбор связанной реализации](symbols-0742.md#sym-741444)

<a id="sym-743822"></a>

## SRigVMGraphNode::GetPinTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 114 · prototype

```
UE_API TOptional<FSlateColor> SRigVMGraphNode::GetPinTextColor(const SGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741445)

<a id="sym-743823"></a>

## SRigVMGraphNode::OnPaint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 115 · prototype

```
UE_API int32 SRigVMGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741446)

<a id="sym-743824"></a>

## SRigVMGraphNode::CreateAddPinButton

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 117 · prototype

```
UE_API void SRigVMGraphNode::CreateAddPinButton()
```

[Разбор связанной реализации](symbols-0742.md#sym-741447)

<a id="sym-743825"></a>

## SRigVMGraphNode::CreateWorkflowWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 119 · prototype

```
UE_API void SRigVMGraphNode::CreateWorkflowWidgets()
```

[Разбор связанной реализации](symbols-0742.md#sym-741450)

<a id="sym-743826"></a>

## SRigVMGraphNode::OnAddPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 122 · prototype

```
UE_API FReply SRigVMGraphNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0742.md#sym-741449)

Комментарий исходника

```
Callback function executed when Add pin button is clicked
```

<a id="sym-743827"></a>

## SRigVMGraphNode::UseLowDetailNodeContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 126 · prototype

```
UE_API bool SRigVMGraphNode::UseLowDetailNodeContent() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741452)

<a id="sym-743828"></a>

## SRigVMGraphNode::GetLowDetailDesiredSize

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 128 · prototype

```
UE_API FVector2D SRigVMGraphNode::GetLowDetailDesiredSize() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741453)

<a id="sym-743829"></a>

## SRigVMGraphNode::GetTitleVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 130 · prototype

```
UE_API EVisibility SRigVMGraphNode::GetTitleVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741462)

<a id="sym-743830"></a>

## SRigVMGraphNode::GetArrayPlusButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 131 · prototype

```
UE_API EVisibility SRigVMGraphNode::GetArrayPlusButtonVisibility(URigVMPin * InModelPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741463)

<a id="sym-743831"></a>

## SRigVMGraphNode::GetPinLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 133 · prototype

```
UE_API FText SRigVMGraphNode::GetPinLabel(TWeakPtr<SGraphPin> GraphPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741465)

<a id="sym-743832"></a>

## SRigVMGraphNode::GetHighlightColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 135 · prototype

```
UE_API TOptional<FSlateColor> SRigVMGraphNode::GetHighlightColor(const SGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741466)

<a id="sym-743833"></a>

## SRigVMGraphNode::GetVariableLabelTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 136 · prototype

```
UE_API FSlateColor SRigVMGraphNode::GetVariableLabelTextColor(TWeakObjectPtr<URigVMFunctionReferenceNode> FunctionReferenceNode,FName InVariableName) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741467)

<a id="sym-743834"></a>

## SRigVMGraphNode::GetVariableLabelTooltipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 137 · prototype

```
UE_API FText SRigVMGraphNode::GetVariableLabelTooltipText(TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint,FName InVariableName) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741468)

<a id="sym-743835"></a>

## SRigVMGraphNode::HandleAddArrayElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 139 · prototype

```
UE_API FReply SRigVMGraphNode::HandleAddArrayElement(FString InModelPinPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741469)

<a id="sym-743836"></a>

## SRigVMGraphNode::HandleNodeTitleDirtied

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 141 · prototype

```
UE_API void SRigVMGraphNode::HandleNodeTitleDirtied()
```

[Разбор связанной реализации](symbols-0742.md#sym-741475)

<a id="sym-743837"></a>

## SRigVMGraphNode::HandleNodePinsChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 142 · prototype

```
UE_API void SRigVMGraphNode::HandleNodePinsChanged()
```

[Разбор связанной реализации](symbols-0742.md#sym-741476)

<a id="sym-743838"></a>

## SRigVMGraphNode::HandleNodeBeginRemoval

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 143 · prototype

```
UE_API void SRigVMGraphNode::HandleNodeBeginRemoval()
```

[Разбор связанной реализации](symbols-0742.md#sym-741480)

<a id="sym-743839"></a>

## SRigVMGraphNode::GetInstructionCountText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 145 · prototype

```
UE_API FText SRigVMGraphNode::GetInstructionCountText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741481)

<a id="sym-743840"></a>

## SRigVMGraphNode::GetInstructionDurationText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 146 · prototype

```
UE_API FText SRigVMGraphNode::GetInstructionDurationText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741482)

<a id="sym-743841"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 148 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphNode::OnOverrideWidgetMenu() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741483)

<a id="sym-743842"></a>

## SRigVMGraphNode::GetNodeTopologyVersion

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 152 · prototype

```
UE_API int32 SRigVMGraphNode::GetNodeTopologyVersion() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741488)

<a id="sym-743843"></a>

## SRigVMGraphNode::GetPinVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 153 · prototype

```
UE_API EVisibility SRigVMGraphNode::GetPinVisibility(int32 InPinInfoIndex,bool bAskingForSubPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741489)

<a id="sym-743844"></a>

## SRigVMGraphNode::GetExpanderImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 154 · prototype

```
UE_API const FSlateBrush * SRigVMGraphNode::GetExpanderImage(int32 InPinInfoIndex,bool bLeft,bool bHovered) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741490)

<a id="sym-743845"></a>

## SRigVMGraphNode::OnExpanderArrowClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 155 · prototype

```
UE_API FReply SRigVMGraphNode::OnExpanderArrowClicked(int32 InPinInfoIndex)
```

[Разбор связанной реализации](symbols-0742.md#sym-741491)

<a id="sym-743846"></a>

## SRigVMGraphNode::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 156 · prototype

```
UE_API void SRigVMGraphNode::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0742.md#sym-741492)

<a id="sym-743847"></a>

## SRigVMGraphNode::UpdatePinTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 157 · prototype

```
UE_API void SRigVMGraphNode::UpdatePinTreeView()
```

[Разбор связанной реализации](symbols-0742.md#sym-741493)

<a id="sym-743848"></a>

## SRigVMGraphNode::GetPinDefaultValueOverrideState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 158 · prototype

```
UE_API ERigVMNodeDefaultValueOverrideState::Type SRigVMGraphNode::GetPinDefaultValueOverrideState() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741502)

<a id="sym-743849"></a>

## SRigVMGraphNode::IsCategoryPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 159 · prototype

```
UE_API bool SRigVMGraphNode::IsCategoryPin(const SGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741503)

<a id="sym-743850"></a>

## SRigVMGraphNode::GetOverrideStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 160 · prototype

```
UE_API EOverrideWidgetStatus::Type SRigVMGraphNode::GetOverrideStatus() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741504)

<a id="sym-743851"></a>

## SRigVMGraphNode::GetPreviewHereColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 161 · prototype

```
UE_API FSlateColor SRigVMGraphNode::GetPreviewHereColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741505)

<a id="sym-743852"></a>

## SRigVMGraphNode::CanReorderExposedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 163 · prototype

```
int32 SRigVMGraphNode::CanReorderExposedPin(const URigVMPin * InPinToReorder,const URigVMPin * InTargetPin,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0742.md#sym-741506)

<a id="sym-743853"></a>

## SRigVMGraphNode::OnReorderExposedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 164 · prototype

```
void SRigVMGraphNode::OnReorderExposedPin(const URigVMPin * InPinToReorder,const URigVMPin * InTargetPin,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0742.md#sym-741507)

<a id="sym-743854"></a>

## SRigVMGraphNode::FPinInfoMetaData::SLATE_METADATA_TYPE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNode.h, строка 213 · function

```
SRigVMGraphNode::FPinInfoMetaData::SLATE_METADATA_TYPE(FPinInfoMetaData,ISlateMetaData)
```

Границы Ctags · строки 213–219

```
219 Пустое тело функции.
```

<a id="sym-743855"></a>

## SRigVMGraphNodeComment::SRigVMGraphNodeComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 16 · prototype

```
UE_API SRigVMGraphNodeComment::SRigVMGraphNodeComment()
```

[Разбор связанной реализации](symbols-0742.md#sym-741508)

<a id="sym-743856"></a>

## SRigVMGraphNodeComment::OnMouseButtonUp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 18 · prototype

```
UE_API FReply SRigVMGraphNodeComment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741509)

<a id="sym-743857"></a>

## SRigVMGraphNodeComment::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 19 · prototype

```
UE_API void SRigVMGraphNodeComment::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741510)

<a id="sym-743858"></a>

## SRigVMGraphNodeComment::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 20 · prototype

```
UE_API void SRigVMGraphNodeComment::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741511)

<a id="sym-743859"></a>

## SRigVMGraphNodeComment::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 21 · prototype

```
UE_API void SRigVMGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0742.md#sym-741512)

<a id="sym-743860"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 25 · prototype

```
UE_API bool SRigVMGraphNodeComment::IsNodeUnderComment(UEdGraphNode_Comment * InCommentNode,const TSharedRef<SGraphNode> InNodeWidget) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741513)

<a id="sym-743861"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 26 · prototype

```
UE_API bool SRigVMGraphNodeComment::IsNodeUnderComment(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741514)

<a id="sym-743862"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 27 · prototype

```
UE_API bool SRigVMGraphNodeComment::IsNodeUnderComment(const FVector2f & InNodePosition) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741515)

<a id="sym-743863"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeComment.h, строка 28 · prototype

```
UE_API bool SRigVMGraphNodeComment::IsNodeUnderComment(const FVector2f & InCommentPosition,const FVector2f & InNodePosition) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741516)

<a id="sym-743864"></a>

## SRigVMGraphNodeKnot::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 13 · function

```
SRigVMGraphNodeKnot::SLATE_BEGIN_ARGS(SRigVMGraphNodeKnot)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-743865"></a>

## SRigVMGraphNodeKnot::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 14 · prototype

```
SRigVMGraphNodeKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743866"></a>

## SRigVMGraphNodeKnot::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 19 · prototype

```
UE_API void SRigVMGraphNodeKnot::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741520)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-743867"></a>

## SRigVMGraphNodeKnot::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 20 · prototype

```
UE_API void SRigVMGraphNodeKnot::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0742.md#sym-741521)

<a id="sym-743868"></a>

## SRigVMGraphNodeKnot::CreatePinWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 21 · prototype

```
UE_API TSharedPtr<SGraphPin> SRigVMGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741523)

<a id="sym-743869"></a>

## SRigVMGraphNodeKnot::HandleNodeBeginRemoval

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 23 · prototype

```
UE_API void SRigVMGraphNodeKnot::HandleNodeBeginRemoval()
```

[Разбор связанной реализации](symbols-0742.md#sym-741522)

<a id="sym-743870"></a>

## SRigVMGraphNodeKnot::UpdateGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphNodeKnot.h, строка 24 · prototype

```
UE_API void SRigVMGraphNodeKnot::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0742.md#sym-741524)

<a id="sym-743871"></a>

## SRigVMGraphPinCategory::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCategory.h, строка 15 · function

```
SRigVMGraphPinCategory::SLATE_BEGIN_ARGS(SRigVMGraphPinCategory)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-743872"></a>

## SRigVMGraphPinCategory::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCategory.h, строка 17 · prototype

```
SRigVMGraphPinCategory::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743873"></a>

## SRigVMGraphPinCategory::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCategory.h, строка 21 · prototype

```
UE_API FReply SRigVMGraphPinCategory::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741526)

<a id="sym-743874"></a>

## SRigVMGraphPinCategory::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCategory.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinCategory::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741527)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743875"></a>

## SRigVMGraphPinCategory::GetPinIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCategory.h, строка 27 · function

```
const FSlateBrush * SRigVMGraphPinCategory::GetPinIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-743876"></a>

## SRigVMGraphPinCurveFloat::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 17 · function

```
SRigVMGraphPinCurveFloat::SLATE_BEGIN_ARGS(SRigVMGraphPinCurveFloat)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-743877"></a>

## SRigVMGraphPinCurveFloat::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 18 · prototype

```
SRigVMGraphPinCurveFloat::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743878"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 24 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TArray<FRichCurveEditInfoConst> SRigVMGraphPinCurveFloat::GetCurves() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741531)

<a id="sym-743879"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 26 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void SRigVMGraphPinCurveFloat::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741532)

<a id="sym-743880"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 27 · prototype

```
UE_API TArray<FRichCurveEditInfo> SRigVMGraphPinCurveFloat::GetCurves()
```

[Разбор связанной реализации](symbols-0742.md#sym-741533)

<a id="sym-743881"></a>

## SRigVMGraphPinCurveFloat::ModifyOwner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 28 · prototype

```
UE_API void SRigVMGraphPinCurveFloat::ModifyOwner()
```

[Разбор связанной реализации](symbols-0742.md#sym-741535)

<a id="sym-743882"></a>

## SRigVMGraphPinCurveFloat::GetOwners

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 29 · prototype

```
UE_API TArray<const UObject * > SRigVMGraphPinCurveFloat::GetOwners() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741536)

<a id="sym-743883"></a>

## SRigVMGraphPinCurveFloat::MakeTransactional

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 30 · prototype

```
UE_API void SRigVMGraphPinCurveFloat::MakeTransactional()
```

[Разбор связанной реализации](symbols-0742.md#sym-741537)

<a id="sym-743884"></a>

## SRigVMGraphPinCurveFloat::OnCurveChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 31 · prototype

```
UE_API void SRigVMGraphPinCurveFloat::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-0742.md#sym-741539)

<a id="sym-743885"></a>

## SRigVMGraphPinCurveFloat::IsValidCurve

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 32 · prototype

```
UE_API bool SRigVMGraphPinCurveFloat::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741538)

<a id="sym-743886"></a>

## SRigVMGraphPinCurveFloat::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinCurveFloat::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741529)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743887"></a>

## SRigVMGraphPinCurveFloat::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 38 · prototype

```
UE_API void SRigVMGraphPinCurveFloat::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741530)

<a id="sym-743888"></a>

## SRigVMGraphPinCurveFloat::UpdateAndGetCurve

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinCurveFloat.h, строка 41 · prototype

```
UE_API FRuntimeFloatCurve & SRigVMGraphPinCurveFloat::UpdateAndGetCurve()
```

[Разбор связанной реализации](symbols-0742.md#sym-741534)

<a id="sym-743889"></a>

## SRigVMGraphPinEditableNameValueWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 27 · function

```
SRigVMGraphPinEditableNameValueWidget::SLATE_BEGIN_ARGS(SRigVMGraphPinEditableNameValueWidget)
```

AST · строки 27–37

```
28 Инициализирует — : _Content() , _ContentPadding(FMargin(3.0, 3.0)) , _OptionsSource() , _OnSelectionChanged() , _OnGenerateWidget() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true)
37 Пустое тело функции.
```

<a id="sym-743890"></a>

## SRigVMGraphPinEditableNameValueWidget::SLATE_DEFAULT_SLOT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 40 · prototype

```
SRigVMGraphPinEditableNameValueWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-743891"></a>

## SRigVMGraphPinEditableNameValueWidget::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 77 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::ClearSelection()
```

[Разбор связанной реализации](symbols-0742.md#sym-741541)

<a id="sym-743892"></a>

## SRigVMGraphPinEditableNameValueWidget::SetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 79 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::SetSelectedItem(TSharedPtr<FString> InSelectedItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741542)

<a id="sym-743893"></a>

## SRigVMGraphPinEditableNameValueWidget::GetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 82 · prototype

```
UE_API TSharedPtr<FString> SRigVMGraphPinEditableNameValueWidget::GetSelectedItem()
```

[Разбор связанной реализации](symbols-0742.md#sym-741543)

Комментарий исходника

```
@return the item currently selected by the combo box.
```

<a id="sym-743894"></a>

## SRigVMGraphPinEditableNameValueWidget::RefreshOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 89 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::RefreshOptions()
```

[Разбор связанной реализации](symbols-0742.md#sym-741544)

Комментарий исходника

```
Requests a list refresh after updating options
Call SetSelectedItem to update the selected item if required
@see SetSelectedItem
```

<a id="sym-743895"></a>

## SRigVMGraphPinEditableNameValueWidget::GenerateMenuItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 94 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMGraphPinEditableNameValueWidget::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741545)

Комментарий исходника

```
Generate a row for the InItem in the combo box's list (passed in as OwnerTable). Do this by calling the user-specified OnGenerateWidget
```

<a id="sym-743896"></a>

## SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 97 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-0742.md#sym-741546)

Комментарий исходника

```
** Called if the menu is closed
```

<a id="sym-743897"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSelectionChanged_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 100 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741550)

Комментарий исходника

```
Invoked when the selection in the list changes
```

<a id="sym-743898"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 103 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::OnSearchTextChanged(const FText & ChangedText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741551)

Комментарий исходника

```
Invoked when the search text changes
```

<a id="sym-743899"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 106 · prototype

```
UE_API void SRigVMGraphPinEditableNameValueWidget::OnSearchTextCommitted(const FText & ChangedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0742.md#sym-741552)

Комментарий исходника

```
Invoked when the search is committed
```

<a id="sym-743900"></a>

## SRigVMGraphPinEditableNameValueWidget::OnButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 109 · prototype

```
UE_API FReply SRigVMGraphPinEditableNameValueWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741553)

Комментарий исходника

```
Handle clicking on the content menu
```

<a id="sym-743901"></a>

## SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEditableNameValueWidget.h, строка 133 · prototype

```
UE_API EActiveTimerReturnType SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741548)

Комментарий исходника

```
Used to focus the name box immediately following construction
```

<a id="sym-743902"></a>

## SRigVMEnumPicker::DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 17 · prototype

```
SRigVMEnumPicker::DECLARE_DELEGATE_RetVal(TObjectPtr<UEnum>,FGetCurrentEnum)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TObjectPtr<UEnum>,FGetCurrentEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743903"></a>

## SRigVMEnumPicker::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 19 · function

```
SRigVMEnumPicker::SLATE_BEGIN_ARGS(SRigVMEnumPicker)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-743904"></a>

## SRigVMEnumPicker::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 20 · prototype

```
SRigVMEnumPicker::SLATE_EVENT(SSearchableComboBox::FOnSelectionChanged,OnEnumChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-743905"></a>

## SRigVMEnumPicker::HandleControlEnumChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 29 · function

```
void SRigVMEnumPicker::HandleControlEnumChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionInfo)
```

AST · строки 29–35

```
31 Если (OnEnumChangedDelegate.IsBound())
33   Возвращает OnEnumChangedDelegate.Execute(InItem, InSelectionInfo)
```

<a id="sym-743906"></a>

## SRigVMEnumPicker::GetCurrentEnum

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 37 · function

```
UEnum * SRigVMEnumPicker::GetCurrentEnum()
```

AST · строки 37–44

```
39 Если (GetCurrentEnumDelegate.IsBound())
41   Возвращает GetCurrentEnumDelegate.Execute()
43 Возвращает nullptr
```

<a id="sym-743907"></a>

## SRigVMEnumPicker::OnGetEnumNameWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 46 · prototype

```
UE_API TSharedRef<SWidget> SRigVMEnumPicker::OnGetEnumNameWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741556)

<a id="sym-743908"></a>

## SRigVMEnumPicker::PopulateEnumOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 47 · prototype

```
UE_API void SRigVMEnumPicker::PopulateEnumOptions()
```

[Разбор связанной реализации](symbols-0742.md#sym-741557)

<a id="sym-743909"></a>

## SRigVMGraphPinEnumPicker::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 58 · function

```
SRigVMGraphPinEnumPicker::SLATE_BEGIN_ARGS(SRigVMGraphPinEnumPicker)
```

AST · строки 58–59

```
59 Инициализирует — : _ModelPin(nullptr)
59 Пустое тело функции.
```

<a id="sym-743910"></a>

## SRigVMGraphPinEnumPicker::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 60 · prototype

```
SRigVMGraphPinEnumPicker::SLATE_ARGUMENT(URigVMPin *,ModelPin)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743911"></a>

## SRigVMGraphPinEnumPicker::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 67 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinEnumPicker::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741559)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743912"></a>

## SRigVMGraphPinEnumPicker::HandleControlEnumChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinEnumPicker.h, строка 70 · prototype

```
UE_API void SRigVMGraphPinEnumPicker::HandleControlEnumChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741561)

<a id="sym-743913"></a>

## SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 20 · prototype

```
SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_OneParam(const TArray<TSharedPtr<FRigVMStringWithTag>> *,FOnGetNameListContent,URigVMPin *)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<TSharedPtr<FRigVMStringWithTag>> *,FOnGetNameListContent,URigVMPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-743914"></a>

## SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 21 · prototype

```
SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal(const TArray<TSharedPtr<FRigVMStringWithTag>>,FOnGetNameFromSelection)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<TSharedPtr<FRigVMStringWithTag>>,FOnGetNameFromSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-743915"></a>

## SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 22 · prototype

```
SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnGetSelectedClicked,URigVMEdGraph *,URigVMPin *,FString)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnGetSelectedClicked,URigVMEdGraph *,URigVMPin *,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743916"></a>

## SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 23 · prototype

```
SRigVMGraphPinNameList::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnBrowseClicked,URigVMEdGraph *,URigVMPin *,FString)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnBrowseClicked,URigVMEdGraph *,URigVMPin *,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-743917"></a>

## SRigVMGraphPinNameList::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 25 · function

```
SRigVMGraphPinNameList::SLATE_BEGIN_ARGS(SRigVMGraphPinNameList)
```

AST · строки 25–30

```
26 Инициализирует — : _MarkupInvalidItems(true) , _EnableNameListCache(true) , _SearchHintText(NSLOCTEXT("SRigVMGraphPinNameList", "Search", "Search")) , _AllowUserProvidedText(false)
30 Пустое тело функции.
```

<a id="sym-743918"></a>

## SRigVMGraphPinNameList::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 32 · prototype

```
SRigVMGraphPinNameList::SLATE_ARGUMENT(URigVMPin *,ModelPin)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743919"></a>

## SRigVMGraphPinNameList::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 49 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinNameList::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741563)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743920"></a>

## SRigVMGraphPinNameList::GetNameList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 52 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * SRigVMGraphPinNameList::GetNameList(bool bForContent=true) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741564)

<a id="sym-743921"></a>

## SRigVMGraphPinNameList::GetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 53 · prototype

```
UE_API FText SRigVMGraphPinNameList::GetNameListText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741565)

<a id="sym-743922"></a>

## SRigVMGraphPinNameList::GetNameColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 54 · prototype

```
UE_API FSlateColor SRigVMGraphPinNameList::GetNameColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741568)

<a id="sym-743923"></a>

## SRigVMGraphPinNameList::SetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 55 · prototype

```
UE_API void SRigVMGraphPinNameList::SetNameListText(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741566)

<a id="sym-743924"></a>

## SRigVMGraphPinNameList::UpdateNameLists

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 56 · prototype

```
UE_API void SRigVMGraphPinNameList::UpdateNameLists(bool bUpdateCurrent=true,bool bUpdateValidation=true)
```

[Разбор связанной реализации](symbols-0742.md#sym-741567)

<a id="sym-743925"></a>

## SRigVMGraphPinNameList::MakeNameListItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 58 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinNameList::MakeNameListItemWidget(TSharedPtr<FRigVMStringWithTag> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741569)

<a id="sym-743926"></a>

## SRigVMGraphPinNameList::OnNameListChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 59 · prototype

```
UE_API void SRigVMGraphPinNameList::OnNameListChanged(TSharedPtr<FRigVMStringWithTag> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741570)

<a id="sym-743927"></a>

## SRigVMGraphPinNameList::OnNameListComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 60 · prototype

```
UE_API void SRigVMGraphPinNameList::OnNameListComboBox()
```

[Разбор связанной реализации](symbols-0742.md#sym-741571)

<a id="sym-743928"></a>

## SRigVMGraphPinNameList::OnGetWidgetForeground

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 75 · prototype

```
UE_API FSlateColor SRigVMGraphPinNameList::OnGetWidgetForeground() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741572)

Комментарий исходника

```
Helper buttons.
```

<a id="sym-743929"></a>

## SRigVMGraphPinNameList::OnGetWidgetBackground

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 76 · prototype

```
UE_API FSlateColor SRigVMGraphPinNameList::OnGetWidgetBackground() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741573)

<a id="sym-743930"></a>

## SRigVMGraphPinNameList::HandleGetSelectedClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 77 · prototype

```
UE_API FReply SRigVMGraphPinNameList::HandleGetSelectedClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741574)

<a id="sym-743931"></a>

## SRigVMGraphPinNameList::HandleBrowseClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameList.h, строка 78 · prototype

```
UE_API FReply SRigVMGraphPinNameList::HandleBrowseClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741575)

<a id="sym-743932"></a>

## SRigVMGraphPinNameListValueWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 28 · function

```
SRigVMGraphPinNameListValueWidget::SLATE_BEGIN_ARGS(SRigVMGraphPinNameListValueWidget)
```

AST · строки 28–40

```
29 Инициализирует — : _Content() , _ContentPadding(FMargin(3.0, 3.0)) , _OptionsSource() , _OnSelectionChanged() , _OnGenerateWidget() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true) , _SearchHintText(NSLOCTEXT("SRigVMGraphPinNameListValueWidget", "Search", "Search")) , _AllowUserProvidedText(false)
40 Пустое тело функции.
```

<a id="sym-743933"></a>

## SRigVMGraphPinNameListValueWidget::SLATE_DEFAULT_SLOT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 43 · prototype

```
SRigVMGraphPinNameListValueWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-743934"></a>

## SRigVMGraphPinNameListValueWidget::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 90 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::ClearSelection()
```

[Разбор связанной реализации](symbols-0742.md#sym-741577)

<a id="sym-743935"></a>

## SRigVMGraphPinNameListValueWidget::SetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 92 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::SetSelectedItem(TSharedPtr<FRigVMStringWithTag> InSelectedItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741578)

<a id="sym-743936"></a>

## SRigVMGraphPinNameListValueWidget::SetOptionsSource

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 93 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::SetOptionsSource(const TArray<TSharedPtr<FRigVMStringWithTag>> * InOptionsSource)
```

[Разбор связанной реализации](symbols-0742.md#sym-741579)

<a id="sym-743937"></a>

## SRigVMGraphPinNameListValueWidget::GetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 96 · prototype

```
UE_API TSharedPtr<FRigVMStringWithTag> SRigVMGraphPinNameListValueWidget::GetSelectedItem()
```

[Разбор связанной реализации](symbols-0742.md#sym-741580)

Комментарий исходника

```
@return the item currently selected by the combo box.
```

<a id="sym-743938"></a>

## SRigVMGraphPinNameListValueWidget::RefreshOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 103 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::RefreshOptions()
```

[Разбор связанной реализации](symbols-0742.md#sym-741581)

Комментарий исходника

```
Requests a list refresh after updating options
Call SetSelectedItem to update the selected item if required
@see SetSelectedItem
```

<a id="sym-743939"></a>

## SRigVMGraphPinNameListValueWidget::GenerateMenuItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 108 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMGraphPinNameListValueWidget::GenerateMenuItemRow(TSharedPtr<FRigVMStringWithTag> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741582)

Комментарий исходника

```
Generate a row for the InItem in the combo box's list (passed in as OwnerTable). Do this by calling the user-specified OnGenerateWidget
```

<a id="sym-743940"></a>

## SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 111 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-0742.md#sym-741583)

Комментарий исходника

```
** Called if the menu is closed
```

<a id="sym-743941"></a>

## SRigVMGraphPinNameListValueWidget::OnSelectionChanged_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 114 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::OnSelectionChanged_Internal(TSharedPtr<FRigVMStringWithTag> ProposedSelection,ESelectInfo::Type SelectInfo,bool bForce=false)
```

[Разбор связанной реализации](symbols-0742.md#sym-741587)

Комментарий исходника

```
Invoked when the selection in the list changes
```

<a id="sym-743942"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 117 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::OnSearchTextChanged(const FText & ChangedText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741588)

Комментарий исходника

```
Invoked when the search text changes
```

<a id="sym-743943"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 120 · prototype

```
UE_API void SRigVMGraphPinNameListValueWidget::OnSearchTextCommitted(const FText & ChangedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0742.md#sym-741589)

Комментарий исходника

```
Invoked when the search is committed
```

<a id="sym-743944"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 123 · prototype

```
UE_API FReply SRigVMGraphPinNameListValueWidget::OnSearchTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741590)

Комментарий исходника

```
Special case handling for search box key commands
```

<a id="sym-743945"></a>

## SRigVMGraphPinNameListValueWidget::OnComboListKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 126 · prototype

```
UE_API FReply SRigVMGraphPinNameListValueWidget::OnComboListKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741591)

Комментарий исходника

```
Special case handling for combo list key commands
```

<a id="sym-743946"></a>

## SRigVMGraphPinNameListValueWidget::OnButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 129 · prototype

```
UE_API FReply SRigVMGraphPinNameListValueWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741592)

Комментарий исходника

```
Handle clicking on the content menu
```

<a id="sym-743947"></a>

## SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinNameListValueWidget.h, строка 154 · prototype

```
UE_API EActiveTimerReturnType SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741585)

Комментарий исходника

```
Used to focus the name box immediately following construction
```

<a id="sym-743948"></a>

## SRigVMGraphPinQuat::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 17 · function

```
SRigVMGraphPinQuat::SLATE_BEGIN_ARGS(SRigVMGraphPinQuat)
```

AST · строки 17–19

```
18 Инициализирует — : _ModelPin(nullptr)
19 Пустое тело функции.
```

<a id="sym-743949"></a>

## SRigVMGraphPinQuat::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 20 · prototype

```
SRigVMGraphPinQuat::SLATE_ARGUMENT(URigVMPin *,ModelPin)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743950"></a>

## SRigVMGraphPinQuat::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinQuat::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741594)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743951"></a>

## SRigVMGraphPinQuat::GetRotator

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 32 · prototype

```
UE_API TOptional<FRotator> SRigVMGraphPinQuat::GetRotator() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741595)

<a id="sym-743952"></a>

## SRigVMGraphPinQuat::OnRotatorCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 33 · prototype

```
UE_API void SRigVMGraphPinQuat::OnRotatorCommitted(FRotator InRotator,ETextCommit::Type InCommitType,bool bUndoRedo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741596)

<a id="sym-743953"></a>

## SRigVMGraphPinQuat::GetRotatorComponent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 34 · prototype

```
UE_API TOptional<float> SRigVMGraphPinQuat::GetRotatorComponent(int32 InComponent) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741597)

<a id="sym-743954"></a>

## SRigVMGraphPinQuat::OnRotatorComponentChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 35 · prototype

```
UE_API void SRigVMGraphPinQuat::OnRotatorComponentChanged(float InValue,int32 InComponent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741598)

<a id="sym-743955"></a>

## SRigVMGraphPinQuat::OnRotatorComponentCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinQuat.h, строка 36 · prototype

```
UE_API void SRigVMGraphPinQuat::OnRotatorComponentCommitted(float InValue,ETextCommit::Type InCommitType,int32 InComponent,bool bUndoRedo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741599)

<a id="sym-743956"></a>

## SRigVMGraphPinUserDataNameSpace::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 16 · function

```
SRigVMGraphPinUserDataNameSpace::SLATE_BEGIN_ARGS(SRigVMGraphPinUserDataNameSpace)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-743957"></a>

## SRigVMGraphPinUserDataNameSpace::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 17 · prototype

```
SRigVMGraphPinUserDataNameSpace::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-743958"></a>

## SRigVMGraphPinUserDataNameSpace::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 23 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinUserDataNameSpace::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741601)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743959"></a>

## SRigVMGraphPinUserDataNameSpace::GetNameSpaceText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 26 · prototype

```
UE_API FText SRigVMGraphPinUserDataNameSpace::GetNameSpaceText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741602)

<a id="sym-743960"></a>

## SRigVMGraphPinUserDataNameSpace::SetNameSpaceText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 27 · prototype

```
UE_API void SRigVMGraphPinUserDataNameSpace::SetNameSpaceText(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741603)

<a id="sym-743961"></a>

## SRigVMGraphPinUserDataNameSpace::MakeNameSpaceItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinUserDataNameSpace::MakeNameSpaceItemWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741604)

<a id="sym-743962"></a>

## SRigVMGraphPinUserDataNameSpace::OnNameSpaceChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 30 · prototype

```
UE_API void SRigVMGraphPinUserDataNameSpace::OnNameSpaceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741605)

<a id="sym-743963"></a>

## SRigVMGraphPinUserDataNameSpace::OnNameSpaceComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 31 · prototype

```
UE_API void SRigVMGraphPinUserDataNameSpace::OnNameSpaceComboBox()
```

[Разбор связанной реализации](symbols-0742.md#sym-741606)

<a id="sym-743964"></a>

## SRigVMGraphPinUserDataNameSpace::GetNameSpaces

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataNameSpace.h, строка 32 · prototype

```
UE_API TArray<TSharedPtr<FString>> & SRigVMGraphPinUserDataNameSpace::GetNameSpaces()
```

[Разбор связанной реализации](symbols-0742.md#sym-741607)

<a id="sym-743965"></a>

## SRigVMUserDataPath::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 22 · function

```
SRigVMUserDataPath::SLATE_BEGIN_ARGS(SRigVMUserDataPath)
```

AST · строки 22–24

```
23 Инициализирует — : _ModelPins()
24 Пустое тело функции.
```

<a id="sym-743966"></a>

## SRigVMUserDataPath::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 26 · prototype

```
SRigVMUserDataPath::SLATE_ARGUMENT(TArray<URigVMPin * >,ModelPins)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743967"></a>

## SRigVMUserDataPath::GetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 34 · prototype

```
UE_API FString SRigVMUserDataPath::GetUserDataPath(URigVMPin * ModelPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741611)

<a id="sym-743968"></a>

## SRigVMUserDataPath::GetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 35 · prototype

```
UE_API FString SRigVMUserDataPath::GetUserDataPath() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741612)

<a id="sym-743969"></a>

## SRigVMUserDataPath::GetUserDataPathText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 36 · function

```
FText SRigVMUserDataPath::GetUserDataPathText() const
```

AST · строки 36–36

```
36 Возвращает FText::FromString(GetUserDataPath())
```

<a id="sym-743970"></a>

## SRigVMUserDataPath::GetUserDataIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 37 · prototype

```
UE_API const FSlateBrush * SRigVMUserDataPath::GetUserDataIcon() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741613)

<a id="sym-743971"></a>

## SRigVMUserDataPath::GetUserDataColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 38 · prototype

```
UE_API FLinearColor SRigVMUserDataPath::GetUserDataColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741615)

<a id="sym-743972"></a>

## SRigVMUserDataPath::GetUserDataIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 39 · prototype

```
UE_API const FSlateBrush * SRigVMUserDataPath::GetUserDataIcon(const UNameSpacedUserData::FUserData * InUserData) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741614)

<a id="sym-743973"></a>

## SRigVMUserDataPath::GetUserDataColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 40 · prototype

```
UE_API FLinearColor SRigVMUserDataPath::GetUserDataColor(const UNameSpacedUserData::FUserData * InUserData) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741616)

<a id="sym-743974"></a>

## SRigVMUserDataPath::GetTopLevelMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 41 · prototype

```
UE_API TSharedRef<SWidget> SRigVMUserDataPath::GetTopLevelMenuContent()
```

[Разбор связанной реализации](symbols-0742.md#sym-741617)

<a id="sym-743975"></a>

## SRigVMUserDataPath::FillUserDataPathMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 42 · prototype

```
UE_API void SRigVMUserDataPath::FillUserDataPathMenu(FMenuBuilder & InMenuBuilder,FString InParentPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741618)

<a id="sym-743976"></a>

## SRigVMUserDataPath::HandleSetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 43 · prototype

```
UE_API void SRigVMUserDataPath::HandleSetUserDataPath(FString InUserDataPath)
```

[Разбор связанной реализации](symbols-0742.md#sym-741619)

<a id="sym-743977"></a>

## SRigVMUserDataPath::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 45 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr SRigVMUserDataPath::GetRigVMAssetInterface() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741620)

<a id="sym-743978"></a>

## SRigVMUserDataPath::GetUserDataNameSpace

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 46 · prototype

```
UE_API FString SRigVMUserDataPath::GetUserDataNameSpace(URigVMPin * ModelPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741621)

<a id="sym-743979"></a>

## SRigVMUserDataPath::GetUserDataNameSpace

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 47 · prototype

```
UE_API FString SRigVMUserDataPath::GetUserDataNameSpace() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741622)

<a id="sym-743980"></a>

## SRigVMUserDataPath::GetUserDataObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 48 · prototype

```
UE_API const UNameSpacedUserData * SRigVMUserDataPath::GetUserDataObject() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741623)

<a id="sym-743981"></a>

## SRigVMUserDataPath::GetUserData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 49 · prototype

```
UE_API const UNameSpacedUserData::FUserData * SRigVMUserDataPath::GetUserData() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741624)

<a id="sym-743982"></a>

## SRigVMGraphPinUserDataPath::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 60 · function

```
SRigVMGraphPinUserDataPath::SLATE_BEGIN_ARGS(SRigVMGraphPinUserDataPath)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-743983"></a>

## SRigVMGraphPinUserDataPath::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 62 · prototype

```
SRigVMGraphPinUserDataPath::SLATE_ARGUMENT(TArray<URigVMPin * >,ModelPins)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743984"></a>

## SRigVMGraphPinUserDataPath::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinUserDataPath.h, строка 71 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinUserDataPath::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741626)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-743985"></a>

## SRigVMGraphVariableBinding::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 20 · function

```
SRigVMGraphVariableBinding::SLATE_BEGIN_ARGS(SRigVMGraphVariableBinding)
```

AST · строки 20–25

```
21 Инициализирует — : _ModelPins() , _Asset(nullptr) , _Blueprint(nullptr) , _CanRemoveBinding(true)
25 Пустое тело функции.
```

<a id="sym-743986"></a>

## SRigVMGraphVariableBinding::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 27 · prototype

```
SRigVMGraphVariableBinding::SLATE_ARGUMENT(TArray<URigVMPin * >,ModelPins)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-743987"></a>

## SRigVMGraphVariableBinding::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 39 · prototype

```
UE_API FText SRigVMGraphVariableBinding::GetBindingText(URigVMPin * ModelPin) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741629)

<a id="sym-743988"></a>

## SRigVMGraphVariableBinding::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 40 · prototype

```
UE_API FText SRigVMGraphVariableBinding::GetBindingText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741630)

<a id="sym-743989"></a>

## SRigVMGraphVariableBinding::GetBindingImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 41 · prototype

```
UE_API const FSlateBrush * SRigVMGraphVariableBinding::GetBindingImage() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741631)

<a id="sym-743990"></a>

## SRigVMGraphVariableBinding::GetBindingColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 42 · prototype

```
UE_API FLinearColor SRigVMGraphVariableBinding::GetBindingColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741632)

<a id="sym-743991"></a>

## SRigVMGraphVariableBinding::OnCanBindProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 43 · prototype

```
UE_API bool SRigVMGraphVariableBinding::OnCanBindProperty(FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741633)

<a id="sym-743992"></a>

## SRigVMGraphVariableBinding::OnCanBindToClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 44 · prototype

```
UE_API bool SRigVMGraphVariableBinding::OnCanBindToClass(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741634)

<a id="sym-743993"></a>

## SRigVMGraphVariableBinding::OnAddBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 45 · prototype

```
UE_API void SRigVMGraphVariableBinding::OnAddBinding(FName InPropertyName,const TArray<FBindingChainElement> & InBindingChain)
```

[Разбор связанной реализации](symbols-0742.md#sym-741635)

<a id="sym-743994"></a>

## SRigVMGraphVariableBinding::OnCanRemoveBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 46 · prototype

```
UE_API bool SRigVMGraphVariableBinding::OnCanRemoveBinding(FName InPropertyName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741636)

<a id="sym-743995"></a>

## SRigVMGraphVariableBinding::OnRemoveBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 47 · prototype

```
UE_API void SRigVMGraphVariableBinding::OnRemoveBinding(FName InPropertyName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741637)

<a id="sym-743996"></a>

## SRigVMGraphVariableBinding::FillLocalVariableMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 48 · prototype

```
UE_API void SRigVMGraphVariableBinding::FillLocalVariableMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0742.md#sym-741638)

<a id="sym-743997"></a>

## SRigVMGraphVariableBinding::HandleBindToLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 49 · prototype

```
UE_API void SRigVMGraphVariableBinding::HandleBindToLocalVariable(FRigVMGraphVariableDescription InLocalVariable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741639)

<a id="sym-743998"></a>

## SRigVMGraphPinVariableBinding::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 61 · function

```
SRigVMGraphPinVariableBinding::SLATE_BEGIN_ARGS(SRigVMGraphPinVariableBinding)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-743999"></a>

## SRigVMGraphPinVariableBinding::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 63 · prototype

```
SRigVMGraphPinVariableBinding::SLATE_ARGUMENT(TArray<URigVMPin * >,ModelPins)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744000"></a>

## SRigVMGraphPinVariableBinding::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableBinding.h, строка 74 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinVariableBinding::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741641)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

