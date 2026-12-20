# Записи 896001–897000

[По модулям](README.md) · [Предыдущий том](symbols-0896.md) · [Следующий том](symbols-0898.md)

<a id="sym-896001"></a>

## SRCBehaviorSetAssetByPathNewElementRow::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 42 · prototype

```
SRCBehaviorSetAssetByPathNewElementRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896002"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetElementIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 47 · prototype

```
int32 SRCBehaviorSetAssetByPathNewElementRow::GetElementIndex() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895994)

<a id="sym-896003"></a>

## SRCBehaviorSetAssetByPathNewElementRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 51 · prototype

```
TOptional<EItemDropZone> SRCBehaviorSetAssetByPathNewElementRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,RCBehaviorSetAssetByPathNewElementListItem InItem)
```

[Разбор связанной реализации](symbols-0896.md#sym-895995)

Комментарий исходника

```
Called to validate whether a drag drop event is accepted for a behavior item row
```

<a id="sym-896004"></a>

## SRCBehaviorSetAssetByPathNewElementRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 54 · prototype

```
FReply SRCBehaviorSetAssetByPathNewElementRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,RCBehaviorSetAssetByPathNewElementListItem InItem)
```

[Разбор связанной реализации](symbols-0896.md#sym-895996)

Комментарий исходника

```
Called when a drop happens on this behavior item row
```

<a id="sym-896005"></a>

## SRCBehaviorSetAssetByPathNewElementRow::OnRowDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 56 · prototype

```
FReply SRCBehaviorSetAssetByPathNewElementRow::OnRowDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895997)

<a id="sym-896006"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetValidityImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 58 · prototype

```
const FSlateBrush * SRCBehaviorSetAssetByPathNewElementRow::GetValidityImage() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895998)

<a id="sym-896007"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetValidityToolTip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 60 · prototype

```
FText SRCBehaviorSetAssetByPathNewElementRow::GetValidityToolTip() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895999)

<a id="sym-896008"></a>

## SRCBehaviourSetAssetByPath::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCBehaviourSetAssetByPath::Construct(const FArguments & InArgs,TSharedRef<FRCSetAssetByPathBehaviourModel> InBehaviourItem)
```

AST · строки 20–98

```
22 Записывает в SetAssetByPathWeakPtr значение InBehaviourItem
23 Записывает в PathBehaviour значение Cast<URCSetAssetByPathBehaviour>(InBehaviourItem->GetBehaviour())
24 Если (!PathBehaviour.IsValid())
26   Операция — ChildSlot [ SNullWidget::NullWidget ]
30   Завершает вызов без значения
33 Объявляет — const TSharedRef<SHorizontalBox> SelectedClassWidget = SNew(SHorizontalBox);
34 Объявляет — const TSharedRef<SHorizontalBox> InternalExternalSwitchWidget = SNew(SHorizontalBox) .Visibility(this, &SRCBehaviourSetAssetByPath::GetInternalExternalVisibility);
37 Перебор — for (UClass* SupportedClass : PathBehaviour->GetSupportedClasses())
39   Операция — SelectedClassWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f,0.0f)) .FillWidth(1.0f) .AutoWidth() [ SNew(SButton) .Text(FText::FromString(SupportedClass->GetName())) .ButtonColorAndOpacity(this, &SRCBehaviourSetAssetByPath::GetSelectedClassWidgetColor, SupportedClass) .OnPressed(this, &SRCBehaviourSetAssetByPath::OnSelectedClassWidgetPressed, SupportedClass) ]
53 Операция — InternalExternalSwitchWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f,0.0f)) .FillWidth(1.0f) .AutoWidth() [ SNew(SButton) .Text(FText::FromString(FString("Internal"))) .ButtonColorAndOpacity(this, &SRCBehaviourSetAssetByPath::GetInternalWidgetColor) .OnPressed(this, &SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed, true) ]
66 Операция — InternalExternalSwitchWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f,0.0f)) .FillWidth(1.0f) .AutoWidth() [ SNew(SButton) .Text(FText::FromString(FString("External"))) .ButtonColorAndOpacity(this, &SRCBehaviourSetAssetByPath::GetExternalWidgetColor) .OnPressed(this, &SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed, false) ]
79 Операция — ChildSlot .Padding(8.f, 4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SelectedClassWidget ] + SVerticalBox::Slot() .Padding(0.f,12.f) [ InternalExternalSwitchWidget ] + SVerticalBox::Slot() .AutoHeight() [ InBehaviourItem->GetPropertyWidget() ] ]
```

<a id="sym-896009"></a>

## SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 100 · function

```
void SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed(bool bInIsInternal) const
```

AST · строки 100–112

```
102 Если (!PathBehaviour.IsValid())
104   Завершает вызов без значения
107 Записывает в PathBehaviour->bInternal значение bInIsInternal
108 Если (const TSharedPtr<const FRCSetAssetByPathBehaviourModel>& SetAssetPath = SetAssetByPathWeakPtr.Pin())
110   Вызывает SetAssetPath->RefreshPreview()
```

<a id="sym-896010"></a>

## SRCBehaviourSetAssetByPath::GetExternalWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 114 · function

```
FSlateColor SRCBehaviourSetAssetByPath::GetExternalWidgetColor() const
```

AST · строки 114–121

```
116 Если (!PathBehaviour.IsValid())
118   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
120 Возвращает PathBehaviour->bInternal ? FAppStyle::Get().GetSlateColor("Colors.AccentWhite") : FAppStyle::Get().GetSlateColor("Colors.Highlight")
```

<a id="sym-896011"></a>

## SRCBehaviourSetAssetByPath::GetInternalWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 123 · function

```
FSlateColor SRCBehaviourSetAssetByPath::GetInternalWidgetColor() const
```

AST · строки 123–130

```
125 Если (!PathBehaviour.IsValid())
127   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
129 Возвращает PathBehaviour->bInternal ? FAppStyle::Get().GetSlateColor("Colors.Highlight") : FAppStyle::Get().GetSlateColor("Colors.AccentWhite")
```

<a id="sym-896012"></a>

## SRCBehaviourSetAssetByPath::GetInternalExternalVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 132 · function

```
EVisibility SRCBehaviourSetAssetByPath::GetInternalExternalVisibility() const
```

AST · строки 132–139

```
134 Если (!PathBehaviour->AssetClass)
136   Возвращает EVisibility::Collapsed
138 Возвращает PathBehaviour->AssetClass->GetFName() == TEXT("Texture") ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-896013"></a>

## SRCBehaviourSetAssetByPath::GetSelectedClassWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 141 · function

```
FSlateColor SRCBehaviourSetAssetByPath::GetSelectedClassWidgetColor(UClass * InClass) const
```

AST · строки 141–148

```
143 Если (!PathBehaviour.IsValid())
145   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
147 Возвращает PathBehaviour->AssetClass == InClass ? FAppStyle::Get().GetSlateColor("Colors.Select") : FAppStyle::Get().GetSlateColor("Colors.White")
```

<a id="sym-896014"></a>

## SRCBehaviourSetAssetByPath::OnSelectedClassWidgetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.cpp, строка 150 · function

```
void SRCBehaviourSetAssetByPath::OnSelectedClassWidgetPressed(UClass * InClass) const
```

AST · строки 150–158

```
152 Если (!PathBehaviour.IsValid())
154   Завершает вызов без значения
156 Записывает в PathBehaviour->AssetClass значение InClass
157 Вызывает OnInternalExternalSwitchWidgetPressed(true)
```

<a id="sym-896015"></a>

## SRCBehaviourSetAssetByPath::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 17 · function

```
SRCBehaviourSetAssetByPath::SLATE_BEGIN_ARGS(SRCBehaviourSetAssetByPath)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-896016"></a>

## SRCBehaviourSetAssetByPath::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 21 · prototype

```
SRCBehaviourSetAssetByPath::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896017"></a>

## SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 28 · prototype

```
void SRCBehaviourSetAssetByPath::OnInternalExternalSwitchWidgetPressed(bool bInIsInternal) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896009)

Комментарий исходника

```
Called when the Internal/External button are pressed
```

<a id="sym-896018"></a>

## SRCBehaviourSetAssetByPath::GetExternalWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 31 · prototype

```
FSlateColor SRCBehaviourSetAssetByPath::GetExternalWidgetColor() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896010)

Комментарий исходника

```
Return the color of the External widget
```

<a id="sym-896019"></a>

## SRCBehaviourSetAssetByPath::GetInternalWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 34 · prototype

```
FSlateColor SRCBehaviourSetAssetByPath::GetInternalWidgetColor() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896011)

Комментарий исходника

```
Return the color of the Internal widget
```

<a id="sym-896020"></a>

## SRCBehaviourSetAssetByPath::GetInternalExternalVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 37 · prototype

```
EVisibility SRCBehaviourSetAssetByPath::GetInternalExternalVisibility() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896012)

Комментарий исходника

```
Return the visibility of the InternalExternal widget
```

<a id="sym-896021"></a>

## SRCBehaviourSetAssetByPath::GetSelectedClassWidgetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 40 · prototype

```
FSlateColor SRCBehaviourSetAssetByPath::GetSelectedClassWidgetColor(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896013)

Комментарий исходника

```
Return the color of the SelectedClass widget
```

<a id="sym-896022"></a>

## SRCBehaviourSetAssetByPath::OnSelectedClassWidgetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviourSetAssetByPath.h, строка 43 · prototype

```
void SRCBehaviourSetAssetByPath::OnSelectedClassWidgetPressed(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896014)

Комментарий исходника

```
Called when the SelectedClass buttons are pressed
```

<a id="sym-896023"></a>

## FRCRangeMapBehaviourModel::FRCRangeMapBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 25 · function

```
FRCRangeMapBehaviourModel::FRCRangeMapBehaviourModel(URCRangeMapBehaviour * RangeMapBehaviour)
```

AST · строки 25–47

```
26 Инициализирует — : FRCBehaviourModel(RangeMapBehaviour) , RangeMapBehaviourWeakPtr(RangeMapBehaviour)
29 Объявляет — FPropertyRowGeneratorArgs Args;
30 Записывает в Args.bShouldShowHiddenProperties значение true
31 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
33 Если (RangeMapBehaviour)
35   Вызывает PropertyRowGenerator->SetStructure(RangeMapBehaviour->PropertyContainer->CreateStructOnScope())
37   Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGenerator->GetRootTreeNodes())
39     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
40     Вызывает CategoryNode->GetChildren(Children)
41     Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
43       Вызывает DetailTreeNodeWeakPtrArray.Add(Child)
```

<a id="sym-896024"></a>

## FRCRangeMapBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 49 · function

```
bool FRCRangeMapBehaviourModel::HasBehaviourDetailsWidget()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-896025"></a>

## FRCRangeMapBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 54 · function

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::GetBehaviourDetailsWidget()
```

AST · строки 54–57

```
56 Возвращает SNew(SRCBehaviourRangeMap, SharedThis(this))
```

<a id="sym-896026"></a>

## FRCRangeMapBehaviourModel::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 59 · function

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::GetPropertyWidget() const
```

AST · строки 59–91

```
61 Объявляет — const TSharedRef<SVerticalBox> FieldWidget = SNew(SVerticalBox);
63 Объявляет — auto DetailTreeItr = DetailTreeNodeWeakPtrArray.CreateConstIterator();
65 Объявляет — TSharedPtr<IDetailTreeNode> DetailTreeMinValue = DetailTreeItr->Pin();
66 Объявляет — TSharedPtr<IDetailTreeNode> DetailTreeMaxValue = (++DetailTreeItr)->Pin();
67 Объявляет — FNodeWidgets MinInputWidget = DetailTreeMinValue->CreateNodeWidgets();
68 Объявляет — FNodeWidgets MaxInputWidget = DetailTreeMaxValue->CreateNodeWidgets();
70 Если (MinInputWidget.ValueWidget && MaxInputWidget.ValueWidget)
72   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Left) .AutoHeight() [ CreateMinMaxWidget(DetailTreeMinValue, DetailTreeMaxValue) ]
82 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .FillWidth(1.0f) .AutoWidth() [ FieldWidget ]
```

<a id="sym-896027"></a>

## FRCRangeMapBehaviourModel::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 93 · function

```
void FRCRangeMapBehaviourModel::OnActionAdded(URCAction * Action)
```

AST · строки 93–102

```
95 Если (URCRangeMapBehaviour* RangeMapBehaviour = Cast<URCRangeMapBehaviour>(GetBehaviour()))
97   Если (URCPropertyAction* PropertyAction = Cast<URCPropertyAction>(Action))
99     Вызывает RangeMapBehaviour->OnActionAdded(Action,PropertyAction->PropertySelfContainer)
```

<a id="sym-896028"></a>

## FRCRangeMapBehaviourModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 104 · function

```
TSharedPtr<SRCLogicPanelListBase> FRCRangeMapBehaviourModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

AST · строки 104–107

```
106 Возвращает SNew(SRCActionPanelList<FRCActionRangeMapModel>, InActionPanel, SharedThis(this))
```

<a id="sym-896029"></a>

## FRCRangeMapBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 109 · function

```
URCAction * FRCRangeMapBehaviourModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 109–131

```
111 Объявляет — URCAction* NewAction = nullptr;
113 Если (URCRangeMapBehaviour* RangeMapBehaviour = Cast<URCRangeMapBehaviour>(GetBehaviour()))
115   Объявляет — double StepValue;
116   Вызывает RangeMapBehaviour->PropertyContainer->GetVirtualProperty(FName("Input"))->GetValueDouble(StepValue)
118   Объявляет — const FGuid FieldId = InRemoteControlField->GetId();
119   Если (const TSharedPtr<FRemoteControlProperty> RemoteProperty = RangeMapBehaviour->ControllerWeakPtr.Get()->PresetWeakPtr.Get()->GetExposedEntity<FRemoteControlProperty>(FieldId).Pin())
121     Объявляет — const TObjectPtr<URCVirtualPropertySelfContainer> VirtualPropertySelfContainer = NewObject<URCVirtualPropertySelfContainer>();
122     Вызывает VirtualPropertySelfContainer->DuplicateProperty(RemoteProperty->GetProperty()->GetFName(), RemoteProperty->GetProperty())
124     Записывает в NewAction значение RangeMapBehaviour->AddAction(InRemoteControlField)
126     Вызывает OnActionAdded(NewAction)
130 Возвращает NewAction
```

<a id="sym-896030"></a>

## FRCRangeMapBehaviourModel::CreateMinMaxWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.cpp, строка 133 · function

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::CreateMinMaxWidget(TSharedPtr<IDetailTreeNode> MinInputDetailTree,TSharedPtr<IDetailTreeNode> MaxInputDetailTree) const
```

AST · строки 133–181

```
135 Объявляет — const FNodeWidgets MinInputWidget = MinInputDetailTree->CreateNodeWidgets();
136 Объявляет — const FNodeWidgets MaxInputWidget = MaxInputDetailTree->CreateNodeWidgets();
138 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Left) .AutoHeight() [ MinInputWidget.NameWidget.ToSharedRef() ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Right) .AutoHeight() [ MinInputWidget.ValueWidget.ToSharedRef() ] ] +SHorizontalBox::Slot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Left) .AutoHeight() [ MaxInputWidget.NameWidget.ToSharedRef() ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Right) .AutoHeight() [ MaxInputWidget.ValueWidget.ToSharedRef() ] ]
```

<a id="sym-896031"></a>

## FRCRangeMapBehaviourModel::FRCRangeMapBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 22 · prototype

```
FRCRangeMapBehaviourModel::FRCRangeMapBehaviourModel(URCRangeMapBehaviour * RangeMapBehaviour)
```

[Разбор связанной реализации](symbols-0897.md#sym-896023)

<a id="sym-896032"></a>

## FRCRangeMapBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 25 · prototype

```
bool FRCRangeMapBehaviourModel::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896024)

Комментарий исходника

```
Returns true if this behaviour have a details widget or false if not
```

<a id="sym-896033"></a>

## FRCRangeMapBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 28 · prototype

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896025)

Комментарий исходника

```
Builds a Behaviour specific widget as required for Range Mapping behaviour
```

<a id="sym-896034"></a>

## FRCRangeMapBehaviourModel::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 32 · prototype

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::GetPropertyWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896026)

Комментарий исходника

```
Builds a generic Value Widget of the Controller's type
Use to store user input for performing the Range Mapping Behaviour Interactions
```

<a id="sym-896035"></a>

## FRCRangeMapBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 35 · prototype

```
URCAction * FRCRangeMapBehaviourModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0897.md#sym-896029)

Комментарий исходника

```
Add a Logic Action using a remote control field as input
```

<a id="sym-896036"></a>

## FRCRangeMapBehaviourModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 38 · prototype

```
TSharedPtr<SRCLogicPanelListBase> FRCRangeMapBehaviourModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

[Разбор связанной реализации](symbols-0897.md#sym-896028)

Комментарий исходника

```
The Actions List Widget used in the RangeMap Behaviour
```

<a id="sym-896037"></a>

## FRCRangeMapBehaviourModel::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 42 · prototype

```
void FRCRangeMapBehaviourModel::OnActionAdded(URCAction * Action)
```

[Разбор связанной реализации](symbols-0897.md#sym-896027)

Комментарий исходника

```
Invoked by parent class after an action has been added from UI
```

<a id="sym-896038"></a>

## FRCRangeMapBehaviourModel::CreateMinMaxWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapModel.h, строка 56 · prototype

```
TSharedRef<SWidget> FRCRangeMapBehaviourModel::CreateMinMaxWidget(TSharedPtr<IDetailTreeNode> MinInputDetailTree,TSharedPtr<IDetailTreeNode> MaxInputDetailTree) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896030)

Комментарий исходника

```
Creates the horizontal box containing box the Minimum and Maximum Range Widgets
```

<a id="sym-896039"></a>

## SRCBehaviourRangeMap::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/SRCBehaviourRangeMap.cpp, строка 18 · function

```
void SRCBehaviourRangeMap::Construct(const FArguments & InArgs,TSharedRef<const FRCRangeMapBehaviourModel> InBehaviourItem)
```

AST · строки 18–43

```
20 Записывает в RangeMapBehaviourItemWeakPtr значение InBehaviourItem
22 Операция — ChildSlot .Padding(8.f, 4.f) [ SNew(SHorizontalBox) // PropertyWidget + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(5.f)) [ SNew(SHorizontalBox) // Value Widget + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InBehaviourItem->GetPropertyWidget() ] ] ]
```

<a id="sym-896040"></a>

## SRCBehaviourRangeMap::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/SRCBehaviourRangeMap.h, строка 20 · function

```
SRCBehaviourRangeMap::SLATE_BEGIN_ARGS(SRCBehaviourRangeMap)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-896041"></a>

## SRCBehaviourRangeMap::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/RangeMap/SRCBehaviourRangeMap.h, строка 22 · prototype

```
SRCBehaviourRangeMap::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896042"></a>

## FRCBehaviourModel::FRCBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 26 · function

```
FRCBehaviourModel::FRCBehaviourModel(URCBehaviour * InBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 26–56

```
28 Инициализирует — : FRCLogicModeBase(InRemoteControlPanel) , BehaviourWeakPtr(InBehaviour)
31 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.BehaviourPanel")
33 Если (InBehaviour)
36   Если (InBehaviour->BehaviourNodeClass)
38     Перебор — for (FProperty* Property : TFieldRange<FProperty>(InBehaviour->BehaviourNodeClass))
40       Если (Property->HasAllPropertyFlags(CPF_Edit) && !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
42         Записывает в bDetailsEditableBehavior значение true
43         Выходит из ближайшего цикла или switch — break;
48   Объявляет — const FText BehaviourDisplayName = InBehaviour->GetDisplayName();
50   Вызывает SAssignNew(BehaviourTitleText, STextBlock) .Text(BehaviourDisplayName) .TextStyle(&RCPanelStyle->HeaderTextStyle)
54   Вызывает RefreshIsBehaviourEnabled(InBehaviour->bIsEnabled)
```

<a id="sym-896043"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 58 · function

```
URCAction * FRCBehaviourModel::AddAction()
```

AST · строки 58–67

```
60 Объявляет — URCAction* NewAction = nullptr;
61 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
63   Записывает в NewAction значение Behaviour->AddAction()
64   Вызывает OnActionAdded(NewAction)
66 Возвращает NewAction
```

<a id="sym-896044"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 69 · function

```
URCAction * FRCBehaviourModel::AddAction(FName InFieldId)
```

AST · строки 69–78

```
71 Объявляет — URCAction* NewAction = nullptr;
72 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
74   Записывает в NewAction значение Behaviour->AddAction(InFieldId)
75   Вызывает OnActionAdded(NewAction)
77 Возвращает NewAction
```

<a id="sym-896045"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 80 · function

```
URCAction * FRCBehaviourModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 80–92

```
82 Объявляет — URCAction* NewAction = nullptr;
84 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
86   Записывает в NewAction значение Behaviour->AddAction(InRemoteControlField)
88   Вызывает OnActionAdded(NewAction)
91 Возвращает NewAction
```

<a id="sym-896046"></a>

## FRCBehaviourModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 94 · function

```
TSharedRef<SWidget> FRCBehaviourModel::GetWidget() const
```

AST · строки 94–111

```
96 Если (!ensure(BehaviourWeakPtr.IsValid()))
98   Возвращает SNullWidget::NullWidget
101 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Behaviour name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(8.f)) [ BehaviourTitleText.ToSharedRef() ]
```

<a id="sym-896047"></a>

## FRCBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 113 · function

```
bool FRCBehaviourModel::HasBehaviourDetailsWidget()
```

AST · строки 113–116

```
115 Возвращает bDetailsEditableBehavior
```

<a id="sym-896048"></a>

## FRCBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 118 · function

```
TSharedRef<SWidget> FRCBehaviourModel::GetBehaviourDetailsWidget()
```

AST · строки 118–159

```
120 Если (!bDetailsEditableBehavior)
122   Возвращает SNullWidget::NullWidget
125 Объявляет — URCBehaviour* Behavior = BehaviourWeakPtr.Get();
126 Если (!Behavior)
128   Возвращает SNullWidget::NullWidget
131 Объявляет — URCBehaviourNode* BehaviorNode = Behavior->GetBehaviourNode();
132 Если (!BehaviorNode)
134   Возвращает SNullWidget::NullWidget
137 Объявляет — FDetailsViewArgs DetailsViewArgs;
138 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
139 Записывает в DetailsViewArgs.bAllowSearch значение false
140 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
141 Записывает в DetailsViewArgs.bHideSelectionTip значение true
142 Записывает в DetailsViewArgs.bLockable значение false
143 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
144 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
145 Записывает в DetailsViewArgs.bShowOptions значение false
146 Записывает в DetailsViewArgs.bShowObjectLabel значение false
147 Записывает в DetailsViewArgs.bShowScrollBar значение true
149 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
151 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
152 Вызывает DetailsView->SetObject(BehaviorNode)
154 Возвращает SNew(SBox) .MaxDesiredHeight(200.f) [ DetailsView ]
```

<a id="sym-896049"></a>

## FRCBehaviourModel::OnOverrideBlueprint

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 161 · function

```
void FRCBehaviourModel::OnOverrideBlueprint() const
```

AST · строки 161–174

```
163 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
165   Объявляет — UBlueprint* Blueprint = Behaviour->GetBlueprint();
166   Если (!Blueprint)
168     Записывает в Blueprint значение UE::RCLogicHelpers::CreateBlueprintWithDialog(Behaviour->BehaviourNodeClass, Behaviour->GetPackage(), UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
169     Вызывает Behaviour->SetOverrideBehaviourBlueprintClass(Blueprint)
172   Вызывает UE::RCLogicHelpers::OpenBlueprintEditor(Blueprint)
```

<a id="sym-896050"></a>

## FRCBehaviourModel::IsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 176 · function

```
bool FRCBehaviourModel::IsBehaviourEnabled() const
```

AST · строки 176–184

```
178 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
180   Возвращает Behaviour->bIsEnabled
183 Возвращает false
```

<a id="sym-896051"></a>

## FRCBehaviourModel::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 186 · function

```
void FRCBehaviourModel::SetIsBehaviourEnabled(const bool bIsEnabled)
```

AST · строки 186–194

```
188 Если (URCBehaviour* Behaviour = BehaviourWeakPtr.Get())
190   Записывает в Behaviour->bIsEnabled значение bIsEnabled
192   Вызывает RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-896052"></a>

## FRCBehaviourModel::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 196 · function

```
void FRCBehaviourModel::RefreshIsBehaviourEnabled(const bool bIsEnabled)
```

Передаёт управление BehaviourTitleText->SetEnabled с аргументами bIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает BehaviourTitleText->SetEnabled(bIsEnabled)
```

<a id="sym-896053"></a>

## FRCBehaviourModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 201 · function

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

AST · строки 201–206

```
205 Возвращает SNew(SRCActionPanelList<FRCActionModel>, InActionPanel, SharedThis(this))
```

<a id="sym-896054"></a>

## FRCBehaviourModel::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 208 · function

```
bool FRCBehaviourModel::SupportPropertyId() const
```

AST · строки 208–215

```
210 Если (const URCBehaviour* Behavior = BehaviourWeakPtr.Get())
212   Возвращает Behavior->SupportPropertyId()
214 Возвращает false
```

<a id="sym-896055"></a>

## FRCBehaviourModel::GetBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 217 · function

```
URCBehaviour * FRCBehaviourModel::GetBehaviour() const
```

Возвращает результат BehaviourWeakPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает BehaviourWeakPtr.Get()
```

<a id="sym-896056"></a>

## FRCBehaviourModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.cpp, строка 222 · function

```
int32 FRCBehaviourModel::RemoveModel()
```

AST · строки 222–244

```
224 Объявляет — URCBehaviour* Behavior = GetBehaviour();
226 Если (!Behavior)
228   Возвращает 0
231 Объявляет — URCController* Controller = Behavior->ControllerWeakPtr.Get();
233 Если (!Controller)
235   Возвращает 0
238 Если (GUndo)
240   Вызывает Controller->Modify()
243 Возвращает Controller->RemoveBehaviour(Behavior) ? 1 : 0
```

<a id="sym-896057"></a>

## FRCBehaviourModel::FRCBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 27 · prototype

```
FRCBehaviourModel::FRCBehaviourModel(URCBehaviour * InBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel=nullptr)
```

[Разбор связанной реализации](symbols-0897.md#sym-896042)

<a id="sym-896058"></a>

## FRCBehaviourModel::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 29 · function

```
FName FRCBehaviourModel::GetModelType() const
```

AST · строки 29–32

```
31 Возвращает BehaviorModelName
```

<a id="sym-896059"></a>

## FRCBehaviourModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 34 · prototype

```
int32 FRCBehaviourModel::RemoveModel()
```

[Разбор связанной реализации](symbols-0897.md#sym-896056)

<a id="sym-896060"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 37 · prototype

```
URCAction * FRCBehaviourModel::AddAction()
```

[Разбор связанной реализации](symbols-0897.md#sym-896043)

Комментарий исходника

```
Add a Logic Action using as an identity action.
```

<a id="sym-896061"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 40 · prototype

```
URCAction * FRCBehaviourModel::AddAction(FName InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896044)

Комментарий исходника

```
Add a Logic Action using as an identity action.
```

<a id="sym-896062"></a>

## FRCBehaviourModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 43 · prototype

```
URCAction * FRCBehaviourModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0897.md#sym-896045)

Комментарий исходника

```
Add a Logic Action using a remote control field as input.
```

<a id="sym-896063"></a>

## FRCBehaviourModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 48 · prototype

```
TSharedRef<SWidget> FRCBehaviourModel::GetWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896046)

Комментарий исходника

```
The widget to be rendered for this Property in the Behaviour panel
Currently displays Behaviour Name metadata in the Behaviours Panel List
```

<a id="sym-896064"></a>

## FRCBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 51 · prototype

```
bool FRCBehaviourModel::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896047)

Комментарий исходника

```
Returns true if this behaviour have a details widget or false if not.
```

<a id="sym-896065"></a>

## FRCBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 54 · prototype

```
TSharedRef<SWidget> FRCBehaviourModel::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896048)

Комментарий исходника

```
Builds a Behaviour specific widget that child Behaviour classes can implement as required.
```

<a id="sym-896066"></a>

## FRCBehaviourModel::GetBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 57 · prototype

```
URCBehaviour * FRCBehaviourModel::GetBehaviour() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896055)

Комментарий исходника

```
Returns the Behaviour (Data model) associated with us.
```

<a id="sym-896067"></a>

## FRCBehaviourModel::OnOverrideBlueprint

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 60 · prototype

```
void FRCBehaviourModel::OnOverrideBlueprint() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896049)

Комментарий исходника

```
Handling for user action to override this behaviour via new Blueprint class.
```

<a id="sym-896068"></a>

## FRCBehaviourModel::IsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 63 · prototype

```
bool FRCBehaviourModel::IsBehaviourEnabled() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896050)

Комментарий исходника

```
Whether the underlying Behaviour is currently enabled.
```

<a id="sym-896069"></a>

## FRCBehaviourModel::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 66 · prototype

```
void FRCBehaviourModel::SetIsBehaviourEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0897.md#sym-896051)

Комментарий исходника

```
Set the Enabled state of our underlying Behaviour.
```

<a id="sym-896070"></a>

## FRCBehaviourModel::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 69 · prototype

```
void FRCBehaviourModel::RefreshIsBehaviourEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0897.md#sym-896052)

Комментарий исходника

```
Refreshes the UI widgets enabled state depending on whether the parent behaviour is currently enabled.
```

<a id="sym-896071"></a>

## FRCBehaviourModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 74 · prototype

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

[Разбор связанной реализации](symbols-0897.md#sym-896053)

Комментарий исходника

```
The Actions List widget to be used for this Behaviour.
The default actions table is used if a behaviour doesn't specify it.
```

<a id="sym-896072"></a>

## FRCBehaviourModel::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 77 · prototype

```
bool FRCBehaviourModel::SupportPropertyId() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896054)

Комментарий исходника

```
Whether or not the behaviour support PropertyId action.
```

<a id="sym-896073"></a>

## FRCBehaviourModel::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 80 · function

```
void FRCBehaviourModel::NotifyControllerValueChanged(TSharedPtr<class FRCControllerModel> InControllerModel)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-896074"></a>

## FRCBehaviourModel::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/RCBehaviourModel.h, строка 84 · function

```
void FRCBehaviourModel::OnActionAdded(URCAction * Action)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-896075"></a>

## FRCBehaviorPanelDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 23 · function

```
FRCBehaviorPanelDragDrop::DRAG_DROP_OPERATOR_TYPE(FRCBehaviorPanelDragDrop,FDecoratedDragDropOp)
```

Выполняет присваивание MouseCursor из EMouseCursor::GrabHandClosed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 23–29

```
28 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-896076"></a>

## FRCBehaviorPanelDragDrop::GetItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 31 · function

```
TArray<FRCBehaviorPanelListItem> FRCBehaviorPanelDragDrop::GetItems() const
```

AST · строки 31–34

```
33 Возвращает Items
```

<a id="sym-896077"></a>

## SRCBehaviorPanelRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 40 · function

```
void SRCBehaviorPanelRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<SRCBehaviourPanelList> InBehaviorPanelList,FRCBehaviorPanelListItem InBehaviorItem)
```

AST · строки 40–92

```
42 Записывает в BehaviorItem значение InBehaviorItem
43 Записывает в BehaviorPanelListWeak значение InBehaviorPanelList
45 Вызывает SetCursor(EMouseCursor::GrabHand)
47 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
49 Вызывает STableRow::Construct( STableRow::FArguments() .Style(InArgs._Style) .Padding(0.f) .OnDragDetected(this, &SRCBehaviorPanelRow::OnRowDragDetected) .OnCanAcceptDrop(this, &SRCBehaviorPanelRow::CanAcceptDrop) .OnAcceptDrop(this, &SRCBehaviorPanelRow::OnAcceptDrop) .ShowWires(false) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("VerticalBoxDragIndicatorShort")) ] + SHorizontalBox::Slot() [ InBehaviorItem->GetWidget() ] // Toggle Behaviour Button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f) [ SNew(SCheckBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Toggle Behaviour"))) .ToolTipText(LOCTEXT("EditModeTooltip", "Enable/Disable this Behaviour.\nWhen a behaviour is disabled its Actions will not be processed when the Controller value changes")) .HAlign(HAlign_Center) .ForegroundColor(FLinearColor::White) .Style(&RCPanelStyle->ToggleButtonStyle) .IsChecked(this, &SRCBehaviorPanelRow::IsBehaviourChecked) .OnCheckStateChanged(this, &SRCBehaviorPanelRow::OnToggleEnableBehaviour) ] ], InOwnerTableView )
```

<a id="sym-896078"></a>

## SRCBehaviorPanelRow::GetBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 94 · function

```
FRCBehaviorPanelListItem SRCBehaviorPanelRow::GetBehavior() const
```

AST · строки 94–97

```
96 Возвращает BehaviorItem
```

<a id="sym-896079"></a>

## SRCBehaviorPanelRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 99 · function

```
TOptional<EItemDropZone> SRCBehaviorPanelRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCBehaviorPanelListItem InItem)
```

AST · строки 99–126

```
101 Если (!BehaviorPanelListWeak.IsValid() || !BehaviorItem.IsValid())
103   Возвращает {}
106 Объявляет — TSharedPtr<FRCBehaviorPanelDragDrop> BehaviorDragDrop = InDragDropEvent.GetOperationAs<FRCBehaviorPanelDragDrop>();
108 Если (!BehaviorDragDrop.IsValid())
110   Возвращает {}
113 Объявляет — const TArray<FRCBehaviorPanelListItem> Items = BehaviorDragDrop->GetItems();
115 Если (Items.IsEmpty())
117   Возвращает {}
120 Если (Items.Num() == 1 && Items[0].Get() == BehaviorItem.Get())
122   Возвращает {}
125 Возвращает InDropZone
```

<a id="sym-896080"></a>

## SRCBehaviorPanelRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 128 · function

```
FReply SRCBehaviorPanelRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCBehaviorPanelListItem InItem)
```

AST · строки 128–159

```
130 Если (!BehaviorItem.IsValid())
132   Возвращает FReply::Handled()
135 Объявляет — TSharedPtr<SRCBehaviourPanelList> BehaviorPanelList = BehaviorPanelListWeak.Pin();
137 Если (!BehaviorPanelList.IsValid())
139   Возвращает FReply::Handled()
142 Объявляет — TSharedPtr<FRCBehaviorPanelDragDrop> BehaviorDragDrop = InDragDropEvent.GetOperationAs<FRCBehaviorPanelDragDrop>();
144 Если (!BehaviorDragDrop.IsValid())
146   Возвращает FReply::Handled()
149 Объявляет — const TArray<FRCBehaviorPanelListItem> Items = BehaviorDragDrop->GetItems();
151 Если (Items.IsEmpty())
153   Возвращает FReply::Handled()
156 Вызывает BehaviorPanelList->ReorderBehaviorItems(BehaviorItem.ToSharedRef(), InDropZone, Items)
158 Возвращает FReply::Handled()
```

<a id="sym-896081"></a>

## SRCBehaviorPanelRow::OnRowDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 161 · function

```
FReply SRCBehaviorPanelRow::OnRowDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 161–177

```
163 Объявляет — TSharedPtr<SRCBehaviourPanelList> BehaviorPanelList = BehaviorPanelListWeak.Pin();
165 Если (!BehaviorPanelList.IsValid())
167   Возвращает FReply::Unhandled()
170 Если (!InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
172   Возвращает FReply::Unhandled()
175 Объявляет — TSharedRef<FRCBehaviorPanelDragDrop> BehaviorDragDrop = MakeShared<FRCBehaviorPanelDragDrop>(BehaviorPanelList->GetSelectedBehaviourItems());
176 Возвращает FReply::Handled().BeginDragDrop(BehaviorDragDrop)
```

<a id="sym-896082"></a>

## SRCBehaviorPanelRow::IsBehaviourChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 179 · function

```
ECheckBoxState SRCBehaviorPanelRow::IsBehaviourChecked() const
```

AST · строки 179–182

```
181 Возвращает BehaviorItem.IsValid() && BehaviorItem->IsBehaviourEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-896083"></a>

## SRCBehaviorPanelRow::OnToggleEnableBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.cpp, строка 184 · function

```
void SRCBehaviorPanelRow::OnToggleEnableBehaviour(ECheckBoxState State)
```

AST · строки 184–193

```
186 Если (BehaviorItem.IsValid())
188   Если (TSharedPtr<SRCBehaviourPanelList> BehaviorPanelList = BehaviorPanelListWeak.Pin())
190     Вызывает BehaviorPanelList->SetIsBehaviourEnabled(BehaviorItem.ToSharedRef(), State == ECheckBoxState::Checked)
```

<a id="sym-896084"></a>

## SRCBehaviorPanelRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 20 · function

```
SRCBehaviorPanelRow::SLATE_BEGIN_ARGS(SRCBehaviorPanelRow)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-896085"></a>

## SRCBehaviorPanelRow::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 22 · prototype

```
SRCBehaviorPanelRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-896086"></a>

## SRCBehaviorPanelRow::GetBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 28 · prototype

```
FRCBehaviorPanelListItem SRCBehaviorPanelRow::GetBehavior() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896078)

<a id="sym-896087"></a>

## SRCBehaviorPanelRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 32 · prototype

```
TOptional<EItemDropZone> SRCBehaviorPanelRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCBehaviorPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896079)

Комментарий исходника

```
Called to validate whether a drag drop event is accepted for a behavior item row
```

<a id="sym-896088"></a>

## SRCBehaviorPanelRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 35 · prototype

```
FReply SRCBehaviorPanelRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCBehaviorPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896080)

Комментарий исходника

```
Called when a drop happens on this behavior item row
```

<a id="sym-896089"></a>

## SRCBehaviorPanelRow::OnRowDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 37 · prototype

```
FReply SRCBehaviorPanelRow::OnRowDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896081)

<a id="sym-896090"></a>

## SRCBehaviorPanelRow::IsBehaviourChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 40 · prototype

```
ECheckBoxState SRCBehaviorPanelRow::IsBehaviourChecked() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896082)

Комментарий исходника

```
Return whether or not the given behaviour is checked
```

<a id="sym-896091"></a>

## SRCBehaviorPanelRow::OnToggleEnableBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviorPanelRow.h, строка 43 · prototype

```
void SRCBehaviorPanelRow::OnToggleEnableBehaviour(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0897.md#sym-896083)

Комментарий исходника

```
Executed when toggling the behaviour state
```

<a id="sym-896092"></a>

## SRCBehaviourPanel::GetNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 31 · function

```
TSharedRef<SBox> SRCBehaviourPanel::GetNoneSelectedWidget()
```

AST · строки 31–44

```
33 Возвращает SNew(SBox) .Padding(10.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoneSelected", "Select a controller\nto view its behaviors.")) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .Justification(ETextJustify::Center) .AutoWrapText(true) ]
```

<a id="sym-896093"></a>

## SRCBehaviourPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 46 · function

```
void SRCBehaviourPanel::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

AST · строки 46–63

```
48 Вызывает SRCLogicPanelBase::Construct(SRCLogicPanelBase::FArguments(), InPanel)
50 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
52 Вызывает UpdateWrappedWidget()
54 Операция — ChildSlot .Padding(RCPanelStyle->PanelPadding) [ WrappedBoxWidget.ToSharedRef() ]
61 Вызывает InPanel->OnControllerSelectionChanged.AddSP(this, &SRCBehaviourPanel::OnControllerSelectionChanged)
62 Вызывает InPanel->OnControllerValueChangedDelegate.AddSP(this, &SRCBehaviourPanel::OnControllerValueChanged)
```

<a id="sym-896094"></a>

## SRCBehaviourPanel::OnControllerSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 65 · function

```
void SRCBehaviourPanel::OnControllerSelectionChanged(TSharedPtr<FRCControllerModel> InControllerItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 65–91

```
67 Записывает в SelectedControllerItemWeakPtr значение InControllerItem
70 Объявляет — bool bShouldRestoreSelection = false;
71 Объявляет — TArray<TSharedPtr<FRCBehaviourModel>> CurrentSelectedItems;
72 Если (BehaviourPanelList.IsValid() && InSelectInfo == ESelectInfo::Direct)
74   Записывает в CurrentSelectedItems значение BehaviourPanelList->GetSelectedBehaviourItems()
75   Записывает в bShouldRestoreSelection значение true
78 Вызывает UpdateWrappedWidget(InControllerItem)
80 Если (BehaviourPanelList.IsValid())
82   Если (bShouldRestoreSelection)
84     Вызывает BehaviourPanelList->SetSelection(CurrentSelectedItems)
86   Иначе
86     Если (InSelectInfo != ESelectInfo::Direct)
88       Вызывает BehaviourPanelList->SelectFirstItem()
```

<a id="sym-896095"></a>

## SRCBehaviourPanel::OnControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 93 · function

```
void SRCBehaviourPanel::OnControllerValueChanged(TSharedPtr<FRCControllerModel> InController)
```

Передаёт управление BehaviourPanelList->NotifyControllerValueChanged с аргументами InController. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает BehaviourPanelList->NotifyControllerValueChanged(InController)
```

<a id="sym-896096"></a>

## SRCBehaviourPanel::UpdateWrappedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 98 · function

```
void SRCBehaviourPanel::UpdateWrappedWidget(const TSharedPtr<FRCControllerModel> & InControllerItem)
```

AST · строки 98–115

```
101 Если (!AreBehaviorPanelWidgetsValid())
103   Вызывает CreateBehaviorPanelWidgets()
106 Если (InControllerItem.IsValid() && BehaviourPanelList->GetControllerItem() != InControllerItem)
108   Вызывает BehaviourPanelList->SetControllerItem(InControllerItem)
109   Вызывает AddNewBehaviorComboButton->SetMenuContent(GetBehaviourMenuContentWidget())
111 Иначе
113   Вызывает BehaviourPanelList->SetControllerItem(nullptr)
```

<a id="sym-896097"></a>

## SRCBehaviourPanel::GetBehaviourMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 117 · function

```
TSharedRef<SWidget> SRCBehaviourPanel::GetBehaviourMenuContentWidget()
```

AST · строки 117–171

```
119 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
120 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
122 Если (const TSharedPtr<FRCControllerModel> ControllerItem = SelectedControllerItemWeakPtr.Pin())
124   Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
126     Цикл — for (TObjectIterator<UClass> It; It; ++It)
128       Объявляет — UClass* Class = *It;
130       Если (Class == URCBehaviourSetAssetByPathNode::StaticClass())
132         Переходит к следующей итерации — continue;
135       Если (Class->IsChildOf(URCBehaviourNode::StaticClass()))
137         Объявляет — const bool bIsClassInstantiatable = Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract) || FKismetEditorUtilities::IsClassABlueprintSkeleton(Class);
138         Если (bIsClassInstantiatable)
140           Переходит к следующей итерации — continue;
143         Если (Class->IsInBlueprint())
145           Если (Class->GetSuperClass() != URCBehaviourBlueprintNode::StaticClass())
147             Переходит к следующей итерации — continue;
151         Объявляет — URCBehaviour* Behaviour = Controller->CreateBehaviourWithoutCheck(Class);
152         Если (!Behaviour)
154           Переходит к следующей итерации — continue;
157         Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCBehaviourPanel::OnAddBehaviourClicked, Class));
158         Вызывает Action.CanExecuteAction.BindSP(this, &SRCBehaviourPanel::CanExecuteAddBehaviour, Class, Controller)
160         Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("AddBehaviourNode", "{0}"), Behaviour->GetDisplayName()), FText::Format(LOCTEXT("AddBehaviourNodeTooltip", "{0}"), Behaviour->GetBehaviorDescription()), FSlateIcon(), Action)
170 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-896098"></a>

## SRCBehaviourPanel::OnAddBehaviourClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 173 · function

```
void SRCBehaviourPanel::OnAddBehaviourClicked(UClass * InClass)
```

AST · строки 173–190

```
175 Если (const TSharedPtr<FRCControllerModel> ControllerItem = SelectedControllerItemWeakPtr.Pin())
177   Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
179     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddBehaviour", "Add Behaviour"));
180     Вызывает Controller->Modify()
182     Объявляет — URCBehaviour* NewBehaviour = Controller->AddBehaviour(InClass);
184     Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
186       Вызывает RemoteControlPanel->OnBehaviourAdded.Broadcast(NewBehaviour)
```

<a id="sym-896099"></a>

## SRCBehaviourPanel::CanExecuteAddBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 192 · function

```
bool SRCBehaviourPanel::CanExecuteAddBehaviour(UClass * InClass,URCController * InController) const
```

AST · строки 192–205

```
194 Если (!InClass || !InController)
196   Возвращает false
198 Объявляет — const URCBehaviourNode* DefaultBehaviourNode = Cast<URCBehaviourNode>(InClass->GetDefaultObject());
199 Объявляет — TObjectPtr<URCBehaviour> Behaviour = InController->CreateBehaviourWithoutCheck(InClass);
200 Если (!Behaviour)
202   Возвращает false
204 Возвращает DefaultBehaviourNode->IsSupported(Behaviour)
```

<a id="sym-896100"></a>

## SRCBehaviourPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 207 · function

```
FReply SRCBehaviourPanel::OnClickEmptyButton()
```

AST · строки 207–226

```
209 Если (const TSharedPtr<FRCControllerModel> ControllerItem = SelectedControllerItemWeakPtr.Pin())
211   Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
213     Объявляет — FScopedTransaction Transaction(LOCTEXT("EmptyBehaviours", "Empty Behaviours"));
214     Вызывает Controller->Modify()
216     Вызывает Controller->EmptyBehaviours()
220 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
222   Вызывает RemoteControlPanel->OnEmptyBehaviours.Broadcast()
225 Возвращает FReply::Handled()
```

<a id="sym-896101"></a>

## SRCBehaviourPanel::CreateBehaviorPanelWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 228 · function

```
void SRCBehaviourPanel::CreateBehaviorPanelWidgets()
```

AST · строки 228–302

```
230 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel();
233 Если (!BehaviourPanelList.IsValid())
235   Записывает в BehaviourPanelList значение SNew(SRCBehaviourPanelList, SharedThis(this), nullptr, RemoteControlPanel.ToSharedRef())
239 Если (!BehaviourDockPanel.IsValid())
241   Записывает в BehaviourDockPanel значение SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("BehavioursLabel", "Behavior")) .EnableFooter(false) [ BehaviourPanelList.ToSharedRef() ]
250 Если (!AddNewBehaviorComboButton.IsValid())
252   Записывает в AddNewBehaviorComboButton значение SNew(SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Behavior"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] .MenuContent() [ GetBehaviourMenuContentWidget() ]
277   Вызывает BehaviourDockPanel->ClearHeaderToolbarItems()
278   Вызывает BehaviourDockPanel->AddHeaderToolbarItem(EToolbar::Left, AddNewBehaviorComboButton.ToSharedRef())
282 Если (!WrappedBoxWidget.IsValid())
284   Записывает в WrappedBoxWidget значение SNew(SBox) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] () { return BehaviourPanelList->GetControllerItem().IsValid()? 0 : 1; }) // Index 0 is for valid behavior + SWidgetSwitcher::Slot() [ BehaviourDockPanel.ToSharedRef() ] // Index 1 is for invalid behavior + SWidgetSwitcher::Slot() [ GetNoneSelectedWidget() ] ]
```

<a id="sym-896102"></a>

## SRCBehaviourPanel::CreateBehaviorPanelWidgets::__anon3abdc9020102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 287 · function

```
SRCBehaviourPanel::CreateBehaviorPanelWidgets::__anon3abdc9020102()
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [this]
287 Возвращает BehaviourPanelList->GetControllerItem().IsValid()? 0 : 1
```

<a id="sym-896103"></a>

## SRCBehaviourPanel::AreBehaviorPanelWidgetsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 304 · function

```
bool SRCBehaviourPanel::AreBehaviorPanelWidgetsValid() const
```

AST · строки 304–310

```
306 Возвращает WrappedBoxWidget.IsValid() && BehaviourPanelList.IsValid() && BehaviourDockPanel.IsValid() && AddNewBehaviorComboButton.IsValid()
```

<a id="sym-896104"></a>

## SRCBehaviourPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 312 · function

```
bool SRCBehaviourPanel::IsListFocused() const
```

AST · строки 312–315

```
314 Возвращает BehaviourPanelList.IsValid() && BehaviourPanelList->IsListFocused()
```

<a id="sym-896105"></a>

## SRCBehaviourPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 317 · function

```
void SRCBehaviourPanel::DeleteSelectedPanelItems()
```

AST · строки 317–323

```
319 Если (BehaviourPanelList.IsValid())
321   Вызывает BehaviourPanelList->DeleteSelectedPanelItems()
```

<a id="sym-896106"></a>

## SRCBehaviourPanel::DuplicateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 325 · function

```
void SRCBehaviourPanel::DuplicateBehaviour(URCBehaviour * InBehaviour)
```

AST · строки 325–336

```
327 Если (URCController* Controller = GetParentController())
329   Объявляет — URCBehaviour* NewBehaviour = URCController::DuplicateBehaviour(Controller, InBehaviour);
331   Если (BehaviourPanelList.IsValid())
333     Вызывает BehaviourPanelList->AddNewLogicItem(NewBehaviour)
```

<a id="sym-896107"></a>

## SRCBehaviourPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 338 · function

```
void SRCBehaviourPanel::DuplicateSelectedPanelItems()
```

AST · строки 338–349

```
340 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateBehaviour", "Duplicate Behaviour"));
342 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
344   Если (const TSharedPtr<FRCBehaviourModel>& BehaviourItem = StaticCastSharedPtr<FRCBehaviourModel>(LogicItem))
346     Вызывает DuplicateBehaviour(BehaviourItem->GetBehaviour())
```

<a id="sym-896108"></a>

## SRCBehaviourPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 351 · function

```
void SRCBehaviourPanel::CopySelectedPanelItems()
```

AST · строки 351–369

```
353 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
355   Объявляет — TArray<UObject*> ItemsToCopy;
356   Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>> LogicItems = GetSelectedLogicItems();
357   Вызывает ItemsToCopy.Reserve(LogicItems.Num())
359   Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : LogicItems)
361     Если (const TSharedPtr<FRCBehaviourModel>& SelectedBehaviourItem = StaticCastSharedPtr<FRCBehaviourModel>(LogicItem))
363       Вызывает ItemsToCopy.Add(SelectedBehaviourItem->GetBehaviour())
367   Вызывает RemoteControlPanel->SetLogicClipboardItems(ItemsToCopy, SharedThis(this))
```

<a id="sym-896109"></a>

## SRCBehaviourPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 371 · function

```
void SRCBehaviourPanel::PasteItemsFromClipboard()
```

AST · строки 371–388

```
373 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteBehaviour", "Paste Behaviour"));
375 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
377   Если (RemoteControlPanel->LogicClipboardItemSource == SharedThis(this))
379     Перебор — for (UObject* LogicItem : RemoteControlPanel->GetLogicClipboardItems())
381       Если (URCBehaviour* Behaviour = Cast<URCBehaviour>(LogicItem))
383         Вызывает DuplicateBehaviour(Behaviour)
```

<a id="sym-896110"></a>

## SRCBehaviourPanel::CanPasteClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 390 · function

```
bool SRCBehaviourPanel::CanPasteClipboardItems(const TArrayView<const TObjectPtr<UObject>> InLogicClipboardItems) const
```

AST · строки 390–414

```
392 Если (InLogicClipboardItems.Num() > 0)
394   Объявляет — const URCBehaviour* LogicClipboardBehaviour = Cast<URCBehaviour>(InLogicClipboardItems[0]);
396   Объявляет — const URCController* ControllerSource = LogicClipboardBehaviour->ControllerWeakPtr.Get();
397   Если (!ControllerSource)
399     Возвращает false
402   Объявляет — const URCController* ControllerTarget = GetParentController();
403   Если (!ControllerTarget)
405     Возвращает false
410   Возвращает ControllerSource->GetValueType() == ControllerTarget->GetValueType()
413 Возвращает false
```

<a id="sym-896111"></a>

## SRCBehaviourPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 416 · function

```
FText SRCBehaviourPanel::GetPasteItemMenuEntrySuffix()
```

AST · строки 416–440

```
418 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
421   Если (ensure(RemoteControlPanel->LogicClipboardItemSource == SharedThis(this)))
423     Объявляет — TArray<UObject*> LogicClipboardItems = RemoteControlPanel->GetLogicClipboardItems();
425     Если (LogicClipboardItems.Num() > 0)
427       Если (URCBehaviour* Behaviour = Cast<URCBehaviour>(LogicClipboardItems[0]))
429         Если (LogicClipboardItems.Num() > 1)
431           Возвращает FText::Format(LOCTEXT("BehaviourPanelPasteMenuMultiEntrySuffix", "Behaviour {0} and {1} other(s)"), Behaviour->GetDisplayName(), (LogicClipboardItems.Num() - 1))
433         Возвращает FText::Format(LOCTEXT("BehaviourPanelPasteMenuEntrySuffix", "Behaviour {0}"), Behaviour->GetDisplayName())
439 Возвращает FText::GetEmpty()
```

<a id="sym-896112"></a>

## SRCBehaviourPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 442 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCBehaviourPanel::GetSelectedLogicItems() const
```

AST · строки 442–450

```
444 Если (BehaviourPanelList)
446   Возвращает BehaviourPanelList->GetSelectedLogicItems()
449 Возвращает {}
```

<a id="sym-896113"></a>

## SRCBehaviourPanel::GetParentController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 452 · function

```
URCController * SRCBehaviourPanel::GetParentController() const
```

AST · строки 452–460

```
454 Если (const TSharedPtr<FRCControllerModel> ControllerItem = SelectedControllerItemWeakPtr.Pin())
456   Возвращает Cast<URCController>(ControllerItem->GetVirtualProperty())
459 Возвращает nullptr
```

<a id="sym-896114"></a>

## SRCBehaviourPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 462 · function

```
FReply SRCBehaviourPanel::RequestDeleteSelectedItem()
```

AST · строки 462–479

```
464 Если (!BehaviourPanelList.IsValid())
466   Возвращает FReply::Unhandled()
469 Объявляет — const FText WarningMessage = LOCTEXT("DeleteBehaviourlWarning", "Delete the selected Behaviours?");
471 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
473 Если (UserResponse == EAppReturnType::Yes)
475   Вызывает DeleteSelectedPanelItems()
478 Возвращает FReply::Handled()
```

<a id="sym-896115"></a>

## SRCBehaviourPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.cpp, строка 481 · function

```
FReply SRCBehaviourPanel::RequestDeleteAllItems()
```

AST · строки 481–498

```
483 Если (!BehaviourPanelList.IsValid())
485   Возвращает FReply::Unhandled()
488 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("DeleteAllWarning", "You are about to delete {0} behaviors. Are you sure you want to proceed?"), BehaviourPanelList->Num());
490 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
492 Если (UserResponse == EAppReturnType::Yes)
494   Возвращает OnClickEmptyButton()
497 Возвращает FReply::Handled()
```

<a id="sym-896116"></a>

## SRCBehaviourPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 26 · function

```
SRCBehaviourPanel::SLATE_BEGIN_ARGS(SRCBehaviourPanel)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-896117"></a>

## SRCBehaviourPanel::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 30 · prototype

```
SRCBehaviourPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896118"></a>

## SRCBehaviourPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 36 · prototype

```
bool SRCBehaviourPanel::IsListFocused() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896104)

Комментарий исходника

```
Whether the Behaviour list widget currently has focus. Used for Delete Item UI command
```

<a id="sym-896119"></a>

## SRCBehaviourPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 39 · prototype

```
void SRCBehaviourPanel::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896105)

Комментарий исходника

```
Delete Items UI command implementation for this panel
```

<a id="sym-896120"></a>

## SRCBehaviourPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 42 · prototype

```
void SRCBehaviourPanel::DuplicateSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896107)

Комментарий исходника

```
"Duplicate Items" UI command implementation for Behaviour panel
```

<a id="sym-896121"></a>

## SRCBehaviourPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 45 · prototype

```
void SRCBehaviourPanel::CopySelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896108)

Комментарий исходника

```
"Copy Items" UI command implementation for Behaviour panel
```

<a id="sym-896122"></a>

## SRCBehaviourPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 48 · prototype

```
void SRCBehaviourPanel::PasteItemsFromClipboard()
```

[Разбор связанной реализации](symbols-0897.md#sym-896109)

Комментарий исходника

```
"Paste Items" UI command implementation for Behaviour panel
```

<a id="sym-896123"></a>

## SRCBehaviourPanel::CanPasteClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 51 · prototype

```
bool SRCBehaviourPanel::CanPasteClipboardItems(const TArrayView<const TObjectPtr<UObject>> InLogicClipboardItems) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896110)

Комментарий исходника

```
Whether a given clipboard items can be successfully pasted into this panel
```

<a id="sym-896124"></a>

## SRCBehaviourPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 54 · prototype

```
FText SRCBehaviourPanel::GetPasteItemMenuEntrySuffix()
```

[Разбор связанной реализации](symbols-0897.md#sym-896111)

Комментарий исходника

```
Provides an item suffix for the Paste context menu to provide users with useful context on the nature of the item being pasted
```

<a id="sym-896125"></a>

## SRCBehaviourPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 57 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCBehaviourPanel::GetSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896112)

Комментарий исходника

```
Returns the UI items currently selected by the user (if any). To be implemented per child panel
```

<a id="sym-896126"></a>

## SRCBehaviourPanel::GetParentController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 60 · prototype

```
URCController * SRCBehaviourPanel::GetParentController() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896113)

Комментарий исходника

```
Returns the parent Controller associated with this behaviour
```

<a id="sym-896127"></a>

## SRCBehaviourPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 65 · prototype

```
FReply SRCBehaviourPanel::RequestDeleteSelectedItem()
```

[Разбор связанной реализации](symbols-0897.md#sym-896114)

Комментарий исходника

```
Warns user before deleting a selected panel item.
```

<a id="sym-896128"></a>

## SRCBehaviourPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 68 · prototype

```
FReply SRCBehaviourPanel::RequestDeleteAllItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896115)

Комментарий исходника

```
Warns user before deleting all items in a panel.
```

<a id="sym-896129"></a>

## SRCBehaviourPanel::GetNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 72 · prototype

```
TSharedRef<SBox> SRCBehaviourPanel::GetNoneSelectedWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896092)

Комментарий исходника

```
Get a Helper widget for behavior details.
```

<a id="sym-896130"></a>

## SRCBehaviourPanel::DuplicateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 75 · prototype

```
void SRCBehaviourPanel::DuplicateBehaviour(URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0897.md#sym-896106)

Комментарий исходника

```
Duplicates a given Behaviour object
```

<a id="sym-896131"></a>

## SRCBehaviourPanel::OnControllerSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 81 · prototype

```
void SRCBehaviourPanel::OnControllerSelectionChanged(TSharedPtr<FRCControllerModel> InControllerItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896094)

Комментарий исходника

```
Controller list selection change listener.
Updates the list of behaviours from newly selected Controller
```

<a id="sym-896132"></a>

## SRCBehaviourPanel::OnControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 84 · prototype

```
void SRCBehaviourPanel::OnControllerValueChanged(TSharedPtr<FRCControllerModel> InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896095)

Комментарий исходника

```
Called when a controller value is changed
```

<a id="sym-896133"></a>

## SRCBehaviourPanel::UpdateWrappedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 87 · prototype

```
void SRCBehaviourPanel::UpdateWrappedWidget(const TSharedPtr<FRCControllerModel> & InControllerItem=nullptr)
```

[Разбор связанной реализации](symbols-0897.md#sym-896096)

Комментарий исходника

```
Rebuilds the Behaviour Panel for a newly selected Controller
```

<a id="sym-896134"></a>

## SRCBehaviourPanel::GetBehaviourMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 90 · prototype

```
TSharedRef<SWidget> SRCBehaviourPanel::GetBehaviourMenuContentWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896097)

Комментарий исходника

```
Builds a menu containing the list of all possible Behaviours
```

<a id="sym-896135"></a>

## SRCBehaviourPanel::OnAddBehaviourClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 93 · prototype

```
void SRCBehaviourPanel::OnAddBehaviourClicked(UClass * InClass)
```

[Разбор связанной реализации](symbols-0897.md#sym-896098)

Комментарий исходника

```
Handles click event for Add Behaviour button
```

<a id="sym-896136"></a>

## SRCBehaviourPanel::CanExecuteAddBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 96 · prototype

```
bool SRCBehaviourPanel::CanExecuteAddBehaviour(UClass * InClass,URCController * InController) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896099)

Комментарий исходника

```
Check if the controller can add the behaviour requested
```

<a id="sym-896137"></a>

## SRCBehaviourPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 99 · prototype

```
FReply SRCBehaviourPanel::OnClickEmptyButton()
```

[Разбор связанной реализации](symbols-0897.md#sym-896100)

Комментарий исходника

```
Handles click event for "Empty" button; clears all Behaviours from the panel
```

<a id="sym-896138"></a>

## SRCBehaviourPanel::CreateBehaviorPanelWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 102 · prototype

```
void SRCBehaviourPanel::CreateBehaviorPanelWidgets()
```

[Разбор связанной реализации](symbols-0897.md#sym-896101)

Комментарий исходника

```
Check the validity of the panel widgets and if not valid will create them
```

<a id="sym-896139"></a>

## SRCBehaviourPanel::AreBehaviorPanelWidgetsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanel.h, строка 105 · prototype

```
bool SRCBehaviourPanel::AreBehaviorPanelWidgetsValid() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896103)

Комментарий исходника

```
Return whether or not all panel widgets are valid
```

<a id="sym-896140"></a>

## SRCBehaviourPanelList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 41 · function

```
void SRCBehaviourPanelList::Construct(const FArguments & InArgs,TSharedRef<SRCBehaviourPanel> InBehaviourPanel,TSharedPtr<FRCControllerModel> InControllerItem,const TSharedRef<SRemoteControlPanel> InRemoteControlPanel)
```

AST с фрагментами · строки 41–86

```
43 Вызывает SRCLogicPanelListBase::Construct(SRCLogicPanelListBase::FArguments(), InBehaviourPanel, InRemoteControlPanel)
45 Записывает в BehaviourPanelWeakPtr значение InBehaviourPanel
46 Записывает в ControllerItemWeakPtr значение InControllerItem
48 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
50 Записывает в ListView значение SNew(SListView<TSharedPtr<FRCBehaviourModel>>) .ListItemsSource(&BehaviourItems) .OnSelectionChanged(this, &SRCBehaviourPanelList::OnTreeSelectionChanged) .OnGenerateRow(this, &SRCBehaviourPanelList::OnGenerateWidgetForList) .ListViewStyle(&RCPanelStyle->TableViewStyle) .OnContextMenuOpening(this, &SRCLogicPanelListBase::GetContextMenuWidget) .HeaderRow( SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(FRemoteControlBehaviourColumns::Behaviours) .DefaultLabel(LOCTEXT("RCBehaviourColumnHeader", "Behaviors")) .FillWidth(1.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) )
66 Операция — ChildSlot [ ListView.ToSharedRef() ]
72 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = InBehaviourPanel->GetRemoteControlPanel();
73 Вызывает check(RemoteControlPanel)
74 Вызывает RemoteControlPanel->OnBehaviourAdded.AddSP(this, &SRCBehaviourPanelList::OnBehaviourAdded)
75 Вызывает RemoteControlPanel->OnEmptyBehaviours.AddSP(this, &SRCBehaviourPanelList::OnEmptyBehaviours)
77 Если (InControllerItem.IsValid())
79   Если (URCController* Controller = Cast<URCController>(InControllerItem->GetVirtualProperty()))
81     Вызывает Controller->OnBehaviourListModified.AddSP(this, &SRCBehaviourPanelList::OnBehaviourListModified)
85 Вызывает Reset()
```

<a id="sym-896141"></a>

## SRCBehaviourPanelList::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 88 · function

```
bool SRCBehaviourPanelList::IsEmpty() const
```

Возвращает результат BehaviourItems.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает BehaviourItems.IsEmpty()
```

<a id="sym-896142"></a>

## SRCBehaviourPanelList::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 93 · function

```
int32 SRCBehaviourPanelList::Num() const
```

Возвращает результат BehaviourItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает BehaviourItems.Num()
```

<a id="sym-896143"></a>

## SRCBehaviourPanelList::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 98 · function

```
int32 SRCBehaviourPanelList::NumSelectedLogicItems() const
```

Возвращает результат ListView->GetNumItemsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ListView->GetNumItemsSelected()
```

<a id="sym-896144"></a>

## SRCBehaviourPanelList::AddNewLogicItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 103 · function

```
void SRCBehaviourPanelList::AddNewLogicItem(UObject * InLogicItem)
```

AST · строки 103–108

```
105 Вызывает AddBehaviourToList(Cast<URCBehaviour>(InLogicItem))
107 Вызывает RequestRefresh()
```

<a id="sym-896145"></a>

## SRCBehaviourPanelList::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 110 · function

```
void SRCBehaviourPanelList::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 110–122

```
112 Объявляет — const FUIAction EnableAction(FExecuteAction::CreateSP(this, &SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled, true));
113 Объявляет — const FUIAction DisableAction(FExecuteAction::CreateSP(this, &SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled, false));
115 Объявляет — static const FText EnableLabel = LOCTEXT("LabelEnableBehaviour", "Enable");
116 Объявляет — static const FText EnableTooltip = LOCTEXT("TooltipEnableBehaviour", "Enables the current behaviours. Restores functioning of Actions associated with these behaviours.");
117 Объявляет — static const FText DisableLabel = LOCTEXT("LabelDisableBehaviour", "Disable");
118 Объявляет — static const FText DisableTooltip = LOCTEXT("TooltipDisableBehaviour", "Disables the current behaviours. Actions will not be processed for these behaviours when the Controller value changes");
120 Вызывает MenuBuilder.AddMenuEntry(EnableLabel, EnableTooltip, FSlateIcon(), EnableAction)
121 Вызывает MenuBuilder.AddMenuEntry(DisableLabel, DisableTooltip, FSlateIcon(), DisableAction)
```

<a id="sym-896146"></a>

## SRCBehaviourPanelList::SelectFirstItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 124 · function

```
void SRCBehaviourPanelList::SelectFirstItem()
```

AST · строки 124–130

```
126 Если (!BehaviourItems.IsEmpty())
128   Вызывает ListView->SetSelection(BehaviourItems[0])
```

<a id="sym-896147"></a>

## SRCBehaviourPanelList::SetSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 132 · function

```
void SRCBehaviourPanelList::SetSelection(TArray<TSharedPtr<FRCBehaviourModel>> InBehaviorToSelect)
```

AST · строки 132–165

```
134 Перебор — for (const TSharedPtr<FRCBehaviourModel>& BehaviorModel : InBehaviorToSelect)
136   Если (BehaviorModel.IsValid())
138     Объявляет — const URCBehaviour* Behavior = BehaviorModel->GetBehaviour();
140     Объявляет — const TSharedPtr<FRCBehaviourModel>* SelectedBehavior = BehaviourItems.FindByPredicate([&Behavior] (const TSharedPtr<FRCBehaviourModel>& InBehaviorModel) { if (!InBehaviorModel.IsValid()) { return false; } const URCBehaviour* CurrentBehavior = InBehaviorModel->GetBehaviour(); if (!Behavior || !CurrentBehavior) { return false; } // Use the Behavior Internal Id to check for uniqueness return Behavior->Id == CurrentBehavior->Id; });
159     Если (SelectedBehavior)
161       Вызывает ListView->SetItemSelection(*SelectedBehavior, true)
```

<a id="sym-896148"></a>

## SRCBehaviourPanelList::SetSelection::__anon0b95a23e0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 142 · function

```
SRCBehaviourPanelList::SetSelection::__anon0b95a23e0102(const TSharedPtr<FRCBehaviourModel>& InBehaviorModel)
```

Лямбда AST · строки 142–157

```
140 Захват лямбды — [&Behavior]
143 Если (!InBehaviorModel.IsValid())
145   Возвращает false
148 Объявляет — const URCBehaviour* CurrentBehavior = InBehaviorModel->GetBehaviour();
150 Если (!Behavior || !CurrentBehavior)
152   Возвращает false
156 Возвращает Behavior->Id == CurrentBehavior->Id
```

<a id="sym-896149"></a>

## SRCBehaviourPanelList::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 167 · function

```
void SRCBehaviourPanelList::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel)
```

AST · строки 167–174

```
170 Если (const TSharedPtr<FRCBehaviourModel>& SelectedBehavior = GetSelectedBehaviourItem())
172   Вызывает SelectedBehavior->NotifyControllerValueChanged(InControllerModel)
```

<a id="sym-896150"></a>

## SRCBehaviourPanelList::GetControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 176 · function

```
TSharedPtr<FRCControllerModel> SRCBehaviourPanelList::GetControllerItem() const
```

AST · строки 176–183

```
178 Если (ControllerItemWeakPtr.IsValid())
180   Возвращает ControllerItemWeakPtr.Pin()
182 Возвращает nullptr
```

<a id="sym-896151"></a>

## SRCBehaviourPanelList::SetControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 185 · function

```
void SRCBehaviourPanelList::SetControllerItem(const TSharedPtr<FRCControllerModel> & InNewControllerItem)
```

AST · строки 185–216

```
188 Объявляет — const TSharedPtr<FRCControllerModel> CurrentController = GetControllerItem();
190 Если (CurrentController == InNewControllerItem)
192   Завершает вызов без значения
195 Если (CurrentController.IsValid())
197   Если (URCController* Controller = Cast<URCController>(CurrentController->GetVirtualProperty()))
199     Вызывает Controller->OnBehaviourListModified.RemoveAll(this)
203 Записывает в ControllerItemWeakPtr значение InNewControllerItem
206 Объявляет — const TSharedPtr<FRCControllerModel> NewController = GetControllerItem();
207 Если (NewController.IsValid())
209   Если (URCController* Controller = Cast<URCController>(NewController->GetVirtualProperty()))
211     Вызывает Controller->OnBehaviourListModified.AddSP(this, &SRCBehaviourPanelList::OnBehaviourListModified)
215 Вызывает Reset()
```

<a id="sym-896152"></a>

## SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 218 · function

```
void SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled(const bool bIsEnabled)
```

AST · строки 218–239

```
221 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
223   Если (const TSharedPtr<FRCBehaviourModel>& BehaviourModel = StaticCastSharedPtr<FRCBehaviourModel>(LogicItem))
225     Вызывает BehaviourModel->SetIsBehaviourEnabled(bIsEnabled)
232 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
234   Если (const TSharedPtr<SRCActionPanel> ActionPanel = RemoteControlPanel->GetLogicActionPanel())
236     Вызывает ActionPanel->RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-896153"></a>

## SRCBehaviourPanelList::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 241 · function

```
void SRCBehaviourPanelList::SetIsBehaviourEnabled(TSharedRef<FRCBehaviourModel> InBehaviorModel,const bool bIsEnabled)
```

AST · строки 241–256

```
244 Вызывает InBehaviorModel->SetIsBehaviourEnabled(bIsEnabled)
249 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
251   Если (const TSharedPtr<SRCActionPanel> ActionPanel = RemoteControlPanel->GetLogicActionPanel())
253     Вызывает ActionPanel->RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-896154"></a>

## SRCBehaviourPanelList::ReorderBehaviorItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 258 · function

```
void SRCBehaviourPanelList::ReorderBehaviorItems(TSharedRef<FRCBehaviourModel> InDroppedOnModel,EItemDropZone InDropZone,TArray<TSharedPtr<FRCBehaviourModel>> InDroppedModels)
```

AST · строки 258–296

```
260 Объявляет — TSharedPtr<FRCControllerModel> ControllerMoel = ControllerItemWeakPtr.Pin();
262 Если (!ControllerMoel.IsValid())
264   Завершает вызов без значения
267 Объявляет — URCController* Controller = Cast<URCController>(ControllerMoel->GetVirtualProperty());
269 Если (!Controller)
271   Завершает вызов без значения
274 Объявляет — URCBehaviour* DroppedOnBehavior = InDroppedOnModel->GetBehaviour();
276 Если (!DroppedOnBehavior)
278   Завершает вызов без значения
281 Объявляет — TArray<URCBehaviour*> Behaviors;
282 Вызывает Behaviors.Reserve(InDroppedModels.Num())
284 Перебор — for (const TSharedPtr<FRCBehaviourModel>& BehaviorModel : InDroppedModels)
286   Если (URCBehaviour* Behavior = BehaviorModel->GetBehaviour())
288     Вызывает Behaviors.Add(Behavior)
292 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderBehaviors", "Reorder Behaviors"));
293 Вызывает Controller->Modify()
295 Вызывает Controller->ReorderBehaviorItems(DroppedOnBehavior, InDropZone != EItemDropZone::AboveItem, Behaviors)
```

<a id="sym-896155"></a>

## SRCBehaviourPanelList::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 298 · function

```
void SRCBehaviourPanelList::SetIsBehaviourEnabled(const TSharedPtr<FRCBehaviourModel> & InBehaviourModel,const bool bIsEnabled)
```

AST · строки 298–317

```
301 Если (InBehaviourModel.IsValid())
303   Вызывает InBehaviourModel->SetIsBehaviourEnabled(bIsEnabled)
307 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
309   Если (const TSharedPtr<SRCActionPanel> ActionPanel = RemoteControlPanel->GetLogicActionPanel())
311     Если (InBehaviourModel == ActionPanel->GetSelectedBehaviourItem())
313       Вызывает ActionPanel->RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-896156"></a>

## SRCBehaviourPanelList::AddBehaviourToList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 319 · function

```
void SRCBehaviourPanelList::AddBehaviourToList(URCBehaviour * InBehaviour)
```

AST · строки 319–355

```
321 Если (!InBehaviour || !BehaviourPanelWeakPtr.IsValid())
323   Завершает вызов без значения
326 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = BehaviourPanelWeakPtr.Pin()->GetRemoteControlPanel();
328 Если (URCBehaviourConditional* ConditionalBehaviour = Cast<URCBehaviourConditional>(InBehaviour))
330   Вызывает BehaviourItems.Add(MakeShared<FRCBehaviourConditionalModel>(ConditionalBehaviour))
332 Иначе
332   Если (URCSetAssetByPathBehaviour* SetAssetByPathBehaviour = Cast<URCSetAssetByPathBehaviour>(InBehaviour))
334     Вызывает BehaviourItems.Add(MakeShared<FRCSetAssetByPathBehaviourModel>(SetAssetByPathBehaviour, RemoteControlPanel))
336   Иначе
336     Если (URCBehaviourBind* BindBehaviour = Cast<URCBehaviourBind>(InBehaviour))
338       Вызывает BehaviourItems.Add(MakeShared<FRCBehaviourBindModel>(BindBehaviour, RemoteControlPanel))
340     Иначе
340       Если (URCRangeMapBehaviour* RangeMapBehaviour = Cast<URCRangeMapBehaviour>(InBehaviour))
342         Вызывает BehaviourItems.Add(MakeShared<FRCRangeMapBehaviourModel>(RangeMapBehaviour))
344       Иначе
344         Если (URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = Cast<URCSetAssetByPathBehaviorNew>(InBehaviour))
346           Объявляет — TSharedRef<FRCSetAssetByPathBehaviorModelNew> NewBehavior = MakeShared<FRCSetAssetByPathBehaviorModelNew>(SetAssetByPathBehavior, RemoteControlPanel);
347           Вызывает NewBehavior->Initialize()
349           Вызывает BehaviourItems.Add(NewBehavior)
351         Иначе
353           Вызывает BehaviourItems.Add(MakeShared<FRCBehaviourModel>(InBehaviour, RemoteControlPanel))
```

<a id="sym-896157"></a>

## SRCBehaviourPanelList::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 357 · function

```
void SRCBehaviourPanelList::Reset()
```

AST · строки 357–378

```
359 Объявляет — const TArray<TSharedPtr<FRCBehaviourModel>> SelectedBehaviors = ListView->GetSelectedItems();
361 Вызывает BehaviourItems.Empty()
363 Если (TSharedPtr<FRCControllerModel> ControllerItem = ControllerItemWeakPtr.Pin())
365   Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
367     Перебор — for (URCBehaviour* Behaviour : Controller->GetBehaviors())
369       Вызывает AddBehaviourToList(Behaviour)
374 Вызывает ListView->RebuildList()
375 Вызывает SetSelection(SelectedBehaviors)
377 Вызывает UpdateEntityUsage()
```

<a id="sym-896158"></a>

## SRCBehaviourPanelList::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 380 · function

```
TSharedRef<ITableRow> SRCBehaviourPanelList::OnGenerateWidgetForList(TSharedPtr<FRCBehaviourModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 380–385

```
383 Возвращает SNew(SRCBehaviorPanelRow, OwnerTable, SharedThis(this), InItem) .Style(&RCPanelStyle->TableRowStyle)
```

<a id="sym-896159"></a>

## SRCBehaviourPanelList::OnTreeSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 387 · function

```
void SRCBehaviourPanelList::OnTreeSelectionChanged(TSharedPtr<FRCBehaviourModel> InItem,ESelectInfo::Type)
```

AST · строки 387–403

```
389 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = BehaviourPanelWeakPtr.Pin()->GetRemoteControlPanel())
391   Если (InItem != SelectedBehaviourItemWeakPtr.Pin())
393     Записывает в SelectedBehaviourItemWeakPtr значение InItem
395     Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(InItem)
398   Если (const TSharedPtr<FRCControllerModel> ControllerItem = ControllerItemWeakPtr.Pin())
400     Вызывает ControllerItem->UpdateSelectedBehaviourModel(InItem)
```

<a id="sym-896160"></a>

## SRCBehaviourPanelList::OnBehaviourAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 405 · function

```
void SRCBehaviourPanelList::OnBehaviourAdded(const URCBehaviour * InBehaviour)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает Reset()
```

<a id="sym-896161"></a>

## SRCBehaviourPanelList::OnEmptyBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 410 · function

```
void SRCBehaviourPanelList::OnEmptyBehaviours()
```

AST · строки 410–418

```
412 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = BehaviourPanelWeakPtr.Pin()->GetRemoteControlPanel())
414   Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(nullptr)
417 Вызывает Reset()
```

<a id="sym-896162"></a>

## SRCBehaviourPanelList::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 420 · function

```
void SRCBehaviourPanelList::BroadcastOnItemRemoved()
```

AST · строки 420–426

```
422 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = BehaviourPanelWeakPtr.Pin()->GetRemoteControlPanel())
424   Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(nullptr)
```

<a id="sym-896163"></a>

## SRCBehaviourPanelList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 428 · function

```
URemoteControlPreset * SRCBehaviourPanelList::GetPreset()
```

AST · строки 428–436

```
430 Если (BehaviourPanelWeakPtr.IsValid())
432   Возвращает BehaviourPanelWeakPtr.Pin()->GetPreset()
435 Возвращает nullptr
```

<a id="sym-896164"></a>

## SRCBehaviourPanelList::OnBehaviourListModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 438 · function

```
void SRCBehaviourPanelList::OnBehaviourListModified()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает Reset()
```

<a id="sym-896165"></a>

## SRCBehaviourPanelList::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 443 · function

```
bool SRCBehaviourPanelList::IsListFocused() const
```

AST · строки 443–446

```
445 Возвращает ListView->HasAnyUserFocus().IsSet() || ContextMenuWidgetCached.IsValid()
445 Операция — ;
```

<a id="sym-896166"></a>

## SRCBehaviourPanelList::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 448 · function

```
void SRCBehaviourPanelList::DeleteSelectedPanelItems()
```

AST · строки 448–455

```
450 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteSelectedItems", "Delete Selected Items"));
451 Если (!DeleteItemsFromLogicPanel<FRCBehaviourModel>(BehaviourItems, ListView->GetSelectedItems()))
453   Вызывает Transaction.Cancel()
```

<a id="sym-896167"></a>

## SRCBehaviourPanelList::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 457 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCBehaviourPanelList::GetSelectedLogicItems()
```

AST · строки 457–474

```
459 Объявляет — TArray<TSharedPtr<FRCLogicModeBase>> SelectedValidLogicItems;
460 Если (ListView.IsValid())
462   Объявляет — TArray<TSharedPtr<FRCBehaviourModel>> AllSelectedLogicItems = ListView->GetSelectedItems();
463   Вызывает SelectedValidLogicItems.Reserve(AllSelectedLogicItems.Num())
465   Перебор — for (const TSharedPtr<FRCBehaviourModel>& LogicItem : AllSelectedLogicItems)
467     Если (LogicItem.IsValid())
469       Вызывает SelectedValidLogicItems.Add(LogicItem)
473 Возвращает SelectedValidLogicItems
```

<a id="sym-896168"></a>

## SRCBehaviourPanelList::GetSelectedBehaviourItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 476 · function

```
TArray<TSharedPtr<FRCBehaviourModel>> SRCBehaviourPanelList::GetSelectedBehaviourItems() const
```

Возвращает результат ListView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает ListView->GetSelectedItems()
```

<a id="sym-896169"></a>

## SRCBehaviourPanelList::RequestRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.cpp, строка 481 · function

```
void SRCBehaviourPanelList::RequestRefresh()
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает ListView->RequestListRefresh()
```

<a id="sym-896170"></a>

## SRCBehaviourPanelList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 30 · function

```
SRCBehaviourPanelList::SLATE_BEGIN_ARGS(SRCBehaviourPanelList)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-896171"></a>

## SRCBehaviourPanelList::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 34 · prototype

```
SRCBehaviourPanelList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896172"></a>

## SRCBehaviourPanelList::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 40 · prototype

```
bool SRCBehaviourPanelList::IsEmpty() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896141)

Комментарий исходника

```
Returns true if the underlying list is valid and empty.
```

<a id="sym-896173"></a>

## SRCBehaviourPanelList::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 43 · prototype

```
int32 SRCBehaviourPanelList::Num() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896142)

Комментарий исходника

```
Returns number of items in the list.
```

<a id="sym-896174"></a>

## SRCBehaviourPanelList::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 46 · prototype

```
int32 SRCBehaviourPanelList::NumSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896143)

Комментарий исходника

```
The number of Controllers currently selected
```

<a id="sym-896175"></a>

## SRCBehaviourPanelList::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 49 · prototype

```
bool SRCBehaviourPanelList::IsListFocused() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896165)

Комментарий исходника

```
Whether the Behaviours List View currently has focus.
```

<a id="sym-896176"></a>

## SRCBehaviourPanelList::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 52 · prototype

```
void SRCBehaviourPanelList::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896166)

Комментарий исходника

```
Deletes currently selected items from the list view
```

<a id="sym-896177"></a>

## SRCBehaviourPanelList::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 55 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCBehaviourPanelList::GetSelectedLogicItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896167)

Комментарий исходника

```
Returns the UI items currently selected by the user (if any).
```

<a id="sym-896178"></a>

## SRCBehaviourPanelList::GetSelectedBehaviourItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 58 · function

```
TSharedPtr<FRCBehaviourModel> SRCBehaviourPanelList::GetSelectedBehaviourItem()
```

Возвращает результат SelectedBehaviourItemWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает SelectedBehaviourItemWeakPtr.Pin()
```

<a id="sym-896179"></a>

## SRCBehaviourPanelList::GetSelectedBehaviourItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 64 · prototype

```
TArray<TSharedPtr<FRCBehaviourModel>> SRCBehaviourPanelList::GetSelectedBehaviourItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896168)

Комментарий исходника

```
Return the list of all behavior currently selected
```

<a id="sym-896180"></a>

## SRCBehaviourPanelList::RequestRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 66 · prototype

```
void SRCBehaviourPanelList::RequestRefresh()
```

[Разбор связанной реализации](symbols-0897.md#sym-896169)

<a id="sym-896181"></a>

## SRCBehaviourPanelList::AddNewLogicItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 68 · prototype

```
void SRCBehaviourPanelList::AddNewLogicItem(UObject * InLogicItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896144)

<a id="sym-896182"></a>

## SRCBehaviourPanelList::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 71 · prototype

```
void SRCBehaviourPanelList::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0897.md#sym-896145)

Комментарий исходника

```
Allows Logic panels to add special functionality to the Context Menu based on context
```

<a id="sym-896183"></a>

## SRCBehaviourPanelList::SelectFirstItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 74 · prototype

```
void SRCBehaviourPanelList::SelectFirstItem()
```

[Разбор связанной реализации](symbols-0897.md#sym-896146)

Комментарий исходника

```
Will set the selection to the first item
```

<a id="sym-896184"></a>

## SRCBehaviourPanelList::SetSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 77 · prototype

```
void SRCBehaviourPanelList::SetSelection(TArray<TSharedPtr<FRCBehaviourModel>> InBehaviorToSelect)
```

[Разбор связанной реализации](symbols-0897.md#sym-896147)

Комментарий исходника

```
Set the current selection to the given InBehaviorToSelect list
```

<a id="sym-896185"></a>

## SRCBehaviourPanelList::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 80 · prototype

```
void SRCBehaviourPanelList::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896149)

Комментарий исходника

```
Called when a controller value changed
```

<a id="sym-896186"></a>

## SRCBehaviourPanelList::GetControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 83 · prototype

```
TSharedPtr<FRCControllerModel> SRCBehaviourPanelList::GetControllerItem() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896150)

Комментарий исходника

```
Return the controller item for this behavior
```

<a id="sym-896187"></a>

## SRCBehaviourPanelList::SetControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 86 · prototype

```
void SRCBehaviourPanelList::SetControllerItem(const TSharedPtr<FRCControllerModel> & InNewControllerItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896151)

Комментарий исходника

```
Set a new controller item to update the behavior view based on the new controller
```

<a id="sym-896188"></a>

## SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 89 · prototype

```
void SRCBehaviourPanelList::SetAreSelectedBehaviorsEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0897.md#sym-896152)

Комментарий исходника

```
Enables or Disables the currently selected behaviour
```

<a id="sym-896189"></a>

## SRCBehaviourPanelList::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 92 · prototype

```
void SRCBehaviourPanelList::SetIsBehaviourEnabled(TSharedRef<FRCBehaviourModel> InBehaviorModel,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0897.md#sym-896153)

Комментарий исходника

```
Enables or Disables the given behaviour
```

<a id="sym-896190"></a>

## SRCBehaviourPanelList::ReorderBehaviorItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 95 · prototype

```
void SRCBehaviourPanelList::ReorderBehaviorItems(TSharedRef<FRCBehaviourModel> InDroppedOnModel,EItemDropZone InDropZone,TArray<TSharedPtr<FRCBehaviourModel>> InDroppedModels)
```

[Разбор связанной реализации](symbols-0897.md#sym-896154)

Комментарий исходника

```
Rearranges the behaviors based on the dropped behaviours.
```

<a id="sym-896191"></a>

## SRCBehaviourPanelList::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 100 · prototype

```
void SRCBehaviourPanelList::SetIsBehaviourEnabled(const TSharedPtr<FRCBehaviourModel> & InBehaviourModel,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0897.md#sym-896155)

Комментарий исходника

```
Enables or Disables the passed behaviour
```

<a id="sym-896192"></a>

## SRCBehaviourPanelList::AddBehaviourToList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 102 · prototype

```
void SRCBehaviourPanelList::AddBehaviourToList(URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0897.md#sym-896156)

<a id="sym-896193"></a>

## SRCBehaviourPanelList::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 105 · prototype

```
TSharedRef<ITableRow> SRCBehaviourPanelList::OnGenerateWidgetForList(TSharedPtr<FRCBehaviourModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0897.md#sym-896158)

Комментарий исходника

```
OnGenerateRow delegate for the Behaviours List View
```

<a id="sym-896194"></a>

## SRCBehaviourPanelList::OnTreeSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 108 · prototype

```
void SRCBehaviourPanelList::OnTreeSelectionChanged(TSharedPtr<FRCBehaviourModel> InItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0897.md#sym-896159)

Комментарий исходника

```
OnSelectionChanged delegate for Behaviours List View
```

<a id="sym-896195"></a>

## SRCBehaviourPanelList::OnBehaviourAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 111 · prototype

```
void SRCBehaviourPanelList::OnBehaviourAdded(const URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0897.md#sym-896160)

Комментарий исходника

```
Responds to the selection of a newly created Behaviour. Resets UI state
```

<a id="sym-896196"></a>

## SRCBehaviourPanelList::OnEmptyBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 114 · prototype

```
void SRCBehaviourPanelList::OnEmptyBehaviours()
```

[Разбор связанной реализации](symbols-0897.md#sym-896161)

Комментарий исходника

```
Responds to the removal of all Behaviours. Rests UI state
```

<a id="sym-896197"></a>

## SRCBehaviourPanelList::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 117 · prototype

```
void SRCBehaviourPanelList::Reset()
```

[Разбор связанной реализации](symbols-0897.md#sym-896157)

Комментарий исходника

```
Refreshes the list from the latest state of the model
```

<a id="sym-896198"></a>

## SRCBehaviourPanelList::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 120 · prototype

```
void SRCBehaviourPanelList::BroadcastOnItemRemoved()
```

[Разбор связанной реализации](symbols-0897.md#sym-896162)

Комментарий исходника

```
Handles broadcasting of a successful remove item operation.
```

<a id="sym-896199"></a>

## SRCBehaviourPanelList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 123 · prototype

```
URemoteControlPreset * SRCBehaviourPanelList::GetPreset()
```

[Разбор связанной реализации](symbols-0897.md#sym-896163)

Комментарий исходника

```
Fetches the Remote Control preset associated with the parent panel
```

<a id="sym-896200"></a>

## SRCBehaviourPanelList::OnBehaviourListModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/SRCBehaviourPanelList.h, строка 125 · prototype

```
void SRCBehaviourPanelList::OnBehaviourListModified()
```

[Разбор связанной реализации](symbols-0897.md#sym-896164)

<a id="sym-896201"></a>

## SCustomStatelessEventControllerWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStatelessEventControllerWidget.cpp, строка 12 · function

```
void SCustomStatelessEventControllerWidget::Construct(const FArguments & InArgs,URCController * InController,const TSharedPtr<IPropertyHandle> & InOriginalPropertyHandle)
```

AST · строки 12–27

```
14 Записывает в ControllerWeak значение InController
16 Операция — ChildSlot [ SNew(SButton) .OnClicked(this, &SCustomStatelessEventControllerWidget::OnButtonClicked) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Trigger", "Trigger")) ] ]
```

<a id="sym-896202"></a>

## SCustomStatelessEventControllerWidget::OnButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStatelessEventControllerWidget.cpp, строка 29 · function

```
FReply SCustomStatelessEventControllerWidget::OnButtonClicked()
```

AST · строки 29–42

```
31 Если (URCController* Controller = ControllerWeak.Get())
33   Вызывает Controller->ExecuteBehaviours(/* Pre change */ false)
35   Если (URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get())
37     Вызывает Preset->OnControllerModified().Broadcast(Preset, {Controller->Id})
41 Возвращает FReply::Handled()
```

<a id="sym-896203"></a>

## SCustomStatelessEventControllerWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStatelessEventControllerWidget.h, строка 15 · function

```
SCustomStatelessEventControllerWidget::SLATE_BEGIN_ARGS(SCustomStatelessEventControllerWidget)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-896204"></a>

## SCustomStatelessEventControllerWidget::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStatelessEventControllerWidget.h, строка 17 · prototype

```
SCustomStatelessEventControllerWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896205"></a>

## SCustomStatelessEventControllerWidget::OnButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStatelessEventControllerWidget.h, строка 29 · prototype

```
FReply SCustomStatelessEventControllerWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896202)

<a id="sym-896206"></a>

## SCustomStringListControllerEnumEditorRowEditBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 25 · function

```
SCustomStringListControllerEnumEditorRowEditBox::SLATE_BEGIN_ARGS(SCustomStringListControllerEnumEditorRowEditBox)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-896207"></a>

## SCustomStringListControllerEnumEditorRowEditBox::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 27 · function

```
SCustomStringListControllerEnumEditorRowEditBox::SLATE_END_ARGS()
```

Границы Ctags · строки 27–102

```
31 Записывает в ParentWidgetWeak значение InParentWidget
32 Записывает в Entry значение InEntry
33 Записывает в bIsInTable значение bInIsInTable
35 Объявляет — TSharedRef<SHorizontalBox> EditBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(200.f) .MaxWidth(200.f) .Padding(5.f) [ SNew(SEditableTextBox) .Padding(5.f) .Text(this, &SCustomStringListControllerEnumEditorRowEditBox::GetEntry) .HintText(bInIsInTable ? LOCTEXT("TableHint", "Edit Entry") : LOCTEXT("AddHint", "Add Entry") ) .Justification(ETextJustify::Left) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .OnVerifyTextChanged(this, &SCustomStringListControllerEnumEditorRowEditBox::OnEntryVerify) .OnTextCommitted(this, &SCustomStringListControllerEnumEditorRowEditBox::OnEntryCommitted) ];
55 Если (bIsInTable)
57   Операция — EditBox->AddSlot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 5.f, 0.f)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(5.f) .OnClicked(this, &SCustomStringListControllerEnumEditorRowEditBox::OnRemoveClicked) .IsEnabled(this, &SCustomStringListControllerEnumEditorRowEditBox::CanRemove) .ClickMethod(EButtonClickMethod::MouseDown) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ]
75   Операция — EditBox->AddSlot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 10.f, 0.f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("VerticalBoxDragIndicatorShort")) .DesiredSizeOverride(FVector2D(5.f, 15.f)) ]
85 Иначе
87   Операция — EditBox->AddSlot() .AutoWidth() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ]
98 Операция — ChildSlot [ EditBox ]
```

<a id="sym-896208"></a>

## SCustomStringListControllerEnumEditorRowEditBox::GetEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 109 · function

```
FText SCustomStringListControllerEnumEditorRowEditBox::GetEntry() const
```

AST · строки 109–117

```
111 Если (Entry.IsNone())
113   Возвращает FText::GetEmpty()
116 Возвращает FText::FromName(Entry)
```

<a id="sym-896209"></a>

## SCustomStringListControllerEnumEditorRowEditBox::OnEntryVerify

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 119 · function

```
bool SCustomStringListControllerEnumEditorRowEditBox::OnEntryVerify(const FText & InNewValue,FText & OutError)
```

AST · строки 119–162

```
121 Объявляет — TSharedPtr<SCustomStringListControllerListEditorWidget> ParentWidget = ParentWidgetWeak.Pin();
123 Если (!ParentWidget.IsValid())
125   Записывает в OutError значение LOCTEXT("InternalError", "Internal Error")
126   Возвращает false
129 Если (InNewValue.IsEmpty())
131   Если (bIsInTable)
133     Записывает в OutError значение LOCTEXT("Missing", "Missing Entry")
134     Возвращает false
137   Возвращает true
140 Объявляет — const FString NewValueString = InNewValue.ToString();
142 Если (NewValueString.Contains(TEXT(";")) || NewValueString.Contains(TEXT("\"")))
144   Записывает в OutError значение LOCTEXT("Delimiter", "Entries cannot contain ';' or '\"'.")
145   Возвращает false
148 Объявляет — const FName New = *NewValueString;
150 Если (Entry == New)
152   Возвращает true
155 Если (ParentWidget->HasEntry(New))
157   Записывает в OutError значение LOCTEXT("Duplicate", "Duplicate Entry")
158   Возвращает false
161 Возвращает true
```

<a id="sym-896210"></a>

## SCustomStringListControllerEnumEditorRowEditBox::OnEntryCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 164 · function

```
void SCustomStringListControllerEnumEditorRowEditBox::OnEntryCommitted(const FText & InNew,ETextCommit::Type InCommitType)
```

AST · строки 164–199

```
166 Объявляет — TSharedPtr<SCustomStringListControllerListEditorWidget> ParentWidget = ParentWidgetWeak.Pin();
168 Если (!ParentWidget.IsValid())
170   Завершает вызов без значения
173 Если (InNew.IsEmpty())
175   Завершает вызов без значения
178 Объявляет — const FName NewEntry = *InNew.ToString().TrimStartAndEnd();
180 Если (Entry == NewEntry)
182   Завершает вызов без значения
185 Если (ParentWidget->HasEntry(NewEntry))
187   Завершает вызов без значения
190 Если (bIsInTable)
192   Вызывает ParentWidget->ReplaceEntry(Entry, NewEntry)
193   Записывает в Entry значение NewEntry
195 Иначе
197   Вызывает ParentWidget->AddEntry(NewEntry)
```

<a id="sym-896211"></a>

## SCustomStringListControllerEnumEditorRowEditBox::OnRemoveClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 201 · function

```
FReply SCustomStringListControllerEnumEditorRowEditBox::OnRemoveClicked()
```

AST · строки 201–209

```
203 Если (TSharedPtr<SCustomStringListControllerListEditorWidget> ParentWidget = ParentWidgetWeak.Pin())
205   Вызывает ParentWidget->RemoveEntry(Entry)
208 Возвращает FReply::Handled()
```

<a id="sym-896212"></a>

## SCustomStringListControllerEnumEditorRowEditBox::CanRemove

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 211 · function

```
bool SCustomStringListControllerEnumEditorRowEditBox::CanRemove() const
```

AST · строки 211–219

```
213 Если (TSharedPtr<SCustomStringListControllerListEditorWidget> ParentWidget = ParentWidgetWeak.Pin())
215   Возвращает ParentWidget->GetEntries().Num() > 1
218 Возвращает false
```

<a id="sym-896213"></a>

## FCustomStringListControllerEnumEditorRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 225 · function

```
FCustomStringListControllerEnumEditorRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCustomStringListControllerEnumEditorRowDragDropOp,FDecoratedDragDropOp)
```

Выполняет присваивание MouseCursor из EMouseCursor::GrabHandClosed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 225–231

```
230 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-896214"></a>

## FCustomStringListControllerEnumEditorRowDragDropOp::~FCustomStringListControllerEnumEditorRowDragDropOp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 233 · prototype

```
FCustomStringListControllerEnumEditorRowDragDropOp::~FCustomStringListControllerEnumEditorRowDragDropOp()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896215"></a>

## FCustomStringListControllerEnumEditorRowDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 235 · function

```
TSharedPtr<SWidget> FCustomStringListControllerEnumEditorRowDragDropOp::GetDefaultDecorator() const
```

AST · строки 235–239

```
237 Возвращает SNew(STextBlock) .Text(FText::FromName(Entry))
```

<a id="sym-896216"></a>

## FCustomStringListControllerEnumEditorRowDragDropOp::GetEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 241 · function

```
FName FCustomStringListControllerEnumEditorRowDragDropOp::GetEntry() const
```

AST · строки 241–244

```
243 Возвращает Entry
```

<a id="sym-896217"></a>

## SCustomStringListControllerEnumEditorRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 253 · function

```
void SCustomStringListControllerEnumEditorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<SCustomStringListControllerListEditorWidget> InParentWidget,FName InEntry)
```

AST · строки 253–271

```
256 Записывает в ParentWidgetWeak значение InParentWidget
257 Записывает в Entry значение InEntry
259 Вызывает SetCursor(EMouseCursor::GrabHand)
261 Вызывает STableRow<FName>::Construct( STableRow<FName>::FArguments() .OnDragDetected(this, &SCustomStringListControllerEnumEditorRow::OnDragDetected) .OnCanAcceptDrop(this, &SCustomStringListControllerEnumEditorRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SCustomStringListControllerEnumEditorRow::OnAcceptDrop) .Content() [ SNew(SCustomStringListControllerEnumEditorRowEditBox, InParentWidget, InEntry, /* In Table */ true) ], InOwnerTableView)
```

<a id="sym-896218"></a>

## SCustomStringListControllerEnumEditorRow::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 277 · function

```
FReply SCustomStringListControllerEnumEditorRow::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 277–286

```
279 Если (!Entry.IsNone())
281   Объявляет — TSharedRef<FCustomStringListControllerEnumEditorRowDragDropOp> DragDropOp = MakeShared<FCustomStringListControllerEnumEditorRowDragDropOp>(Entry);
282   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
285 Возвращает FReply::Handled()
```

<a id="sym-896219"></a>

## SCustomStringListControllerEnumEditorRow::OnCanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 288 · function

```
TOptional<EItemDropZone> SCustomStringListControllerEnumEditorRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FName InEntry)
```

AST · строки 288–303

```
290 Объявляет — const TSharedPtr<FCustomStringListControllerEnumEditorRowDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FCustomStringListControllerEnumEditorRowDragDropOp>();
292 Если (!DragDropOp.IsValid())
294   Возвращает {}
297 Если (Entry.IsNone())
299   Возвращает {}
302 Возвращает InDropZone
```

<a id="sym-896220"></a>

## SCustomStringListControllerEnumEditorRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 305 · function

```
FReply SCustomStringListControllerEnumEditorRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FName InEntry)
```

AST · строки 305–324

```
307 Объявляет — const TSharedPtr<FCustomStringListControllerEnumEditorRowDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FCustomStringListControllerEnumEditorRowDragDropOp>();
309 Если (!DragDropOp.IsValid())
311   Возвращает FReply::Handled()
314 Объявляет — TSharedPtr<SCustomStringListControllerListEditorWidget> ParentWidget = ParentWidgetWeak.Pin();
316 Если (!ParentWidget.IsValid())
318   Возвращает FReply::Handled()
321 Вызывает ParentWidget->OnValidDrop(InEntry, DragDropOp->GetEntry(), InDropZone)
323 Возвращает FReply::Handled()
```

<a id="sym-896221"></a>

## SCustomStringListControllerListEditorWidget::OpenModalWindow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 327 · function

```
void SCustomStringListControllerListEditorWidget::OpenModalWindow(const TSharedRef<SCustomStringListControllerWidget> & InParentWidget,const TArray<FName> & InEntries)
```

AST · строки 327–341

```
329 Объявляет — TSharedRef<SCustomStringListControllerListEditorWidget> EditorWidget = SNew(SCustomStringListControllerListEditorWidget, InParentWidget, InEntries);
331 Объявляет — TSharedRef<SWindow> Container = SNew(SWindow) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) .Title(LOCTEXT("ModalWindowTitle", "Edit String List")) [ EditorWidget ];
340 Вызывает FSlateApplication::Get().AddModalWindow(Container, InParentWidget)
```

<a id="sym-896222"></a>

## SCustomStringListControllerListEditorWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 343 · function

```
void SCustomStringListControllerListEditorWidget::Construct(const FArguments & InArgs,const TSharedRef<SCustomStringListControllerWidget> & InParentWidget,const TArray<FName> & InEntries)
```

AST · строки 343–406

```
345 Записывает в ParentWidgetWeak значение InParentWidget
346 Записывает в Entries значение InEntries
348 Записывает в ListView значение SNew(SListView<FName>) .ListItemsSource(&Entries) .OnGenerateRow(this, &SCustomStringListControllerListEditorWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Single)
353 Объявляет — TSharedPtr<SWidget> NewRowWidget;
355 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.f, 10.f, 10.f, 10.f) .HAlign(HAlign_Fill) .AutoHeight() [ ListView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(10.f, 0.f, 10.f, 10.f) .HAlign(HAlign_Fill) .AutoHeight() [ SAssignNew(NewRowWidget, SCustomStringListControllerEnumEditorRowEditBox, SharedThis(this), NAME_None, /* In Table */ false) ] + SVerticalBox::Slot() .Padding(10.f, 0.f, 10.f, 10.f) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f, 0.f, 10.f, 0.f) [ SNew(SButton) .OnClicked(this, &SCustomStringListControllerListEditorWidget::OnOkClicked) .ToolTipText(LOCTEXT("OkayToolTip", "Close this window and use these values for the enum.")) .ClickMethod(EButtonClickMethod::MouseDown) [ SNew(STextBlock) .Text(LOCTEXT("AcceptValues", "Ok")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SButton) .OnClicked(this, &SCustomStringListControllerListEditorWidget::OnCancelClicked) .ToolTipText(LOCTEXT("CancelToolTip", "Renumber the entries sequentially from 0.")) .ClickMethod(EButtonClickMethod::MouseDown) [ SNew(STextBlock) .Text(LOCTEXT("RejectValues", "Cancel")) ] ] ] ]
```

<a id="sym-896223"></a>

## SCustomStringListControllerListEditorWidget::HasEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 408 · function

```
bool SCustomStringListControllerListEditorWidget::HasEntry(FName InEntry) const
```

AST · строки 408–419

```
410 Перебор — for (const FName& Entry : Entries)
412   Если (Entry == InEntry)
414     Возвращает true
418 Возвращает false
```

<a id="sym-896224"></a>

## SCustomStringListControllerListEditorWidget::OnValuesChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 421 · function

```
void SCustomStringListControllerListEditorWidget::OnValuesChanged()
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает ListView->RequestListRefresh()
```

<a id="sym-896225"></a>

## SCustomStringListControllerListEditorWidget::GetEntries

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 426 · function

```
TConstArrayView<FName> SCustomStringListControllerListEditorWidget::GetEntries() const
```

AST · строки 426–429

```
428 Возвращает Entries
```

<a id="sym-896226"></a>

## SCustomStringListControllerListEditorWidget::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 431 · function

```
TSharedRef<ITableRow> SCustomStringListControllerListEditorWidget::OnGenerateRow(FName InEntry,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 431–434

```
433 Возвращает SNew(SCustomStringListControllerEnumEditorRow, InOwnerTableView, SharedThis(this), InEntry)
```

<a id="sym-896227"></a>

## SCustomStringListControllerListEditorWidget::UpdateStringList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 436 · function

```
void SCustomStringListControllerListEditorWidget::UpdateStringList()
```

AST · строки 436–447

```
438 Если (Entries.IsEmpty())
440   Завершает вызов без значения
443 Если (TSharedPtr<SCustomStringListControllerWidget> ParentWidget = ParentWidgetWeak.Pin())
445   Вызывает ParentWidget->UpdateStringList(Entries)
```

<a id="sym-896228"></a>

## SCustomStringListControllerListEditorWidget::CloseWindow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 449 · function

```
void SCustomStringListControllerListEditorWidget::CloseWindow()
```

AST · строки 449–455

```
451 Если (TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)))
453   Вызывает CurrentWindow->RequestDestroyWindow()
```

<a id="sym-896229"></a>

## SCustomStringListControllerListEditorWidget::OnOkClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 457 · function

```
FReply SCustomStringListControllerListEditorWidget::OnOkClicked()
```

AST · строки 457–463

```
459 Вызывает UpdateStringList()
460 Вызывает CloseWindow()
462 Возвращает FReply::Handled()
```

<a id="sym-896230"></a>

## SCustomStringListControllerListEditorWidget::OnCancelClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 465 · function

```
FReply SCustomStringListControllerListEditorWidget::OnCancelClicked()
```

AST · строки 465–470

```
467 Вызывает CloseWindow()
469 Возвращает FReply::Handled()
```

<a id="sym-896231"></a>

## SCustomStringListControllerListEditorWidget::OnValidDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 472 · function

```
void SCustomStringListControllerListEditorWidget::OnValidDrop(FName InDropTarget,FName InDropped,EItemDropZone InDropZone)
```

AST · строки 472–516

```
474 Если (InDropTarget == InDropped)
476   Завершает вызов без значения
479 Объявляет — int32 DroppedOnIndex = Entries.Find(InDropTarget);
481 Если (DroppedOnIndex == INDEX_NONE)
483   Завершает вызов без значения
486 Объявляет — const int32 DroppedIndex = Entries.Find(InDropped);
488 Если (DroppedIndex == INDEX_NONE || DroppedIndex == DroppedOnIndex)
490   Завершает вызов без значения
493 Если (DroppedOnIndex >= DroppedIndex)
495   Операция — --DroppedOnIndex
498 Выбор ветви — switch (InDropZone)
500   Ветка EItemDropZone::BelowItem
501     Вызывает Entries.RemoveAt(DroppedIndex)
502     Вызывает Entries.Insert(InDropped, DroppedOnIndex + 1)
503     Выходит из ближайшего цикла или switch — break;
505   Ветка EItemDropZone::OntoItem
506   Ветка EItemDropZone::AboveItem
507     Вызывает Entries.RemoveAt(DroppedIndex)
508     Вызывает Entries.Insert(InDropped, DroppedOnIndex)
509     Выходит из ближайшего цикла или switch — break;
511   Ветка default
512     Завершает вызов без значения
515 Вызывает OnValuesChanged()
```

<a id="sym-896232"></a>

## SCustomStringListControllerListEditorWidget::AddEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 518 · function

```
void SCustomStringListControllerListEditorWidget::AddEntry(FName InEntry)
```

AST · строки 518–523

```
520 Вызывает Entries.Add(InEntry)
522 Вызывает OnValuesChanged()
```

<a id="sym-896233"></a>

## SCustomStringListControllerListEditorWidget::RemoveEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 525 · function

```
void SCustomStringListControllerListEditorWidget::RemoveEntry(FName InEntry)
```

AST · строки 525–535

```
527 Если (Entries.Num() <= 1)
529   Завершает вызов без значения
532 Вызывает Entries.Remove(InEntry)
534 Вызывает OnValuesChanged()
```

<a id="sym-896234"></a>

## SCustomStringListControllerListEditorWidget::ReplaceEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.cpp, строка 537 · function

```
void SCustomStringListControllerListEditorWidget::ReplaceEntry(FName InFrom,FName InTo)
```

AST · строки 537–547

```
539 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
541   Если (Entries[Index] == InFrom)
543     Записывает в Entries[Index] значение InTo
544     Завершает вызов без значения
```

<a id="sym-896235"></a>

## SCustomStringListControllerListEditorWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 17 · function

```
SCustomStringListControllerListEditorWidget::SLATE_BEGIN_ARGS(SCustomStringListControllerListEditorWidget)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-896236"></a>

## SCustomStringListControllerListEditorWidget::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 19 · prototype

```
SCustomStringListControllerListEditorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896237"></a>

## SCustomStringListControllerListEditorWidget::~SCustomStringListControllerListEditorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 23 · prototype

```
SCustomStringListControllerListEditorWidget::~SCustomStringListControllerListEditorWidget()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896238"></a>

## SCustomStringListControllerListEditorWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 25 · prototype

```
void SCustomStringListControllerListEditorWidget::Construct(const FArguments & InArgs,const TSharedRef<SCustomStringListControllerWidget> & InParentWidget,const TArray<FName> & InEntries)
```

[Разбор связанной реализации](symbols-0897.md#sym-896222)

<a id="sym-896239"></a>

## SCustomStringListControllerListEditorWidget::HasEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 27 · prototype

```
bool SCustomStringListControllerListEditorWidget::HasEntry(FName InDescription) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896223)

<a id="sym-896240"></a>

## SCustomStringListControllerListEditorWidget::AddEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 29 · prototype

```
void SCustomStringListControllerListEditorWidget::AddEntry(FName InEntry)
```

[Разбор связанной реализации](symbols-0897.md#sym-896232)

<a id="sym-896241"></a>

## SCustomStringListControllerListEditorWidget::RemoveEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 31 · prototype

```
void SCustomStringListControllerListEditorWidget::RemoveEntry(FName InEntry)
```

[Разбор связанной реализации](symbols-0897.md#sym-896233)

<a id="sym-896242"></a>

## SCustomStringListControllerListEditorWidget::ReplaceEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 33 · prototype

```
void SCustomStringListControllerListEditorWidget::ReplaceEntry(FName InFrom,FName InTo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896234)

<a id="sym-896243"></a>

## SCustomStringListControllerListEditorWidget::OnValuesChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 35 · prototype

```
void SCustomStringListControllerListEditorWidget::OnValuesChanged()
```

[Разбор связанной реализации](symbols-0897.md#sym-896224)

<a id="sym-896244"></a>

## SCustomStringListControllerListEditorWidget::GetEntries

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 37 · prototype

```
TConstArrayView<FName> SCustomStringListControllerListEditorWidget::GetEntries() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896225)

<a id="sym-896245"></a>

## SCustomStringListControllerListEditorWidget::OnValidDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 39 · prototype

```
void SCustomStringListControllerListEditorWidget::OnValidDrop(FName InDropTarget,FName InDropped,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0897.md#sym-896231)

<a id="sym-896246"></a>

## SCustomStringListControllerListEditorWidget::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 46 · prototype

```
TSharedRef<ITableRow> SCustomStringListControllerListEditorWidget::OnGenerateRow(FName InEntry,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0897.md#sym-896226)

<a id="sym-896247"></a>

## SCustomStringListControllerListEditorWidget::UpdateStringList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 48 · prototype

```
void SCustomStringListControllerListEditorWidget::UpdateStringList()
```

[Разбор связанной реализации](symbols-0897.md#sym-896227)

<a id="sym-896248"></a>

## SCustomStringListControllerListEditorWidget::CloseWindow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 50 · prototype

```
void SCustomStringListControllerListEditorWidget::CloseWindow()
```

[Разбор связанной реализации](symbols-0897.md#sym-896228)

<a id="sym-896249"></a>

## SCustomStringListControllerListEditorWidget::OnOkClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 52 · prototype

```
FReply SCustomStringListControllerListEditorWidget::OnOkClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896229)

<a id="sym-896250"></a>

## SCustomStringListControllerListEditorWidget::OnCancelClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerListEditorWidget.h, строка 54 · prototype

```
FReply SCustomStringListControllerListEditorWidget::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896230)

<a id="sym-896251"></a>

## SCustomStringListControllerWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 17 · function

```
void SCustomStringListControllerWidget::Construct(const FArguments & InArgs,URCVirtualPropertyBase * InController,const TSharedPtr<IPropertyHandle> & InOriginalPropertyHandle)
```

AST · строки 17–83

```
19 Записывает в ControllerWeak значение InController
20 Записывает в OriginalPropertyHandle значение InOriginalPropertyHandle
22 Объявляет — using namespace UE::RCCustomControllers;
24 Объявляет — const FString EntriesString = InController->GetMetadataValue(StringListControllerEntriesName);
25 Объявляет — TArray<FString> EntriesArray;
26 Вызывает EntriesString.ParseIntoArray(EntriesArray, TEXT(";"))
28 Если (EntriesArray.IsEmpty())
30   Вызывает EntriesArray.Add("New Entry 1")
33 Вызывает Entries.Reserve(EntriesArray.Num())
35 Перебор — for (const FString& Entry : EntriesArray)
37   Вызывает Entries.Add(*Entry)
40 Объявляет — FString CurrentValue;
41 Вызывает InOriginalPropertyHandle->GetValue(CurrentValue)
43 Если (CurrentValue.IsEmpty())
45   Записывает в CurrentValue значение Entries[0].ToString()
46   Вызывает InOriginalPropertyHandle->SetValue(CurrentValue)
49 Записывает в StringSelector значение SNew(SComboBox<FName>) .OptionsSource(&Entries) .InitiallySelectedItem(*CurrentValue) .OnGenerateWidget(this, &SCustomStringListControllerWidget::OnGenerateWidget) .OnSelectionChanged(this, &SCustomStringListControllerWidget::OnSelectionChanged) .Content() [ SNew(STextBlock) .Text(this, &SCustomStringListControllerWidget::GetCurrentValueText) ]
60 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ StringSelector.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .OnClicked(this, &SCustomStringListControllerWidget::OnEditStringListClicked) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(2.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Toolbar.Details")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
```

<a id="sym-896252"></a>

## SCustomStringListControllerWidget::UpdateStringList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 85 · function

```
void SCustomStringListControllerWidget::UpdateStringList(const TArray<FName> & InNewEntries)
```

AST · строки 85–159

```
87 Если (InNewEntries.IsEmpty())
89   Завершает вызов без значения
92 Объявляет — URCVirtualPropertyBase* Controller = ControllerWeak.Get();
94 Если (!Controller)
96   Завершает вызов без значения
99 Объявляет — FString CurrentValue;
100 Вызывает OriginalPropertyHandle->GetValue(CurrentValue)
103 Объявляет — int32 Length = InNewEntries.Num() - 1;
105 Перебор — for (const FName& Entry : InNewEntries)
107   Обновляет Length операцией += с Entry.GetStringLength()
110 Объявляет — FString NewMeta;
111 Вызывает NewMeta.Reserve(Length)
113 Вызывает Entries.Empty(InNewEntries.Num())
115 Перебор — for (const FName& Entry : InNewEntries)
117   Если (Entry.IsNone())
119     Переходит к следующей итерации — continue;
122   Если (!NewMeta.IsEmpty())
124     Обновляет NewMeta операцией += с TEXT(";")
127   Обновляет NewMeta операцией += с Entry.ToString()
129   Вызывает Entries.Add(Entry)
132 Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateStringValues", "Update String Values"));
134 Вызывает Controller->Modify()
136 Объявляет — TArray<UObject*> Outers;
137 Вызывает OriginalPropertyHandle->GetOuterObjects(Outers)
139 Если (!Outers.IsEmpty())
141   Перебор — for (UObject* Outer : Outers)
143     Вызывает Outer->Modify()
147 Объявляет — using namespace UE::RCCustomControllers;
149 Вызывает Controller->SetMetadataValue(StringListControllerEntriesName, NewMeta)
151 Вызывает StringSelector->SetItemsSource(&Entries)
153 Объявляет — FName CurrentValueName = *CurrentValue;
155 Если (!InNewEntries.Contains(CurrentValueName))
157   Вызывает OriginalPropertyHandle->SetValue(InNewEntries[0].ToString())
```

<a id="sym-896253"></a>

## SCustomStringListControllerWidget::OnEditStringListClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 161 · function

```
FReply SCustomStringListControllerWidget::OnEditStringListClicked()
```

AST · строки 161–166

```
163 Вызывает SCustomStringListControllerListEditorWidget::OpenModalWindow(SharedThis(this), Entries)
165 Возвращает FReply::Handled()
```

<a id="sym-896254"></a>

## SCustomStringListControllerWidget::OnGenerateWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 168 · function

```
TSharedRef<SWidget> SCustomStringListControllerWidget::OnGenerateWidget(FName InEntry)
```

AST · строки 168–172

```
170 Возвращает SNew(STextBlock) .Text(FText::FromName(InEntry))
```

<a id="sym-896255"></a>

## SCustomStringListControllerWidget::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 174 · function

```
void SCustomStringListControllerWidget::OnSelectionChanged(FName InEntry,ESelectInfo::Type InSelectionType)
```

AST · строки 174–195

```
176 Если (InEntry.IsNone())
178   Завершает вызов без значения
181 Объявляет — TArray<UObject*> Outers;
182 Вызывает OriginalPropertyHandle->GetOuterObjects(Outers)
184 Если (!Outers.IsEmpty())
186   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStringValue", "Set String Value"));
188   Перебор — for (UObject* Outer : Outers)
190     Вызывает Outer->Modify()
194 Вызывает OriginalPropertyHandle->SetValue(InEntry.ToString())
```

<a id="sym-896256"></a>

## SCustomStringListControllerWidget::GetCurrentValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.cpp, строка 197 · function

```
FText SCustomStringListControllerWidget::GetCurrentValueText() const
```

AST · строки 197–203

```
199 Объявляет — FString CurrentValue;
200 Вызывает OriginalPropertyHandle->GetValue(CurrentValue)
202 Возвращает FText::FromString(CurrentValue)
```

<a id="sym-896257"></a>

## SCustomStringListControllerWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 21 · function

```
SCustomStringListControllerWidget::SLATE_BEGIN_ARGS(SCustomStringListControllerWidget)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-896258"></a>

## SCustomStringListControllerWidget::~SCustomStringListControllerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 25 · prototype

```
SLATE_END_ARGS () SCustomStringListControllerWidget::~SCustomStringListControllerWidget()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896259"></a>

## SCustomStringListControllerWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 31 · prototype

```
void SCustomStringListControllerWidget::Construct(const FArguments & InArgs,URCVirtualPropertyBase * InController,const TSharedPtr<IPropertyHandle> & InOriginalPropertyHandle)
```

[Разбор связанной реализации](symbols-0897.md#sym-896251)

Комментарий исходника

```
Constructs this widget with InArgs
@param InOriginalPropertyHandle Original PropertyHandle of this CustomWidget
```

<a id="sym-896260"></a>

## SCustomStringListControllerWidget::UpdateStringList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 33 · prototype

```
void SCustomStringListControllerWidget::UpdateStringList(const TArray<FName> & InNewEntries)
```

[Разбор связанной реализации](symbols-0897.md#sym-896252)

<a id="sym-896261"></a>

## SCustomStringListControllerWidget::OnEditStringListClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 43 · prototype

```
FReply SCustomStringListControllerWidget::OnEditStringListClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896253)

<a id="sym-896262"></a>

## SCustomStringListControllerWidget::OnGenerateWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 45 · prototype

```
TSharedRef<SWidget> SCustomStringListControllerWidget::OnGenerateWidget(FName InEntry)
```

[Разбор связанной реализации](symbols-0897.md#sym-896254)

<a id="sym-896263"></a>

## SCustomStringListControllerWidget::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 47 · prototype

```
void SCustomStringListControllerWidget::OnSelectionChanged(FName InEntry,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0897.md#sym-896255)

<a id="sym-896264"></a>

## SCustomStringListControllerWidget::GetCurrentValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomStringListControllerWidget.h, строка 49 · prototype

```
FText SCustomStringListControllerWidget::GetCurrentValueText() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896256)

<a id="sym-896265"></a>

## SCustomTextureControllerWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 24 · function

```
void SCustomTextureControllerWidget::Construct(const FArguments & InArgs,URCController * InController,const TSharedPtr<IPropertyHandle> & InOriginalPropertyHandle)
```

AST · строки 24–83

```
26 Если (!InOriginalPropertyHandle.IsValid())
28   Завершает вызов без значения
31 Записывает в OriginalPropertyHandle значение InOriginalPropertyHandle
33 Объявляет — FString ControllerString;
34 Вызывает OriginalPropertyHandle->GetValueAsFormattedString(ControllerString)
35 Записывает в bInternal значение FPackageName::IsValidTextForLongPackageName(ControllerString)
36 Если (FPackageName::IsValidTextForLongPackageName(ControllerString))
38   Записывает в bInternal значение true
39   Записывает в CurrentAssetPath значение ControllerString
41 Иначе
43   Записывает в bInternal значение false
44   Записывает в CurrentExternalPath значение ControllerString
47 Вызывает ControllerTypes.Add(MakeShared<FString>(TEXT("External")))
48 Вызывает ControllerTypes.Add(MakeShared<FString>(TEXT("Asset")))
50 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ThumbnailWidgetBox, SBox) .WidthOverride(64) .HeightOverride(64) ] + SHorizontalBox::Slot() .FillWidth(0.05) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .FillWidth(0.6) [ SAssignNew(ValueWidgetBox, SBox) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextComboBox) .OptionsSource(&ControllerTypes) .OnSelectionChanged(this, &SCustomTextureControllerWidget::OnControllerTypeChanged) .InitiallySelectedItem(ControllerTypes[bInternal]) ] ]
81 Вызывает UpdateValueWidget()
82 Вызывает UpdateThumbnailWidget()
```

<a id="sym-896266"></a>

## SCustomTextureControllerWidget::GetFilePath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 85 · function

```
FString SCustomTextureControllerWidget::GetFilePath() const
```

AST · строки 85–88

```
87 Возвращает CurrentExternalPath
```

<a id="sym-896267"></a>

## SCustomTextureControllerWidget::GetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 90 · function

```
FString SCustomTextureControllerWidget::GetAssetPath() const
```

AST · строки 90–93

```
92 Возвращает CurrentAssetPath
```

<a id="sym-896268"></a>

## SCustomTextureControllerWidget::GetAssetPathName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 95 · function

```
FString SCustomTextureControllerWidget::GetAssetPathName() const
```

AST · строки 95–103

```
97 Если (Texture)
99   Возвращает Texture->GetPathName()
102 Возвращает TEXT("")
```

<a id="sym-896269"></a>

## SCustomTextureControllerWidget::OnControllerTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 105 · function

```
void SCustomTextureControllerWidget::OnControllerTypeChanged(TSharedPtr<FString,ESPMode::ThreadSafe> InString,ESelectInfo::Type InArg)
```

AST · строки 105–123

```
107 Объявляет — const FString& Selection = *InString.Get();
109 Если (Selection == TEXT("Asset"))
111   Записывает в bInternal значение true
113 Если (Selection == TEXT("External"))
115   Записывает в bInternal значение false
118 Записывает в Texture значение nullptr
120 Вызывает UpdateValueWidget()
121 Вызывает UpdateThumbnailWidget()
122 Вызывает UpdateControllerValue()
```

<a id="sym-896270"></a>

## SCustomTextureControllerWidget::OnAssetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 125 · function

```
void SCustomTextureControllerWidget::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 125–137

```
127 Объявляет — UObject* TextureAsset = AssetData.GetAsset();
128 Если (TextureAsset != nullptr)
130   Если (TextureAsset->IsA<UTexture2D>())
132     Записывает в Texture значение Cast<UTexture2D>(TextureAsset)
133     Записывает в CurrentAssetPath значение AssetData.PackageName.ToString()
134     Вызывает UpdateControllerValue()
```

<a id="sym-896271"></a>

## SCustomTextureControllerWidget::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 139 · function

```
FString SCustomTextureControllerWidget::GetCurrentPath() const
```

AST · строки 139–149

```
141 Если (bInternal)
143   Возвращает GetAssetPath()
145 Иначе
147   Возвращает GetFilePath()
```

<a id="sym-896272"></a>

## SCustomTextureControllerWidget::UpdateControllerValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 151 · function

```
void SCustomTextureControllerWidget::UpdateControllerValue()
```

AST · строки 151–160

```
153 Объявляет — const FString& Path = GetCurrentPath();
155 Если (OriginalPropertyHandle.IsValid())
157   Вызывает OriginalPropertyHandle->SetValueFromFormattedString(Path)
159 Вызывает RefreshThumbnailImage()
```

<a id="sym-896273"></a>

## SCustomTextureControllerWidget::HandleFilePathPickerPathPicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 162 · function

```
void SCustomTextureControllerWidget::HandleFilePathPickerPathPicked(const FString & InPickedPath)
```

AST · строки 162–207

```
165 Объявляет — FString FinalPath = InPickedPath;
171 Объявляет — auto ConvertPath = [](const FString& InAbsolutePath) { // "Content" doesn't have a token since it is the default base path. const FString ContentPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()); if (FPaths::IsUnderDirectory(InAbsolutePath, ContentPath)) { FString FinalPath = InAbsolutePath; if (FPaths::MakePathRelativeTo(FinalPath, *ContentPath)) { return FinalPath; } } // Attempt to replace some other known paths with tokens. return InAbsolutePath.Replace(*FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("{project_dir}")); };
188 Если (!InPickedPath.IsEmpty())
192   Если (FPaths::IsRelative(InPickedPath))
194     Объявляет — const FString AbsolutePickedPath = FPaths::ConvertRelativePathToFull(InPickedPath);
195     Если (FPaths::FileExists(AbsolutePickedPath))
197       Записывает в FinalPath значение ConvertPath(AbsolutePickedPath)
202 Записывает в CurrentExternalPath значение FinalPath
204 Вызывает UpdateControllerValue()
206 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InPickedPath))
```

<a id="sym-896274"></a>

## SCustomTextureControllerWidget::HandleFilePathPickerPathPicked::__anonbb20f40c0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 172 · function

```
SCustomTextureControllerWidget::HandleFilePathPickerPathPicked::__anonbb20f40c0102(const FString& InAbsolutePath)
```

Лямбда AST · строки 172–186

```
171 Захват лямбды — []
174 Объявляет — const FString ContentPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
175 Если (FPaths::IsUnderDirectory(InAbsolutePath, ContentPath))
177   Объявляет — FString FinalPath = InAbsolutePath;
178   Если (FPaths::MakePathRelativeTo(FinalPath, *ContentPath))
180     Возвращает FinalPath
185 Возвращает InAbsolutePath.Replace(*FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("{project_dir}"))
```

<a id="sym-896275"></a>

## SCustomTextureControllerWidget::GetAssetThumbnailWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 209 · function

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetAssetThumbnailWidget()
```

AST · строки 209–218

```
211 Если (!Texture)
213   Вызывает RefreshThumbnailImage()
216 Объявляет — const TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>(Texture, 64, 64, UThumbnailManager::Get().GetSharedThumbnailPool());
217 Возвращает AssetThumbnail->MakeThumbnailWidget()
```

<a id="sym-896276"></a>

## SCustomTextureControllerWidget::GetExternalTextureValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 220 · function

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetExternalTextureValueWidget()
```

AST · строки 220–233

```
222 Объявляет — static const FString FileTypeFilter = TEXT("Image files (*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.dds)|*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.dds");
224 Возвращает SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &SCustomTextureControllerWidget::GetFilePath) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &SCustomTextureControllerWidget::HandleFilePathPickerPathPicked)
```

<a id="sym-896277"></a>

## SCustomTextureControllerWidget::GetAssetTextureValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 235 · function

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetAssetTextureValueWidget()
```

AST · строки 235–243

```
237 Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UTexture2D::StaticClass()) .OnObjectChanged(this, &SCustomTextureControllerWidget::OnAssetSelected) .ObjectPath(this, &SCustomTextureControllerWidget::GetAssetPathName) .DisplayUseSelected(true) .DisplayBrowse(true)
```

<a id="sym-896278"></a>

## SCustomTextureControllerWidget::UpdateValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 245 · function

```
void SCustomTextureControllerWidget::UpdateValueWidget()
```

AST · строки 245–260

```
247 Если (!ValueWidgetBox)
249   Завершает вызов без значения
252 Если (bInternal)
254   Вызывает ValueWidgetBox->SetContent(GetAssetTextureValueWidget())
256 Иначе
258   Вызывает ValueWidgetBox->SetContent(GetExternalTextureValueWidget())
```

<a id="sym-896279"></a>

## SCustomTextureControllerWidget::UpdateThumbnailWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 262 · function

```
void SCustomTextureControllerWidget::UpdateThumbnailWidget()
```

AST · строки 262–270

```
264 Если (!ThumbnailWidgetBox)
266   Завершает вызов без значения
269 Вызывает ThumbnailWidgetBox->SetContent(GetAssetThumbnailWidget())
```

<a id="sym-896280"></a>

## SCustomTextureControllerWidget::RefreshThumbnailImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.cpp, строка 272 · function

```
void SCustomTextureControllerWidget::RefreshThumbnailImage()
```

AST · строки 272–279

```
274 Если (UTexture2D* LoadedTexture = UE::RCCustomBindActionUtilities::LoadTextureFromPath(GetCurrentPath()))
276   Записывает в Texture значение LoadedTexture
277   Вызывает UpdateThumbnailWidget()
```

<a id="sym-896281"></a>

## SCustomTextureControllerWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 15 · function

```
SCustomTextureControllerWidget::SLATE_BEGIN_ARGS(SCustomTextureControllerWidget)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-896282"></a>

## SCustomTextureControllerWidget::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 19 · prototype

```
SCustomTextureControllerWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896283"></a>

## SCustomTextureControllerWidget::OnControllerTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 29 · prototype

```
void SCustomTextureControllerWidget::OnControllerTypeChanged(TSharedPtr<FString,ESPMode::ThreadSafe> InString,ESelectInfo::Type InArg)
```

[Разбор связанной реализации](symbols-0897.md#sym-896269)

Комментарий исходника

```
Handle toggling Texture Controller type change: External vs. Internal
```

<a id="sym-896284"></a>

## SCustomTextureControllerWidget::OnAssetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 32 · prototype

```
void SCustomTextureControllerWidget::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0897.md#sym-896270)

Комментарий исходника

```
Called when a Texture is selected in Asset mode
```

<a id="sym-896285"></a>

## SCustomTextureControllerWidget::UpdateControllerValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 35 · prototype

```
void SCustomTextureControllerWidget::UpdateControllerValue()
```

[Разбор связанной реализации](symbols-0897.md#sym-896272)

Комментарий исходника

```
Sets the controller value starting from the current path set via this Widget
```

<a id="sym-896286"></a>

## SCustomTextureControllerWidget::HandleFilePathPickerPathPicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 38 · prototype

```
void SCustomTextureControllerWidget::HandleFilePathPickerPathPicked(const FString & String)
```

[Разбор связанной реализации](symbols-0897.md#sym-896273)

Комментарий исходника

```
Called to handle the file selection via OS window
```

<a id="sym-896287"></a>

## SCustomTextureControllerWidget::UpdateValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 41 · prototype

```
void SCustomTextureControllerWidget::UpdateValueWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896278)

Комментарий исходника

```
Refresh the value widget content. Useful when switching between External and Asset modes
```

<a id="sym-896288"></a>

## SCustomTextureControllerWidget::UpdateThumbnailWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 44 · prototype

```
void SCustomTextureControllerWidget::UpdateThumbnailWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896279)

Комментарий исходника

```
Refresh the thumbnail widget content
```

<a id="sym-896289"></a>

## SCustomTextureControllerWidget::RefreshThumbnailImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 47 · prototype

```
void SCustomTextureControllerWidget::RefreshThumbnailImage()
```

[Разбор связанной реализации](symbols-0897.md#sym-896280)

Комментарий исходника

```
Loads the selected texture and updates the thumbnail Widget
```

<a id="sym-896290"></a>

## SCustomTextureControllerWidget::GetFilePath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 50 · prototype

```
FString SCustomTextureControllerWidget::GetFilePath() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896266)

Комментарий исходника

```
Returns the current external file path
```

<a id="sym-896291"></a>

## SCustomTextureControllerWidget::GetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 53 · prototype

```
FString SCustomTextureControllerWidget::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896267)

Комментарий исходника

```
Returns the current internal/asset file path
```

<a id="sym-896292"></a>

## SCustomTextureControllerWidget::GetAssetPathName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 56 · prototype

```
FString SCustomTextureControllerWidget::GetAssetPathName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896268)

Комментарий исходника

```
Returns the path name for the currently stored texture
```

<a id="sym-896293"></a>

## SCustomTextureControllerWidget::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 59 · prototype

```
FString SCustomTextureControllerWidget::GetCurrentPath() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896271)

Комментарий исходника

```
Returns current texture path value. Can be External or Asset, depending on current mode
```

<a id="sym-896294"></a>

## SCustomTextureControllerWidget::GetAssetThumbnailWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 61 · prototype

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetAssetThumbnailWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896275)

<a id="sym-896295"></a>

## SCustomTextureControllerWidget::GetExternalTextureValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 62 · prototype

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetExternalTextureValueWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896276)

<a id="sym-896296"></a>

## SCustomTextureControllerWidget::GetAssetTextureValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/CustomControllers/SCustomTextureControllerWidget.h, строка 63 · prototype

```
TSharedRef<SWidget> SCustomTextureControllerWidget::GetAssetTextureValueWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896277)

<a id="sym-896297"></a>

## FRCCategoryModel::FRCCategoryModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 14 · function

```
FRCCategoryModel::FRCCategoryModel(const FGuid & InCateogryId,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 14–19

```
15 Инициализирует — : FRCLogicModeBase(InRemoteControlPanel) , Id(InCateogryId) , CachedIndex(INDEX_NONE)
18 Пустое тело функции.
```

<a id="sym-896298"></a>

## FRCCategoryModel::GetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 21 · function

```
TOptional<FRCVirtualPropertyCategory> FRCCategoryModel::GetCategory() const
```

AST · строки 21–31

```
23 Вызывает CheckCachedIndex()
25 Если (CachedIndex != INDEX_NONE)
27   Возвращает GetPreset()->GetControllerContainer()->Categories[CachedIndex]
30 Возвращает {}
```

<a id="sym-896299"></a>

## FRCCategoryModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 33 · function

```
void FRCCategoryModel::Initialize()
```

AST · строки 33–39

```
35 Вызывает SAssignNew(CategoryNameTextBox, SInlineEditableTextBlock) .Text(this, &FRCCategoryModel::GetCategoryDisplayName) .MultiLine(false) .OnTextCommitted(this, &FRCCategoryModel::OnCategoryNameCommitted)
```

<a id="sym-896300"></a>

## FRCCategoryModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 41 · function

```
TSharedRef<SWidget> FRCCategoryModel::GetWidget() const
```

AST · строки 41–50

```
43 Объявляет — static const FMargin SlotMargin(10.0f, 2.0f);
45 Возвращает SNew(SBox) .Padding(SlotMargin) [ CategoryNameTextBox.ToSharedRef() ]
```

<a id="sym-896301"></a>

## FRCCategoryModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 52 · function

```
int32 FRCCategoryModel::RemoveModel()
```

AST · строки 52–90

```
54 Объявляет — TOptional<FRCVirtualPropertyCategory> Category = GetCategory();
56 Если (!Category.IsSet())
58   Возвращает 0
61 Объявляет — URemoteControlPreset* Preset = GetPreset();
63 Если (!Preset)
65   Возвращает 0
68 Объявляет — URCVirtualPropertyContainerBase* ControllerContainer = Preset->GetControllerContainer();
70 Если (!ControllerContainer)
72   Возвращает 0
75 Если (GUndo)
77   Вызывает ControllerContainer->Modify()
80 Цикл — for (int32 Index = 0; Index < ControllerContainer->Categories.Num(); ++Index)
82   Если (ControllerContainer->Categories[Index].Id == Category->Id)
84     Вызывает ControllerContainer->Categories.RemoveAt(Index)
85     Возвращает 1
89 Возвращает 0
```

<a id="sym-896302"></a>

## FRCCategoryModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 92 · function

```
TSharedRef<SWidget> FRCCategoryModel::GetNameWidget() const
```

AST · строки 92–100

```
94 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(10.f, 2.f) [ CategoryNameTextBox.ToSharedRef() ]
```

<a id="sym-896303"></a>

## FRCCategoryModel::OnCategoryNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 102 · function

```
void FRCCategoryModel::OnCategoryNameCommitted(const FText & InNewCategoryName,ETextCommit::Type InCommitInfo)
```

AST · строки 102–119

```
104 Если (!InNewCategoryName.IsEmpty())
106   Вызывает CheckCachedIndex()
108   Если (CachedIndex != INDEX_NONE)
111     Объявляет — URCVirtualPropertyContainerBase* ControllerContainer = GetPreset()->GetControllerContainer();
113     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCategory", "Rename Category"));
114     Вызывает ControllerContainer->Modify()
115     Записывает в ControllerContainer->Categories[CachedIndex].Name значение InNewCategoryName
116     Вызывает CategoryNameTextBox->SetText(InNewCategoryName)
```

<a id="sym-896304"></a>

## FRCCategoryModel::CheckCachedIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 121 · function

```
void FRCCategoryModel::CheckCachedIndex() const
```

AST · строки 121–145

```
123 Если (URemoteControlPreset* Preset = GetPreset())
125   Если (URCVirtualPropertyContainerBase* ControllerContainer = Preset->GetControllerContainer())
127     Если (CachedIndex != INDEX_NONE && ControllerContainer->Categories.IsValidIndex(CachedIndex) && ControllerContainer->Categories[CachedIndex].Id == Id)
130       Завершает вызов без значения
133     Цикл — for (int32 Index = 0; Index < ControllerContainer->Categories.Num(); ++Index)
135       Если (ControllerContainer->Categories[Index].Id == Id)
137         Записывает в CachedIndex значение Index
138         Завершает вызов без значения
144 Записывает в CachedIndex значение INDEX_NONE
```

<a id="sym-896305"></a>

## FRCCategoryModel::EnterNameEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 147 · function

```
void FRCCategoryModel::EnterNameEditingMode()
```

Передаёт управление CategoryNameTextBox->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает CategoryNameTextBox->EnterEditingMode()
```

<a id="sym-896306"></a>

## FRCCategoryModel::GetCategoryDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 152 · function

```
FText FRCCategoryModel::GetCategoryDisplayName() const
```

AST · строки 152–162

```
154 Вызывает CheckCachedIndex()
156 Если (CachedIndex != INDEX_NONE)
158   Возвращает GetPreset()->GetControllerContainer()->Categories[CachedIndex].Name
161 Возвращает FText::GetEmpty()
```

<a id="sym-896307"></a>

## FRCCategoryModel::SetDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.cpp, строка 164 · function

```
void FRCCategoryModel::SetDisplayIndex(int32 InDisplayIndex)
```

AST · строки 164–180

```
166 Вызывает CheckCachedIndex()
168 Если (CachedIndex != INDEX_NONE)
171   Объявляет — URCVirtualPropertyContainerBase* ControllerContainer = GetPreset()->GetControllerContainer();
173   Если (GUndo)
175     Вызывает ControllerContainer->Modify()
178   Записывает в ControllerContainer->Categories[CachedIndex].DisplayIndex значение InDisplayIndex
```

<a id="sym-896308"></a>

## FRCCategoryModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 26 · prototype

```
FRCCategoryModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnValueChanged,TSharedPtr<FRCCategoryModel>)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValueChanged,TSharedPtr<FRCCategoryModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-896309"></a>

## FRCCategoryModel::FRCCategoryModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 28 · prototype

```
FRCCategoryModel::FRCCategoryModel(const FGuid & InCateogryId,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0897.md#sym-896297)

<a id="sym-896310"></a>

## FRCCategoryModel::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 30 · function

```
FName FRCCategoryModel::GetModelType() const
```

AST · строки 30–33

```
32 Возвращает CategoryModelName
```

<a id="sym-896311"></a>

## FRCCategoryModel::GetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 35 · prototype

```
TOptional<FRCVirtualPropertyCategory> FRCCategoryModel::GetCategory() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896298)

<a id="sym-896312"></a>

## FRCCategoryModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 38 · prototype

```
void FRCCategoryModel::Initialize()
```

[Разбор связанной реализации](symbols-0897.md#sym-896299)

Комментарий исходника

```
Called right after object construction to initialize the model (and allow using SharedThis, etc)
```

<a id="sym-896313"></a>

## FRCCategoryModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 44 · prototype

```
TSharedRef<SWidget> FRCCategoryModel::GetWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896300)

Комментарий исходника

```
The widget to be rendered for this Category
Used to represent a single row when added to the Controllers Panel List
```

<a id="sym-896314"></a>

## FRCCategoryModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 46 · prototype

```
int32 FRCCategoryModel::RemoveModel()
```

[Разбор связанной реализации](symbols-0897.md#sym-896301)

<a id="sym-896315"></a>

## FRCCategoryModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 49 · prototype

```
TSharedRef<SWidget> FRCCategoryModel::GetNameWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896302)

Комментарий исходника

```
The widget showing the Name of this Category
```

<a id="sym-896316"></a>

## FRCCategoryModel::EnterNameEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 52 · prototype

```
void FRCCategoryModel::EnterNameEditingMode()
```

[Разбор связанной реализации](symbols-0897.md#sym-896305)

Комментарий исходника

```
Allows users to enter text into the Category Name Box
```

<a id="sym-896317"></a>

## FRCCategoryModel::GetCategoryDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 55 · prototype

```
FText FRCCategoryModel::GetCategoryDisplayName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896306)

Комментарий исходника

```
User-friendly Name of the underlying Category
```

<a id="sym-896318"></a>

## FRCCategoryModel::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 58 · function

```
FGuid FRCCategoryModel::GetId() const
```

AST · строки 58–58

```
58 Возвращает Id
```

<a id="sym-896319"></a>

## FRCCategoryModel::SetDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 61 · prototype

```
void FRCCategoryModel::SetDisplayIndex(int32 InDisplayIndex)
```

[Разбор связанной реализации](symbols-0897.md#sym-896307)

Комментарий исходника

```
Set the display index of the underlying category item
```

<a id="sym-896320"></a>

## FRCCategoryModel::OnCategoryNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 68 · prototype

```
void FRCCategoryModel::OnCategoryNameCommitted(const FText & InNewCategoryName,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896303)

Комментарий исходника

```
Text commit event for Category Name text box
```

<a id="sym-896321"></a>

## FRCCategoryModel::CheckCachedIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCCategoryModel.h, строка 71 · prototype

```
void FRCCategoryModel::CheckCachedIndex() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896304)

Комментарий исходника

```
Checks cached index fro validity and sets it if not.
```

<a id="sym-896322"></a>

## FRCControllerModel::FRCControllerModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 20 · function

```
FRCControllerModel::FRCControllerModel(URCVirtualPropertyBase * InVirtualProperty,const TSharedRef<IDetailTreeNode> & InTreeNode,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 20–27

```
21 Инициализирует — : FRCLogicModeBase(InRemoteControlPanel) , VirtualPropertyWeakPtr(InVirtualProperty) , DetailTreeNodeWeakPtr(InTreeNode) , CurrentControlValueType(EPropertyBagPropertyType::None)
26 Записывает в Id значение FGuid::NewGuid()
```

<a id="sym-896323"></a>

## FRCControllerModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 29 · function

```
void FRCControllerModel::Initialize()
```

AST · строки 29–61

```
31 Объявляет — URCVirtualPropertyBase* const VirtualProperty = VirtualPropertyWeakPtr.Get();
32 Объявляет — const TSharedPtr<IDetailTreeNode> TreeNode = DetailTreeNodeWeakPtr.Pin();
34 Если (ensure(VirtualProperty && TreeNode.IsValid()))
36   Если (VirtualProperty->DisplayName.IsNone())
38     Записывает в VirtualProperty->DisplayName значение VirtualProperty->PropertyName
41   Вызывает SAssignNew(ControllerNameTextBox, SEditableTextBox) .Text(this, &FRCControllerModel::GetControllerDisplayName) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &FRCControllerModel::OnControllerNameCommitted)
47   Вызывает SAssignNew(ControllerDescriptionTextBox, SInlineEditableTextBlock) .Text(this, &FRCControllerModel::GetControllerDescription) .MultiLine(true) .OnTextCommitted(this, &FRCControllerModel::OnControllerDescriptionCommitted)
52   Вызывает SAssignNew(ControllerFieldIdTextBox, SInlineEditableTextBlock) .Text(FText::FromName(VirtualProperty->FieldId)) .OnTextCommitted(this, &FRCControllerModel::OnControllerFieldIdCommitted)
56   Если (const TSharedPtr<IPropertyHandle>& PropertyHandle = TreeNode->CreatePropertyHandle())
58     Вызывает PropertyHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FRCControllerModel::OnPropertyValueChanged))
```

<a id="sym-896324"></a>

## FRCControllerModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 63 · function

```
TSharedRef<SWidget> FRCControllerModel::GetWidget() const
```

AST · строки 63–100

```
65 Объявляет — const FNodeWidgets NodeWidgets = DetailTreeNodeWeakPtr.Pin()->CreateNodeWidgets();
67 Объявляет — const TSharedRef<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
68 Если (VirtualPropertyWeakPtr.IsValid())
70   Объявляет — static const FMargin SlotMargin(10.0f, 2.0f);
73   Если (const TSharedPtr<SWidget>& CustomControllerWidget = IRemoteControlUIModule::Get().CreateCustomControllerWidget(VirtualPropertyWeakPtr.Get(), DetailTreeNodeWeakPtr.Pin()->CreatePropertyHandle()))
75     Операция — FieldWidget->AddSlot() .Padding(SlotMargin) [ CustomControllerWidget.ToSharedRef() ]
81   Иначе
81     Если (NodeWidgets.ValueWidget)
83       Операция — FieldWidget->AddSlot() .Padding(SlotMargin) [ NodeWidgets.ValueWidget.ToSharedRef() ]
89     Иначе
89       Если (NodeWidgets.WholeRowWidget)
91         Операция — FieldWidget->AddSlot() .Padding(SlotMargin) [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
99 Возвращает FieldWidget
```

<a id="sym-896325"></a>

## FRCControllerModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 102 · function

```
TSharedRef<SWidget> FRCControllerModel::GetNameWidget() const
```

AST · строки 102–110

```
104 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(10.f, 2.f) [ ControllerNameTextBox.ToSharedRef() ]
```

<a id="sym-896326"></a>

## FRCControllerModel::GetDescriptionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 112 · function

```
TSharedRef<SWidget> FRCControllerModel::GetDescriptionWidget() const
```

AST · строки 112–133

```
114 Возвращает SNew(SBox).Padding(10.f, 2.f) [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Center) [ ControllerDescriptionTextBox.ToSharedRef() ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RemoteControlDescriptionPlaceholder", "Double click to change description")) .IsEnabled(false) .Visibility(this, &FRCControllerModel::GetPlaceholderVisibility) ] ]
```

<a id="sym-896327"></a>

## FRCControllerModel::GetFieldIdWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 135 · function

```
TSharedRef<SWidget> FRCControllerModel::GetFieldIdWidget() const
```

AST · строки 135–141

```
137 Возвращает SNew(SBox).Padding(10.f, 2.f) [ ControllerFieldIdTextBox.ToSharedRef() ]
```

<a id="sym-896328"></a>

## FRCControllerModel::GetTypeSelectionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 143 · function

```
TSharedRef<SWidget> FRCControllerModel::GetTypeSelectionWidget()
```

AST · строки 143–166

```
145 Если (const URCVirtualPropertyBase* Controller = GetVirtualProperty())
147   Объявляет — const FName& FieldId = Controller->FieldId;
148   Объявляет — const TArray<URCVirtualPropertyBase*>& Controllers = GetPreset()->GetControllersByFieldId(FieldId);
150   Если (Controllers.Num() > 1 && bIsMultiController)
152     Объявляет — const EPropertyBagPropertyType OptimalValueType = FRCTypeTranslator::GetOptimalValueType(GetPreset()->GetControllersTypesByFieldId(FieldId));
153     Записывает в CurrentControlValueType значение OptimalValueType
155     Возвращает SNew(SBox).Padding(10.f, 2.f) [ SNew(STextComboBox) .OptionsSource(&ControlledTypesAsStrings) .OnSelectionChanged(this, &FRCControllerModel::OnTextControlValueTypeChanged) .InitiallySelectedItem(ControlledTypesAsStrings[CurrentControlValueTypeIndex]) ]
165 Возвращает SNullWidget::NullWidget
```

<a id="sym-896329"></a>

## FRCControllerModel::GetControllerExtensionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 168 · function

```
TSharedRef<SWidget> FRCControllerModel::GetControllerExtensionWidget(const FName & InColumnName) const
```

AST · строки 168–181

```
170 Объявляет — FRCControllerExtensionWidgetsInfo ExtensionWidgetsInfo(GetVirtualProperty());
172 Вызывает IRemoteControlUIModule::Get().OnGenerateControllerExtensionsWidgets().Broadcast(ExtensionWidgetsInfo)
174 Объявляет — const TMap<FName, TSharedRef<SWidget>>& WidgetsMap = ExtensionWidgetsInfo.CustomWidgetsMap;
175 Если (WidgetsMap.Contains(InColumnName))
177   Возвращает WidgetsMap[InColumnName]
180 Возвращает SNullWidget::NullWidget
```

<a id="sym-896330"></a>

## FRCControllerModel::SetMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 183 · function

```
void FRCControllerModel::SetMultiController(bool bInIsMultiController)
```

AST · строки 183–188

```
185 Записывает в bIsMultiController значение bInIsMultiController
187 Вызывает InitControlledTypes()
```

<a id="sym-896331"></a>

## FRCControllerModel::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 190 · function

```
URCVirtualPropertyBase * FRCControllerModel::GetVirtualProperty() const
```

Возвращает результат VirtualPropertyWeakPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает VirtualPropertyWeakPtr.Get()
```

<a id="sym-896332"></a>

## FRCControllerModel::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 195 · function

```
const FName FRCControllerModel::GetPropertyName() const
```

AST · строки 195–203

```
197 Если (const URCVirtualPropertyBase* VirtualProperty = GetVirtualProperty())
199   Возвращает VirtualProperty->PropertyName
202 Возвращает NAME_None
```

<a id="sym-896333"></a>

## FRCControllerModel::GetSelectedBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 205 · function

```
TSharedPtr<FRCBehaviourModel> FRCControllerModel::GetSelectedBehaviourModel() const
```

Возвращает результат SelectedBehaviourModelWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает SelectedBehaviourModelWeakPtr.Pin()
```

<a id="sym-896334"></a>

## FRCControllerModel::UpdateSelectedBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 210 · function

```
void FRCControllerModel::UpdateSelectedBehaviourModel(TSharedPtr<FRCBehaviourModel> InModel)
```

Выполняет присваивание SelectedBehaviourModelWeakPtr из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в SelectedBehaviourModelWeakPtr значение InModel
```

<a id="sym-896335"></a>

## FRCControllerModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 215 · function

```
void FRCControllerModel::PostUndo(bool bSuccess)
```

AST · строки 215–230

```
217 Если (bSuccess)
219   Если (const URCVirtualPropertyBase* Controller = GetVirtualProperty())
221     Если (URemoteControlPreset* Preset = GetPreset())
224       Вызывает Preset->CacheControllersLabels()
226     Вызывает ControllerNameTextBox->SetText(FText::FromName(Controller->DisplayName))
227     Вызывает ControllerDescriptionTextBox->SetText(Controller->Description)
```

<a id="sym-896336"></a>

## FRCControllerModel::OnControllerNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 232 · function

```
void FRCControllerModel::OnControllerNameCommitted(const FText & InNewControllerName,ETextCommit::Type InCommitInfo)
```

AST · строки 232–245

```
234 Если (URemoteControlPreset* Preset = GetPreset())
236   Если (const URCVirtualPropertyBase* Controller = GetVirtualProperty())
238     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameController", "Rename Controller"));
239     Объявляет — const FName OldName = Controller->DisplayName;
240     Объявляет — const FName AssignedLabel = Preset->SetControllerDisplayName(Controller->Id, FName(FText::TrimPrecedingAndTrailing(InNewControllerName).ToString()));
241     Вызывает ControllerNameTextBox->SetText(FText::FromName(AssignedLabel))
242     Вызывает Preset->OnControllerRenamed().Broadcast(Preset, OldName, AssignedLabel)
```

<a id="sym-896337"></a>

## FRCControllerModel::OnControllerDescriptionCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 247 · function

```
void FRCControllerModel::OnControllerDescriptionCommitted(const FText & InNewControllerDescription,ETextCommit::Type InCommitInfo)
```

AST · строки 247–256

```
249 Если (URCVirtualPropertyBase* Controller = GetVirtualProperty())
251   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangedControllerDescription", "Update controller description"));
252   Вызывает Controller->Modify()
253   Записывает в Controller->Description значение InNewControllerDescription
254   Вызывает ControllerDescriptionTextBox->SetText(InNewControllerDescription)
```

<a id="sym-896338"></a>

## FRCControllerModel::OnControllerFieldIdCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 258 · function

```
void FRCControllerModel::OnControllerFieldIdCommitted(const FText & InNewControllerFieldId,ETextCommit::Type InCommitInfo)
```

AST · строки 258–269

```
260 Если (URemoteControlPreset* Preset = GetPreset())
262   Если (URCVirtualPropertyBase* Controller = GetVirtualProperty())
```

<a id="sym-896339"></a>

## FRCControllerModel::OnTextControlValueTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 271 · function

```
void FRCControllerModel::OnTextControlValueTypeChanged(TSharedPtr<FString,ESPMode::ThreadSafe> InControlValueTypeString,ESelectInfo::Type Arg)
```

AST · строки 271–295

```
273 Если (ControlledTypesAsStrings.Contains(InControlValueTypeString))
275   Записывает в CurrentControlValueTypeIndex значение ControlledTypesAsStrings.IndexOfByKey(InControlValueTypeString)
277 Иначе
279   Записывает в CurrentControlValueTypeIndex значение 0
282 Объявляет — const FString& Value = *InControlValueTypeString.Get();
283 Записывает в CurrentControlValueType значение static_cast<EPropertyBagPropertyType>(StaticEnum<EPropertyBagPropertyType>()->GetValueByNameString(Value))
285 Если (OnValueTypeChanged.IsBound())
287   Если (URCVirtualPropertyBase* Controller = GetVirtualProperty())
289     Если (OnValueTypeChanged.IsBound())
291       Вызывает OnValueTypeChanged.Broadcast(Controller, CurrentControlValueType)
```

<a id="sym-896340"></a>

## FRCControllerModel::OnPropertyValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 297 · function

```
void FRCControllerModel::OnPropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 297–303

```
299 Если (OnValueChanged.IsBound())
301   Вызывает OnValueChanged.Broadcast(StaticCastSharedRef<FRCControllerModel>(AsShared()))
```

<a id="sym-896341"></a>

## FRCControllerModel::GetPlaceholderVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 305 · function

```
EVisibility FRCControllerModel::GetPlaceholderVisibility() const
```

AST · строки 305–316

```
307 Если (ControllerDescriptionTextBox.IsValid())
309   Если (ControllerDescriptionTextBox->IsInEditMode())
311     Возвращает EVisibility::Collapsed
313   Возвращает ControllerDescriptionTextBox->GetText().IsEmpty() ? EVisibility::Visible : EVisibility:: Collapsed
315 Возвращает EVisibility::Collapsed
```

<a id="sym-896342"></a>

## FRCControllerModel::InitControlledTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 318 · function

```
void FRCControllerModel::InitControlledTypes()
```

AST · строки 318–346

```
320 Вызывает ControlledTypesAsStrings.Empty()
322 Если (const URCVirtualPropertyBase* Controller = GetVirtualProperty())
324   Объявляет — const TArray<EPropertyBagPropertyType>& ValueTypes = GetPreset()->GetControllersTypesByFieldId(Controller->FieldId);
326   Объявляет — int32 Count = 0;
327   Объявляет — TArray<FString> Types;
328   Перебор — for (const EPropertyBagPropertyType ValueType : ValueTypes)
330     Объявляет — const FText& TypeName = UEnum::GetDisplayValueAsText(ValueType);
331     Вызывает Types.AddUnique(TypeName.ToString())
333     Если (Controller->GetValueType() == ValueType)
335       Записывает в CurrentControlValueTypeIndex значение Count
338     Операция — Count++
341   Перебор — for (const FString& TypeName : Types)
343     Вызывает ControlledTypesAsStrings.Add(MakeShared<FString>(TypeName))
```

<a id="sym-896343"></a>

## FRCControllerModel::EnterDescriptionEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 348 · function

```
void FRCControllerModel::EnterDescriptionEditingMode()
```

Передаёт управление ControllerDescriptionTextBox->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает ControllerDescriptionTextBox->EnterEditingMode()
```

<a id="sym-896344"></a>

## FRCControllerModel::GetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 353 · function

```
FText FRCControllerModel::GetControllerDisplayName() const
```

AST · строки 353–360

```
355 Если (URCVirtualPropertyBase* Controller = GetVirtualProperty())
357   Возвращает FText::FromName(Controller->DisplayName)
359 Возвращает FText::GetEmpty()
```

<a id="sym-896345"></a>

## FRCControllerModel::GetControllerDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 362 · function

```
FText FRCControllerModel::GetControllerDescription() const
```

AST · строки 362–369

```
364 Если (URCVirtualPropertyBase* Controller = GetVirtualProperty())
366   Возвращает Controller->Description
368 Возвращает FText::GetEmpty()
```

<a id="sym-896346"></a>

## FRCControllerModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.cpp, строка 371 · function

```
int32 FRCControllerModel::RemoveModel()
```

AST · строки 371–398

```
373 Объявляет — URCVirtualPropertyBase* Controller = GetVirtualProperty();
375 Если (!Controller)
377   Возвращает 0
380 Объявляет — URemoteControlPreset* Preset = GetPreset();
382 Если (!Preset)
384   Возвращает 0
387 Если (GUndo)
389   Вызывает Preset->Modify()
392 Если (Preset->RemoveController(GetPropertyName()))
394   Возвращает 1
397 Возвращает 0
```

<a id="sym-896347"></a>

## FRCControllerModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 35 · prototype

```
FRCControllerModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnValueTypeChanged,URCVirtualPropertyBase *,EPropertyBagPropertyType)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValueTypeChanged,URCVirtualPropertyBase *,EPropertyBagPropertyType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-896348"></a>

## FRCControllerModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 36 · prototype

```
FRCControllerModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnValueChanged,TSharedPtr<FRCControllerModel>)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValueChanged,TSharedPtr<FRCControllerModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-896349"></a>

## FRCControllerModel::FRCControllerModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 38 · prototype

```
FRCControllerModel::FRCControllerModel(URCVirtualPropertyBase * InVirtualProperty,const TSharedRef<IDetailTreeNode> & InTreeNode,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0897.md#sym-896322)

<a id="sym-896350"></a>

## FRCControllerModel::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 40 · function

```
FName FRCControllerModel::GetModelType() const
```

AST · строки 40–43

```
42 Возвращает ControllerModelName
```

<a id="sym-896351"></a>

## FRCControllerModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 46 · prototype

```
void FRCControllerModel::Initialize()
```

[Разбор связанной реализации](symbols-0897.md#sym-896323)

Комментарий исходника

```
Called right after object construction to initialize the model (and allow using SharedThis, etc)
```

<a id="sym-896352"></a>

## FRCControllerModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 52 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896324)

Комментарий исходника

```
The widget to be rendered for this Controller
Used to represent a single row when added to the Controllers Panel List
```

<a id="sym-896353"></a>

## FRCControllerModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 54 · prototype

```
int32 FRCControllerModel::RemoveModel()
```

[Разбор связанной реализации](symbols-0897.md#sym-896346)

<a id="sym-896354"></a>

## FRCControllerModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 57 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetNameWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896325)

Комментарий исходника

```
The widget showing the Name of this Controller
```

<a id="sym-896355"></a>

## FRCControllerModel::GetDescriptionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 60 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetDescriptionWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896326)

Комментарий исходника

```
The widget showing the Description of this Controller
```

<a id="sym-896356"></a>

## FRCControllerModel::GetFieldIdWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 63 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetFieldIdWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896327)

Комментарий исходника

```
The widget showing the Field Id of this Controller
```

<a id="sym-896357"></a>

## FRCControllerModel::GetTypeSelectionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 66 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetTypeSelectionWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896328)

Комментарий исходника

```
The widget showing the Value Type selection dropdown for this Controller (used for MultiControllers)
```

<a id="sym-896358"></a>

## FRCControllerModel::GetControllerExtensionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 69 · prototype

```
TSharedRef<SWidget> FRCControllerModel::GetControllerExtensionWidget(const FName & InColumnName) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896329)

Комментарий исходника

```
The widget allowing controller columns customization
```

<a id="sym-896359"></a>

## FRCControllerModel::SetMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 75 · prototype

```
void FRCControllerModel::SetMultiController(bool bInIsMultiController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896330)

Комментарий исходника

```
Specify if this is a MultiController handling other hidden controllers.
MultiControllers will setup and show a Type Selection Widget.
```

<a id="sym-896360"></a>

## FRCControllerModel::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 78 · prototype

```
URCVirtualPropertyBase * FRCControllerModel::GetVirtualProperty() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896331)

Комментарий исходника

```
Returns the Controller (Data Model) associated with us
```

<a id="sym-896361"></a>

## FRCControllerModel::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 81 · prototype

```
const FName FRCControllerModel::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896332)

Комментарий исходника

```
Returns the Controller Name (from Virtual Property) represented by us
```

<a id="sym-896362"></a>

## FRCControllerModel::GetSelectedBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 84 · prototype

```
TSharedPtr<FRCBehaviourModel> FRCControllerModel::GetSelectedBehaviourModel() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896333)

Комментарий исходника

```
Returns the currently selected Behaviour (UI model)
```

<a id="sym-896363"></a>

## FRCControllerModel::UpdateSelectedBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 87 · prototype

```
void FRCControllerModel::UpdateSelectedBehaviourModel(TSharedPtr<FRCBehaviourModel> InModel)
```

[Разбор связанной реализации](symbols-0897.md#sym-896334)

Комментарий исходника

```
Updates our internal record of the currently selected Behaviour (UI Model)
```

<a id="sym-896364"></a>

## FRCControllerModel::EnterDescriptionEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 90 · prototype

```
void FRCControllerModel::EnterDescriptionEditingMode()
```

[Разбор связанной реализации](symbols-0897.md#sym-896343)

Комментарий исходника

```
Allows users to enter text into the Controller Name Box
```

<a id="sym-896365"></a>

## FRCControllerModel::GetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 93 · prototype

```
FText FRCControllerModel::GetControllerDisplayName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896344)

Комментарий исходника

```
User-friendly Name of the underlying Controller
```

<a id="sym-896366"></a>

## FRCControllerModel::GetControllerDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 96 · prototype

```
FText FRCControllerModel::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896345)

Комментарий исходника

```
Description of the underlying Controller
```

<a id="sym-896367"></a>

## FRCControllerModel::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 99 · function

```
FGuid FRCControllerModel::GetId() const
```

AST · строки 99–99

```
99 Возвращает Id
```

<a id="sym-896368"></a>

## FRCControllerModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 109 · prototype

```
void FRCControllerModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0897.md#sym-896335)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-896369"></a>

## FRCControllerModel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 110 · function

```
void FRCControllerModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает PostUndo(bSuccess)
```

<a id="sym-896370"></a>

## FRCControllerModel::OnControllerNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 114 · prototype

```
void FRCControllerModel::OnControllerNameCommitted(const FText & InNewControllerName,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896336)

Комментарий исходника

```
Text commit event for Controller Name text box
```

<a id="sym-896371"></a>

## FRCControllerModel::OnControllerDescriptionCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 117 · prototype

```
void FRCControllerModel::OnControllerDescriptionCommitted(const FText & InNewControllerDescription,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896337)

Комментарий исходника

```
Text commit event for Controller description text box
```

<a id="sym-896372"></a>

## FRCControllerModel::OnControllerFieldIdCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 120 · prototype

```
void FRCControllerModel::OnControllerFieldIdCommitted(const FText & InNewControllerFieldId,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896338)

Комментарий исходника

```
Text commit event for Controller FieldId text box
```

<a id="sym-896373"></a>

## FRCControllerModel::OnTextControlValueTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 123 · prototype

```
void FRCControllerModel::OnTextControlValueTypeChanged(TSharedPtr<FString,ESPMode::ThreadSafe> InControlValueTypeString,ESelectInfo::Type Arg)
```

[Разбор связанной реализации](symbols-0897.md#sym-896339)

Комментарий исходника

```
Value Type change event, in case this is a MultiController
```

<a id="sym-896374"></a>

## FRCControllerModel::OnPropertyValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 126 · prototype

```
void FRCControllerModel::OnPropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896340)

Комментарий исходника

```
Value change event
```

<a id="sym-896375"></a>

## FRCControllerModel::GetPlaceholderVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 129 · prototype

```
EVisibility FRCControllerModel::GetPlaceholderVisibility() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896341)

Комментарий исходника

```
Get the current visibility of the placeholder TextBlock widget
```

<a id="sym-896376"></a>

## FRCControllerModel::InitControlledTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerModel.h, строка 132 · prototype

```
void FRCControllerModel::InitControlledTypes()
```

[Разбор связанной реализации](symbols-0897.md#sym-896342)

Комментарий исходника

```
Initializes the list of controlled types. Used by MultiControllers
```

<a id="sym-896377"></a>

## FRCControllerPanelListItem::operator bool

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 21 · function

```
FRCControllerPanelListItem::operator bool() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ERCControllerPanelListItemType::None.

Границы Ctags · строки 21–24

```
23 Возвращает Type != ERCControllerPanelListItemType::None
```

<a id="sym-896378"></a>

## FRCControllerPanelListItem::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 26 · function

```
bool FRCControllerPanelListItem::operator ==(const FRCControllerPanelListItem & InOther) const
```

AST · строки 26–30

```
28 Возвращает Type == InOther.Type && Index == InOther.Index
```

<a id="sym-896379"></a>

## FRCControllerPanelListItem::operator <

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 32 · function

```
bool FRCControllerPanelListItem::operator <(const FRCControllerPanelListItem & InOther) const
```

AST · строки 32–44

```
34 Если (static_cast<uint8>(Type) < static_cast<uint8>(InOther.Type))
36   Возвращает true
38 Иначе
38   Если (static_cast<uint8>(Type) > static_cast<uint8>(InOther.Type))
40     Возвращает false
43 Возвращает Index < InOther.Index
```

<a id="sym-896380"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 46 · function

```
uint32 GetTypeHash(const FRCControllerPanelListItem & InItem)
```

AST · строки 46–49

```
48 Возвращает static_cast<uint32>(InItem.Index) | (1 << (32 - static_cast<uint32>(InItem.Type)))
```

<a id="sym-896381"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 83 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<FRCControllerPanelListItem> & ItemsWithGeneratedWidgets,TSet<FRCControllerPanelListItem> & SelectedItems,TMap<const U *,FRCControllerPanelListItem> & WidgetToItemMap)
```

AST · строки 83–88

```
87 Пустое тело функции.
```

<a id="sym-896382"></a>

## TListTypeTraits::IsPtrValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 90 · function

```
bool TListTypeTraits::IsPtrValid(const FRCControllerPanelListItem & InValue)
```

Результат определяет оператор != для левого операнда InValue.Type и правого операнда ERCControllerPanelListItemType::None.

AST · строки 90–93

```
92 Возвращает InValue.Type != ERCControllerPanelListItemType::None
```

<a id="sym-896383"></a>

## TListTypeTraits::ResetPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 95 · function

```
void TListTypeTraits::ResetPtr(FRCControllerPanelListItem & InValue)
```

AST · строки 95–99

```
97 Записывает в InValue.Type значение ERCControllerPanelListItemType::None
98 Записывает в InValue.Index значение INDEX_NONE
```

<a id="sym-896384"></a>

## TListTypeTraits::MakeNullPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 101 · function

```
FRCControllerPanelListItem TListTypeTraits::MakeNullPtr()
```

AST · строки 101–104

```
103 Возвращает UE::RemoteControl::UI::Private::ControllerPanelListItem::None
```

<a id="sym-896385"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 106 · function

```
FRCControllerPanelListItem TListTypeTraits::NullableItemTypeConvertToItemType(const FRCControllerPanelListItem & InValue)
```

AST · строки 106–109

```
108 Возвращает InValue
```

<a id="sym-896386"></a>

## TListTypeTraits::DebugDump

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCControllerPanelListItem.h, строка 111 · function

```
FString TListTypeTraits::DebugDump(FRCControllerPanelListItem InValue)
```

AST · строки 111–114

```
113 Возвращает FString::FromInt(static_cast<int32>(InValue.Type)) + TEXT(": ") + FString::FromInt(InValue.Index)
```

<a id="sym-896387"></a>

## FRCMultiController::FRCMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 10 · function

```
FRCMultiController::FRCMultiController(const TWeakObjectPtr<URCVirtualPropertyBase> & InController)
```

AST · строки 10–17

```
12 Если (InController.IsValid())
14   Записывает в MainControllerWeak значение InController
15   Записывает в ValueType значение InController->GetValueType()
```

<a id="sym-896388"></a>

## FRCMultiController::AddHandledController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 19 · function

```
void FRCMultiController::AddHandledController(URCVirtualPropertyBase * InController)
```

AST · строки 19–28

```
21 Если (MainControllerWeak.IsValid())
23   Если (URCController* Controller = Cast<URCController>(InController))
25     Вызывает HandledControllers.AddUnique(InController)
```

<a id="sym-896389"></a>

## FRCMultiController::SetMainController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 30 · function

```
void FRCMultiController::SetMainController(URCVirtualPropertyBase * InController)
```

AST · строки 30–34

```
32 Записывает в MainControllerWeak значение InController
33 Записывает в ValueType значение MainControllerWeak->GetValueType()
```

<a id="sym-896390"></a>

## FRCMultiController::UpdateHandledControllersValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 36 · function

```
void FRCMultiController::UpdateHandledControllersValue()
```

AST · строки 36–45

```
38 Если (MainControllerWeak.IsValid())
40   Если (const URCVirtualPropertyBase* MultiController = MainControllerWeak.Get())
42     Вызывает FRCTypeTranslator::Get()->Translate(MultiController, HandledControllers)
```

<a id="sym-896391"></a>

## FRCMultiController::GetFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 47 · function

```
FName FRCMultiController::GetFieldId() const
```

AST · строки 47–55

```
49 Если (MainControllerWeak.IsValid())
51   Возвращает MainControllerWeak->FieldId
54 Возвращает NAME_None
```

<a id="sym-896392"></a>

## FRCMultiController::GetMainControllerId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 57 · function

```
FGuid FRCMultiController::GetMainControllerId() const
```

AST · строки 57–65

```
59 Если (MainControllerWeak.IsValid())
61   Возвращает MainControllerWeak->Id
64 Возвращает FGuid()
```

<a id="sym-896393"></a>

## FRCMultiControllersState::TryToAddAsMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 67 · function

```
bool FRCMultiControllersState::TryToAddAsMultiController(URCVirtualPropertyBase * InController)
```

AST · строки 67–140

```
69 Если (!InController)
71   Возвращает false
74 Если (!InController->PresetWeakPtr.IsValid())
76   Возвращает false
79 Объявляет — const URemoteControlPreset* const Preset = InController->PresetWeakPtr.Get();
80 Объявляет — const FName& FieldId = InController->FieldId;
82 Объявляет — TArray<URCVirtualPropertyBase*> ControllersWithSameFieldId = Preset->GetControllersByFieldId(FieldId);
83 Если (ControllersWithSameFieldId.Num() > 1)
85   Если (MultiControllersMap.Contains(FieldId))
88     Возвращает false
92   Объявляет — const EPropertyBagPropertyType* FieldIdTypePtr = SelectedValueTypes.Find(FieldId);
93   Объявляет — EPropertyBagPropertyType FieldIdType;
95   Если (!FieldIdTypePtr)
98     Записывает в FieldIdType значение UE::MultiControllers::Public::GetOptimalValueTypeForFieldId(Preset, FieldId)
99     Вызывает SelectedValueTypes.Emplace(FieldId, FieldIdType)
101   Иначе
104     Записывает в FieldIdType значение *FieldIdTypePtr
108   Объявляет — const EPropertyBagPropertyType ControllerValueType = InController->GetValueType();
109   Объявляет — const TArray<EPropertyBagPropertyType>& FieldIdControlledTypes = UE::MultiControllers::Public::GetFieldIdValueTypes(Preset, FieldId);
110   Если (!FieldIdControlledTypes.Contains(FieldIdType))
114     Вызывает SelectedValueTypes.Remove(FieldId)
116   Иначе
116     Если (ControllerValueType != FieldIdType)
119       Возвращает false
123   Объявляет — FRCMultiController NewMultiController(InController);
125   Перебор — for (URCVirtualPropertyBase* ControllerToHandle : ControllersWithSameFieldId)
128     Если (ControllerToHandle->GetValueType() != InController->GetValueType())
130       Вызывает NewMultiController.AddHandledController(ControllerToHandle)
134   Вызывает MultiControllersMap.Add(FieldId, NewMultiController)
136   Возвращает true
139 Возвращает false
```

<a id="sym-896394"></a>

## FRCMultiControllersState::UpdateFieldIdValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 142 · function

```
void FRCMultiControllersState::UpdateFieldIdValueType(const FName & InFieldId,EPropertyBagPropertyType InValueType)
```

AST · строки 142–146

```
144 Вызывает SelectedValueTypes.Emplace(InFieldId, InValueType)
145 Вызывает RemoveMultiController(InFieldId)
```

<a id="sym-896395"></a>

## FRCMultiControllersState::GetCurrentType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 148 · function

```
EPropertyBagPropertyType FRCMultiControllersState::GetCurrentType(const FName & InFieldId)
```

AST · строки 148–156

```
150 Если (const EPropertyBagPropertyType* const ValueTypePtr = SelectedValueTypes.Find(InFieldId))
152   Возвращает *ValueTypePtr
155 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-896396"></a>

## FRCMultiControllersState::GetMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 158 · function

```
FRCMultiController FRCMultiControllersState::GetMultiController(const FName & InFieldId)
```

AST · строки 158–166

```
160 Если (const FRCMultiController* const MultiController = MultiControllersMap.Find(InFieldId))
162   Возвращает *MultiController
165 Возвращает FRCMultiController(nullptr)
```

<a id="sym-896397"></a>

## FRCMultiControllersState::ResetMultiControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 168 · function

```
void FRCMultiControllersState::ResetMultiControllers()
```

Передаёт управление MultiControllersMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает MultiControllersMap.Empty()
```

<a id="sym-896398"></a>

## FRCMultiControllersState::ResetSelectedValueTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 173 · function

```
void FRCMultiControllersState::ResetSelectedValueTypes()
```

Передаёт управление SelectedValueTypes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает SelectedValueTypes.Empty()
```

<a id="sym-896399"></a>

## FRCMultiControllersState::RemoveMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 178 · function

```
void FRCMultiControllersState::RemoveMultiController(const FName & InFieldId)
```

AST · строки 178–184

```
180 Если (MultiControllersMap.Contains(InFieldId))
182   Вызывает MultiControllersMap.Remove(InFieldId)
```

<a id="sym-896400"></a>

## UE::MultiControllers::Public::GetOptimalValueTypeForFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 186 · function

```
EPropertyBagPropertyType UE::MultiControllers::Public::GetOptimalValueTypeForFieldId(const URemoteControlPreset * InPreset,const FName & InFieldId)
```

Границы Ctags · строки 186–197

```
188 Объявляет — EPropertyBagPropertyType OptimalType = EPropertyBagPropertyType::Bool;
190 Если (InPreset)
192   Объявляет — const TArray<EPropertyBagPropertyType>& ValueTypes = InPreset->GetControllersTypesByFieldId(InFieldId);
193   Записывает в OptimalType значение FRCTypeTranslator::Get()->GetOptimalValueType(ValueTypes)
196 Возвращает OptimalType
```

<a id="sym-896401"></a>

## UE::MultiControllers::Public::GetFieldIdValueTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.cpp, строка 199 · function

```
TArray<EPropertyBagPropertyType> UE::MultiControllers::Public::GetFieldIdValueTypes(const URemoteControlPreset * InPreset,const FName & InFieldId)
```

Границы Ctags · строки 199–215

```
201 Если (!InPreset)
203   Возвращает {}
206 Объявляет — TArray<EPropertyBagPropertyType> ValueTypes;
207 Объявляет — const TArray<URCVirtualPropertyBase*>& Controllers = InPreset->GetControllersByFieldId(InFieldId);
209 Перебор — for (const URCVirtualPropertyBase* Controller : Controllers)
211   Вызывает ValueTypes.Add(Controller->GetValueType())
214 Возвращает ValueTypes
```

<a id="sym-896402"></a>

## FRCMultiController::FRCMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 18 · prototype

```
FRCMultiController::FRCMultiController(const TWeakObjectPtr<URCVirtualPropertyBase> & InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896387)

<a id="sym-896403"></a>

## FRCMultiController::SetMainController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 21 · prototype

```
void FRCMultiController::SetMainController(URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896389)

Комментарий исходника

```
Sets the provided controller as the MainController, which will drive other Handled Controllers
```

<a id="sym-896404"></a>

## FRCMultiController::AddHandledController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 24 · prototype

```
void FRCMultiController::AddHandledController(URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896388)

Комментарий исходника

```
Adds a controller to the list of Handled Controllers managed by the MainController of this MultiController setup
```

<a id="sym-896405"></a>

## FRCMultiController::UpdateHandledControllersValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 27 · prototype

```
void FRCMultiController::UpdateHandledControllersValue()
```

[Разбор связанной реализации](symbols-0897.md#sym-896390)

Комментарий исходника

```
Goes through each Handled Controller, and tries to update its value based on the current value of the MainController
```

<a id="sym-896406"></a>

## FRCMultiController::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 30 · function

```
bool FRCMultiController::IsValid() const
```

Возвращает результат MainControllerWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает MainControllerWeak.IsValid()
```

<a id="sym-896407"></a>

## FRCMultiController::GetFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 33 · prototype

```
FName FRCMultiController::GetFieldId() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896391)

Комментарий исходника

```
Returns the Field Id this MultiController is associated with
```

<a id="sym-896408"></a>

## FRCMultiController::GetMainControllerId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 36 · prototype

```
FGuid FRCMultiController::GetMainControllerId() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896392)

Комментарий исходника

```
Return the Id of the MainController
```

<a id="sym-896409"></a>

## FRCMultiController::GetValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 39 · function

```
EPropertyBagPropertyType FRCMultiController::GetValueType() const
```

AST · строки 39–39

```
39 Возвращает ValueType
```

<a id="sym-896410"></a>

## FRCMultiControllersState::TryToAddAsMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 53 · prototype

```
bool FRCMultiControllersState::TryToAddAsMultiController(URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896393)

<a id="sym-896411"></a>

## FRCMultiControllersState::GetCurrentType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 55 · prototype

```
EPropertyBagPropertyType FRCMultiControllersState::GetCurrentType(const FName & InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896395)

<a id="sym-896412"></a>

## FRCMultiControllersState::GetMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 56 · prototype

```
FRCMultiController FRCMultiControllersState::GetMultiController(const FName & InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896396)

<a id="sym-896413"></a>

## FRCMultiControllersState::UpdateFieldIdValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 62 · prototype

```
void FRCMultiControllersState::UpdateFieldIdValueType(const FName & InFieldId,EPropertyBagPropertyType InValueType)
```

[Разбор связанной реализации](symbols-0897.md#sym-896394)

Комментарий исходника

```
Calling this function will overwrite the currently selected type for the specified field id.
FRCMultiControllersState will then be in an invalid state, so it will require the hosting ControllerPanelList to call Reset()
```

<a id="sym-896414"></a>

## FRCMultiControllersState::ResetMultiControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 65 · prototype

```
void FRCMultiControllersState::ResetMultiControllers()
```

[Разбор связанной реализации](symbols-0897.md#sym-896397)

Комментарий исходника

```
Empties the internal map referencing the handled MultiControllers
```

<a id="sym-896415"></a>

## FRCMultiControllersState::ResetSelectedValueTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 68 · prototype

```
void FRCMultiControllersState::ResetSelectedValueTypes()
```

[Разбор связанной реализации](symbols-0897.md#sym-896398)

Комментарий исходника

```
Empties the internal map used to store the currently selected value type for each Field Id
```

<a id="sym-896416"></a>

## FRCMultiControllersState::RemoveMultiController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 71 · prototype

```
void FRCMultiControllersState::RemoveMultiController(const FName & InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896399)

Комментарий исходника

```
Removes the MultiController associated with the specified Field Id
```

<a id="sym-896417"></a>

## UE::MultiControllers::Public::GetOptimalValueTypeForFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 84 · prototype

```
EPropertyBagPropertyType UE::MultiControllers::Public::GetOptimalValueTypeForFieldId(const URemoteControlPreset * InPreset,const FName & InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896400)

Комментарий исходника

```
Returns the optimal value type for the specified Field Id
```

<a id="sym-896418"></a>

## UE::MultiControllers::Public::GetFieldIdValueTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/RCMultiController.h, строка 87 · prototype

```
TArray<EPropertyBagPropertyType> UE::MultiControllers::Public::GetFieldIdValueTypes(const URemoteControlPreset * InPreset,const FName & InFieldId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896401)

Комментарий исходника

```
Returns a list of all the Value Types currently associated to the specified Field Id
```

<a id="sym-896419"></a>

## SRCControllerPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 53 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCControllerPanel::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

AST · строки 53–101

```
55 Вызывает SRCLogicPanelBase::Construct(SRCLogicPanelBase::FArguments(), InPanel)
57 Записывает в bIsInLiveMode значение InArgs._LiveMode
59 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
62 Объявляет — TSharedPtr<SRCMinorPanel> ControllerDockPanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("ControllersLabel", "Controller")) .EnableFooter(false) [ SAssignNew(ControllerPanelList, SRCControllerPanelList, SharedThis(this), InPanel) ];
70 Объявляет — const TSharedRef<SWidget> AddNewControllerButton = SNew(SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Controller"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([this]() { return !bIsInLiveMode.Get(); }) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] .OnGetMenuContent(this, &SRCControllerPanel::GetControllerMenuContentWidget);
93 Вызывает ControllerDockPanel->AddHeaderToolbarItem(EToolbar::Left, AddNewControllerButton)
94 Вызывает ControllerDockPanel->AddHeaderToolbarItem(EToolbar::Right, GetMultiControllerSwitchWidget())
96 Операция — ChildSlot .Padding(RCPanelStyle->PanelPadding) [ ControllerDockPanel.ToSharedRef() ]
```

<a id="sym-896420"></a>

## SRCControllerPanel::Construct::__anon58e44b000102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 74 · function

```
SRCControllerPanel::Construct::__anon58e44b000102()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Возвращает !bIsInLiveMode.Get()
```

<a id="sym-896421"></a>

## SRCControllerPanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 103 · function

```
void SRCControllerPanel::Refresh()
```

AST · строки 103–109

```
105 Если (ControllerPanelList.IsValid())
107   Вызывает ControllerPanelList->Reset()
```

<a id="sym-896422"></a>

## SRCControllerPanel::GetPropertyInfoForCustomType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 113 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION UE::RemoteControl::UI::Private::FRCControllerPropertyInfo SRCControllerPanel::GetPropertyInfoForCustomType(const FName & InType)
```

AST · строки 113–127

```
115 Объявляет — using namespace UE::RemoteControl::UI::Private;
117 Объявляет — FRCControllerPropertyInfo PropertyInfo;
118 Объявляет — const EPropertyBagPropertyType CustomControllerType = UE::RCCustomControllers::GetCustomControllerType(InType);
120 Если (CustomControllerType != EPropertyBagPropertyType::None)
122   Записывает в PropertyInfo.Type значение CustomControllerType
123   Записывает в PropertyInfo.CustomMetaData значение UE::RCCustomControllers::GetCustomControllerMetaData(InType.ToString())
126 Возвращает PropertyInfo
```

<a id="sym-896423"></a>

## GetBaseStructForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 129 · function

```
UObject * GetBaseStructForType(FName StructType)
```

AST · строки 129–151

```
131 Если (StructType == NAME_Vector)
133   Возвращает TBaseStructure<FVector>::Get()
135 Иначе
135   Если (StructType == NAME_Vector2D)
137     Возвращает TBaseStructure<FVector2d>::Get()
139   Иначе
139     Если (StructType == NAME_Color)
141       Возвращает TBaseStructure<FColor>::Get()
143     Иначе
143       Если (StructType == NAME_Rotator)
145         Возвращает TBaseStructure<FRotator>::Get()
148 Вызывает ensureMsgf(false, TEXT("Found unsupported struct type %s in config."), *StructType.ToString())
150 Возвращает nullptr
```

<a id="sym-896424"></a>

## SRCControllerPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 153 · function

```
bool SRCControllerPanel::IsListFocused() const
```

Возвращает результат ControllerPanelList->IsListFocused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает ControllerPanelList->IsListFocused()
```

<a id="sym-896425"></a>

## SRCControllerPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 158 · function

```
void SRCControllerPanel::DeleteSelectedPanelItems()
```

AST · строки 158–164

```
160 Если (ControllerPanelList)
162   Вызывает ControllerPanelList->DeleteSelectedPanelItems()
```

<a id="sym-896426"></a>

## SRCControllerPanel::CanDuplicateItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 166 · function

```
bool SRCControllerPanel::CanDuplicateItems() const
```

AST · строки 166–177

```
168 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
170   Если (LogicItem->GetModelType() == FRCControllerModel::ControllerModelName)
172     Возвращает true
176 Возвращает false
```

<a id="sym-896427"></a>

## SRCControllerPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 179 · function

```
void SRCControllerPanel::DuplicateSelectedPanelItems()
```

AST · строки 179–194

```
181 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
183   Если (LogicItem->GetModelType() == FRCControllerModel::ControllerModelName)
185     Если (const TSharedPtr<FRCControllerModel>& ControllerItem = StaticCastSharedPtr<FRCControllerModel>(LogicItem))
187       Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
189         Вызывает DuplicateController(Controller)
```

<a id="sym-896428"></a>

## SRCControllerPanel::CanCopyItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 196 · function

```
bool SRCControllerPanel::CanCopyItems() const
```

AST · строки 196–207

```
198 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
200   Если (LogicItem->GetModelType() == FRCControllerModel::ControllerModelName)
202     Возвращает true
206 Возвращает false
```

<a id="sym-896429"></a>

## SRCControllerPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 209 · function

```
void SRCControllerPanel::CopySelectedPanelItems()
```

AST · строки 209–233

```
211 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
213   Объявляет — TArray<UObject*> ItemsToCopy;
214   Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>> LogicItems = GetSelectedLogicItems();
215   Вызывает ItemsToCopy.Reserve(LogicItems.Num())
217   Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : LogicItems)
219     Если (LogicItem->GetModelType() == FRCControllerModel::ControllerModelName)
221       Если (const TSharedPtr<FRCControllerModel>& ControllerItem = StaticCastSharedPtr<FRCControllerModel>(LogicItem))
223         Если (URCController* Controller = Cast<URCController>(ControllerItem->GetVirtualProperty()))
225           Вызывает ItemsToCopy.Add(Controller)
231   Вызывает RemoteControlPanel->SetLogicClipboardItems(ItemsToCopy, SharedThis(this))
```

<a id="sym-896430"></a>

## SRCControllerPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 235 · function

```
void SRCControllerPanel::PasteItemsFromClipboard()
```

AST · строки 235–250

```
237 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
239   Если (RemoteControlPanel->LogicClipboardItemSource == SharedThis(this))
241     Перебор — for (UObject* LogicClipboardItem : RemoteControlPanel->GetLogicClipboardItems())
243       Если (URCController* Controller = Cast<URCController>(LogicClipboardItem))
245         Вызывает DuplicateController(Controller)
```

<a id="sym-896431"></a>

## SRCControllerPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 252 · function

```
FText SRCControllerPanel::GetPasteItemMenuEntrySuffix()
```

AST · строки 252–276

```
254 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
257   Если (ensure(RemoteControlPanel->LogicClipboardItemSource == SharedThis(this)))
259     Объявляет — TArray<UObject*> LogicClipboardItems = RemoteControlPanel->GetLogicClipboardItems();
261     Если (LogicClipboardItems.Num() > 0)
263       Если (const URCController* Controller = Cast<URCController>(LogicClipboardItems[0]))
265         Если (LogicClipboardItems.Num() > 1)
267           Возвращает FText::Format(LOCTEXT("ControllerPanelPasteMenuMultiEntrySuffix", "Controller {0} and {1} other(s)"), FText::FromName(Controller->DisplayName), (LogicClipboardItems.Num() - 1))
269         Возвращает FText::Format(LOCTEXT("ControllerPanelPasteMenuEntrySuffix", "Controller {0}"), FText::FromName(Controller->DisplayName))
275 Возвращает FText::GetEmpty()
```

<a id="sym-896432"></a>

## SRCControllerPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 278 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCControllerPanel::GetSelectedLogicItems() const
```

AST · строки 278–286

```
280 Если (ControllerPanelList)
282   Возвращает ControllerPanelList->GetSelectedLogicItems()
285 Возвращает {}
```

<a id="sym-896433"></a>

## SRCControllerPanel::GetSelectedControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 288 · function

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanel::GetSelectedControllers() const
```

AST · строки 288–304

```
290 Объявляет — TArray<TSharedPtr<FRCLogicModeBase>> SelectedLogicModes = GetSelectedLogicItems();
292 Объявляет — TArray<TSharedPtr<FRCControllerModel>> SelectedControllers;
293 Вызывает SelectedControllers.Reserve(SelectedLogicModes.Num())
295 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicMode : SelectedLogicModes)
297   Если (LogicMode.IsValid() && LogicMode->GetModelType() == FRCControllerModel::ControllerModelName)
299     Вызывает SelectedControllers.Add(StaticCastSharedPtr<FRCControllerModel>(LogicMode))
303 Возвращает SelectedControllers
```

<a id="sym-896434"></a>

## SRCControllerPanel::NumControllerItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 306 · function

```
int32 SRCControllerPanel::NumControllerItems() const
```

AST · строки 306–313

```
308 Если (ControllerPanelList.IsValid())
310   Возвращает ControllerPanelList->NumControllerItems()
312 Возвращает INDEX_NONE
```

<a id="sym-896435"></a>

## SRCControllerPanel::DuplicateController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 315 · function

```
void SRCControllerPanel::DuplicateController(URCController * InController)
```

AST · строки 315–331

```
317 Если (!ensure(InController))
319   Завершает вызов без значения
322 Если (URemoteControlPreset* Preset = GetPreset())
324   Если (URCController* NewController = Cast<URCController>(Preset->DuplicateController(InController)))
326     Вызывает NewController->SetDisplayIndex(Preset->GetNextControllerDisplayIndex())
328     Вызывает ControllerPanelList->RequestRefresh()
```

<a id="sym-896436"></a>

## SRCControllerPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 333 · function

```
FReply SRCControllerPanel::RequestDeleteSelectedItem()
```

AST · строки 333–350

```
335 Если (!ControllerPanelList.IsValid())
337   Возвращает FReply::Unhandled()
340 Объявляет — const FText WarningMessage = LOCTEXT("DeleteSelectedItemlWarning", "Delete the selected Controller?");
342 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
344 Если (UserResponse == EAppReturnType::Yes)
346   Вызывает DeleteSelectedPanelItems()
349 Возвращает FReply::Handled()
```

<a id="sym-896437"></a>

## SRCControllerPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 352 · function

```
FReply SRCControllerPanel::RequestDeleteAllItems()
```

AST · строки 352–369

```
354 Если (!ControllerPanelList.IsValid())
356   Возвращает FReply::Unhandled()
359 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("DeleteAllWarning", "You are about to delete {0} controllers. Are you sure you want to proceed?"), ControllerPanelList->Num());
361 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
363 Если (UserResponse == EAppReturnType::Yes)
365   Возвращает OnClickEmptyButton()
368 Возвращает FReply::Handled()
```

<a id="sym-896438"></a>

## SRCControllerPanel::OnToggleMultiControllersMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 371 · function

```
void SRCControllerPanel::OnToggleMultiControllersMode(ECheckBoxState CheckBoxState)
```

AST · строки 371–392

```
373 Выбор ветви — switch (CheckBoxState)
375   Ветка ECheckBoxState::Unchecked
376     Записывает в bIsMultiControllerMode значение false
377     Выходит из ближайшего цикла или switch — break;
379   Ветка ECheckBoxState::Checked
380     Записывает в bIsMultiControllerMode значение true
381     Выходит из ближайшего цикла или switch — break;
383   Ветка ECheckBoxState::Undetermined
384     Записывает в bIsMultiControllerMode значение false
385     Выходит из ближайшего цикла или switch — break;
388 Если (ControllerPanelList.IsValid())
390   Вызывает ControllerPanelList->SetMultiControllerMode(bIsMultiControllerMode)
```

<a id="sym-896439"></a>

## SRCControllerPanel::GetMultiControllerSwitchVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 394 · function

```
EVisibility SRCControllerPanel::GetMultiControllerSwitchVisibility() const
```

AST · строки 394–409

```
396 Если (const URemoteControlPreset* const Preset = GetPreset())
398   Объявляет — const int32 NoFieldIdControllersNum = Preset->GetControllersByFieldId(NAME_None).Num();
401   Если (NoFieldIdControllersNum == Preset->GetNumControllers())
403     Возвращает EVisibility::Collapsed
408 Возвращает EVisibility::Visible
```

<a id="sym-896440"></a>

## SRCControllerPanel::GetControllerMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 411 · function

```
TSharedRef<SWidget> SRCControllerPanel::GetControllerMenuContentWidget() const
```

AST · строки 411–650

```
413 Объявляет — using namespace UE::RemoteControl::UI::Private;
415 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
416 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
418 Вызывает MenuBuilder.BeginSection("Types", LOCTEXT("Types", "Types"))
420 Объявляет — TArray<TPair<EPropertyBagPropertyType, FRCControllerPropertyInfo>> VirtualPropertyFieldClassNames;
423 Объявляет — const URemoteControlLogicConfig* RCLogicConfig = GetDefault<URemoteControlLogicConfig>();
424 Перебор — for (const EPropertyBagPropertyType ControllerType : RCLogicConfig->SupportedControllerTypes)
426   Если (ControllerType == EPropertyBagPropertyType::Struct)
428     Перебор — for (const FName& StructType : RCLogicConfig->SupportedControllerStructTypes)
430       Объявляет — UObject* ValueTypeObject = GetBaseStructForType(StructType);
431       Если (ensure(ValueTypeObject))
433         Объявляет — FRCControllerPropertyInfo PropertyInfo(ValueTypeObject);
434         Вызывает VirtualPropertyFieldClassNames.Add({ ControllerType, PropertyInfo })
438   Иначе
438     Если (ControllerType == EPropertyBagPropertyType::Object)
440       Перебор — for (const FName& ObjectType : RCLogicConfig->SupportedControllerObjectClassPaths)
442         Объявляет — FSoftClassPath ClassPath(ObjectType.ToString());
443         Объявляет — UObject* ValueTypeObject = ClassPath.TryLoad();
445         Если (ensure(ValueTypeObject))
447           Объявляет — FRCControllerPropertyInfo PropertyInfo(ValueTypeObject);
448           Вызывает VirtualPropertyFieldClassNames.Add({ ControllerType, PropertyInfo })
452     Иначе
452       Если (ControllerType == EPropertyBagPropertyType::Enum)
455         Переходит к следующей итерации — continue;
457       Иначе
459         Вызывает VirtualPropertyFieldClassNames.Add({ ControllerType, nullptr })
463 Перебор — for (const FName& CustomType : RCLogicConfig->SupportedControllerCustomTypes)
465   Объявляет — FRCControllerPropertyInfo PropertyInfo = GetPropertyInfoForCustomType(CustomType);
466   Вызывает VirtualPropertyFieldClassNames.Add({ PropertyInfo.Type, PropertyInfo })
470 Перебор — for (const TPair<EPropertyBagPropertyType, FRCControllerPropertyInfo>& Pair : VirtualPropertyFieldClassNames)
472   Объявляет — const EPropertyBagPropertyType Type = Pair.Key;
473   Объявляет — const FRCControllerPropertyInfo& PropertyInfo = Pair.Value;
474   Объявляет — UObject* ValueTypeObject = PropertyInfo.ValueTypeObject;
477   Объявляет — FName DefaultName;
479   Объявляет — const FName& CustomNameKey = UE::RCCustomControllers::CustomControllerNameKey;
482   Если (PropertyInfo.CustomMetaData.Contains(CustomNameKey))
484     Записывает в DefaultName значение FName(PropertyInfo.CustomMetaData[CustomNameKey])
486   Иначе
488     Записывает в DefaultName значение URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName(Type, ValueTypeObject)
492   Объявляет — FLinearColor TypeColor = FColor::White;
495   Объявляет — FInstancedPropertyBag Bag;
496   Вызывает Bag.AddProperty(DefaultName, Type, ValueTypeObject)
497   Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(DefaultName);
498   Если (!ensure(BagPropertyDesc))
500     Переходит к следующей итерации — continue;
504   Объявляет — TSharedRef<SWidget> MenuItemWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ UE::RCUIHelpers::GetTypeColorWidget(BagPropertyDesc->CachedProperty) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromName(DefaultName)) ];
521   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCControllerPanel::OnAddControllerClicked, Type, PropertyInfo));
522   Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget)
525 Объявляет — using namespace UE::RCCustomControllers;
527 Объявляет — const UGraphEditorSettings* GraphEditorSettings = GetDefault<UGraphEditorSettings>();
531 Объявляет — const FText ButtonName = LOCTEXT("StatelessEvent", "Event");
533 Объявляет — TSharedRef<SWidget> MenuItemWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ UE::RCUIHelpers::GetTypeColorWidget(GraphEditorSettings->DelegatePinTypeColor, ButtonName) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.f)) [ SNew(STextBlock) .Text(ButtonName) ];
550 Объявляет — FRCControllerPropertyInfo ButtonPropertyInfo;
551 Записывает в ButtonPropertyInfo.Type значение EPropertyBagPropertyType::Struct
552 Записывает в ButtonPropertyInfo.ValueTypeObject значение FRCStatelessEventController::StaticStruct()
553 Вызывает ButtonPropertyInfo.CustomMetaData.Add(CustomControllerNameKey, CustomStatelessEventControllerName)
555 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCControllerPanel::OnAddControllerClicked, ButtonPropertyInfo.Type, ButtonPropertyInfo));
556 Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget)
561 Объявляет — const FText EnumsName = LOCTEXT("Enums", "Enums");
564 Объявляет — TSharedRef<SWidget> MenuItemWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ UE::RCUIHelpers::GetTypeColorWidget(GraphEditorSettings->BytePinTypeColor, EnumsName) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.f)) [ SNew(STextBlock) .Text(EnumsName) ];
581 Объявляет — FNewMenuDelegate Delegate = FNewMenuDelegate::CreateSP(this, &SRCControllerPanel::GetControllerMenuEnumContentWidget);
582 Вызывает MenuBuilder.AddSubMenu(MenuItemWidget, Delegate)
588 Объявляет — const FText StringListName = LOCTEXT("StringList", "String List");
590 Объявляет — TSharedRef<SWidget> MenuItemWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ UE::RCUIHelpers::GetTypeColorWidget(GraphEditorSettings->StringPinTypeColor, StringListName) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.f)) [ SNew(STextBlock) .Text(StringListName) ];
607 Объявляет — using namespace UE::RCCustomControllers;
609 Объявляет — FRCControllerPropertyInfo PropertyInfo;
610 Записывает в PropertyInfo.Type значение EPropertyBagPropertyType::String
611 Вызывает PropertyInfo.CustomMetaData.Add(CustomControllerNameKey, CustomStringListControllerName)
612 Вызывает PropertyInfo.CustomMetaData.Add(StringListControllerEntriesName, "New Entry")
614 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCControllerPanel::OnAddControllerClicked, PropertyInfo.Type, PropertyInfo));
615 Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget)
618 Вызывает MenuBuilder.EndSection()
620 Вызывает MenuBuilder.BeginSection("Other", LOCTEXT("Other", "Other"))
624 Объявляет — const FText CategoryName = LOCTEXT("Category", "Category");
626 Объявляет — TSharedRef<SWidget> MenuItemWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ UE::RCUIHelpers::GetTypeColorWidget(GraphEditorSettings->Int64PinTypeColor, CategoryName) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.f)) [ SNew(STextBlock) .Text(CategoryName) ];
643 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCControllerPanel::OnAddCategoryClicked));
644 Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget)
647 Вызывает MenuBuilder.EndSection()
649 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-896441"></a>

## SRCControllerPanel::GetControllerMenuStructContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 652 · function

```
void SRCControllerPanel::GetControllerMenuStructContentWidget(FMenuBuilder & InMenuBuilder) const
```

AST · строки 652–718

```
655 Объявляет — TArray<UScriptStruct*> Structs;
656 Вызывает Structs.Reserve(1000)
658 Объявляет — const URemoteControlLogicConfig* RCLogicConfig = GetDefault<URemoteControlLogicConfig>();
660 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
662 Перебор — for (UScriptStruct* Struct : TObjectRange<UScriptStruct>())
664   Если (Struct->HasAnyFlags(RF_ClassDefaultObject | RF_MirroredGarbage | RF_NewerVersionExists))
666     Переходит к следующей итерации — continue;
670   Если (RCLogicConfig->SupportedControllerStructTypes.Contains(Struct->GetFName()))
672     Переходит к следующей итерации — continue;
675   Объявляет — bool bHasEditableField = false;
677   Перебор — for (FProperty* Property : TFieldRange<FProperty>(Struct, EFieldIterationFlags::IncludeSuper))
679     Если (Property->HasAllPropertyFlags(CPF_Edit | CPF_BlueprintVisible))
681       Записывает в bHasEditableField значение true
682       Выходит из ближайшего цикла или switch — break;
686   Если (!bHasEditableField)
688     Переходит к следующей итерации — continue;
691   Вызывает Structs.Add(Struct)
694 Вызывает Structs.Sort( [](const UScriptStruct& A, const UScriptStruct& B) { return A.GetName() < B.GetName(); } )
701 Объявляет — using namespace UE::RemoteControl::UI::Private;
703 Объявляет — TArray<TSharedPtr<FRCControllerPropertyInfo>> Types;
704 Вызывает Types.Reserve(Structs.Num())
706 Перебор — for (UScriptStruct* Struct : Structs)
708   Объявляет — TSharedPtr<FRCControllerPropertyInfo>& Type = Types.Add_GetRef(MakeShared<FRCControllerPropertyInfo>(Struct));
709   Записывает в Type->Type значение EPropertyBagPropertyType::Struct
712 Вызывает InMenuBuilder.AddWidget( SNew(SRCControllerTypeSelector, Types) .OnTypeSelected(FRCControllerTypeBase::FOnTypeSelected::CreateSP(this, &SRCControllerPanel::OnAddControllerSelected)), FText::GetEmpty(), /* No Indent */ false )
```

<a id="sym-896442"></a>

## SRCControllerPanel::GetControllerMenuStructContentWidget::__anon58e44b000202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 696 · function

```
SRCControllerPanel::GetControllerMenuStructContentWidget::__anon58e44b000202(const UScriptStruct& A, const UScriptStruct& B)
```

Лямбда AST · строки 696–698

```
695 Захват лямбды — []
697 Возвращает A.GetName() < B.GetName()
```

<a id="sym-896443"></a>

## SRCControllerPanel::GetControllerMenuEnumContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 720 · function

```
void SRCControllerPanel::GetControllerMenuEnumContentWidget(FMenuBuilder & InMenuBuilder) const
```

AST · строки 720–764

```
723 Объявляет — TArray<UEnum*> Enums;
724 Вызывает Enums.Reserve(5000)
726 Объявляет — const URemoteControlLogicConfig* RCLogicConfig = GetDefault<URemoteControlLogicConfig>();
728 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
730 Перебор — for (UEnum* Enum : TObjectRange<UEnum>())
732   Если (Enum->HasAnyFlags(RF_ClassDefaultObject | RF_MirroredGarbage | RF_NewerVersionExists))
734     Переходит к следующей итерации — continue;
737   Вызывает Enums.Add(Enum)
740 Вызывает Enums.Sort( [](const UEnum& A, const UEnum& B) { return A.GetName() < B.GetName(); } )
747 Объявляет — using namespace UE::RemoteControl::UI::Private;
749 Объявляет — TArray<TSharedPtr<FRCControllerPropertyInfo>> Types;
750 Вызывает Types.Reserve(Enums.Num())
752 Перебор — for (UEnum* Enum : Enums)
754   Объявляет — TSharedPtr<FRCControllerPropertyInfo>& Type = Types.Add_GetRef(MakeShared<FRCControllerPropertyInfo>(Enum));
755   Записывает в Type->Type значение EPropertyBagPropertyType::Enum
758 Вызывает InMenuBuilder.AddWidget( SNew(SRCControllerTypeSelector, Types) .OnTypeSelected(FRCControllerTypeBase::FOnTypeSelected::CreateSP(this, &SRCControllerPanel::OnAddControllerSelected)), FText::GetEmpty(), /* No Indent */ false )
```

<a id="sym-896444"></a>

## SRCControllerPanel::GetControllerMenuEnumContentWidget::__anon58e44b000302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 742 · function

```
SRCControllerPanel::GetControllerMenuEnumContentWidget::__anon58e44b000302(const UEnum& A, const UEnum& B)
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — []
743 Возвращает A.GetName() < B.GetName()
```

<a id="sym-896445"></a>

## SRCControllerPanel::GetMultiControllerSwitchWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 766 · function

```
TSharedRef<SWidget> SRCControllerPanel::GetMultiControllerSwitchWidget()
```

AST · строки 766–786

```
768 Объявляет — const FText& SwitchTooltipText = LOCTEXT("MultiControllerModeSwitchTooltip", "Enable/Disable MultiController Mode.\nWhen enabled, the Controllers list will only show one Controller per Field Id.");
770 Возвращает SNew(SCheckBox) .Visibility(this, &SRCControllerPanel::GetMultiControllerSwitchVisibility) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Toggle MultiController Mode"))) .ToolTipText(SwitchTooltipText) .HAlign(HAlign_Center) .Style(&RCPanelStyle->ToggleButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .IsChecked_Lambda([this]() { return bIsMultiControllerMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SRCControllerPanel::OnToggleMultiControllersMode) [ SNew(STextBlock) .Text(LOCTEXT("MultiControllersModeSwitchLabel", "Multi")) .Justification(ETextJustify::Center) .TextStyle(&RCPanelStyle->PanelTextStyle) ]
```

<a id="sym-896446"></a>

## SRCControllerPanel::GetMultiControllerSwitchWidget::__anon58e44b000402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 778 · function

```
SRCControllerPanel::GetMultiControllerSwitchWidget::__anon58e44b000402()
```

Лямбда AST · строки 778–778

```
778 Захват лямбды — [this]
778 Возвращает bIsMultiControllerMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-896447"></a>

## SRCControllerPanel::OnAddControllerClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 788 · function

```
void SRCControllerPanel::OnAddControllerClicked(const EPropertyBagPropertyType InValueType,const UE::RemoteControl::UI::Private::FRCControllerPropertyInfo InControllerPropertyInfo) const
```

AST · строки 788–791

```
790 Вызывает OnAddControllerClicked(InValueType, InControllerPropertyInfo, URCController::StaticClass())
```

<a id="sym-896448"></a>

## SRCControllerPanel::OnAddControllerClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 793 · function

```
void SRCControllerPanel::OnAddControllerClicked(const EPropertyBagPropertyType InValueType,const UE::RemoteControl::UI::Private::FRCControllerPropertyInfo InControllerPropertyInfo,TSubclassOf<URCController> InControllerClass) const
```

AST · строки 793–851

```
796 Объявляет — URemoteControlPreset* Preset = GetPreset();
798 Если (!Preset)
800   Завершает вызов без значения
803 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddController", "Add Controller"));
804 Вызывает Preset->Modify()
806 Объявляет — using namespace UE::RemoteControl::UI::Private;
808 Объявляет — URCVirtualPropertyInContainer* NewVirtualProperty = Preset->AddController(URCController::StaticClass(), InValueType, InControllerPropertyInfo.ValueTypeObject, NAME_None);
810 Если (!NewVirtualProperty)
812   Завершает вызов без значения
815 Если (!Preset->NewControllerCategory.IsEmpty())
817   Вызывает NewVirtualProperty->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, Preset->NewControllerCategory)
822 Перебор — for (const TPair<FName, FString>& Pair : InControllerPropertyInfo.CustomMetaData)
824   Если (Pair.Key != FRCControllerPropertyInfo::InitialDescriptionName)
826     Вызывает NewVirtualProperty->SetMetadataValue(Pair.Key, Pair.Value)
831 Если (UE::RCCustomControllers::IsCustomController(NewVirtualProperty))
833   Объявляет — const FName& NewControllerName = UE::RCCustomControllers::GetUniqueNameForController(NewVirtualProperty);
834   Записывает в NewVirtualProperty->DisplayName значение NewControllerName
837 Если (const FString* InitialDescription = InControllerPropertyInfo.CustomMetaData.Find(FRCControllerPropertyInfo::InitialDescriptionName))
839   Если (!InitialDescription->IsEmpty())
841     Записывает в NewVirtualProperty->Description значение FText::FromString(*InitialDescription)
845 Записывает в NewVirtualProperty->DisplayIndex значение Preset->GetNextControllerDisplayIndex()
848 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel();
849 Вызывает check(RemoteControlPanel)
850 Вызывает RemoteControlPanel->OnControllerAdded.Broadcast(NewVirtualProperty->PropertyName)
```

<a id="sym-896449"></a>

## SRCControllerPanel::OnAddCategoryClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 853 · function

```
void SRCControllerPanel::OnAddCategoryClicked() const
```

AST · строки 853–883

```
856 Объявляет — URemoteControlPreset* Preset = GetPreset();
858 Если (!Preset)
860   Завершает вызов без значения
863 Объявляет — URCVirtualPropertyContainerBase* ControllerContainer = Preset->GetControllerContainer();
865 Если (!ControllerContainer)
867   Завершает вызов без значения
870 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddCategory", "Add Category"));
871 Вызывает ControllerContainer->Modify()
873 Объявляет — FRCVirtualPropertyCategory& NewCategory = ControllerContainer->Categories.AddDefaulted_GetRef();
874 Записывает в NewCategory.Id значение FGuid::NewGuid()
875 Записывает в NewCategory.Name значение LOCTEXT("NewCategory", "New Category")
877 Записывает в NewCategory.DisplayIndex значение Preset->GetNextControllerDisplayIndex()
880 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel();
881 Вызывает check(RemoteControlPanel)
882 Вызывает RemoteControlPanel->OnControllerAdded.Broadcast(*NewCategory.Id.ToString())
```

<a id="sym-896450"></a>

## SRCControllerPanel::OnAddControllerSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 885 · function

```
void SRCControllerPanel::OnAddControllerSelected(TSharedPtr<UE::RemoteControl::UI::Private::FRCControllerPropertyInfo> InControllerPropertyInfo) const
```

Передаёт управление OnAddControllerClicked с аргументами InControllerPropertyInfo->Type, *InControllerPropertyInfo. Сам вызов записан как отдельная инструкция.

AST · строки 885–888

```
887 Вызывает OnAddControllerClicked(InControllerPropertyInfo->Type, *InControllerPropertyInfo)
```

<a id="sym-896451"></a>

## SRCControllerPanel::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 890 · function

```
void SRCControllerPanel::EnterRenameMode()
```

AST · строки 890–896

```
892 Если (ControllerPanelList)
894   Вызывает ControllerPanelList->EnterRenameMode()
```

<a id="sym-896452"></a>

## SRCControllerPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.cpp, строка 898 · function

```
FReply SRCControllerPanel::OnClickEmptyButton()
```

AST · строки 898–919

```
900 Если (URemoteControlPreset* Preset = GetPreset())
902   Объявляет — FScopedTransaction Transaction(LOCTEXT("EmptyControllers", "Empty Controllers"));
903   Вызывает Preset->Modify()
905   Вызывает Preset->ResetControllers()
907   Если (URCVirtualPropertyContainerBase* ControllerContainer = Preset->GetControllerContainer())
909     Вызывает ControllerContainer->Categories.Empty()
913 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
915   Вызывает RemoteControlPanel->OnEmptyControllers.Broadcast()
918 Возвращает FReply::Handled()
```

<a id="sym-896453"></a>

## UE::RemoteControl::UI::Private::FRCControllerPropertyInfo::FRCControllerPropertyInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 32 · function

```
UE::RemoteControl::UI::Private::FRCControllerPropertyInfo::FRCControllerPropertyInfo()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-896454"></a>

## UE::RemoteControl::UI::Private::FRCControllerPropertyInfo::FRCControllerPropertyInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 33 · function

```
UE::RemoteControl::UI::Private::FRCControllerPropertyInfo::FRCControllerPropertyInfo(UObject * InValueTypeObject)
```

AST · строки 33–33

```
33 Инициализирует — : ValueTypeObject(InValueTypeObject)
33 Пустое тело функции.
```

<a id="sym-896455"></a>

## SRCControllerPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 56 · function

```
SRCControllerPanel::SLATE_BEGIN_ARGS(SRCControllerPanel)
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-896456"></a>

## SRCControllerPanel::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 59 · prototype

```
SRCControllerPanel::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-896457"></a>

## SRCControllerPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 66 · prototype

```
void SRCControllerPanel::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-896458"></a>

## SRCControllerPanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 69 · prototype

```
void SRCControllerPanel::Refresh()
```

[Разбор связанной реализации](symbols-0897.md#sym-896421)

Комментарий исходника

```
Called to refresh the controller list
```

<a id="sym-896459"></a>

## SRCControllerPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 72 · prototype

```
bool SRCControllerPanel::IsListFocused() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896424)

Комментарий исходника

```
Whether the Controller list widget currently has focus. Used for Delete Item UI command
```

<a id="sym-896460"></a>

## SRCControllerPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 75 · prototype

```
void SRCControllerPanel::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896425)

Комментарий исходника

```
Delete Items UI command implementation for this panel
```

<a id="sym-896461"></a>

## SRCControllerPanel::CanDuplicateItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 78 · prototype

```
bool SRCControllerPanel::CanDuplicateItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896426)

Комментарий исходника

```
Checks to make sure selected items are duplicatable
```

<a id="sym-896462"></a>

## SRCControllerPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 81 · prototype

```
void SRCControllerPanel::DuplicateSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896427)

Комментарий исходника

```
"Duplicate Items" UI command implementation for Controller panel
```

<a id="sym-896463"></a>

## SRCControllerPanel::CanCopyItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 84 · prototype

```
bool SRCControllerPanel::CanCopyItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896428)

Комментарий исходника

```
Checks to make sure selected items are copyable.
```

<a id="sym-896464"></a>

## SRCControllerPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 87 · prototype

```
void SRCControllerPanel::CopySelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896429)

Комментарий исходника

```
"Copy Items" UI command implementation for Controller panel
```

<a id="sym-896465"></a>

## SRCControllerPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 90 · prototype

```
void SRCControllerPanel::PasteItemsFromClipboard()
```

[Разбор связанной реализации](symbols-0897.md#sym-896430)

Комментарий исходника

```
"Paste Items" UI command implementation for Controller panel
```

<a id="sym-896466"></a>

## SRCControllerPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 93 · prototype

```
FText SRCControllerPanel::GetPasteItemMenuEntrySuffix()
```

[Разбор связанной реализации](symbols-0897.md#sym-896431)

Комментарий исходника

```
Provides an item suffix for the Paste context menu to provide users with useful context on the nature of the item being pasted
```

<a id="sym-896467"></a>

## SRCControllerPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 96 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCControllerPanel::GetSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896432)

Комментарий исходника

```
Returns the UI items currently selected by the user (if any). To be implemented per child panel
```

<a id="sym-896468"></a>

## SRCControllerPanel::GetSelectedControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 99 · prototype

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanel::GetSelectedControllers() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896433)

Комментарий исходника

```
Get the currently selected controller models.
```

<a id="sym-896469"></a>

## SRCControllerPanel::NumControllerItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 102 · prototype

```
int32 SRCControllerPanel::NumControllerItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896434)

Комментарий исходника

```
Retrieve the current number of Controllers
```

<a id="sym-896470"></a>

## SRCControllerPanel::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 104 · prototype

```
void SRCControllerPanel::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0897.md#sym-896451)

<a id="sym-896471"></a>

## SRCControllerPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 108 · prototype

```
FReply SRCControllerPanel::RequestDeleteSelectedItem()
```

[Разбор связанной реализации](symbols-0897.md#sym-896436)

Комментарий исходника

```
Warns user before deleting a selected panel item.
```

<a id="sym-896472"></a>

## SRCControllerPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 111 · prototype

```
FReply SRCControllerPanel::RequestDeleteAllItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896437)

Комментарий исходника

```
Warns user before deleting all items in a panel.
```

<a id="sym-896473"></a>

## SRCControllerPanel::DuplicateController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 115 · prototype

```
void SRCControllerPanel::DuplicateController(URCController * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896435)

Комментарий исходника

```
Duplicates a given Controller object
```

<a id="sym-896474"></a>

## SRCControllerPanel::GetControllerMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 118 · prototype

```
TSharedRef<SWidget> SRCControllerPanel::GetControllerMenuContentWidget() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896440)

Комментарий исходника

```
Builds a menu containing the list of all possible Controllers
```

<a id="sym-896475"></a>

## SRCControllerPanel::GetControllerMenuStructContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 121 · prototype

```
void SRCControllerPanel::GetControllerMenuStructContentWidget(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896441)

Комментарий исходника

```
Builds a menu containing the list of all possible structs on which to base a Controller.
```

<a id="sym-896476"></a>

## SRCControllerPanel::GetControllerMenuEnumContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 124 · prototype

```
void SRCControllerPanel::GetControllerMenuEnumContentWidget(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896443)

Комментарий исходника

```
Builds a menu containing the list of all possible enums on which to base a Controller.
```

<a id="sym-896477"></a>

## SRCControllerPanel::GetMultiControllerSwitchWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 126 · prototype

```
TSharedRef<SWidget> SRCControllerPanel::GetMultiControllerSwitchWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896445)

<a id="sym-896478"></a>

## SRCControllerPanel::OnAddControllerClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 129 · prototype

```
void SRCControllerPanel::OnAddControllerClicked(const EPropertyBagPropertyType InValueType,const UE::RemoteControl::UI::Private::FRCControllerPropertyInfo InControllerPropertyInfo) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896447)

Комментарий исходника

```
Handles click event for Add Controller button
```

<a id="sym-896479"></a>

## SRCControllerPanel::OnAddControllerClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 130 · prototype

```
void SRCControllerPanel::OnAddControllerClicked(const EPropertyBagPropertyType InValueType,const UE::RemoteControl::UI::Private::FRCControllerPropertyInfo InControllerPropertyInfo,TSubclassOf<URCController> InControllerClass) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896448)

<a id="sym-896480"></a>

## SRCControllerPanel::OnAddCategoryClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 133 · prototype

```
void SRCControllerPanel::OnAddCategoryClicked() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896449)

Комментарий исходника

```
Handles adding a new category
```

<a id="sym-896481"></a>

## SRCControllerPanel::OnAddControllerSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 136 · prototype

```
void SRCControllerPanel::OnAddControllerSelected(TSharedPtr<UE::RemoteControl::UI::Private::FRCControllerPropertyInfo> InControllerPropertyInfo) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896450)

Комментарий исходника

```
Handles selection of controller type in submenus.
```

<a id="sym-896482"></a>

## SRCControllerPanel::OnToggleMultiControllersMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 139 · prototype

```
void SRCControllerPanel::OnToggleMultiControllersMode(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0897.md#sym-896438)

Комментарий исходника

```
Handles checkbox changes event for the MultiController mode selection widget
```

<a id="sym-896483"></a>

## SRCControllerPanel::GetMultiControllerSwitchVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 142 · prototype

```
EVisibility SRCControllerPanel::GetMultiControllerSwitchVisibility() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896439)

Комментарий исходника

```
Whether to show the MultiController switch or not
```

<a id="sym-896484"></a>

## SRCControllerPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanel.h, строка 145 · prototype

```
FReply SRCControllerPanel::OnClickEmptyButton()
```

[Разбор связанной реализации](symbols-0897.md#sym-896452)

Комментарий исходника

```
Handles click event for Empty button; clears all controllers from the panel
```

<a id="sym-896485"></a>

## SRCControllerPanelCategoryRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 19 · function

```
void SRCControllerPanelCategoryRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<SRCControllerPanelList> InControllerPanelList,FRCControllerPanelListItem InCategoryItem)
```

AST · строки 19–48

```
22 Записывает в CategoryItem значение InCategoryItem
23 Записывает в ControllerPanelListWeak значение InControllerPanelList.ToWeakPtr()
25 Вызывает SetCursor(EMouseCursor::GrabHand)
27 Объявляет — TSharedPtr<FRCCategoryModel> CategoryModel = GetCategory();
29 Вызывает STableRow::Construct( STableRow::FArguments() .Style(InArgs._Style) .Padding(0.f) .OnCanAcceptDrop(this, &SRCControllerPanelCategoryRow::CanAcceptDrop) .OnAcceptDrop(this, &SRCControllerPanelCategoryRow::OnAcceptDrop) .ShowWires(true) .Content() [ SNew(SBox) .Padding(4.5f) [ CategoryModel.IsValid() ? CategoryModel->GetNameWidget() : SNullWidget::NullWidget ] ], InOwnerTableView )
```

<a id="sym-896486"></a>

## SRCControllerPanelCategoryRow::GetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 50 · function

```
TSharedPtr<FRCCategoryModel> SRCControllerPanelCategoryRow::GetCategory() const
```

AST · строки 50–58

```
52 Если (TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin())
54   Возвращает ControllerPanelList->FindCategoryItemByListItem(CategoryItem)
57 Возвращает {}
```

<a id="sym-896487"></a>

## SRCControllerPanelCategoryRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 60 · function

```
TOptional<EItemDropZone> SRCControllerPanelCategoryRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

AST · строки 60–96

```
62 Объявляет — TSharedPtr<FRCCategoryModel> CategoryModel = GetCategory();
63 Если (!CategoryModel.IsValid())
65   Возвращает TOptional<EItemDropZone>()
68 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
69 Если (!ControllerPanelList.IsValid())
71   Возвращает TOptional<EItemDropZone>()
75 Объявляет — URemoteControlPreset* const Preset = ControllerPanelList->GetPreset();
76 Если (!Preset)
78   Возвращает TOptional<EItemDropZone>()
82 Если (TSharedPtr<FRCControllerPanelDragDrop> ControllerDragDrop = InDragDropEvent.GetOperationAs<FRCControllerPanelDragDrop>())
84   Если (!ControllerDragDrop->GetItems().Contains(CategoryItem))
86     Возвращает InDropZone
90 Если (TSharedPtr<FExposedEntityDragDrop> ExposedEntityDragDrop = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
92   Возвращает InDropZone
95 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-896488"></a>

## SRCControllerPanelCategoryRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 98 · function

```
FReply SRCControllerPanelCategoryRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

AST · строки 98–140

```
100 Объявляет — TSharedPtr<FRCCategoryModel> CategoryModel = GetCategory();
101 Если (!CategoryModel.IsValid())
103   Возвращает FReply::Unhandled()
106 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
107 Если (!ControllerPanelList.IsValid())
109   Возвращает FReply::Unhandled()
112 Записывает в ControllerPanelList->bIsAnyControllerItemEligibleForDragDrop значение false
114 Объявляет — URemoteControlPreset* Preset = ControllerPanelList->GetPreset();
115 Если (!Preset)
117   Возвращает FReply::Unhandled()
120 Если (TSharedPtr<FRCControllerPanelDragDrop> ControllerDragDrop = InDragDropEvent.GetOperationAs<FRCControllerPanelDragDrop>())
122   Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderControllers", "Reorder Controllers"));
124   Если (!ControllerPanelList->ReorderItems(ControllerDragDrop->GetItems(), CategoryItem, InDropZone))
126     Вызывает Transaction.Cancel()
129   Возвращает FReply::Handled()
132 Если (TSharedPtr<FExposedEntityDragDrop> ExposedEntityDragDrop = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
134   Вызывает AddControllerFromEntities(*ExposedEntityDragDrop, InDropZone)
136   Возвращает FReply::Handled()
139 Возвращает FReply::Unhandled()
```

<a id="sym-896489"></a>

## SRCControllerPanelCategoryRow::AddControllerFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 142 · function

```
void SRCControllerPanelCategoryRow::AddControllerFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,EItemDropZone InDropZone)
```

AST · строки 142–232

```
144 Объявляет — TSharedPtr<FRCCategoryModel> CategoryModel = GetCategory();
145 Если (!CategoryModel.IsValid())
147   Завершает вызов без значения
150 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
151 Если (!ControllerPanelList.IsValid())
153   Завершает вызов без значения
156 Объявляет — URemoteControlPreset* Preset = ControllerPanelList->GetPreset();
157 Если (!Preset)
159   Завершает вызов без значения
162 Объявляет — const FString OldDefault = Preset->NewControllerCategory;
164 Если (InDropZone == EItemDropZone::OntoItem)
166   Записывает в Preset->NewControllerCategory значение CategoryModel->GetId().ToString()
169 Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoBindEntities", "Auto bind entities to controllers"));
171 Объявляет — const TArray<FGuid>& SelectedFieldIds = InExposedEntityDragDrop.GetSelectedFieldsId();
173 Объявляет — TArray<URCController*, TInlineAllocator<1>> CreatedControllers;
174 Объявляет — TArray<TSharedRef<const FRemoteControlProperty>, TInlineAllocator<1>> SourcePropertyEntities;
176 Вызывает CreatedControllers.Reserve(SelectedFieldIds.Num())
177 Вызывает SourcePropertyEntities.Reserve(SelectedFieldIds.Num())
179 Перебор — for (const FGuid& ExposedEntityId : SelectedFieldIds)
181   Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
183     Если (URCController* NewController = UE::RCUIHelpers::CreateControllerFromEntity(Preset, RemoteControlProperty))
185       Вызывает CreatedControllers.Emplace(NewController)
186       Вызывает SourcePropertyEntities.Add(RemoteControlProperty.ToSharedRef())
191 Записывает в Preset->NewControllerCategory значение OldDefault
193 Если (CreatedControllers.IsEmpty())
195   Вызывает Transaction.Cancel()
196   Завершает вызов без значения
200 Вызывает ControllerPanelList->Reset()
204 Объявляет — const FRCControllerPanelListItem NewControllerItem = ControllerPanelList->FindListItemByCategoryItem(CategoryModel.ToSharedRef());
205 Объявляет — const TArray<TSharedPtr<FRCControllerModel>> ControllersToMove = ControllerPanelList->FindControllerItemsByObject(CreatedControllers);
207 Объявляет — TArray<FRCControllerPanelListItem> ControllerItemsToMove;
208 Вызывает ControllerItemsToMove.Reserve(CreatedControllers.Num())
210 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerToMove : ControllersToMove)
212   Если (ControllerToMove.IsValid())
214     Если (const FRCControllerPanelListItem ControllerModelItem = ControllerPanelList->FindListItemByControllerItem(ControllerToMove.ToSharedRef()))
216       Вызывает ControllerItemsToMove.Add(ControllerModelItem)
221 Вызывает ControllerPanelList->ReorderItems(ControllerItemsToMove, NewControllerItem, InDropZone)
224 Вызывает check(CreatedControllers.Num() == SourcePropertyEntities.Num())
227 Цикл — for (int32 Index = 0; Index < CreatedControllers.Num(); ++Index)
229   Объявляет — constexpr bool bExecuteBind = true;
230   Вызывает ControllerPanelList->CreateBindBehaviourAndAssignTo(CreatedControllers[Index], SourcePropertyEntities[Index], bExecuteBind)
```

<a id="sym-896490"></a>

## SRCControllerPanelCategoryRow::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 234 · function

```
FReply SRCControllerPanelCategoryRow::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 234–253

```
236 Если (FSuperRowType::OnDragDetected(InMyGeometry, InMouseEvent).IsEventHandled())
238   Возвращает FReply::Handled()
241 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
242 Если (!ControllerPanelList.IsValid())
244   Возвращает FReply::Unhandled()
247 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
249   Объявляет — TSharedRef<FRCControllerPanelDragDrop> ControllerDragDrop = MakeShared<FRCControllerPanelDragDrop>(ControllerPanelList->GetSelectedItems());
250   Возвращает FReply::Handled().BeginDragDrop(ControllerDragDrop)
252 Возвращает FReply::Unhandled()
```

<a id="sym-896491"></a>

## SRCControllerPanelCategoryRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.cpp, строка 255 · function

```
FReply SRCControllerPanelCategoryRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 255–264

```
257 Если (TSharedPtr<FRCCategoryModel> CategoryModel = GetCategory())
259   Вызывает CategoryModel->EnterNameEditingMode()
260   Возвращает FReply::Handled()
263 Возвращает FSuperRowType::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-896492"></a>

## SRCControllerPanelCategoryRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 21 · function

```
SRCControllerPanelCategoryRow::SLATE_BEGIN_ARGS(SRCControllerPanelCategoryRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-896493"></a>

## SRCControllerPanelCategoryRow::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 22 · prototype

```
SRCControllerPanelCategoryRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-896494"></a>

## SRCControllerPanelCategoryRow::GetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 28 · prototype

```
TSharedPtr<FRCCategoryModel> SRCControllerPanelCategoryRow::GetCategory() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896486)

<a id="sym-896495"></a>

## SRCControllerPanelCategoryRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 32 · prototype

```
TOptional<EItemDropZone> SRCControllerPanelCategoryRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896487)

Комментарий исходника

```
Called to validate whether a drag drop event is accepted for a controller item row
```

<a id="sym-896496"></a>

## SRCControllerPanelCategoryRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 35 · prototype

```
FReply SRCControllerPanelCategoryRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896488)

Комментарий исходника

```
Called when a drop happens on this controller item row
```

<a id="sym-896497"></a>

## SRCControllerPanelCategoryRow::AddControllerFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 37 · prototype

```
void SRCControllerPanelCategoryRow::AddControllerFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0897.md#sym-896489)

<a id="sym-896498"></a>

## SRCControllerPanelCategoryRow::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 40 · prototype

```
FReply SRCControllerPanelCategoryRow::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896490)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-896499"></a>

## SRCControllerPanelCategoryRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelCategoryRow.h, строка 41 · prototype

```
FReply SRCControllerPanelCategoryRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896491)

<a id="sym-896500"></a>

## SRCControllerPanelControllerRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 25 · function

```
void SRCControllerPanelControllerRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<SRCControllerPanelList> InControllerPanelList,FRCControllerPanelListItem InControllerItem)
```

AST · строки 25–40

```
28 Записывает в ControllerItem значение InControllerItem
29 Записывает в ControllerPanelListWeak значение InControllerPanelList.ToWeakPtr()
31 Вызывает SetCursor(EMouseCursor::GrabHand)
33 Вызывает FSuperRowType::Construct(FSuperRowType::FArguments() .Style(InArgs._Style) .Padding(0.f) .OnCanAcceptDrop(this, &SRCControllerPanelControllerRow::CanAcceptDrop) .OnAcceptDrop(this, &SRCControllerPanelControllerRow::OnAcceptDrop) .ShowWires(true) , InOwnerTableView)
```

<a id="sym-896501"></a>

## SRCControllerPanelControllerRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 42 · function

```
TSharedRef<SWidget> SRCControllerPanelControllerRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 42–101

```
44 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
46 Если (!ensure(ControllerModel.IsValid()))
48   Возвращает SNullWidget::NullWidget
51 Если (InColumnName == FRCControllerColumns::Wires)
53   Возвращает SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true)
57 Объявляет — TSharedPtr<SWidget> RowWidget;
59 Если (InColumnName == FRCControllerColumns::TypeColor)
61   Записывает в RowWidget значение GetTypeColorWidget()
63 Иначе
63   Если (InColumnName == FRCControllerColumns::FieldId)
65     Записывает в RowWidget значение ControllerModel->GetFieldIdWidget()
67   Иначе
67     Если (InColumnName == FRCControllerColumns::ValueTypeSelection)
69       Записывает в RowWidget значение ControllerModel->GetTypeSelectionWidget()
71     Иначе
71       Если (InColumnName == FRCControllerColumns::ControllerId)
73         Записывает в RowWidget значение ControllerModel->GetNameWidget()
75       Иначе
75         Если (InColumnName == FRCControllerColumns::Description)
77           Записывает в RowWidget значение ControllerModel->GetDescriptionWidget()
79         Иначе
79           Если (InColumnName == FRCControllerColumns::Value)
81             Записывает в RowWidget значение ControllerModel->GetWidget()
83           Иначе
83             Если (const TSharedPtr<SRCControllerPanelList> ControlPanelList = ControllerPanelListWeak.Pin())
85               Если (ControlPanelList->GetCustomColumns().Contains(InColumnName))
87                 Записывает в RowWidget значение ControllerModel->GetControllerExtensionWidget(InColumnName)
91 Если (!RowWidget.IsValid() || RowWidget == SNullWidget::NullWidget)
93   Возвращает SNullWidget::NullWidget
96 Возвращает SNew(SBox) .Padding(0.f, 4.5f) [ RowWidget.ToSharedRef() ]
```

<a id="sym-896502"></a>

## SRCControllerPanelControllerRow::GetControllerModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 103 · function

```
TSharedPtr<FRCControllerModel> SRCControllerPanelControllerRow::GetControllerModel() const
```

AST · строки 103–111

```
105 Если (TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin())
107   Возвращает ControllerPanelList->FindControllerItemByListItem(ControllerItem)
110 Возвращает nullptr
```

<a id="sym-896503"></a>

## SRCControllerPanelControllerRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 113 · function

```
TOptional<EItemDropZone> SRCControllerPanelControllerRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

AST · строки 113–189

```
115 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
116 Если (!ControllerModel.IsValid())
118   Возвращает TOptional<EItemDropZone>()
121 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
122 Если (!ControllerPanelList.IsValid())
124   Возвращает TOptional<EItemDropZone>()
128 Объявляет — URemoteControlPreset* const Preset = ControllerPanelList->GetPreset();
129 Если (!Preset)
131   Возвращает TOptional<EItemDropZone>()
135 Если (TSharedPtr<FRCControllerPanelDragDrop> ControllerDragDrop = InDragDropEvent.GetOperationAs<FRCControllerPanelDragDrop>())
137   Если (InDropZone == EItemDropZone::OntoItem)
139     Возвращает TOptional<EItemDropZone>()
142   Если (!ControllerDragDrop->GetItems().Contains(ControllerItem))
144     Возвращает InDropZone
147   Возвращает TOptional<EItemDropZone>()
150 Если (TSharedPtr<FExposedEntityDragDrop> EntityDragDrop = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
153   Если (InDropZone == EItemDropZone::OntoItem)
155     Перебор — for (const FGuid& ExposedEntityId : EntityDragDrop->GetSelectedFieldsId())
157       Если (TSharedPtr<const FRemoteControlField> RemoteControlField = Preset->GetExposedEntity<FRemoteControlField>(ExposedEntityId).Pin())
159         Если (URCController* Controller = Cast<URCController>(ControllerModel->GetVirtualProperty()))
161           Объявляет — const bool bAllowNumericInputAsStrings = true;
162           Если (URCBehaviourBind::CanHaveActionForField(Controller, RemoteControlField.ToSharedRef(), bAllowNumericInputAsStrings))
164             Записывает в ControllerPanelList->bIsAnyControllerItemEligibleForDragDrop значение true
165             Возвращает InDropZone
172   Иначе
174     Перебор — for (const FGuid& ExposedEntityId : EntityDragDrop->GetSelectedFieldsId())
176       Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
178         Если (UE::RCControllers::CanCreateControllerFromEntity(RemoteControlProperty))
180           Записывает в ControllerPanelList->bIsAnyControllerItemEligibleForDragDrop значение true
181           Возвращает InDropZone
188 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-896504"></a>

## SRCControllerPanelControllerRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 191 · function

```
FReply SRCControllerPanelControllerRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

AST · строки 191–247

```
193 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
194 Если (!ControllerModel.IsValid())
196   Возвращает FReply::Unhandled()
199 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
200 Если (!ControllerPanelList.IsValid())
202   Возвращает FReply::Unhandled()
205 Записывает в ControllerPanelList->bIsAnyControllerItemEligibleForDragDrop значение false
207 Объявляет — URemoteControlPreset* Preset = ControllerPanelList->GetPreset();
208 Если (!Preset)
210   Возвращает FReply::Unhandled()
213 Если (TSharedPtr<FRCControllerPanelDragDrop> ControllerDragDrop = InDragDropEvent.GetOperationAs<FRCControllerPanelDragDrop>())
215   Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderControllers", "Reorder Controllers"));
217   Если (!ControllerPanelList->ReorderItems(ControllerDragDrop->GetItems(), ControllerItem, InDropZone))
219     Вызывает Transaction.Cancel()
222   Возвращает FReply::Handled()
225 Если (TSharedPtr<FExposedEntityDragDrop> ExposedEntityDragDrop = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
227   Объявляет — const FDragDropContext DragDropContext { .Preset = Preset, .ControllerPanelList = ControllerPanelList, .Item = InItem, .DropZone = InDropZone, };
235   Если (InDropZone == EItemDropZone::OntoItem)
237     Вызывает CreateBindBehaviorsFromEntities(*ExposedEntityDragDrop, DragDropContext)
239   Иначе
241     Вызывает CreateControllersFromEntities(*ExposedEntityDragDrop, DragDropContext)
243   Возвращает FReply::Handled()
246 Возвращает FReply::Unhandled()
```

<a id="sym-896505"></a>

## SRCControllerPanelControllerRow::CreateBindBehaviorsFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 249 · function

```
void SRCControllerPanelControllerRow::CreateBindBehaviorsFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,const FDragDropContext & InContext)
```

AST · строки 249–298

```
251 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
252 Если (!ControllerModel.IsValid())
254   Завершает вызов без значения
257 Объявляет — const TArray<FGuid>& DroppedFieldIds = InExposedEntityDragDrop.GetSelectedFieldsId();
259 Если (!ControllerModel.IsValid() || DroppedFieldIds.IsEmpty())
261   Завершает вызов без значения
264 Объявляет — URCController* const Controller = Cast<URCController>(ControllerModel->GetVirtualProperty());
265 Если (!Controller)
267   Завершает вызов без значения
270 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindPropertiesToController", "Bind properties to Controller"));
272 Объявляет — bool bModified = false;
275 Если (Controller->Description.IsEmpty())
277   Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = InContext.Preset->GetExposedEntity<FRemoteControlProperty>(DroppedFieldIds[0]).Pin())
279     Вызывает Controller->Modify()
280     Записывает в Controller->Description значение UE::RCUIHelpers::GenerateControllerDescriptionFromEntity(RemoteControlProperty)
281     Записывает в bModified значение true
285 Перебор — for (const FGuid& ExposedEntityId : DroppedFieldIds)
287   Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = InContext.Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
289     Вызывает InContext.ControllerPanelList->CreateBindBehaviourAndAssignTo(Controller, RemoteControlProperty.ToSharedRef(), true)
290     Записывает в bModified значение true
294 Если (!bModified)
296   Вызывает Transaction.Cancel()
```

<a id="sym-896506"></a>

## SRCControllerPanelControllerRow::CreateControllersFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 300 · function

```
void SRCControllerPanelControllerRow::CreateControllersFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,const FDragDropContext & InContext)
```

AST · строки 300–379

```
302 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
303 Если (!ControllerModel.IsValid())
305   Завершает вызов без значения
308 Объявляет — const FString OldDefault = InContext.Preset->NewControllerCategory;
310 Если (URCVirtualPropertyBase* Controller = ControllerModel->GetVirtualProperty())
312   Объявляет — using namespace UE::RemoteControl::UI::Private;
313   Записывает в InContext.Preset->NewControllerCategory значение Controller->GetMetadataValue(FRCControllerPropertyInfo::CategoryName)
316 Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoBindEntities", "Auto bind entities to controllers"));
318 Объявляет — const TArray<FGuid>& SelectedFieldIds = InExposedEntityDragDrop.GetSelectedFieldsId();
320 Объявляет — TArray<URCController*, TInlineAllocator<1>> CreatedControllers;
321 Объявляет — TArray<TSharedRef<const FRemoteControlProperty>, TInlineAllocator<1>> SourcePropertyEntities;
323 Вызывает CreatedControllers.Reserve(SelectedFieldIds.Num())
324 Вызывает SourcePropertyEntities.Reserve(SelectedFieldIds.Num())
326 Перебор — for (const FGuid& ExposedEntityId : SelectedFieldIds)
328   Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = InContext.Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
330     Если (URCController* NewController = UE::RCUIHelpers::CreateControllerFromEntity(InContext.Preset, RemoteControlProperty))
332       Вызывает CreatedControllers.Emplace(NewController)
333       Вызывает SourcePropertyEntities.Add(RemoteControlProperty.ToSharedRef())
338 Записывает в InContext.Preset->NewControllerCategory значение OldDefault
340 Если (CreatedControllers.IsEmpty())
342   Вызывает Transaction.Cancel()
343   Завершает вызов без значения
347 Вызывает InContext.ControllerPanelList->Reset()
351 Объявляет — const FRCControllerPanelListItem NewControllerItem = InContext.ControllerPanelList->FindListItemByControllerItem(ControllerModel.ToSharedRef());
352 Объявляет — const TArray<TSharedPtr<FRCControllerModel>> ControllersToMove = InContext.ControllerPanelList->FindControllerItemsByObject(CreatedControllers);
354 Объявляет — TArray<FRCControllerPanelListItem> ControllerItemsToMove;
355 Вызывает ControllerItemsToMove.Reserve(CreatedControllers.Num())
357 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerToMove : ControllersToMove)
359   Если (ControllerToMove.IsValid())
361     Если (const FRCControllerPanelListItem ControllerModelItem = InContext.ControllerPanelList->FindListItemByControllerItem(ControllerToMove.ToSharedRef()))
363       Вызывает ControllerItemsToMove.Add(ControllerModelItem)
368 Вызывает InContext.ControllerPanelList->ReorderItems(ControllerItemsToMove, NewControllerItem, InContext.DropZone)
371 Вызывает check(CreatedControllers.Num() == SourcePropertyEntities.Num())
374 Цикл — for (int32 Index = 0; Index < CreatedControllers.Num(); ++Index)
376   Объявляет — constexpr bool bExecuteBind = true;
377   Вызывает InContext.ControllerPanelList->CreateBindBehaviourAndAssignTo(CreatedControllers[Index], SourcePropertyEntities[Index], bExecuteBind)
```

<a id="sym-896507"></a>

## SRCControllerPanelControllerRow::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 381 · function

```
TSharedRef<SWidget> SRCControllerPanelControllerRow::GetTypeColorWidget()
```

AST · строки 381–406

```
383 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel();
385 Если (!ControllerModel.IsValid())
387   Возвращает SNullWidget::NullWidget
390 Объявляет — URCController* Controller = Cast<URCController>(ControllerModel->GetVirtualProperty());
392 Если (!Controller)
394   Возвращает SNullWidget::NullWidget
397 Объявляет — using namespace UE::RCCustomControllers;
398 Объявляет — using namespace UE::RemoteControl::UI::Private;
400 Если (const FProperty* Property = Controller->GetProperty())
402   Возвращает UE::RCUIHelpers::GetTypeColorWidget(Property)
405 Возвращает SNullWidget::NullWidget
```

<a id="sym-896508"></a>

## SRCControllerPanelControllerRow::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 408 · function

```
FReply SRCControllerPanelControllerRow::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 408–427

```
410 Если (FSuperRowType::OnDragDetected(InMyGeometry, InMouseEvent).IsEventHandled())
412   Возвращает FReply::Handled()
415 Объявляет — const TSharedPtr<SRCControllerPanelList> ControllerPanelList = ControllerPanelListWeak.Pin();
416 Если (!ControllerPanelList.IsValid())
418   Возвращает FReply::Unhandled()
421 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
423   Объявляет — TSharedRef<FRCControllerPanelDragDrop> ControllerDragDrop = MakeShared<FRCControllerPanelDragDrop>(ControllerPanelList->GetSelectedItems());
424   Возвращает FReply::Handled().BeginDragDrop(ControllerDragDrop)
426 Возвращает FReply::Unhandled()
```

<a id="sym-896509"></a>

## SRCControllerPanelControllerRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.cpp, строка 429 · function

```
FReply SRCControllerPanelControllerRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 429–437

```
431 Если (TSharedPtr<FRCControllerModel> ControllerModel = GetControllerModel())
433   Вызывает ControllerModel->EnterDescriptionEditingMode()
434   Возвращает FReply::Handled()
436 Возвращает FSuperRowType::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-896510"></a>

## SRCControllerPanelControllerRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 28 · function

```
SRCControllerPanelControllerRow::SLATE_BEGIN_ARGS(SRCControllerPanelControllerRow)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-896511"></a>

## SRCControllerPanelControllerRow::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 29 · prototype

```
SRCControllerPanelControllerRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-896512"></a>

## SRCControllerPanelControllerRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 35 · prototype

```
TSharedRef<SWidget> SRCControllerPanelControllerRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0897.md#sym-896501)

<a id="sym-896513"></a>

## SRCControllerPanelControllerRow::GetControllerModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 37 · prototype

```
TSharedPtr<FRCControllerModel> SRCControllerPanelControllerRow::GetControllerModel() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896502)

<a id="sym-896514"></a>

## SRCControllerPanelControllerRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 41 · prototype

```
TOptional<EItemDropZone> SRCControllerPanelControllerRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896503)

Комментарий исходника

```
Called to validate whether a drag drop event is accepted for a controller item row
```

<a id="sym-896515"></a>

## SRCControllerPanelControllerRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 44 · prototype

```
FReply SRCControllerPanelControllerRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FRCControllerPanelListItem InItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896504)

Комментарий исходника

```
Called when a drop happens on this controller item row
```

<a id="sym-896516"></a>

## SRCControllerPanelControllerRow::CreateBindBehaviorsFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 55 · prototype

```
void SRCControllerPanelControllerRow::CreateBindBehaviorsFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,const FDragDropContext & InContext)
```

[Разбор связанной реализации](symbols-0897.md#sym-896505)

Комментарий исходника

```
Creates a bind behavior on the existing controller items for all the given entities found in the drag drop
```

<a id="sym-896517"></a>

## SRCControllerPanelControllerRow::CreateControllersFromEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 58 · prototype

```
void SRCControllerPanelControllerRow::CreateControllersFromEntities(const FExposedEntityDragDrop & InExposedEntityDragDrop,const FDragDropContext & InContext)
```

[Разбор связанной реализации](symbols-0897.md#sym-896506)

Комментарий исходника

```
Creates new controllers next to this item row (above/below depending on drop zone) and creates a bind behavior for each new controller for all the given entities found in the drag drop
```

<a id="sym-896518"></a>

## SRCControllerPanelControllerRow::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 60 · prototype

```
TSharedRef<SWidget> SRCControllerPanelControllerRow::GetTypeColorWidget()
```

[Разбор связанной реализации](symbols-0897.md#sym-896507)

<a id="sym-896519"></a>

## SRCControllerPanelControllerRow::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 63 · prototype

```
FReply SRCControllerPanelControllerRow::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896508)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-896520"></a>

## SRCControllerPanelControllerRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelControllerRow.h, строка 64 · prototype

```
FReply SRCControllerPanelControllerRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896509)

<a id="sym-896521"></a>

## SRCControllerPanelList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 46 · function

```
void SRCControllerPanelList::Construct(const FArguments & InArgs,const TSharedRef<SRCControllerPanel> InControllerPanel,const TSharedRef<SRemoteControlPanel> InRemoteControlPanel)
```

AST с фрагментами · строки 46–126

```
48 Вызывает SRCLogicPanelListBase::Construct(SRCLogicPanelListBase::FArguments(), InControllerPanel, InRemoteControlPanel)
50 Записывает в ControllerPanelWeakPtr значение InControllerPanel
52 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.LogicControllersPanel")
54 Записывает в TreeView значение SNew(STreeView<FRCControllerPanelListItem>) .TreeItemsSource(&RootItems) .OnGetChildren(this, &SRCControllerPanelList::OnGetChildren) .OnSelectionChanged(this, &SRCControllerPanelList::OnTreeSelectionChanged) .OnGenerateRow(this, &SRCControllerPanelList::OnGenerateWidgetForTree) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SRCLogicPanelListBase::GetContextMenuWidget) .HeaderRow( SAssignNew(ControllersHeaderRow, SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(FRCControllerColumns::Wires) .DefaultLabel(FText()) .FixedWidth(20) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(FRCControllerColumns::TypeColor) .DefaultLabel(FText()) .FixedWidth(20) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(FRCControllerColumns::ControllerId) .DefaultLabel(LOCTEXT("ControllerIdColumnName", "Controller Id")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(FRCControllerColumns::Description) .DefaultLabel(LOCTEXT("ControllerNameColumnDescription", "Description")) .FillWidth(0.35f) + SHeaderRow::Column(FRCControllerColumns::Value) .DefaultLabel(LOCTEXT("ControllerValueColumnName", "Input")) .FillWidth(0.45f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) )
90 Операция — ChildSlot [ SNew(SDropTarget) .VerticalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.VerticalDash")) .HorizontalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.HorizontalDash")) .OnDropped_Lambda([this](const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent) { return SRCControllerPanelList::OnControllerTreeViewDragDrop(InDragDropEvent.GetOperation()); }) .OnAllowDrop(this, &SRCControllerPanelList::OnAllowDrop) .OnIsRecognized(this, &SRCControllerPanelList::OnAllowDrop) [ TreeView.ToSharedRef() ] ]
104 Если (const URemoteControlPreset* Preset = ControllerPanelWeakPtr.Pin()->GetPreset())
107   Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanelWeakPtr.Pin()->GetRemoteControlPanel();
108   Вызывает check(RemoteControlPanel)
109   Вызывает RemoteControlPanel->OnControllerAdded.AddSP(this, &SRCControllerPanelList::OnControllerAdded)
110   Вызывает RemoteControlPanel->OnEmptyControllers.AddSP(this, &SRCControllerPanelList::OnEmptyControllers)
112   Вызывает Preset->OnVirtualPropertyContainerModified().AddSP(this, &SRCControllerPanelList::OnControllerContainerModified)
115 Объявляет — FPropertyRowGeneratorArgs Args;
116 Записывает в Args.bShouldShowHiddenProperties значение true
117 Записывает в Args.NotifyHook значение this
118 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
120 Вызывает Reset()
122 Если (URemoteControlPreset* Preset = GetPreset())
124   Записывает в Preset->NewControllerCategory значение FString()
```

<a id="sym-896522"></a>

## SRCControllerPanelList::Construct::__anonfd08f33c0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 95 · function

```
SRCControllerPanelList::Construct::__anonfd08f33c0102(const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает SRCControllerPanelList::OnControllerTreeViewDragDrop(InDragDropEvent.GetOperation())
```

<a id="sym-896523"></a>

## SRCControllerPanelList::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 128 · function

```
bool SRCControllerPanelList::IsEmpty() const
```

Возвращает результат ControllerItems.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ControllerItems.IsEmpty()
```

<a id="sym-896524"></a>

## SRCControllerPanelList::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 133 · function

```
int32 SRCControllerPanelList::Num() const
```

Возвращает результат NumControllerItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает NumControllerItems()
```

<a id="sym-896525"></a>

## SRCControllerPanelList::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 138 · function

```
int32 SRCControllerPanelList::NumSelectedLogicItems() const
```

Возвращает результат TreeView->GetNumItemsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TreeView->GetNumItemsSelected()
```

<a id="sym-896526"></a>

## SRCControllerPanelList::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 143 · function

```
void SRCControllerPanelList::Reset()
```

AST · строки 143–373

```
145 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerModel : ControllerItems)
147   Если (ControllerModel)
149     Вызывает ControllerModel->OnValueTypeChanged.RemoveAll(this)
154 Объявляет — const TArray<FRCControllerPanelListItem> SelectedItem = TreeView->GetSelectedItems();
156 Вызывает ControllerItems.Empty()
158 Вызывает check(ControllerPanelWeakPtr.IsValid())
160 Объявляет — TSharedPtr<SRCControllerPanel> ControllerPanel = ControllerPanelWeakPtr.Pin();
161 Объявляет — TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanel->GetRemoteControlPanel();
163 Объявляет — URemoteControlPreset* const Preset = ControllerPanel->GetPreset();
164 Если (!Preset)
166   Вызывает PropertyRowGenerator->SetStructure(TSharedPtr<FStructOnScope>())
167   Завершает вызов без значения
170 Вызывает PropertyRowGenerator->SetStructure(Preset->GetControllerContainerStructOnScope())
171 Если (!PropertyRowGenerator->OnFinishedChangingProperties().IsBoundToObject(this))
173   Вызывает PropertyRowGenerator->OnFinishedChangingProperties().AddSP(this, &SRCControllerPanelList::OnFinishedChangingProperties)
177 Объявляет — TArray<TSharedRef<IDetailTreeNode>> RootTreeNodes = PropertyRowGenerator->GetRootTreeNodes();
179 Вызывает MultiControllers.ResetMultiControllers()
181 Объявляет — bool bShowFieldIdsColumn = false;
183 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : RootTreeNodes)
185   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
186   Вызывает CategoryNode->GetChildren(Children)
188   Вызывает ControllerItems.Reserve(Children.Num())
190   Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
192     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = Child->CreatePropertyHandle();
194     Если (!ChildHandle.IsValid())
196       Переходит к следующей итерации — continue;
199     Объявляет — FProperty* Property = ChildHandle->GetProperty();
200     Вызывает check(Property)
202     Если (URCVirtualPropertyBase* Controller = Preset->GetController(Property->GetFName()))
204       Объявляет — bool bIsVisible = true;
205       Объявляет — bool bIsMultiController = false;
207       Объявляет — const FName& FieldId = Controller->FieldId;
209       Если (FieldId != NAME_None)
212         Записывает в bShowFieldIdsColumn значение true
216       Если (bIsInMultiControllerMode && Preset->GetControllersByFieldId(FieldId).Num() > 1)
218         Записывает в bIsMultiController значение MultiControllers.TryToAddAsMultiController(Controller)
219         Записывает в bIsVisible значение bIsMultiController
222       Если (bIsVisible)
224         Объявляет — const TSharedRef<FRCControllerModel> ControllerModel = MakeShared<FRCControllerModel>(Controller, Child, RemoteControlPanel);
225         Вызывает ControllerModel->Initialize()
226         Вызывает ControllerModel->OnValueChanged.AddSP(this, &SRCControllerPanelList::OnControllerValueChanged, bIsMultiController)
227         Если (bIsMultiController)
229           Вызывает ControllerModel->SetMultiController(bIsMultiController)
230           Вызывает ControllerModel->OnValueTypeChanged.AddSP(this, &SRCControllerPanelList::OnControllerValueTypeChanged)
232         Вызывает ControllerItems.Add(ControllerModel)
239 Если (bIsInMultiControllerMode)
241   Вызывает Algo::Sort(ControllerItems, [](const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B) { if (A.IsValid() && B.IsValid()) { const URCVirtualPropertyBase* ControllerA = A->GetVirtualProperty(); const URCVirtualPropertyBase* ControllerB = B->GetVirtualProperty(); if (ControllerA && ControllerB) { return ControllerA->FieldId.FastLess(ControllerB->FieldId); } } return false; })
257 Иначе
259   Вызывает Algo::Sort(ControllerItems, [](const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B) { if (A.IsValid() && B.IsValid()) { const URCVirtualPropertyBase* ControllerA = A->GetVirtualProperty(); const URCVirtualPropertyBase* ControllerB = B->GetVirtualProperty(); if (ControllerA && ControllerB) { return ControllerA->DisplayIndex < ControllerB->DisplayIndex; } } return B.IsValid(); })
276 Объявляет — using namespace UE::RemoteControl::UI::Private;
278 Объявляет — TSet<FString> ValidCategories;
280 Вызывает CategoryItems.Empty()
282 Если (URCVirtualPropertyContainerBase* ControllerContainer = Preset->GetControllerContainer())
284   Вызывает CategoryItems.Reserve(ControllerContainer->Categories.Num())
286   Перебор — for (const FRCVirtualPropertyCategory& Category : ControllerContainer->Categories)
288     Вызывает CategoryItems.Add(MakeShared<FRCCategoryModel>(Category.Id, RemoteControlPanel))
289     Вызывает CategoryItems.Last()->Initialize()
291     Вызывает ValidCategories.Add(Category.Id.ToString())
294   Вызывает Algo::Sort( CategoryItems, [](const TSharedPtr<FRCCategoryModel>& A, const TSharedPtr<FRCCategoryModel>& B) { return A->GetCategory()->DisplayIndex < B->GetCategory()->DisplayIndex; })
302 Вызывает ShowFieldIdHeaderColumn(bShowFieldIdsColumn)
303 Вызывает ShowValueTypeHeaderColumn(bIsInMultiControllerMode)
306 Вызывает CustomColumns.Empty()
307 Вызывает IRemoteControlUIModule::Get().OnAddControllerExtensionColumn().Broadcast(CustomColumns)
308 Перебор — for (const FName& ColumnName : CustomColumns)
310   Если (ControllersHeaderRow.IsValid())
312     Объявляет — const bool bColumnIsGenerated = ControllersHeaderRow->IsColumnGenerated(ColumnName);
313     Если (!bColumnIsGenerated)
315       Вызывает ControllersHeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName) .DefaultLabel(FText::FromName(ColumnName)) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) )
326 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerModel : ControllerItems)
328   Если (ControllerModel.IsValid())
330     Если (URCVirtualPropertyBase* VirtualProperty = ControllerModel->GetVirtualProperty())
332       Объявляет — const FString ParentCategoryName = VirtualProperty->GetMetadataValue(FRCControllerPropertyInfo::CategoryName);
334       Если (!ParentCategoryName.IsEmpty() && !ValidCategories.Contains(ParentCategoryName))
336         Вызывает VirtualProperty->RemoveMetadataValue(FRCControllerPropertyInfo::CategoryName)
342 Вызывает UpdateRootItems()
344 Вызывает TreeView->RebuildList()
347 Перебор — for (const FRCControllerPanelListItem& Item : SelectedItem)
349   Если (Item.Type == ERCControllerPanelListItemType::Controller && ControllerItems.IsValidIndex(Item.Index))
351     Объявляет — const TSharedPtr<FRCControllerModel> ControllerModel = ControllerItems[Item.Index];
353     Если (ControllerModel.IsValid())
355       Объявляет — const FName SelectedControllerName = ControllerModel->GetPropertyName();
357       Объявляет — const TSharedPtr<FRCControllerModel>* SelectedController = ControllerItems.FindByPredicate([&SelectedControllerName] (const TSharedPtr<FRCControllerModel>& InControllerModel) { // Internal PropertyName is unique, so we use that return InControllerModel.IsValid() && SelectedControllerName == InControllerModel->GetPropertyName(); });
364       Если (SelectedController)
366         Вызывает TreeView->SetItemSelection(Item, true)
372 Вызывает UpdateEntityUsage()
```

<a id="sym-896527"></a>

## SRCControllerPanelList::Reset::__anonfd08f33c0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 242 · function

```
SRCControllerPanelList::Reset::__anonfd08f33c0202(const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B)
```

Лямбда AST · строки 242–255

```
241 Захват лямбды — []
243 Если (A.IsValid() && B.IsValid())
245   Объявляет — const URCVirtualPropertyBase* ControllerA = A->GetVirtualProperty();
246   Объявляет — const URCVirtualPropertyBase* ControllerB = B->GetVirtualProperty();
248   Если (ControllerA && ControllerB)
250     Возвращает ControllerA->FieldId.FastLess(ControllerB->FieldId)
254 Возвращает false
```

<a id="sym-896528"></a>

## SRCControllerPanelList::Reset::__anonfd08f33c0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 260 · function

```
SRCControllerPanelList::Reset::__anonfd08f33c0302(const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B)
```

Лямбда AST · строки 260–273

```
259 Захват лямбды — []
261 Если (A.IsValid() && B.IsValid())
263   Объявляет — const URCVirtualPropertyBase* ControllerA = A->GetVirtualProperty();
264   Объявляет — const URCVirtualPropertyBase* ControllerB = B->GetVirtualProperty();
266   Если (ControllerA && ControllerB)
268     Возвращает ControllerA->DisplayIndex < ControllerB->DisplayIndex
272 Возвращает B.IsValid()
```

<a id="sym-896529"></a>

## SRCControllerPanelList::Reset::__anonfd08f33c0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 297 · function

```
SRCControllerPanelList::Reset::__anonfd08f33c0402(const TSharedPtr<FRCCategoryModel>& A, const TSharedPtr<FRCCategoryModel>& B)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает A->GetCategory()->DisplayIndex < B->GetCategory()->DisplayIndex
```

<a id="sym-896530"></a>

## SRCControllerPanelList::Reset::__anonfd08f33c0502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 359 · function

```
SRCControllerPanelList::Reset::__anonfd08f33c0502(const TSharedPtr<FRCControllerModel>& InControllerModel)
```

Лямбда AST · строки 359–362

```
357 Захват лямбды — [&SelectedControllerName]
361 Возвращает InControllerModel.IsValid() && SelectedControllerName == InControllerModel->GetPropertyName()
```

<a id="sym-896531"></a>

## SRCControllerPanelList::UpdateRootItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 375 · function

```
void SRCControllerPanelList::UpdateRootItems()
```

AST · строки 375–443

```
377 Объявляет — using namespace UE::RemoteControl::UI::Private;
379 Вызывает RootItems.Empty(CategoryItems.Num() + ControllerItems.Num())
381 Цикл — for (int32 Index = 0; Index < CategoryItems.Num(); ++Index)
383   Вызывает RootItems.Emplace( ERCControllerPanelListItemType::Category, Index )
389 Цикл — for (int32 Index = 0; Index < ControllerItems.Num(); ++Index)
391   Если (ControllerItems[Index].IsValid())
393     Если (URCVirtualPropertyBase* VirtualProperty = ControllerItems[Index]->GetVirtualProperty())
395       Если (VirtualProperty->GetMetadataValue(FRCControllerPropertyInfo::CategoryName).IsEmpty())
397         Вызывает RootItems.Emplace( ERCControllerPanelListItemType::Controller, Index )
406 Объявляет — auto GetDisplayIndex = [this](const FRCControllerPanelListItem& InItem) -> int32 { switch (InItem.Type) { default: return INDEX_NONE; case ERCControllerPanelListItemType::Category: if (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid()) { if (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InItem.Index]->GetCategory()) { return Category->DisplayIndex; } } return INDEX_NONE; case ERCControllerPanelListItemType::Controller: if (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid()) { if (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty()) { return Controller->DisplayIndex; } } return INDEX_NONE; } };
437 Вызывает Algo::Sort( RootItems, [&GetDisplayIndex](const FRCControllerPanelListItem& A, const FRCControllerPanelListItem& B) { return GetDisplayIndex(A) < GetDisplayIndex(B); })
```

<a id="sym-896532"></a>

## SRCControllerPanelList::UpdateRootItems::__anonfd08f33c0602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 407 · function

```
int32 SRCControllerPanelList::UpdateRootItems::__anonfd08f33c0602(const FRCControllerPanelListItem& InItem)
```

Лямбда AST · строки 407–435

```
406 Захват лямбды — [this]
408 Выбор ветви — switch (InItem.Type)
410   Ветка default
411     Возвращает INDEX_NONE
413   Ветка ERCControllerPanelListItemType::Category
414     Если (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid())
416       Если (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InItem.Index]->GetCategory())
418         Возвращает Category->DisplayIndex
422     Возвращает INDEX_NONE
424   Ветка ERCControllerPanelListItemType::Controller
425     Если (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid())
427       Если (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty())
429         Возвращает Controller->DisplayIndex
433     Возвращает INDEX_NONE
```

<a id="sym-896533"></a>

## SRCControllerPanelList::UpdateRootItems::__anonfd08f33c0702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 440 · function

```
SRCControllerPanelList::UpdateRootItems::__anonfd08f33c0702(const FRCControllerPanelListItem& A, const FRCControllerPanelListItem& B)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [&GetDisplayIndex]
441 Возвращает GetDisplayIndex(A) < GetDisplayIndex(B)
```

<a id="sym-896534"></a>

## SRCControllerPanelList::OnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 445 · function

```
void SRCControllerPanelList::OnItemRemoved(const FRCControllerPanelListItem & InRemovedItem)
```

AST · строки 445–490

```
448 Если (InRemovedItem.Type != ERCControllerPanelListItemType::Category)
450   Завершает вызов без значения
453 Если (!CategoryItems.IsValidIndex(InRemovedItem.Index) || !CategoryItems[InRemovedItem.Index].IsValid())
455   Завершает вызов без значения
458 Объявляет — TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InRemovedItem.Index]->GetCategory();
460 Если (!Category.IsSet())
462   Завершает вызов без значения
465 Объявляет — const FString CategoryPropertyName = Category->Id.ToString();
468 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < ControllerItems.Num(); ControllerIndex++)
470   Если (ensure(ControllerItems[ControllerIndex]))
472     Если (URCVirtualPropertyBase* Controller = ControllerItems[ControllerIndex]->GetVirtualProperty())
474       Объявляет — using namespace UE::RemoteControl::UI::Private;
476       Если (Controller->GetMetadataValue(FRCControllerPropertyInfo::CategoryName) == CategoryPropertyName)
478         Если (GUndo)
480           Вызывает Controller->Modify()
483         Вызывает Controller->RemoveMetadataValue(FRCControllerPropertyInfo::CategoryName)
489 Вызывает UpdateRootItems()
```

<a id="sym-896535"></a>

## SRCControllerPanelList::OnGenerateWidgetForTree

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 492 · function

```
TSharedRef<ITableRow> SRCControllerPanelList::OnGenerateWidgetForTree(FRCControllerPanelListItem InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 492–517

```
494 Выбор ветви — switch (InItem.Type)
496   Ветка default
497     Выходит из ближайшего цикла или switch — break;
499   Ветка ERCControllerPanelListItemType::Category
500     Если (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid())
502       Возвращает SNew(SRCControllerPanelCategoryRow, OwnerTable, SharedThis(this), InItem) .Style(&RCPanelStyle->TableRowStyle)
505     Выходит из ближайшего цикла или switch — break;
507   Ветка ERCControllerPanelListItemType::Controller
508     Если (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid())
510       Возвращает SNew(SRCControllerPanelControllerRow, OwnerTable, SharedThis(this), InItem) .Style(&RCPanelStyle->TableRowStyle)
513     Выходит из ближайшего цикла или switch — break;
516 Возвращает SNew(STableRow<FRCControllerPanelListItem>, TreeView.ToSharedRef())
```

<a id="sym-896536"></a>

## SRCControllerPanelList::IsItemCategoryExpanded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 519 · function

```
bool SRCControllerPanelList::IsItemCategoryExpanded(FRCControllerPanelListItem InItem) const
```

AST · строки 519–534

```
521 Объявляет — using namespace UE::RemoteControl::UI::Private;
523 Если (InItem.Type != ERCControllerPanelListItemType::Category)
525   Возвращает true
528 Если (TSharedPtr<ITableRow> Row = TreeView->WidgetFromItem(InItem))
530   Возвращает !Row->DoesItemHaveChildren() || Row->IsItemExpanded()
533 Возвращает false
```

<a id="sym-896537"></a>

## SRCControllerPanelList::OnGetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 536 · function

```
void SRCControllerPanelList::OnGetChildren(FRCControllerPanelListItem InItem,TArray<FRCControllerPanelListItem> & OutChildren)
```

AST · строки 536–575

```
538 Объявляет — using namespace UE::RemoteControl::UI::Private;
540 Если (InItem.Type != ERCControllerPanelListItemType::Category)
542   Завершает вызов без значения
545 Если (!CategoryItems.IsValidIndex(InItem.Index) || !CategoryItems[InItem.Index].IsValid())
547   Завершает вызов без значения
550 Объявляет — TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InItem.Index]->GetCategory();
552 Если (!Category.IsSet())
554   Завершает вызов без значения
557 Объявляет — const FString CategoryPropertyName = Category->Id.ToString();
559 Цикл — for (int32 Index = 0; Index < ControllerItems.Num(); ++Index)
561   Если (ControllerItems[Index].IsValid())
563     Если (URCVirtualPropertyBase* VirtualProperty = ControllerItems[Index]->GetVirtualProperty())
565       Если (VirtualProperty->GetMetadataValue(FRCControllerPropertyInfo::CategoryName) == CategoryPropertyName)
567         Вызывает OutChildren.Emplace( ERCControllerPanelListItemType::Controller, Index )
```

<a id="sym-896538"></a>

## SRCControllerPanelList::OnTreeSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 577 · function

```
void SRCControllerPanelList::OnTreeSelectionChanged(FRCControllerPanelListItem InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 577–674

```
579 Объявляет — TSharedPtr<SRCControllerPanel> ControllerPanel = ControllerPanelWeakPtr.Pin();
581 Если (!ControllerPanel.IsValid())
583   Завершает вызов без значения
586 Объявляет — const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanel->GetRemoteControlPanel();
588 Если (!RemoteControlPanel.IsValid())
590   Завершает вызов без значения
593 Объявляет — TSharedPtr<FRCControllerModel> ControllerModel;
595 Если (InItem.Type == ERCControllerPanelListItemType::Controller && ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid())
599   Записывает в ControllerModel значение ControllerItems[InItem.Index].ToSharedRef()
604 Если (ControllerModel != SelectedControllerItemWeakPtr)
606   Записывает в SelectedControllerItemWeakPtr значение ControllerModel
607   Вызывает RemoteControlPanel->OnControllerSelectionChanged.Broadcast(ControllerModel, InSelectInfo)
608   Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(ControllerModel ? ControllerModel->GetSelectedBehaviourModel() : nullptr)
611 Объявляет — URemoteControlPreset* Preset = RemoteControlPanel->GetPreset();
613 Если (!Preset)
615   Завершает вызов без значения
618 Объявляет — TArray<TSharedPtr<FRCLogicModeBase>> SelectedItems = GetSelectedLogicItems();
619 Объявляет — FString NewCategory = FString();
621 Перебор — for (const TSharedPtr<FRCLogicModeBase>& SelectedItem : SelectedItems)
623   Если (!SelectedItem.IsValid())
625     Переходит к следующей итерации — continue;
628   Если (SelectedItem->GetModelType() == FRCCategoryModel::CategoryModelName)
630     Если (TOptional<FRCVirtualPropertyCategory> Category = StaticCastSharedPtr<FRCCategoryModel>(SelectedItem)->GetCategory())
633       Если (NewCategory.IsEmpty())
635         Записывает в NewCategory значение Category->Id.ToString()
638       Иначе
640         Записывает в NewCategory значение FString()
641         Выходит из ближайшего цикла или switch — break;
645   Иначе
645     Если (SelectedItem->GetModelType() == FRCControllerModel::ControllerModelName)
647       Если (URCVirtualPropertyBase* Controller = StaticCastSharedPtr<FRCControllerModel>(SelectedItem)->GetVirtualProperty())
649         Объявляет — using namespace UE::RemoteControl::UI::Private;
650         Объявляет — const FString ControllerCategory = Controller->GetMetadataValue(FRCControllerPropertyInfo::CategoryName);
653         Если (ControllerCategory.IsEmpty())
655           Записывает в NewCategory значение FString()
656           Выходит из ближайшего цикла или switch — break;
659         Иначе
659           Если (NewCategory.IsEmpty())
661             Записывает в NewCategory значение ControllerCategory
664           Иначе
664             Если (NewCategory != ControllerCategory)
666               Записывает в NewCategory значение FString()
667               Выходит из ближайшего цикла или switch — break;
673 Записывает в Preset->NewControllerCategory значение NewCategory
```

<a id="sym-896539"></a>

## SRCControllerPanelList::SelectController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 676 · function

```
void SRCControllerPanelList::SelectController(URCController * InController)
```

AST · строки 676–693

```
678 Цикл — for (int32 Index = 0; Index < ControllerItems.Num(); ++Index)
680   Если (!ensure(ControllerItems[Index].IsValid()))
682     Переходит к следующей итерации — continue;
685   Если (ControllerItems[Index]->GetVirtualProperty() == InController)
687     Вызывает TreeView->SetSelection({ ERCControllerPanelListItemType::Controller, Index })
```

<a id="sym-896540"></a>

## SRCControllerPanelList::OnControllerAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 695 · function

```
void SRCControllerPanelList::OnControllerAdded(const FName & InNewPropertyName)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает Reset()
```

<a id="sym-896541"></a>

## SRCControllerPanelList::OnNotifyPreChangeProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 700 · function

```
void SRCControllerPanelList::OnNotifyPreChangeProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 700–706

```
702 Если (URemoteControlPreset* Preset = GetPreset())
704   Вызывает Preset->OnNotifyPreChangeVirtualProperty(PropertyChangedEvent)
```

<a id="sym-896542"></a>

## SRCControllerPanelList::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 708 · function

```
void SRCControllerPanelList::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 708–714

```
710 Если (URemoteControlPreset* Preset = GetPreset())
712   Вызывает Preset->OnModifyController(PropertyChangedEvent)
```

<a id="sym-896543"></a>

## SRCControllerPanelList::OnControllerValueTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 716 · function

```
void SRCControllerPanelList::OnControllerValueTypeChanged(URCVirtualPropertyBase * InController,EPropertyBagPropertyType InValueType)
```

AST · строки 716–725

```
718 Если (InController)
720   Вызывает MultiControllers.UpdateFieldIdValueType(InController->FieldId, InValueType)
721   Вызывает Reset()
```

<a id="sym-896544"></a>

## SRCControllerPanelList::OnControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 727 · function

```
void SRCControllerPanelList::OnControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel,bool bInIsMultiController)
```

AST · строки 727–746

```
729 Если (bInIsMultiController)
731   Если (const URCVirtualPropertyBase* Controller = InControllerModel->GetVirtualProperty())
733     Объявляет — FRCMultiController MultiController = MultiControllers.GetMultiController(Controller->FieldId);
735     Если (MultiController.IsValid())
737       Вызывает MultiController.UpdateHandledControllersValue()
742 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
744   Вызывает RemoteControlPanel->OnControllerValueChangedDelegate.Broadcast(InControllerModel)
```

<a id="sym-896545"></a>

## SRCControllerPanelList::OnEmptyControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 749 · function

```
void SRCControllerPanelList::OnEmptyControllers()
```

AST · строки 749–761

```
751 Если (TSharedPtr< SRCControllerPanel> ControllerPanel = ControllerPanelWeakPtr.Pin())
753   Если (TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanel->GetRemoteControlPanel())
755     Вызывает RemoteControlPanel->OnControllerSelectionChanged.Broadcast(nullptr, ESelectInfo::Direct)
756     Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(nullptr)
759   Вызывает Reset()
```

<a id="sym-896546"></a>

## SRCControllerPanelList::OnControllerContainerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 763 · function

```
void SRCControllerPanelList::OnControllerContainerModified()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 763–766

```
765 Вызывает Reset()
```

<a id="sym-896547"></a>

## SRCControllerPanelList::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 768 · function

```
void SRCControllerPanelList::BroadcastOnItemRemoved()
```

AST · строки 768–775

```
770 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanelWeakPtr.Pin()->GetRemoteControlPanel())
772   Вызывает RemoteControlPanel->OnControllerSelectionChanged.Broadcast(nullptr, ESelectInfo::Direct)
773   Вызывает RemoteControlPanel->OnBehaviourSelectionChanged.Broadcast(nullptr)
```

<a id="sym-896548"></a>

## SRCControllerPanelList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 777 · function

```
URemoteControlPreset * SRCControllerPanelList::GetPreset()
```

AST · строки 777–785

```
779 Если (ControllerPanelWeakPtr.IsValid())
781   Возвращает ControllerPanelWeakPtr.Pin()->GetPreset()
784 Возвращает nullptr
```

<a id="sym-896549"></a>

## SRCControllerPanelList::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 787 · function

```
bool SRCControllerPanelList::IsListFocused() const
```

AST · строки 787–790

```
789 Возвращает TreeView->HasAnyUserFocus().IsSet() || ContextMenuWidgetCached.IsValid()
```

<a id="sym-896550"></a>

## SRCControllerPanelList::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 792 · function

```
void SRCControllerPanelList::DeleteSelectedPanelItems()
```

AST · строки 792–890

```
794 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteSelectedItems", "Delete Selected Items"));
795 Объявляет — TArray<FRCControllerPanelListItem> SelectedItems = TreeView->GetSelectedItems();
797 Объявляет — TArray<TSharedPtr<FRCCategoryModel>> SelectedCategories;
798 Вызывает SelectedCategories.Reserve(SelectedItems.Num())
800 Объявляет — TArray<int32> SelectedCategoryIndices;
801 Вызывает SelectedCategoryIndices.Reserve(SelectedItems.Num())
803 Объявляет — TArray<TSharedPtr<FRCControllerModel>> SelectedControllers;
804 Вызывает SelectedControllers.Reserve(SelectedItems.Num())
806 Объявляет — TArray<int32> SelectedControllerIndices;
807 Вызывает SelectedControllerIndices.Reserve(SelectedItems.Num())
809 Объявляет — TSet<FString> CategoryNames;
811 Перебор — for (const FRCControllerPanelListItem& Item : SelectedItems)
813   Выбор ветви — switch (Item.Type)
815     Ветка ERCControllerPanelListItemType::Category
816       Если (CategoryItems.IsValidIndex(Item.Index) && CategoryItems[Item.Index].IsValid())
818         Вызывает SelectedCategories.Add(CategoryItems[Item.Index])
819         Вызывает SelectedCategoryIndices.Add(Item.Index)
820         Вызывает CategoryNames.Add(CategoryItems[Item.Index]->GetId().ToString())
822       Выходит из ближайшего цикла или switch — break;
824     Ветка ERCControllerPanelListItemType::Controller
825       Если (ControllerItems.IsValidIndex(Item.Index) && ControllerItems[Item.Index].IsValid())
827         Вызывает SelectedControllers.Add(ControllerItems[Item.Index])
828         Вызывает SelectedControllerIndices.Add(Item.Index)
830       Выходит из ближайшего цикла или switch — break;
835 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < ControllerItems.Num(); ++ControllerIndex)
837   Если (!SelectedControllerIndices.Contains(ControllerIndex))
839     Если (ControllerItems[ControllerIndex].IsValid())
841       Если (URCVirtualPropertyBase* Controller = ControllerItems[ControllerIndex]->GetVirtualProperty())
843         Объявляет — using namespace UE::RemoteControl::UI::Private;
844         Объявляет — const FString Category = Controller->GetMetadataValue(FRCControllerPropertyInfo::CategoryName);
846         Если (!Category.IsEmpty() && CategoryNames.Contains(Category))
848           Вызывает SelectedControllers.Add(ControllerItems[ControllerIndex])
849           Вызывает SelectedControllerIndices.Add(ControllerIndex)
856 Объявляет — const bool bDeletedCategories = DeleteItemsFromLogicPanel<FRCCategoryModel>(CategoryItems, SelectedCategories);
858 Если (bDeletedCategories)
860   Вызывает CategoryNames.Reserve(SelectedCategoryIndices.Num())
862   Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedCategoryIndices.Num(); ++SelectedIndex)
864     Вызывает OnItemRemoved({ ERCControllerPanelListItemType::Category, SelectedCategoryIndices[SelectedIndex] })
871 Объявляет — const bool bDeletedControllers = DeleteItemsFromLogicPanel<FRCControllerModel>(ControllerItems, SelectedControllers);
873 Если (bDeletedControllers)
875   Цикл — for (int32 Index = 0; Index < SelectedControllerIndices.Num(); ++Index)
877     Вызывает OnItemRemoved({ ERCControllerPanelListItemType::Controller, SelectedControllerIndices[Index] })
883   Вызывает UpdateEntityUsage()
886 Если (!bDeletedCategories && !bDeletedControllers)
888   Вызывает Transaction.Cancel()
```

<a id="sym-896551"></a>

## SRCControllerPanelList::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 892 · function

```
TArray<FRCControllerPanelListItem> SRCControllerPanelList::GetSelectedItems() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-896552"></a>

## SRCControllerPanelList::GetSelectedControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 897 · function

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::GetSelectedControllers() const
```

AST · строки 897–920

```
899 Объявляет — TArray<FRCControllerPanelListItem> SelectedItems = TreeView->GetSelectedItems();
901 Объявляет — TArray<TSharedPtr<FRCControllerModel>> SelectedControllers;
902 Вызывает SelectedControllers.Reserve(SelectedItems.Num())
904 Перебор — for (const FRCControllerPanelListItem& Item : SelectedItems)
906   Если (Item.Type != ERCControllerPanelListItemType::Controller)
908     Переходит к следующей итерации — continue;
911   Если (!ControllerItems.IsValidIndex(Item.Index) || !ControllerItems[Item.Index].IsValid())
913     Переходит к следующей итерации — continue;
916   Вызывает SelectedControllers.Add(ControllerItems[Item.Index])
919 Возвращает SelectedControllers
```

<a id="sym-896553"></a>

## SRCControllerPanelList::GetSelectedCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 922 · function

```
TArray<TSharedPtr<FRCCategoryModel>> SRCControllerPanelList::GetSelectedCategories() const
```

AST · строки 922–945

```
924 Объявляет — TArray<FRCControllerPanelListItem> SelectedItems = TreeView->GetSelectedItems();
926 Объявляет — TArray<TSharedPtr<FRCCategoryModel>> SelectedCategories;
927 Вызывает SelectedCategories.Reserve(SelectedItems.Num())
929 Перебор — for (const FRCControllerPanelListItem& Item : SelectedItems)
931   Если (Item.Type != ERCControllerPanelListItemType::Category)
933     Переходит к следующей итерации — continue;
936   Если (!CategoryItems.IsValidIndex(Item.Index) || !CategoryItems[Item.Index].IsValid())
938     Переходит к следующей итерации — continue;
941   Вызывает SelectedCategories.Add(CategoryItems[Item.Index])
944 Возвращает SelectedCategories
```

<a id="sym-896554"></a>

## SRCControllerPanelList::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 947 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCControllerPanelList::GetSelectedLogicItems()
```

AST · строки 947–954

```
949 Объявляет — TArray<TSharedPtr<FRCLogicModeBase>> Items;
950 Вызывает Items.Append(GetSelectedCategories())
951 Вызывает Items.Append(GetSelectedControllers())
953 Возвращает Items
```

<a id="sym-896555"></a>

## SRCControllerPanelList::NotifyPreChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 956 · function

```
void SRCControllerPanelList::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 956–967

```
961 Если (FEditPropertyChain::TDoubleLinkedListNode* ActiveMemberNode = PropertyAboutToChange->GetActiveMemberNode())
963   Объявляет — FPropertyChangedEvent PropertyChangedEvent(ActiveMemberNode->GetValue());
965   Вызывает OnNotifyPreChangeProperties(PropertyChangedEvent)
```

<a id="sym-896556"></a>

## SRCControllerPanelList::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 969 · function

```
void SRCControllerPanelList::EnterRenameMode()
```

AST · строки 969–975

```
971 Если (TSharedPtr<FRCControllerModel> SelectedItem = SelectedControllerItemWeakPtr.Pin())
973   Вызывает SelectedItem->EnterDescriptionEditingMode()
```

<a id="sym-896557"></a>

## SRCControllerPanelList::FindCategoryItemByListItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 977 · function

```
TSharedPtr<FRCCategoryModel> SRCControllerPanelList::FindCategoryItemByListItem(const FRCControllerPanelListItem & InItem) const
```

AST · строки 977–988

```
979 Если (InItem.Type == ERCControllerPanelListItemType::Category)
981   Если (CategoryItems.IsValidIndex(InItem.Index))
983     Возвращает CategoryItems[InItem.Index]
987 Возвращает nullptr
```

<a id="sym-896558"></a>

## SRCControllerPanelList::FindControllerItemByListItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 990 · function

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemByListItem(const FRCControllerPanelListItem & InItem) const
```

AST · строки 990–998

```
992 Если (InItem.Type == ERCControllerPanelListItemType::Controller && ControllerItems.IsValidIndex(InItem.Index))
994   Возвращает ControllerItems[InItem.Index]
997 Возвращает nullptr
```

<a id="sym-896559"></a>

## SRCControllerPanelList::FindControllerItemById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1000 · function

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemById(const FGuid & InId) const
```

AST · строки 1000–1011

```
1002 Перебор — for (TSharedPtr<FRCControllerModel> ControllerItem : ControllerItems)
1004   Если (ControllerItem && ControllerItem->GetId() == InId)
1006     Возвращает ControllerItem
1010 Возвращает nullptr
```

<a id="sym-896560"></a>

## SRCControllerPanelList::FindControllerItemByPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1013 · function

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemByPropertyName(const FName & InPropertyName) const
```

AST · строки 1013–1029

```
1015 Если (InPropertyName.IsNone())
1017   Возвращает nullptr
1020 Перебор — for (TSharedPtr<FRCControllerModel> ControllerItem : ControllerItems)
1022   Если (ControllerItem && ControllerItem->GetPropertyName() == InPropertyName)
1024     Возвращает ControllerItem
1028 Возвращает nullptr
```

<a id="sym-896561"></a>

## SRCControllerPanelList::FindControllerItemsById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1031 · function

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::FindControllerItemsById(TConstArrayView<FGuid> InIds)
```

AST · строки 1031–1045

```
1033 Объявляет — TArray<TSharedPtr<FRCControllerModel>> FoundControllerItems;
1034 Вызывает FoundControllerItems.Reserve(InIds.Num())
1036 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerItem : ControllerItems)
1038   Если (ControllerItem.IsValid() && InIds.Contains(ControllerItem->GetId()))
1040     Вызывает FoundControllerItems.Add(ControllerItem)
1044 Возвращает FoundControllerItems
```

<a id="sym-896562"></a>

## SRCControllerPanelList::FindControllerItemsByObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1047 · function

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::FindControllerItemsByObject(TConstArrayView<URCController * > InControllers)
```

AST · строки 1047–1061

```
1049 Объявляет — TArray<TSharedPtr<FRCControllerModel>> FoundControllerItems;
1050 Вызывает FoundControllerItems.Reserve(InControllers.Num())
1052 Перебор — for (const TSharedPtr<FRCControllerModel>& ControllerItem : ControllerItems)
1054   Если (ControllerItem.IsValid() && InControllers.Contains(ControllerItem->GetVirtualProperty()))
1056     Вызывает FoundControllerItems.Add(ControllerItem)
1060 Возвращает FoundControllerItems
```

<a id="sym-896563"></a>

## SRCControllerPanelList::FindListItemByControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1063 · function

```
FRCControllerPanelListItem SRCControllerPanelList::FindListItemByControllerItem(const TSharedRef<FRCControllerModel> & InModel) const
```

AST · строки 1063–1076

```
1065 Объявляет — URCVirtualPropertyBase* InController = InModel->GetVirtualProperty();
1067 Цикл — for (int32 Index = 0; Index < ControllerItems.Num(); ++Index)
1069   Если (ControllerItems[Index].IsValid() && ControllerItems[Index]->GetVirtualProperty() == InController)
1071     Возвращает {ERCControllerPanelListItemType::Controller, Index}
1075 Возвращает UE::RemoteControl::UI::Private::ControllerPanelListItem::None
```

<a id="sym-896564"></a>

## SRCControllerPanelList::FindListItemByCategoryItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1078 · function

```
FRCControllerPanelListItem SRCControllerPanelList::FindListItemByCategoryItem(const TSharedRef<FRCCategoryModel> & InModel) const
```

AST · строки 1078–1091

```
1080 Объявляет — const FGuid InCategoryId = InModel->GetId();
1082 Цикл — for (int32 Index = 0; Index < CategoryItems.Num(); ++Index)
1084   Если (CategoryItems[Index].IsValid() && CategoryItems[Index]->GetId() == InCategoryId)
1086     Возвращает {ERCControllerPanelListItemType::Category, Index}
1090 Возвращает UE::RemoteControl::UI::Private::ControllerPanelListItem::None
```

<a id="sym-896565"></a>

## SRCControllerPanelList::ReorderItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1093 · function

```
bool SRCControllerPanelList::ReorderItems(TConstArrayView<FRCControllerPanelListItem> InItemsToMove,FRCControllerPanelListItem InDroppedOnItem,EItemDropZone InDropZone)
```

AST · строки 1093–1468

```
1095 Если (InItemsToMove.Contains(InDroppedOnItem))
1097   Возвращает false
1101 Выбор ветви — switch (InDroppedOnItem.Type)
1103   Ветка ERCControllerPanelListItemType::None
1104     Возвращает false
1106   Ветка ERCControllerPanelListItemType::Category
1107     Если (!CategoryItems.IsValidIndex(InDroppedOnItem.Index) || !CategoryItems[InDroppedOnItem.Index].IsValid())
1109       Возвращает false
1111     Выходит из ближайшего цикла или switch — break;
1113   Ветка ERCControllerPanelListItemType::Controller
1114     Если (!ControllerItems.IsValidIndex(InDroppedOnItem.Index) || !ControllerItems[InDroppedOnItem.Index].IsValid())
1116       Возвращает false
1118     Выходит из ближайшего цикла или switch — break;
1121 Объявляет — using namespace UE::RemoteControl::UI::Private;
1124 Если (InDroppedOnItem.Type == ERCControllerPanelListItemType::Category && InDropZone == EItemDropZone::OntoItem)
1126   Если (TSharedPtr<FRCCategoryModel> DroppedOnCategory = FindCategoryItemByListItem(InDroppedOnItem))
1128     Если (TOptional<FRCVirtualPropertyCategory> Category = DroppedOnCategory->GetCategory())
1130       Объявляет — const FString CategoryId = Category->Id.ToString();
1131       Объявляет — int32 MaxControllerIndex = INDEX_NONE;
1133       Цикл — for (int32 Index = 0; Index < ControllerItems.Num(); ++Index)
1135         Если (ControllerItems[Index].IsValid())
1137           Если (URCVirtualPropertyBase* Controller = ControllerItems[Index]->GetVirtualProperty())
1139             Объявляет — const FString ControllerCategory = Controller->GetMetadataValue(FRCControllerPropertyInfo::CategoryName);
1141             Если (ControllerCategory == CategoryId)
1143               Записывает в MaxControllerIndex значение FMath::Max(MaxControllerIndex, Index)
1149       Если (MaxControllerIndex != INDEX_NONE)
1151         Записывает в InDroppedOnItem значение {ERCControllerPanelListItemType::Controller, MaxControllerIndex}
1152         Записывает в InDropZone значение EItemDropZone::BelowItem
1159 Объявляет — TMap<FName, TArray<FRCControllerPanelListItem>> Tree;
1160 Вызывает Tree.Add(NAME_None)
1162 Перебор — for (const TSharedPtr<FRCCategoryModel>& CategoryModel : CategoryItems)
1164   Если (TOptional<FRCVirtualPropertyCategory> Category = CategoryModel->GetCategory())
1166     Вызывает Tree.Add(*Category->Id.ToString())
1170 Объявляет — auto AddDroppedItems = [this, &InItemsToMove, &Tree](FName InCategoryName = NAME_None) { for (const FRCControllerPanelListItem& DroppedItem : InItemsToMove) { // Force categories into the root list if (DroppedItem.Type == ERCControllerPanelListItemType::Category) { Tree[NAME_None].Add(DroppedItem); } else { if (!Tree.Contains(InCategoryName)) { InCategoryName = NAME_None; } Tree[InCategoryName].Add(DroppedItem); if (URCVirtualPropertyBase* Controller = ControllerItems[DroppedItem.Index]->GetVirtualProperty()) { using namespace UE::RemoteControl::UI::Private; if (InCategoryName.IsNone()) { Controller->RemoveMetadataValue(FRCControllerPropertyInfo::CategoryName); } else { Controller->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, InCategoryName.ToString()); } } } } };
1205 Объявляет — int32 CategoryIndex = 0;
1206 Объявляет — int32 ControllerIndex = 0;
1208 Объявляет — auto GetNextItem = [this, &InItemsToMove, &CategoryIndex, &ControllerIndex]() -> FRCControllerPanelListItem { int32 NextCategoryIndex = INDEX_NONE; int32 NextControllerIndex = INDEX_NONE; // We may possibly have invalid or missing categories while (CategoryIndex < CategoryItems.Num()) { const FRCControllerPanelListItem CategoryItem = {ERCControllerPanelListItemType::Category, CategoryIndex}; if (CategoryItems[CategoryIndex].IsValid() && !InItemsToMove.Contains(CategoryItem)) { if (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[CategoryIndex]->GetCategory()) { NextCategoryIndex = Category->DisplayIndex; break; } } ++CategoryIndex; } // We may possibly have invalid or missing controllers while (ControllerIndex < ControllerItems.Num()) { const FRCControllerPanelListItem ControllerItem = {ERCControllerPanelListItemType::Controller, ControllerIndex}; if (ControllerItems[ControllerIndex].IsValid() && !InItemsToMove.Contains(ControllerItem)) { if (URCVirtualPropertyBase* Controller = ControllerItems[ControllerIndex]->GetVirtualProperty()) { NextControllerIndex = Controller->DisplayIndex; break; } } ++ControllerIndex; } if (NextCategoryIndex != INDEX_NONE && NextControllerIndex != INDEX_NONE) { if (NextCategoryIndex <= NextControllerIndex) { return {ERCControllerPanelListItemType::Category, CategoryIndex++}; } else { return {ERCControllerPanelListItemType::Controller, ControllerIndex++}; } } else if (NextCategoryIndex != INDEX_NONE) { return {ERCControllerPanelListItemType::Category, CategoryIndex++}; } else if (NextControllerIndex != INDEX_NONE) { return {ERCControllerPanelListItemType::Controller, ControllerIndex++}; } else { return UE::RemoteControl::UI::Private::ControllerPanelListItem::None; } };
1272 Объявляет — FRCControllerPanelListItem NextItem = GetNextItem();
1274 Цикл с условием — while (NextItem.Type != ERCControllerPanelListItemType::None)
1276   Объявляет — const bool bIsDroppedOnItem = (NextItem == InDroppedOnItem);
1277   Объявляет — FName ItemCategory = NAME_None;
1279   Если (NextItem.Type == ERCControllerPanelListItemType::Controller)
1281     Записывает в ItemCategory значение *ControllerItems[NextItem.Index]->GetVirtualProperty()->GetMetadataValue(FRCControllerPropertyInfo::CategoryName)
1285   Объявляет — TArray<FRCControllerPanelListItem>* CategoryArray = Tree.Find(ItemCategory);
1287   Если (!CategoryArray)
1289     Записывает в ItemCategory значение NAME_None
1290     Записывает в CategoryArray значение Tree.Find(ItemCategory)
1293   Если (bIsDroppedOnItem && InDropZone == EItemDropZone::AboveItem)
1295     Вызывает AddDroppedItems(ItemCategory)
1298   Если (!InItemsToMove.Contains(NextItem))
1300     Вызывает CategoryArray->Add(NextItem)
1303   Если (bIsDroppedOnItem)
1305     Если (InDropZone == EItemDropZone::OntoItem)
1307       Если (NextItem.Type == ERCControllerPanelListItemType::Category)
1309         Вызывает AddDroppedItems(*CategoryItems[NextItem.Index]->GetCategory()->Id.ToString())
1311       Иначе
1313         Вызывает AddDroppedItems(ItemCategory)
1316     Иначе
1316       Если (InDropZone == EItemDropZone::BelowItem)
1318         Вызывает AddDroppedItems(ItemCategory)
1322   Записывает в NextItem значение GetNextItem()
1325 Объявляет — auto GetDisplayIndex = [this](const FRCControllerPanelListItem& InItem) -> int32 { switch (InItem.Type) { default: break; case ERCControllerPanelListItemType::Category: if (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid()) { } break; case ERCControllerPanelListItemType::Controller: if (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid()) { if (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty()) { return Controller->DisplayIndex; } } break; } return INDEX_NONE; };
1353 Объявляет — auto SetDisplayIndex = [this](const FRCControllerPanelListItem& InItem, int32 InDisplayIndex) { switch (InItem.Type) { default: return; case ERCControllerPanelListItemType::Category: if (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid()) { if (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InItem.Index]->GetCategory()) { // Already has Modify() called CategoryItems[InItem.Index]->SetDisplayIndex(InDisplayIndex); } } return; case ERCControllerPanelListItemType::Controller: if (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid()) { if (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty()) { if (GUndo) { Controller->Modify(); } Controller->DisplayIndex = InDisplayIndex; } } return; } };
1388 Объявляет — int32 DisplayIndex = 0;
1389 Записывает в RootItems значение Tree[NAME_None]
1391 Перебор — for (const FRCControllerPanelListItem& RootItem : RootItems)
1393   Вызывает SetDisplayIndex(RootItem, DisplayIndex)
1394   Операция — ++DisplayIndex
1396   Если (RootItem.Type == ERCControllerPanelListItemType::Category)
1398     Если (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[RootItem.Index]->GetCategory())
1400       Объявляет — const FName CategoryName = *Category->Id.ToString();
1402       Перебор — for (const FRCControllerPanelListItem& CategoryItem : Tree[CategoryName])
1404         Вызывает SetDisplayIndex(CategoryItem, DisplayIndex)
1405         Операция — ++DisplayIndex
1411 Вызывает Algo::Sort( CategoryItems, [](const TSharedPtr<FRCCategoryModel>& A, const TSharedPtr<FRCCategoryModel>& B) { int32 DisplayIndexA = INDEX_NONE; int32 DisplayIndexB = INDEX_NONE; if (A.IsValid()) { if (TOptional<FRCVirtualPropertyCategory> Category = A->GetCategory()) { DisplayIndexA = Category->DisplayIndex; } } if (B.IsValid()) { if (TOptional<FRCVirtualPropertyCategory> Category = B->GetCategory()) { DisplayIndexB = Category->DisplayIndex; } } return DisplayIndexA < DisplayIndexB; } )
1438 Вызывает Algo::Sort( ControllerItems, [](const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B) { int32 DisplayIndexA = INDEX_NONE; int32 DisplayIndexB = INDEX_NONE; if (A.IsValid()) { if (URCVirtualPropertyBase* Controller = A->GetVirtualProperty()) { DisplayIndexA = Controller->DisplayIndex; } } if (B.IsValid()) { if (URCVirtualPropertyBase* Controller = B->GetVirtualProperty()) { DisplayIndexB = Controller->DisplayIndex; } } return DisplayIndexA < DisplayIndexB; } )
1465 Вызывает Reset()
1467 Возвращает true
```

<a id="sym-896566"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1171 · function

```
SRCControllerPanelList::ReorderItems::__anonfd08f33c0802(FName InCategoryName = NAME_None)
```

Лямбда AST · строки 1171–1203

```
1170 Захват лямбды — [this, &InItemsToMove, &Tree]
1172 Перебор — for (const FRCControllerPanelListItem& DroppedItem : InItemsToMove)
1175   Если (DroppedItem.Type == ERCControllerPanelListItemType::Category)
1177     Вызывает Tree[NAME_None].Add(DroppedItem)
1179   Иначе
1181     Если (!Tree.Contains(InCategoryName))
1183       Записывает в InCategoryName значение NAME_None
1186     Вызывает Tree[InCategoryName].Add(DroppedItem)
1188     Если (URCVirtualPropertyBase* Controller = ControllerItems[DroppedItem.Index]->GetVirtualProperty())
1190       Объявляет — using namespace UE::RemoteControl::UI::Private;
1192       Если (InCategoryName.IsNone())
1194         Вызывает Controller->RemoveMetadataValue(FRCControllerPropertyInfo::CategoryName)
1196       Иначе
1198         Вызывает Controller->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, InCategoryName.ToString())
```

<a id="sym-896567"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1209 · function

```
FRCControllerPanelListItem SRCControllerPanelList::ReorderItems::__anonfd08f33c0902()
```

Лямбда AST · строки 1209–1270

```
1208 Захват лямбды — [this, &InItemsToMove, &CategoryIndex, &ControllerIndex]
1210 Объявляет — int32 NextCategoryIndex = INDEX_NONE;
1211 Объявляет — int32 NextControllerIndex = INDEX_NONE;
1214 Цикл с условием — while (CategoryIndex < CategoryItems.Num())
1216   Объявляет — const FRCControllerPanelListItem CategoryItem = {ERCControllerPanelListItemType::Category, CategoryIndex};
1218   Если (CategoryItems[CategoryIndex].IsValid() && !InItemsToMove.Contains(CategoryItem))
1220     Если (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[CategoryIndex]->GetCategory())
1222       Записывает в NextCategoryIndex значение Category->DisplayIndex
1223       Выходит из ближайшего цикла или switch — break;
1227   Операция — ++CategoryIndex
1231 Цикл с условием — while (ControllerIndex < ControllerItems.Num())
1233   Объявляет — const FRCControllerPanelListItem ControllerItem = {ERCControllerPanelListItemType::Controller, ControllerIndex};
1235   Если (ControllerItems[ControllerIndex].IsValid() && !InItemsToMove.Contains(ControllerItem))
1237     Если (URCVirtualPropertyBase* Controller = ControllerItems[ControllerIndex]->GetVirtualProperty())
1239       Записывает в NextControllerIndex значение Controller->DisplayIndex
1240       Выходит из ближайшего цикла или switch — break;
1244   Операция — ++ControllerIndex
1247 Если (NextCategoryIndex != INDEX_NONE && NextControllerIndex != INDEX_NONE)
1249   Если (NextCategoryIndex <= NextControllerIndex)
1251     Возвращает {ERCControllerPanelListItemType::Category, CategoryIndex++}
1253   Иначе
1255     Возвращает {ERCControllerPanelListItemType::Controller, ControllerIndex++}
1258 Иначе
1258   Если (NextCategoryIndex != INDEX_NONE)
1260     Возвращает {ERCControllerPanelListItemType::Category, CategoryIndex++}
1262   Иначе
1262     Если (NextControllerIndex != INDEX_NONE)
1264       Возвращает {ERCControllerPanelListItemType::Controller, ControllerIndex++}
1266     Иначе
1268       Возвращает UE::RemoteControl::UI::Private::ControllerPanelListItem::None
```

<a id="sym-896568"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1326 · function

```
int32 SRCControllerPanelList::ReorderItems::__anonfd08f33c0a02(const FRCControllerPanelListItem& InItem)
```

Лямбда AST · строки 1326–1351

```
1325 Захват лямбды — [this]
1327 Выбор ветви — switch (InItem.Type)
1329   Ветка default
1330     Выходит из ближайшего цикла или switch — break;
1332   Ветка ERCControllerPanelListItemType::Category
1333     Если (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid())
1337     Выходит из ближайшего цикла или switch — break;
1339   Ветка ERCControllerPanelListItemType::Controller
1340     Если (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid())
1342       Если (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty())
1344         Возвращает Controller->DisplayIndex
1347     Выходит из ближайшего цикла или switch — break;
1350 Возвращает INDEX_NONE
```

<a id="sym-896569"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1354 · function

```
SRCControllerPanelList::ReorderItems::__anonfd08f33c0b02(const FRCControllerPanelListItem& InItem, int32 InDisplayIndex)
```

Лямбда AST · строки 1354–1386

```
1353 Захват лямбды — [this]
1355 Выбор ветви — switch (InItem.Type)
1357   Ветка default
1358     Завершает вызов без значения
1360   Ветка ERCControllerPanelListItemType::Category
1361     Если (CategoryItems.IsValidIndex(InItem.Index) && CategoryItems[InItem.Index].IsValid())
1363       Если (TOptional<FRCVirtualPropertyCategory> Category = CategoryItems[InItem.Index]->GetCategory())
1366         Вызывает CategoryItems[InItem.Index]->SetDisplayIndex(InDisplayIndex)
1369     Завершает вызов без значения
1371   Ветка ERCControllerPanelListItemType::Controller
1372     Если (ControllerItems.IsValidIndex(InItem.Index) && ControllerItems[InItem.Index].IsValid())
1374       Если (URCVirtualPropertyBase* Controller = ControllerItems[InItem.Index]->GetVirtualProperty())
1376         Если (GUndo)
1378           Вызывает Controller->Modify()
1381         Записывает в Controller->DisplayIndex значение InDisplayIndex
1384     Завершает вызов без значения
```

<a id="sym-896570"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1414 · function

```
SRCControllerPanelList::ReorderItems::__anonfd08f33c0c02(const TSharedPtr<FRCCategoryModel>& A, const TSharedPtr<FRCCategoryModel>& B)
```

Лямбда AST · строки 1414–1435

```
1413 Захват лямбды — []
1415 Объявляет — int32 DisplayIndexA = INDEX_NONE;
1416 Объявляет — int32 DisplayIndexB = INDEX_NONE;
1418 Если (A.IsValid())
1420   Если (TOptional<FRCVirtualPropertyCategory> Category = A->GetCategory())
1422     Записывает в DisplayIndexA значение Category->DisplayIndex
1426 Если (B.IsValid())
1428   Если (TOptional<FRCVirtualPropertyCategory> Category = B->GetCategory())
1430     Записывает в DisplayIndexB значение Category->DisplayIndex
1434 Возвращает DisplayIndexA < DisplayIndexB
```

<a id="sym-896571"></a>

## SRCControllerPanelList::ReorderItems::__anonfd08f33c0d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1441 · function

```
SRCControllerPanelList::ReorderItems::__anonfd08f33c0d02(const TSharedPtr<FRCControllerModel>& A, const TSharedPtr<FRCControllerModel>& B)
```

Лямбда AST · строки 1441–1462

```
1440 Захват лямбды — []
1442 Объявляет — int32 DisplayIndexA = INDEX_NONE;
1443 Объявляет — int32 DisplayIndexB = INDEX_NONE;
1445 Если (A.IsValid())
1447   Если (URCVirtualPropertyBase* Controller = A->GetVirtualProperty())
1449     Записывает в DisplayIndexA значение Controller->DisplayIndex
1453 Если (B.IsValid())
1455   Если (URCVirtualPropertyBase* Controller = B->GetVirtualProperty())
1457     Записывает в DisplayIndexB значение Controller->DisplayIndex
1461 Возвращает DisplayIndexA < DisplayIndexB
```

<a id="sym-896572"></a>

## GetExposedEntityDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1470 · function

```
TSharedPtr<FExposedEntityDragDrop> GetExposedEntityDragDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 1470–1481

```
1472 Если (DragDropOperation)
1474   Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>())
1476     Возвращает StaticCastSharedPtr<FExposedEntityDragDrop>(DragDropOperation)
1480 Возвращает nullptr
```

<a id="sym-896573"></a>

## SRCControllerPanelList::IsEntitySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1483 · function

```
bool SRCControllerPanelList::IsEntitySupported(const FGuid ExposedEntityId)
```

AST · строки 1483–1494

```
1485 Если (URemoteControlPreset* Preset = GetPreset())
1487   Если (const TSharedPtr<const FRemoteControlProperty>& RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
1489     Возвращает UE::RCControllers::CanCreateControllerFromEntity(RemoteControlProperty)
1493 Возвращает false
```

<a id="sym-896574"></a>

## SRCControllerPanelList::OnAllowDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1496 · function

```
bool SRCControllerPanelList::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 1496–1524

```
1498 Если (IsTreeViewHovered())
1500   Записывает в bIsAnyControllerItemEligibleForDragDrop значение false
1503 Иначе
1503   Если (bIsAnyControllerItemEligibleForDragDrop)
1505     Возвращает false
1508 Если (TSharedPtr<FExposedEntityDragDrop> DragDropOp = GetExposedEntityDragDrop(DragDropOperation))
1511   Объявляет — const TArray<FGuid>& ExposedEntitiesIds = DragDropOp->GetSelectedFieldsId();
1515   Перебор — for (const FGuid& EntityId : ExposedEntitiesIds)
1517     Если (IsEntitySupported(EntityId))
1519       Возвращает true
1523 Возвращает false
```

<a id="sym-896575"></a>

## SRCControllerPanelList::OnControllerTreeViewDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1526 · function

```
FReply SRCControllerPanelList::OnControllerTreeViewDragDrop(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

AST · строки 1526–1558

```
1528 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1529 Если (!Preset)
1531   Возвращает FReply::Handled()
1534 Если (TSharedPtr<FExposedEntityDragDrop> DragDropOp = GetExposedEntityDragDrop(InDragDropOperation))
1536   Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoBindEntities", "Auto bind entities to controllers"));
1537   Объявляет — const FString OldDefault = Preset->NewControllerCategory;
1538   Записывает в Preset->NewControllerCategory значение FString()
1540   Объявляет — bool bModified = false;
1541   Перебор — for (const FGuid& ExposedEntityId : DragDropOp->GetSelectedFieldsId())
1543     Если (TSharedPtr<const FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(ExposedEntityId).Pin())
1545       Обновляет bModified операцией |= с CreateAutoBindForProperty(RemoteControlProperty)
1549   Записывает в Preset->NewControllerCategory значение OldDefault
1551   Если (!bModified)
1553     Вызывает Transaction.Cancel()
1557 Возвращает FReply::Handled()
```

<a id="sym-896576"></a>

## SRCControllerPanelList::CreateAutoBindForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1560 · function

```
bool SRCControllerPanelList::CreateAutoBindForProperty(TSharedPtr<const FRemoteControlProperty> InRemoteControlProperty)
```

AST · строки 1560–1573

```
1562 Если (URCController* NewController = UE::RCUIHelpers::CreateControllerFromEntity(GetPreset(), InRemoteControlProperty))
1565   Вызывает Reset()
1568   Объявляет — constexpr bool bExecuteBind = true;
1569   Вызывает CreateBindBehaviourAndAssignTo(NewController, InRemoteControlProperty.ToSharedRef(), bExecuteBind)
1570   Возвращает true
1572 Возвращает false
```

<a id="sym-896577"></a>

## SRCControllerPanelList::CreateBindBehaviourAndAssignTo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1575 · function

```
void SRCControllerPanelList::CreateBindBehaviourAndAssignTo(URCController * Controller,TSharedRef<const FRemoteControlProperty> InRemoteControlProperty,const bool bExecuteBind)
```

AST · строки 1575–1655

```
1577 Объявляет — const URCBehaviourBind* BindBehaviour = nullptr;
1579 Объявляет — bool bRequiresNumericConversion = false;
1580 Если (!URCBehaviourBind::CanHaveActionForField(Controller, InRemoteControlProperty, false))
1582   Если (URCBehaviourBind::CanHaveActionForField(Controller, InRemoteControlProperty, true))
1584     Записывает в bRequiresNumericConversion значение true
1586   Иначе
1588     Вызывает ensureAlwaysMsgf(false, TEXT("Incompatible property provided for Auto Bind!"))
1589     Завершает вызов без значения
1593 Перебор — for (const URCBehaviour* Behaviour : Controller->GetBehaviors())
1595   Если (Behaviour && Behaviour->IsA(URCBehaviourBind::StaticClass()))
1597     Записывает в BindBehaviour значение Cast<URCBehaviourBind>(Behaviour)
1601     Если (!bRequiresNumericConversion || BindBehaviour->AreNumericInputsAllowedAsStrings())
1603       Выходит из ближайшего цикла или switch — break;
1608 Если (BindBehaviour)
1610   Если (bRequiresNumericConversion && !BindBehaviour->AreNumericInputsAllowedAsStrings())
1614     Записывает в BindBehaviour значение nullptr
1619 Если (!BindBehaviour)
1621   Вызывает Controller->Modify()
1623   Объявляет — URCBehaviourBind* NewBindBehaviour = Cast<URCBehaviourBind>(Controller->AddBehaviour(URCBehaviourBindNode::StaticClass()));
1626   Вызывает NewBindBehaviour->SetAllowNumericInputAsStrings(bRequiresNumericConversion)
1628   Записывает в BindBehaviour значение NewBindBehaviour
1631   Если (const TSharedPtr<SRCControllerPanel> ControllerPanel = ControllerPanelWeakPtr.Pin())
1633     Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ControllerPanel->GetRemoteControlPanel())
1635       Вызывает RemoteControlPanel->OnBehaviourAdded.Broadcast(BindBehaviour)
1640 Если (ensure(BindBehaviour))
1642   Объявляет — URCBehaviourBind* BindBehaviourMutable = const_cast<URCBehaviourBind*>(BindBehaviour);
1644   Вызывает BindBehaviourMutable->Modify()
1645   Объявляет — URCAction* BindAction = BindBehaviourMutable->AddPropertyBindAction(InRemoteControlProperty);
1647   Если (bExecuteBind)
1649     Вызывает BindAction->Execute()
1654 Вызывает SelectController(Controller)
```

<a id="sym-896578"></a>

## SRCControllerPanelList::IsTreeViewHovered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1657 · function

```
bool SRCControllerPanelList::IsTreeViewHovered()
```

Возвращает результат TreeView->IsDirectlyHovered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает TreeView->IsDirectlyHovered()
```

<a id="sym-896579"></a>

## SRCControllerPanelList::ShowValueTypeHeaderColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1662 · function

```
void SRCControllerPanelList::ShowValueTypeHeaderColumn(bool bInShowColumn)
```

AST · строки 1662–1685

```
1664 Если (ControllersHeaderRow.IsValid())
1666   Объявляет — const bool bColumnIsGenerated = ControllersHeaderRow->IsColumnGenerated(FRCControllerColumns::ValueTypeSelection);
1667   Если (bInShowColumn)
1669     Если (!bColumnIsGenerated)
1671       Вызывает ControllersHeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FRCControllerColumns::ValueTypeSelection) .DefaultLabel(LOCTEXT("ControllerValueTypeColumnName", "Value Type")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) )
1680   Иначе
1680     Если (bColumnIsGenerated)
1682       Вызывает ControllersHeaderRow->RemoveColumn(FRCControllerColumns::ValueTypeSelection)
```

<a id="sym-896580"></a>

## SRCControllerPanelList::ShowFieldIdHeaderColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1687 · function

```
void SRCControllerPanelList::ShowFieldIdHeaderColumn(bool bInShowColumn)
```

AST · строки 1687–1710

```
1689 Если (ControllersHeaderRow.IsValid())
1691   Объявляет — const bool bColumnIsGenerated = ControllersHeaderRow->IsColumnGenerated(FRCControllerColumns::FieldId);
1692   Если (bInShowColumn)
1694     Если (!bColumnIsGenerated)
1696       Вызывает ControllersHeaderRow->InsertColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FRCControllerColumns::FieldId) .DefaultLabel(LOCTEXT("ControllerNameColumnFieldId", "Field Id")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding), 2)
1705   Иначе
1705     Если (bColumnIsGenerated)
1707       Вызывает ControllersHeaderRow->RemoveColumn(FRCControllerColumns::FieldId)
```

<a id="sym-896581"></a>

## SRCControllerPanelList::AddColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1712 · function

```
void SRCControllerPanelList::AddColumn(const FName & InColumnName)
```

Передаёт управление CustomColumns.AddUnique с аргументами InColumnName. Сам вызов записан как отдельная инструкция.

AST · строки 1712–1715

```
1714 Вызывает CustomColumns.AddUnique(InColumnName)
```

<a id="sym-896582"></a>

## SRCControllerPanelList::SetMultiControllerMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.cpp, строка 1717 · function

```
void SRCControllerPanelList::SetMultiControllerMode(bool bIsUniqueModeOn)
```

AST · строки 1717–1721

```
1719 Записывает в bIsInMultiControllerMode значение bIsUniqueModeOn
1720 Вызывает Reset()
```

<a id="sym-896583"></a>

## FRCControllerPanelDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 41 · function

```
FRCControllerPanelDragDrop::DRAG_DROP_OPERATOR_TYPE(FRCControllerDragDropOp,FDecoratedDragDropOp)
```

Выполняет присваивание MouseCursor из EMouseCursor::GrabHandClosed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 41–47

```
46 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-896584"></a>

## FRCControllerPanelDragDrop::GetItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 49 · function

```
TArray<FRCControllerPanelListItem> FRCControllerPanelDragDrop::GetItems() const
```

AST · строки 49–52

```
51 Возвращает Items
```

<a id="sym-896585"></a>

## SRCControllerPanelList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 67 · function

```
SRCControllerPanelList::SLATE_BEGIN_ARGS(SRCControllerPanelList)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-896586"></a>

## SRCControllerPanelList::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 71 · prototype

```
SRCControllerPanelList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896587"></a>

## SRCControllerPanelList::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 77 · prototype

```
bool SRCControllerPanelList::IsEmpty() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896523)

Комментарий исходника

```
Returns true if the underlying list is valid and empty.
```

<a id="sym-896588"></a>

## SRCControllerPanelList::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 80 · prototype

```
int32 SRCControllerPanelList::Num() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896524)

Комментарий исходника

```
Returns number of items in the list.
```

<a id="sym-896589"></a>

## SRCControllerPanelList::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 83 · prototype

```
int32 SRCControllerPanelList::NumSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896525)

Комментарий исходника

```
The number of Controllers currently selected
```

<a id="sym-896590"></a>

## SRCControllerPanelList::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 86 · prototype

```
bool SRCControllerPanelList::IsListFocused() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896549)

Комментарий исходника

```
Whether the Controllers List View currently has focus.
```

<a id="sym-896591"></a>

## SRCControllerPanelList::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 89 · prototype

```
void SRCControllerPanelList::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896550)

Комментарий исходника

```
Deletes currently selected items from the list view
```

<a id="sym-896592"></a>

## SRCControllerPanelList::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 92 · prototype

```
TArray<FRCControllerPanelListItem> SRCControllerPanelList::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896551)

Комментарий исходника

```
Returns the list items selected by the user (if any).
```

<a id="sym-896593"></a>

## SRCControllerPanelList::GetSelectedControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 95 · prototype

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::GetSelectedControllers() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896552)

Комментарий исходника

```
Returns the controllers selected by the user (if any).
```

<a id="sym-896594"></a>

## SRCControllerPanelList::GetSelectedCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 98 · prototype

```
TArray<TSharedPtr<FRCCategoryModel>> SRCControllerPanelList::GetSelectedCategories() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896553)

Комментарий исходника

```
Returns the categories selected by the user (if any).
```

<a id="sym-896595"></a>

## SRCControllerPanelList::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 101 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCControllerPanelList::GetSelectedLogicItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896554)

Комментарий исходника

```
Returns the UI items currently selected by the user (if any).
```

<a id="sym-896596"></a>

## SRCControllerPanelList::NotifyPreChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 104 · prototype

```
void SRCControllerPanelList::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0897.md#sym-896555)

Комментарий исходника

```
FNotifyHook Interface Begin
```

<a id="sym-896597"></a>

## SRCControllerPanelList::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 107 · prototype

```
void SRCControllerPanelList::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0897.md#sym-896556)

<a id="sym-896598"></a>

## SRCControllerPanelList::NumControllerItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 109 · function

```
int32 SRCControllerPanelList::NumControllerItems() const
```

AST · строки 109–112

```
111 Возвращает ControllerItems.Num() + CategoryItems.Num()
```

<a id="sym-896599"></a>

## SRCControllerPanelList::FindCategoryItemByListItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 115 · prototype

```
TSharedPtr<FRCCategoryModel> SRCControllerPanelList::FindCategoryItemByListItem(const FRCControllerPanelListItem & InItem) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896557)

Комментарий исходника

```
Finds a category by list item
```

<a id="sym-896600"></a>

## SRCControllerPanelList::FindControllerItemByListItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 118 · prototype

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemByListItem(const FRCControllerPanelListItem & InItem) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896558)

Комментарий исходника

```
Finds a Controller UI model by list item
```

<a id="sym-896601"></a>

## SRCControllerPanelList::FindControllerItemById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 121 · prototype

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemById(const FGuid & InId) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896559)

Комментарий исходника

```
Finds a Controller UI model by unique Id
```

<a id="sym-896602"></a>

## SRCControllerPanelList::FindControllerItemByPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 124 · prototype

```
TSharedPtr<FRCControllerModel> SRCControllerPanelList::FindControllerItemByPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896560)

Комментарий исходника

```
Finds a Controller UI model by unique Id
```

<a id="sym-896603"></a>

## SRCControllerPanelList::FindControllerItemsById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 127 · prototype

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::FindControllerItemsById(TConstArrayView<FGuid> InIds)
```

[Разбор связанной реализации](symbols-0897.md#sym-896561)

Комментарий исходника

```
Finds the Controller UI models by unique Id
```

<a id="sym-896604"></a>

## SRCControllerPanelList::FindControllerItemsByObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 130 · prototype

```
TArray<TSharedPtr<FRCControllerModel>> SRCControllerPanelList::FindControllerItemsByObject(TConstArrayView<URCController * > InControllers)
```

[Разбор связанной реализации](symbols-0897.md#sym-896562)

Комментарий исходника

```
Finds the Controller UI models by their controllers
```

<a id="sym-896605"></a>

## SRCControllerPanelList::FindListItemByControllerItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 133 · prototype

```
FRCControllerPanelListItem SRCControllerPanelList::FindListItemByControllerItem(const TSharedRef<FRCControllerModel> & InModel) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896563)

Комментарий исходника

```
Finds the item by controller UI model
```

<a id="sym-896606"></a>

## SRCControllerPanelList::FindListItemByCategoryItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 136 · prototype

```
FRCControllerPanelListItem SRCControllerPanelList::FindListItemByCategoryItem(const TSharedRef<FRCCategoryModel> & InModel) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896564)

Комментарий исходника

```
Finds the item by category id
```

<a id="sym-896607"></a>

## SRCControllerPanelList::ReorderItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 142 · prototype

```
bool SRCControllerPanelList::ReorderItems(TConstArrayView<FRCControllerPanelListItem> InItemsToMove,FRCControllerPanelListItem InDroppedOnItem,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0897.md#sym-896565)

Комментарий исходника

```
Called to moves the given controller items to the given target index, pushing all other rows below
returns true if the operation was successful
```

<a id="sym-896608"></a>

## SRCControllerPanelList::RequestRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 145 · function

```
void SRCControllerPanelList::RequestRefresh()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Reset()
```

<a id="sym-896609"></a>

## SRCControllerPanelList::OnAllowDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 151 · prototype

```
bool SRCControllerPanelList::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0897.md#sym-896574)

Комментарий исходника

```
Drag-Drop validation delegate for the Controllers Panel List
```

<a id="sym-896610"></a>

## SRCControllerPanelList::OnControllerTreeViewDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 154 · prototype

```
FReply SRCControllerPanelList::OnControllerTreeViewDragDrop(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

[Разбор связанной реализации](symbols-0897.md#sym-896575)

Комментарий исходника

```
Drag-Drop action delegate for the Controllers Panel List
```

<a id="sym-896611"></a>

## SRCControllerPanelList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 157 · prototype

```
URemoteControlPreset * SRCControllerPanelList::GetPreset()
```

[Разбор связанной реализации](symbols-0897.md#sym-896548)

Комментарий исходника

```
Fetches the Remote Control preset associated with the parent panel
```

<a id="sym-896612"></a>

## SRCControllerPanelList::CreateBindBehaviourAndAssignTo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 160 · prototype

```
void SRCControllerPanelList::CreateBindBehaviourAndAssignTo(URCController * Controller,TSharedRef<const FRemoteControlProperty> InRemoteControlProperty,const bool bExecuteBind)
```

[Разбор связанной реализации](symbols-0897.md#sym-896577)

Комментарий исходника

```
Creates a Bind Behaviour for the given Controller and binds the given remote control property to it
```

<a id="sym-896613"></a>

## SRCControllerPanelList::IsTreeViewHovered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 163 · prototype

```
bool SRCControllerPanelList::IsTreeViewHovered()
```

[Разбор связанной реализации](symbols-0897.md#sym-896578)

Комментарий исходника

```
Whether the user's cursor is directly hovered over the List View
```

<a id="sym-896614"></a>

## SRCControllerPanelList::SetMultiControllerMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 166 · prototype

```
void SRCControllerPanelList::SetMultiControllerMode(bool bIsUniqueModeOn)
```

[Разбор связанной реализации](symbols-0897.md#sym-896582)

Комментарий исходника

```
Enable/disable MultiController Mode
```

<a id="sym-896615"></a>

## SRCControllerPanelList::GetCustomColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 169 · function

```
TConstArrayView<FName> SRCControllerPanelList::GetCustomColumns() const
```

AST · строки 169–169

```
169 Возвращает CustomColumns
```

<a id="sym-896616"></a>

## SRCControllerPanelList::OnGenerateWidgetForTree

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 180 · prototype

```
TSharedRef<ITableRow> SRCControllerPanelList::OnGenerateWidgetForTree(FRCControllerPanelListItem InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0897.md#sym-896535)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-896617"></a>

## SRCControllerPanelList::IsItemCategoryExpanded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 183 · prototype

```
bool SRCControllerPanelList::IsItemCategoryExpanded(FRCControllerPanelListItem InItem) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896536)

Комментарий исходника

```
Returns the row for a given item.
```

<a id="sym-896618"></a>

## SRCControllerPanelList::OnGetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 186 · prototype

```
void SRCControllerPanelList::OnGetChildren(FRCControllerPanelListItem InItem,TArray<FRCControllerPanelListItem> & OutChildren)
```

[Разбор связанной реализации](symbols-0897.md#sym-896537)

Комментарий исходника

```
Gets the children for categories.
```

<a id="sym-896619"></a>

## SRCControllerPanelList::OnTreeSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 189 · prototype

```
void SRCControllerPanelList::OnTreeSelectionChanged(FRCControllerPanelListItem InItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0897.md#sym-896538)

Комментарий исходника

```
OnSelectionChanged delegate for Actions List View
```

<a id="sym-896620"></a>

## SRCControllerPanelList::SelectController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 192 · prototype

```
void SRCControllerPanelList::SelectController(URCController * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896539)

Комментарий исходника

```
Selects the Controller UI item corresponding to a given Controller UObject
```

<a id="sym-896621"></a>

## SRCControllerPanelList::OnControllerAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 195 · prototype

```
void SRCControllerPanelList::OnControllerAdded(const FName & InNewPropertyName)
```

[Разбор связанной реализации](symbols-0897.md#sym-896540)

Комментарий исходника

```
Responds to the selection of a newly created Controller. Resets UI state
```

<a id="sym-896622"></a>

## SRCControllerPanelList::OnEmptyControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 198 · prototype

```
void SRCControllerPanelList::OnEmptyControllers()
```

[Разбор связанной реализации](symbols-0897.md#sym-896545)

Комментарий исходника

```
Responds to the removal of all Controllers. Resets UI state
```

<a id="sym-896623"></a>

## SRCControllerPanelList::OnControllerContainerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 200 · prototype

```
void SRCControllerPanelList::OnControllerContainerModified()
```

[Разбор связанной реализации](symbols-0897.md#sym-896546)

<a id="sym-896624"></a>

## SRCControllerPanelList::OnNotifyPreChangeProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 205 · prototype

```
void SRCControllerPanelList::OnNotifyPreChangeProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896541)

Комментарий исходника

```
Pre Change listener for Controllers, propagated via FNotifyHook associated with PropertyRowGenerator
Invoked while the user is scrubbing float or Vector sliders in the UI
```

<a id="sym-896625"></a>

## SRCControllerPanelList::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 210 · prototype

```
void SRCControllerPanelList::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0897.md#sym-896542)

Комментарий исходника

```
Change listener for Controllers. Bound to the PropertyRowGenerator's delegate
This is propagated to the corresponding Controller model (Virtual Property) for evaluating all associated Behaviours.
```

<a id="sym-896626"></a>

## SRCControllerPanelList::OnControllerValueTypeChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 213 · prototype

```
void SRCControllerPanelList::OnControllerValueTypeChanged(URCVirtualPropertyBase * InController,EPropertyBagPropertyType InValueType)
```

[Разбор связанной реализации](symbols-0897.md#sym-896543)

Комментарий исходника

```
Called when a MultiController Value Type changes.
```

<a id="sym-896627"></a>

## SRCControllerPanelList::OnControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 219 · prototype

```
void SRCControllerPanelList::OnControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel,bool bInIsMultiController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896544)

Комментарий исходника

```
Called when a Controller Value changes.
Currently used to update handled controllers, in case of MultiControllers.
```

<a id="sym-896628"></a>

## SRCControllerPanelList::CreateAutoBindForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 222 · prototype

```
bool SRCControllerPanelList::CreateAutoBindForProperty(TSharedPtr<const FRemoteControlProperty> InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896576)

Комментарий исходника

```
Creates a new Controller for the given Remote Control Property and also binds to it. Returns true if operation succeeded, false if nothing happened
```

<a id="sym-896629"></a>

## SRCControllerPanelList::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 246 · prototype

```
void SRCControllerPanelList::Reset()
```

[Разбор связанной реализации](symbols-0897.md#sym-896526)

Комментарий исходника

```
Refreshes the list from the latest state of the model
```

<a id="sym-896630"></a>

## SRCControllerPanelList::UpdateRootItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 249 · prototype

```
void SRCControllerPanelList::UpdateRootItems()
```

[Разбор связанной реализации](symbols-0897.md#sym-896531)

Комментарий исходника

```
Updates the root item set from ControllerItems
```

<a id="sym-896631"></a>

## SRCControllerPanelList::OnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 252 · prototype

```
void SRCControllerPanelList::OnItemRemoved(const FRCControllerPanelListItem & InRemovedItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896534)

Комментарий исходника

```
Called to update metadata when things are removed.
```

<a id="sym-896632"></a>

## SRCControllerPanelList::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 255 · prototype

```
void SRCControllerPanelList::BroadcastOnItemRemoved()
```

[Разбор связанной реализации](symbols-0897.md#sym-896547)

Комментарий исходника

```
Handles broadcasting of a successful remove item operation.
```

<a id="sym-896633"></a>

## SRCControllerPanelList::ShowValueTypeHeaderColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 258 · prototype

```
void SRCControllerPanelList::ShowValueTypeHeaderColumn(bool bInShowColumn)
```

[Разбор связанной реализации](symbols-0897.md#sym-896579)

Комментарий исходника

```
Set the visibility of the Tree header the Value Type Column used for MultiControllers
```

<a id="sym-896634"></a>

## SRCControllerPanelList::ShowFieldIdHeaderColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 261 · prototype

```
void SRCControllerPanelList::ShowFieldIdHeaderColumn(bool bInShowColumn)
```

[Разбор связанной реализации](symbols-0897.md#sym-896580)

Комментарий исходника

```
Set the visibility of the Tree header the Field Id Column
```

<a id="sym-896635"></a>

## SRCControllerPanelList::AddColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 264 · prototype

```
void SRCControllerPanelList::AddColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0897.md#sym-896581)

Комментарий исходника

```
Add a custom column
```

<a id="sym-896636"></a>

## SRCControllerPanelList::IsEntitySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/SRCControllerPanelList.h, строка 267 · prototype

```
bool SRCControllerPanelList::IsEntitySupported(FGuid ExposedEntityId)
```

[Разбор связанной реализации](symbols-0897.md#sym-896573)

Комментарий исходника

```
Checks whether the provided Entity can be used to create a Controller
```

<a id="sym-896637"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 15 · function

```
END_DEFINE_SPEC(FRCTypeTranslatorSpec)
```

Границы Ctags · строки 15–78

```
21 Вызывает BeforeEach([this] { // Init preset Preset.Reset(NewObject<URemoteControlPreset>()); // Create controllers (these could actually be URCVirtualPropertyBase) BoolVirtualProperty.Reset(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Bool, nullptr, TEXT("BoolController"))); StringVirtualProperty.Reset(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::String, nullptr, TEXT("StringController"))); })
31 Вызывает Describe(TEXT("From String"), [this]() { Describe(TEXT("To Bool"), [this]() { Describe(TEXT("String is Empty"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT(""); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); Describe(TEXT("String is 0"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT("0"); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); Describe(TEXT("String is 123"), [this]() { It("Bool should be set to true", [this]() { const FString& SourceValue = TEXT("123"); constexpr bool ExpectedResult = true; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); }); })
```

<a id="sym-896638"></a>

## END_DEFINE_SPEC::__anonf5e3bac00102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 22 · function

```
END_DEFINE_SPEC::__anonf5e3bac00102
```

Лямбда AST · строки 22–29

```
21 Захват лямбды — [this]
24 Вызывает Preset.Reset(NewObject<URemoteControlPreset>())
27 Вызывает BoolVirtualProperty.Reset(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Bool, nullptr, TEXT("BoolController")))
28 Вызывает StringVirtualProperty.Reset(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::String, nullptr, TEXT("StringController")))
```

<a id="sym-896639"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 32 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202()
```

Лямбда AST · строки 32–77

```
31 Захват лямбды — [this]
33 Вызывает Describe(TEXT("To Bool"), [this]() { Describe(TEXT("String is Empty"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT(""); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); Describe(TEXT("String is 0"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT("0"); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); Describe(TEXT("String is 123"), [this]() { It("Bool should be set to true", [this]() { const FString& SourceValue = TEXT("123"); constexpr bool ExpectedResult = true; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); }); })
```

<a id="sym-896640"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 34 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302()
```

Лямбда AST · строки 34–76

```
33 Захват лямбды — [this]
35 Вызывает Describe(TEXT("String is Empty"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT(""); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); })
49 Вызывает Describe(TEXT("String is 0"), [this]() { It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT("0"); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); })
63 Вызывает Describe(TEXT("String is 123"), [this]() { It("Bool should be set to true", [this]() { const FString& SourceValue = TEXT("123"); constexpr bool ExpectedResult = true; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); }); })
```

<a id="sym-896641"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00402()
```

Лямбда AST · строки 36–47

```
35 Захват лямбды — [this]
37 Вызывает It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT(""); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); })
```

<a id="sym-896642"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00402::__anonf5e3bac00502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00402::__anonf5e3bac00502()
```

Лямбда AST · строки 38–46

```
37 Захват лямбды — [this]
39 Объявляет — const FString& SourceValue = TEXT("");
40 Объявляет — constexpr bool ExpectedResult = false;
41 Объявляет — bool Result;
42 Вызывает StringVirtualProperty->SetValueString(SourceValue)
43 Вызывает FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()})
44 Вызывает BoolVirtualProperty->GetValueBool(Result)
45 Вызывает TestEqual(TEXT("Values should match"), Result, ExpectedResult)
```

<a id="sym-896643"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 50 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00602()
```

Лямбда AST · строки 50–61

```
49 Захват лямбды — [this]
51 Вызывает It("Bool should be set to false", [this]() { const FString& SourceValue = TEXT("0"); constexpr bool ExpectedResult = false; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); })
```

<a id="sym-896644"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00602::__anonf5e3bac00702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 52 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00602::__anonf5e3bac00702()
```

Лямбда AST · строки 52–60

```
51 Захват лямбды — [this]
53 Объявляет — const FString& SourceValue = TEXT("0");
54 Объявляет — constexpr bool ExpectedResult = false;
55 Объявляет — bool Result;
56 Вызывает StringVirtualProperty->SetValueString(SourceValue)
57 Вызывает FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()})
58 Вызывает BoolVirtualProperty->GetValueBool(Result)
59 Вызывает TestEqual(TEXT("Values should match"), Result, ExpectedResult)
```

<a id="sym-896645"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 64 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00802()
```

Лямбда AST · строки 64–75

```
63 Захват лямбды — [this]
65 Вызывает It("Bool should be set to true", [this]() { const FString& SourceValue = TEXT("123"); constexpr bool ExpectedResult = true; bool Result; StringVirtualProperty->SetValueString(SourceValue); FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()}); BoolVirtualProperty->GetValueBool(Result); TestEqual(TEXT("Values should match"), Result, ExpectedResult); })
```

<a id="sym-896646"></a>

## END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00802::__anonf5e3bac00902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/Tests/RCTypeTranslator.spec.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anonf5e3bac00202::__anonf5e3bac00302::__anonf5e3bac00802::__anonf5e3bac00902()
```

Лямбда AST · строки 66–74

```
65 Захват лямбды — [this]
67 Объявляет — const FString& SourceValue = TEXT("123");
68 Объявляет — constexpr bool ExpectedResult = true;
69 Объявляет — bool Result;
70 Вызывает StringVirtualProperty->SetValueString(SourceValue)
71 Вызывает FRCTypeTranslator::Get()->Translate(StringVirtualProperty.Get(), {BoolVirtualProperty.Get()})
72 Вызывает BoolVirtualProperty->GetValueBool(Result)
73 Вызывает TestEqual(TEXT("Values should match"), Result, ExpectedResult)
```

<a id="sym-896647"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.cpp, строка 13 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::Construct(const FArguments & InArgs,const TArray<ItemType> & InTypes)
```

AST · строки 13–26

```
15 Записывает в Types значение InTypes
16 Записывает в Filter значение FString()
17 Записывает в OnTypeSelectedDelegate значение InArgs._OnTypeSelected
19 Вызывает Super::Construct( Super::FArguments() .OnGenerateRow(this, &SRCControllerTypeList::GenerateRow) .ListItemsSource(&Types) .OnSelectionChanged(this, &SRCControllerTypeList::OnTypeSelected) .SelectionMode(ESelectionMode::Single) )
```

<a id="sym-896648"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::OnFilterTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.cpp, строка 28 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 28–42

```
30 Объявляет — const FString NewFilter = InFilterText.ToString();
32 Если (!Filter.IsEmpty() && NewFilter.StartsWith(Filter))
34   Вызывает UpdateItemsBasedOnFilter(NewFilter, /* Re-Filter */ true)
36 Иначе
38   Вызывает UpdateItemsBasedOnFilter(NewFilter, /* Re-Filter */ false)
41 Записывает в Filter значение NewFilter
```

<a id="sym-896649"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::GenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.cpp, строка 44 · function

```
TSharedRef<ITableRow> UE::RemoteControl::UI::Private::SRCControllerTypeList::GenerateRow(ItemType InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат SNew с аргументами SRCControllerTypeListEntry, InOwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает SNew(SRCControllerTypeListEntry, InOwnerTable, InItem)
```

<a id="sym-896650"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::UpdateItemsBasedOnFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.cpp, строка 49 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::UpdateItemsBasedOnFilter(const FString & InFilter,bool bInReFilter)
```

AST · строки 49–98

```
51 Если (InFilter.IsEmpty())
53   Вызывает SetItemsSource(&Types)
54   Вызывает FilteredTypes.Empty()
55   Завершает вызов без значения
58 Объявляет — TArray<ItemType>& UnfilteredTypes = bInReFilter ? FilteredTypes : Types;
62 Объявляет — TArray<ItemType> NewTypes;
63 Вызывает NewTypes.Reserve(UnfilteredTypes.Num())
65 Перебор — for (const ItemType& Type : UnfilteredTypes)
67   Выбор ветви — switch (Type->Type)
69     Ветка EPropertyBagPropertyType::Enum
71       Если (UEnum* Enum = Cast<UEnum>(Type->ValueTypeObject))
73         Если (Enum->GetDisplayNameText().ToString().Contains(InFilter, ESearchCase::IgnoreCase))
75           Вызывает NewTypes.Add(Type)
78       Выходит из ближайшего цикла или switch — break;
81     Ветка EPropertyBagPropertyType::Struct
83       Если (UScriptStruct* Struct = Cast<UScriptStruct>(Type->ValueTypeObject))
85         Если (Struct->GetDisplayNameText().ToString().Contains(InFilter, ESearchCase::IgnoreCase))
87           Вызывает NewTypes.Add(Type)
90       Выходит из ближайшего цикла или switch — break;
95 Записывает в FilteredTypes значение NewTypes
96 Вызывает ClearItemsSource()
97 Вызывает SetItemsSource(&FilteredTypes)
```

<a id="sym-896651"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::OnTypeSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.cpp, строка 100 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::OnTypeSelected(ItemType InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 100–108

```
102 Вызывает FSlateApplication::Get().DismissAllMenus()
104 Если (OnTypeSelectedDelegate.IsBound())
106   Вызывает OnTypeSelectedDelegate.Execute(InItem)
```

<a id="sym-896652"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 23 · function

```
UE::RemoteControl::UI::Private::SRCControllerTypeList::SLATE_BEGIN_ARGS(SRCControllerTypeList)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-896653"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 25 · prototype

```
UE::RemoteControl::UI::Private::SRCControllerTypeList::SLATE_ARGUMENT(FOnTypeSelected,OnTypeSelected)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-896654"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::OnFilterTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 30 · prototype

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0897.md#sym-896648)

<a id="sym-896655"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::GenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 38 · prototype

```
TSharedRef<ITableRow> UE::RemoteControl::UI::Private::SRCControllerTypeList::GenerateRow(ItemType InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0897.md#sym-896649)

<a id="sym-896656"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::UpdateItemsBasedOnFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 41 · prototype

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::UpdateItemsBasedOnFilter(const FString & InFilter,bool bInReFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896650)

Комментарий исходника

```
Setting bReFilter to true will filter the already filtered list.
```

<a id="sym-896657"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeList::OnTypeSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeList.h, строка 43 · prototype

```
void UE::RemoteControl::UI::Private::SRCControllerTypeList::OnTypeSelected(ItemType InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896651)

<a id="sym-896658"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeListEntry.cpp, строка 11 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,ItemType InItem)
```

AST · строки 11–43

```
13 Вызывает Super::Construct(Super::FArguments(), InOwnerTable)
15 Выбор ветви — switch (InItem->Type)
17   Ветка EPropertyBagPropertyType::Enum
19     Если (UEnum* Enum = Cast<UEnum>(InItem->ValueTypeObject))
21       Операция — ChildSlot [ SNew(STextBlock) .Text(Enum->GetDisplayNameText()) ]
27     Выходит из ближайшего цикла или switch — break;
30   Ветка EPropertyBagPropertyType::Struct
32     Если (UScriptStruct* Struct = Cast<UScriptStruct>(InItem->ValueTypeObject))
34       Операция — ChildSlot [ SNew(STextBlock) .Text(Struct->GetDisplayNameText()) ]
40     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-896659"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeListEntry.h, строка 19 · function

```
UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::SLATE_BEGIN_ARGS(SRCControllerTypeListEntry)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-896660"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeListEntry.h, строка 21 · prototype

```
UE::RemoteControl::UI::Private::SRCControllerTypeListEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-896661"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeSelector::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeSelector.cpp, строка 13 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeSelector::Construct(const FArguments & InArgs,const TArray<ItemType> & InTypes)
```

AST · строки 13–39

```
15 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(SSearchBox) .OnTextChanged(this, &SRCControllerTypeSelector::OnFilterTextCommitted, ETextCommit::Default) .OnTextCommitted(this, &SRCControllerTypeSelector::OnFilterTextCommitted) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 0.f, 4.f, 4.f) [ SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ SAssignNew(TypeList, SRCControllerTypeList, InTypes) .OnTypeSelected(InArgs._OnTypeSelected) ] ] ]
```

<a id="sym-896662"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeSelector::OnFilterTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeSelector.cpp, строка 41 · function

```
void UE::RemoteControl::UI::Private::SRCControllerTypeSelector::OnFilterTextCommitted(const FText & InNewText,ETextCommit::Type InCommitInfo)
```

AST · строки 41–47

```
43 Если (InCommitInfo != ETextCommit::OnUserMovedFocus)
45   Вызывает TypeList->OnFilterTextChanged(InNewText)
```

<a id="sym-896663"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeSelector.h, строка 18 · function

```
UE::RemoteControl::UI::Private::SRCControllerTypeSelector::SLATE_BEGIN_ARGS(SRCControllerTypeSelector)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-896664"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeSelector::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeSelector.h, строка 20 · prototype

```
UE::RemoteControl::UI::Private::SRCControllerTypeSelector::SLATE_ARGUMENT(FOnTypeSelected,OnTypeSelected)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-896665"></a>

## UE::RemoteControl::UI::Private::SRCControllerTypeSelector::OnFilterTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeSelector/SRCControllerTypeSelector.h, строка 28 · prototype

```
void UE::RemoteControl::UI::Private::SRCControllerTypeSelector::OnFilterTextCommitted(const FText & InNewText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0897.md#sym-896662)

<a id="sym-896666"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 6 · function

```
void FRCBoolHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896667"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 11 · function

```
void FRCBoolHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 11–14

```
13 Вызывает UpdateValue(InVirtualProperty, static_cast<bool>(InValue))
```

<a id="sym-896668"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 16 · function

```
void FRCBoolHandler::Apply(const double & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 16–19

```
18 Вызывает UpdateValue(InVirtualProperty, static_cast<bool>(InValue))
```

<a id="sym-896669"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 21 · function

```
void FRCBoolHandler::Apply(const float & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 21–24

```
23 Вызывает UpdateValue(InVirtualProperty, static_cast<bool>(InValue))
```

<a id="sym-896670"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 26 · function

```
void FRCBoolHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 26–29

```
28 Вызывает UpdateValue(InVirtualProperty, static_cast<bool>(InValue))
```

<a id="sym-896671"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 31 · function

```
void FRCBoolHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 31–34

```
33 Вызывает UpdateValue(InVirtualProperty, static_cast<bool>(InValue))
```

<a id="sym-896672"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 36 · function

```
void FRCBoolHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 36–39

```
38 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896673"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 41 · function

```
void FRCBoolHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 41–56

```
43 Если (InVirtualProperty)
45   Если (InValue.IsEmpty() || InValue.Equals(TEXT("0")))
47     Вызывает InVirtualProperty->SetValueBool(false)
49   Иначе
51     Вызывает InVirtualProperty->SetValueBool(true)
54   Вызывает OnControllerPropertyModified(InVirtualProperty)
```

<a id="sym-896674"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 58 · function

```
void FRCBoolHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 58–61

```
60 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896675"></a>

## FRCBoolHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.cpp, строка 63 · function

```
void FRCBoolHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const bool InValue)
```

AST · строки 63–70

```
65 Если (InVirtualProperty)
67   Вызывает InVirtualProperty->SetValueBool(InValue)
68   Вызывает OnControllerPropertyModified(InVirtualProperty)
```

<a id="sym-896676"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 10 · prototype

```
void FRCBoolHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896666)

<a id="sym-896677"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 11 · prototype

```
void FRCBoolHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896667)

<a id="sym-896678"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 12 · prototype

```
void FRCBoolHandler::Apply(const double & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896668)

<a id="sym-896679"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 13 · prototype

```
void FRCBoolHandler::Apply(const float & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896669)

<a id="sym-896680"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 14 · prototype

```
void FRCBoolHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896670)

<a id="sym-896681"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 15 · prototype

```
void FRCBoolHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896671)

<a id="sym-896682"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 16 · prototype

```
void FRCBoolHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896672)

<a id="sym-896683"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 17 · prototype

```
void FRCBoolHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896673)

<a id="sym-896684"></a>

## FRCBoolHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 18 · prototype

```
void FRCBoolHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896674)

<a id="sym-896685"></a>

## FRCBoolHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 21 · prototype

```
void FRCBoolHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const bool InValue)
```

[Разбор связанной реализации](symbols-0897.md#sym-896675)

<a id="sym-896686"></a>

## FRCBoolHandler::~FRCBoolHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCBoolHandler.h, строка 22 · prototype

```
FRCBoolHandler::~FRCBoolHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896687"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 6 · function

```
void FRCFloatHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896688"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 11 · function

```
void FRCFloatHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896689"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 16 · function

```
void FRCFloatHandler::Apply(const double & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896690"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 21 · function

```
void FRCFloatHandler::Apply(const float & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896691"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 26 · function

```
void FRCFloatHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896692"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 31 · function

```
void FRCFloatHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896693"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 36 · function

```
void FRCFloatHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 36–39

```
38 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896694"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 41 · function

```
void FRCFloatHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 41–45

```
43 Объявляет — const float OutValue = FCString::Atof(*InValue);
44 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896695"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 47 · function

```
void FRCFloatHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 47–50

```
49 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896696"></a>

## FRCFloatHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.cpp, строка 52 · function

```
void FRCFloatHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const float InValue)
```

AST · строки 52–59

```
54 Если (InVirtualProperty)
56   Вызывает InVirtualProperty->SetValueFloat(InValue)
57   Вызывает OnControllerPropertyModified(InVirtualProperty)
```

<a id="sym-896697"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 10 · prototype

```
void FRCFloatHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896687)

<a id="sym-896698"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 11 · prototype

```
void FRCFloatHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896688)

<a id="sym-896699"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 12 · prototype

```
void FRCFloatHandler::Apply(const double & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896689)

<a id="sym-896700"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 13 · prototype

```
void FRCFloatHandler::Apply(const float & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896690)

<a id="sym-896701"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 14 · prototype

```
void FRCFloatHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896691)

<a id="sym-896702"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 15 · prototype

```
void FRCFloatHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896692)

<a id="sym-896703"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 16 · prototype

```
void FRCFloatHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896693)

<a id="sym-896704"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 17 · prototype

```
void FRCFloatHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896694)

<a id="sym-896705"></a>

## FRCFloatHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 18 · prototype

```
void FRCFloatHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896695)

<a id="sym-896706"></a>

## FRCFloatHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 21 · prototype

```
void FRCFloatHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const float InValue)
```

[Разбор связанной реализации](symbols-0897.md#sym-896696)

<a id="sym-896707"></a>

## FRCFloatHandler::~FRCFloatHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCFloatHandler.h, строка 22 · prototype

```
FRCFloatHandler::~FRCFloatHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896708"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 6 · function

```
void FRCStringHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 6–10

```
8 Объявляет — const FString& OutValue = InValue ? TEXT("true") : TEXT("false");
9 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896709"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 12 · function

```
void FRCStringHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 12–16

```
14 Объявляет — const FString& OutValue = FString::SanitizeFloat(InValue, 0);
15 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896710"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 18 · function

```
void FRCStringHandler::Apply(const double & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 18–22

```
20 Объявляет — const FString& OutValue = FString::SanitizeFloat(InValue);
21 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896711"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 24 · function

```
void FRCStringHandler::Apply(const float & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 24–28

```
26 Объявляет — const FString& OutValue = FString::SanitizeFloat(InValue);
27 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896712"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 30 · function

```
void FRCStringHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 30–34

```
32 Объявляет — const FString& OutValue = FString::SanitizeFloat(InValue, 0);
33 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896713"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 36 · function

```
void FRCStringHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 36–40

```
38 Объявляет — const FString& OutValue = FString::SanitizeFloat(InValue, 0);
39 Вызывает UpdateValue(InVirtualProperty, OutValue)
```

<a id="sym-896714"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 42 · function

```
void FRCStringHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 42–45

```
44 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896715"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 47 · function

```
void FRCStringHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Передаёт управление UpdateValue с аргументами InVirtualProperty, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает UpdateValue(InVirtualProperty, InValue)
```

<a id="sym-896716"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 52 · function

```
void FRCStringHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 52–55

```
54 Вызывает Apply(InValue.ToString(), InVirtualProperty)
```

<a id="sym-896717"></a>

## FRCStringHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.cpp, строка 57 · function

```
void FRCStringHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const FString & InValue)
```

AST · строки 57–64

```
59 Если (InVirtualProperty)
61   Вызывает InVirtualProperty->SetValueString(InValue)
62   Вызывает OnControllerPropertyModified(InVirtualProperty)
```

<a id="sym-896718"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 10 · prototype

```
void FRCStringHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896708)

<a id="sym-896719"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 11 · prototype

```
void FRCStringHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896709)

<a id="sym-896720"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 12 · prototype

```
void FRCStringHandler::Apply(const double & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896710)

<a id="sym-896721"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 13 · prototype

```
void FRCStringHandler::Apply(const float & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896711)

<a id="sym-896722"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 14 · prototype

```
void FRCStringHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896712)

<a id="sym-896723"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 15 · prototype

```
void FRCStringHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896713)

<a id="sym-896724"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 16 · prototype

```
void FRCStringHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896714)

<a id="sym-896725"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 17 · prototype

```
void FRCStringHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896715)

<a id="sym-896726"></a>

## FRCStringHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 18 · prototype

```
void FRCStringHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0897.md#sym-896716)

<a id="sym-896727"></a>

## FRCStringHandler::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 21 · prototype

```
void FRCStringHandler::UpdateValue(URCVirtualPropertyBase * InVirtualProperty,const FString & InValue)
```

[Разбор связанной реализации](symbols-0897.md#sym-896717)

<a id="sym-896728"></a>

## FRCStringHandler::~FRCStringHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCStringHandler.h, строка 22 · prototype

```
FRCStringHandler::~FRCStringHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896729"></a>

## FRCTypeHandler::OnControllerPropertyModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.cpp, строка 6 · function

```
void FRCTypeHandler::OnControllerPropertyModified(URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 6–12

```
8 Если (URCController* Controller = Cast<URCController>(InVirtualProperty))
10   Вызывает Controller->OnModifyPropertyValue()
```

<a id="sym-896730"></a>

## FRCTypeHandler::OnControllerPropertyModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 10 · prototype

```
void FRCTypeHandler::OnControllerPropertyModified(URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896729)

<a id="sym-896731"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 12 · prototype

```
void FRCTypeHandler::Apply(const bool & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896732"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 13 · prototype

```
void FRCTypeHandler::Apply(const uint8 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896733"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 14 · prototype

```
void FRCTypeHandler::Apply(const double & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896734"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 15 · prototype

```
void FRCTypeHandler::Apply(const float & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896735"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 16 · prototype

```
void FRCTypeHandler::Apply(const int32 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896736"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 17 · prototype

```
void FRCTypeHandler::Apply(const int64 & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896737"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 18 · prototype

```
void FRCTypeHandler::Apply(const FName & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896738"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 19 · prototype

```
void FRCTypeHandler::Apply(const FString & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896739"></a>

## FRCTypeHandler::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 20 · prototype

```
void FRCTypeHandler::Apply(const FText & InValue,URCVirtualPropertyBase * InVirtualProperty)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-896740"></a>

## FRCTypeHandler::~FRCTypeHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeHandler.h, строка 23 · prototype

```
FRCTypeHandler::~FRCTypeHandler()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-896741"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 11 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(EPropertyBagPropertyType,EPropertyBagPropertyType::Bool,EPropertyBagPropertyType::SoftObject)
```

[Одноимённые определения макроса](macros.md#macro-512)

Комментарий исходника

```
Needed to nicely cycle through Value Types
```

<a id="sym-896742"></a>

## FRCTypeTranslator::FRCTypeTranslator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 13 · function

```
FRCTypeTranslator::FRCTypeTranslator()
```

AST · строки 13–20

```
15 Перебор — for (const EPropertyBagPropertyType RCValueType : TEnumRange<EPropertyBagPropertyType>())
17   Объявляет — FRCTypeHandler* TypeHandler = CreateTypeHandler(RCValueType);
18   Вызывает TypeHandlers.Emplace(RCValueType, TypeHandler)
```

<a id="sym-896743"></a>

## FRCTypeTranslator::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 22 · function

```
FRCTypeTranslator * FRCTypeTranslator::Get()
```

AST · строки 22–30

```
24 Если (!TypeTranslatorSingleton)
26   Записывает в TypeTranslatorSingleton значение new FRCTypeTranslator()
29 Возвращает TypeTranslatorSingleton
```

<a id="sym-896744"></a>

## FRCTypeTranslator::Translate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 32 · function

```
void FRCTypeTranslator::Translate(const URCVirtualPropertyBase * InSourceVirtualProperty,const TArray<URCVirtualPropertyBase * > & InTargetVirtualProperties)
```

AST · строки 32–101

```
34 Если (InSourceVirtualProperty)
36   Объявляет — const EPropertyBagPropertyType SourceValueType = InSourceVirtualProperty->GetValueType();
40   Если (SourceValueType == EPropertyBagPropertyType::Bool)
42     Объявляет — bool Value;
43     Вызывает InSourceVirtualProperty->GetValueBool(Value)
44     Вызывает Apply(Value, InTargetVirtualProperties)
46   Иначе
46     Если (SourceValueType == EPropertyBagPropertyType::Byte)
48       Объявляет — uint8 Value;
49       Вызывает InSourceVirtualProperty->GetValueByte(Value)
50       Вызывает Apply(Value, InTargetVirtualProperties)
52     Иначе
52       Если (SourceValueType == EPropertyBagPropertyType::Double)
54         Объявляет — double Value;
55         Вызывает InSourceVirtualProperty->GetValueDouble(Value)
56         Вызывает Apply(Value, InTargetVirtualProperties)
58       Иначе
58         Если (SourceValueType == EPropertyBagPropertyType::Float)
60           Объявляет — float Value;
61           Вызывает InSourceVirtualProperty->GetValueFloat(Value)
62           Вызывает Apply(Value, InTargetVirtualProperties)
64         Иначе
64           Если (SourceValueType == EPropertyBagPropertyType::Int32)
66             Объявляет — int32 Value;
67             Вызывает InSourceVirtualProperty->GetValueInt32(Value)
68             Вызывает Apply(Value, InTargetVirtualProperties)
70           Иначе
70             Если (SourceValueType == EPropertyBagPropertyType::Int64)
72               Объявляет — int64 Value;
73               Вызывает InSourceVirtualProperty->GetValueInt64(Value)
74               Вызывает Apply(Value, InTargetVirtualProperties)
76             Иначе
76               Если (SourceValueType == EPropertyBagPropertyType::Name)
78                 Объявляет — FName Value;
79                 Вызывает InSourceVirtualProperty->GetValueName(Value)
80                 Вызывает Apply(Value, InTargetVirtualProperties)
82               Иначе
82                 Если (SourceValueType == EPropertyBagPropertyType::String)
84                   Объявляет — FString Value;
85                   Вызывает InSourceVirtualProperty->GetValueString(Value)
86                   Вызывает Apply(Value, InTargetVirtualProperties)
88                 Иначе
88                   Если (SourceValueType == EPropertyBagPropertyType::Text)
90                     Объявляет — FText Value;
91                     Вызывает InSourceVirtualProperty->GetValueText(Value)
92                     Вызывает Apply(Value, InTargetVirtualProperties)
94                   Иначе
94                     Если (SourceValueType == EPropertyBagPropertyType::Struct)
```

<a id="sym-896745"></a>

## FRCTypeTranslator::GetOptimalValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 103 · function

```
EPropertyBagPropertyType FRCTypeTranslator::GetOptimalValueType(const TArray<EPropertyBagPropertyType> & ValueTypes)
```

AST · строки 103–116

```
106 Объявляет — EPropertyBagPropertyType OptimalType = EPropertyBagPropertyType::Bool;
107 Перебор — for (const EPropertyBagPropertyType ValueType : ValueTypes)
109   Если (OptimalType < ValueType)
111     Записывает в OptimalType значение ValueType
115 Возвращает OptimalType
```

<a id="sym-896746"></a>

## FRCTypeTranslator::CreateTypeHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.cpp, строка 118 · function

```
FRCTypeHandler * FRCTypeTranslator::CreateTypeHandler(EPropertyBagPropertyType InValueType)
```

AST · строки 118–160

```
121 Выбор ветви — switch (InValueType)
123   Ветка EPropertyBagPropertyType::None
124     Выходит из ближайшего цикла или switch — break;
126   Ветка EPropertyBagPropertyType::Bool
127     Возвращает new FRCBoolHandler()
129   Ветка EPropertyBagPropertyType::Byte
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EPropertyBagPropertyType::Int32
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EPropertyBagPropertyType::Int64
136     Выходит из ближайшего цикла или switch — break;
138   Ветка EPropertyBagPropertyType::Float
139     Возвращает new FRCFloatHandler()
141   Ветка EPropertyBagPropertyType::Double
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EPropertyBagPropertyType::Name
145     Выходит из ближайшего цикла или switch — break;
147   Ветка EPropertyBagPropertyType::String
148     Возвращает new FRCStringHandler()
150   Ветка EPropertyBagPropertyType::Text
151     Выходит из ближайшего цикла или switch — break;
153   Ветка EPropertyBagPropertyType::Struct
154     Выходит из ближайшего цикла или switch — break;
156   Ветка default
156     Операция — ;
159 Возвращает nullptr
```

<a id="sym-896747"></a>

## FRCTypeTranslator::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 12 · prototype

```
FRCTypeTranslator * FRCTypeTranslator::Get()
```

[Разбор связанной реализации](symbols-0897.md#sym-896743)

<a id="sym-896748"></a>

## FRCTypeTranslator::Translate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 21 · prototype

```
void FRCTypeTranslator::Translate(const URCVirtualPropertyBase * InSourceVirtualProperty,const TArray<URCVirtualPropertyBase * > & InTargetVirtualProperties)
```

[Разбор связанной реализации](symbols-0897.md#sym-896744)

Комментарий исходника

```
Conversion function: tries to use the Source Virtual Property current value to update the specified Target Virtual Properties values.
Particularly useful for MultiControllers.

@param InSourceVirtualProperty the virtual property providing the source value
@param InTargetVirtualProperties the properties which will be updated using the source value
```

<a id="sym-896749"></a>

## FRCTypeTranslator::GetOptimalValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 24 · prototype

```
EPropertyBagPropertyType FRCTypeTranslator::GetOptimalValueType(const TArray<EPropertyBagPropertyType> & ValueTypes)
```

[Разбор связанной реализации](symbols-0897.md#sym-896745)

Комментарий исходника

```
Returns the "optimal" value type among the specified list
```

<a id="sym-896750"></a>

## FRCTypeTranslator::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 28 · function

```
void FRCTypeTranslator::Apply(const InValueType & Value,const TArray<URCVirtualPropertyBase * > & InTargetVirtualProperties)
```

AST · строки 28–45

```
30 Перебор — for (URCVirtualPropertyBase* TargetVirtualProperty : InTargetVirtualProperties)
32   Если (!TargetVirtualProperty)
34     Переходит к следующей итерации — continue;
37   Если (FRCTypeHandler** TypeHandlerPtr = TypeHandlers.Find(TargetVirtualProperty->GetValueType()))
39     Если (FRCTypeHandler* TypeHandler = *TypeHandlerPtr)
41       Вызывает TypeHandler->Apply(Value, TargetVirtualProperty)
```

<a id="sym-896751"></a>

## FRCTypeTranslator::CreateTypeHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 47 · prototype

```
FRCTypeHandler * FRCTypeTranslator::CreateTypeHandler(EPropertyBagPropertyType InValueType)
```

[Разбор связанной реализации](symbols-0897.md#sym-896746)

<a id="sym-896752"></a>

## FRCTypeTranslator::FRCTypeTranslator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Controller/TypeTranslator/RCTypeTranslator.h, строка 49 · prototype

```
FRCTypeTranslator::FRCTypeTranslator()
```

[Разбор связанной реализации](symbols-0897.md#sym-896742)

<a id="sym-896753"></a>

## FPassphraseCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 11 · function

```
void FPassphraseCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 11–98

```
13 Объявляет — TSharedPtr<SEditableTextBox> IdentifierBox;
14 Объявляет — TSharedPtr<SEditableTextBox> PassphraseBox;
15 Объявляет — TSharedPtr<SButton> EditButton;
16 Объявляет — TSharedPtr<SCheckBox> CheckBox;
18 Объявляет — TSharedPtr<IPropertyHandle> IdentifierHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCPassphrase, Identifier));
19 Объявляет — TSharedPtr<IPropertyHandle> PassphraseHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCPassphrase, Passphrase));
21 Операция — HeaderRow.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SAssignNew(IdentifierBox, SEditableTextBox) .IsReadOnly(true) .Text_Lambda([this, IdentifierHandle]() { FString StringValue; IdentifierHandle->GetValue(StringValue); FText OutText = FText::FromString(StringValue); return OutText; }) .OnTextCommitted_Lambda([this, IdentifierHandle](const FText& Text, ETextCommit::Type CommitType) { IdentifierHandle->SetValue(Text.ToString()); }) ] ]
45 Операция — HeaderRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SAssignNew(PassphraseBox, SEditableTextBox) .IsReadOnly(true) .IsPassword(true) .HintText(FText::FromString("Passphrase")) .SelectAllTextWhenFocused(true) .Text_Lambda([this, PassphraseHandle]() { FString OutString; PassphraseHandle->GetValue(OutString); return FText::FromString(OutString); }) .OnTextCommitted_Lambda([this, PassphraseHandle](const FText& Text, ETextCommit::Type CommitType) { // Only Commits using Enter if (ETextCommit::OnEnter == CommitType) { PassphraseHandle->SetValue(FMD5::HashAnsiString(*Text.ToString())); } }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SAssignNew(CheckBox, SCheckBox) .ToolTipText(FText::FromString("Unhide Password")) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this, PassphraseBox](ECheckBoxState CheckState) { PassphraseBox->SetIsPassword(CheckState == ECheckBoxState::Checked ? false : true); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SAssignNew(EditButton, SButton) .Text(FText::FromString("Edit")) .OnClicked_Lambda([PassphraseBox, IdentifierBox]() { IdentifierBox->SetIsReadOnly(!IdentifierBox->IsReadOnly()); PassphraseBox->SetIsReadOnly(!PassphraseBox->IsReadOnly()); return FReply::Handled(); }) ] ]
```

<a id="sym-896754"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 31 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850102()
```

Лямбда AST · строки 31–37

```
30 Захват лямбды — [this, IdentifierHandle]
32 Объявляет — FString StringValue;
33 Вызывает IdentifierHandle->GetValue(StringValue)
35 Объявляет — FText OutText = FText::FromString(StringValue);
36 Возвращает OutText
```

<a id="sym-896755"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 39 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850202(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this, IdentifierHandle]
40 Вызывает IdentifierHandle->SetValue(Text.ToString())
```

<a id="sym-896756"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 58 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850302()
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — [this, PassphraseHandle]
59 Объявляет — FString OutString;
60 Вызывает PassphraseHandle->GetValue(OutString)
62 Возвращает FText::FromString(OutString)
```

<a id="sym-896757"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 65 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850402(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [this, PassphraseHandle]
67 Если (ETextCommit::OnEnter == CommitType)
69   Вызывает PassphraseHandle->SetValue(FMD5::HashAnsiString(*Text.ToString()))
```

<a id="sym-896758"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 81 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850502(ECheckBoxState CheckState)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this, PassphraseBox]
82 Вызывает PassphraseBox->SetIsPassword(CheckState == ECheckBoxState::Checked ? false : true)
```

<a id="sym-896759"></a>

## FPassphraseCustomization::CustomizeHeader::__anoncc39ed850602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.cpp, строка 91 · function

```
FPassphraseCustomization::CustomizeHeader::__anoncc39ed850602()
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [PassphraseBox, IdentifierBox]
92 Вызывает IdentifierBox->SetIsReadOnly(!IdentifierBox->IsReadOnly())
93 Вызывает PassphraseBox->SetIsReadOnly(!PassphraseBox->IsReadOnly())
94 Возвращает FReply::Handled()
```

<a id="sym-896760"></a>

## FPassphraseCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.h, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FPassphraseCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FPassphraseCustomization>()
```

<a id="sym-896761"></a>

## FPassphraseCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.h, строка 15 · prototype

```
void FPassphraseCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0897.md#sym-896753)

<a id="sym-896762"></a>

## FPassphraseCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/FPassphraseCustomization.h, строка 17 · function

```
void FPassphraseCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-896763"></a>

## FNetworkAddressCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FNetworkAddressCustomization::MakeInstance()
```

AST · строки 16–20

```
19 Возвращает MakeShareable(new FNetworkAddressCustomization())
```

<a id="sym-896764"></a>

## FNetworkAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.cpp, строка 22 · function

```
void FNetworkAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–108

```
25 Объявляет — TSharedPtr<IPropertyHandle> ClassAPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCNetworkAddress, ClassA));
26 Объявляет — TSharedPtr<IPropertyHandle> ClassBPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCNetworkAddress, ClassB));
27 Объявляет — TSharedPtr<IPropertyHandle> ClassCPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCNetworkAddress, ClassC));
28 Объявляет — TSharedPtr<IPropertyHandle> ClassDPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCNetworkAddress, ClassD));
31 Вызывает check(ClassAPropertyHandle.IsValid() && ClassBPropertyHandle.IsValid() && ClassCPropertyHandle.IsValid() && ClassDPropertyHandle.IsValid())
36 Объявляет — constexpr bool bUseAllottedWidth = true;
38 Объявляет — const float IconSizeSquared = 4;
40 Объявляет — const TSharedRef<SWidget> DotIconWidget = SNew(SBox) .HeightOverride(IconSizeSquared) .WidthOverride(IconSizeSquared) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FilledCircle")) ];
48 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(bUseAllottedWidth) + SWrapBox::Slot() .Padding(2.f, 0.f) [ ClassAPropertyHandle->CreatePropertyValueWidget() ] + SWrapBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ DotIconWidget ] + SWrapBox::Slot() .Padding(2.f, 0.f) [ ClassBPropertyHandle->CreatePropertyValueWidget() ] + SWrapBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ DotIconWidget ] + SWrapBox::Slot() .Padding(2.f, 0.f) [ ClassCPropertyHandle->CreatePropertyValueWidget() ] + SWrapBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ DotIconWidget ] + SWrapBox::Slot() .Padding(2.f, 0.f) [ ClassDPropertyHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-896765"></a>

## FNetworkAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.cpp, строка 110 · function

```
void FNetworkAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-896766"></a>

## FNetworkAddressCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNetworkAddressCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0897.md#sym-896763)

Комментарий исходника

```
It is just a convenient helpers which will be used to register our customization.
When the propertyEditor module find our FRCNetworkAddress property,
it will use this static method to instanciate our customization object.
```

<a id="sym-896767"></a>

## FNetworkAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.h, строка 26 · prototype

```
void FNetworkAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0897.md#sym-896764)

<a id="sym-896768"></a>

## FNetworkAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/NetworkAddressCustomization.h, строка 28 · prototype

```
void FNetworkAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0897.md#sym-896765)

<a id="sym-896769"></a>

## SRCAssetPathSelectorButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 32 · function

```
SRCAssetPathSelectorButton::SLATE_BEGIN_ARGS(SRCAssetPathSelectorButton)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-896770"></a>

## SRCAssetPathSelectorButton::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 34 · function

```
SRCAssetPathSelectorButton::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

Границы Ctags · строки 34–65

```
39 Записывает в CustomizationWeak значение InCustomization
40 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
42 Объявляет — const TSharedRef<SToolTip> GetAssetPathToolTipWidget = SNew(SToolTip) .Text(LOCTEXT("RCGetAssetPathButton_Tooltip", "Get the path of selected assets" "\n\n" "- Left click will attempt to get the first selected asset in the content browser and then the first valid selected exposed entity." "\n" "- Right click will open a menu allowing you to specify where to look, overriding the default priority." ));
51 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRCAssetPathSelectorButton::OnLeftClicked) .ToolTip(GetAssetPathToolTipWidget) .IsFocusable(false) .ContentPadding(0) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Use")) .ColorAndOpacity(FSlateColor::UseForeground()) ] )
```

<a id="sym-896771"></a>

## SRCAssetPathSelectorButton::OnMouseButtonDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 67 · function

```
FReply SRCAssetPathSelectorButton::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 67–95

```
69 Если (!IsEnabled())
71   Возвращает FReply::Unhandled()
74 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
76   Если (OnGetMenuContent.IsBound())
78     Если (TSharedPtr<SWidget> MenuContent = OnGetMenuContent.Execute())
80       Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
82       Объявляет — FWidgetPath MyWidgetPath;
83       Вызывает SlateApplication.GeneratePathToWidgetUnchecked(AsShared(), MyWidgetPath)
85       Объявляет — const FVector2D CursorLocation = SlateApplication.GetCursorPos();
87       Вызывает SlateApplication.PushMenu(AsShared(), MyWidgetPath, MenuContent.ToSharedRef(), CursorLocation + FVector2D(16), FPopupTransitionEffect::ContextMenu)
91   Возвращает FReply::Handled()
94 Возвращает SButton::OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-896772"></a>

## SRCAssetPathSelectorButton::OnLeftClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 101 · function

```
FReply SRCAssetPathSelectorButton::OnLeftClicked()
```

AST · строки 101–109

```
103 Если (TSharedPtr<FRCAssetPathElementCustomization> Customization = CustomizationWeak.Pin())
105   Возвращает Customization->OnGetAssetFromSelectionClicked()
108 Возвращает FReply::Unhandled()
```

<a id="sym-896773"></a>

## FRCAssetPathElementCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 112 · function

```
TSharedRef<IPropertyTypeCustomization> FRCAssetPathElementCustomization::MakeInstance()
```

AST · строки 112–115

```
114 Возвращает MakeShared<FRCAssetPathElementCustomization>(nullptr)
```

<a id="sym-896774"></a>

## FRCAssetPathElementCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 117 · function

```
TSharedRef<IPropertyTypeCustomization> FRCAssetPathElementCustomization::MakeInstance(TSharedPtr<FRCSetAssetByPathBehaviorModelNew> InPathBehaviorModelNew)
```

AST · строки 117–120

```
119 Возвращает MakeShared<FRCAssetPathElementCustomization>(InPathBehaviorModelNew)
```

<a id="sym-896775"></a>

## FRCAssetPathElementCustomization::FRCAssetPathElementCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 122 · function

```
FRCAssetPathElementCustomization::FRCAssetPathElementCustomization(TSharedPtr<FRCSetAssetByPathBehaviorModelNew> InPathBehaviorModelNew)
```

AST · строки 122–126

```
123 Инициализирует — : PathBehaviorModelNewWeak(InPathBehaviorModelNew)
124 Пустое тело функции.
```

<a id="sym-896776"></a>

## FRCAssetPathElementCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 128 · function

```
void FRCAssetPathElementCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 128–213

```
130 Записывает в ArrayEntryHandle значение InPropertyHandle
131 Записывает в PropertyUtilities значение InCustomizationUtils.GetPropertyUtilities()
132 Записывает в IsInputHandle значение ArrayEntryHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCAssetPathElement, bIsInput))
133 Записывает в PathHandle значение ArrayEntryHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRCAssetPathElement, Path))
135 Если (!IsInputHandle.IsValid() || !PathHandle.IsValid())
137   Завершает вызов без значения
140 Вызывает PathHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRCAssetPathElementCustomization::OnPathChanged))
142 Объявляет — const TSharedRef<SToolTip> CreateControllerToolTipWidget = SNew(SToolTip) .Text(LOCTEXT("RCCreateController_Tooltip", "Create a controller for the given RC Input path entry"));
145 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
150 Операция — InHeaderRow.ValueContent() [ SNew(SHorizontalBox) // RC Input CheckBox +SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(&FRemoteControlPanelStyle::Get()->GetWidgetStyle<FCheckBoxStyle>("RemoteControlPathBehaviour.AssetCheckBox")) .IsChecked(this, &FRCAssetPathElementCustomization::IsChecked) .OnCheckStateChanged(this, &FRCAssetPathElementCustomization::OnCheckStateChanged) .IsFocusable(false) [ SNew(STextBlock) .Text(LOCTEXT("RCInputButtonAssetPath", "Controller")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // Path String +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.f, 0.f) .VAlign(VAlign_Center) [ PathHandle->CreatePropertyValueWidget(false) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FRCAssetPathElementCustomization::OnGetWidgetSwitcherIndex) // [0] Get Current Selected Asset Path Button + SWidgetSwitcher::Slot() [ SNew(SRCAssetPathSelectorButton, SharedThis(this)) .OnGetMenuContent(FOnGetContent::CreateSP(this, &FRCAssetPathElementCustomization::GetPathSelectorMenuContent)) ] // [1] Create Controller button + SWidgetSwitcher::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &FRCAssetPathElementCustomization::IsCreateControllerButtonEnabled) .OnClicked(this, &FRCAssetPathElementCustomization::OnCreateControllerButtonClicked) .ToolTip(CreateControllerToolTipWidget) .IsFocusable(false) .ContentPadding(0) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-896777"></a>

## FRCAssetPathElementCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 215 · function

```
void FRCAssetPathElementCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-896778"></a>

## FRCAssetPathElementCustomization::OnPathChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 219 · function

```
void FRCAssetPathElementCustomization::OnPathChanged()
```

AST · строки 219–228

```
221 Если (!PathHandle.IsValid() || !IsInputHandle.IsValid())
223   Завершает вызов без значения
226 Объявляет — bool bIsRCInput = false;
227 Вызывает IsInputHandle->GetValue(bIsRCInput)
```

<a id="sym-896779"></a>

## FRCAssetPathElementCustomization::IsChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 230 · function

```
ECheckBoxState FRCAssetPathElementCustomization::IsChecked() const
```

AST · строки 230–243

```
232 Объявляет — ECheckBoxState ReturnValue = ECheckBoxState::Undetermined;
233 Если (IsInputHandle.IsValid())
235   Объявляет — bool bIsInput;
236   Объявляет — const FPropertyAccess::Result Result = IsInputHandle->GetValue(bIsInput);
237   Если (Result == FPropertyAccess::Success)
239     Записывает в ReturnValue значение bIsInput ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
242 Возвращает ReturnValue
```

<a id="sym-896780"></a>

## FRCAssetPathElementCustomization::OnCheckStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 245 · function

```
void FRCAssetPathElementCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 245–253

```
247 Если (!IsInputHandle.IsValid())
249   Завершает вызов без значения
251 Объявляет — const bool bIsInput = InNewState == ECheckBoxState::Checked;
252 Вызывает IsInputHandle->SetValue(bIsInput)
```

<a id="sym-896781"></a>

## FRCAssetPathElementCustomization::OnGetAssetFromSelectionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 255 · function

```
FReply FRCAssetPathElementCustomization::OnGetAssetFromSelectionClicked()
```

AST · строки 255–260

```
257 Вызывает SetAssetFromPath(GetSelectedAssetPath())
259 Возвращает FReply::Handled()
```

<a id="sym-896782"></a>

## FRCAssetPathElementCustomization::IsCreateControllerButtonEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 262 · function

```
bool FRCAssetPathElementCustomization::IsCreateControllerButtonEnabled() const
```

AST · строки 262–287

```
264 Объявляет — FString Value;
265 Вызывает PathHandle->GetValue(Value)
267 Если (Value.IsEmpty())
269   Возвращает true
272 Объявляет — TSharedPtr<FRCSetAssetByPathBehaviorModelNew> PathBehaviorModelNew = PathBehaviorModelNewWeak.Pin();
274 Если (!PathBehaviorModelNew.IsValid())
276   Возвращает false
279 Объявляет — URemoteControlPreset* Preset = PathBehaviorModelNew->GetPreset();
281 Если (!Preset)
283   Возвращает false
286 Возвращает !Preset->GetControllerByDisplayName(*Value)
```

<a id="sym-896783"></a>

## FRCAssetPathElementCustomization::OnCreateControllerButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 289 · function

```
FReply FRCAssetPathElementCustomization::OnCreateControllerButtonClicked()
```

AST · строки 289–304

```
291 Если (PropertyUtilities.IsValid() && ArrayEntryHandle.IsValid())
293   Объявляет — FPropertyChangedEvent Event(ArrayEntryHandle->GetProperty(), EPropertyChangeType::ValueSet);
294   Записывает в Event.MemberProperty значение ArrayEntryHandle->GetProperty()
296   Объявляет — TMap<FString, int32> ArrayIndexPerObject;
297   Вызывает ArrayIndexPerObject.Add(Event.GetMemberPropertyName().ToString(), ArrayEntryHandle->GetArrayIndex())
299   Вызывает Event.SetArrayIndexPerObject(MakeArrayView(&ArrayIndexPerObject, 1))
300   Записывает в Event.ObjectIteratorIndex значение 0
301   Вызывает PropertyUtilities->NotifyFinishedChangingProperties(Event)
303 Возвращает FReply::Handled()
```

<a id="sym-896784"></a>

## FRCAssetPathElementCustomization::OnGetWidgetSwitcherIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 306 · function

```
int32 FRCAssetPathElementCustomization::OnGetWidgetSwitcherIndex() const
```

AST · строки 306–309

```
308 Возвращает IsChecked() == ECheckBoxState::Checked ? 1 : 0
```

<a id="sym-896785"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 311 · function

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath() const
```

AST · строки 311–321

```
313 Объявляет — FString AssetPath = GetSelectedAssetPath_ContentBrowser();
315 Если (!AssetPath.IsEmpty())
317   Возвращает AssetPath
320 Возвращает GetSelectedAssetPath_EntityList()
```

<a id="sym-896786"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath_ContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 323 · function

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath_ContentBrowser() const
```

AST · строки 323–335

```
325 Объявляет — TArray<FAssetData> AssetData;
326 Вызывает GEditor->GetContentBrowserSelections(AssetData)
328 Если (AssetData.Num() > 0)
330   Объявляет — const UObject* SelectedAsset = AssetData[0].GetAsset();
331   Возвращает SelectedAsset->GetPathName()
334 Возвращает FString()
```

<a id="sym-896787"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath_EntityList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 337 · function

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath_EntityList() const
```

AST · строки 337–400

```
339 Объявляет — TSharedPtr<FRCSetAssetByPathBehaviorModelNew> PathBehaviorModel = PathBehaviorModelNewWeak.Pin();
341 Если (!PathBehaviorModel.IsValid())
343   Возвращает FString()
346 Объявляет — TSharedPtr<SRemoteControlPanel> RCPanel = PathBehaviorModel->GetRemoteControlPanel();
348 Если (!RCPanel.IsValid())
350   Возвращает FString()
353 Объявляет — TSharedPtr<SRCPanelExposedEntitiesList> EntityList = RCPanel->GetEntityList();
355 Если (!EntityList.IsValid())
357   Возвращает FString()
360 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedEntities = EntityList->GetSelectedEntities();
362 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& SelectedEntity : SelectedEntities)
364   Если (!SelectedEntity.IsValid())
366     Переходит к следующей итерации — continue;
369   Если (SelectedEntity->GetRCType() != SRCPanelTreeNode::Field)
371     Переходит к следующей итерации — continue;
374   Объявляет — TSharedPtr<FRemoteControlField> RCField = StaticCastSharedPtr<SRCPanelExposedField>(SelectedEntity)->GetRemoteControlField().Pin();
376   Если (!RCField.IsValid() || RCField->FieldType != EExposedFieldType::Property || !RCField->IsBound())
378     Переходит к следующей итерации — continue;
381   Объявляет — TSharedPtr<IRemoteControlPropertyHandle> PropertyHandle = StaticCastSharedPtr<FRemoteControlProperty>(RCField)->GetPropertyHandle();
383   Если (!PropertyHandle.IsValid())
385     Переходит к следующей итерации — continue;
388   Объявляет — UObject* Object = nullptr;
390   Если (PropertyHandle->GetValue(Object))
392     Если (Object && Object->IsAsset())
394       Возвращает Object->GetPathName()
399 Возвращает FString()
```

<a id="sym-896788"></a>

## FRCAssetPathElementCustomization::GetPathSelectorMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 402 · function

```
TSharedRef<SWidget> FRCAssetPathElementCustomization::GetPathSelectorMenuContent()
```

AST · строки 402–433

```
404 Объявляет — FMenuBuilder MenuBuilder(/* Should close after selection */ true, /* Command list */ nullptr);
406 Вызывает MenuBuilder.BeginSection("SelectSource", LOCTEXT("SelectSource", "Select Source"))
408 Объявляет — FUIAction ContentBrowserSource( FExecuteAction::CreateSP(this, &FRCAssetPathElementCustomization::SetAssetPathFromContentBrowser) );
412 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContentBrowser", "Content Browser"), LOCTEXT("ContentBrowserTooltip", "Take the asset path from the selected assets in the content browser."), FSlateIcon(), ContentBrowserSource )
419 Объявляет — FUIAction EntityListSource( FExecuteAction::CreateSP(this, &FRCAssetPathElementCustomization::SetAssetPathFromEntityList) );
423 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EntityList", "Entity List"), LOCTEXT("EntityListTooltip", "Take the asset path from the first valid selected exposed entity."), FSlateIcon(), EntityListSource )
430 Вызывает MenuBuilder.EndSection()
432 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-896789"></a>

## FRCAssetPathElementCustomization::SetAssetPathFromContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 435 · function

```
void FRCAssetPathElementCustomization::SetAssetPathFromContentBrowser()
```

AST · строки 435–438

```
437 Вызывает SetAssetFromPath(GetSelectedAssetPath_ContentBrowser())
```

<a id="sym-896790"></a>

## FRCAssetPathElementCustomization::SetAssetPathFromEntityList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 440 · function

```
void FRCAssetPathElementCustomization::SetAssetPathFromEntityList()
```

AST · строки 440–443

```
442 Вызывает SetAssetFromPath(GetSelectedAssetPath_EntityList())
```

<a id="sym-896791"></a>

## FRCAssetPathElementCustomization::SetAssetFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.cpp, строка 445 · function

```
void FRCAssetPathElementCustomization::SetAssetFromPath(FString InPath)
```

AST · строки 445–485

```
447 Если (InPath.IsEmpty())
449   Завершает вызов без значения
453 Вызывает InPath.RemoveFromStart("/Game/")
457 Объявляет — int32 IndexOfLast;
460 Вызывает InPath.FindLastChar('/', IndexOfLast)
462 Если (IndexOfLast != INDEX_NONE)
464   Если (IndexOfLast != (InPath.Len() - 1))
467     Вызывает InPath.RemoveAt(IndexOfLast + 1, InPath.Len() - IndexOfLast - 1)
470 Иначе
474   Вызывает InPath.Empty()
477 Если (IsInputHandle.IsValid())
479   Вызывает IsInputHandle->SetValue(false)
481 Если (PathHandle.IsValid())
483   Вызывает PathHandle->SetValue(InPath)
```

<a id="sym-896792"></a>

## FRCAssetPathElementCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRCAssetPathElementCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0897.md#sym-896773)

<a id="sym-896793"></a>

## FRCAssetPathElementCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRCAssetPathElementCustomization::MakeInstance(TSharedPtr<FRCSetAssetByPathBehaviorModelNew> InPathBehaviorModelNew)
```

[Разбор связанной реализации](symbols-0897.md#sym-896774)

<a id="sym-896794"></a>

## FRCAssetPathElementCustomization::FRCAssetPathElementCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 22 · prototype

```
FRCAssetPathElementCustomization::FRCAssetPathElementCustomization(TSharedPtr<FRCSetAssetByPathBehaviorModelNew> InPathBehaviorModelNew)
```

[Разбор связанной реализации](symbols-0897.md#sym-896775)

<a id="sym-896795"></a>

## FRCAssetPathElementCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 25 · prototype

```
void FRCAssetPathElementCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0897.md#sym-896776)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-896796"></a>

## FRCAssetPathElementCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 26 · prototype

```
void FRCAssetPathElementCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0897.md#sym-896777)

<a id="sym-896797"></a>

## FRCAssetPathElementCustomization::OnPathChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 31 · prototype

```
void FRCAssetPathElementCustomization::OnPathChanged()
```

[Разбор связанной реализации](symbols-0897.md#sym-896778)

Комментарий исходника

```
Called when the path change
```

<a id="sym-896798"></a>

## FRCAssetPathElementCustomization::IsChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 34 · prototype

```
ECheckBoxState FRCAssetPathElementCustomization::IsChecked() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896779)

Комментарий исходника

```
Returns if the CheckBox is checked or not
```

<a id="sym-896799"></a>

## FRCAssetPathElementCustomization::OnCheckStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 37 · prototype

```
void FRCAssetPathElementCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0897.md#sym-896780)

Комментарий исходника

```
Callback called when you click on the CheckBox to enable/disable it
```

<a id="sym-896800"></a>

## FRCAssetPathElementCustomization::OnGetAssetFromSelectionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 40 · prototype

```
FReply FRCAssetPathElementCustomization::OnGetAssetFromSelectionClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896781)

Комментарий исходника

```
Callback called when you click on the arrow button next to the entries to retrieve the path of the selected Asset
```

<a id="sym-896801"></a>

## FRCAssetPathElementCustomization::IsCreateControllerButtonEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 43 · prototype

```
bool FRCAssetPathElementCustomization::IsCreateControllerButtonEnabled() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896782)

Комментарий исходника

```
Only lets you click the button if the path is empty.
```

<a id="sym-896802"></a>

## FRCAssetPathElementCustomization::OnCreateControllerButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 46 · prototype

```
FReply FRCAssetPathElementCustomization::OnCreateControllerButtonClicked()
```

[Разбор связанной реализации](symbols-0897.md#sym-896783)

Комментарий исходника

```
Callback called when you click on the plus button next to the entries to create a controller associated with the current RC Input entry
```

<a id="sym-896803"></a>

## FRCAssetPathElementCustomization::OnGetWidgetSwitcherIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 49 · prototype

```
int32 FRCAssetPathElementCustomization::OnGetWidgetSwitcherIndex() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896784)

Комментарий исходника

```
Retrieve the current widget switcher index
```

<a id="sym-896804"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 51 · prototype

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896785)

<a id="sym-896805"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath_ContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 53 · prototype

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath_ContentBrowser() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896786)

<a id="sym-896806"></a>

## FRCAssetPathElementCustomization::GetSelectedAssetPath_EntityList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 55 · prototype

```
FString FRCAssetPathElementCustomization::GetSelectedAssetPath_EntityList() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896787)

<a id="sym-896807"></a>

## FRCAssetPathElementCustomization::GetPathSelectorMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 57 · prototype

```
TSharedRef<SWidget> FRCAssetPathElementCustomization::GetPathSelectorMenuContent()
```

[Разбор связанной реализации](symbols-0897.md#sym-896788)

<a id="sym-896808"></a>

## FRCAssetPathElementCustomization::SetAssetPathFromContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 59 · prototype

```
void FRCAssetPathElementCustomization::SetAssetPathFromContentBrowser()
```

[Разбор связанной реализации](symbols-0897.md#sym-896789)

<a id="sym-896809"></a>

## FRCAssetPathElementCustomization::SetAssetPathFromEntityList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 61 · prototype

```
void FRCAssetPathElementCustomization::SetAssetPathFromEntityList()
```

[Разбор связанной реализации](symbols-0897.md#sym-896790)

<a id="sym-896810"></a>

## FRCAssetPathElementCustomization::SetAssetFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RCAssetPathElementCustomization.h, строка 63 · prototype

```
void FRCAssetPathElementCustomization::SetAssetFromPath(FString InPath)
```

[Разбор связанной реализации](symbols-0897.md#sym-896791)

<a id="sym-896811"></a>

## RemoteControlEntityCustomizationUtils::CreateDefaultWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 24 · function

```
void RemoteControlEntityCustomizationUtils::CreateDefaultWidget(const TPair<FString,FString> & Entry,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder,bool bReadOnly=false)
```

AST · строки 24–41

```
26 Объявляет — const FSlateFontInfo FontInfo = LayoutBuilder.GetDetailFont();
27 Объявляет — FDetailWidgetRow& Row = CategoryBuilder.AddCustomRow(FText::FromString(Entry.Key)) .NameContent() [ SNew(STextBlock) .Font(FontInfo) .Text(FText::FromString(Entry.Key)) ] .ValueContent() [ SNew(SEditableTextBox) .Font(FontInfo) .IsReadOnly(bReadOnly) .Text(FText::FromString(Entry.Value)) ];
```

<a id="sym-896812"></a>

## FRemoteControlEntityCustomization::FRemoteControlEntityCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 44 · function

```
FRemoteControlEntityCustomization::FRemoteControlEntityCustomization()
```

AST · строки 44–50

```
46 Вызывает MetadataCustomizations.Add(FName("Min"), FOnCustomizeMetadataEntry::CreateRaw(this, &FRemoteControlEntityCustomization::CreateRangeWidget))
49 Вызывает MetadataCustomizations.Add(FName("Max"), FOnCustomizeMetadataEntry::CreateLambda([](URemoteControlPreset*, const FGuid&, IDetailLayoutBuilder&, IDetailCategoryBuilder&){}))
```

<a id="sym-896813"></a>

## FRemoteControlEntityCustomization::FRemoteControlEntityCustomization::__anonf3bd0c6f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 49 · function

```
FRemoteControlEntityCustomization::FRemoteControlEntityCustomization::__anonf3bd0c6f0102(URemoteControlPreset*, const FGuid&, IDetailLayoutBuilder&, IDetailCategoryBuilder&)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Пустое тело функции.
```

<a id="sym-896814"></a>

## FRemoteControlEntityCustomization::CustomizeDetails

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 52 · function

```
void FRemoteControlEntityCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–77

```
54 Объявляет — TArray<TSharedPtr<FStructOnScope>> Structs;
55 Вызывает DetailBuilder.GetStructsBeingCustomized(Structs)
59 Если (ensure(Structs.Num() == 1 && Structs[0]))
61   Записывает в DisplayedEntity значение Structs[0]
64 Объявляет — IDetailCategoryBuilder& EntityCategory = DetailBuilder.EditCategory("RemoteControlEntity");
67 Объявляет — TArray<TSharedRef<IPropertyHandle>> Handles;
68 Вызывает EntityCategory.GetDefaultProperties(Handles)
70 Перебор — for (const TSharedRef<IPropertyHandle>& Handle : Handles)
72   Вызывает DetailBuilder.HideProperty(Handle)
76 Вызывает GeneratePropertyRows(DetailBuilder, EntityCategory)
```

<a id="sym-896815"></a>

## FRemoteControlEntityCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 79 · function

```
TSharedRef<IDetailCustomization> FRemoteControlEntityCustomization::MakeInstance()
```

AST · строки 79–82

```
81 Возвращает MakeShared<FRemoteControlEntityCustomization>()
```

<a id="sym-896816"></a>

## FRemoteControlEntityCustomization::CreateRangeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 84 · function

```
void FRemoteControlEntityCustomization::CreateRangeWidget(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 84–125

```
86 Объявляет — const FSlateFontInfo FontInfo = LayoutBuilder.GetDetailFont();
87 Объявляет — FText ToolTipText = LOCTEXT("ToolTip", "Maximum and minimum values hints for external applications.");
89 Операция — CategoryBuilder.AddCustomRow( LOCTEXT("ValueRangeLabel", "Value Range") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("RangeLabel", "Range")) .ToolTipText(ToolTipText) .Font(FontInfo) ] .ValueContent() [ SNew(SHorizontalBox) .ToolTipText(ToolTipText) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FRemoteControlEntityCustomization::GetMetadataValue, FRemoteControlProperty::MetadataKey_Min) .OnTextCommitted_Raw(this, &FRemoteControlEntityCustomization::OnMetadataKeyCommitted, FRemoteControlProperty::MetadataKey_Min) .Font(FontInfo) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(INVTEXT(" .. ")) .Font(FontInfo) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FRemoteControlEntityCustomization::GetMetadataValue, FRemoteControlProperty::MetadataKey_Max) .OnTextCommitted_Raw(this, &FRemoteControlEntityCustomization::OnMetadataKeyCommitted, FRemoteControlProperty::MetadataKey_Max) .Font(FontInfo) ] ]
```

<a id="sym-896817"></a>

## FRemoteControlEntityCustomization::CreateBindingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 127 · function

```
void FRemoteControlEntityCustomization::CreateBindingWidget(const FRemoteControlEntity * RCEntity,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder) const
```

AST · строки 127–176

```
129 Объявляет — const FSlateFontInfo FontInfo = LayoutBuilder.GetDetailFont();
130 Объявляет — FText ToolTipText = LOCTEXT("RCBindingToolTip", "The object this is currently bound to.");
132 Объявляет — FText PathNameText;
134 Если (ensure(RCEntity))
136   Если (UObject* Obj = RCEntity->GetBoundObject())
138     Записывает в PathNameText значение FText::FromString(Obj->GetPathName())
140   Иначе
142     Объявляет — FString BindingPath = RCEntity->GetLastBindingPath().ToString();
143     Если (!BindingPath.IsEmpty())
145       Записывает в PathNameText значение FText::Format(LOCTEXT("InvalidBindingPath", "INVALID_BINDING: {0}"), FText::FromString(BindingPath))
150 Если (PathNameText.IsEmpty())
152   Записывает в PathNameText значение LOCTEXT("NoBindingInformation", "INVALID_BINDING: - This entity has no binding information.")
155 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("BindingLabel", "Binding")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BindingLabel", "Binding")) .ToolTipText(ToolTipText) .Font(FontInfo) ] .ValueContent() [ SNew(SHorizontalBox) .ToolTipText(ToolTipText) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(PathNameText) .Font(FontInfo) ] ]
```

<a id="sym-896818"></a>

## FRemoteControlEntityCustomization::OnMetadataKeyCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 178 · function

```
void FRemoteControlEntityCustomization::OnMetadataKeyCommitted(const FText & Text,ETextCommit::Type Type,FName MetadataKey)
```

AST · строки 178–187

```
180 Если (FRemoteControlEntity* Entity = GetEntityPtr())
182   Вызывает check(Entity->GetOwner())
183   Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifiedMetadataTransaction", "Modified exposed entity metadata."));
184   Вызывает Entity->GetOwner()->Modify()
185   Вызывает Entity->SetMetadataValue(MetadataKey, Text.ToString())
```

<a id="sym-896819"></a>

## FRemoteControlEntityCustomization::GetEntityPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 189 · function

```
FRemoteControlEntity * FRemoteControlEntityCustomization::GetEntityPtr()
```

AST · строки 189–197

```
191 Если (!ensure(DisplayedEntity && DisplayedEntity->IsValid()))
193   Возвращает nullptr
196 Возвращает reinterpret_cast<FRemoteControlEntity*>(DisplayedEntity->GetStructMemory())
```

<a id="sym-896820"></a>

## FRemoteControlEntityCustomization::GetEntityPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 199 · function

```
const FRemoteControlEntity * FRemoteControlEntityCustomization::GetEntityPtr() const
```

AST · строки 199–207

```
201 Если (!ensure(DisplayedEntity && DisplayedEntity->IsValid()))
203   Возвращает nullptr
206 Возвращает reinterpret_cast<FRemoteControlEntity*>(DisplayedEntity->GetStructMemory())
```

<a id="sym-896821"></a>

## FRemoteControlEntityCustomization::GetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 209 · function

```
FText FRemoteControlEntityCustomization::GetMetadataValue(FName Key) const
```

AST · строки 209–221

```
211 Объявляет — FText Value;
213 Если (const FRemoteControlEntity* Entity = GetEntityPtr())
215   Если (const FString* FoundValue = Entity->GetMetadata().Find(Key))
217     Записывает в Value значение FText::FromString(*FoundValue)
220 Возвращает Value
```

<a id="sym-896822"></a>

## FRemoteControlEntityCustomization::GeneratePropertyRows

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 223 · function

```
void FRemoteControlEntityCustomization::GeneratePropertyRows(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 223–269

```
225 Объявляет — auto AddPropertyRow = [&DetailBuilder, &CategoryBuilder](const FString&& Name, const FString& Value, bool bReadOnly) { RemoteControlEntityCustomizationUtils::CreateDefaultWidget(TPair<FString, FString>{Name, Value}, DetailBuilder, CategoryBuilder, bReadOnly); };
230 Если (DisplayedEntity && DisplayedEntity->IsValid())
232   Если (FRemoteControlEntity* Entity = GetEntityPtr())
235     Вызывает AddPropertyRow(TEXT("Label"), Entity->GetLabel().ToString(), /*bReadOnly=*/true)
236     Вызывает AddPropertyRow(TEXT("Id"), Entity->GetId().ToString(), /*bReadOnly=*/true)
239     Если (DisplayedEntity->GetStruct()->IsChildOf(FRemoteControlField::StaticStruct()))
241       Объявляет — FName FieldName = static_cast<FRemoteControlField*>(Entity)->FieldName;
242       Вызывает AddPropertyRow(TEXT("FieldName"), FieldName.ToString(), /*bReadOnly=*/true)
245     Вызывает CreateBindingWidget(Entity, DetailBuilder, CategoryBuilder)
247     Если (URemoteControlPreset* Preset = Entity->GetOwner())
250       Перебор — for (const TPair<FName, FString>& Entry : Entity->GetMetadata())
252         Если (FOnCustomizeMetadataEntry* Handler = MetadataCustomizations.Find(Entry.Key))
254           Вызывает Handler->ExecuteIfBound(Preset, Entity->GetId(), DetailBuilder, CategoryBuilder)
256         Иначе
256           Если (const FOnCustomizeMetadataEntry* ExternalHandler = FRemoteControlUIModule::Get().GetEntityMetadataCustomizations().Find(Entry.Key))
258             Вызывает ExternalHandler->ExecuteIfBound(Preset, Entity->GetId(), DetailBuilder, CategoryBuilder)
260           Иначе
263             Вызывает AddPropertyRow(Entry.Key.ToString(), Entry.Value, /*bReadOnly=*/false)
```

<a id="sym-896823"></a>

## FRemoteControlEntityCustomization::GeneratePropertyRows::__anonf3bd0c6f0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.cpp, строка 226 · function

```
FRemoteControlEntityCustomization::GeneratePropertyRows::__anonf3bd0c6f0202(const FString&& Name, const FString& Value, bool bReadOnly)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&DetailBuilder, &CategoryBuilder]
227 Вызывает RemoteControlEntityCustomizationUtils::CreateDefaultWidget(TPair<FString, FString>{Name, Value}, DetailBuilder, CategoryBuilder, bReadOnly)
```

<a id="sym-896824"></a>

## FRemoteControlEntityCustomization::FRemoteControlEntityCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 20 · prototype

```
FRemoteControlEntityCustomization::FRemoteControlEntityCustomization()
```

[Разбор связанной реализации](symbols-0897.md#sym-896812)

<a id="sym-896825"></a>

## FRemoteControlEntityCustomization::CustomizeDetails

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 22 · prototype

```
void FRemoteControlEntityCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0897.md#sym-896814)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-896826"></a>

## FRemoteControlEntityCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FRemoteControlEntityCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0897.md#sym-896815)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-896827"></a>

## FRemoteControlEntityCustomization::CreateRangeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 30 · prototype

```
void FRemoteControlEntityCustomization::CreateRangeWidget(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0897.md#sym-896816)

Комментарий исходника

```
Create a widget that handles modifying the min and max properties.
```

<a id="sym-896828"></a>

## FRemoteControlEntityCustomization::CreateBindingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 33 · prototype

```
void FRemoteControlEntityCustomization::CreateBindingWidget(const FRemoteControlEntity * RCEntity,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896817)

Комментарий исходника

```
Create a widget that displays what's the entity currently bound to.
```

<a id="sym-896829"></a>

## FRemoteControlEntityCustomization::OnMetadataKeyCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 36 · prototype

```
void FRemoteControlEntityCustomization::OnMetadataKeyCommitted(const FText & Text,ETextCommit::Type Type,FName MetadataKey)
```

[Разбор связанной реализации](symbols-0897.md#sym-896818)

Комментарий исходника

```
Handler called upon modifying the metadata of an exposed entity.
```

<a id="sym-896830"></a>

## FRemoteControlEntityCustomization::GetEntityPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 39 · prototype

```
FRemoteControlEntity * FRemoteControlEntityCustomization::GetEntityPtr()
```

[Разбор связанной реализации](symbols-0897.md#sym-896819)

Комментарий исходника

```
Get a pointer to the entity currently being displayed in the details view.
```

<a id="sym-896831"></a>

## FRemoteControlEntityCustomization::GetEntityPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 42 · prototype

```
const FRemoteControlEntity * FRemoteControlEntityCustomization::GetEntityPtr() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896820)

Комментарий исходника

```
Get a const pointer to the entity currently being displayed in the details view.
```

<a id="sym-896832"></a>

## FRemoteControlEntityCustomization::GetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 45 · prototype

```
FText FRemoteControlEntityCustomization::GetMetadataValue(FName Key) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896821)

Комментарий исходника

```
Get a value from the metadata map of the entity.
```

<a id="sym-896833"></a>

## FRemoteControlEntityCustomization::GeneratePropertyRows

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Customizations/RemoteControlEntityCustomization.h, строка 48 · prototype

```
void FRemoteControlEntityCustomization::GeneratePropertyRows(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0897.md#sym-896822)

Комментарий исходника

```
Generate property row widgets
```

<a id="sym-896834"></a>

## FCustomTypeFilterData::AddCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 27 · function

```
void FCustomTypeFilterData::AddCategory(TSharedPtr<FFilterCategory> InCategory)
```

Передаёт управление Categories.Add с аргументами InCategory. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Categories.Add(InCategory)
```

<a id="sym-896835"></a>

## FCustomTypeFilterData::BuildBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 32 · function

```
void FCustomTypeFilterData::BuildBackendFilter(FRCFilter & OutFilter)
```

AST · строки 32–50

```
34 Если (AssetTypeActions.IsValid() && AssetTypeActions.Pin()->CanFilter())
36   Вызывает OutFilter.AddTypeFilter(AssetTypeActions.Pin()->GetSupportedClass())
38 Иначе
38   Если (Class)
40     Вызывает OutFilter.AddTypeFilter(Class)
42   Иначе
42     Если (!CustomTypeName.IsNone())
44       Вызывает OutFilter.AddTypeFilter(CustomTypeName)
46     Иначе
48       Вызывает OutFilter.AddTypeFilter(EntityType)
```

<a id="sym-896836"></a>

## FCustomTypeFilterData::GetAssetTypeActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 52 · function

```
TSharedPtr<IAssetTypeActions> FCustomTypeFilterData::GetAssetTypeActions() const
```

Возвращает результат AssetTypeActions.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает AssetTypeActions.Pin()
```

<a id="sym-896837"></a>

## FCustomTypeFilterData::GetCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 57 · function

```
TArray<TSharedPtr<FFilterCategory>> FCustomTypeFilterData::GetCategories() const
```

AST · строки 57–60

```
59 Возвращает Categories
```

<a id="sym-896838"></a>

## FCustomTypeFilterData::GetClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 62 · function

```
UClass * FCustomTypeFilterData::GetClass() const
```

AST · строки 62–70

```
64 Если (TSharedPtr<IAssetTypeActions> AssetTypeActionsPin = AssetTypeActions.Pin())
66   Возвращает AssetTypeActionsPin->GetSupportedClass()
69 Возвращает Class
```

<a id="sym-896839"></a>

## FCustomTypeFilterData::GetEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 72 · function

```
FFieldClass * FCustomTypeFilterData::GetEntityType() const
```

AST · строки 72–75

```
74 Возвращает EntityType
```

<a id="sym-896840"></a>

## FCustomTypeFilterData::GetEntityTypeCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 77 · function

```
EEntityTypeCategories::Type FCustomTypeFilterData::GetEntityTypeCategory() const
```

AST · строки 77–80

```
79 Возвращает EntityTypeCategory
```

<a id="sym-896841"></a>

## FCustomTypeFilterData::GetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 82 · function

```
FLinearColor FCustomTypeFilterData::GetColor() const
```

AST · строки 82–95

```
84 Если (TSharedPtr<IAssetTypeActions> AssetTypeActionsPin = AssetTypeActions.Pin())
86   Возвращает AssetTypeActionsPin->GetTypeColor()
89 Если (EntityTypeCategory & EEntityTypeCategories::Containers)
91   Возвращает FLinearColor::White
94 Возвращает Color
```

<a id="sym-896842"></a>

## FCustomTypeFilterData::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 97 · function

```
FText FCustomTypeFilterData::GetName() const
```

AST · строки 97–120

```
99 Если (!FilterDisplayName.IsEmpty())
101   Возвращает FilterDisplayName
104 Если (TSharedPtr<IAssetTypeActions> AssetTypeActionsPin = AssetTypeActions.Pin())
106   Возвращает AssetTypeActionsPin->GetName()
109 Если (Class)
111   Возвращает Class->GetDisplayNameText()
114 Если (!CustomTypeName.IsNone())
116   Возвращает FText::FromName(CustomTypeName)
119 Возвращает GetProperEntityDisplayName()
```

<a id="sym-896843"></a>

## FCustomTypeFilterData::GetFilterName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 122 · function

```
FString FCustomTypeFilterData::GetFilterName() const
```

AST · строки 122–140

```
124 Если (TSharedPtr<IAssetTypeActions> AssetTypeActionsPin = AssetTypeActions.Pin())
126   Возвращает AssetTypeActionsPin->GetFilterName().ToString()
129 Если (Class)
131   Возвращает Class->GetFName().ToString()
134 Если (!CustomTypeName.IsNone())
136   Возвращает CustomTypeName.ToString()
139 Возвращает EntityType->GetFName().ToString()
```

<a id="sym-896844"></a>

## FCustomTypeFilterData::GetSlateIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 142 · function

```
FSlateIcon FCustomTypeFilterData::GetSlateIcon() const
```

AST · строки 142–150

```
144 Если (EntityTypeCategory & EEntityTypeCategories::Assets)
146   Возвращает FSlateIconFinder::FindIconForClass(GetClass())
149 Возвращает GetProperEntityIcon()
```

<a id="sym-896845"></a>

## FCustomTypeFilterData::ResetBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 152 · function

```
void FCustomTypeFilterData::ResetBackendFilter(FRCFilter & OutFilter)
```

AST · строки 152–173

```
154 Если (AssetTypeActions.IsValid())
156   Если (AssetTypeActions.Pin()->CanFilter())
158     Вызывает OutFilter.RemoveTypeFilter(AssetTypeActions.Pin()->GetSupportedClass())
161 Иначе
161   Если (Class)
163     Вызывает OutFilter.RemoveTypeFilter(Class)
165   Иначе
165     Если (!CustomTypeName.IsNone())
167       Вызывает OutFilter.RemoveTypeFilter(CustomTypeName)
169     Иначе
171       Вызывает OutFilter.RemoveTypeFilter(EntityType)
```

<a id="sym-896846"></a>

## FCustomTypeFilterData::GetProperEntityDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 175 · function

```
FText FCustomTypeFilterData::GetProperEntityDisplayName() const
```

AST · строки 175–195

```
177 Объявляет — FString EntityTypeName = EntityType->GetName();
179 Вызывает EntityTypeName.RemoveFromEnd("Property")
181 Если (EntityTypeName.Contains("Bool"))
183   Записывает в EntityTypeName значение "Boolean"
185 Иначе
185   Если (EntityTypeName.Contains("Int"))
187     Записывает в EntityTypeName значение EntityTypeName.Replace(TEXT("Int"), TEXT("Integer"))
189   Иначе
189     Если (EntityTypeName.Contains("Str"))
191       Записывает в EntityTypeName значение "String"
194 Возвращает FText::FromString(EntityTypeName)
```

<a id="sym-896847"></a>

## FCustomTypeFilterData::GetProperEntityIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/CustomRCFilterData.cpp, строка 197 · function

```
FSlateIcon FCustomTypeFilterData::GetProperEntityIcon() const
```

AST · строки 197–222

```
199 Объявляет — FSlateIcon ProperEntityIcon = EmptyIcon;
201 Если (EntityTypeCategory & EEntityTypeCategories::Containers)
203   Если (EntityType->IsChildOf(FArrayProperty::StaticClass()))
205     Записывает в ProperEntityIcon значение ArrayIcon
207   Иначе
207     Если (EntityType->IsChildOf(FSetProperty::StaticClass()))
209       Записывает в ProperEntityIcon значение SetIcon
211     Иначе
211       Если (EntityType->IsChildOf(FMapProperty::StaticClass()))
213         Записывает в ProperEntityIcon значение MapIcon
216 Иначе
216   Если (EntityType->IsChildOf(FProperty::StaticClass()))
218     Записывает в ProperEntityIcon значение EntityIcon
221 Возвращает ProperEntityIcon
```

<a id="sym-896848"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 11 · function

```
void FRCFilter::AddTypeFilter(FFieldClass * InEntityTypeFilter)
```

Передаёт управление EntityTypeFilters.Add с аргументами InEntityTypeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает EntityTypeFilters.Add(InEntityTypeFilter)
```

<a id="sym-896849"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 16 · function

```
void FRCFilter::AddTypeFilter(const FName InCustomTypeFilter)
```

Передаёт управление CustomTypeFilters.Add с аргументами InCustomTypeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает CustomTypeFilters.Add(InCustomTypeFilter)
```

<a id="sym-896850"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 21 · function

```
void FRCFilter::AddTypeFilter(UClass * InAssetTypeFilter)
```

Передаёт управление AssetTypeFilters.Add с аргументами InAssetTypeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает AssetTypeFilters.Add(InAssetTypeFilter)
```

<a id="sym-896851"></a>

## FRCFilter::DoesPassFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 26 · function

```
bool FRCFilter::DoesPassFilters(FEntityFilterType InEntityItem)
```

AST · строки 26–73

```
28 Объявляет — const SRCPanelTreeNode::ENodeType EntityRCType = InEntityItem->GetRCType();
31 Если (EntityRCType == SRCPanelTreeNode::FieldChild)
33   Возвращает false
37 Если (EntityRCType == SRCPanelTreeNode::Actor)
39   Возвращает CustomTypeFilters.Contains(RemoteControlTypes::NAME_RCActors)
42 Если (EntityRCType == SRCPanelTreeNode::Field)
44   Объявляет — const TSharedRef<const SRCPanelExposedField> ExposedField = StaticCastSharedRef<const SRCPanelExposedField>(InEntityItem);
47   Если (ExposedField->GetFieldType() == EExposedFieldType::Function)
49     Возвращает CustomTypeFilters.Contains(RemoteControlTypes::NAME_RCFunctions)
52   Если (TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(ExposedField->GetRemoteControlField().Pin()))
54     Если (FProperty* Property = RCProperty->GetProperty())
56       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
58         Возвращает AssetTypeFilters.Contains(ObjectProperty->PropertyClass)
61       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
64         Возвращает CustomTypeFilters.Contains(StructProperty->Struct->GetFName())
67       Возвращает EntityTypeFilters.Contains(Property->GetClass())
72 Возвращает false
```

<a id="sym-896852"></a>

## FRCFilter::HasAnyActiveFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 75 · function

```
bool FRCFilter::HasAnyActiveFilters()
```

AST · строки 75–78

```
77 Возвращает CustomTypeFilters.Num() || EntityTypeFilters.Num() || AssetTypeFilters.Num()
```

<a id="sym-896853"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 80 · function

```
void FRCFilter::RemoveTypeFilter(FFieldClass * InEntityTypeFilter)
```

AST · строки 80–86

```
82 Если (EntityTypeFilters.Contains(InEntityTypeFilter))
84   Вызывает EntityTypeFilters.Remove(InEntityTypeFilter)
```

<a id="sym-896854"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 88 · function

```
void FRCFilter::RemoveTypeFilter(const FName & InCustomTypeFilter)
```

AST · строки 88–94

```
90 Если (CustomTypeFilters.Contains(InCustomTypeFilter))
92   Вызывает CustomTypeFilters.Remove(InCustomTypeFilter)
```

<a id="sym-896855"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/RCFilter.cpp, строка 96 · function

```
void FRCFilter::RemoveTypeFilter(UClass * InAssetTypeFilter)
```

AST · строки 96–102

```
98 Если (AssetTypeFilters.Contains(InAssetTypeFilter))
100   Вызывает AssetTypeFilters.Remove(InAssetTypeFilter)
```

<a id="sym-896856"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilterEntityType,FFieldClass *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilterEntityType,FFieldClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-896857"></a>

## SRCFilterBar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 51 · function

```
SRCFilterBar::SLATE_BEGIN_ARGS(SRCFilterBar)
```

AST · строки 51–53

```
52 Инициализирует — : _UseDefaultEntityFilters(true)
53 Пустое тело функции.
```

<a id="sym-896858"></a>

## SRCFilterBar::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 56 · function

```
SRCFilterBar::SLATE_EVENT(SRCFilterBar<FilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 56–86

```
75 Записывает в bUseDefaultEntityFilters значение InArgs._UseDefaultEntityFilters
76 Записывает в CustomTypeFilters значение InArgs._CustomTypeFilters
78 Объявляет — typename SBasicFilterBar<FilterType>::FArguments Args;
79 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
80 Записывает в Args._CustomFilters значение InArgs._CustomFilters
81 Записывает в Args._OnExtendAddFilterMenu значение InArgs._OnExtendAddFilterMenu
83 Вызывает SBasicFilterBar<FilterType>::Construct(Args)
85 Вызывает CreateEntityTypeFilters()
```

<a id="sym-896859"></a>

## SRCFilterBar::FEntityFilter::FEntityFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 97 · function

```
SRCFilterBar::FEntityFilter::FEntityFilter(TSharedRef<FCustomTypeFilterData> InCustomTypeFilter,FOnFilterChanged InOnFilterChanged)
```

AST · строки 97–102

```
98 Инициализирует — : bEnabled(false) , CustomTypeFilter(InCustomTypeFilter) , OnFilterChanged(InOnFilterChanged)
101 Пустое тело функции.
```

<a id="sym-896860"></a>

## SRCFilterBar::FEntityFilter::GetBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 105 · function

```
void SRCFilterBar::FEntityFilter::GetBackendFilter(FRCFilter & OutFilter) const
```

AST · строки 105–118

```
107 Если (CustomTypeFilter)
109   Если (bEnabled)
111     Вызывает CustomTypeFilter->BuildBackendFilter(OutFilter)
113   Иначе
115     Вызывает CustomTypeFilter->ResetBackendFilter(OutFilter)
```

<a id="sym-896861"></a>

## SRCFilterBar::FEntityFilter::GetCustomTypeFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 121 · function

```
const TSharedPtr<FCustomTypeFilterData> & SRCFilterBar::FEntityFilter::GetCustomTypeFilterData() const
```

Границы Ctags · строки 121–124

```
123 Возвращает CustomTypeFilter
```

<a id="sym-896862"></a>

## SRCFilterBar::FEntityFilter::GetFilterDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 127 · function

```
FText SRCFilterBar::FEntityFilter::GetFilterDisplayName() const
```

AST · строки 127–135

```
129 Если (CustomTypeFilter.IsValid())
131   Возвращает CustomTypeFilter->GetName()
134 Возвращает LOCTEXT("NoneText", "None")
```

<a id="sym-896863"></a>

## SRCFilterBar::FEntityFilter::GetFilterName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 138 · function

```
FString SRCFilterBar::FEntityFilter::GetFilterName() const
```

AST · строки 138–146

```
140 Если (CustomTypeFilter.IsValid())
142   Возвращает CustomTypeFilter->GetFilterName()
145 Возвращает "None"
```

<a id="sym-896864"></a>

## SRCFilterBar::FEntityFilter::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 149 · function

```
bool SRCFilterBar::FEntityFilter::IsEnabled() const
```

AST · строки 149–152

```
151 Возвращает bEnabled
```

<a id="sym-896865"></a>

## SRCFilterBar::FEntityFilter::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 155 · function

```
void SRCFilterBar::FEntityFilter::SetEnabled(bool InEnabled,bool InExecuteOnFilterChanged=true)
```

AST · строки 155–166

```
157 Если (InEnabled != bEnabled)
159   Записывает в bEnabled значение InEnabled
161   Если (InExecuteOnFilterChanged)
163     Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-896866"></a>

## SRCFilterBar::GetCombinedBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 183 · function

```
FRCFilter SRCFilterBar::GetCombinedBackendFilter() const
```

AST · строки 183–199

```
185 Объявляет — FRCFilter CombinedFilter;
188 Цикл — for (int32 FilterIdx = 0; FilterIdx < EntityFilters.Num(); ++FilterIdx)
190   Объявляет — const TSharedPtr<FEntityFilter> EntityFilter = EntityFilters[FilterIdx];
192   Если (EntityFilter.IsValid())
194     Вызывает EntityFilter->GetBackendFilter(CombinedFilter)
198 Возвращает CombinedFilter
```

<a id="sym-896867"></a>

## SRCFilterBar::RemoveAllFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 202 · function

```
void SRCFilterBar::RemoveAllFilters()
```

AST · строки 202–209

```
204 Вызывает EntityFilters.Empty()
206 Вызывает SBasicFilterBar<FilterType>::RemoveAllFilters()
208 Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-896868"></a>

## SRCFilterBar::AddEntityFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 214 · function

```
TSharedRef<FEntityFilter> SRCFilterBar::AddEntityFilter(const TSharedPtr<FCustomTypeFilterData> & CustomTypeFilter)
```

AST · строки 214–222

```
216 Объявляет — TSharedRef<FEntityFilter> NewFilter = MakeShared<FEntityFilter>(CustomTypeFilter.ToSharedRef(), this->OnFilterChanged);
219 Вызывает EntityFilters.Add(NewFilter)
221 Возвращает NewFilter
```

<a id="sym-896869"></a>

## SRCFilterBar::HasAnyFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 225 · function

```
bool SRCFilterBar::HasAnyFilters() const
```

AST · строки 225–228

```
227 Возвращает EntityFilters.Num() > 0
```

<a id="sym-896870"></a>

## SRCFilterBar::RemoveEntityFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 231 · function

```
void SRCFilterBar::RemoveEntityFilter(const TSharedPtr<FCustomTypeFilterData> & CustomTypeFilter,bool ExecuteOnFilterChanged=true)
```

AST · строки 231–255

```
233 Объявляет — TSharedPtr<FEntityFilter> FilterToRemove;
235 Перебор — for (const TSharedPtr<FEntityFilter>& EntityFilter : EntityFilters)
237   Объявляет — const TSharedPtr<FCustomTypeFilterData>& EntityFilterData = EntityFilter->GetCustomTypeFilterData();
239   Если (EntityFilterData == CustomTypeFilter)
241     Записывает в FilterToRemove значение EntityFilter
242     Выходит из ближайшего цикла или switch — break;
246 Если (FilterToRemove.IsValid())
248   Вызывает EntityFilters.Remove(FilterToRemove.ToSharedRef())
250   Если (ExecuteOnFilterChanged)
252     Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-896871"></a>

## SRCFilterBar::OnResetFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 258 · function

```
void SRCFilterBar::OnResetFilters()
```

Передаёт управление RemoveAllFilters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает RemoveAllFilters()
```

<a id="sym-896872"></a>

## SRCFilterBar::CreateEntityTypeFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 264 · function

```
void SRCFilterBar::CreateEntityTypeFilters()
```

AST с фрагментами · строки 264–385

```
266 Если (!bUseDefaultEntityFilters)
268   Завершает вызов без значения
271 Вызывает TypeFilterCategories.Empty()
276 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Core , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Core", "Core"), LOCTEXT("CoreFilterTooltip", "Filter in entities of core types."))) )
279 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Strings , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Strings", "Strings"), LOCTEXT("StringsFilterTooltip", "Filter in entities of string types."))) )
282 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Structs , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Structs", "Structures"), LOCTEXT("StructsFilterTooltip", "Filter in entities of structure types."))) )
285 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Objects , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Objects", "Objects"), LOCTEXT("ObjectsFilterTooltip", "Filter in entities of objects types."))) )
288 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Containers , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Containers", "Containers"), LOCTEXT("ContainersFilterTooltip", "Filter in entities of container types."))) )
291 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::References , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_References", "References"), LOCTEXT("ReferencesFilterTooltip", "Filter in entities of reference types."))) )
294 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::UserDefined , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_UserDefined", "Custom"), LOCTEXT("UserDefinedFilterTooltip", "Filter in entities of custom types."))) )
297 Вызывает TypeFilterCategories.Add(EEntityTypeCategories::Primary , MakeShareable(new FFilterCategory(LOCTEXT("TypeFilter_Primary", "All"), LOCTEXT("PrimaryFilterTooltip", "Filter in entities of unique types."))) )
301 Объявляет — auto GetTypeDisplayText = [](FName InCategory, FName InSubCategory = NAME_None)->FText { constexpr bool bForMenu = true; return UEdGraphSchema_K2::GetCategoryText(InCategory, InSubCategory, bForMenu); };
309 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FBoolProperty::StaticClass() , GetTypeDisplayText(UEdGraphSchema_K2::PC_Boolean))
310 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FByteProperty::StaticClass() , GetTypeDisplayText(UEdGraphSchema_K2::PC_Byte))
311 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FEnumProperty::StaticClass() , GetTypeDisplayText(UEdGraphSchema_K2::PC_Enum))
312 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FFloatProperty::StaticClass(), GetTypeDisplayText(UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Float))
313 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FIntProperty::StaticClass() , GetTypeDisplayText(UEdGraphSchema_K2::PC_Int))
314 Вызывает PopulateFilterData(EEntityTypeCategories::Core, FInt64Property::StaticClass(), GetTypeDisplayText(UEdGraphSchema_K2::PC_Int64))
317 Вызывает PopulateFilterData(EEntityTypeCategories::Strings, FNameProperty::StaticClass(), GetTypeDisplayText(UEdGraphSchema_K2::PC_Name))
318 Вызывает PopulateFilterData(EEntityTypeCategories::Strings, FStrProperty::StaticClass() , GetTypeDisplayText(UEdGraphSchema_K2::PC_String))
319 Вызывает PopulateFilterData(EEntityTypeCategories::Strings, FTextProperty::StaticClass(), GetTypeDisplayText(UEdGraphSchema_K2::PC_Text))
322 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FStructProperty::StaticClass(), TBaseStructure<FVector>::Get()->GetDisplayNameText(), NAME_Vector)
323 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FStructProperty::StaticClass(), TBaseStructure<FRotator>::Get()->GetDisplayNameText(), NAME_Rotator)
324 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FStructProperty::StaticClass(), TBaseStructure<FColor>::Get()->GetDisplayNameText(), NAME_Color)
325 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FStructProperty::StaticClass(), TBaseStructure<FTransform>::Get()->GetDisplayNameText(), NAME_Transform)
326 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FProperty::StaticClass(), LOCTEXT("RCActorsDisplayName", "Exposed Actors"), RemoteControlTypes::NAME_RCActors)
327 Вызывает PopulateFilterData(EEntityTypeCategories::Primary, FProperty::StaticClass(), LOCTEXT("RCFunctionsDisplayName", "Exposed Functions"), RemoteControlTypes::NAME_RCFunctions)
330 Вызывает PopulateFilterData(EEntityTypeCategories::Containers, FArrayProperty::StaticClass(), LOCTEXT("ArrayDisplayName", "Array"))
331 Вызывает PopulateFilterData(EEntityTypeCategories::Containers, FMapProperty::StaticClass() , LOCTEXT("MapDisplayName", "Map"))
332 Вызывает PopulateFilterData(EEntityTypeCategories::Containers, FSetProperty::StaticClass() , LOCTEXT("SetDisplayName", "Set"))
335 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
337 Вызывает AssetFilterCategories.Empty()
340 Вызывает AssetFilterCategories.Add(EAssetTypeCategories::Basic, MakeShareable(new FFilterCategory(LOCTEXT("BasicFilter", "Basic"), LOCTEXT("BasicFilterTooltip", "Filter by basic assets."))))
343 Вызывает AssetFilterCategories.Add(EAssetTypeCategories::Materials, MakeShareable(new FFilterCategory(LOCTEXT("MaterialFilter", "Materials"), LOCTEXT("MaterialsFilterTooltip", "Filter by material assets."))))
346 Объявляет — TArray<TWeakPtr<IAssetTypeActions>> AssetTypeActionsList;
347 Вызывает AssetToolsModule.Get().GetAssetTypeActionsList(AssetTypeActionsList)
350 Операция — struct FCompareIAssetTypeActions { FORCEINLINE bool operator()(const TWeakPtr<IAssetTypeActions>& A, const TWeakPtr<IAssetTypeActions>& B) const { return A.Pin()->GetName().CompareTo(B.Pin()->GetName()) == -1; } }
358 Вызывает AssetTypeActionsList.Sort(FCompareIAssetTypeActions())
360 Объявляет — const TSharedRef<FPathPermissionList>& AssetClassPermissionList = AssetToolsModule.Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
363 Цикл — for (int32 ClassIdx = 0; ClassIdx < AssetTypeActionsList.Num(); ++ClassIdx)
365   Объявляет — const TWeakPtr<IAssetTypeActions>& WeakTypeActions = AssetTypeActionsList[ClassIdx];
366   Если (WeakTypeActions.IsValid())
368     Объявляет — TSharedPtr<IAssetTypeActions> TypeActions = WeakTypeActions.Pin();
369     Если (ensure(TypeActions.IsValid()) && TypeActions->CanFilter())
371       Объявляет — UClass* SupportedClass = TypeActions->GetSupportedClass();
372       Если ((!SupportedClass || AssetClassPermissionList->PassesFilter(SupportedClass->GetClassPathName().ToString())) && (TypeActions->GetCategories() & (EAssetTypeCategories::Basic | EAssetTypeCategories::Materials)) && !AssetTypesToIgnore.Contains(TypeActions->GetName().ToString()))
377         Вызывает PopulateFilterData(TypeActions)
384 Вызывает UpdateEntityTypeCategories()
```

<a id="sym-896873"></a>

## SRCFilterBar::CreateEntityTypeFilters::__anondf8bad810102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 303 · function

```
FText SRCFilterBar::CreateEntityTypeFilters::__anondf8bad810102(FName InCategory, FName InSubCategory = NAME_None)
```

Лямбда AST · строки 303–306

```
302 Захват лямбды — []
304 Объявляет — constexpr bool bForMenu = true;
305 Возвращает UEdGraphSchema_K2::GetCategoryText(InCategory, InSubCategory, bForMenu)
```

<a id="sym-896874"></a>

## SRCFilterBar::CreateEntityTypeFilters::FCompareIAssetTypeActions::operator ()

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 352 · function

```
bool SRCFilterBar::CreateEntityTypeFilters::FCompareIAssetTypeActions::operator ()(const TWeakPtr<IAssetTypeActions> & A,const TWeakPtr<IAssetTypeActions> & B) const
```

AST · строки 352–355

```
354 Возвращает A.Pin()->GetName().CompareTo(B.Pin()->GetName()) == -1
```

<a id="sym-896875"></a>

## SRCFilterBar::UpdateEntityTypeCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 388 · function

```
void SRCFilterBar::UpdateEntityTypeCategories()
```

AST · строки 388–411

```
390 Перебор — for (const TSharedRef<FCustomTypeFilterData>& CustomTypeFilter : CustomTypeFilters)
392   Цикл — for (TMap<EEntityTypeCategories::Type, TSharedPtr<FFilterCategory>>::TIterator MenuIt = TypeFilterCategories.CreateIterator(); MenuIt; ++MenuIt)
394     Если (MenuIt.Key() & CustomTypeFilter->GetEntityTypeCategory())
396       Вызывает CustomTypeFilter->AddCategory(MenuIt.Value())
400   Цикл — for (TMap<EAssetTypeCategories::Type, TSharedPtr<FFilterCategory>>::TIterator MenuIt = AssetFilterCategories.CreateIterator(); MenuIt; ++MenuIt)
402     Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = CustomTypeFilter->GetAssetTypeActions())
404       Если (MenuIt.Key() & AssetTypeActions->GetCategories())
406         Вызывает CustomTypeFilter->AddCategory(MenuIt.Value())
```

<a id="sym-896876"></a>

## SRCFilterBar::CreateFiltersMenuCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 416 · function

```
void SRCFilterBar::CreateFiltersMenuCategory(FToolMenuSection & Section,const TArray<TSharedPtr<FCustomTypeFilterData>> CustomTypeFilterDatas) const
```

AST · строки 416–436

```
418 Цикл — for (int32 EntityFilterIdx = 0; EntityFilterIdx < CustomTypeFilterDatas.Num(); ++EntityFilterIdx)
420   Объявляет — const TSharedPtr<FCustomTypeFilterData>& CustomTypeFilterData = CustomTypeFilterDatas[EntityFilterIdx];
422   Объявляет — const FText& LabelText = CustomTypeFilterData->GetName();
424   Вызывает Section.AddMenuEntry( NAME_None, LabelText, FText::Format(LOCTEXT("FilterByTooltipPrefix", "Filter in entities of type {0}."), LabelText), CustomTypeFilterData->GetSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SRCFilterBar<FilterType>*>(this), &SRCFilterBar<FilterType>::FilterByTypeClicked, CustomTypeFilterData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SRCFilterBar<FilterType>::IsEntityTypeInUse, CustomTypeFilterData)), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-896877"></a>

## SRCFilterBar::CreateFiltersMenuCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 439 · function

```
void SRCFilterBar::CreateFiltersMenuCategory(UToolMenu * InMenu,const TArray<TSharedPtr<FCustomTypeFilterData>> CustomTypeFilterDatas) const
```

AST · строки 439–442

```
441 Вызывает CreateFiltersMenuCategory(InMenu->AddSection("Section"), CustomTypeFilterDatas)
```

<a id="sym-896878"></a>

## SRCFilterBar::MakeAddFilterMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 445 · function

```
TSharedRef<SWidget> SRCFilterBar::MakeAddFilterMenu()
```

AST · строки 445–476

```
447 Объявляет — const FName FilterMenuName = "RCFilterBar.RCFilterMenu";
448 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
450   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
451   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
452   Записывает в Menu->bCloseSelfOnly значение true
454   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (URCFilterBarContext* Context = InMenu->FindContext<URCFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu, Context->MenuExpansion, FOnFilterEntityType()); } }) )
464 Объявляет — URCFilterBarContext* FilterBarContext = NewObject<URCFilterBarContext>();
465 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddRCFilterMenu::CreateSP(this, &SRCFilterBar<FilterType>::PopulateAddFilterMenu)
468 Если (TSharedPtr<FFilterCategory>* PrimaryCategory = TypeFilterCategories.Find(EEntityTypeCategories::Primary))
470   Записывает в FilterBarContext->MenuExpansion значение *PrimaryCategory
473 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
475 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-896879"></a>

## SRCFilterBar::MakeAddFilterMenu::__anondf8bad810202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 455 · function

```
SRCFilterBar::MakeAddFilterMenu::__anondf8bad810202(UToolMenu* InMenu)
```

Лямбда AST · строки 455–460

```
454 Захват лямбды — []
456 Если (URCFilterBarContext* Context = InMenu->FindContext<URCFilterBarContext>())
458   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu, Context->MenuExpansion, FOnFilterEntityType())
```

<a id="sym-896880"></a>

## SRCFilterBar::PopulateAddFilterMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 479 · function

```
void SRCFilterBar::PopulateAddFilterMenu(UToolMenu * Menu,TSharedPtr<FFilterCategory> MenuExpansion,FOnFilterEntityType OnFilterEntityType)
```

AST · строки 479–642

```
482 Операция — struct FCategoryMenu { /** The Property Type that belong to this category */ TArray<TSharedPtr<FCustomTypeFilterData>> EntityTypes; //Menu section FName SectionExtensionHook; FText SectionHeading; FCategoryMenu(const FName& InSectionExtensionHook, const FText& InSectionHeading) : SectionExtensionHook(InSectionExtensionHook) , SectionHeading(InSectionHeading) {} }
498 Объявляет — TMap<TSharedPtr<FFilterCategory>, FCategoryMenu> CategoryToMenuMap;
501 Перебор — for (const TSharedRef<FCustomTypeFilterData>& CustomTypeFilter : CustomTypeFilters)
503   Объявляет — bool bPassesExternalFilters = true;
506   Если (OnFilterEntityType.IsBound())
508     Записывает в bPassesExternalFilters значение OnFilterEntityType.Execute(CustomTypeFilter->GetEntityType())
511   Если (bPassesExternalFilters)
514     Объявляет — TArray<TSharedPtr<FFilterCategory>> Categories = CustomTypeFilter->GetCategories();
516     Перебор — for (const TSharedPtr<FFilterCategory>& Category : Categories)
519       Если (FCategoryMenu* CategoryMenu = CategoryToMenuMap.Find(Category))
521         Вызывает CategoryMenu->EntityTypes.Add(CustomTypeFilter)
524       Иначе
526         Объявляет — const FName ExtensionPoint = NAME_None;
527         Объявляет — const FText SectionHeading = FText::Format(LOCTEXT("WildcardFilterHeadingHeadingTooltip", "{0} Filters"), Category->Title);
529         Объявляет — FCategoryMenu NewCategoryMenu(ExtensionPoint, SectionHeading);
530         Вызывает NewCategoryMenu.EntityTypes.Add(CustomTypeFilter)
532         Вызывает CategoryToMenuMap.Add(Category, NewCategoryMenu)
539 Цикл — for (auto MenuIt = CategoryToMenuMap.CreateIterator(); MenuIt; ++MenuIt)
541   Если (MenuIt.Value().EntityTypes.Num() == 0)
543     Вызывает CategoryToMenuMap.Remove(MenuIt.Key())
548 Если (TSharedPtr<FFilterCategory>* PrimaryCategory = TypeFilterCategories.Find(EEntityTypeCategories::Primary))
550   Если (*PrimaryCategory == MenuExpansion)
552     Если (FCategoryMenu* PrimaryMenu = CategoryToMenuMap.Find(MenuExpansion))
554       Записывает в PrimaryMenu->SectionExtensionHook значение "FilterBarFilterPrimaryEntity"
561 Объявляет — FToolMenuSection& Section = Menu->AddSection("FilterBarResetFilters");
562 Вызывает Section.AddMenuEntry( "ResetFilters", LOCTEXT("FilterListResetFilters", "Reset Filters"), LOCTEXT("FilterListResetToolTip", "Resets current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault"), FUIAction( FExecuteAction::CreateSP(this, &SRCFilterBar<FilterType>::OnResetFilters), FCanExecuteAction::CreateLambda([this]() { return HasAnyFilters(); })) )
572 Вызывает this->OnExtendAddFilterMenu.ExecuteIfBound(Menu)
576 Если (MenuExpansion)
579   Объявляет — FCategoryMenu* ExpandedCategory = CategoryToMenuMap.Find(MenuExpansion);
580   Если (ExpandedCategory)
582     Объявляет — FToolMenuSection& Section = Menu->AddSection(ExpandedCategory->SectionExtensionHook, LOCTEXT("QuickFiltersLabel", "Quick Filters"));
585     Если (MenuExpansion == TypeFilterCategories.FindChecked(EEntityTypeCategories::Primary))
587       Вызывает Section.AddMenuEntry( NAME_None, MenuExpansion->Title, MenuExpansion->Tooltip, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Kismet.VariableList.TypeIcon"), FUIAction( FExecuteAction::CreateSP(this, &SRCFilterBar<FilterType>::FilterByTypeCategoryClicked, MenuExpansion, ExpandedCategory->EntityTypes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SRCFilterBar<FilterType>::IsEntityTypeCategoryChecked, MenuExpansion, ExpandedCategory->EntityTypes)), EUserInterfaceActionType::ToggleButton )
601     Вызывает SRCFilterBar<FilterType>::CreateFiltersMenuCategory(Section, ExpandedCategory->EntityTypes)
604     Вызывает CategoryToMenuMap.Remove(MenuExpansion)
608 Объявляет — TSharedPtr<FFilterCategory>* PrimaryCategory = TypeFilterCategories.Find(EEntityTypeCategories::Primary);
611 Объявляет — bool bInFullMenuMode = !MenuExpansion || (PrimaryCategory && MenuExpansion == *PrimaryCategory);
614 Если (bInFullMenuMode)
616   Объявляет — FToolMenuSection& Section = Menu->AddSection("TypeFilterBarFilterAdvancedEntity", LOCTEXT("AdvancedTypesMenuHeading", "Advanced Filters"));
619   Вызывает CategoryToMenuMap.KeySort([](const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B) { return A->Title.CompareTo(B->Title) < 0; })
624   Перебор — for (const TPair<TSharedPtr<FFilterCategory>, FCategoryMenu>& CategoryMenuPair : CategoryToMenuMap)
626     Вызывает Section.AddSubMenu( NAME_None, CategoryMenuPair.Key->Title, CategoryMenuPair.Key->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SRCFilterBar<FilterType>::CreateFiltersMenuCategory, CategoryMenuPair.Value.EntityTypes), FUIAction( FExecuteAction::CreateSP(this, &SRCFilterBar<FilterType>::FilterByTypeCategoryClicked, CategoryMenuPair.Key, CategoryMenuPair.Value.EntityTypes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SRCFilterBar<FilterType>::IsEntityTypeCategoryChecked, CategoryMenuPair.Key, CategoryMenuPair.Value.EntityTypes)), EUserInterfaceActionType::ToggleButton )
641 Вызывает this->PopulateCustomFilters(Menu)
```

<a id="sym-896881"></a>

## SRCFilterBar::PopulateAddFilterMenu::FCategoryMenu::FCategoryMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 491 · function

```
SRCFilterBar::PopulateAddFilterMenu::FCategoryMenu::FCategoryMenu(const FName & InSectionExtensionHook,const FText & InSectionHeading)
```

AST · строки 491–494

```
492 Инициализирует — : SectionExtensionHook(InSectionExtensionHook) , SectionHeading(InSectionHeading)
494 Пустое тело функции.
```

<a id="sym-896882"></a>

## SRCFilterBar::PopulateAddFilterMenu::__anondf8bad810302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 569 · function

```
SRCFilterBar::PopulateAddFilterMenu::__anondf8bad810302()
```

Лямбда AST · строки 569–569

```
569 Захват лямбды — [this]
569 Возвращает HasAnyFilters()
```

<a id="sym-896883"></a>

## SRCFilterBar::PopulateAddFilterMenu::__anondf8bad810402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 619 · function

```
SRCFilterBar::PopulateAddFilterMenu::__anondf8bad810402(const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B)
```

Лямбда AST · строки 619–621

```
619 Захват лямбды — []
620 Возвращает A->Title.CompareTo(B->Title) < 0
```

<a id="sym-896884"></a>

## SRCFilterBar::FilterByTypeClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 647 · function

```
void SRCFilterBar::FilterByTypeClicked(TSharedPtr<FCustomTypeFilterData> CustomTypeFilterData)
```

AST · строки 647–661

```
649 Если (CustomTypeFilterData.IsValid())
651   Если (IsEntityTypeInUse(CustomTypeFilterData))
653     Вызывает RemoveEntityFilter(CustomTypeFilterData)
655   Иначе
657     Объявляет — TSharedRef<FEntityFilter> NewFilter = AddEntityFilter(CustomTypeFilterData);
658     Вызывает NewFilter->SetEnabled(true)
```

<a id="sym-896885"></a>

## SRCFilterBar::IsEntityTypeInUse

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 664 · function

```
bool SRCFilterBar::IsEntityTypeInUse(TSharedPtr<FCustomTypeFilterData> EntityType) const
```

AST · строки 664–675

```
666 Перебор — for (const TSharedPtr<FEntityFilter> EntityFilter : this->EntityFilters)
668   Если (EntityFilter.IsValid() && EntityFilter->GetCustomTypeFilterData() == EntityType)
670     Возвращает true
674 Возвращает false
```

<a id="sym-896886"></a>

## SRCFilterBar::FilterByTypeCategoryClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 678 · function

```
void SRCFilterBar::FilterByTypeCategoryClicked(TSharedPtr<FFilterCategory> TypeCategory,TArray<TSharedPtr<FCustomTypeFilterData>> EntityTypes)
```

AST · строки 678–702

```
680 Объявляет — bool bFullCategoryInUse = IsEntityTypeCategoryInUse(TypeCategory, EntityTypes);
681 Объявляет — bool ExecuteOnFilterChanged = false;
683 Перебор — for (const TSharedPtr<FCustomTypeFilterData>& CustomEntityType : EntityTypes)
685   Если (bFullCategoryInUse)
687     Вызывает RemoveEntityFilter(CustomEntityType)
688     Записывает в ExecuteOnFilterChanged значение true
690   Иначе
690     Если (!IsEntityTypeInUse(CustomEntityType))
692       Объявляет — TSharedRef<FEntityFilter> NewFilter = AddEntityFilter(CustomEntityType);
693       Вызывает NewFilter->SetEnabled(true, false)
694       Записывает в ExecuteOnFilterChanged значение true
698 Если (ExecuteOnFilterChanged)
700   Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-896887"></a>

## SRCFilterBar::IsEntityTypeCategoryChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 705 · function

```
ECheckBoxState SRCFilterBar::IsEntityTypeCategoryChecked(TSharedPtr<FFilterCategory> TypeCategory,TArray<TSharedPtr<FCustomTypeFilterData>> EntityTypes) const
```

AST · строки 705–736

```
707 Объявляет — bool bIsAnyActionInUse = false;
708 Объявляет — bool bIsAnyActionNotInUse = false;
710 Перебор — for (const TSharedPtr<FCustomTypeFilterData>& CustomEntityTypeFilter : EntityTypes)
712   Если (IsEntityTypeInUse(CustomEntityTypeFilter))
714     Записывает в bIsAnyActionInUse значение true
716   Иначе
718     Записывает в bIsAnyActionNotInUse значение true
721   Если (bIsAnyActionInUse && bIsAnyActionNotInUse)
723     Возвращает ECheckBoxState::Undetermined
728 Если (bIsAnyActionInUse)
730   Возвращает ECheckBoxState::Checked
732 Иначе
734   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-896888"></a>

## SRCFilterBar::IsEntityTypeCategoryInUse

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 739 · function

```
bool SRCFilterBar::IsEntityTypeCategoryInUse(TSharedPtr<FFilterCategory> TypeCategory,TArray<TSharedPtr<FCustomTypeFilterData>> EntityTypes) const
```

AST · строки 739–750

```
741 Объявляет — ECheckBoxState AssetTypeCategoryCheckState = IsEntityTypeCategoryChecked(TypeCategory, EntityTypes);
743 Если (AssetTypeCategoryCheckState == ECheckBoxState::Unchecked)
745   Возвращает false
749 Возвращает true
```

<a id="sym-896889"></a>

## SRCFilterBar::PopulateFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 755 · function

```
void SRCFilterBar::PopulateFilterData(EEntityTypeCategories::Type InEntityTypeCategory,FFieldClass * InEntityType,FText InFilterDisplayName,const FName & InCustomTypeName=NAME_None)
```

AST · строки 755–759

```
757 Объявляет — TSharedRef<FCustomTypeFilterData> CustomTypeFilterData = MakeShared<FCustomTypeFilterData>(InEntityTypeCategory, InEntityType, InFilterDisplayName, InCustomTypeName);
758 Вызывает CustomTypeFilters.Add(CustomTypeFilterData)
```

<a id="sym-896890"></a>

## SRCFilterBar::PopulateFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCFilterBar.h, строка 762 · function

```
void SRCFilterBar::PopulateFilterData(TWeakPtr<IAssetTypeActions> InAssetTypeAction)
```

AST · строки 762–766

```
764 Объявляет — TSharedRef<FCustomTypeFilterData> CustomTypeFilterData = MakeShared<FCustomTypeFilterData>(InAssetTypeAction);
765 Вызывает CustomTypeFilters.Add(CustomTypeFilterData)
```

<a id="sym-896891"></a>

## SRCPanelFilter::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCPanelFilter::Construct(const FArguments & InArgs)
```

AST · строки 13–24

```
15 Записывает в this->OnFilterChanged значение InArgs._OnFilterChanged
17 Объявляет — SRCFilterBar<FEntityFilterType>::FArguments Args;
20 Записывает в Args._UseDefaultEntityFilters значение true
21 Записывает в Args._OnFilterChanged значение this->OnFilterChanged
23 Вызывает SRCFilterBar<FEntityFilterType>::Construct(Args)
```

<a id="sym-896892"></a>

## SRCPanelFilter::SaveSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.cpp, строка 28 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCPanelFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 28–60

```
31 Объявляет — FString ActiveTypeFilterString;
34 Объявляет — FString EnabledTypeFilterString;
36 Перебор — for (const TSharedRef<FEntityFilter>& Filter : this->EntityFilters)
38   Объявляет — const FString FilterName = Filter->GetFilterName();
40   Если (ActiveTypeFilterString.Len() > 0)
42     Обновляет ActiveTypeFilterString операцией += с TEXT(",")
45   Обновляет ActiveTypeFilterString операцией += с FilterName
47   Если (Filter->IsEnabled())
49     Если (EnabledTypeFilterString.Len() > 0)
51       Обновляет EnabledTypeFilterString операцией += с TEXT(",")
54     Обновляет EnabledTypeFilterString операцией += с FilterName
58 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".ActiveTypeFilters")), *ActiveTypeFilterString, IniFilename)
59 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".EnabledTypeFilters")), *EnabledTypeFilterString, IniFilename)
```

<a id="sym-896893"></a>

## SRCPanelFilter::LoadSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.cpp, строка 62 · function

```
void SRCPanelFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 62–100

```
65 Объявляет — FString ActiveTypeFilterString;
68 Объявляет — FString EnabledTypeFilterString;
70 Вызывает GConfig->GetString(*IniSection, *(SettingsString + TEXT(".ActiveTypeFilters")), ActiveTypeFilterString, IniFilename)
71 Вызывает GConfig->GetString(*IniSection, *(SettingsString + TEXT(".EnabledTypeFilters")), EnabledTypeFilterString, IniFilename)
74 Объявляет — TArray<FString> TypeFilterNames;
75 Объявляет — TArray<FString> EnabledTypeFilterNames;
76 Объявляет — constexpr bool bCullEmpty = true;
77 Вызывает ActiveTypeFilterString.ParseIntoArray(TypeFilterNames, TEXT(","), bCullEmpty)
78 Вызывает EnabledTypeFilterString.ParseIntoArray(EnabledTypeFilterNames, TEXT(","), bCullEmpty)
80 Перебор — for (const TSharedRef<FCustomTypeFilterData>& CustomTypeFilter : CustomTypeFilters)
82   Если (!this->IsEntityTypeInUse(CustomTypeFilter))
84     Объявляет — const FString FilterName = CustomTypeFilter->GetFilterName();
86     Если (TypeFilterNames.Contains(FilterName))
88       Объявляет — TSharedRef<FEntityFilter> NewFilter = AddEntityFilter(CustomTypeFilter);
90       Если (EnabledTypeFilterNames.Contains(FilterName))
93         Вызывает NewFilter->SetEnabled(true, false)
99 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-896894"></a>

## SRCPanelFilter::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.h, строка 22 · function

```
SRCPanelFilter::SLATE_BEGIN_ARGS(SRCPanelFilter)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-896895"></a>

## SRCPanelFilter::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.h, строка 26 · prototype

```
SRCPanelFilter::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate for when filters have changed
```

<a id="sym-896896"></a>

## SRCPanelFilter::SaveSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.h, строка 34 · prototype

```
void SRCPanelFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-896897"></a>

## SRCPanelFilter::LoadSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Filters/SRCPanelFilter.h, строка 37 · prototype

```
void SRCPanelFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-0897.md#sym-896893)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-896898"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 18 · function

```
SLATE_IMPLEMENT_WIDGET(SRCDockPanel)
```

Границы Ctags · строки 18–22

```
21 Пустое тело функции.
```

<a id="sym-896899"></a>

## GetPanelStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 24 · function

```
const FRCPanelStyle * GetPanelStyle()
```

AST · строки 24–27

```
26 Возвращает &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
```

<a id="sym-896900"></a>

## SRCDockPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 29 · function

```
void SRCDockPanel::Construct(const FArguments & InArgs)
```

AST · строки 29–48

```
31 Записывает в RCPanelStyle значение GetPanelStyle()
33 Записывает в bIsFooterEnabled значение false
34 Записывает в bIsHeaderEnabled значение false
36 Записывает в Clipping значение EWidgetClipping::ClipToBounds
38 Объявляет — SBorder::FArguments SuperArgs = SBorder::FArguments();
40 Вызывает SuperArgs.BorderImage(&RCPanelStyle->ContentAreaBrush)
41 Вызывает SuperArgs.Padding(RCPanelStyle->PanelPadding)
43 Вызывает SBorder::Construct(SuperArgs [ InArgs._Content.Widget ] )
```

<a id="sym-896901"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 50 · function

```
SLATE_IMPLEMENT_WIDGET(SRCMajorPanel)
```

Границы Ctags · строки 50–54

```
53 Пустое тело функции.
```

<a id="sym-896902"></a>

## SRCMajorPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCMajorPanel::Construct(const SRCMajorPanel::FArguments & InArgs)
```

AST · строки 58–144

```
60 Записывает в RCPanelStyle значение GetPanelStyle()
61 Объявляет — const float SplitterHandleSize = RCPanelStyle->SplitterHandleSize;
63 Вызывает SRCDockPanel::Construct(SRCDockPanel::FArguments() [ SAssignNew(ContentPanel, SSplitter) .Orientation(InArgs._Orientation) // Content Panel + SSplitter::Slot() .Value(1.f) [ SAssignNew(Children, SSplitter) .Orientation(InArgs._ChildOrientation) .HitDetectionSplitterHandleSize(SplitterHandleSize) .PhysicalSplitterHandleSize(SplitterHandleSize) .OnSplitterFinishedResizing_Lambda([this]() { OnSplitterFinishedResizing().ExecuteIfBound(); }) ] ] )
84 Записывает в bIsFooterEnabled значение InArgs._EnableFooter
85 Записывает в bIsHeaderEnabled значение InArgs._EnableHeader
88 Если (bIsHeaderEnabled.Get() && ContentPanel.IsValid())
91   Операция — ContentPanel->AddSlot(0) .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 4.f) [ SNew(STextBlock) .TextStyle(&RCPanelStyle->HeaderTextStyle) .Text(InArgs._HeaderLabel) ] ]
108 Если (bIsFooterEnabled.Get() && ContentPanel.IsValid())
111   Операция — ContentPanel->AddSlot(bIsHeaderEnabled.Get() ? 2 : 1) .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ SNew(SHorizontalBox) // Left Toolbar +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 4.f, 2.f, 4.f) [ SAssignNew(LeftToolbar, SHorizontalBox) ] // Spacer. +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SSpacer) ] // Right Toolbar +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 4.f, 4.f, 4.f) .VAlign(VAlign_Center) [ SAssignNew(RightToolbar, SHorizontalBox) ] ]
```

<a id="sym-896903"></a>

## SRCMajorPanel::Construct::__anon251c1bfc0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 77 · function

```
SRCMajorPanel::Construct::__anon251c1bfc0102()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Вызывает OnSplitterFinishedResizing().ExecuteIfBound()
```

<a id="sym-896904"></a>

## SRCMajorPanel::AddPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 148 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 SRCMajorPanel::AddPanel(TSharedRef<SWidget> InContent,const TAttribute<float> InDesiredSize,const bool bResizable)
```

AST · строки 148–167

```
150 Объявляет — const SSplitter::ESizeRule SizeRule = InDesiredSize.Get() == 0.f ? SSplitter::ESizeRule::SizeToContent : SSplitter::ESizeRule::FractionOfParent;
152 Если (Children.IsValid())
154   Операция — Children->AddSlot() .SizeRule(SizeRule) .Value(InDesiredSize) .Resizable(bResizable) [ InContent ]
162   Объявляет — const int32 SlotsCount = Children->GetChildren()->Num();
163   Возвращает SlotsCount - 1
166 Возвращает -1
```

<a id="sym-896905"></a>

## SRCMajorPanel::GetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 169 · function

```
const TSharedRef<SWidget> & SRCMajorPanel::GetContent() const
```

Возвращает результат ChildSlot.GetWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–172

```
171 Возвращает ChildSlot.GetWidget()
```

<a id="sym-896906"></a>

## SRCMajorPanel::ClearContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 174 · function

```
void SRCMajorPanel::ClearContent()
```

Передаёт управление ChildSlot.DetachWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает ChildSlot.DetachWidget()
```

<a id="sym-896907"></a>

## SRCMajorPanel::AddFooterToolItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 179 · function

```
void SRCMajorPanel::AddFooterToolItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

AST · строки 179–210

```
181 Выбор ветви — switch (InToolbar)
183   Ветка Left
184     Если (LeftToolbar.IsValid() && bIsFooterEnabled.Get())
186       Операция — LeftToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
194     Выходит из ближайшего цикла или switch — break;
195   Ветка Right
196     Если (RightToolbar.IsValid() && bIsFooterEnabled.Get())
198       Операция — RightToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
206     Выходит из ближайшего цикла или switch — break;
207   Ветка default
208     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-896908"></a>

## SRCMajorPanel::GetSplitterSlotAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 212 · function

```
SSplitter::FSlot & SRCMajorPanel::GetSplitterSlotAt(const int32 InIndex) const
```

Возвращает результат Children->SlotAt с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–215

```
214 Возвращает Children->SlotAt(InIndex)
```

<a id="sym-896909"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 217 · function

```
SLATE_IMPLEMENT_WIDGET(SRCMinorPanel)
```

Границы Ctags · строки 217–221

```
220 Пустое тело функции.
```

<a id="sym-896910"></a>

## SRCMinorPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 225 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCMinorPanel::Construct(const SRCMinorPanel::FArguments & InArgs)
```

AST · строки 225–333

```
227 Вызывает SRCDockPanel::Construct(SRCDockPanel::FArguments() [ SAssignNew(ContentPanel, SSplitter) .Orientation(InArgs._Orientation) // Content Panel + SSplitter::Slot() .Value(1.f) [ InArgs._Content.Widget ] ] )
241 Записывает в bIsFooterEnabled значение InArgs._EnableFooter
242 Записывает в bIsHeaderEnabled значение InArgs._EnableHeader
245 Если (bIsHeaderEnabled.Get() && ContentPanel.IsValid())
247   Записывает в ContentIndex значение 1
250   Операция — ContentPanel->AddSlot(0) .SizeRule(SSplitter::SizeToContent) .Resizable(false) [ SNew(SHorizontalBox) // Left Toolbar +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 2.f, 0.f) [ SAssignNew(LeftHeaderToolbar, SHorizontalBox) ] // Header Label. +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(STextBlock) .TextStyle(&RCPanelStyle->HeaderTextStyle) .Text(InArgs._HeaderLabel) ] // Center Toolbar +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 5.f, 0.f) [ SAssignNew(CenterHeaderToolbar, SHorizontalBox) ] // Right Toolbar +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) [ SAssignNew(RightHeaderToolbar, SHorizontalBox) ] ]
297 Если (bIsFooterEnabled.Get() && ContentPanel.IsValid())
300   Операция — ContentPanel->AddSlot(bIsHeaderEnabled.Get() ? 2 : 1) .SizeRule(SSplitter::SizeToContent) .Resizable(false) [ SNew(SHorizontalBox) // Left Toolbar +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 4.f, 2.f, 4.f) [ SAssignNew(LeftFooterToolbar, SHorizontalBox) ] // Spacer. +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SSpacer) ] // Right Toolbar +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 4.f, 4.f, 4.f) .VAlign(VAlign_Center) [ SAssignNew(RightFooterToolbar, SHorizontalBox) ] ]
```

<a id="sym-896911"></a>

## SRCMinorPanel::SetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 337 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCMinorPanel::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 337–350

```
339 Если (ContentPanel.IsValid())
341   Если (const FChildren* Children = ContentPanel->GetChildren())
343     Если (ContentIndex >= 0 && Children->NumSlot() > ContentIndex)
345       Объявляет — SSplitter::FSlot& Content = ContentPanel->SlotAt(ContentIndex);
346       Операция — Content[InContent]
```

<a id="sym-896912"></a>

## SRCMinorPanel::GetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 352 · function

```
const TSharedRef<SWidget> & SRCMinorPanel::GetContent() const
```

Возвращает результат ChildSlot.GetWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 352–355

```
354 Возвращает ChildSlot.GetWidget()
```

<a id="sym-896913"></a>

## SRCMinorPanel::ClearContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 357 · function

```
void SRCMinorPanel::ClearContent()
```

Передаёт управление ChildSlot.DetachWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает ChildSlot.DetachWidget()
```

<a id="sym-896914"></a>

## SRCMinorPanel::AddFooterToolbarItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 362 · function

```
void SRCMinorPanel::AddFooterToolbarItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

AST · строки 362–393

```
364 Выбор ветви — switch (InToolbar)
366   Ветка Left
367     Если (LeftFooterToolbar.IsValid() && bIsFooterEnabled.Get())
369       Операция — LeftFooterToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
377     Выходит из ближайшего цикла или switch — break;
378   Ветка Right
379     Если (RightFooterToolbar.IsValid() && bIsFooterEnabled.Get())
381       Операция — RightFooterToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
389     Выходит из ближайшего цикла или switch — break;
390   Ветка default
391     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-896915"></a>

## SRCMinorPanel::AddHeaderToolbarItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 395 · function

```
void SRCMinorPanel::AddHeaderToolbarItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

AST · строки 395–438

```
397 Выбор ветви — switch (InToolbar)
399   Ветка Left
400     Если (LeftHeaderToolbar.IsValid() && bIsHeaderEnabled.Get())
402       Операция — LeftHeaderToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
410     Выходит из ближайшего цикла или switch — break;
411   Ветка Right
412     Если (RightHeaderToolbar.IsValid() && bIsHeaderEnabled.Get())
414       Операция — RightHeaderToolbar->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ InWidget ]
422     Выходит из ближайшего цикла или switch — break;
423   Ветка Center
424     Если (CenterHeaderToolbar.IsValid() && bIsHeaderEnabled.Get())
426       Операция — CenterHeaderToolbar->AddSlot() .FillWidth(1.0f) .Padding(5.f, 0.f) .VAlign(VAlign_Center) [ InWidget ]
434     Выходит из ближайшего цикла или switch — break;
435   Ветка default
436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-896916"></a>

## SRCMinorPanel::ClearHeaderToolbarItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.cpp, строка 440 · function

```
void SRCMinorPanel::ClearHeaderToolbarItems() const
```

AST · строки 440–459

```
443 Если (LeftHeaderToolbar.IsValid())
445   Вызывает LeftHeaderToolbar->ClearChildren()
449 Если (CenterHeaderToolbar.IsValid())
451   Вызывает CenterHeaderToolbar->ClearChildren()
455 Если (RightHeaderToolbar.IsValid())
457   Вызывает RightHeaderToolbar->ClearChildren()
```

<a id="sym-896917"></a>

## SRCDockPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 34 · function

```
SRCDockPanel::SLATE_BEGIN_ARGS(SRCDockPanel)
```

AST · строки 34–36

```
35 Инициализирует — : _Content()
36 Пустое тело функции.
```

<a id="sym-896918"></a>

## SRCDockPanel::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 38 · prototype

```
SRCDockPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-896919"></a>

## SRCMajorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 69 · function

```
SRCMajorPanel::SLATE_BEGIN_ARGS(SRCMajorPanel)
```

AST · строки 69–75

```
70 Инициализирует — : _EnableFooter(false) , _EnableHeader(true) , _HeaderLabel(FText::GetEmpty()) , _Orientation(Orient_Vertical) , _ChildOrientation(Orient_Horizontal)
75 Пустое тело функции.
```

<a id="sym-896920"></a>

## SRCMajorPanel::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 77 · prototype

```
SRCMajorPanel::SLATE_ARGUMENT(bool,EnableFooter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-896921"></a>

## SRCMajorPanel::AddPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 100 · prototype

```
int32 SRCMajorPanel::AddPanel(TSharedRef<SWidget> InPanel,const TAttribute<float> InDesiredSize,const bool bResizable=true)
```

Комментарий исходника

```
Adds the given panel to the children.

@param InPanel The panel widget.
@param InDesiredSize The desired size for the Panel widget
@param bResizable Can the slot be resize by the user
@return the index of the newly added slot. Slot can be accessed using this index by calling SRCMajorPanel::GetSplitterSlotAt(Index)
```

<a id="sym-896922"></a>

## SRCMajorPanel::GetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 107 · prototype

```
const TSharedRef<SWidget> & SRCMajorPanel::GetContent() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896905)

Комментарий исходника

```
Gets the content of this panel

@return The widget used as content for the panel
```

<a id="sym-896923"></a>

## SRCMajorPanel::ClearContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 110 · prototype

```
void SRCMajorPanel::ClearContent()
```

[Разбор связанной реализации](symbols-0897.md#sym-896906)

Комментарий исходника

```
Clears out the content for the panel
```

<a id="sym-896924"></a>

## SRCMajorPanel::AddFooterToolItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 113 · prototype

```
void SRCMajorPanel::AddFooterToolItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0897.md#sym-896907)

Комментарий исходника

```
Adds widgets to the specified footer toolbar (Left or Right).
```

<a id="sym-896925"></a>

## SRCMajorPanel::OnSplitterFinishedResizing

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 116 · function

```
FSimpleDelegate & SRCMajorPanel::OnSplitterFinishedResizing()
```

Границы Ctags · строки 116–116

```
116 Возвращает OnSplitterFinishedResizingDelegate
```

<a id="sym-896926"></a>

## SRCMajorPanel::GetSplitterSlotAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 119 · prototype

```
SSplitter::FSlot & SRCMajorPanel::GetSplitterSlotAt(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0897.md#sym-896908)

Комментарий исходника

```
Returns the slot at the specified index
```

<a id="sym-896927"></a>

## SRCMinorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 148 · function

```
SRCMinorPanel::SLATE_BEGIN_ARGS(SRCMinorPanel)
```

AST · строки 148–154

```
149 Инициализирует — : _Content() , _EnableFooter(false) , _EnableHeader(true) , _HeaderLabel(FText::GetEmpty()) , _Orientation(Orient_Vertical)
154 Пустое тело функции.
```

<a id="sym-896928"></a>

## SRCMinorPanel::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 155 · prototype

```
SRCMinorPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-896929"></a>

## SRCMinorPanel::SetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 175 · prototype

```
void SRCMinorPanel::SetContent(TSharedRef<SWidget> InContent)
```

Комментарий исходника

```
Sets the content for this panel

@param	InContent	The widget to use as content for the panel
```

<a id="sym-896930"></a>

## SRCMinorPanel::GetContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 182 · prototype

```
const TSharedRef<SWidget> & SRCMinorPanel::GetContent() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896912)

Комментарий исходника

```
Gets the content for this panel

@return The widget used as content for the panel
```

<a id="sym-896931"></a>

## SRCMinorPanel::ClearContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 185 · prototype

```
void SRCMinorPanel::ClearContent()
```

[Разбор связанной реализации](symbols-0897.md#sym-896913)

Комментарий исходника

```
Clears out the content for the panel
```

<a id="sym-896932"></a>

## SRCMinorPanel::AddFooterToolbarItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 188 · prototype

```
void SRCMinorPanel::AddFooterToolbarItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0897.md#sym-896914)

Комментарий исходника

```
Adds widgets to the specified footer toolbar (Left or Right).
```

<a id="sym-896933"></a>

## SRCMinorPanel::AddHeaderToolbarItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 191 · prototype

```
void SRCMinorPanel::AddHeaderToolbarItem(EToolbar InToolbar,TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0897.md#sym-896915)

Комментарий исходника

```
Adds widgets to the specified header toolbar (Left or Right).
```

<a id="sym-896934"></a>

## SRCMinorPanel::ClearHeaderToolbarItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Panels/SRCDockPanel.h, строка 194 · prototype

```
void SRCMinorPanel::ClearHeaderToolbarItems() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896916)

Комментарий исходника

```
Clear toolbar items
```

<a id="sym-896935"></a>

## WidgetRegistryUtils::FindPropertyHandleRecursive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 15 · function

```
bool WidgetRegistryUtils::FindPropertyHandleRecursive(const TSharedPtr<IPropertyHandle> & PropertyHandle,const FString & PropertyNameOrPath,ERCFindNodeMethod FindMethod)
```

AST · строки 15–47

```
17 Если (PropertyHandle && PropertyHandle->IsValidHandle())
19   Объявляет — uint32 ChildrenCount = 0;
20   Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
21   Цикл — for (uint32 Index = 0; Index < ChildrenCount; ++Index)
23     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
24     Если (FindPropertyHandleRecursive(ChildHandle, PropertyNameOrPath, FindMethod))
26       Возвращает true
30   Если (PropertyHandle->GetProperty())
32     Если (FindMethod == ERCFindNodeMethod::Path)
34       Если (PropertyHandle->GeneratePathToProperty() == PropertyNameOrPath)
36         Возвращает true
39     Иначе
39       Если (PropertyHandle->GetProperty()->GetName() == PropertyNameOrPath)
41         Возвращает true
46 Возвращает false
```

<a id="sym-896936"></a>

## WidgetRegistryUtils::FindTreeNodeRecursive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 49 · function

```
TSharedPtr<IDetailTreeNode> WidgetRegistryUtils::FindTreeNodeRecursive(const TSharedRef<IDetailTreeNode> & RootNode,const FString & PropertyNameOrPath,ERCFindNodeMethod FindMethod)
```

AST · строки 49–69

```
51 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
52 Вызывает RootNode->GetChildren(Children)
53 Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
55   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(Child, PropertyNameOrPath, FindMethod);
56   Если (FoundNode.IsValid())
58     Возвращает FoundNode
62 Объявляет — TSharedPtr<IPropertyHandle> Handle = RootNode->CreatePropertyHandle();
63 Если (FindPropertyHandleRecursive(Handle, PropertyNameOrPath, FindMethod))
65   Возвращает RootNode
68 Возвращает nullptr
```

<a id="sym-896937"></a>

## WidgetRegistryUtils::FindNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 72 · function

```
TSharedPtr<IDetailTreeNode> WidgetRegistryUtils::FindNode(const TArray<TSharedRef<IDetailTreeNode>> & RootNodes,const FString & QualifiedPropertyName,ERCFindNodeMethod FindMethod)
```

AST · строки 72–86

```
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCPanelWidgetRegistry::FindNode)
76 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : RootNodes)
78   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(CategoryNode, QualifiedPropertyName, FindMethod);
79   Если (FoundNode.IsValid())
81     Возвращает FoundNode
85 Возвращает nullptr
```

<a id="sym-896938"></a>

## FRCPanelWidgetRegistry::FRCPanelWidgetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 89 · function

```
FRCPanelWidgetRegistry::FRCPanelWidgetRegistry()
```

AST · строки 89–95

```
91 Объявляет — FRCTreeNodeFinderHandler NewHandler;
92 Записывает в NewHandler.IsExceptionFunc значение [this](UObject* InObject, const FString& InField, ERCFindNodeMethod InFindMethod) { return IsNDisplayObject(InObject, InField, InFindMethod); }
93 Записывает в NewHandler.FinderFunction значение [this](UObject* InObject, const FString& InField, ERCFindNodeMethod InFindMethod) { return FindNDisplayTreeNode(InObject, InField, InFindMethod); }
94 Вызывает SpecialTreeNodeHandlers.Add(MoveTemp(NewHandler))
```

<a id="sym-896939"></a>

## FRCPanelWidgetRegistry::FRCPanelWidgetRegistry::__anon02e0ea530102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 92 · function

```
FRCPanelWidgetRegistry::FRCPanelWidgetRegistry::__anon02e0ea530102(UObject* InObject, const FString& InField, ERCFindNodeMethod InFindMethod)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает IsNDisplayObject(InObject, InField, InFindMethod)
```

<a id="sym-896940"></a>

## FRCPanelWidgetRegistry::FRCPanelWidgetRegistry::__anon02e0ea530202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 93 · function

```
FRCPanelWidgetRegistry::FRCPanelWidgetRegistry::__anon02e0ea530202(UObject* InObject, const FString& InField, ERCFindNodeMethod InFindMethod)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает FindNDisplayTreeNode(InObject, InField, InFindMethod)
```

<a id="sym-896941"></a>

## FRCPanelWidgetRegistry::~FRCPanelWidgetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 97 · function

```
FRCPanelWidgetRegistry::~FRCPanelWidgetRegistry()
```

AST · строки 97–108

```
99 Перебор — for (const TPair <TWeakObjectPtr<UObject>, TSharedPtr<IPropertyRowGenerator>>& Pair : ObjectToRowGenerator)
101   Если (Pair.Value)
103     Вызывает Pair.Value->OnRowsRefreshed().Clear()
107 Вызывает ObjectToRowGenerator.Reset()
```

<a id="sym-896942"></a>

## FRCPanelWidgetRegistry::GetObjectTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 110 · function

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::GetObjectTreeNode(UObject * InObject,const FString & InField,ERCFindNodeMethod InFindMethod)
```

AST · строки 110–163

```
112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCPanelWidgetRegistry::GetObjectTreeNode)
114 Объявляет — const TPair<TWeakObjectPtr<UObject>, FString> CacheKey{InObject, InField};
115 Если (TWeakPtr<IDetailTreeNode>* Node = TreeNodeCache.Find(CacheKey))
117   Если (Node->IsValid() && Node->Pin()->CreatePropertyHandle() && Node->Pin()->CreatePropertyHandle()->GetNumOuterObjects() != 0)
119     Если (TSharedPtr<IPropertyRowGenerator>* FoundGenerator = ObjectToRowGenerator.Find({ InObject }))
123       Вызывает FoundGenerator->Get()->OnRowsRefreshed().Broadcast()
126     Возвращает Node->Pin()
128   Иначе
130     Вызывает TreeNodeCache.Remove(CacheKey)
135 Перебор — for (const FRCTreeNodeFinderHandler& Handler : SpecialTreeNodeHandlers)
137   Если (Handler.IsExceptionFunc(InObject, InField, InFindMethod))
139     Объявляет — TSharedPtr<IDetailTreeNode> Node = Handler.FinderFunction(InObject, InField, InFindMethod);
140     Вызывает TreeNodeCache.Add(CacheKey, Node)
141     Возвращает Node
145 Объявляет — TSharedPtr<IPropertyRowGenerator> Generator;
146 Объявляет — TWeakObjectPtr<UObject> WeakObject = InObject;
148 Если (TSharedPtr<IPropertyRowGenerator>* FoundGenerator = ObjectToRowGenerator.Find(WeakObject))
150   Записывает в Generator значение *FoundGenerator
152 Иначе
154   Записывает в Generator значение CreateGenerator(InObject)
155   Вызывает ObjectToRowGenerator.Add(WeakObject, Generator)
158 Объявляет — TSharedPtr<IDetailTreeNode> Node = WidgetRegistryUtils::FindNode(Generator->GetRootTreeNodes(), InField, InFindMethod);
160 Вызывает TreeNodeCache.Add(CacheKey, Node)
162 Возвращает Node
```

<a id="sym-896943"></a>

## FRCPanelWidgetRegistry::GetStructTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 165 · function

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::GetStructTreeNode(const TSharedPtr<FStructOnScope> & InStruct,const FString & InField,ERCFindNodeMethod InFindMethod)
```

AST · строки 165–185

```
167 Объявляет — TSharedPtr<IPropertyRowGenerator> Generator;
169 Если (TSharedPtr<IPropertyRowGenerator>* FoundGenerator = StructToRowGenerator.Find(InStruct))
171   Записывает в Generator значение *FoundGenerator
173 Иначе
176   Объявляет — FPropertyRowGeneratorArgs Args;
177   Записывает в Args.bShouldShowHiddenProperties значение true
179   Записывает в Generator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
180   Вызывает Generator->SetStructure(InStruct)
181   Вызывает StructToRowGenerator.Add(InStruct, Generator)
184 Возвращает WidgetRegistryUtils::FindNode(Generator->GetRootTreeNodes(), InField, InFindMethod)
```

<a id="sym-896944"></a>

## FRCPanelWidgetRegistry::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 187 · function

```
void FRCPanelWidgetRegistry::Refresh(UObject * InObject,bool bForceRefresh)
```

AST · строки 187–209

```
189 Если (!InObject)
191   Завершает вызов без значения
194 Если (TSharedPtr<IPropertyRowGenerator>* Generator = ObjectToRowGenerator.Find({InObject}))
196   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = (*Generator)->GetSelectedObjects();
197   Если (bForceRefresh || SelectedObjects.Num() != 1 || SelectedObjects[0] != InObject)
199     Вызывает (*Generator)->SetObjects({InObject})
202 Иначе
202   Если (IsNDisplayObject(InObject))
204     Если (TSharedPtr<IPropertyRowGenerator>* GeneratorFromParent = ObjectToRowGenerator.Find({ InObject->GetTypedOuter<AActor>() }))
206       Вызывает (*GeneratorFromParent)->SetObjects({ InObject->GetTypedOuter<AActor>() })
```

<a id="sym-896945"></a>

## FRCPanelWidgetRegistry::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 211 · function

```
void FRCPanelWidgetRegistry::Refresh(const TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 211–217

```
213 Если (TSharedPtr<IPropertyRowGenerator>* Generator = StructToRowGenerator.Find(InStruct))
215   Вызывает (*Generator)->SetStructure(InStruct)
```

<a id="sym-896946"></a>

## FRCPanelWidgetRegistry::UpdateGeneratorAndTreeCache

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 219 · function

```
void FRCPanelWidgetRegistry::UpdateGeneratorAndTreeCache(UObject * InOldObject,UObject * InNewObject,FString InPath)
```

AST · строки 219–223

```
221 Вызывает ReplaceGeneratorObject(InOldObject, InNewObject)
222 Вызывает ReplaceTreeCacheObject(InOldObject, InNewObject, InPath)
```

<a id="sym-896947"></a>

## FRCPanelWidgetRegistry::ReplaceGeneratorObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 225 · function

```
void FRCPanelWidgetRegistry::ReplaceGeneratorObject(UObject * InOldObject,UObject * InNewObject)
```

AST · строки 225–243

```
227 Если (!InOldObject || !InNewObject)
229   Завершает вызов без значения
232 Перебор — for (TPair<TWeakObjectPtr<UObject>, TSharedPtr<IPropertyRowGenerator>>& Generator : ObjectToRowGenerator)
234   Если (InOldObject && Generator.Value.IsValid() && Generator.Key != InNewObject)
236     Если (Generator.Key == InOldObject)
238       Записывает в Generator.Key значение InNewObject
239       Вызывает Generator.Value->SetObjects({InNewObject})
```

<a id="sym-896948"></a>

## FRCPanelWidgetRegistry::ReplaceTreeCacheObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 245 · function

```
void FRCPanelWidgetRegistry::ReplaceTreeCacheObject(UObject * InOldObject,UObject * InNewObject,FString InPath)
```

AST · строки 245–264

```
247 Если (!InOldObject || !InNewObject)
249   Завершает вызов без значения
252 Объявляет — const TPair<TWeakObjectPtr<UObject>, FString> OldCacheKey{InOldObject, InPath};
253 Если (TreeNodeCache.Contains(OldCacheKey))
255   Если (TSharedPtr<IPropertyRowGenerator>* Generator = ObjectToRowGenerator.Find(InNewObject))
257     Объявляет — const TPair<TWeakObjectPtr<UObject>, FString> NewCacheKey{InNewObject, InPath};
258     Вызывает TreeNodeCache.Remove(OldCacheKey)
259     Объявляет — const TSharedPtr<IDetailTreeNode> Node = WidgetRegistryUtils::FindNode((*Generator)->GetRootTreeNodes(), InPath, ERCFindNodeMethod::Path);
261     Вызывает TreeNodeCache.Add(NewCacheKey, Node)
```

<a id="sym-896949"></a>

## FRCPanelWidgetRegistry::Clear

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 266 · function

```
void FRCPanelWidgetRegistry::Clear()
```

AST · строки 266–279

```
268 Перебор — for (const TPair <TWeakObjectPtr<UObject>, TSharedPtr<IPropertyRowGenerator>>& Pair : ObjectToRowGenerator)
270   Если (Pair.Value)
272     Вызывает Pair.Value->OnRowsRefreshed().Clear()
276 Вызывает ObjectToRowGenerator.Empty()
277 Вызывает StructToRowGenerator.Empty()
278 Вызывает TreeNodeCache.Empty()
```

<a id="sym-896950"></a>

## FRCPanelWidgetRegistry::IsNDisplayObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 281 · function

```
bool FRCPanelWidgetRegistry::IsNDisplayObject(UObject * InObject,const FString & InField,ERCFindNodeMethod InFindMethod)
```

AST · строки 281–305

```
283 Если (InObject)
285   Объявляет — AActor* Actor = InObject->GetTypedOuter<AActor>();
286   Если (Actor != nullptr)
288     Объявляет — UBlueprintGeneratedClass* BlueprintClass = Cast<UBlueprintGeneratedClass>(Actor->GetClass());
289     Если (BlueprintClass && BlueprintClass->GetDefaultObject(false))
291       Объявляет — static constexpr TCHAR ConfigurationDataName[] = TEXT("DisplayClusterConfigurationData");
292       Объявляет — const FString ObjectClassName = InObject->GetClass()->GetName();
293       Если (ObjectClassName.Contains(ConfigurationDataName))
298         Возвращает true
304 Возвращает false
```

<a id="sym-896951"></a>

## FRCPanelWidgetRegistry::FindNDisplayTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 307 · function

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::FindNDisplayTreeNode(UObject * InObject,const FString & InField,ERCFindNodeMethod InFindMethod)
```

AST · строки 307–333

```
310 Объявляет — AActor* Actor = InObject->GetTypedOuter<AActor>();
311 Если (Actor == nullptr)
313   Возвращает nullptr
317 Записывает в InObject значение Actor
319 Объявляет — TSharedPtr<IPropertyRowGenerator> Generator;
320 Объявляет — TWeakObjectPtr<UObject> WeakObject = InObject;
322 Если (TSharedPtr<IPropertyRowGenerator>* FoundGenerator = ObjectToRowGenerator.Find(WeakObject))
324   Записывает в Generator значение *FoundGenerator
326 Иначе
328   Записывает в Generator значение CreateGenerator(InObject)
329   Вызывает ObjectToRowGenerator.Add(WeakObject, Generator)
332 Возвращает WidgetRegistryUtils::FindNode(Generator->GetRootTreeNodes(), InField, InFindMethod)
```

<a id="sym-896952"></a>

## FRCPanelWidgetRegistry::OnRowsRefreshed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 335 · function

```
void FRCPanelWidgetRegistry::OnRowsRefreshed(TSharedPtr<IPropertyRowGenerator> Generator)
```

AST · строки 335–348

```
337 Если (Generator)
339   Объявляет — const TArray<TWeakObjectPtr<UObject>> WeakSelectedObjects = Generator->GetSelectedObjects();
340   Объявляет — TArray<UObject*> SelectedObjects;
341   Вызывает SelectedObjects.Reserve(WeakSelectedObjects.Num())
342   Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : WeakSelectedObjects)
344     Вызывает SelectedObjects.Add(WeakObject.Get())
346   Вызывает OnObjectRefreshedDelegate.Broadcast(SelectedObjects)
```

<a id="sym-896953"></a>

## FRCPanelWidgetRegistry::CreateGenerator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 350 · function

```
TSharedPtr<IPropertyRowGenerator> FRCPanelWidgetRegistry::CreateGenerator(UObject * InObject)
```

AST · строки 350–377

```
352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCPanelWidgetRegistry::CreateGenerator)
356 Объявляет — auto ValidationLambda = ([](const FRootPropertyNodeList& PropertyNodeList) { return true; });
357 Объявляет — FPropertyRowGeneratorArgs Args;
358 Объявляет — TSharedPtr<IPropertyRowGenerator> Generator = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args);
359 Вызывает Generator->SetObjects({ InObject })
360 Вызывает Generator->SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes::CreateLambda(MoveTemp(ValidationLambda)))
362 Вызывает Generator->OnRowsRefreshed().AddLambda([WeakGenerator = TWeakPtr<IPropertyRowGenerator>(Generator), WeakThis = TWeakPtr<FRCPanelWidgetRegistry>(AsShared())] { // This was crashing on an invalid widget registry ptr, maybe because Clear() getting called and the generator being kept alive by the shared ptr // passed to the AddRaw delegate was keeping the Genrator and its invocation list alive. // This should be revisited and retested thoroughly after returning to AddRaw or AddSP and passing in a weak generator ptr. if (TSharedPtr<FRCPanelWidgetRegistry> WidgetRegistry = WeakThis.Pin()) { if (TSharedPtr<IPropertyRowGenerator> Generator = WeakGenerator.Pin()) { WidgetRegistry->OnRowsRefreshed(Generator); } } })
376 Возвращает Generator
```

<a id="sym-896954"></a>

## FRCPanelWidgetRegistry::CreateGenerator::__anon02e0ea530302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 356 · function

```
FRCPanelWidgetRegistry::CreateGenerator::__anon02e0ea530302(const FRootPropertyNodeList& PropertyNodeList)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Возвращает true
```

<a id="sym-896955"></a>

## FRCPanelWidgetRegistry::CreateGenerator::__anon02e0ea530402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.cpp, строка 363 · function

```
FRCPanelWidgetRegistry::CreateGenerator::__anon02e0ea530402
```

Лямбда AST · строки 363–374

```
362 Захват лямбды — [WeakGenerator = TWeakPtr<IPropertyRowGenerator>(Generator), WeakThis = TWeakPtr<FRCPanelWidgetRegistry>(AsShared())]
367 Если (TSharedPtr<FRCPanelWidgetRegistry> WidgetRegistry = WeakThis.Pin())
369   Если (TSharedPtr<IPropertyRowGenerator> Generator = WeakGenerator.Pin())
371     Вызывает WidgetRegistry->OnRowsRefreshed(Generator)
```

<a id="sym-896956"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnObjectsRefreshed,const TArray<UObject * > &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectsRefreshed,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-896957"></a>

## FRCPanelWidgetRegistry::FRCPanelWidgetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 34 · prototype

```
FRCPanelWidgetRegistry::FRCPanelWidgetRegistry()
```

[Разбор связанной реализации](symbols-0897.md#sym-896938)

<a id="sym-896958"></a>

## FRCPanelWidgetRegistry::~FRCPanelWidgetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 35 · prototype

```
FRCPanelWidgetRegistry::~FRCPanelWidgetRegistry()
```

[Разбор связанной реализации](symbols-0897.md#sym-896941)

<a id="sym-896959"></a>

## FRCPanelWidgetRegistry::GetObjectTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 43 · prototype

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::GetObjectTreeNode(UObject * InObject,const FString & InField,ERCFindNodeMethod InFindMethod)
```

[Разбор связанной реализации](symbols-0897.md#sym-896942)

Комментарий исходника

```
Get a detail tree node for a given object and property.
@param InObject the object used to generate the detail row.
@param InField a string specifying which field to generate a row for.
@param InFindMethod whether the field parameter is a path or a field name.
```

<a id="sym-896960"></a>

## FRCPanelWidgetRegistry::GetStructTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 51 · prototype

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::GetStructTreeNode(const TSharedPtr<FStructOnScope> & InStruct,const FString & InField,ERCFindNodeMethod InFindMethod)
```

[Разбор связанной реализации](symbols-0897.md#sym-896943)

Комментарий исходника

```
Get a detail tree node for a given struct and field.
@param InStruct the struct used to generate the detail row.
@param InField a string specifying which field to generate a row for.
@param InFindMethod whether the field parameter is a path or a field name.
```

<a id="sym-896961"></a>

## FRCPanelWidgetRegistry::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 56 · prototype

```
void FRCPanelWidgetRegistry::Refresh(UObject * InObject,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0897.md#sym-896944)

Комментарий исходника

```
Update the generator for a given object.
```

<a id="sym-896962"></a>

## FRCPanelWidgetRegistry::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 61 · prototype

```
void FRCPanelWidgetRegistry::Refresh(const TSharedPtr<FStructOnScope> & InStruct)
```

[Разбор связанной реализации](symbols-0897.md#sym-896945)

Комментарий исходника

```
Update the generator for a given struct.
```

<a id="sym-896963"></a>

## FRCPanelWidgetRegistry::UpdateGeneratorAndTreeCache

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 66 · prototype

```
void FRCPanelWidgetRegistry::UpdateGeneratorAndTreeCache(UObject * InOldObject,UObject * InNewObject,FString InPath)
```

[Разбор связанной реализации](symbols-0897.md#sym-896946)

Комментарий исходника

```
Update the InOldOObject generator and the tree cache with the InNewObject.
```

<a id="sym-896964"></a>

## FRCPanelWidgetRegistry::Clear

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 71 · prototype

```
void FRCPanelWidgetRegistry::Clear()
```

[Разбор связанной реализации](symbols-0897.md#sym-896949)

Комментарий исходника

```
Clear the registry and its cache.
```

<a id="sym-896965"></a>

## FRCPanelWidgetRegistry::OnObjectRefreshed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 76 · function

```
FOnObjectsRefreshed & FRCPanelWidgetRegistry::OnObjectRefreshed()
```

Границы Ctags · строки 76–79

```
78 Возвращает OnObjectRefreshedDelegate
```

<a id="sym-896966"></a>

## FRCPanelWidgetRegistry::IsNDisplayObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 84 · prototype

```
bool FRCPanelWidgetRegistry::IsNDisplayObject(UObject * InObject,const FString & InField=FString (),ERCFindNodeMethod InFindMethod=ERCFindNodeMethod::Path)
```

[Разбор связанной реализации](symbols-0897.md#sym-896950)

Комментарий исходника

```
Special handlers for ndisplay root actor and its details customizations
```

<a id="sym-896967"></a>

## FRCPanelWidgetRegistry::FindNDisplayTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 85 · prototype

```
TSharedPtr<IDetailTreeNode> FRCPanelWidgetRegistry::FindNDisplayTreeNode(UObject * InObject,const FString & InField,ERCFindNodeMethod InFindMethod)
```

[Разбор связанной реализации](symbols-0897.md#sym-896951)

<a id="sym-896968"></a>

## FRCPanelWidgetRegistry::OnRowsRefreshed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 86 · prototype

```
void FRCPanelWidgetRegistry::OnRowsRefreshed(TSharedPtr<IPropertyRowGenerator> Generator)
```

[Разбор связанной реализации](symbols-0897.md#sym-896952)

<a id="sym-896969"></a>

## FRCPanelWidgetRegistry::CreateGenerator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 88 · prototype

```
TSharedPtr<IPropertyRowGenerator> FRCPanelWidgetRegistry::CreateGenerator(UObject * InObject)
```

[Разбор связанной реализации](symbols-0897.md#sym-896953)

Комментарий исходника

```
Create a property row generator
```

<a id="sym-896970"></a>

## FRCPanelWidgetRegistry::ReplaceGeneratorObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 90 · prototype

```
void FRCPanelWidgetRegistry::ReplaceGeneratorObject(UObject * InOldObject,UObject * InNewObject)
```

[Разбор связанной реализации](symbols-0897.md#sym-896947)

Комментарий исходника

```
Replace old object if found with new object
```

<a id="sym-896971"></a>

## FRCPanelWidgetRegistry::ReplaceTreeCacheObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCPanelWidgetRegistry.h, строка 92 · prototype

```
void FRCPanelWidgetRegistry::ReplaceTreeCacheObject(UObject * InOldObject,UObject * InNewObject,FString InPath)
```

[Разбор связанной реализации](symbols-0897.md#sym-896948)

Комментарий исходника

```
Update Cached tree, main use when switching between different world needs to be called after ReplaceGeneratorObject
```

<a id="sym-896972"></a>

## UE::RCUIHelpers::GetFieldClassTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 28 · function

```
FLinearColor UE::RCUIHelpers::GetFieldClassTypeColor(const FProperty * InProperty)
```

Границы Ctags · строки 28–41

```
30 Если (ensure(InProperty))
32   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
33   Объявляет — FEdGraphPinType PinType;
34   Если (Schema->ConvertPropertyToPinType(InProperty, PinType))
36     Возвращает Schema->GetPinTypeColor(PinType)
40 Возвращает FLinearColor::White
```

<a id="sym-896973"></a>

## UE::RCUIHelpers::GetFieldClassDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 43 · function

```
FName UE::RCUIHelpers::GetFieldClassDisplayName(const FProperty * InProperty)
```

Границы Ctags · строки 43–90

```
45 Объявляет — FName FieldClassDisplayName = NAME_None;
47 Если (ensure(InProperty))
49   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
50   Объявляет — FEdGraphPinType PinType;
52   Если (Schema->ConvertPropertyToPinType(InProperty, PinType))
54     Если (UObject* SubCategoryObject = PinType.PinSubCategoryObject.Get())
56       Записывает в FieldClassDisplayName значение *SubCategoryObject->GetName()
58     Иначе
60       Записывает в FieldClassDisplayName значение PinType.PinCategory
65 Если (!FieldClassDisplayName.IsNone())
67   Объявляет — FString ResultString = FieldClassDisplayName.ToString();
69   Если (ResultString.StartsWith("Bool"))
71     Записывает в ResultString значение "Boolean"
74   Если (ResultString.StartsWith("Int"))
76     Записывает в ResultString значение *ResultString.Replace(TEXT("Int"), TEXT("Integer"))
79   Если (ResultString == "real")
81     Записывает в ResultString значение "Float"
84   Записывает в ResultString[0] значение FChar::ToUpper(ResultString[0])
86   Возвращает *ResultString
89 Возвращает NAME_None
```

<a id="sym-896974"></a>

## UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 92 · function

```
TSharedPtr<IDetailTreeNode> UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty(TObjectPtr<URCVirtualPropertySelfContainer> InVirtualPropertySelfContainer,TSharedPtr<IPropertyRowGenerator> & OutPropertyRowGenerator)
```

Границы Ctags · строки 92–117

```
95 Объявляет — TSharedPtr<IDetailTreeNode> DetailTreeNode;
97 Объявляет — FPropertyRowGeneratorArgs Args;
98 Записывает в Args.bShouldShowHiddenProperties значение true
99 Записывает в OutPropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
101 Вызывает OutPropertyRowGenerator->SetStructure(InVirtualPropertySelfContainer->CreateStructOnScope())
103 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : OutPropertyRowGenerator->GetRootTreeNodes())
105   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
106   Вызывает CategoryNode->GetChildren(Children)
109   Если (Children.Num())
111     Записывает в DetailTreeNode значение Children[0]
112     Выходит из ближайшего цикла или switch — break;
116 Возвращает DetailTreeNode
```

<a id="sym-896975"></a>

## SetFocusToWidgetNextTick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 119 · function

```
void SetFocusToWidgetNextTick(const TSharedRef<SWidget> InWidget)
```

AST · строки 119–127

```
121 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick( FTimerDelegate::CreateLambda([InWidget]() { UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus(InWidget); }) )
```

<a id="sym-896976"></a>

## SetFocusToWidgetNextTick::__anon450e39570102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 123 · function

```
SetFocusToWidgetNextTick::__anon450e39570102()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [InWidget]
124 Вызывает UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus(InWidget)
```

<a id="sym-896977"></a>

## UE::RCUIHelpers::GetGenericFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 129 · function

```
TSharedRef<SWidget> UE::RCUIHelpers::GetGenericFieldWidget(const TSharedPtr<IDetailTreeNode> DetailTreeNode,TSharedPtr<IPropertyHandle> * OutPropertyHandle,bool bFocusInputWidget)
```

Границы Ctags · строки 129–173

```
132 Если (!DetailTreeNode.IsValid())
134   Возвращает SNullWidget::NullWidget
137 Если (OutPropertyHandle)
139   Записывает в *OutPropertyHandle значение DetailTreeNode->CreatePropertyHandle()
142 Объявляет — const FNodeWidgets NodeWidgets = DetailTreeNode->CreateNodeWidgets();
144 Объявляет — const TSharedRef<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
146 Если (NodeWidgets.ValueWidget)
148   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .VAlign(VAlign_Center) [ NodeWidgets.ValueWidget.ToSharedRef() ]
155   Если (bFocusInputWidget)
156     Вызывает SetFocusToWidgetNextTick(NodeWidgets.ValueWidget.ToSharedRef())
159 Иначе
159   Если (NodeWidgets.WholeRowWidget)
161     Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .VAlign(VAlign_Center) [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
168     Если (bFocusInputWidget)
169       Вызывает SetFocusToWidgetNextTick(NodeWidgets.WholeRowWidget.ToSharedRef())
172 Возвращает FieldWidget
```

<a id="sym-896978"></a>

## UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 175 · function

```
bool UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus(const TSharedRef<SWidget> InWidget)
```

Границы Ctags · строки 175–195

```
177 Если (InWidget->SupportsKeyboardFocus())
179   Вызывает FSlateApplication::Get().SetKeyboardFocus(InWidget, EFocusCause::Navigation)
181   Возвращает true
185 Если (FChildren* Children = InWidget->GetChildren())
187   Если (Children->Num() > 0)
190     Возвращает FindFocusableWidgetAndSetKeyboardFocus(Children->GetChildAt(0))
194 Возвращает false
```

<a id="sym-896979"></a>

## UE::RCUIHelpers::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 197 · function

```
TSharedRef<SWidget> UE::RCUIHelpers::GetTypeColorWidget(const FProperty * InProperty)
```

Границы Ctags · строки 197–208

```
199 Если (!ensure(InProperty))
201   Возвращает SNullWidget::NullWidget
204 Объявляет — const FLinearColor TypeColor = UE::RCUIHelpers::GetFieldClassTypeColor(InProperty);
205 Объявляет — const FText TooltipText = FText::FromName(UE::RCUIHelpers::GetFieldClassDisplayName(InProperty));
207 Возвращает GetTypeColorWidget(TypeColor, TooltipText)
```

<a id="sym-896980"></a>

## UE::RCUIHelpers::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 210 · function

```
TSharedRef<SWidget> UE::RCUIHelpers::GetTypeColorWidget(const FLinearColor & InTypeColor,const FText & InTypeDescription)
```

Границы Ctags · строки 210–224

```
212 Возвращает SNew(SBox) .HeightOverride(5.f) .HAlign(HAlign_Left) .Padding(FMargin(5.f, 0.f)) .ToolTipText(InTypeDescription) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::Get().GetBrush("NumericEntrySpinBox.Decorator")) .BorderBackgroundColor(InTypeColor) .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.f)) ]
```

<a id="sym-896981"></a>

## UE::RCUIHelpers::GetEntityOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 226 · function

```
UObject * UE::RCUIHelpers::GetEntityOwner(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

Границы Ctags · строки 226–237

```
228 Если (UObject* BoundObject = InEntity->GetBoundObject())
230   Если (AActor* OwnerActor = BoundObject->GetTypedOuter<AActor>())
232     Возвращает OwnerActor
234   Возвращает BoundObject
236 Возвращает nullptr
```

<a id="sym-896982"></a>

## UE::RCUIHelpers::GenerateControllerDescriptionFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 239 · function

```
FText UE::RCUIHelpers::GenerateControllerDescriptionFromEntity(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

Границы Ctags · строки 239–249

```
241 Если (!InEntity.IsValid())
243   Возвращает FText::GetEmpty()
246 Возвращает FText::Format(INVTEXT("{0} - {1}") , FText::FromString(UKismetSystemLibrary::GetDisplayName(GetEntityOwner(InEntity))) , FText::FromName(InEntity->GetLabel()))
```

<a id="sym-896983"></a>

## UE::RCUIHelpers::CreateControllerFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.cpp, строка 251 · function

```
URCController * UE::RCUIHelpers::CreateControllerFromEntity(URemoteControlPreset * InPreset,const TSharedPtr<const FRemoteControlProperty> & InRemoteControlProperty)
```

Границы Ctags · строки 251–306

```
253 Если (!InPreset || !InRemoteControlProperty.IsValid())
255   Возвращает nullptr
259 Объявляет — FProperty* Property = InRemoteControlProperty->GetProperty();
260 Объявляет — EPropertyBagPropertyType PropertyBagType = EPropertyBagPropertyType::None;
261 Объявляет — UObject* StructObject = nullptr;
265 Если (!URCBehaviourBind::GetPropertyBagTypeFromFieldProperty(Property, PropertyBagType, StructObject))
267   Возвращает nullptr
271 Объявляет — FString CustomControllerName = TEXT("");
272 Если (StructObject == UTexture::StaticClass() || StructObject == UTexture2D::StaticClass())
274   Если (PropertyBagType == EPropertyBagPropertyType::String)
276     Записывает в StructObject значение nullptr
277     Записывает в CustomControllerName значение UE::RCCustomControllers::CustomTextureControllerName
282 Объявляет — URCController* const NewController = CastChecked<URCController>(InPreset->AddController(URCController::StaticClass(), PropertyBagType, StructObject));
283 Записывает в NewController->DisplayIndex значение InPreset->GetNextControllerDisplayIndex()
284 Записывает в NewController->Description значение GenerateControllerDescriptionFromEntity(InRemoteControlProperty)
286 Если (!InPreset->NewControllerCategory.IsEmpty())
288   Объявляет — using namespace UE::RemoteControl::UI::Private;
289   Вызывает NewController->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, InPreset->NewControllerCategory)
293 Если (!CustomControllerName.IsEmpty())
295   Объявляет — const TMap<FName, FString>& CustomControllerMetaData = UE::RCCustomControllers::GetCustomControllerMetaData(CustomControllerName);
296   Перебор — for (const TPair<FName, FString>& Pair : CustomControllerMetaData)
298     Вызывает NewController->SetMetadataValue(Pair.Key, Pair.Value)
304 Вызывает URCBehaviourBind::CopyPropertyValueToController(NewController, InRemoteControlProperty.ToSharedRef())
305 Возвращает NewController
```

<a id="sym-896984"></a>

## UE::RCUIHelpers::GetFieldClassTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 25 · prototype

```
FLinearColor UE::RCUIHelpers::GetFieldClassTypeColor(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896972)

Комментарий исходника

```
GetFieldClassTypeColor
Fetches the editor color associated with a given Unreal Type (FProperty)
Used to provide color coding in the Remote Control Logic Actions panel
```

<a id="sym-896985"></a>

## UE::RCUIHelpers::GetFieldClassDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 30 · prototype

```
FName UE::RCUIHelpers::GetFieldClassDisplayName(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896973)

Комментарий исходника

```
GetFieldClassDisplayName
Fetches the display name associated with a given Unreal Type (FProperty)
```

<a id="sym-896986"></a>

## UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 38 · prototype

```
TSharedPtr<IDetailTreeNode> UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty(TObjectPtr<URCVirtualPropertySelfContainer> InVirtualPropertySelfContainer,TSharedPtr<IPropertyRowGenerator> & OutPropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0897.md#sym-896974)

Комментарий исходника

```
GetDetailTreeNodeForVirtualProperty

Given a Virtual Property this function generates the corresponding Detail Tree Node.
The Property Row Generator used to create this is also set as an output parameter.
```

<a id="sym-896987"></a>

## UE::RCUIHelpers::GetGenericFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::RCUIHelpers::GetGenericFieldWidget(const TSharedPtr<IDetailTreeNode> DetailTreeNode,TSharedPtr<IPropertyHandle> * OutPropertyHandle=nullptr,bool bFocusInputWidget=false)
```

[Разбор связанной реализации](symbols-0897.md#sym-896977)

Комментарий исходника

```
GetGenericFieldWidget

Constructs a widget representing a generic property using an input detail tree node
Optionally returns the corresponding property handle as an output parameter.
```

<a id="sym-896988"></a>

## UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 56 · prototype

```
bool UE::RCUIHelpers::FindFocusableWidgetAndSetKeyboardFocus(const TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0897.md#sym-896978)

Комментарий исходника

```
FindFocusableWidgetAndSetKeyboardFocus

Searches the entire widget hierarchy of a given widget for a focusable child item and sets the focus on it 
If the input widget is itself focusable, then we simply set the focus on it and return
```

<a id="sym-896989"></a>

## UE::RCUIHelpers::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::RCUIHelpers::GetTypeColorWidget(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896979)

Комментарий исходника

```
GetTypeColorWidget

Generates a Type Color widget which provides a color coding guide for the user given a desired color
Used to provide a consistent look for the type color widget across various Remote Control Logic panels
```

<a id="sym-896990"></a>

## UE::RCUIHelpers::GetTypeColorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 73 · prototype

```
TSharedRef<SWidget> UE::RCUIHelpers::GetTypeColorWidget(const FLinearColor & InTypeColor,const FText & InTypeDescription)
```

[Разбор связанной реализации](symbols-0897.md#sym-896980)

Комментарий исходника

```
GetTypeColorWidget

Generates a Type Color widget which provides a color coding guide for the user given a desired color
Used to provide a consistent look for the type color widget across various Remote Control Logic panels
This is the direct version which takes a color and description, instead of extracting them from a property.
```

<a id="sym-896991"></a>

## UE::RCUIHelpers::GetEntityOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 76 · prototype

```
UObject * UE::RCUIHelpers::GetEntityOwner(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

[Разбор связанной реализации](symbols-0897.md#sym-896981)

Комментарий исходника

```
Retrieves the entity owner for a given entity. If the entity is bound to an actor's subobject, the actor will be returned.
```

<a id="sym-896992"></a>

## UE::RCUIHelpers::GenerateControllerDescriptionFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 79 · prototype

```
FText UE::RCUIHelpers::GenerateControllerDescriptionFromEntity(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

[Разбор связанной реализации](symbols-0897.md#sym-896982)

Комментарий исходника

```
Generates the description to use for a new or existing controller, from the given property
```

<a id="sym-896993"></a>

## UE::RCUIHelpers::CreateControllerFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RCUIHelpers.h, строка 82 · prototype

```
URCController * UE::RCUIHelpers::CreateControllerFromEntity(URemoteControlPreset * InPreset,const TSharedPtr<const FRemoteControlProperty> & InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0897.md#sym-896983)

Комментарий исходника

```
Automatically creates a controller for a given remote control property
```

<a id="sym-896994"></a>

## FRemoteControlExposeMenuStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.cpp, строка 22 · function

```
void FRemoteControlExposeMenuStyle::Initialize()
```

AST · строки 22–119

```
24 Если (StyleSet.IsValid())
26   Завершает вызов без значения
29 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
30 Объявляет — const FVector2D Icon3x10(3.0f, 10.0f);
31 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
32 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
33 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
34 Объявляет — const FVector2D Icon32x32(32.0f);
35 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
36 Объявляет — const FVector2D Icon28x14(28.0f, 14.0f);
37 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
39 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
42 Вызывает StyleSet->Set("RemoteControlExposeMenu.WidgetBorder", new FSlateRoundedBoxBrush(FStyleColors::Input, 5.0f))
44 Вызывает StyleSet->Set("RemoteControlExposeMenu.SpinBox", FSpinBoxStyle() .SetBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Input, CoreStyleConstants::InputFocusRadius, FStyleColors::Secondary, CoreStyleConstants::InputFocusThickness)) .SetHoveredBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Input, CoreStyleConstants::InputFocusRadius, FStyleColors::Hover, CoreStyleConstants::InputFocusThickness)) .SetActiveFillBrush(FSlateRoundedBoxBrush(FStyleColors::Hover, CoreStyleConstants::InputFocusRadius, FLinearColor::Transparent, CoreStyleConstants::InputFocusThickness)) .SetInactiveFillBrush(FSlateRoundedBoxBrush(FStyleColors::Secondary, CoreStyleConstants::InputFocusRadius, FLinearColor::Transparent, CoreStyleConstants::InputFocusThickness)) .SetArrowsImage(FSlateNoResource()) .SetForegroundColor(FStyleColors::ForegroundHover) .SetTextPadding(FMargin(10.f, 3.5f, 10.f, 4.f)))
53 Вызывает StyleSet->Set("RemoteControlExposeMenu.Background", new FSlateColorBrush(FStyleColors::Dropdown))
54 Вызывает StyleSet->Set("RemoteControlExposeMenu.Outline", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 0.0f, FStyleColors::DropdownOutline, 1.f))
56 Объявляет — const FButtonStyle MenuButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button");
57 Вызывает StyleSet->Set("RemoteControlExposeMenu.Button", MenuButtonStyle)
59 Объявляет — const FTextBlockStyle MenuTextBlockStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
60 Вызывает StyleSet->Set("RemoteControlExposeMenu.Label", MenuTextBlockStyle)
62 Вызывает StyleSet->Set("RemoteControlExposeMenu.MenuBar.Padding", FMargin(12, 4))
63 Вызывает StyleSet->Set("RemoteControlExposeMenu.MenuIconSize", 16.f)
66 Вызывает StyleSet->Set("RemoteControlExposeMenu.NoBrush", new FSlateNoResource())
67 Вызывает StyleSet->Set("RemoteControlExposeMenu.VisibleAndVisibleChildren", new IMAGE_PLUGIN_BRUSH("Icons/Visible_Children_Exposed", Icon16x16))
68 Вызывает StyleSet->Set("RemoteControlExposeMenu.Visible", new IMAGE_PLUGIN_BRUSH("Icons/Visible", Icon16x16))
69 Вызывает StyleSet->Set("RemoteControlExposeMenu.HiddenAndVisibleChildren", new IMAGE_PLUGIN_BRUSH("Icons/Hidden_Children_Exposed", Icon16x16))
70 Вызывает StyleSet->Set("RemoteControlExposeMenu.Hidden", new IMAGE_PLUGIN_BRUSH("Icons/Hidden", Icon16x16))
72 Вызывает StyleSet->Set("RemoteControlExposeMenu.Expand", new IMAGE_PLUGIN_BRUSH("Icons/ellipsis_12x", Icon12x12))
74 Объявляет — FCheckBoxStyle MenuCheckBoxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Menu.CheckBox");
75 Вызывает StyleSet->Set("RemoteControlExposeMenu.CheckBox", MenuCheckBoxStyle)
77 Объявляет — FCheckBoxStyle MenuCheckStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
78 Вызывает MenuCheckStyle.SetPadding(FMargin(10.f, 0.f))
79 Вызывает MenuCheckStyle.SetCheckedImage(*FAppStyle::GetBrush("Level.VisibleIcon16x"))
80 Вызывает MenuCheckStyle.SetUncheckedImage(*FAppStyle::GetBrush("Level.NotVisibleIcon16x"))
81 Вызывает MenuCheckStyle.SetCheckedHoveredImage(*FAppStyle::GetBrush("Level.VisibleIcon16x"))
82 Вызывает MenuCheckStyle.SetUncheckedHoveredImage(*FAppStyle::GetBrush("Level.NotVisibleIcon16x"))
83 Вызывает MenuCheckStyle.SetCheckedPressedImage(*FAppStyle::GetBrush("Level.VisibleIcon16x"))
84 Вызывает MenuCheckStyle.SetUncheckedPressedImage(*FAppStyle::GetBrush("Level.NotVisibleIcon16x"))
85 Вызывает MenuCheckStyle.SetHoveredForegroundColor(FStyleColors::ForegroundHover)
86 Вызывает MenuCheckStyle.SetCheckedHoveredForegroundColor(FStyleColors::ForegroundHover)
87 Вызывает MenuCheckStyle.SetForegroundColor(FStyleColors::ForegroundHover)
88 Вызывает StyleSet->Set("RemoteControlExposeMenu.Check", MenuCheckStyle)
90 Объявляет — const FCheckBoxStyle MenuRadioButtonStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Menu.RadioButton");
91 Вызывает StyleSet->Set("RemoteControlExposeMenu.RadioButton", MenuRadioButtonStyle)
93 Объявляет — const FCheckBoxStyle MenuToggleButtonStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Menu.ToggleButton");
94 Вызывает StyleSet->Set("RemoteControlExposeMenu.ToggleButton", MenuToggleButtonStyle)
96 Вызывает StyleSet->Set("RemoteControlExposeMenu.Keybinding", FTextBlockStyle(MenuTextBlockStyle).SetFont(FStyleFonts::Get().Small))
98 Объявляет — const FEditableTextBoxStyle NormalEditableTextBoxStyle = FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
99 Вызывает StyleSet->Set("RemoteControlExposeMenu.EditableText", FEditableTextBoxStyle(NormalEditableTextBoxStyle).SetFont(FStyleFonts::Get().Normal))
100 Вызывает StyleSet->Set("MultiboxHookColor", FLinearColor(0.f, 1.f, 0.f, 1.f))
102 Объявляет — const FMargin MenuBlockPadding(12.0f, 1.0f, 5.0f, 1.0f);
103 Вызывает StyleSet->Set("RemoteControlExposeMenu.Block.IndentedPadding", MenuBlockPadding + FMargin(18.0f, 0, 0, 0))
104 Вызывает StyleSet->Set("RemoteControlExposeMenu.Block.Padding", MenuBlockPadding)
106 Вызывает StyleSet->Set("RemoteControlExposeMenu.SubMenuIndicator", new IMAGE_BRUSH_SVG("Starship/Common/chevron-right", Icon16x16, FStyleColors::Foreground))
107 Вызывает StyleSet->Set("RemoteControlExposeMenu.Separator", new FSlateColorBrush(FStyleColors::White25))
108 Вызывает StyleSet->Set("RemoteControlExposeMenu.Separator.Padding", FMargin(12.0f, 6.f, 12.0f, 6.f))
110 Объявляет — FSlateFontInfo XSFont(DEFAULT_FONT("Bold", 7));
111 Записывает в XSFont.LetterSpacing значение 250
112 Объявляет — const FTextBlockStyle SmallButtonText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallButtonText");
113 Вызывает StyleSet->Set("RemoteControlExposeMenu.Heading", FTextBlockStyle(SmallButtonText) .SetFont(XSFont) .SetColorAndOpacity(FStyleColors::White25))
116 Вызывает StyleSet->Set("RemoteControlExposeMenu.Heading.Padding", FMargin(12.0f, 6.f, 12.f, 6.f))
118 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-896995"></a>

## FRemoteControlExposeMenuStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.cpp, строка 126 · function

```
void FRemoteControlExposeMenuStyle::Shutdown()
```

AST · строки 126–134

```
128 Если (StyleSet.IsValid())
130   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
131   Вызывает ensure(StyleSet.IsUnique())
132   Вызывает StyleSet.Reset()
```

<a id="sym-896996"></a>

## FRemoteControlExposeMenuStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.cpp, строка 136 · function

```
TSharedPtr<ISlateStyle> FRemoteControlExposeMenuStyle::Get()
```

AST · строки 136–139

```
138 Возвращает StyleSet
```

<a id="sym-896997"></a>

## FRemoteControlExposeMenuStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.cpp, строка 141 · function

```
FName FRemoteControlExposeMenuStyle::GetStyleSetName()
```

AST · строки 141–145

```
143 Объявляет — static const FName RemoteControlPanelStyleName(TEXT("RemoteControlExposeMenu"));
144 Возвращает RemoteControlPanelStyleName
```

<a id="sym-896998"></a>

## FRemoteControlExposeMenuStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.cpp, строка 147 · function

```
FString FRemoteControlExposeMenuStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 147–151

```
149 Объявляет — static const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("RemoteControl"))->GetBaseDir() + TEXT("/Resources");
150 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-896999"></a>

## FRemoteControlExposeMenuStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.h, строка 17 · prototype

```
void FRemoteControlExposeMenuStyle::Initialize()
```

[Разбор связанной реализации](symbols-0897.md#sym-896994)

Комментарий исходника

```
Initialize the style set.
```

<a id="sym-897000"></a>

## FRemoteControlExposeMenuStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.h, строка 22 · prototype

```
void FRemoteControlExposeMenuStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0897.md#sym-896995)

Комментарий исходника

```
Shutdown the style set.
```

