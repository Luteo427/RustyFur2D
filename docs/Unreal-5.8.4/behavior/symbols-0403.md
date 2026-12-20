# Записи 402001–403000

[По модулям](README.md) · [Предыдущий том](symbols-0402.md) · [Следующий том](symbols-0404.md)

<a id="sym-402001"></a>

## FNiagaraStackPropertyRowUtilities::OnFillPropertyRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/NiagaraStackPropertyRowUtilities.cpp, строка 17 · function

```
void FNiagaraStackPropertyRowUtilities::OnFillPropertyRowContextMenu(FMenuBuilder & MenuBuilder,TWeakObjectPtr<UNiagaraStackPropertyRow> PropertyRowWeak,FNodeWidgetActions PropertyNodeWidgetActions)
```

AST · строки 17–84

```
19 Объявляет — FUIAction CopyAction;
20 Объявляет — FUIAction PasteAction;
22 Объявляет — UNiagaraStackPropertyRow* PropertyRow = PropertyRowWeak.Get();
23 Если (PropertyRow == nullptr)
25   Завершает вызов без значения
29 Если (TSharedPtr<const FNiagaraStackObjectPropertyCustomization> Customization = PropertyRow->GetCustomization())
31   Вызывает Customization->GenerateContextMenuActions(PropertyRow, MenuBuilder)
34 Если (PropertyRow->SupportsCopy() && PropertyRow->SupportsPaste())
37   Завершает вызов без значения
40 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle();
41 Если (PropertyNodeWidgetActions.CopyMenuAction.ExecuteAction.IsBound() && PropertyNodeWidgetActions.PasteMenuAction.ExecuteAction.IsBound())
43   Записывает в CopyAction значение PropertyNodeWidgetActions.CopyMenuAction
44   Записывает в PasteAction значение PropertyNodeWidgetActions.PasteMenuAction
46 Иначе
48   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
50     Вызывает PropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
54 Объявляет — bool bEditSectionAdded = false;
55 Если (CopyAction.ExecuteAction.IsBound() && PasteAction.ExecuteAction.IsBound())
57   Вызывает MenuBuilder.BeginSection(NAME_None, NSLOCTEXT("NiagaraStackPropertyRowUtilities", "PropertyRowEditMenuLabel", "Edit"))
59   Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("NiagaraStackPropertyRowUtilities", "CopyProperty", "Copy"), NSLOCTEXT("NiagaraStackPropertyRowUtilities", "CopyPropertyToolTip", "Copy this property value"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyAction)
65   Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("NiagaraStackPropertyRowUtilities", "PasteProperty", "Paste"), NSLOCTEXT("NiagaraStackPropertyRowUtilities", "PastePropertyToolTip", "Paste the copied value here"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), PasteAction)
71   Вызывает MenuBuilder.EndSection()
72   Записывает в bEditSectionAdded значение true
75 Если (bEditSectionAdded && PropertyNodeWidgetActions.CustomMenuItems.Num() > 0)
77   Вызывает MenuBuilder.AddSeparator()
80 Перебор — for (const FNodeWidgetActionsCustomMenuData& CustomMenuData : PropertyNodeWidgetActions.CustomMenuItems)
82   Вызывает MenuBuilder.AddMenuEntry(CustomMenuData.Name, CustomMenuData.Tooltip, CustomMenuData.SlateIcon, CustomMenuData.Action)
```

<a id="sym-402002"></a>

## FNiagaraStackPropertyRowUtilities::CreateOnFillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/NiagaraStackPropertyRowUtilities.h, строка 15 · prototype

```
SNiagaraStackTableRow::FOnFillRowContextMenu FNiagaraStackPropertyRowUtilities::CreateOnFillRowContextMenu(UNiagaraStackPropertyRow & PropertyRow,const FNodeWidgetActions & GeneratedPropertyNodeWidgetActions)
```

[Разбор связанной реализации](symbols-0402.md#sym-402000)

<a id="sym-402003"></a>

## FNiagaraStackPropertyRowUtilities::OnFillPropertyRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/NiagaraStackPropertyRowUtilities.h, строка 18 · prototype

```
void FNiagaraStackPropertyRowUtilities::OnFillPropertyRowContextMenu(FMenuBuilder & MenuBuilder,TWeakObjectPtr<UNiagaraStackPropertyRow> PropertyRowWeak,FNodeWidgetActions PropertyNodeWidgetActions)
```

[Разбор связанной реализации](symbols-0403.md#sym-402001)

<a id="sym-402004"></a>

## SNiagaraDeterminismToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 17 · function

```
void SNiagaraDeterminismToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 17–60

```
19 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
21 Если (EmitterHandleViewModel.IsValid() == false)
23   Завершает вызов без значения
26 Объявляет — FProperty* MatchingProperty = nullptr;
27 Цикл — for(TFieldIterator<FProperty> It(FVersionedNiagaraEmitterData::StaticStruct()); It; ++It)
29   Если (*It->GetName() == GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, bDeterminism))
31     Записывает в MatchingProperty значение *It
35 Если (ensure(MatchingProperty != nullptr))
37   Записывает в PropertyDescription значение MatchingProperty->GetToolTipText()
40 Объявляет — FSlateFontInfo FontInfo = FSlateFontInfo(FCoreStyle::GetDefaultFont(), 9, "Regular");
41 Записывает в FontInfo.OutlineSettings значение FFontOutlineSettings(1, FLinearColor::White)
43 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SNiagaraDeterminismToggle::ToggleDeterminismInUI) .ToolTipText(this, &SNiagaraDeterminismToggle::GetDeterminismToggleTooltip) // Padding is tweaked to push the text a bit lower so it appears more central. Remove when exchanging for images .ContentPadding(FMargin(4.f, 3.f, 4.f, 1.f)) [ SNew(STextBlock) .Text(this, &SNiagaraDeterminismToggle::GetDeterminismButtonText) .Font(FontInfo) // SNew(SImage) // .Image(this, &SNiagaraDeterminismToggle::GetDeterminismImage) ] ]
```

<a id="sym-402005"></a>

## SNiagaraDeterminismToggle::ToggleDeterminism

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 62 · function

```
void SNiagaraDeterminismToggle::ToggleDeterminism() const
```

AST · строки 62–86

```
64 Если (EmitterHandleViewModel.IsValid() == false)
66   Завершает вызов без значения
69 Объявляет — FProperty* MatchingProperty = nullptr;
70 Цикл — for(TFieldIterator<FProperty> It(FVersionedNiagaraEmitterData::StaticStruct()); It; ++It)
72   Если (*It->GetName() == GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, bDeterminism))
74     Записывает в MatchingProperty значение *It
77 Вызывает ensure(MatchingProperty != nullptr)
79 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleDeterminismTransaction", "Determinism Changed"));
80 Вызывает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().Emitter->PreEditChange(MatchingProperty)
82 Записывает в EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bDeterminism значение !EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bDeterminism
84 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MatchingProperty);
85 Вызывает UNiagaraSystem::RequestCompileForEmitter(EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter())
```

<a id="sym-402006"></a>

## SNiagaraDeterminismToggle::ToggleDeterminismInUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 88 · function

```
FReply SNiagaraDeterminismToggle::ToggleDeterminismInUI() const
```

AST · строки 88–92

```
90 Вызывает ToggleDeterminism()
91 Возвращает FReply::Handled()
```

<a id="sym-402007"></a>

## SNiagaraDeterminismToggle::GetDeterminismButtonText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 94 · function

```
FText SNiagaraDeterminismToggle::GetDeterminismButtonText() const
```

AST · строки 94–104

```
96 Если (EmitterHandleViewModel.IsValid() == false)
98   Возвращает FText::GetEmpty()
101 Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bDeterminism == true ? FText::FromString("D") : FText::FromString("N D")
```

<a id="sym-402008"></a>

## SNiagaraDeterminismToggle::GetDeterminismImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 106 · function

```
const FSlateBrush * SNiagaraDeterminismToggle::GetDeterminismImage() const
```

AST · строки 106–116

```
108 Если (EmitterHandleViewModel.IsValid() == false)
110   Возвращает FAppStyle::GetNoBrush()
113 Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bDeterminism == true ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Determinism.Enabled") : FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Determinism.Disabled")
```

<a id="sym-402009"></a>

## SNiagaraDeterminismToggle::GetDeterminismToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.cpp, строка 118 · function

```
FText SNiagaraDeterminismToggle::GetDeterminismToggleTooltip() const
```

AST · строки 118–131

```
120 Если (EmitterHandleViewModel.IsValid() == false)
122   Возвращает FText::GetEmpty()
125 Объявляет — FText DeterminismEnabledText = EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bDeterminism == true ? LOCTEXT("DeterminismEnabled", "Determinism Enabled") : LOCTEXT("DeterminismDisabled", "Determinism Disabled");
129 Объявляет — FText Tooltip = FText::FormatOrdered(FText::FromString("{0}\n{1}"), DeterminismEnabledText, PropertyDescription);
130 Возвращает Tooltip
```

<a id="sym-402010"></a>

## SNiagaraDeterminismToggle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 12 · function

```
SNiagaraDeterminismToggle::SLATE_BEGIN_ARGS(SNiagaraDeterminismToggle)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-402011"></a>

## SNiagaraDeterminismToggle::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 13 · prototype

```
SNiagaraDeterminismToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402012"></a>

## SNiagaraDeterminismToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 15 · prototype

```
void SNiagaraDeterminismToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402004)

<a id="sym-402013"></a>

## SNiagaraDeterminismToggle::ToggleDeterminism

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 18 · prototype

```
void SNiagaraDeterminismToggle::ToggleDeterminism() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402005)

<a id="sym-402014"></a>

## SNiagaraDeterminismToggle::ToggleDeterminismInUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 19 · prototype

```
FReply SNiagaraDeterminismToggle::ToggleDeterminismInUI() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402006)

<a id="sym-402015"></a>

## SNiagaraDeterminismToggle::GetDeterminismButtonText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 21 · prototype

```
FText SNiagaraDeterminismToggle::GetDeterminismButtonText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402007)

<a id="sym-402016"></a>

## SNiagaraDeterminismToggle::GetDeterminismImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 22 · prototype

```
const FSlateBrush * SNiagaraDeterminismToggle::GetDeterminismImage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402008)

<a id="sym-402017"></a>

## SNiagaraDeterminismToggle::GetDeterminismToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraDeterminismToggle.h, строка 23 · prototype

```
FText SNiagaraDeterminismToggle::GetDeterminismToggleTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402009)

<a id="sym-402018"></a>

## SNiagaraLocalSpaceToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.cpp, строка 14 · function

```
void SNiagaraLocalSpaceToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 14–49

```
16 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
18 Если (EmitterHandleViewModel.IsValid() == false)
20   Завершает вызов без значения
23 Объявляет — FProperty* MatchingProperty = nullptr;
24 Цикл — for(TFieldIterator<FProperty> It(FVersionedNiagaraEmitterData::StaticStruct()); It; ++It)
26   Если (*It->GetName() == GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, bLocalSpace))
28     Записывает в MatchingProperty значение *It
32 Если (ensure(MatchingProperty != nullptr))
34   Записывает в PropertyDescription значение MatchingProperty->GetToolTipText()
37 Операция — ChildSlot [ SNew(SButton) .OnClicked(this, &SNiagaraLocalSpaceToggle::ToggleLocalSpaceForUI) .ToolTipText(this, &SNiagaraLocalSpaceToggle::GetLocalSpaceToggleTooltip) .ContentPadding(1.f) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) [ SNew(SImage) .Image(this, &SNiagaraLocalSpaceToggle::GetLocalSpaceToggleImage) ] ]
```

<a id="sym-402019"></a>

## SNiagaraLocalSpaceToggle::ToggleLocalSpace

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.cpp, строка 51 · function

```
void SNiagaraLocalSpaceToggle::ToggleLocalSpace() const
```

AST · строки 51–75

```
53 Если (EmitterHandleViewModel.IsValid() == false)
55   Завершает вызов без значения
58 Объявляет — FProperty* MatchingProperty = nullptr;
59 Цикл — for(TFieldIterator<FProperty> It(FVersionedNiagaraEmitterData::StaticStruct()); It; ++It)
61   Если (*It->GetName() == GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, bLocalSpace))
63     Записывает в MatchingProperty значение *It
66 Вызывает ensure(MatchingProperty != nullptr)
68 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleLocalSpaceTransaction", "Local/World Space Toggled"));
69 Вызывает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().Emitter->PreEditChange(MatchingProperty)
71 Записывает в EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bLocalSpace значение !EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bLocalSpace
73 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MatchingProperty);
74 Вызывает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().Emitter->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-402020"></a>

## SNiagaraLocalSpaceToggle::ToggleLocalSpaceForUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.cpp, строка 77 · function

```
FReply SNiagaraLocalSpaceToggle::ToggleLocalSpaceForUI() const
```

AST · строки 77–81

```
79 Вызывает ToggleLocalSpace()
80 Возвращает FReply::Handled()
```

<a id="sym-402021"></a>

## SNiagaraLocalSpaceToggle::GetLocalSpaceToggleImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.cpp, строка 83 · function

```
const FSlateBrush * SNiagaraLocalSpaceToggle::GetLocalSpaceToggleImage() const
```

AST · строки 83–91

```
85 Если (EmitterHandleViewModel.IsValid() == false)
87   Возвращает FAppStyle::GetNoBrush()
90 Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bLocalSpace ? FAppStyle::GetBrush("Icons.Transform") : FAppStyle::GetBrush("EditorViewport.RelativeCoordinateSystem_World")
```

<a id="sym-402022"></a>

## SNiagaraLocalSpaceToggle::GetLocalSpaceToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.cpp, строка 93 · function

```
FText SNiagaraLocalSpaceToggle::GetLocalSpaceToggleTooltip() const
```

AST · строки 93–106

```
95 Если (EmitterHandleViewModel.IsValid() == false)
97   Возвращает FText::GetEmpty()
100 Объявляет — FText ToggleTooltip = EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEmitter().GetEmitterData()->bLocalSpace ? LOCTEXT("ToggleLocalSpaceButtonTooltip_IsLocal", "This emitter operates in local space.") : LOCTEXT("ToggleLocalSpaceButtonTooltip_IsWorld", "This emitter operates in world space.");
103 Объявляет — FText Tooltip = FText::FormatOrdered(FText::FromString("{0}\n{1}"), ToggleTooltip, PropertyDescription);
105 Возвращает Tooltip
```

<a id="sym-402023"></a>

## SNiagaraLocalSpaceToggle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 12 · function

```
SNiagaraLocalSpaceToggle::SLATE_BEGIN_ARGS(SNiagaraLocalSpaceToggle)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-402024"></a>

## SNiagaraLocalSpaceToggle::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 13 · prototype

```
SNiagaraLocalSpaceToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402025"></a>

## SNiagaraLocalSpaceToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 15 · prototype

```
void SNiagaraLocalSpaceToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402018)

<a id="sym-402026"></a>

## SNiagaraLocalSpaceToggle::ToggleLocalSpace

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 18 · prototype

```
void SNiagaraLocalSpaceToggle::ToggleLocalSpace() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402019)

<a id="sym-402027"></a>

## SNiagaraLocalSpaceToggle::ToggleLocalSpaceForUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 19 · prototype

```
FReply SNiagaraLocalSpaceToggle::ToggleLocalSpaceForUI() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402020)

<a id="sym-402028"></a>

## SNiagaraLocalSpaceToggle::GetLocalSpaceToggleImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 21 · prototype

```
const FSlateBrush * SNiagaraLocalSpaceToggle::GetLocalSpaceToggleImage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402021)

<a id="sym-402029"></a>

## SNiagaraLocalSpaceToggle::GetLocalSpaceToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraLocalSpaceToggle.h, строка 22 · prototype

```
FText SNiagaraLocalSpaceToggle::GetLocalSpaceToggleTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402022)

<a id="sym-402030"></a>

## SNiagaraSimTargetToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 15 · function

```
void SNiagaraSimTargetToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 15–35

```
17 Записывает в WeakEmitterHandleViewModel значение InEmitterHandleViewModel
19 Если (GetEmitterHandle() == nullptr)
21   Завершает вызов без значения
24 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SNiagaraSimTargetToggle::ToggleSimTargetInUI) .ToolTipText(this, &SNiagaraSimTargetToggle::GetSimTargetToggleTooltip) [ SNew(SImage) .Image(this, &SNiagaraSimTargetToggle::GetSimTargetImage) ] ]
```

<a id="sym-402031"></a>

## SNiagaraSimTargetToggle::ToggleSimTarget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 37 · function

```
void SNiagaraSimTargetToggle::ToggleSimTarget() const
```

AST · строки 37–64

```
39 Объявляет — FNiagaraEmitterHandle* EmitterHandle = GetEmitterHandle();
40 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = WeakEmitterHandleViewModel.Pin();
41 Если ( !EmitterHandle || EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless || !EmitterHandleViewModel.IsValid() )
43   Завершает вызов без значения
46 Объявляет — FProperty* MatchingProperty = nullptr;
47 Цикл — for(TFieldIterator<FProperty> It(FVersionedNiagaraEmitterData::StaticStruct()); It; ++It)
49   Если (*It->GetName() == GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget))
51     Записывает в MatchingProperty значение *It
54 Вызывает ensure(MatchingProperty != nullptr)
56 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleSimTargetTransaction", "Simulation Target Changed"));
57 Вызывает EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().Emitter->PreEditChange(MatchingProperty)
59 Объявляет — ENiagaraSimTarget CurrentSimTarget = EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->SimTarget;
60 Записывает в EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->SimTarget значение CurrentSimTarget == ENiagaraSimTarget::CPUSim ? ENiagaraSimTarget::GPUComputeSim : ENiagaraSimTarget::CPUSim
62 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MatchingProperty);
63 Вызывает UNiagaraSystem::RequestCompileForEmitter(EmitterHandleViewModel->GetEmitterViewModel()->GetEmitter())
```

<a id="sym-402032"></a>

## SNiagaraSimTargetToggle::ToggleSimTargetInUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 66 · function

```
FReply SNiagaraSimTargetToggle::ToggleSimTargetInUI() const
```

AST · строки 66–70

```
68 Вызывает ToggleSimTarget()
69 Возвращает FReply::Handled()
```

<a id="sym-402033"></a>

## SNiagaraSimTargetToggle::GetSimTargetImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 72 · function

```
const FSlateBrush * SNiagaraSimTargetToggle::GetSimTargetImage() const
```

AST · строки 72–88

```
74 Если (FNiagaraEmitterHandle* EmitterHandle = GetEmitterHandle())
76   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
78     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.LWEIcon")
80   Иначе
82     Возвращает EmitterHandle->GetInstance().GetEmitterData()->SimTarget == ENiagaraSimTarget::CPUSim ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.CPUIcon") : FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.GPUIcon")
87 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-402034"></a>

## SNiagaraSimTargetToggle::GetSimTargetToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 90 · function

```
FText SNiagaraSimTargetToggle::GetSimTargetToggleTooltip() const
```

AST · строки 90–106

```
92 Если (FNiagaraEmitterHandle* EmitterHandle = GetEmitterHandle())
94   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
96     Возвращает LOCTEXT("ToggleSimTargetTooltip_LWE", "Lightweight emitter.")
98   Иначе
98     Если (FVersionedNiagaraEmitterData* VersionedEmitterData = EmitterHandle->GetEmitterData())
100       Возвращает VersionedEmitterData->SimTarget == ENiagaraSimTarget::CPUSim ? LOCTEXT("ToggleSimTargetTooltip_CPU", "CPU emitter. Clicking will turn this emitter into a GPU emitter and recompile.") : LOCTEXT("ToggleSimTargetTooltip_GPU", "GPU emitter. Clicking will turn this emitter into a CPU emitter and recompile.")
105 Возвращает FText::GetEmpty()
```

<a id="sym-402035"></a>

## SNiagaraSimTargetToggle::GetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.cpp, строка 108 · function

```
FNiagaraEmitterHandle * SNiagaraSimTargetToggle::GetEmitterHandle() const
```

AST · строки 108–112

```
110 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = WeakEmitterHandleViewModel.Pin();
111 Возвращает EmitterHandleViewModel ? EmitterHandleViewModel->GetEmitterHandle() : nullptr
```

<a id="sym-402036"></a>

## SNiagaraSimTargetToggle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 12 · function

```
SNiagaraSimTargetToggle::SLATE_BEGIN_ARGS(SNiagaraSimTargetToggle)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-402037"></a>

## SNiagaraSimTargetToggle::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 13 · prototype

```
SNiagaraSimTargetToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402038"></a>

## SNiagaraSimTargetToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 15 · prototype

```
void SNiagaraSimTargetToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402030)

<a id="sym-402039"></a>

## SNiagaraSimTargetToggle::ToggleSimTarget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 18 · prototype

```
void SNiagaraSimTargetToggle::ToggleSimTarget() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402031)

<a id="sym-402040"></a>

## SNiagaraSimTargetToggle::ToggleSimTargetInUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 19 · prototype

```
FReply SNiagaraSimTargetToggle::ToggleSimTargetInUI() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402032)

<a id="sym-402041"></a>

## SNiagaraSimTargetToggle::GetSimTargetImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 21 · prototype

```
const FSlateBrush * SNiagaraSimTargetToggle::GetSimTargetImage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402033)

<a id="sym-402042"></a>

## SNiagaraSimTargetToggle::GetSimTargetToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 22 · prototype

```
FText SNiagaraSimTargetToggle::GetSimTargetToggleTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402034)

<a id="sym-402043"></a>

## SNiagaraSimTargetToggle::GetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSimTargetToggle.h, строка 24 · prototype

```
FNiagaraEmitterHandle * SNiagaraSimTargetToggle::GetEmitterHandle() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402035)

<a id="sym-402044"></a>

## SNiagaraStackErrorItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.cpp, строка 18 · function

```
void SNiagaraStackErrorItem::Construct(const FArguments & InArgs,UNiagaraStackErrorItem * InErrorItem,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 18–62

```
20 Записывает в ErrorItem значение InErrorItem
21 Записывает в StackViewModel значение InStackViewModel
22 Объявляет — const FSlateBrush* IconBrush;
23 Выбор ветви — switch (ErrorItem->GetStackIssue().GetSeverity())
25   Ветка EStackIssueSeverity::Error
26     Записывает в IconBrush значение FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
27     Выходит из ближайшего цикла или switch — break;
28   Ветка EStackIssueSeverity::Warning
29     Записывает в IconBrush значение FAppStyle::Get().GetBrush("Icons.WarningWithColor")
30     Выходит из ближайшего цикла или switch — break;
31   Ветка EStackIssueSeverity::Info
32     Записывает в IconBrush значение FAppStyle::Get().GetBrush("Icons.InfoWithColor")
33     Выходит из ближайшего цикла или switch — break;
34   Ветка default
35     Записывает в IconBrush значение FAppStyle::Get().GetBrush("NoBrush")
36     Выходит из ближайшего цикла или switch — break;
39 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(IconBrush) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text_UObject(ErrorItem, &UNiagaraStackErrorItem::GetDisplayName) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) ] ]
```

<a id="sym-402045"></a>

## SNiagaraStackErrorItemFix::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.cpp, строка 64 · function

```
void SNiagaraStackErrorItemFix::Construct(const FArguments & InArgs,UNiagaraStackErrorItemFix * InErrorItem,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 64–114

```
66 Записывает в ErrorItem значение InErrorItem
67 Записывает в StackViewModel значение InStackViewModel
69 Объявляет — TSharedPtr<SWidget> FixWidget;
71 Если (ErrorItem->GetStackIssueFix().GetStyle() == UNiagaraStackEntry::EStackIssueFixStyle::Fix)
73   Записывает в FixWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text_UObject(ErrorItem, &UNiagaraStackErrorItemFix::GetDisplayName) .ColorAndOpacity(this, &SNiagaraStackErrorItemFix::GetTextColorForSearch, FSlateColor::UseForeground()) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .AutoWrapText(true) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text_UObject(ErrorItem, &UNiagaraStackErrorItemFix::GetFixButtonText) .OnClicked_UObject(ErrorItem, &UNiagaraStackErrorItemFix::OnTryFixError) ]
95 Иначе
95   Если (ErrorItem->GetStackIssueFix().GetStyle() == UNiagaraStackEntry::EStackIssueFixStyle::Link)
97     Записывает в FixWidget значение SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text_UObject(ErrorItem, &UNiagaraStackErrorItemFix::GetDisplayName) .OnNavigate(this, &SNiagaraStackErrorItemFix::LinkNavigate) ]
105   Иначе
107     Записывает в FixWidget значение SNullWidget::NullWidget
110 Операция — ChildSlot [ FixWidget.ToSharedRef() ]
```

<a id="sym-402046"></a>

## SNiagaraStackErrorItemFix::LinkNavigate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.cpp, строка 116 · function

```
void SNiagaraStackErrorItemFix::LinkNavigate()
```

Передаёт управление ErrorItem->OnTryFixError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает ErrorItem->OnTryFixError()
```

<a id="sym-402047"></a>

## SNiagaraStackErrorItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 15 · function

```
SNiagaraStackErrorItem::SLATE_BEGIN_ARGS(SNiagaraStackErrorItem)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-402048"></a>

## SNiagaraStackErrorItem::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 16 · prototype

```
SNiagaraStackErrorItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402049"></a>

## SNiagaraStackErrorItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 18 · prototype

```
void SNiagaraStackErrorItem::Construct(const FArguments & InArgs,UNiagaraStackErrorItem * InErrorItem,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402044)

<a id="sym-402050"></a>

## SNiagaraStackErrorItemFix::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 27 · function

```
SNiagaraStackErrorItemFix::SLATE_BEGIN_ARGS(SNiagaraStackErrorItemFix)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-402051"></a>

## SNiagaraStackErrorItemFix::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 28 · prototype

```
SNiagaraStackErrorItemFix::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402052"></a>

## SNiagaraStackErrorItemFix::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 30 · prototype

```
void SNiagaraStackErrorItemFix::Construct(const FArguments & InArgs,UNiagaraStackErrorItemFix * InErrorItem,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402045)

<a id="sym-402053"></a>

## SNiagaraStackErrorItemFix::LinkNavigate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackErrorItem.h, строка 33 · prototype

```
void SNiagaraStackErrorItemFix::LinkNavigate()
```

[Разбор связанной реализации](symbols-0403.md#sym-402046)

<a id="sym-402054"></a>

## SNiagaraStackFunctionInputName::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 22 · function

```
void SNiagaraStackFunctionInputName::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 22–110

```
24 Записывает в FunctionInput значение InFunctionInput
25 Записывает в StackViewModel значение InStackViewModel
26 Записывает в StackEntryItem значение InFunctionInput
27 Записывает в IsSelected значение InArgs._IsSelected
29 Вызывает FunctionInput->OnStructureChanged().AddSP(this, &SNiagaraStackFunctionInputName::InputStructureChanged)
31 Объявляет — TSharedPtr<SHorizontalBox> NameBox;
32 Операция — ChildSlot [ SAssignNew(NameBox, SHorizontalBox) .IsEnabled_UObject(FunctionInput, &UNiagaraStackEntry::GetOwnerIsEnabled) ]
38 Объявляет — TOptional<FNiagaraVariable> EditVariable = FunctionInput->GetEditConditionVariable();
40 Объявляет — TSharedRef<SCheckBox> InlineEnableToggle = SNew(SCheckBox) .Visibility(this, &SNiagaraStackFunctionInputName::GetEditConditionCheckBoxVisibility) .IsChecked(this, &SNiagaraStackFunctionInputName::GetEditConditionCheckState) .OnCheckStateChanged(this, &SNiagaraStackFunctionInputName::OnEditConditionCheckStateChanged);
45 Если (FunctionInput->GetHasEditCondition() && EditVariable.IsSet())
47   Объявляет — TSharedRef<SToolTip> Tooltip = FNiagaraParameterUtilities::GetTooltipWidget(EditVariable.GetValue(), false);
48   Вызывает InlineEnableToggle->SetToolTip(Tooltip)
52 Операция — NameBox->AddSlot() .AutoWidth() .Padding(0, 0, 3, 0) [ InlineEnableToggle ]
60 Если (FunctionInput->GetInputFunctionCallNode().IsA<UNiagaraNodeAssignment>())
62   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) [ SAssignNew(ParameterTextBlock, SNiagaraParameterNameTextBlock) .EditableTextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterInlineEditableText") .ParameterText_UObject(FunctionInput, &UNiagaraStackEntry::GetDisplayName) .IsReadOnly(FunctionInput->SupportsRename() == false) .IsEnabled(this, &SNiagaraStackFunctionInputName::GetIsEnabled) .IsSelected(this, &SNiagaraStackFunctionInputName::GetIsNameWidgetSelected) .OnTextCommitted(this, &SNiagaraStackFunctionInputName::OnNameTextCommitted) .HighlightText_UObject(InStackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ToolTipText(this, &SNiagaraStackFunctionInputName::GetToolTipText) ]
76 Иначе
78   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) [ SAssignNew(NameTextBlock, SInlineEditableTextBlock) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterInlineEditableText") .Text_UObject(FunctionInput, &UNiagaraStackEntry::GetDisplayName) .IsReadOnly(this, &SNiagaraStackFunctionInputName::GetIsNameReadOnly) .IsEnabled(this, &SNiagaraStackFunctionInputName::GetIsEnabled) .IsSelected(this, &SNiagaraStackFunctionInputName::GetIsNameWidgetSelected) .OnTextCommitted(this, &SNiagaraStackFunctionInputName::OnNameTextCommitted) .HighlightText_UObject(InStackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ToolTipText(this, &SNiagaraStackFunctionInputName::GetToolTipText) ]
93 Если (FunctionInput->GetInputType().IsStatic())
95   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .ToolTipText(LOCTEXT("TypeModifierTooltip", "This variable is Static and cannot be changed at runtime, or linked to any\n dynamic attributes. Static variables can be used to reduce script instructions & memory.")) .Padding(3, 2, 1, 2) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.StaticInputIcon")) ] ]
```

<a id="sym-402055"></a>

## SNiagaraStackFunctionInputName::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 112 · function

```
void SNiagaraStackFunctionInputName::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 112–127

```
114 Если (FunctionInput->GetIsRenamePending())
116   Если (NameTextBlock.IsValid())
118     Вызывает NameTextBlock->EnterEditingMode()
120   Иначе
120     Если (ParameterTextBlock.IsValid())
122       Вызывает ParameterTextBlock->EnterEditingMode()
124   Вызывает FunctionInput->SetIsRenamePending(false)
126 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-402056"></a>

## SNiagaraStackFunctionInputName::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 129 · function

```
void SNiagaraStackFunctionInputName::FillRowContextMenu(class FMenuBuilder & MenuBuilder)
```

AST · строки 129–243

```
131 Если (FunctionInput->GetInputFunctionCallNode().IsA<UNiagaraNodeAssignment>())
133   Вызывает MenuBuilder.BeginSection("Parameter", LOCTEXT("ParameterHeader", "Parameter"))
135   Объявляет — TAttribute<FText> CopyReferenceToolTip;
136   Вызывает CopyReferenceToolTip.Bind(this, &SNiagaraStackFunctionInputName::GetCopyParameterReferenceToolTip)
137   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyParameterReference", "Copy Reference"), CopyReferenceToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnCopyParameterReference), FCanExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::CanCopyParameterReference)))
145   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespace", "Namespace"), LOCTEXT("ChangeNamespaceToolTip", "Select a new namespace for the selected parameter."), FNewMenuDelegate::CreateSP(this, &SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu))
150   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeNamespaceModifier", "Namespace Modifier"), LOCTEXT("ChangeNamespaceModifierToolTip", "Edit the namespace modifier for the selected parameter."), FNewMenuDelegate::CreateSP(this, &SNiagaraStackFunctionInputName::GetChangeNamespaceModifierSubMenu))
155   Если (FunctionInput->CanDeleteInput())
157     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteInput", "Remove this parameter"), LOCTEXT("DeleteInputToolTip", "Remove this parameter from set parameters node."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::DeleteInput), FNiagaraMenuAction_Generic::FCanExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::CanDeleteInput)))
166   Вызывает MenuBuilder.EndSection()
170 Объявляет — TArray<FNiagaraStackFunctionInputActions> CustomActions = FunctionInput->GetCustomActions();
171 Если (CustomActions.Num() > 0)
173   Вызывает MenuBuilder.BeginSection("InputActions", LOCTEXT("InputActions", "Input Actions"))
174   Перебор — for (const FNiagaraStackFunctionInputActions& Action : CustomActions)
176     Вызывает MenuBuilder.AddMenuEntry(Action.Label, Action.ToolTip, FSlateIcon(), FUIAction(Action.ExecuteAction))
178   Вызывает MenuBuilder.EndSection()
182 Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic && GbEnableExperimentalInlineDynamicInputs)
184   Вызывает MenuBuilder.BeginSection("View", LOCTEXT("ViewHeader", "View"))
186   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseDefaultDisplay", "Use Default Display"), LOCTEXT("UseDefaultDisplayToolTip", "Use the default multi-row tree view display for this input."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetUseDefaultDisplay), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SNiagaraStackFunctionInputName::GetUseDefaultDisplayCheckboxState)), NAME_None, EUserInterfaceActionType::RadioButton)
197   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseInlineExpressionDisplay", "Use Inline Expression Display"), LOCTEXT("UseInlineExpressionDisplayToolTip", "Change the format of this input value to display inputs as an editable inline expression."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetUseInlineExpressionDisplay), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SNiagaraStackFunctionInputName::GetUseInlineExpressionDisplayCheckboxState)), NAME_None, EUserInterfaceActionType::RadioButton)
208   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseInlineHorizontalGraphDisplay", "Use Inline Horizontal Graph Display"), LOCTEXT("UseInlineHorizontalGraphDisplayToolTip", "Change the format of this input value to display dynamic inputs as a horizontal inline graph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetUseInlineHorizontalGraphDisplay), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SNiagaraStackFunctionInputName::GetUseInlineHorizontalGraphDisplayCheckboxState)), NAME_None, EUserInterfaceActionType::RadioButton)
219   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseInlineVerticalGraphDisplay", "Use Inline Vertical Graph Display"), LOCTEXT("UseInlineVerticalGraphDisplayToolTip", "Change the format of this input value to display dynamic inputs as a vertical inline graph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetUseInlineVerticalGraphDisplay), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SNiagaraStackFunctionInputName::GetUseInlineVerticalGraphDisplayCheckboxState)), NAME_None, EUserInterfaceActionType::RadioButton)
230   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseInlineHybridGraphDisplay", "Use Inline Hybrid Graph Display"), LOCTEXT("UseInlineHybridGraphDisplayToolTip", "Change the format of this input value to display dynamic inputs as a hybrid inline graph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetUseInlineHybridGraphDisplay), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SNiagaraStackFunctionInputName::GetUseInlineHybridGraphDisplayCheckboxState)), NAME_None, EUserInterfaceActionType::RadioButton)
241   Вызывает MenuBuilder.EndSection()
```

<a id="sym-402057"></a>

## SNiagaraStackFunctionInputName::OnRequestReconstructRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 245 · function

```
FSimpleMulticastDelegate & SNiagaraStackFunctionInputName::OnRequestReconstructRow()
```

Границы Ctags · строки 245–248

```
247 Возвращает OnRequestReconstructRowDelegate
```

<a id="sym-402058"></a>

## SNiagaraStackFunctionInputName::GetEditConditionCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 250 · function

```
EVisibility SNiagaraStackFunctionInputName::GetEditConditionCheckBoxVisibility() const
```

AST · строки 250–253

```
252 Возвращает FunctionInput->GetHasEditCondition() && FunctionInput->GetShowEditConditionInline() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402059"></a>

## SNiagaraStackFunctionInputName::GetEditConditionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 255 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetEditConditionCheckState() const
```

AST · строки 255–258

```
257 Возвращает FunctionInput->GetHasEditCondition() && FunctionInput->GetEditConditionEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402060"></a>

## SNiagaraStackFunctionInputName::OnEditConditionCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 260 · function

```
void SNiagaraStackFunctionInputName::OnEditConditionCheckStateChanged(ECheckBoxState InCheckState)
```

Передаёт управление FunctionInput->SetEditConditionEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает FunctionInput->SetEditConditionEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-402061"></a>

## SNiagaraStackFunctionInputName::GetIsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 265 · function

```
bool SNiagaraStackFunctionInputName::GetIsNameReadOnly() const
```

AST · строки 265–268

```
267 Возвращает FunctionInput->SupportsRename() == false
```

<a id="sym-402062"></a>

## SNiagaraStackFunctionInputName::GetIsNameWidgetSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 270 · function

```
bool SNiagaraStackFunctionInputName::GetIsNameWidgetSelected() const
```

Возвращает результат IsSelected.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает IsSelected.Get()
```

<a id="sym-402063"></a>

## SNiagaraStackFunctionInputName::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 275 · function

```
bool SNiagaraStackFunctionInputName::GetIsEnabled() const
```

AST · строки 275–278

```
277 Возвращает FunctionInput->GetOwnerIsEnabled() && (FunctionInput->GetHasEditCondition() == false || FunctionInput->GetEditConditionEnabled())
```

<a id="sym-402064"></a>

## SNiagaraStackFunctionInputName::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 280 · function

```
FText SNiagaraStackFunctionInputName::GetToolTipText() const
```

AST · строки 280–289

```
284 Если (FunctionInput->IsFinalized())
286   Возвращает FText()
288 Возвращает FunctionInput->GetTooltipText()
```

<a id="sym-402065"></a>

## SNiagaraStackFunctionInputName::OnNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 291 · function

```
void SNiagaraStackFunctionInputName::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

Передаёт управление FunctionInput->OnRenamed с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает FunctionInput->OnRenamed(InText)
```

<a id="sym-402066"></a>

## SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 296 · function

```
void SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 296–318

```
298 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
300 Объявляет — TArray<FName> NamespacesForWriteParameters;
301 Вызывает FunctionInput->GetNamespacesForNewWriteParameters(NamespacesForWriteParameters)
303 Объявляет — TArray<FNiagaraParameterUtilities::FChangeNamespaceMenuData> MenuData;
304 Вызывает FNiagaraParameterUtilities::GetChangeNamespaceMenuData(*FunctionInput->GetDisplayName().ToString(), FNiagaraParameterUtilities::EParameterContext::System, MenuData)
305 Перебор — for (const FNiagaraParameterUtilities::FChangeNamespaceMenuData& MenuDataItem : MenuData)
307   Если (MenuDataItem.Metadata.Namespaces.Num() == 1 && NamespacesForWriteParameters.Contains(MenuDataItem.Metadata.Namespaces[0]))
309     Объявляет — bool bCanChange = MenuDataItem.bCanChange;
310     Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnChangeNamespace, MenuDataItem.Metadata), FCanExecuteAction::CreateLambda([bCanChange]() { return bCanChange; }));
314     Объявляет — TSharedRef<SWidget> MenuItemWidget = FNiagaraParameterUtilities::CreateNamespaceMenuItemWidget(MenuDataItem.NamespaceParameterName, MenuDataItem.CanChangeToolTip);
315     Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget, NAME_None, MenuDataItem.CanChangeToolTip)
```

<a id="sym-402067"></a>

## SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu::__anone4d5bf980102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 312 · function

```
SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu::__anone4d5bf980102()
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [bCanChange]
312 Возвращает bCanChange
```

<a id="sym-402068"></a>

## SNiagaraStackFunctionInputName::OnChangeNamespace

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 320 · function

```
void SNiagaraStackFunctionInputName::OnChangeNamespace(FNiagaraNamespaceMetadata Metadata)
```

AST · строки 320–329

```
322 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
323 Объявляет — FName NewName = FNiagaraParameterUtilities::ChangeNamespace(InputParameterName, Metadata);
324 Если (NewName != NAME_None)
326   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeNamespaceTransaction", "Change namespace"));
327   Вызывает FunctionInput->OnRenamed(FText::FromName(NewName))
```

<a id="sym-402069"></a>

## SNiagaraStackFunctionInputName::GetChangeNamespaceModifierSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 331 · function

```
void SNiagaraStackFunctionInputName::GetChangeNamespaceModifierSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 331–368

```
333 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
334 Объявляет — TArray<FName> OptionalNamespaceModifiers;
335 Вызывает FNiagaraParameterUtilities::GetOptionalNamespaceModifiers(InputParameterName, FNiagaraParameterUtilities::EParameterContext::System, OptionalNamespaceModifiers)
336 Перебор — for (FName OptionalNamespaceModifier : OptionalNamespaceModifiers)
338   Объявляет — TAttribute<FText> SetToolTip;
339   Вызывает SetToolTip.Bind(TAttribute<FText>::FGetter::CreateSP(this, &SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip, OptionalNamespaceModifier))
340   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(OptionalNamespaceModifier), SetToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetNamespaceModifier, OptionalNamespaceModifier), FCanExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::CanSetNamespaceModifier, OptionalNamespaceModifier)))
349 Объявляет — TAttribute<FText> SetCustomToolTip;
350 Вызывает SetCustomToolTip.Bind(TAttribute<FText>::FGetter::CreateSP(this, &SNiagaraStackFunctionInputName::GetSetCustomNamespaceModifierToolTip))
351 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomNamespaceModifier", "Custom..."), SetCustomToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetCustomNamespaceModifier), FCanExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::CanSetCustomNamespaceModifier)))
359 Объявляет — TAttribute<FText> SetNoneToolTip;
360 Вызывает SetNoneToolTip.Bind(TAttribute<FText>::FGetter::CreateSP(this, &SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip, FName(NAME_None)))
361 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoneNamespaceModifier", "Clear"), SetNoneToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::OnSetNamespaceModifier, FName(NAME_None)), FCanExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputName::CanSetNamespaceModifier, FName(NAME_None))))
```

<a id="sym-402070"></a>

## SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 370 · function

```
FText SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip(FName NamespaceModifier) const
```

AST · строки 370–376

```
372 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
373 Объявляет — FText AddMessage;
374 Вызывает FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(InputParameterName, NamespaceModifier, AddMessage)
375 Возвращает AddMessage
```

<a id="sym-402071"></a>

## SNiagaraStackFunctionInputName::CanSetNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 378 · function

```
bool SNiagaraStackFunctionInputName::CanSetNamespaceModifier(FName NamespaceModifier) const
```

AST · строки 378–383

```
380 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
381 Объявляет — FText Unused;
382 Возвращает FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(InputParameterName, NamespaceModifier, Unused)
```

<a id="sym-402072"></a>

## SNiagaraStackFunctionInputName::OnSetNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 385 · function

```
void SNiagaraStackFunctionInputName::OnSetNamespaceModifier(FName NamespaceModifier)
```

AST · строки 385–394

```
387 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
388 Объявляет — FName NewName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(InputParameterName, NamespaceModifier);
389 Если (NewName != NAME_None)
391   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNamespaceModifierTransaction", "Add namespace modifier."));
392   Вызывает FunctionInput->OnRenamed(FText::FromName(NewName))
```

<a id="sym-402073"></a>

## SNiagaraStackFunctionInputName::GetSetCustomNamespaceModifierToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 396 · function

```
FText SNiagaraStackFunctionInputName::GetSetCustomNamespaceModifierToolTip() const
```

AST · строки 396–402

```
398 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
399 Объявляет — FText AddMessage;
400 Вызывает FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(InputParameterName, AddMessage)
401 Возвращает AddMessage
```

<a id="sym-402074"></a>

## SNiagaraStackFunctionInputName::CanSetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 404 · function

```
bool SNiagaraStackFunctionInputName::CanSetCustomNamespaceModifier() const
```

AST · строки 404–409

```
406 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
407 Объявляет — FText Unused;
408 Возвращает FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(InputParameterName, Unused)
```

<a id="sym-402075"></a>

## SNiagaraStackFunctionInputName::OnSetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 411 · function

```
void SNiagaraStackFunctionInputName::OnSetCustomNamespaceModifier()
```

AST · строки 411–427

```
413 Объявляет — FName InputParameterName = *FunctionInput->GetDisplayName().ToString();
414 Объявляет — FName NewName = FNiagaraParameterUtilities::SetCustomNamespaceModifier(InputParameterName);
415 Если (NewName != NAME_None)
417   Если (NewName != InputParameterName)
419     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNamespaceModifierTransaction", "Add namespace modifier."));
420     Вызывает FunctionInput->OnRenamed(FText::FromName(NewName))
422   Если (ParameterTextBlock.IsValid())
424     Вызывает ParameterTextBlock->EnterNamespaceModifierEditingMode()
```

<a id="sym-402076"></a>

## SNiagaraStackFunctionInputName::GetCopyParameterReferenceToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 429 · function

```
FText SNiagaraStackFunctionInputName::GetCopyParameterReferenceToolTip() const
```

Возвращает результат LOCTEXT с аргументами "CopyReferenceToolTip", "Copy a string reference for this parameter to the clipboard.\nThis reference can be used in expressions and custom HLSL nodes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает LOCTEXT("CopyReferenceToolTip", "Copy a string reference for this parameter to the clipboard.\nThis reference can be used in expressions and custom HLSL nodes.")
```

<a id="sym-402077"></a>

## SNiagaraStackFunctionInputName::CanCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 434 · function

```
bool SNiagaraStackFunctionInputName::CanCopyParameterReference() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 434–437

```
436 Возвращает true
```

<a id="sym-402078"></a>

## SNiagaraStackFunctionInputName::OnCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 439 · function

```
void SNiagaraStackFunctionInputName::OnCopyParameterReference()
```

AST · строки 439–442

```
441 Вызывает FPlatformApplicationMisc::ClipboardCopy(*FunctionInput->GetDisplayName().ToString())
```

<a id="sym-402079"></a>

## SNiagaraStackFunctionInputName::GetUseDefaultDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 444 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseDefaultDisplayCheckboxState() const
```

AST · строки 444–447

```
446 Возвращает FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::None ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402080"></a>

## SNiagaraStackFunctionInputName::OnSetUseDefaultDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 449 · function

```
void SNiagaraStackFunctionInputName::OnSetUseDefaultDisplay()
```

AST · строки 449–453

```
451 Вызывает FunctionInput->SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode::None)
452 Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402081"></a>

## SNiagaraStackFunctionInputName::GetUseInlineExpressionDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 455 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineExpressionDisplayCheckboxState() const
```

AST · строки 455–458

```
457 Возвращает FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::Expression ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402082"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineExpressionDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 460 · function

```
void SNiagaraStackFunctionInputName::OnSetUseInlineExpressionDisplay()
```

AST · строки 460–464

```
462 Вызывает FunctionInput->SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode::Expression)
463 Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402083"></a>

## SNiagaraStackFunctionInputName::GetUseInlineHorizontalGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 466 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineHorizontalGraphDisplayCheckboxState() const
```

AST · строки 466–469

```
468 Возвращает FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHorizontal ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402084"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineHorizontalGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 471 · function

```
void SNiagaraStackFunctionInputName::OnSetUseInlineHorizontalGraphDisplay()
```

AST · строки 471–475

```
473 Вызывает FunctionInput->SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode::GraphHorizontal)
474 Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402085"></a>

## SNiagaraStackFunctionInputName::GetUseInlineVerticalGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 477 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineVerticalGraphDisplayCheckboxState() const
```

AST · строки 477–480

```
479 Возвращает FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphVertical ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402086"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineVerticalGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 482 · function

```
void SNiagaraStackFunctionInputName::OnSetUseInlineVerticalGraphDisplay()
```

AST · строки 482–486

```
484 Вызывает FunctionInput->SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode::GraphVertical)
485 Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402087"></a>

## SNiagaraStackFunctionInputName::GetUseInlineHybridGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 488 · function

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineHybridGraphDisplayCheckboxState() const
```

AST · строки 488–491

```
490 Возвращает FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHybrid ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402088"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineHybridGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 493 · function

```
void SNiagaraStackFunctionInputName::OnSetUseInlineHybridGraphDisplay()
```

AST · строки 493–497

```
495 Вызывает FunctionInput->SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode::GraphHybrid)
496 Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402089"></a>

## SNiagaraStackFunctionInputName::InputStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.cpp, строка 499 · function

```
void SNiagaraStackFunctionInputName::InputStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 499–505

```
501 Если (FunctionInput != nullptr && FunctionInput->IsFinalized() == false && FunctionInput->GetInlineDisplayMode() != ENiagaraStackEntryInlineDisplayMode::None)
503   Вызывает OnRequestReconstructRowDelegate.Broadcast()
```

<a id="sym-402090"></a>

## SNiagaraStackFunctionInputName::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 17 · function

```
SNiagaraStackFunctionInputName::SLATE_BEGIN_ARGS(SNiagaraStackFunctionInputName)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-402091"></a>

## SNiagaraStackFunctionInputName::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 18 · prototype

```
SNiagaraStackFunctionInputName::SLATE_ATTRIBUTE(bool,IsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-402092"></a>

## SNiagaraStackFunctionInputName::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 19 · prototype

```
SNiagaraStackFunctionInputName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402093"></a>

## SNiagaraStackFunctionInputName::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 21 · prototype

```
void SNiagaraStackFunctionInputName::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402054)

<a id="sym-402094"></a>

## SNiagaraStackFunctionInputName::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 23 · prototype

```
void SNiagaraStackFunctionInputName::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0403.md#sym-402055)

<a id="sym-402095"></a>

## SNiagaraStackFunctionInputName::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 25 · prototype

```
void SNiagaraStackFunctionInputName::FillRowContextMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0403.md#sym-402056)

<a id="sym-402096"></a>

## SNiagaraStackFunctionInputName::OnRequestReconstructRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 27 · prototype

```
FSimpleMulticastDelegate & SNiagaraStackFunctionInputName::OnRequestReconstructRow()
```

[Разбор связанной реализации](symbols-0403.md#sym-402057)

<a id="sym-402097"></a>

## SNiagaraStackFunctionInputName::GetEditConditionCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 30 · prototype

```
EVisibility SNiagaraStackFunctionInputName::GetEditConditionCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402058)

<a id="sym-402098"></a>

## SNiagaraStackFunctionInputName::GetEditConditionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 32 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetEditConditionCheckState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402059)

<a id="sym-402099"></a>

## SNiagaraStackFunctionInputName::OnEditConditionCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 34 · prototype

```
void SNiagaraStackFunctionInputName::OnEditConditionCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0403.md#sym-402060)

<a id="sym-402100"></a>

## SNiagaraStackFunctionInputName::GetIsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 36 · prototype

```
bool SNiagaraStackFunctionInputName::GetIsNameReadOnly() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402061)

<a id="sym-402101"></a>

## SNiagaraStackFunctionInputName::GetIsNameWidgetSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 38 · prototype

```
bool SNiagaraStackFunctionInputName::GetIsNameWidgetSelected() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402062)

<a id="sym-402102"></a>

## SNiagaraStackFunctionInputName::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 40 · prototype

```
bool SNiagaraStackFunctionInputName::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402063)

<a id="sym-402103"></a>

## SNiagaraStackFunctionInputName::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 42 · prototype

```
FText SNiagaraStackFunctionInputName::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402064)

<a id="sym-402104"></a>

## SNiagaraStackFunctionInputName::OnNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 44 · prototype

```
void SNiagaraStackFunctionInputName::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0403.md#sym-402065)

<a id="sym-402105"></a>

## SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 46 · prototype

```
void SNiagaraStackFunctionInputName::GetChangeNamespaceSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0403.md#sym-402066)

<a id="sym-402106"></a>

## SNiagaraStackFunctionInputName::OnChangeNamespace

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 47 · prototype

```
void SNiagaraStackFunctionInputName::OnChangeNamespace(FNiagaraNamespaceMetadata Metadata)
```

[Разбор связанной реализации](symbols-0403.md#sym-402068)

<a id="sym-402107"></a>

## SNiagaraStackFunctionInputName::GetChangeNamespaceModifierSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 49 · prototype

```
void SNiagaraStackFunctionInputName::GetChangeNamespaceModifierSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0403.md#sym-402069)

<a id="sym-402108"></a>

## SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 51 · prototype

```
FText SNiagaraStackFunctionInputName::GetSetNamespaceModifierToolTip(FName InNamespaceModifier) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402070)

<a id="sym-402109"></a>

## SNiagaraStackFunctionInputName::CanSetNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 52 · prototype

```
bool SNiagaraStackFunctionInputName::CanSetNamespaceModifier(FName InNamespaceModifier) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402071)

<a id="sym-402110"></a>

## SNiagaraStackFunctionInputName::OnSetNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 53 · prototype

```
void SNiagaraStackFunctionInputName::OnSetNamespaceModifier(FName InNamespaceModifier)
```

[Разбор связанной реализации](symbols-0403.md#sym-402072)

<a id="sym-402111"></a>

## SNiagaraStackFunctionInputName::GetSetCustomNamespaceModifierToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 55 · prototype

```
FText SNiagaraStackFunctionInputName::GetSetCustomNamespaceModifierToolTip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402073)

<a id="sym-402112"></a>

## SNiagaraStackFunctionInputName::CanSetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 56 · prototype

```
bool SNiagaraStackFunctionInputName::CanSetCustomNamespaceModifier() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402074)

<a id="sym-402113"></a>

## SNiagaraStackFunctionInputName::OnSetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 57 · prototype

```
void SNiagaraStackFunctionInputName::OnSetCustomNamespaceModifier()
```

[Разбор связанной реализации](symbols-0403.md#sym-402075)

<a id="sym-402114"></a>

## SNiagaraStackFunctionInputName::GetCopyParameterReferenceToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 59 · prototype

```
FText SNiagaraStackFunctionInputName::GetCopyParameterReferenceToolTip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402076)

<a id="sym-402115"></a>

## SNiagaraStackFunctionInputName::CanCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 60 · prototype

```
bool SNiagaraStackFunctionInputName::CanCopyParameterReference() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402077)

<a id="sym-402116"></a>

## SNiagaraStackFunctionInputName::OnCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 61 · prototype

```
void SNiagaraStackFunctionInputName::OnCopyParameterReference()
```

[Разбор связанной реализации](symbols-0403.md#sym-402078)

<a id="sym-402117"></a>

## SNiagaraStackFunctionInputName::GetUseDefaultDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 63 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseDefaultDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402079)

<a id="sym-402118"></a>

## SNiagaraStackFunctionInputName::OnSetUseDefaultDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 64 · prototype

```
void SNiagaraStackFunctionInputName::OnSetUseDefaultDisplay()
```

[Разбор связанной реализации](symbols-0403.md#sym-402080)

<a id="sym-402119"></a>

## SNiagaraStackFunctionInputName::GetUseInlineExpressionDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 66 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineExpressionDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402081)

<a id="sym-402120"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineExpressionDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 67 · prototype

```
void SNiagaraStackFunctionInputName::OnSetUseInlineExpressionDisplay()
```

[Разбор связанной реализации](symbols-0403.md#sym-402082)

<a id="sym-402121"></a>

## SNiagaraStackFunctionInputName::GetUseInlineHorizontalGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 69 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineHorizontalGraphDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402083)

<a id="sym-402122"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineHorizontalGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 70 · prototype

```
void SNiagaraStackFunctionInputName::OnSetUseInlineHorizontalGraphDisplay()
```

[Разбор связанной реализации](symbols-0403.md#sym-402084)

<a id="sym-402123"></a>

## SNiagaraStackFunctionInputName::GetUseInlineVerticalGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 72 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineVerticalGraphDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402085)

<a id="sym-402124"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineVerticalGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 73 · prototype

```
void SNiagaraStackFunctionInputName::OnSetUseInlineVerticalGraphDisplay()
```

[Разбор связанной реализации](symbols-0403.md#sym-402086)

<a id="sym-402125"></a>

## SNiagaraStackFunctionInputName::GetUseInlineHybridGraphDisplayCheckboxState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 75 · prototype

```
ECheckBoxState SNiagaraStackFunctionInputName::GetUseInlineHybridGraphDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402087)

<a id="sym-402126"></a>

## SNiagaraStackFunctionInputName::OnSetUseInlineHybridGraphDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 76 · prototype

```
void SNiagaraStackFunctionInputName::OnSetUseInlineHybridGraphDisplay()
```

[Разбор связанной реализации](symbols-0403.md#sym-402088)

<a id="sym-402127"></a>

## SNiagaraStackFunctionInputName::InputStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputName.h, строка 78 · prototype

```
void SNiagaraStackFunctionInputName::InputStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0403.md#sym-402089)

<a id="sym-402128"></a>

## SNiagaraStackFunctionInputTypeIcon::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 76 · function

```
SNiagaraStackFunctionInputTypeIcon::SLATE_BEGIN_ARGS(SNiagaraStackFunctionInputTypeIcon)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-402129"></a>

## SNiagaraStackFunctionInputTypeIcon::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 77 · function

```
SNiagaraStackFunctionInputTypeIcon::SLATE_END_ARGS()
```

Границы Ctags · строки 77–140

```
81 Объявляет — TSharedRef<SImage> TypePill = SNew(SImage) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(InFunctionInput->GetInputType())) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill"));
85 Объявляет — TSharedPtr<SWidget> TypeContent;
86 Объявляет — UNiagaraStackFunctionInput::EValueMode InputValueMode = InFunctionInput->GetValueMode();
87 Если (InputValueMode == UNiagaraStackFunctionInput::EValueMode::Linked)
90   Записывает в TypeContent значение TypePill
92 Иначе
94   Объявляет — TSharedPtr<SWidget> TypeIcon;
95   Если (InputValueMode == UNiagaraStackFunctionInput::EValueMode::Dynamic)
97     Записывает в TypeIcon значение SNew(SImage) .ColorAndOpacity(FLinearColor::White) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.DynamicInput"))
101   Иначе
103     Записывает в TypeIcon значение SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(InFunctionInput->GetValueMode()))
108   Записывает в TypeContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0) [ TypePill ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 2) [ SNew(SBox) .HeightOverride(TextIconSize) .VAlign(VAlign_Center) [ TypeIcon.ToSharedRef() ] ]
129 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.InputTypeBorder")) .Visibility(EVisibility::Visible) .Padding(2) [ TypeContent.ToSharedRef() ])
137 Вызывает SetToolTipText(FText::Format(LOCTEXT("InputTypeIconToolTipFormat", "Mode: {0}\nType: {1}"), FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(InFunctionInput->GetValueMode()), InFunctionInput->GetInputType().GetNameText()))
```

<a id="sym-402130"></a>

## SNiagaraStackFunctionLinkedSharedButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 146 · function

```
SNiagaraStackFunctionLinkedSharedButton::SLATE_BEGIN_ARGS(SNiagaraStackFunctionLinkedSharedButton)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-402131"></a>

## SNiagaraStackFunctionLinkedSharedButton::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 147 · function

```
SNiagaraStackFunctionLinkedSharedButton::SLATE_END_ARGS()
```

Границы Ctags · строки 147–174

```
151 Объявляет — UNiagaraStackFunctionInput* LinkedFunctionInput = InFunctionInput->GetSharedLinkedValueInput();
152 Если (LinkedFunctionInput == nullptr)
154   Завершает вызов без значения
157 Вызывает SComboButton::Construct(SComboButton::FArguments() .ComboButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FComboButtonStyle>("NiagaraEditor.Stack.CompactComboButtonWithBorder")) .OnGetMenuContent(this, &SNiagaraStackFunctionLinkedSharedButton::GetLinkedSharedActionMenu) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.7f, .3f, 0.7f, 1.0f)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.LinkedSharedIcon")) ])
167 Вызывает SetToolTipText(FText::Format(LOCTEXT("LinkedSharedButtonToolTipFormat", "This input is is linked to a shared parameter {0}.\n" "Edits made here will modify that linked parameter."), FText::FromName(LinkedFunctionInput->GetInputParameterHandle().GetName())))
172 Записывает в FunctionInputWeak значение InFunctionInput
173 Записывает в LinkedFunctionInputWeak значение LinkedFunctionInput
```

<a id="sym-402132"></a>

## SNiagaraStackFunctionLinkedSharedButton::GetLinkedSharedActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 177 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionLinkedSharedButton::GetLinkedSharedActionMenu()
```

AST · строки 177–198

```
179 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
180 Объявляет — UNiagaraStackFunctionInput* LinkedFunctionInput = LinkedFunctionInputWeak.Get();
181 Если (LinkedFunctionInput != nullptr && LinkedFunctionInput->IsFinalized() == false)
183   Вызывает MenuBuilder.BeginSection("LinkedSharedParameterActions", LOCTEXT("LinkedSharedSourceSection", "Linked Shared Parameter Actions"))
185   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GoToLinkedSharedSource", "Go to source parameter"), LOCTEXT("GoToLinkedSharedSourceToolTip", "Selects the set parameters node that last set the shared source parameter."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackFunctionLinkedSharedButton::SelectLinkedSharedSourceModule)))
190   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnlinkFromSharedSource", "Unlink from source parameter."), LOCTEXT("UnlinkFromSharedSourceToolTip", "Unlinks this input from the shared source parameter while preserving the value."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackFunctionLinkedSharedButton::UnlinkFromSharedParameter)))
197 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-402133"></a>

## SNiagaraStackFunctionLinkedSharedButton::SelectLinkedSharedSourceModule

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 200 · function

```
void SNiagaraStackFunctionLinkedSharedButton::SelectLinkedSharedSourceModule()
```

AST · строки 200–208

```
202 Объявляет — UNiagaraStackFunctionInput* LinkedFunctionInput = LinkedFunctionInputWeak.Get();
203 Если (LinkedFunctionInput != nullptr && LinkedFunctionInput->IsFinalized() == false)
205   Вызывает LinkedFunctionInput->GetSystemViewModel()->GetSelectionViewModel()->EmptySelection()
206   Вызывает LinkedFunctionInput->GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(&LinkedFunctionInput->GetInputFunctionCallNode())
```

<a id="sym-402134"></a>

## SNiagaraStackFunctionLinkedSharedButton::UnlinkFromSharedParameter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 210 · function

```
void SNiagaraStackFunctionLinkedSharedButton::UnlinkFromSharedParameter()
```

AST · строки 210–217

```
212 Объявляет — UNiagaraStackFunctionInput* FunctionInput = FunctionInputWeak.Get();
213 Если (FunctionInput != nullptr && FunctionInput->IsFinalized() == false)
215   Вызывает FunctionInput->UnlinkFromSharedParameter()
```

<a id="sym-402135"></a>

## SNiagaraStackFunctionInputValue::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 224 · function

```
void SNiagaraStackFunctionInputValue::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput)
```

AST · строки 224–387

```
226 Записывает в FunctionInput значение InFunctionInput
227 Записывает в LayoutMode значение InArgs._LayoutMode
228 Записывает в CompactActionMenuButtonVisibilityAttribute значение InArgs._CompactActionMenuButtonVisibility
229 Вызывает FunctionInput->OnValueChanged().AddSP(this, &SNiagaraStackFunctionInputValue::OnInputValueChanged)
230 Записывает в SyntaxHighlighter значение FNiagaraHLSLSyntaxHighlighter::Create()
232 Объявляет — TAttribute<bool> EntryIsEnabled;
233 Вызывает EntryIsEnabled.Bind(this, &SNiagaraStackFunctionInputValue::GetEntryEnabled)
234 Вызывает SetEnabled(EntryIsEnabled)
236 Объявляет — TSharedPtr<SHorizontalBox> ChildrenBox;
237 Операция — ChildSlot [ SNew(SNiagaraParameterDropTarget) .TypeToTestAgainst(FunctionInput->GetInputType()) .ExecutionCategory(FunctionInput->GetExecutionCategoryName()) .TargetParameter(FNiagaraVariable(FunctionInput->GetInputType(), FunctionInput->GetInputParameterHandle().GetParameterHandleString())) .DropTargetArgs(SDropTarget::FArguments() .OnAllowDrop(this, &SNiagaraStackFunctionInputValue::OnFunctionInputAllowDrop) .OnDropped(this, &SNiagaraStackFunctionInputValue::OnFunctionInputDrop) .HorizontalImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.DropTarget.BorderHorizontal")) .VerticalImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.DropTarget.BorderVertical")) .IsEnabled_UObject(FunctionInput, &UNiagaraStackEntry::GetOwnerIsEnabled) .bUseAllowDropCache(true) .Content() [ SAssignNew(ChildrenBox, SHorizontalBox) .IsEnabled(this, &SNiagaraStackFunctionInputValue::GetInputEnabled) ]) ]
257 Объявляет — bool bAddIndent = LayoutMode == ELayoutMode::FullRow;
258 Объявляет — bool bAddValue = LayoutMode != ELayoutMode::EditDropDownOnly;
259 Объявляет — bool bAddEditDropDown = LayoutMode == ELayoutMode::FullRow || LayoutMode == ELayoutMode::LinkedInline;
260 Объявляет — bool bAddCompactEditDropdown = LayoutMode == ELayoutMode::CompactInline || LayoutMode == ELayoutMode::EditDropDownOnly;
261 Объявляет — bool bAddResetButtons = LayoutMode == ELayoutMode::FullRow;
264 Если (bAddIndent)
266   Операция — ChildrenBox->AddSlot() .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SNiagaraStackIndent, FunctionInput, ENiagaraStackIndentMode::Value) ]
274 Если (bAddValue)
276   Операция — ChildrenBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ // Value container and widgets. SAssignNew(ValueContainer, SBox) .ToolTipText_UObject(FunctionInput, &UNiagaraStackFunctionInput::GetValueToolTip) [ ConstructValueWidgets() ] ]
288   Записывает в ValueModeForGeneratedWidgets значение FunctionInput->GetValueMode()
290   Если (InArgs._ValueDecorator.Widget != SNullWidget::NullWidget)
292     Операция — ChildrenBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) .AutoWidth() [ InArgs._ValueDecorator.Widget ]
303 Если (bAddEditDropDown)
306   Операция — ChildrenBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SAssignNew(SetFunctionInputButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu) .ContentPadding(FMargin(2)) .Visibility(this, &SNiagaraStackFunctionInputValue::GetDropdownButtonVisibility) .MenuPlacement(MenuPlacement_BelowRightAnchor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) ]
325 Если (bAddResetButtons)
328   Операция — ChildrenBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToolTip", "Reset to the default value")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &SNiagaraStackFunctionInputValue::GetResetButtonVisibility) .OnClicked(this, &SNiagaraStackFunctionInputValue::ResetButtonPressed) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ]
348   Операция — ChildrenBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToBaseToolTip", "Reset this input to the value defined by the parent emitter")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &SNiagaraStackFunctionInputValue::GetResetToBaseButtonVisibility) .OnClicked(this, &SNiagaraStackFunctionInputValue::ResetToBaseButtonPressed) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor(FLinearColor::Green)) ] ]
370 Если (bAddCompactEditDropdown)
372   Операция — ChildrenBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.CompactComboButton") .IsFocusable(false) .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraStackFunctionInputValue::OnGetCompactActionMenu) .Visibility(CompactActionMenuButtonVisibilityAttribute) .MenuPlacement(MenuPlacement_BelowRightAnchor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) ]
```

<a id="sym-402136"></a>

## SNiagaraStackFunctionInputValue::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 389 · function

```
void SNiagaraStackFunctionInputValue::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 389–396

```
391 Если (FunctionInput->GetIsDynamicInputScriptReassignmentPending())
393   Вызывает FunctionInput->SetIsDynamicInputScriptReassignmentPending(false)
394   Вызывает ShowReassignDynamicInputScriptMenu()
```

<a id="sym-402137"></a>

## SNiagaraStackFunctionInputValue::ConstructValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 398 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::ConstructValueWidgets()
```

AST · строки 398–505

```
400 Вызывает DisplayedLocalValueStruct.Reset()
401 Вызывает LocalValueStructParameterEditor.Reset()
402 Вызывает LocalValueStructDetailsView.Reset()
404 Объявляет — TSharedRef<SHorizontalBox> ValueBox = SNew(SHorizontalBox);
406 Объявляет — bool bShowTypeIcon = true;
407 Выбор ветви — switch(FunctionInput->GetValueMode())
409   Ветка UNiagaraStackFunctionInput::EValueMode::Local
410     Вызывает ConstructLocalValueStructWidgets(ValueBox)
411     Записывает в bShowTypeIcon значение false
412     Выходит из ближайшего цикла или switch — break;
414   Ветка UNiagaraStackFunctionInput::EValueMode::Linked
415     Вызывает ConstructLinkedValueWidgets(ValueBox)
416     Выходит из ближайшего цикла или switch — break;
418   Ветка UNiagaraStackFunctionInput::EValueMode::LinkedShared
419     Вызывает ConstructLinkedSharedValueWidgets(ValueBox)
420     Записывает в bShowTypeIcon значение false
421     Выходит из ближайшего цикла или switch — break;
423   Ветка UNiagaraStackFunctionInput::EValueMode::Data
424     Вызывает ConstructTextValueWidgets(ValueBox, TAttribute<FText>::CreateSP(this, &SNiagaraStackFunctionInputValue::GetDataValueText))
425     Выходит из ближайшего цикла или switch — break;
427   Ветка UNiagaraStackFunctionInput::EValueMode::ObjectAsset
428     Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ SNew(SObjectPropertyEntryBox) .AllowedClass(FunctionInput->GetInputType().GetClass()) .ObjectPath_Lambda( [this]() -> FString { UObject* ObjectAsset = FunctionInput->GetObjectAssetValue(); return ObjectAsset ? ObjectAsset->GetPathName() : FString(); } ) .DisplayBrowse(true) .DisplayUseSelected(true) .DisplayThumbnail(true) .EnableContentPicker(true) .OnObjectChanged_Lambda( [this](const FAssetData& AssetData) { FunctionInput->SetObjectAssetValue(AssetData.GetAsset()); } ) ]
452     Выходит из ближайшего цикла или switch — break;
454   Ветка UNiagaraStackFunctionInput::EValueMode::Dynamic
455     Вызывает ConstructDynamicValueWidgets(ValueBox)
456     Выходит из ближайшего цикла или switch — break;
458   Ветка UNiagaraStackFunctionInput::EValueMode::DefaultFunction
459     Вызывает ConstructTextValueWidgets(ValueBox, TAttribute<FText>::CreateSP(this, &SNiagaraStackFunctionInputValue::GetDefaultFunctionText))
460     Выходит из ближайшего цикла или switch — break;
462   Ветка UNiagaraStackFunctionInput::EValueMode::Expression
464     Объявляет — const FEditableTextBoxStyle& TextBoxStyle = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
465     Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ SNew(SBorder) .BorderBackgroundColor(TextBoxStyle.BackgroundColor) .Padding(TextBoxStyle.Padding) .BorderImage(&TextBoxStyle.BackgroundImageNormal) [ SNew(SMultiLineEditableText) .IsReadOnly(false) .Marshaller(SyntaxHighlighter) .AllowMultiLine(false) .Text_UObject(FunctionInput, &UNiagaraStackFunctionInput::GetCustomExpressionText) .OnTextCommitted(this, &SNiagaraStackFunctionInputValue::OnExpressionTextCommitted) ] ]
482     Выходит из ближайшего цикла или switch — break;
485   Ветка UNiagaraStackFunctionInput::EValueMode::InvalidOverride
486     Вызывает ConstructTextValueWidgets(ValueBox, LOCTEXT("InvalidOverrideText", "Invalid Script Value"))
487     Выходит из ближайшего цикла или switch — break;
489   Ветка UNiagaraStackFunctionInput::EValueMode::UnsupportedDefault
490     Вызывает ConstructTextValueWidgets(ValueBox, LOCTEXT("UnsupportedDefault", "Custom Default"))
491     Выходит из ближайшего цикла или switch — break;
494 Если (bShowTypeIcon)
496   Операция — ValueBox->InsertSlot(0) .Padding(0, 0, 3, 0) .AutoWidth() [ SNew(SNiagaraStackFunctionInputTypeIcon, FunctionInput) ]
504 Возвращает ValueBox
```

<a id="sym-402138"></a>

## SNiagaraStackFunctionInputValue::ConstructValueWidgets::__anonff8f84b40102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 436 · function

```
FString SNiagaraStackFunctionInputValue::ConstructValueWidgets::__anonff8f84b40102()
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [this]
437 Объявляет — UObject* ObjectAsset = FunctionInput->GetObjectAssetValue();
438 Возвращает ObjectAsset ? ObjectAsset->GetPathName() : FString()
```

<a id="sym-402139"></a>

## SNiagaraStackFunctionInputValue::ConstructValueWidgets::__anonff8f84b40202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 447 · function

```
SNiagaraStackFunctionInputValue::ConstructValueWidgets::__anonff8f84b40202(const FAssetData& AssetData)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [this]
448 Вызывает FunctionInput->SetObjectAssetValue(AssetData.GetAsset())
```

<a id="sym-402140"></a>

## SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 507 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu()
```

AST · строки 507–538

```
509 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
510 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
512 Объявляет — UNiagaraScript* Script = FunctionInput->GetDynamicInputNode()->FunctionScript;
513 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = Script->GetAllAvailableVersions();
514 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
516   Если (!Version.bIsVisibleInVersionSelector)
518     Переходит к следующей итерации — continue;
520   Объявляет — FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(Version.VersionGuid);
521   Объявляет — bool bIsSelected = FunctionInput->GetDynamicInputNode()->SelectedScriptVersion == Version.VersionGuid;
523   Объявляет — FText Tooltip = LOCTEXT("NiagaraSelectVersion_Tooltip", "Select this version to use for the dynamic input");
524   Если (!ScriptData->VersionChangeDescription.IsEmpty())
526     Записывает в Tooltip значение FText::Format(LOCTEXT("NiagaraSelectVersionChangelist_Tooltip", "Select this version to use for the dynamic input. Change description for this version:\n{0}"), ScriptData->VersionChangeDescription)
529   Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::SwitchToVersion, Version), FCanExecuteAction(), FIsActionChecked::CreateLambda([bIsSelected]() { return bIsSelected; }));
532   Объявляет — FText Format = (Version == Script->GetExposedVersion()) ? FText::FromString("{0}.{1}*") : FText::FromString("{0}.{1}");
533   Объявляет — FText Label = FText::Format(Format, Version.MajorVersion, Version.MinorVersion);
534   Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
537 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-402141"></a>

## SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu::__anonff8f84b40302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 531 · function

```
SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu::__anonff8f84b40302()
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [bIsSelected]
531 Возвращает bIsSelected
```

<a id="sym-402142"></a>

## SNiagaraStackFunctionInputValue::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 540 · function

```
void SNiagaraStackFunctionInputValue::SwitchToVersion(FNiagaraAssetVersion Version)
```

Передаёт управление FunctionInput->ChangeScriptVersion с аргументами Version.VersionGuid. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает FunctionInput->ChangeScriptVersion(Version.VersionGuid)
```

<a id="sym-402143"></a>

## SNiagaraStackFunctionInputValue::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 545 · function

```
FSlateColor SNiagaraStackFunctionInputValue::GetVersionSelectorColor() const
```

AST · строки 545–558

```
547 Объявляет — UNiagaraScript* Script = FunctionInput->GetDynamicInputNode()->FunctionScript;
549 Если (Script && Script->IsVersioningEnabled())
551   Объявляет — FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(FunctionInput->GetDynamicInputNode()->SelectedScriptVersion);
552   Если (ScriptData && ScriptData->Version < Script->GetExposedVersion())
554     Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.IconColor.VersionUpgrade")
557 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.FlatButtonColor")
```

<a id="sym-402144"></a>

## SNiagaraStackFunctionInputValue::SetToLocalValue

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 560 · function

```
void SNiagaraStackFunctionInputValue::SetToLocalValue()
```

AST · строки 560–581

```
562 Если (FunctionInput->GetInputType().IsDataInterface())
564   Вызывает FunctionInput->SetDataInterfaceValue(FunctionInput->GetInputType().GetClass())
566 Иначе
566   Если (FunctionInput->GetInputType().IsUObject() == false)
568     Объявляет — const UScriptStruct* LocalValueStruct = FunctionInput->GetInputType().GetScriptStruct();
569     Если (LocalValueStruct != nullptr)
571       Объявляет — TSharedRef<FStructOnScope> LocalValue = MakeShared<FStructOnScope>(LocalValueStruct);
572       Объявляет — TArray<uint8> DefaultValueData;
573       Вызывает FNiagaraEditorUtilities::GetTypeDefaultValue(FunctionInput->GetInputType(), DefaultValueData)
574       Если (DefaultValueData.Num() == LocalValueStruct->GetStructureSize())
576         Вызывает FMemory::Memcpy(LocalValue->GetStructMemory(), DefaultValueData.GetData(), DefaultValueData.Num())
577         Вызывает FunctionInput->SetLocalValue(LocalValue)
```

<a id="sym-402145"></a>

## SNiagaraStackFunctionInputValue::GetInputEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 583 · function

```
bool SNiagaraStackFunctionInputValue::GetInputEnabled() const
```

AST · строки 583–586

```
585 Возвращает FunctionInput->IsFinalized() == false && (FunctionInput->GetHasEditCondition() == false || FunctionInput->GetEditConditionEnabled())
```

<a id="sym-402146"></a>

## SNiagaraStackFunctionInputValue::GetEntryEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 588 · function

```
bool SNiagaraStackFunctionInputValue::GetEntryEnabled() const
```

AST · строки 588–591

```
590 Возвращает FunctionInput->IsFinalized() == false && FunctionInput->GetIsEnabledAndOwnerIsEnabled()
```

<a id="sym-402147"></a>

## SNiagaraStackFunctionInputValue::ConstructTextValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 593 · function

```
void SNiagaraStackFunctionInputValue::ConstructTextValueWidgets(TSharedRef<SHorizontalBox> & ValueBox,TAttribute<FText> GetText)
```

AST · строки 593–603

```
595 Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(GetText) ]
```

<a id="sym-402148"></a>

## SNiagaraStackFunctionInputValue::ConstructLocalValueStructWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 605 · function

```
void SNiagaraStackFunctionInputValue::ConstructLocalValueStructWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

AST · строки 605–670

```
607 Вызывает LocalValueStructParameterEditor.Reset()
608 Вызывает LocalValueStructDetailsView.Reset()
610 Записывает в DisplayedLocalValueStruct значение MakeShared<FStructOnScope>(FunctionInput->GetInputType().GetStruct())
611 Вызывает FNiagaraEditorUtilities::CopyDataTo(*DisplayedLocalValueStruct.Get(), *FunctionInput->GetLocalValueStruct().Get())
612 Если (DisplayedLocalValueStruct.IsValid())
614   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
615   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(FunctionInput->GetInputType());
616   Если (TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanCreateParameterEditor())
618     Объявляет — TSharedPtr<SNiagaraParameterEditor> ParameterEditor = TypeEditorUtilities->CreateParameterEditor(FunctionInput->GetInputType(), FunctionInput->GetInputDisplayUnit(), FunctionInput->GetInputWidgetCustomization());
619     Если (LayoutMode == ELayoutMode::CompactInline && ParameterEditor->GetMinimumDesiredWidth().IsSet())
621       Вызывает ParameterEditor->SetMinimumDesiredWidth(ParameterEditor->GetMinimumDesiredWidth().GetValue() / 2.0f)
623     Вызывает ParameterEditor->UpdateInternalValueFromStruct(DisplayedLocalValueStruct.ToSharedRef())
624     Вызывает ParameterEditor->SetOnBeginValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraStackFunctionInputValue::ParameterBeginValueChange))
626     Вызывает ParameterEditor->SetOnEndValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraStackFunctionInputValue::ParameterEndValueChange))
628     Вызывает ParameterEditor->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraStackFunctionInputValue::ParameterValueChanged, TWeakPtr<SNiagaraParameterEditor>(ParameterEditor)))
631     Записывает в LocalValueStructParameterEditor значение ParameterEditor
633     Операция — ValueBox->AddSlot() .HAlign(ParameterEditor->GetHorizontalAlignment()) .VAlign(ParameterEditor->GetVerticalAlignment()) .Padding(0) [ ParameterEditor.ToSharedRef() ]
641   Иначе
643     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
646     Объявляет — FDetailsViewArgs Args;
647     Записывает в Args.bUpdatesFromSelection значение false
648     Записывает в Args.bLockable значение false
649     Записывает в Args.bAllowSearch значение false
650     Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
651     Записывает в Args.bHideSelectionTip значение true
653     Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView( Args, FStructureDetailsViewArgs(), nullptr);
658     Вызывает StructureDetailsView->SetStructureData(DisplayedLocalValueStruct)
659     Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &SNiagaraStackFunctionInputValue::ParameterPropertyValueChanged)
661     Записывает в LocalValueStructDetailsView значение StructureDetailsView
663     Операция — ValueBox->AddSlot() .Padding(0) [ StructureDetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-402149"></a>

## SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 672 · function

```
void SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

AST · строки 672–704

```
674 Объявляет — TSharedRef<SWidget> ParameterWidget = SNew(SNiagaraParameterName) .ReadOnlyTextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .ParameterName(this, &SNiagaraStackFunctionInputValue::GetLinkedValueHandleName) .OnDoubleClicked(this, &SNiagaraStackFunctionInputValue::OnLinkedInputDoubleClicked);
679 Объявляет — FNiagaraParameterHandle ParameterHandle = FNiagaraParameterHandle(FunctionInput->GetLinkedParameterValue().GetName());
680 Если (ParameterHandle.IsUserHandle())
682   Объявляет — TArray<FNiagaraVariable> UserParameters;
683   Вызывает FunctionInput->GetSystemViewModel()->GetSystem().GetExposedParameters().GetUserParameters(UserParameters)
684   Объявляет — FNiagaraVariable* MatchingVariable = UserParameters.FindByPredicate([ParameterHandle](const FNiagaraVariable& Variable) { return Variable.GetName().ToString() == ParameterHandle.GetName().ToString(); });
689   Если (MatchingVariable)
691     Объявляет — FText Tooltip = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(*MatchingVariable, FunctionInput->GetSystemViewModel())->Metadata.Description;
692     Если (!Tooltip.IsEmpty())
694       Вызывает ParameterWidget->SetToolTipText(Tooltip)
699 Операция — ValueBox->AddSlot() .Padding(0) [ ParameterWidget ]
```

<a id="sym-402150"></a>

## SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets::__anonff8f84b40402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 685 · function

```
SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets::__anonff8f84b40402(const FNiagaraVariable& Variable)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [ParameterHandle]
686 Возвращает Variable.GetName().ToString() == ParameterHandle.GetName().ToString()
```

<a id="sym-402151"></a>

## SNiagaraStackFunctionInputValue::ConstructLinkedSharedValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 706 · function

```
void SNiagaraStackFunctionInputValue::ConstructLinkedSharedValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

AST · строки 706–726

```
708 Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.5f, 0, 0.5f, 0.2f)) .Padding(0) [ SNew(SNiagaraStackFunctionInputValue, FunctionInput->GetSharedLinkedValueInput()) .LayoutMode(ELayoutMode::LinkedInline) .ValueDecorator() [ SNew(SNiagaraStackFunctionLinkedSharedButton, FunctionInput) .Visibility(this, &SNiagaraStackFunctionInputValue::GetVisibilityForHoverOnlyWidgets) ] ] ]
```

<a id="sym-402152"></a>

## SNiagaraStackFunctionInputValue::ConstructDynamicValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 728 · function

```
void SNiagaraStackFunctionInputValue::ConstructDynamicValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

AST · строки 728–783

```
730 Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .Padding(0) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(this, &SNiagaraStackFunctionInputValue::GetDynamicValueText) .OnDoubleClicked(this, &SNiagaraStackFunctionInputValue::DynamicInputTextDoubleClicked) ]
740 Если (FunctionInput->IsScratchDynamicInput())
742   Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .OnClicked(this, &SNiagaraStackFunctionInputValue::ScratchButtonPressed) .ToolTipText(LOCTEXT("OpenInScratchToolTip", "Open this dynamic input in the scratch pad.")) .ContentPadding(FMargin(1.0f, 0.0f)) .Content() [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("Tab.ScratchPad")) ] ]
758 Иначе
758   Если (FunctionInput->GetDynamicInputNode()->FunctionScript && FunctionInput->GetDynamicInputNode()->FunctionScript->IsVersioningEnabled())
761     Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu) .ContentPadding(FMargin(2)) .ToolTipText(LOCTEXT("VersionTooltip", "Change the version of this module script")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(this, &SNiagaraStackFunctionInputValue::GetVersionSelectorColor) .Text(FEditorFontGlyphs::Random) ] ]
```

<a id="sym-402153"></a>

## SNiagaraStackFunctionInputValue::OnInputValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 785 · function

```
void SNiagaraStackFunctionInputValue::OnInputValueChanged()
```

AST · строки 785–813

```
787 Если (LayoutMode == ELayoutMode::EditDropDownOnly)
789   Завершает вызов без значения
792 Если (ValueModeForGeneratedWidgets == FunctionInput->GetValueMode() && ValueModeForGeneratedWidgets == UNiagaraStackFunctionInput::EValueMode::Local && DisplayedLocalValueStruct.IsValid() && DisplayedLocalValueStruct->GetStruct() == FunctionInput->GetLocalValueStruct()->GetStruct())
797   Вызывает FNiagaraEditorUtilities::CopyDataTo(*DisplayedLocalValueStruct.Get(), *FunctionInput->GetLocalValueStruct().Get())
798   Если (LocalValueStructParameterEditor.IsValid())
800     Вызывает LocalValueStructParameterEditor->UpdateInternalValueFromStruct(DisplayedLocalValueStruct.ToSharedRef())
802   Если (LocalValueStructDetailsView.IsValid())
804     Вызывает LocalValueStructDetailsView->SetStructureData(TSharedPtr<FStructOnScope>())
805     Вызывает LocalValueStructDetailsView->SetStructureData(DisplayedLocalValueStruct)
808 Иначе
810   Вызывает ValueContainer->SetContent(ConstructValueWidgets())
811   Записывает в ValueModeForGeneratedWidgets значение FunctionInput->GetValueMode()
```

<a id="sym-402154"></a>

## SNiagaraStackFunctionInputValue::ParameterBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 815 · function

```
void SNiagaraStackFunctionInputValue::ParameterBeginValueChange()
```

Передаёт управление FunctionInput->NotifyBeginLocalValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает FunctionInput->NotifyBeginLocalValueChange()
```

<a id="sym-402155"></a>

## SNiagaraStackFunctionInputValue::ParameterEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 820 · function

```
void SNiagaraStackFunctionInputValue::ParameterEndValueChange()
```

Передаёт управление FunctionInput->NotifyEndLocalValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает FunctionInput->NotifyEndLocalValueChange()
```

<a id="sym-402156"></a>

## SNiagaraStackFunctionInputValue::ParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 825 · function

```
void SNiagaraStackFunctionInputValue::ParameterValueChanged(TWeakPtr<SNiagaraParameterEditor> ParameterEditor)
```

AST · строки 825–833

```
827 Объявляет — TSharedPtr<SNiagaraParameterEditor> ParameterEditorPinned = ParameterEditor.Pin();
828 Если (ParameterEditorPinned.IsValid())
830   Вызывает ParameterEditorPinned->UpdateStructFromInternalValue(DisplayedLocalValueStruct.ToSharedRef())
831   Вызывает FunctionInput->SetLocalValue(DisplayedLocalValueStruct.ToSharedRef())
```

<a id="sym-402157"></a>

## SNiagaraStackFunctionInputValue::ParameterPropertyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 835 · function

```
void SNiagaraStackFunctionInputValue::ParameterPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 835–838

```
837 Вызывает FunctionInput->SetLocalValue(DisplayedLocalValueStruct.ToSharedRef())
```

<a id="sym-402158"></a>

## SNiagaraStackFunctionInputValue::GetLinkedValueHandleName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 840 · function

```
FName SNiagaraStackFunctionInputValue::GetLinkedValueHandleName() const
```

AST · строки 840–843

```
842 Возвращает FunctionInput->GetLinkedParameterValue().GetName()
```

<a id="sym-402159"></a>

## SNiagaraStackFunctionInputValue::GetDataValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 845 · function

```
FText SNiagaraStackFunctionInputValue::GetDataValueText() const
```

AST · строки 845–855

```
847 Если (FunctionInput->GetDataValueObject() != nullptr)
849   Возвращает FunctionInput->GetInputType().GetClass()->GetDisplayNameText()
851 Иначе
853   Возвращает FText::Format(LOCTEXT("InvalidDataObjectFormat", "{0} (Invalid)"), FunctionInput->GetInputType().GetClass()->GetDisplayNameText())
```

<a id="sym-402160"></a>

## GetDisplayUnitEnum

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 856 · function

```
UEnum * GetDisplayUnitEnum()
```

AST · строки 856–860

```
858 Объявляет — static UEnum* UnitEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/CoreUObject.EUnit"));
859 Возвращает UnitEnum
```

<a id="sym-402161"></a>

## SNiagaraStackFunctionInputValue::GetObjectAssetValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 862 · function

```
FText SNiagaraStackFunctionInputValue::GetObjectAssetValueText() const
```

AST · строки 862–872

```
864 Если (FunctionInput->GetObjectAssetValue() != nullptr)
866   Возвращает FunctionInput->GetInputType().GetClass()->GetDisplayNameText()
868 Иначе
870   Возвращает FText::Format(LOCTEXT("InvalidObjectAssetFormat", "{0} (null)"), FunctionInput->GetInputType().GetClass()->GetDisplayNameText())
```

<a id="sym-402162"></a>

## SNiagaraStackFunctionInputValue::GetDynamicValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 874 · function

```
FText SNiagaraStackFunctionInputValue::GetDynamicValueText() const
```

AST · строки 874–897

```
876 Если (UNiagaraNodeFunctionCall* NodeFunctionCall = FunctionInput->GetDynamicInputNode())
878   Если (!FunctionInput->GetIsExpanded())
880     Объявляет — FText CollapsedText = FunctionInput->GetCollapsedStateText();
881     Если (!CollapsedText.IsEmptyOrWhitespace())
883       Возвращает CollapsedText
886   Объявляет — FString FunctionName = NodeFunctionCall->FunctionScript ? NodeFunctionCall->FunctionScript->GetName() : NodeFunctionCall->Signature.Name.ToString();
887   Объявляет — FText DisplayString = FText::FromString(FName::NameToDisplayString(FunctionName, false));
888   Объявляет — EUnit DisplayUnit = FunctionInput->GetInputDisplayUnit();
889   Если (DisplayUnit != EUnit::Unspecified)
891     Объявляет — UEnum* Enum = GetDisplayUnitEnum();
892     Возвращает FText::Format(FText::FromString("{0} ({1})"), DisplayString, FText::FromString(Enum->GetNameStringByValue(static_cast<int64>(DisplayUnit))))
894   Возвращает DisplayString
896 Возвращает LOCTEXT("InvalidDynamicDisplayName", "(Invalid)")
```

<a id="sym-402163"></a>

## SNiagaraStackFunctionInputValue::GetDefaultFunctionText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 899 · function

```
FText SNiagaraStackFunctionInputValue::GetDefaultFunctionText() const
```

AST · строки 899–909

```
901 Если (FunctionInput->GetDefaultFunctionNode() != nullptr)
903   Возвращает FText::FromString(FName::NameToDisplayString(FunctionInput->GetDefaultFunctionNode()->GetFunctionName(), false))
905 Иначе
907   Возвращает LOCTEXT("InvalidDefaultFunctionDisplayName", "(Invalid)")
```

<a id="sym-402164"></a>

## SNiagaraStackFunctionInputValue::OnExpressionTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 911 · function

```
void SNiagaraStackFunctionInputValue::OnExpressionTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

AST · строки 911–914

```
913 Вызывает FunctionInput->SetCustomExpression(Name.ToString())
```

<a id="sym-402165"></a>

## SNiagaraStackFunctionInputValue::DynamicInputTextDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 916 · function

```
FReply SNiagaraStackFunctionInputValue::DynamicInputTextDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 916–924

```
918 Если (FunctionInput->OpenSourceAsset())
920   Возвращает FReply::Handled()
923 Возвращает FReply::Unhandled()
```

<a id="sym-402166"></a>

## SNiagaraStackFunctionInputValue::OnLinkedInputDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 926 · function

```
FReply SNiagaraStackFunctionInputValue::OnLinkedInputDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 926–955

```
928 Объявляет — FString ParamCollection;
929 Объявляет — FString ParamName;
931 Объявляет — FNiagaraParameterHandle ParameterHandle = FNiagaraParameterHandle(FunctionInput->GetLinkedParameterValue().GetName());
932 Вызывает ParameterHandle.GetName().ToString().Split(TEXT("."), &ParamCollection, &ParamName)
934 Объявляет — TArray<UNiagaraParameterCollection*> AvailableParameterCollections;
935 Вызывает FNiagaraEditorUtilities::GetAvailableParameterCollections(AvailableParameterCollections)
936 Перебор — for (UNiagaraParameterCollection* Collection : AvailableParameterCollections)
938   Если (Collection->GetNamespace() == *ParamCollection)
940     Если (UNiagaraParameterCollectionInstance* NPCInst = FunctionInput->GetSystemViewModel()->GetSystem().GetParameterCollectionOverride(Collection))
943       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NPCInst)
945     Иначе
947       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Collection)
950     Возвращает FReply::Handled()
954 Возвращает FReply::Unhandled()
```

<a id="sym-402167"></a>

## SNiagaraStackFunctionInputValue::CreateCustomNiagaraFunctionInputActionExpander

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 957 · function

```
TSharedRef<SExpanderArrow> SNiagaraStackFunctionInputValue::CreateCustomNiagaraFunctionInputActionExpander(const FCustomExpanderData & ActionMenuData)
```

Возвращает результат SNew с аргументами SNiagaraFunctionInputActionMenuExpander, ActionMenuData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–960

```
959 Возвращает SNew(SNiagaraFunctionInputActionMenuExpander, ActionMenuData)
```

<a id="sym-402168"></a>

## SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 962 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu()
```

AST · строки 962–1030

```
964 Объявляет — SNiagaraFilterBox::FFilterOptions FilterOptions;
965 Вызывает FilterOptions.SetAddLibraryFilter(true)
966 Вызывает FilterOptions.SetAddSourceFilter(true)
968 Вызывает SAssignNew(FilterBox, SNiagaraFilterBox, FilterOptions) .bLibraryOnly(this, &SNiagaraStackFunctionInputValue::GetLibraryOnly) .OnLibraryOnlyChanged(this, &SNiagaraStackFunctionInputValue::SetLibraryOnly) .OnSourceFiltersChanged(this, &SNiagaraStackFunctionInputValue::TriggerRefresh)
973 Объявляет — TSharedRef<SBorder> MenuWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ FilterBox.ToSharedRef() ] +SVerticalBox::Slot() [ SNew(SBox) .WidthOverride(450) .HeightOverride(400) [ SAssignNew(ActionSelector, SNiagaraMenuActionSelector) .Items(CollectActions()) .OnGetCategoriesForItem(this, &SNiagaraStackFunctionInputValue::OnGetCategoriesForItem) .OnGetSectionsForItem(this, &SNiagaraStackFunctionInputValue::OnGetSectionsForItem) .OnCompareSectionsForEquality(this, &SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality) .OnCompareSectionsForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting) .OnCompareCategoriesForEquality(this, &SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting) .OnCompareItemsForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareItemsForSorting) .OnDoesItemMatchFilterText_Static(&FNiagaraEditorUtilities::DoesItemMatchFilterText) .OnGenerateWidgetForSection(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection) .OnGenerateWidgetForCategory(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem) .OnGetItemWeight_Lambda([](const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms) { return FNiagaraEditorUtilities::GetWeightForItem(Item, SNiagaraStackFunctionInputValue::FavoriteActionsProfile, FilterTerms); }) .OnItemActivated(this, &SNiagaraStackFunctionInputValue::OnItemActivated) .AllowMultiselect(false) .OnDoesItemPassCustomFilter(this, &SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter) .ClickActivateMode(EItemSelectorClickActivateMode::SingleClick) .ExpandInitially(false) .OnItemRowHoverEvent(this, &SNiagaraStackFunctionInputValue::OnActionRowHoverEvent) .OnGetSectionData_Lambda([](const ENiagaraMenuSections& Section) { if(Section == ENiagaraMenuSections::Suggested) { return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true); } return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false); }) ] ] ];
1025 Если (SetFunctionInputButton.IsValid())
1027   Вызывает SetFunctionInputButton->SetMenuContentWidgetToFocus(ActionSelector->GetSearchBox())
1029 Возвращает MenuWidget
```

<a id="sym-402169"></a>

## SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu::__anonff8f84b40502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1003 · function

```
SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu::__anonff8f84b40502(const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms)
```

Лямбда AST · строки 1003–1005

```
1002 Захват лямбды — []
1004 Возвращает FNiagaraEditorUtilities::GetWeightForItem(Item, SNiagaraStackFunctionInputValue::FavoriteActionsProfile, FilterTerms)
```

<a id="sym-402170"></a>

## SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu::__anonff8f84b40602

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1013 · function

```
SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu::__anonff8f84b40602(const ENiagaraMenuSections& Section)
```

Лямбда AST · строки 1013–1020

```
1012 Захват лямбды — []
1014 Если (Section == ENiagaraMenuSections::Suggested)
1016   Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true)
1019 Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false)
```

<a id="sym-402171"></a>

## SNiagaraStackFunctionInputValue::OnGetCompactActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1032 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGetCompactActionMenu()
```

AST · строки 1032–1072

```
1034 Если (StackCommandContext.IsValid() == false)
1036   Записывает в StackCommandContext значение MakeShared<FNiagaraStackCommandContext>()
1037   Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
1038   Вызывает SelectedEntries.Add(FunctionInput)
1039   Вызывает StackCommandContext->SetSelectedEntries(SelectedEntries)
1042 Объявляет — FMenuBuilder MenuBuilder(true, StackCommandContext->GetCommands());
1043 Вызывает MenuBuilder.BeginSection("Value", LOCTEXT("ValueHeader", "Value"))
1045 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AssignSubMenu", "Assign..."), LOCTEXT("AssignSubMenuToolTip", "Assign this input a new value..."), FNewMenuDelegate::CreateSP(this, &SNiagaraStackFunctionInputValue::OnFillAssignSubMenu))
1049 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetToDefaultMenuEntry", "Reset to Default"), LOCTEXT("ResetToDefaultMenuEntryToolTip", "Reset this input to the value defined in the script."), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::Reset), FCanExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::CanReset)))
1056 Если (FunctionInput->HasBaseEmitter())
1058   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetToBaseMenuEntry", "Reset to Base"), LOCTEXT("ResetToBaseMenuEntryToolTip", "Reset this input to the value defined in the base emitter."), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::ResetToBase), FCanExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::CanResetToBase)))
1067 Вызывает MenuBuilder.EndSection()
1069 Вызывает StackCommandContext->AddEditMenuItems(MenuBuilder)
1071 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-402172"></a>

## SNiagaraStackFunctionInputValue::OnFillAssignSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1074 · function

```
void SNiagaraStackFunctionInputValue::OnFillAssignSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1074–1077

```
1076 Вызывает MenuBuilder.AddWidget(OnGetAvailableHandleMenu(), FText())
```

<a id="sym-402173"></a>

## SNiagaraStackFunctionInputValue::DynamicInputScriptSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1079 · function

```
void SNiagaraStackFunctionInputValue::DynamicInputScriptSelected(UNiagaraScript * DynamicInputScript)
```

Передаёт управление FunctionInput->SetDynamicInput с аргументами DynamicInputScript. Сам вызов записан как отдельная инструкция.

AST · строки 1079–1082

```
1081 Вызывает FunctionInput->SetDynamicInput(DynamicInputScript)
```

<a id="sym-402174"></a>

## SNiagaraStackFunctionInputValue::CustomExpressionSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1084 · function

```
void SNiagaraStackFunctionInputValue::CustomExpressionSelected()
```

AST · строки 1084–1088

```
1086 Объявляет — FText CustomHLSLComment = LOCTEXT("NewCustomExpressionComment", "Custom HLSL!");
1087 Вызывает FunctionInput->SetCustomExpression(INiagaraHlslTranslator::GetHlslDefaultForType(FunctionInput->GetInputType()) + TEXT(" /* ") + CustomHLSLComment.ToString() + TEXT(" */"))
```

<a id="sym-402175"></a>

## SNiagaraStackFunctionInputValue::CreateScratchSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1090 · function

```
void SNiagaraStackFunctionInputValue::CreateScratchSelected()
```

Передаёт управление FunctionInput->SetScratch без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1090–1093

```
1092 Вызывает FunctionInput->SetScratch()
```

<a id="sym-402176"></a>

## SNiagaraStackFunctionInputValue::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1095 · function

```
void SNiagaraStackFunctionInputValue::ParameterSelected(FNiagaraVariableBase Parameter)
```

Передаёт управление FunctionInput->SetLinkedParameterValue с аргументами Parameter. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1098

```
1097 Вызывает FunctionInput->SetLinkedParameterValue(Parameter)
```

<a id="sym-402177"></a>

## SNiagaraStackFunctionInputValue::ParameterWithConversionSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1100 · function

```
void SNiagaraStackFunctionInputValue::ParameterWithConversionSelected(FNiagaraVariableBase Parameter,UNiagaraScript * ConversionScript)
```

Передаёт управление FunctionInput->SetLinkedParameterValueViaConversionScript с аргументами Parameter, *ConversionScript. Сам вызов записан как отдельная инструкция.

AST · строки 1100–1103

```
1102 Вызывает FunctionInput->SetLinkedParameterValueViaConversionScript(Parameter, *ConversionScript)
```

<a id="sym-402178"></a>

## SNiagaraStackFunctionInputValue::GetResetButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1105 · function

```
EVisibility SNiagaraStackFunctionInputValue::GetResetButtonVisibility() const
```

AST · строки 1105–1108

```
1107 Возвращает FunctionInput->CanReset() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-402179"></a>

## SNiagaraStackFunctionInputValue::GetDropdownButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1110 · function

```
EVisibility SNiagaraStackFunctionInputValue::GetDropdownButtonVisibility() const
```

AST · строки 1110–1120

```
1112 Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::LinkedShared)
1114   Возвращает EVisibility::Collapsed
1116 Иначе
1118   Возвращает FunctionInput->IsStaticParameter() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-402180"></a>

## SNiagaraStackFunctionInputValue::ResetButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1122 · function

```
FReply SNiagaraStackFunctionInputValue::ResetButtonPressed() const
```

AST · строки 1122–1126

```
1124 Вызывает FunctionInput->Reset()
1125 Возвращает FReply::Handled()
```

<a id="sym-402181"></a>

## SNiagaraStackFunctionInputValue::GetResetToBaseButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1128 · function

```
EVisibility SNiagaraStackFunctionInputValue::GetResetToBaseButtonVisibility() const
```

AST · строки 1128–1138

```
1130 Если (FunctionInput->HasBaseEmitter() && FunctionInput->GetEmitterViewModel().IsValid())
1132   Возвращает FunctionInput->CanResetToBase() ? EVisibility::Visible : EVisibility::Hidden
1134 Иначе
1136   Возвращает EVisibility::Collapsed
```

<a id="sym-402182"></a>

## SNiagaraStackFunctionInputValue::ResetToBaseButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1140 · function

```
FReply SNiagaraStackFunctionInputValue::ResetToBaseButtonPressed() const
```

AST · строки 1140–1144

```
1142 Вызывает FunctionInput->ResetToBase()
1143 Возвращает FReply::Handled()
```

<a id="sym-402183"></a>

## SNiagaraStackFunctionInputValue::OnFunctionInputDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1146 · function

```
FReply SNiagaraStackFunctionInputValue::OnFunctionInputDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1146–1176

```
1148 Объявляет — TSharedPtr<FNiagaraParameterDragOperation> InputDragDropOperation = InDragDropEvent.GetOperationAs<FNiagaraParameterDragOperation>();
1149 Если (InputDragDropOperation)
1151   Объявляет — TSharedPtr<FNiagaraParameterAction> Action = StaticCastSharedPtr<FNiagaraParameterAction>(InputDragDropOperation->GetSourceAction());
1152   Если (Action.IsValid())
1154     Объявляет — FNiagaraTypeDefinition FromType = Action->GetParameter().GetType();
1155     Объявляет — FNiagaraTypeDefinition ToType = FunctionInput->GetInputType();
1156     Если (FNiagaraEditorUtilities::AreTypesAssignable(FromType, ToType))
1159       Вызывает FunctionInput->SetLinkedParameterValue(Action->GetParameter())
1160       Возвращает FReply::Handled()
1162     Иначе
1165       Объявляет — TArray<UNiagaraScript*> ConversionScripts = FunctionInput->GetPossibleConversionScripts(FromType);
1166       Если (ConversionScripts.Num() > 0)
1168         Вызывает FunctionInput->SetLinkedParameterValueViaConversionScript(Action->GetParameter(), *ConversionScripts[0])
1169         Возвращает FReply::Handled()
1175 Возвращает FReply::Unhandled()
```

<a id="sym-402184"></a>

## SNiagaraStackFunctionInputValue::OnFunctionInputAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1178 · function

```
bool SNiagaraStackFunctionInputValue::OnFunctionInputAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 1178–1206

```
1180 Если (FunctionInput && DragDropOperation->IsOfType<FNiagaraParameterDragOperation>())
1182   Если (FunctionInput->IsStaticParameter())
1184     Возвращает false
1187   Объявляет — TSharedPtr<FNiagaraParameterDragOperation> InputDragDropOperation = StaticCastSharedPtr<FNiagaraParameterDragOperation>(DragDropOperation);
1188   Объявляет — TSharedPtr<FNiagaraParameterAction> Action = StaticCastSharedPtr<FNiagaraParameterAction>(InputDragDropOperation->GetSourceAction());
1189   Объявляет — bool bAllowedInExecutionCategory = FNiagaraStackGraphUtilities::ParameterAllowedInExecutionCategory(Action->GetParameter().GetName(), FunctionInput->GetExecutionCategoryName());
1190   Объявляет — FNiagaraTypeDefinition DropType = Action->GetParameter().GetType();
1193   Если (bAllowedInExecutionCategory && FNiagaraEditorUtilities::AreTypesAssignable(DropType, FunctionInput->GetInputType()))
1195     Возвращает true
1199   Если (bAllowedInExecutionCategory && FunctionInput->GetPossibleConversionScripts(DropType).Num() > 0)
1201     Возвращает true
1205 Возвращает false
```

<a id="sym-402185"></a>

## ReassignDynamicInputScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1208 · function

```
void ReassignDynamicInputScript(UNiagaraStackFunctionInput * FunctionInput,UNiagaraScript * NewDynamicInputScript)
```

Передаёт управление FunctionInput->ReassignDynamicInputScript с аргументами NewDynamicInputScript. Сам вызов записан как отдельная инструкция.

AST · строки 1208–1211

```
1210 Вызывает FunctionInput->ReassignDynamicInputScript(NewDynamicInputScript)
```

<a id="sym-402186"></a>

## SNiagaraStackFunctionInputValue::CollectDynamicInputActionsForReassign

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1213 · function

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackFunctionInputValue::CollectDynamicInputActionsForReassign() const
```

AST · строки 1213–1257

```
1215 Объявляет — TArray<TSharedPtr<FNiagaraMenuAction_Generic>> DynamicInputActions;
1217 Объявляет — const FText CategoryName = LOCTEXT("DynamicInputValueCategory", "Dynamic Inputs");
1218 Объявляет — TArray<UNiagaraScript*> DynamicInputScripts;
1219 Вызывает FunctionInput->GetAvailableDynamicInputs(DynamicInputScripts, true)
1221 Объявляет — TSet<UNiagaraScript*> ScratchPadDynamicInputs;
1222 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel : FunctionInput->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetScriptViewModels())
1224   Вызывает ScratchPadDynamicInputs.Add(ScratchPadScriptViewModel->GetOriginalScript())
1227 Перебор — for (UNiagaraScript* DynamicInputScript : DynamicInputScripts)
1229   Объявляет — FVersionedNiagaraScriptData* ScriptData = DynamicInputScript->GetLatestScriptData();
1230   Объявляет — bool bIsInLibrary = ScriptData->LibraryVisibility == ENiagaraScriptLibraryVisibility::Library;
1231   Объявляет — const FText DisplayName = FNiagaraEditorUtilities::FormatScriptName(DynamicInputScript->GetFName(), bIsInLibrary);
1232   Объявляет — const FText Tooltip = FNiagaraEditorUtilities::FormatScriptDescription(ScriptData->Description, FSoftObjectPath(DynamicInputScript), bIsInLibrary);
1233   Объявляет — TTuple<EScriptSource, FText> Source = FNiagaraEditorUtilities::GetScriptSource(FAssetData(DynamicInputScript));
1236   Если (ScratchPadDynamicInputs.Contains(DynamicInputScript))
1238     Записывает в Source значение TTuple<EScriptSource, FText>(EScriptSource::Niagara, FText::FromString("Scratch Pad"))
1239     Записывает в bIsInLibrary значение true
1242   Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
1243   Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(GetPathNameSafe(DynamicInputScript)))
1244   Записывает в FavoritesActionData.bFavoriteByDefault значение ScriptData->bSuggested
1246   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> DynamicInputAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateStatic(&ReassignDynamicInputScript, FunctionInput, DynamicInputScript), DisplayName, {CategoryName.ToString()}, FavoritesActionData, Tooltip, ScriptData->Keywords ));
1250   Записывает в DynamicInputAction->SourceData значение FNiagaraActionSourceData(Source.Key, Source.Value, true)
1251   Записывает в DynamicInputAction->bIsInLibrary значение bIsInLibrary
1253   Вызывает DynamicInputActions.Add(DynamicInputAction)
1256 Возвращает DynamicInputActions
```

<a id="sym-402187"></a>

## SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1259 · function

```
void SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu()
```

AST · строки 1259–1326

```
1261 Объявляет — SNiagaraFilterBox::FFilterOptions FilterOptions;
1262 Вызывает FilterOptions.SetAddLibraryFilter(true)
1263 Вызывает FilterOptions.SetAddSourceFilter(true)
1265 Вызывает SAssignNew(FilterBox, SNiagaraFilterBox, FilterOptions) .bLibraryOnly(this, &SNiagaraStackFunctionInputValue::GetLibraryOnly) .OnLibraryOnlyChanged(this, &SNiagaraStackFunctionInputValue::SetLibraryOnly) .OnSourceFiltersChanged(this, &SNiagaraStackFunctionInputValue::TriggerRefresh)
1270 Объявляет — TSharedRef<SBorder> MenuWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ FilterBox.ToSharedRef() ] +SVerticalBox::Slot() [ SNew(SBox) .WidthOverride(450) .HeightOverride(400) [ SAssignNew(ActionSelector, SNiagaraMenuActionSelector) .Items(CollectDynamicInputActionsForReassign()) .OnGetCategoriesForItem(this, &SNiagaraStackFunctionInputValue::OnGetCategoriesForItem) .OnGetSectionsForItem(this, &SNiagaraStackFunctionInputValue::OnGetSectionsForItem) .OnCompareSectionsForEquality(this, &SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality) .OnCompareSectionsForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting) .OnCompareCategoriesForEquality(this, &SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting) .OnCompareItemsForSorting(this, &SNiagaraStackFunctionInputValue::OnCompareItemsForSorting) .OnDoesItemMatchFilterText_Static(&FNiagaraEditorUtilities::DoesItemMatchFilterText) .OnGenerateWidgetForSection(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection) .OnGenerateWidgetForCategory(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem) .OnGetItemWeight_Lambda([](const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms) { return FNiagaraEditorUtilities::GetWeightForItem(Item, SNiagaraStackFunctionInputValue::FavoriteActionsProfile, FilterTerms); }) .OnItemActivated(this, &SNiagaraStackFunctionInputValue::OnItemActivated) .AllowMultiselect(false) .OnDoesItemPassCustomFilter(this, &SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter) .ClickActivateMode(EItemSelectorClickActivateMode::SingleClick) .ExpandInitially(false) .OnItemRowHoverEvent(this, &SNiagaraStackFunctionInputValue::OnActionRowHoverEvent) .OnGetSectionData_Lambda([](const ENiagaraMenuSections& Section) { if(Section == ENiagaraMenuSections::Suggested) { return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true); } return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false); }) ] ] ];
1322 Объявляет — FGeometry ThisGeometry = GetCachedGeometry();
1323 Объявляет — bool bAutoAdjustForDpiScale = false;
1324 Объявляет — FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition(ThisGeometry.GetLayoutBoundingRect(), MenuWidget->GetDesiredSize(), bAutoAdjustForDpiScale);
1325 Вызывает FSlateApplication::Get().PushMenu(AsShared(), FWidgetPath(), MenuWidget, MenuPosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-402188"></a>

## SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu::__anonff8f84b40702

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1300 · function

```
SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu::__anonff8f84b40702(const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms)
```

Лямбда AST · строки 1300–1302

```
1299 Захват лямбды — []
1301 Возвращает FNiagaraEditorUtilities::GetWeightForItem(Item, SNiagaraStackFunctionInputValue::FavoriteActionsProfile, FilterTerms)
```

<a id="sym-402189"></a>

## SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu::__anonff8f84b40802

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1310 · function

```
SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu::__anonff8f84b40802(const ENiagaraMenuSections& Section)
```

Лямбда AST · строки 1310–1317

```
1309 Захват лямбды — []
1311 Если (Section == ENiagaraMenuSections::Suggested)
1313   Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true)
1316 Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false)
```

<a id="sym-402190"></a>

## SNiagaraStackFunctionInputValue::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1328 · function

```
bool SNiagaraStackFunctionInputValue::GetLibraryOnly() const
```

AST · строки 1328–1331

```
1330 Возвращает bLibraryOnly
```

<a id="sym-402191"></a>

## SNiagaraStackFunctionInputValue::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1333 · function

```
void SNiagaraStackFunctionInputValue::SetLibraryOnly(bool bInIsLibraryOnly)
```

AST · строки 1333–1337

```
1335 Записывает в bLibraryOnly значение bInIsLibraryOnly
1336 Вызывает ActionSelector->RefreshAllCurrentItems(true)
```

<a id="sym-402192"></a>

## SNiagaraStackFunctionInputValue::ScratchButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1339 · function

```
FReply SNiagaraStackFunctionInputValue::ScratchButtonPressed() const
```

AST · строки 1339–1349

```
1341 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchDynamicInputViewModel = FunctionInput->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetViewModelForScript(FunctionInput->GetDynamicInputNode()->FunctionScript);
1343 Если (ScratchDynamicInputViewModel.IsValid())
1345   Вызывает FunctionInput->GetSystemViewModel()->GetScriptScratchPadViewModel()->FocusScratchPadScriptViewModel(ScratchDynamicInputViewModel.ToSharedRef())
1346   Возвращает FReply::Handled()
1348 Возвращает FReply::Unhandled()
```

<a id="sym-402193"></a>

## SNiagaraStackFunctionInputValue::GetVisibilityForHoverOnlyWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1351 · function

```
EVisibility SNiagaraStackFunctionInputValue::GetVisibilityForHoverOnlyWidgets() const
```

AST · строки 1351–1354

```
1353 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402194"></a>

## SNiagaraStackFunctionInputValue::OnActionRowHoverEvent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1356 · function

```
void SNiagaraStackFunctionInputValue::OnActionRowHoverEvent(const TSharedPtr<FNiagaraMenuAction_Generic> & ActionNode,bool bIsHovered)
```

Выполняет присваивание ActionNode->bIsHovered из bIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1356–1359

```
1358 Записывает в ActionNode->bIsHovered значение bIsHovered
```

<a id="sym-402195"></a>

## SNiagaraStackFunctionInputValue::CollectActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1361 · function

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackFunctionInputValue::CollectActions()
```

AST с фрагментами · строки 1361–1650

```
1363 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(SNiagaraStackFunctionInputValue::CollectActions, NiagaraChannel)
1365 Объявляет — TArray<TSharedPtr<FNiagaraMenuAction_Generic>> OutAllActions;
1366 Объявляет — bool bIsDataInterfaceOrObject = FunctionInput->GetInputType().IsDataInterface() || FunctionInput->GetInputType().IsUObject();
1368 Объявляет — FNiagaraActionSourceData NiagaraSourceData(EScriptSource::Niagara, FText::FromString(TEXT("Niagara")), true);
1369 Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(FavoriteActionsProfile);
1373 Объявляет — bool bCanSetLocalValue = (FunctionInput->GetInputType().IsDataInterface() && FunctionInput->GetValueMode() != UNiagaraStackFunctionInput::EValueMode::Data) || (bIsDataInterfaceOrObject == false && FunctionInput->GetValueMode() != UNiagaraStackFunctionInput::EValueMode::Local);
1377 Объявляет — const FText DisplayName = LOCTEXT("LocalValue", "New Local Value");
1378 Объявляет — const FText Tooltip = FText::Format(LOCTEXT("LocalValueToolTip", "Set a local editable value for this input."), DisplayName);
1379 Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> SetLocalValueAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::SetToLocalValue), FNiagaraMenuAction_Generic::FCanExecuteAction::CreateLambda([=]() { return bCanSetLocalValue; }), DisplayName, {}, {}, Tooltip, FText()));
1383 Записывает в SetLocalValueAction->SourceData значение NiagaraSourceData
1384 Вызывает OutAllActions.Add(SetLocalValueAction)
1389 Объявляет — const FText CategoryName = LOCTEXT("DynamicInputValueCategory", "Dynamic Inputs");
1390 Объявляет — TArray<UNiagaraScript*> DynamicInputScripts;
1391 Вызывает FunctionInput->GetAvailableDynamicInputs(DynamicInputScripts, true)
1394 Объявляет — TSet<UNiagaraScript*> ScratchPadDynamicInputs;
1395 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel : FunctionInput->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetScriptViewModels())
1397   Вызывает ScratchPadDynamicInputs.Add(ScratchPadScriptViewModel->GetOriginalScript())
1400 Перебор — for (UNiagaraScript* DynamicInputScript : DynamicInputScripts)
1402   Объявляет — TTuple<EScriptSource, FText> Source = FNiagaraEditorUtilities::GetScriptSource(DynamicInputScript);
1404   Объявляет — FVersionedNiagaraScriptData* ScriptData = DynamicInputScript->GetLatestScriptData();
1405   Объявляет — bool bIsInLibrary = ScriptData->LibraryVisibility == ENiagaraScriptLibraryVisibility::Library;
1406   Объявляет — const FText DisplayName = FNiagaraEditorUtilities::FormatScriptName(DynamicInputScript->GetFName(), bIsInLibrary);
1407   Объявляет — const FText Tooltip = FNiagaraEditorUtilities::FormatScriptDescription(ScriptData->Description, FSoftObjectPath(DynamicInputScript), bIsInLibrary);
1410   Если (ScratchPadDynamicInputs.Contains(DynamicInputScript))
1412     Записывает в Source значение TTuple<EScriptSource, FText>(EScriptSource::Niagara, FText::FromString("Scratch Pad"))
1413     Записывает в bIsInLibrary значение true
1417   Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
1418   Записывает в FavoritesActionData.ActionIdentifier значение FNiagaraActionIdentifier({FName(GetPathNameSafe(DynamicInputScript))}, {})
1419   Записывает в FavoritesActionData.bFavoriteByDefault значение ScriptData->bSuggested
1421   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> DynamicInputAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::DynamicInputScriptSelected, DynamicInputScript), DisplayName, {CategoryName.ToString()}, FavoritesActionData, Tooltip, ScriptData->Keywords));
1424   Записывает в DynamicInputAction->FavoritesActionData значение FavoritesActionData
1425   Записывает в DynamicInputAction->SourceData значение FNiagaraActionSourceData(Source.Key, Source.Value, true)
1426   Записывает в DynamicInputAction->PreviewMoviePath значение FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(FAssetData(DynamicInputScript))
1428   Записывает в DynamicInputAction->bIsExperimental значение ScriptData->bExperimental
1429   Записывает в DynamicInputAction->bIsInLibrary значение bIsInLibrary
1430   Вызывает OutAllActions.Add(DynamicInputAction)
1435 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
1436 Объявляет — bool bAllowConversions = ensure(Settings != nullptr) && Settings->bShowConvertibleInputsInStack;
1438 Объявляет — TSet<UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo> AvailableParameterInfos;
1440 Объявляет — UNiagaraStackFunctionInput::FGetAvailableParameterArgs GetAvailableParameterArgs;
1441 Записывает в GetAvailableParameterArgs.bIncludeConversionScripts значение bAllowConversions
1442 Записывает в GetAvailableParameterArgs.bIncludeParameterDefinitions значение true
1443 Вызывает FunctionInput->GetAvailableParameters(AvailableParameterInfos, GetAvailableParameterArgs)
1446 Объявляет — const FString RootCategoryName = FString("Link Inputs");
1447 Объявляет — const FText MapInputFormat = LOCTEXT("LinkInputFormat", "Link this input to {0}");
1448 Перебор — for (const UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo& AvailableParameterInfo : AvailableParameterInfos)
1450   Если (AvailableParameterInfo.ConversionScript != nullptr)
1452     Переходит к следующей итерации — continue;
1455   Объявляет — FNiagaraParameterHandle AvailableHandle = FNiagaraParameterHandle(AvailableParameterInfo.Variable.GetName());
1457   Объявляет — TArray<FName> HandleParts = AvailableHandle.GetHandleParts();
1458   Объявляет — FNiagaraNamespaceMetadata NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(HandleParts);
1459   Если (NamespaceMetadata.IsValid())
1463     Объявляет — const FText Category = NamespaceMetadata.DisplayName;
1464     Объявляет — const FText DisplayName = FText::FromName(AvailableHandle.GetParameterHandleString());
1465     Объявляет — const FText Tooltip = FText::Format(MapInputFormat, FText::FromName(AvailableHandle.GetParameterHandleString()));
1467     Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
1468     Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(DisplayName.ToString()))
1469     Записывает в FavoritesActionData.bFavoriteByDefault значение false
1471     Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> LinkAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::ParameterSelected, AvailableParameterInfo.Variable), DisplayName, {RootCategoryName, Category.ToString()}, FavoritesActionData, Tooltip, FText()));
1475     Вызывает LinkAction->SetParameterVariable(FNiagaraVariable(FunctionInput->GetInputType(), AvailableHandle.GetParameterHandleString()))
1476     Записывает в LinkAction->SourceData значение NiagaraSourceData
1477     Записывает в LinkAction->AlternateSearchName значение FText::FromName(HandleParts.Last())
1479     Вызывает OutAllActions.Add(LinkAction)
1484 Объявляет — const FText ConvertInputFormat = LOCTEXT("ConvertInputFormat", "Link this input to {0} via a conversion script");
1485 Перебор — for (const UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo& AvailableParameterInfo : AvailableParameterInfos)
1487   Если (AvailableParameterInfo.ConversionScript == nullptr)
1489     Переходит к следующей итерации — continue;
1492   Объявляет — FNiagaraVariableBase ParameterVariable = AvailableParameterInfo.Variable;
1493   Объявляет — UNiagaraScript* ConversionScript = AvailableParameterInfo.ConversionScript;
1494   Объявляет — const FNiagaraParameterHandle& AvailableHandle(ParameterVariable.GetName());
1495   Объявляет — TArray<FName> HandleParts = AvailableHandle.GetHandleParts();
1496   Объявляет — FNiagaraNamespaceMetadata NamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(HandleParts);
1497   Если (NamespaceMetadata.IsValid())
1501     Объявляет — const FText Category = NamespaceMetadata.DisplayName;
1502     Объявляет — const FText DisplayName = FText::FromName(AvailableHandle.GetParameterHandleString());
1503     Объявляет — const FText Tooltip = FText::Format(ConvertInputFormat, FText::FromName(AvailableHandle.GetParameterHandleString()));
1505     Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> LinkAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::ParameterWithConversionSelected, ParameterVariable, ConversionScript), DisplayName, {RootCategoryName, Category.ToString()}, {}, Tooltip, FText()));
1509     Вызывает LinkAction->SetParameterVariable(ParameterVariable)
1512     Объявляет — TTuple<EScriptSource, FText> Source = FNiagaraEditorUtilities::GetScriptSource(ConversionScript);
1513     Записывает в LinkAction->SourceData значение FNiagaraActionSourceData(Source.Key, Source.Value, true)
1513     Операция — ;
1514     Записывает в LinkAction->AlternateSearchName значение FText::FromName(HandleParts.Last())
1516     Вызывает OutAllActions.Add(LinkAction)
1522 Объявляет — const FText CategoryName = LOCTEXT("MakeCategory", "Make");
1524 Объявляет — TArray<FName> AvailableNamespaces;
1525 Вызывает FunctionInput->GetNamespacesForNewReadParameters(AvailableNamespaces)
1527 Объявляет — TArray<FString> InputNames;
1528 Цикл — for (int32 i = FunctionInput->GetInputParameterHandlePath().Num() - 1; i >= 0; i--)
1530   Вызывает InputNames.Add(FunctionInput->GetInputParameterHandlePath()[i].GetName().ToString())
1532 Объявляет — FName InputName = *FString::Join(InputNames, TEXT("_")).Replace(TEXT("."), TEXT("_"));
1534 Перебор — for (const FName& AvailableNamespace : AvailableNamespaces)
1536   Объявляет — FNiagaraParameterHandle HandleToRead(AvailableNamespace, InputName);
1537   Объявляет — FNiagaraVariableBase ParameterToRead = FNiagaraVariableBase(FunctionInput->GetInputType(), HandleToRead.GetParameterHandleString());
1538   Объявляет — bool bIsContained = AvailableParameterInfos.Contains(ParameterToRead);
1540   Если (bIsContained)
1542     Объявляет — TSet<FName> ExistingNames;
1543     Перебор — for(const UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo& AvailableParameter : AvailableParameterInfos)
1545       Объявляет — FNiagaraParameterHandle AvailableHandle = FNiagaraParameterHandle(AvailableParameter.Variable.GetName());
1546       Вызывает ExistingNames.Add(AvailableHandle.GetName())
1550     Записывает в HandleToRead значение FNiagaraParameterHandle(AvailableNamespace, FNiagaraUtilities::GetUniqueName(InputName, ExistingNames))
1551     Записывает в ParameterToRead значение FNiagaraVariableBase(FunctionInput->GetInputType(), HandleToRead.GetParameterHandleString())
1554   Объявляет — FFormatNamedArguments Args;
1555   Вызывает Args.Add(TEXT("AvailableNamespace"), FText::FromName(AvailableNamespace))
1557   Объявляет — const FText DisplayName = FText::Format(LOCTEXT("ReadLabelFormat", "Read from new {AvailableNamespace} parameter"), Args);
1558   Объявляет — const FText Tooltip = FText::Format(LOCTEXT("ReadToolTipFormat", "Read this input from a new parameter in the {AvailableNamespace} namespace."), Args);
1560   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> MakeAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::ParameterSelected, ParameterToRead), DisplayName, {CategoryName.ToString()}, {}, Tooltip, FText()));
1564   Записывает в MakeAction->SourceData значение NiagaraSourceData
1566   Вызывает OutAllActions.Add(MakeAction)
1570 Если (bIsDataInterfaceOrObject == false && FunctionInput->SupportsCustomExpressions())
1573   Объявляет — const FText DisplayName = LOCTEXT("ExpressionLabel", "New Expression");
1574   Объявляет — const FText Tooltip = bIsDataInterfaceOrObject ? LOCTEXT("NoExpresionsForObjects", "Expressions can not be used to set object or data interface parameters.") : LOCTEXT("ExpressionToolTipl", "Resolve this variable with a custom expression.");
1578   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> ExpressionAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::CustomExpressionSelected), DisplayName, {}, {}, Tooltip, FText()));
1582   Записывает в ExpressionAction->SourceData значение NiagaraSourceData
1584   Вызывает OutAllActions.Add(ExpressionAction)
1587 Если (bIsDataInterfaceOrObject == false)
1590   Объявляет — const FText DisplayName = LOCTEXT("ScratchLabel", "New Scratch Dynamic Input");
1591   Объявляет — const FText Tooltip = bIsDataInterfaceOrObject ? LOCTEXT("NoScratchForObjects", "Dynamic inputs can not be used to set object or data interface parameters.") : LOCTEXT("ScratchToolTipl", "Create a new dynamic input in the scratch pad.");
1595   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> CreateScratchAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateSP(this, &SNiagaraStackFunctionInputValue::CreateScratchSelected), DisplayName, {}, {}, Tooltip, FText()));
1599   Записывает в CreateScratchAction->SourceData значение NiagaraSourceData
1601   Вызывает OutAllActions.Add(CreateScratchAction)
1604 Объявляет — TArray<ENiagaraScriptUsage> ScriptUsagesForSharedParameters;
1605 Вызывает FunctionInput->GetAvailableScriptUsagesForSharedParameters(ScriptUsagesForSharedParameters)
1606 Если (ScriptUsagesForSharedParameters.Num() > 0)
1608   Объявляет — UEnum* ScriptUsageEnum = StaticEnum<ENiagaraScriptUsage>();
1609   Перебор — for (ENiagaraScriptUsage TargetUsage : ScriptUsagesForSharedParameters)
1611     Объявляет — FText TargetUsageDisplayName = ScriptUsageEnum->GetDisplayNameTextByValue((int64)TargetUsage);
1612     Объявляет — const FText DisplayName = FText::Format(LOCTEXT("MoveToSharedParameterFormat", "Shared {0} parameter."), TargetUsageDisplayName);
1613     Объявляет — const FText ToolTip = FText::Format(LOCTEXT("MoveToSharedParameterToolTipFormat", "Move the value of this input to a shared {0} parameter and show that parameter value inline here."), TargetUsageDisplayName);
1615     Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> ShareInTargetUsageAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::MoveValueToLinkedSharedParameter, TOptional<ENiagaraScriptUsage>(TargetUsage)), DisplayName, { TEXT("Share Input Value") }, {}, ToolTip, FText()));
1619     Записывает в ShareInTargetUsageAction->SourceData значение NiagaraSourceData
1620     Вызывает OutAllActions.Add(ShareInTargetUsageAction)
1623   Объявляет — const FText TransientDisplayName = LOCTEXT("MoveToSharedTransientParameterFormat", "Shared transient parameter.");
1624   Объявляет — const FText TransientToolTip = LOCTEXT("MoveToSharedTransientParameterToolTipFormat", "Move the value of this input to a shared transient parameter and show that parameter value inline here.");
1626   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> ShareInTransientAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::MoveValueToLinkedSharedParameter, TOptional<ENiagaraScriptUsage>()), TransientDisplayName, { TEXT("Share Input Value") }, {}, TransientToolTip, FText()));
1630   Записывает в ShareInTransientAction->SourceData значение NiagaraSourceData
1632   Вызывает OutAllActions.Add(ShareInTransientAction)
1635 Если (FunctionInput->CanDeleteInput())
1637   Объявляет — const FText DisplayName = LOCTEXT("DeleteInput", "Remove this input");
1638   Объявляет — const FText Tooltip = FText::Format(LOCTEXT("DeleteInputTooltip", "Remove input from module."), DisplayName);
1640   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> DeleteInputAction(new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::DeleteInput), FNiagaraMenuAction_Generic::FCanExecuteAction::CreateUObject(FunctionInput, &UNiagaraStackFunctionInput::CanDeleteInput), DisplayName, {}, {}, Tooltip, FText()));
1645   Записывает в DeleteInputAction->SourceData значение NiagaraSourceData
1646   Вызывает OutAllActions.Add(DeleteInputAction)
1649 Возвращает OutAllActions
```

<a id="sym-402196"></a>

## SNiagaraStackFunctionInputValue::CollectActions::__anonff8f84b40902

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1381 · function

```
SNiagaraStackFunctionInputValue::CollectActions::__anonff8f84b40902()
```

Лямбда AST · строки 1381–1381

```
1381 Захват лямбды — [=]
1381 Возвращает bCanSetLocalValue
```

<a id="sym-402197"></a>

## SNiagaraStackFunctionInputValue::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1652 · function

```
TArray<FString> SNiagaraStackFunctionInputValue::OnGetCategoriesForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 1652–1656

```
1655 Возвращает Item->Categories
```

<a id="sym-402198"></a>

## SNiagaraStackFunctionInputValue::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1658 · function

```
TArray<ENiagaraMenuSections> SNiagaraStackFunctionInputValue::OnGetSectionsForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 1658–1672

```
1661 Объявляет — TArray<ENiagaraMenuSections> Sections{ENiagaraMenuSections::General};
1663 Если (Item->FavoritesActionData.IsSet())
1665   Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(SNiagaraStackFunctionInputValue::FavoriteActionsProfile);
1666   Если (ActionsProfile.IsFavorite(Item->FavoritesActionData.GetValue()))
1668     Вызывает Sections.Add(ENiagaraMenuSections::Suggested)
1671 Возвращает Sections
```

<a id="sym-402199"></a>

## SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1674 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор == для левого операнда SectionA и правого операнда SectionB.

AST · строки 1674–1678

```
1677 Возвращает SectionA == SectionB
```

<a id="sym-402200"></a>

## SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1680 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор < для левого операнда SectionA и правого операнда SectionB.

AST · строки 1680–1684

```
1683 Возвращает SectionA < SectionB
```

<a id="sym-402201"></a>

## SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1686 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 1686–1689

```
1688 Возвращает CategoryA.Compare(CategoryB) == 0
```

<a id="sym-402202"></a>

## SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1691 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 1691–1694

```
1693 Возвращает CategoryA.Compare(CategoryB) < 0
```

<a id="sym-402203"></a>

## SNiagaraStackFunctionInputValue::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1696 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareItemsForEquality(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

Возвращает результат ItemA->DisplayName.EqualTo с аргументами ItemB->DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1700

```
1699 Возвращает ItemA->DisplayName.EqualTo(ItemB->DisplayName)
```

<a id="sym-402204"></a>

## SNiagaraStackFunctionInputValue::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1702 · function

```
bool SNiagaraStackFunctionInputValue::OnCompareItemsForSorting(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

AST · строки 1702–1706

```
1705 Возвращает ItemA->DisplayName.CompareTo(ItemB->DisplayName) == -1
```

<a id="sym-402205"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1708 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

AST · строки 1708–1716

```
1710 Объявляет — UEnum* SectionEnum = StaticEnum<ENiagaraMenuSections>();
1711 Объявляет — FText TextContent = SectionEnum->GetDisplayNameTextByValue((int64) Section);
1713 Возвращает SNew(STextBlock) .Text(TextContent) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.AssetPickerAssetCategoryText")
```

<a id="sym-402206"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1718 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory(const FString & Category)
```

AST · строки 1718–1726

```
1720 Объявляет — FText TextContent = FText::FromString(Category);
1722 Возвращает SNew(SRichTextBlock) .Text(TextContent) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FNiagaraEditorStyle::Get(), "ActionMenu.HeadingTextBlock")
```

<a id="sym-402207"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1728 · function

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 1728–1737

```
1731 Объявляет — FCreateNiagaraWidgetForActionData ActionData(Item);
1732 Записывает в ActionData.HighlightText значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SNiagaraStackFunctionInputValue::GetFilterText))
1733 Записывает в ActionData.FavoriteActionsProfileName значение FavoriteActionsProfile
1734 Записывает в ActionData.PreviewMovieViewModel значение FunctionInput->GetSystemViewModel()->GetPreviewMovieViewModel()
1735 Возвращает SNew(SNiagaraActionWidget, ActionData) .bShowTypeIfParameter(false)
```

<a id="sym-402208"></a>

## SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1739 · function

```
bool SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 1739–1743

```
1741 Объявляет — bool bLibraryConditionFulfilled = (bLibraryOnly && Item->bIsInLibrary) || !bLibraryOnly;
1742 Возвращает FilterBox->IsSourceFilterActive(Item->SourceData.Source) && bLibraryConditionFulfilled
```

<a id="sym-402209"></a>

## SNiagaraStackFunctionInputValue::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1745 · function

```
void SNiagaraStackFunctionInputValue::OnItemActivated(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 1745–1757

```
1747 Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> CurrentAction = StaticCastSharedPtr<FNiagaraMenuAction_Generic>(Item);
1749 Если (CurrentAction.IsValid())
1751   Вызывает FSlateApplication::Get().DismissAllMenus()
1752   Вызывает CurrentAction->Execute()
1755 Вызывает ActionSelector.Reset()
1756 Вызывает FilterBox.Reset()
```

<a id="sym-402210"></a>

## SNiagaraStackFunctionInputValue::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.cpp, строка 1759 · function

```
void SNiagaraStackFunctionInputValue::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

AST · строки 1759–1776

```
1761 Вызывает ActionSelector->RefreshAllCurrentItems()
1763 Объявляет — TArray<bool> States;
1764 Вызывает SourceState.GenerateValueArray(States)
1766 Объявляет — int32 NumActive = 0;
1767 Перебор — for(bool& State : States)
1769   Если (State == true)
1771     Операция — NumActive++
1775 Вызывает ActionSelector->ExpandTree()
```

<a id="sym-402211"></a>

## SNiagaraStackFunctionInputValue::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 41 · function

```
SNiagaraStackFunctionInputValue::SLATE_BEGIN_ARGS(SNiagaraStackFunctionInputValue)
```

AST · строки 41–44

```
42 Инициализирует — : _LayoutMode(ELayoutMode::FullRow) , _CompactActionMenuButtonVisibility(EVisibility::Visible)
44 Пустое тело функции.
```

<a id="sym-402212"></a>

## SNiagaraStackFunctionInputValue::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 45 · prototype

```
SNiagaraStackFunctionInputValue::SLATE_ARGUMENT(ELayoutMode,LayoutMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-402213"></a>

## SNiagaraStackFunctionInputValue::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 50 · prototype

```
void SNiagaraStackFunctionInputValue::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput)
```

[Разбор связанной реализации](symbols-0403.md#sym-402135)

<a id="sym-402214"></a>

## SNiagaraStackFunctionInputValue::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 52 · prototype

```
void SNiagaraStackFunctionInputValue::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0403.md#sym-402136)

<a id="sym-402215"></a>

## SNiagaraStackFunctionInputValue::ConstructValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 55 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::ConstructValueWidgets()
```

[Разбор связанной реализации](symbols-0403.md#sym-402137)

<a id="sym-402216"></a>

## SNiagaraStackFunctionInputValue::GetInputEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 57 · prototype

```
bool SNiagaraStackFunctionInputValue::GetInputEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402145)

<a id="sym-402217"></a>

## SNiagaraStackFunctionInputValue::GetEntryEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 59 · prototype

```
bool SNiagaraStackFunctionInputValue::GetEntryEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402146)

<a id="sym-402218"></a>

## SNiagaraStackFunctionInputValue::ConstructTextValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 61 · prototype

```
void SNiagaraStackFunctionInputValue::ConstructTextValueWidgets(TSharedRef<SHorizontalBox> & ValueBox,TAttribute<FText> GetText)
```

[Разбор связанной реализации](symbols-0403.md#sym-402147)

<a id="sym-402219"></a>

## SNiagaraStackFunctionInputValue::ConstructLocalValueStructWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 63 · prototype

```
void SNiagaraStackFunctionInputValue::ConstructLocalValueStructWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402148)

<a id="sym-402220"></a>

## SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 65 · prototype

```
void SNiagaraStackFunctionInputValue::ConstructLinkedValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402149)

<a id="sym-402221"></a>

## SNiagaraStackFunctionInputValue::ConstructLinkedSharedValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 67 · prototype

```
void SNiagaraStackFunctionInputValue::ConstructLinkedSharedValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402151)

<a id="sym-402222"></a>

## SNiagaraStackFunctionInputValue::ConstructDynamicValueWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 69 · prototype

```
void SNiagaraStackFunctionInputValue::ConstructDynamicValueWidgets(TSharedRef<SHorizontalBox> & ValueBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402152)

<a id="sym-402223"></a>

## SNiagaraStackFunctionInputValue::OnInputValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 71 · prototype

```
void SNiagaraStackFunctionInputValue::OnInputValueChanged()
```

[Разбор связанной реализации](symbols-0403.md#sym-402153)

<a id="sym-402224"></a>

## SNiagaraStackFunctionInputValue::ParameterBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 73 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterBeginValueChange()
```

[Разбор связанной реализации](symbols-0403.md#sym-402154)

<a id="sym-402225"></a>

## SNiagaraStackFunctionInputValue::ParameterEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 75 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterEndValueChange()
```

[Разбор связанной реализации](symbols-0403.md#sym-402155)

<a id="sym-402226"></a>

## SNiagaraStackFunctionInputValue::ParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 77 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterValueChanged(TWeakPtr<SNiagaraParameterEditor> ParameterEditor)
```

[Разбор связанной реализации](symbols-0403.md#sym-402156)

<a id="sym-402227"></a>

## SNiagaraStackFunctionInputValue::ParameterPropertyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 79 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402157)

<a id="sym-402228"></a>

## SNiagaraStackFunctionInputValue::GetLinkedValueHandleName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 81 · prototype

```
FName SNiagaraStackFunctionInputValue::GetLinkedValueHandleName() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402158)

<a id="sym-402229"></a>

## SNiagaraStackFunctionInputValue::GetDataValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 83 · prototype

```
FText SNiagaraStackFunctionInputValue::GetDataValueText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402159)

<a id="sym-402230"></a>

## SNiagaraStackFunctionInputValue::GetObjectAssetValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 85 · prototype

```
FText SNiagaraStackFunctionInputValue::GetObjectAssetValueText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402161)

<a id="sym-402231"></a>

## SNiagaraStackFunctionInputValue::GetDynamicValueText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 87 · prototype

```
FText SNiagaraStackFunctionInputValue::GetDynamicValueText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402162)

<a id="sym-402232"></a>

## SNiagaraStackFunctionInputValue::GetDefaultFunctionText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 89 · prototype

```
FText SNiagaraStackFunctionInputValue::GetDefaultFunctionText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402163)

<a id="sym-402233"></a>

## SNiagaraStackFunctionInputValue::OnExpressionTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 91 · prototype

```
void SNiagaraStackFunctionInputValue::OnExpressionTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0403.md#sym-402164)

<a id="sym-402234"></a>

## SNiagaraStackFunctionInputValue::DynamicInputTextDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 93 · prototype

```
FReply SNiagaraStackFunctionInputValue::DynamicInputTextDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402165)

<a id="sym-402235"></a>

## SNiagaraStackFunctionInputValue::OnLinkedInputDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 94 · prototype

```
FReply SNiagaraStackFunctionInputValue::OnLinkedInputDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402166)

<a id="sym-402236"></a>

## SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 98 · function

```
SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::SLATE_BEGIN_ARGS(SNiagaraFunctionInputActionMenuExpander)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-402237"></a>

## SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 103 · function

```
void SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

AST · строки 103–122

```
105 Записывает в OwnerRowPtr значение ActionMenuData.TableRow
106 Вызывает SetIndentAmount(InArgs._IndentAmount)
107 Если (!ActionMenuData.RowAction.IsValid())
109   Объявляет — SExpanderArrow::FArguments SuperArgs;
110   Записывает в SuperArgs._IndentAmount значение InArgs._IndentAmount
112   Вызывает SExpanderArrow::Construct(SuperArgs, ActionMenuData.TableRow)
114 Иначе
116   Операция — ChildSlot .Padding(TAttribute<FMargin>(this, &SNiagaraFunctionInputActionMenuExpander::GetCustomIndentPadding)) [ SNew(SBox) ]
```

<a id="sym-402238"></a>

## SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::GetCustomIndentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 125 · function

```
FMargin SNiagaraStackFunctionInputValue::SNiagaraFunctionInputActionMenuExpander::GetCustomIndentPadding() const
```

Возвращает результат SExpanderArrow::GetExpanderPadding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает SExpanderArrow::GetExpanderPadding()
```

<a id="sym-402239"></a>

## SNiagaraStackFunctionInputValue::CreateCustomNiagaraFunctionInputActionExpander

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 131 · prototype

```
TSharedRef<SExpanderArrow> SNiagaraStackFunctionInputValue::CreateCustomNiagaraFunctionInputActionExpander(const FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-0403.md#sym-402167)

<a id="sym-402240"></a>

## SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 133 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGetAvailableHandleMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402168)

<a id="sym-402241"></a>

## SNiagaraStackFunctionInputValue::OnGetCompactActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 135 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGetCompactActionMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402171)

<a id="sym-402242"></a>

## SNiagaraStackFunctionInputValue::OnFillAssignSubMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 137 · prototype

```
void SNiagaraStackFunctionInputValue::OnFillAssignSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0403.md#sym-402172)

<a id="sym-402243"></a>

## SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 139 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::GetVersionSelectorDropdownMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402140)

<a id="sym-402244"></a>

## SNiagaraStackFunctionInputValue::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 140 · prototype

```
void SNiagaraStackFunctionInputValue::SwitchToVersion(FNiagaraAssetVersion Version)
```

[Разбор связанной реализации](symbols-0403.md#sym-402142)

<a id="sym-402245"></a>

## SNiagaraStackFunctionInputValue::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 141 · prototype

```
FSlateColor SNiagaraStackFunctionInputValue::GetVersionSelectorColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402143)

<a id="sym-402246"></a>

## SNiagaraStackFunctionInputValue::SetToLocalValue

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 143 · prototype

```
void SNiagaraStackFunctionInputValue::SetToLocalValue()
```

[Разбор связанной реализации](symbols-0403.md#sym-402144)

<a id="sym-402247"></a>

## SNiagaraStackFunctionInputValue::DynamicInputScriptSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 145 · prototype

```
void SNiagaraStackFunctionInputValue::DynamicInputScriptSelected(UNiagaraScript * DynamicInputScript)
```

[Разбор связанной реализации](symbols-0403.md#sym-402173)

<a id="sym-402248"></a>

## SNiagaraStackFunctionInputValue::CustomExpressionSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 147 · prototype

```
void SNiagaraStackFunctionInputValue::CustomExpressionSelected()
```

[Разбор связанной реализации](symbols-0403.md#sym-402174)

<a id="sym-402249"></a>

## SNiagaraStackFunctionInputValue::CreateScratchSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 149 · prototype

```
void SNiagaraStackFunctionInputValue::CreateScratchSelected()
```

[Разбор связанной реализации](symbols-0403.md#sym-402175)

<a id="sym-402250"></a>

## SNiagaraStackFunctionInputValue::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 151 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterSelected(FNiagaraVariableBase Parameter)
```

[Разбор связанной реализации](symbols-0403.md#sym-402176)

<a id="sym-402251"></a>

## SNiagaraStackFunctionInputValue::ParameterWithConversionSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 152 · prototype

```
void SNiagaraStackFunctionInputValue::ParameterWithConversionSelected(FNiagaraVariableBase Parameter,UNiagaraScript * ConversionScript)
```

[Разбор связанной реализации](symbols-0403.md#sym-402177)

<a id="sym-402252"></a>

## SNiagaraStackFunctionInputValue::GetResetButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 154 · prototype

```
EVisibility SNiagaraStackFunctionInputValue::GetResetButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402178)

<a id="sym-402253"></a>

## SNiagaraStackFunctionInputValue::GetDropdownButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 156 · prototype

```
EVisibility SNiagaraStackFunctionInputValue::GetDropdownButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402179)

<a id="sym-402254"></a>

## SNiagaraStackFunctionInputValue::ResetButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 158 · prototype

```
FReply SNiagaraStackFunctionInputValue::ResetButtonPressed() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402180)

<a id="sym-402255"></a>

## SNiagaraStackFunctionInputValue::GetResetToBaseButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 160 · prototype

```
EVisibility SNiagaraStackFunctionInputValue::GetResetToBaseButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402181)

<a id="sym-402256"></a>

## SNiagaraStackFunctionInputValue::ResetToBaseButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 162 · prototype

```
FReply SNiagaraStackFunctionInputValue::ResetToBaseButtonPressed() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402182)

<a id="sym-402257"></a>

## SNiagaraStackFunctionInputValue::OnFunctionInputDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 164 · prototype

```
FReply SNiagaraStackFunctionInputValue::OnFunctionInputDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402183)

<a id="sym-402258"></a>

## SNiagaraStackFunctionInputValue::OnFunctionInputAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 166 · prototype

```
bool SNiagaraStackFunctionInputValue::OnFunctionInputAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0403.md#sym-402184)

<a id="sym-402259"></a>

## SNiagaraStackFunctionInputValue::CollectDynamicInputActionsForReassign

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 168 · prototype

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackFunctionInputValue::CollectDynamicInputActionsForReassign() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402186)

<a id="sym-402260"></a>

## SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 170 · prototype

```
void SNiagaraStackFunctionInputValue::ShowReassignDynamicInputScriptMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402187)

<a id="sym-402261"></a>

## SNiagaraStackFunctionInputValue::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 172 · prototype

```
bool SNiagaraStackFunctionInputValue::GetLibraryOnly() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402190)

<a id="sym-402262"></a>

## SNiagaraStackFunctionInputValue::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 174 · prototype

```
void SNiagaraStackFunctionInputValue::SetLibraryOnly(bool bInIsLibraryOnly)
```

[Разбор связанной реализации](symbols-0403.md#sym-402191)

<a id="sym-402263"></a>

## SNiagaraStackFunctionInputValue::ScratchButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 176 · prototype

```
FReply SNiagaraStackFunctionInputValue::ScratchButtonPressed() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402192)

<a id="sym-402264"></a>

## SNiagaraStackFunctionInputValue::GetVisibilityForHoverOnlyWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 178 · prototype

```
EVisibility SNiagaraStackFunctionInputValue::GetVisibilityForHoverOnlyWidgets() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402193)

<a id="sym-402265"></a>

## SNiagaraStackFunctionInputValue::CollectActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 205 · prototype

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackFunctionInputValue::CollectActions()
```

[Разбор связанной реализации](symbols-0403.md#sym-402195)

<a id="sym-402266"></a>

## SNiagaraStackFunctionInputValue::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 206 · prototype

```
TArray<FString> SNiagaraStackFunctionInputValue::OnGetCategoriesForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402197)

<a id="sym-402267"></a>

## SNiagaraStackFunctionInputValue::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 207 · prototype

```
TArray<ENiagaraMenuSections> SNiagaraStackFunctionInputValue::OnGetSectionsForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402198)

<a id="sym-402268"></a>

## SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 208 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402199)

<a id="sym-402269"></a>

## SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 209 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402200)

<a id="sym-402270"></a>

## SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 210 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402201)

<a id="sym-402271"></a>

## SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 211 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402202)

<a id="sym-402272"></a>

## SNiagaraStackFunctionInputValue::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 212 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareItemsForEquality(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402203)

<a id="sym-402273"></a>

## SNiagaraStackFunctionInputValue::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 213 · prototype

```
bool SNiagaraStackFunctionInputValue::OnCompareItemsForSorting(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402204)

<a id="sym-402274"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 214 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

[Разбор связанной реализации](symbols-0403.md#sym-402205)

<a id="sym-402275"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 215 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForCategory(const FString & Category)
```

[Разбор связанной реализации](symbols-0403.md#sym-402206)

<a id="sym-402276"></a>

## SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 216 · prototype

```
TSharedRef<SWidget> SNiagaraStackFunctionInputValue::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402207)

<a id="sym-402277"></a>

## SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 217 · prototype

```
bool SNiagaraStackFunctionInputValue::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402208)

<a id="sym-402278"></a>

## SNiagaraStackFunctionInputValue::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 218 · prototype

```
void SNiagaraStackFunctionInputValue::OnItemActivated(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402209)

<a id="sym-402279"></a>

## SNiagaraStackFunctionInputValue::OnActionRowHoverEvent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 219 · prototype

```
void SNiagaraStackFunctionInputValue::OnActionRowHoverEvent(const TSharedPtr<FNiagaraMenuAction_Generic> & ActionNode,bool bIsHovered)
```

[Разбор связанной реализации](symbols-0403.md#sym-402194)

<a id="sym-402280"></a>

## SNiagaraStackFunctionInputValue::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 221 · prototype

```
void SNiagaraStackFunctionInputValue::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

[Разбор связанной реализации](symbols-0403.md#sym-402210)

<a id="sym-402281"></a>

## SNiagaraStackFunctionInputValue::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackFunctionInputValue.h, строка 223 · function

```
FText SNiagaraStackFunctionInputValue::GetFilterText() const
```

Возвращает результат ActionSelector->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает ActionSelector->GetFilterText()
```

<a id="sym-402282"></a>

## SNiagaraStackIndent::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.cpp, строка 7 · function

```
void SNiagaraStackIndent::Construct(const FArguments & InArgs,UNiagaraStackEntry * InStackEntry,ENiagaraStackIndentMode InMode)
```

AST · строки 7–26

```
9 Записывает в StackEntry значение InStackEntry
10 Записывает в Mode значение InMode
12 Если (Mode == ENiagaraStackIndentMode::Name)
14   Записывает в SingleIndentWidth значение 16.0f
16 Иначе
16   Если (Mode == ENiagaraStackIndentMode::Value)
18     Записывает в SingleIndentWidth значение 14.0f
21 Операция — ChildSlot [ SNew(SBox) .WidthOverride(this, &SNiagaraStackIndent::GetIndentWidth) ]
```

<a id="sym-402283"></a>

## SNiagaraStackIndent::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.cpp, строка 28 · function

```
int32 SNiagaraStackIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 28–65

```
30 Объявляет — const FSlateBrush* BackgroundBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
31 Объявляет — const FSlateBrush* DropShadowBrush = FAppStyle::Get().GetBrush("DetailsView.ArrayDropShadow");
33 Объявляет — int32 IndentLevel = StackEntry->GetIndentLevel();
34 Если (Mode == ENiagaraStackIndentMode::Name)
36   Объявляет — float PaintOffsetX = 1.0f;
37   Цикл — for (int32 i = 0; i < IndentLevel; ++i)
39     Объявляет — FSlateColor BackgroundColor = GetRowBackgroundColor(i);
41     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SingleIndentWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D((SingleIndentWidth * i) + PaintOffsetX, 0))), BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetColor(InWidgetStyle))
49     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(SingleIndentWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D((SingleIndentWidth * i) + PaintOffsetX, 0))), DropShadowBrush)
56 Иначе
58   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SingleIndentWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D((SingleIndentWidth * (IndentLevel - 1)), 0))), DropShadowBrush)
64 Возвращает LayerId + 1
```

<a id="sym-402284"></a>

## SNiagaraStackIndent::GetIndentWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.cpp, строка 67 · function

```
FOptionalSize SNiagaraStackIndent::GetIndentWidth() const
```

AST · строки 67–71

```
69 Объявляет — int32 IndentLevel = StackEntry->GetIndentLevel();
70 Возвращает IndentLevel * SingleIndentWidth
```

<a id="sym-402285"></a>

## SNiagaraStackIndent::GetRowBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.cpp, строка 73 · function

```
FSlateColor SNiagaraStackIndent::GetRowBackgroundColor(int32 IndentLevel) const
```

AST · строки 73–76

```
75 Возвращает FLinearColor(0, 0, 0, FMath::Min(IndentLevel + 1, 4) * 0.08f)
```

<a id="sym-402286"></a>

## SNiagaraStackIndent::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.h, строка 20 · function

```
SNiagaraStackIndent::SLATE_BEGIN_ARGS(SNiagaraStackIndent)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-402287"></a>

## SNiagaraStackIndent::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.h, строка 21 · prototype

```
SNiagaraStackIndent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402288"></a>

## SNiagaraStackIndent::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.h, строка 26 · prototype

```
int32 SNiagaraStackIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402283)

<a id="sym-402289"></a>

## SNiagaraStackIndent::GetIndentWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.h, строка 27 · prototype

```
FOptionalSize SNiagaraStackIndent::GetIndentWidth() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402284)

<a id="sym-402290"></a>

## SNiagaraStackIndent::GetRowBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIndent.h, строка 28 · prototype

```
FSlateColor SNiagaraStackIndent::GetRowBackgroundColor(int32 IndentLevel) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402285)

<a id="sym-402291"></a>

## SNiagaraStackInheritanceIcon::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInheritanceIcon.cpp, строка 8 · function

```
void SNiagaraStackInheritanceIcon::Construct(const FArguments & InArgs,UNiagaraStackEntry * InStackEntry)
```

AST · строки 8–26

```
10 Записывает в StackEntry значение InStackEntry
11 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SNiagaraStackInheritanceIcon::IsVisible))
12 Объявляет — FLinearColor IconColor = FStyleColors::Foreground.GetSpecifiedColor() * FLinearColor(1.0f, 1.0f, 1.0f, 0.4f);
13 Операция — ChildSlot [ SNew(SBox) .WidthOverride(14) .HeightOverride(14) .ToolTipText_UObject(StackEntry, &UNiagaraStackEntry::GetInheritanceMessage) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Lock")) .ColorAndOpacity(IconColor) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) ] ]
```

<a id="sym-402292"></a>

## SNiagaraStackInheritanceIcon::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInheritanceIcon.cpp, строка 28 · function

```
EVisibility SNiagaraStackInheritanceIcon::IsVisible() const
```

AST · строки 28–31

```
30 Возвращает StackEntry->GetIsInherited() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402293"></a>

## SNiagaraStackInheritanceIcon::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInheritanceIcon.h, строка 13 · function

```
SNiagaraStackInheritanceIcon::SLATE_BEGIN_ARGS(SNiagaraStackInheritanceIcon)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-402294"></a>

## SNiagaraStackInheritanceIcon::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInheritanceIcon.h, строка 14 · prototype

```
SNiagaraStackInheritanceIcon::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402295"></a>

## SNiagaraStackInheritanceIcon::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInheritanceIcon.h, строка 19 · prototype

```
EVisibility SNiagaraStackInheritanceIcon::IsVisible() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402292)

<a id="sym-402296"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 30 · prototype

```
SNiagaraStackInlineDynamicInputExpressionTokenBorder::DECLARE_DELEGATE_TwoParams(FHoveredChanged,FGuid,bool)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FHoveredChanged,FGuid,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-402297"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 33 · function

```
SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_BEGIN_ARGS(SNiagaraStackInlineDynamicInputExpressionTokenBorder)
```

AST · строки 33–35

```
34 Инициализирует — : _HoveredInputId(FGuid())
35 Пустое тело функции.
```

<a id="sym-402298"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 36 · prototype

```
SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_ATTRIBUTE(FGuid,HoveredInputId)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-402299"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 40 · prototype

```
SNiagaraStackInlineDynamicInputExpressionTokenBorder::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402300"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 42 · function

```
void SNiagaraStackInlineDynamicInputExpressionTokenBorder::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * FunctionInput,FGuid InInputId)
```

AST · строки 42–56

```
44 Записывает в FunctionInputWeak значение FunctionInput
45 Записывает в InputId значение InInputId
46 Записывает в HoveredInputIdAttribute значение InArgs._HoveredInputId
47 Записывает в OnHoveredChangedDelegate значение InArgs._OnHoveredChanged
48 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SNiagaraStackInlineDynamicInputExpressionTokenBorder::GetBorderColor) .VAlign(VAlign_Center) .Padding(InArgs._Padding) [ InArgs._Content.Widget ])
```

<a id="sym-402301"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseEnter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 58 · function

```
void SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 58–66

```
60 Объявляет — const bool bWasHovered = IsHovered();
61 Вызывает SBorder::OnMouseEnter(MyGeometry, MouseEvent)
62 Если (bWasHovered == false && IsHovered())
64   Вызывает OnHoveredChangedDelegate.ExecuteIfBound(InputId, true)
```

<a id="sym-402302"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 68 · function

```
void SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 68–76

```
70 Объявляет — const bool bWasHovered = IsHovered();
71 Вызывает SBorder::OnMouseLeave(MouseEvent)
72 Если (bWasHovered && IsHovered() == false)
74   Вызывает OnHoveredChangedDelegate.ExecuteIfBound(InputId, false)
```

<a id="sym-402303"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 78 · function

```
FReply SNiagaraStackInlineDynamicInputExpressionTokenBorder::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 78–88

```
80 Объявляет — bool bHandled = false;
81 Если (FunctionInputWeak.IsValid())
83   Записывает в bHandled значение FunctionInputWeak->OpenSourceAsset()
85 Возвращает bHandled ? FReply::Handled() : SBorder::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-402304"></a>

## SNiagaraStackInlineDynamicInputExpressionTokenBorder::GetBorderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 91 · function

```
FSlateColor SNiagaraStackInlineDynamicInputExpressionTokenBorder::GetBorderColor() const
```

AST · строки 91–94

```
93 Возвращает InputId == HoveredInputIdAttribute.Get() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.25f) : FLinearColor::Transparent
```

<a id="sym-402305"></a>

## SNiagaraStackInlineDynamicInput::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 103 · function

```
void SNiagaraStackInlineDynamicInput::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput)
```

AST · строки 103–110

```
105 Записывает в RootFunctionInput значение InFunctionInput
106 Вызывает RootFunctionInput->OnStructureChanged().AddSP(this, &SNiagaraStackInlineDynamicInput::RootFunctionInputStructureChanged)
107 Вызывает RootFunctionInput->OnValueChanged().AddSP(this, &SNiagaraStackInlineDynamicInput::RootFunctionInputValueChanged)
108 Записывает в bSingleValueMode значение false
109 Вызывает ConstructChildren()
```

<a id="sym-402306"></a>

## SNiagaraStackInlineDynamicInput::CollectInputDisplayEntriesRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 112 · function

```
SNiagaraStackInlineDynamicInput::FInputDisplayEntries SNiagaraStackInlineDynamicInput::CollectInputDisplayEntriesRecursive(UNiagaraStackFunctionInput * Input)
```

AST · строки 112–130

```
114 Объявляет — FInputDisplayEntries InputDisplayEntries;
115 Записывает в InputDisplayEntries.InputEntry значение Input
116 Если (Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic)
118   Объявляет — TArray<UNiagaraStackFunctionInput*> ChildInputs;
119   Вызывает Input->GetFilteredChildInputs(ChildInputs)
120   Перебор — for (UNiagaraStackFunctionInput* ChildInput : ChildInputs)
122     Вызывает InputDisplayEntries.ChildInputDisplayEntries.Add(CollectInputDisplayEntriesRecursive(ChildInput))
125 Иначе
125   Если (Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Data && Input->GetChildDataObject() != nullptr)
127     Записывает в InputDisplayEntries.ChildObjectEntry значение Input->GetChildDataObject()
129 Возвращает InputDisplayEntries
```

<a id="sym-402307"></a>

## SNiagaraStackInlineDynamicInput::RootFunctionInputStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 132 · function

```
void SNiagaraStackInlineDynamicInput::RootFunctionInputStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 132–139

```
134 Объявляет — FInputDisplayEntries NewInputDisplayEntries = CollectInputDisplayEntriesRecursive(RootFunctionInput);
135 Если (RootInputDisplayEntries != NewInputDisplayEntries)
137   Вызывает ConstructChildren()
```

<a id="sym-402308"></a>

## SNiagaraStackInlineDynamicInput::RootFunctionInputValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 141 · function

```
void SNiagaraStackInlineDynamicInput::RootFunctionInputValueChanged()
```

AST · строки 141–148

```
143 Объявляет — FInputDisplayEntries NewInputDisplayEntries = CollectInputDisplayEntriesRecursive(RootFunctionInput);
144 Если (RootInputDisplayEntries != NewInputDisplayEntries)
146   Вызывает ConstructChildren()
```

<a id="sym-402309"></a>

## SNiagaraStackInlineDynamicInput::TryMatchFormatInputs

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 150 · function

```
bool SNiagaraStackInlineDynamicInput::TryMatchFormatInputs(const TArray<FInputDisplayEntries> & ChildInputDisplayEntries,const TArray<FNiagaraInlineDynamicInputFormatToken> & InlineFormat,TArray<TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries>> & OutMatchedFormatInputs)
```

AST · строки 150–193

```
155 Если (InlineFormat.Num() == 0 || GbEnableCustomInlineDynamicInputFormats == false)
157   Возвращает false
160 Объявляет — TArray<FString> MatchedInputNames;
161 Перебор — for (const FNiagaraInlineDynamicInputFormatToken& InlineFormatToken : InlineFormat)
163   Если (InlineFormatToken.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
165     Объявляет — const FInputDisplayEntries* MatchingChildInputDisplayEntry = ChildInputDisplayEntries.FindByPredicate([InlineFormatToken](const FInputDisplayEntries& ChildInputDisplayEntry) { return ChildInputDisplayEntry.InputEntry->GetInputParameterHandle().GetName().ToString() == InlineFormatToken.Value; });
167     Если (MatchingChildInputDisplayEntry == nullptr)
169       Вызывает OutMatchedFormatInputs.Empty()
170       Возвращает false
172     Иначе
174       Вызывает OutMatchedFormatInputs.Add(TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>(InlineFormatToken, *MatchingChildInputDisplayEntry))
175       Вызывает MatchedInputNames.AddUnique(InlineFormatToken.Value)
178   Иначе
178     Если (InlineFormatToken.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Decorator || InlineFormatToken.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::LineBreak)
180       Вызывает OutMatchedFormatInputs.Add(TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>(InlineFormatToken, FInputDisplayEntries()))
184 Если (MatchedInputNames.Num() != ChildInputDisplayEntries.Num())
186   Вызывает OutMatchedFormatInputs.Empty()
187   Возвращает false
189 Иначе
191   Возвращает true
```

<a id="sym-402310"></a>

## SNiagaraStackInlineDynamicInput::TryMatchFormatInputs::__anon7eceacd50102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 166 · function

```
SNiagaraStackInlineDynamicInput::TryMatchFormatInputs::__anon7eceacd50102(const FInputDisplayEntries& ChildInputDisplayEntry)
```

Лямбда AST · строки 166–166

```
165 Захват лямбды — [InlineFormatToken]
166 Возвращает ChildInputDisplayEntry.InputEntry->GetInputParameterHandle().GetName().ToString() == InlineFormatToken.Value
```

<a id="sym-402311"></a>

## SNiagaraStackInlineDynamicInput::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 195 · function

```
void SNiagaraStackInlineDynamicInput::ConstructChildren()
```

AST · строки 195–254

```
197 Вызывает WidthSynchronizers.Empty()
198 Если (RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::Expression)
200   Объявляет — TSharedPtr<SWrapBox> ExpressionWrapBox;
201   Объявляет — TSharedPtr<SVerticalBox> DataInterfaceVerticalBox;
203   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ExpressionWrapBox, SWrapBox) .UseAllottedSize(true) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(DataInterfaceVerticalBox, SVerticalBox) ] ]
219   Записывает в RootInputDisplayEntries значение CollectInputDisplayEntriesRecursive(RootFunctionInput)
220   Вызывает ConstructWrappedExpressionInputWidgets(ExpressionWrapBox.ToSharedRef(), DataInterfaceVerticalBox.ToSharedRef(), RootInputDisplayEntries, FGuid::NewGuid(), true)
222 Иначе
222   Если (RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHorizontal || RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphVertical || RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHybrid)
226     Объявляет — TSharedPtr<SGridPanel> GraphPanel;
227     Объявляет — TSharedRef<SVerticalBox> DataInterfaceVerticalBox = SNew(SVerticalBox);
228     Записывает в RootInputDisplayEntries значение CollectInputDisplayEntriesRecursive(RootFunctionInput)
229     Объявляет — TArray<FInputDisplayEntries> InputDisplayEntries;
230     Вызывает InputDisplayEntries.Add(RootInputDisplayEntries)
231     Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 5, 0, 5) [ RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHorizontal ? ConstructHorizontalGraphInputWidgets(InputDisplayEntries, nullptr, DataInterfaceVerticalBox, TSharedPtr<FWidthSynchronize>()) : RootFunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphVertical ? ConstructVerticalGraphInputWidgets(InputDisplayEntries, nullptr, DataInterfaceVerticalBox) : ConstructHybridGraphInputWidgets(InputDisplayEntries, nullptr, DataInterfaceVerticalBox) ] + SVerticalBox::Slot() .AutoHeight() [ DataInterfaceVerticalBox ] ]
250   Иначе
252     Операция — ChildSlot[SNullWidget::NullWidget]
```

<a id="sym-402312"></a>

## ConstructFunctionNameWithDynamicInputIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 256 · function

```
TSharedRef<SWidget> ConstructFunctionNameWithDynamicInputIcon(FText FunctionDisplayName,FNiagaraTypeDefinition InputType)
```

AST · строки 256–296

```
258 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SBorder) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.InputTypeBorder")) .BorderBackgroundColor(FLinearColor::White) .Padding(FMargin(2, 2, 2, 2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(InputType)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) .ColorAndOpacity(FLinearColor::White) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.DynamicInput")) ] ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FunctionDisplayName) ]
```

<a id="sym-402313"></a>

## GetDynamicInputFunctionDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 298 · function

```
FText GetDynamicInputFunctionDisplayName(const UNiagaraNodeFunctionCall * FunctionCallNode)
```

AST · строки 298–303

```
300 Возвращает FunctionCallNode != nullptr && FunctionCallNode->FunctionScript != nullptr ? FText::FromString(FName::NameToDisplayString(FunctionCallNode->FunctionScript->GetName(), false)) : LOCTEXT("UnknownFunctionDisplayName", "Unknown Function")
```

<a id="sym-402314"></a>

## GetDynamicInputToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 305 · function

```
FText GetDynamicInputToolTip(const UNiagaraStackFunctionInput * FunctionInput)
```

AST · строки 305–308

```
307 Возвращает FText::Format(LOCTEXT("DynamicInputNameAndToolTipFormat", "{0}\n\n{1}"), GetDynamicInputFunctionDisplayName(FunctionInput->GetDynamicInputNode()), FunctionInput->GetValueToolTip())
```

<a id="sym-402315"></a>

## SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 310 · function

```
void SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionInputWidgets(TSharedRef<SWrapBox> ExpressionWrapBox,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId,bool bIsRootInput)
```

AST · строки 310–364

```
312 Объявляет — UNiagaraStackFunctionInput* FunctionInput = InputDisplayEntries.InputEntry;
313 Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic)
315   Вызывает ConstructWrappedExpressionDynamicInputWidgets(ExpressionWrapBox, DataInterfaceVerticalBox, InputDisplayEntries, InputId, bIsRootInput)
317 Иначе
319   Объявляет — TSharedPtr<SBorder> InputValueBorder;
320   Операция — ExpressionWrapBox->AddSlot() .VAlign(VAlign_Center) [ SAssignNew(InputValueBorder, SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText_UObject(FunctionInput, &UNiagaraStackFunctionInput::GetDisplayName) .Padding(FMargin(4, 1, 0, 1)) ]
330   Объявляет — TSharedRef<SWidget> InputValueWidget = SNew(SNiagaraStackFunctionInputValue, FunctionInput) .LayoutMode(SNiagaraStackFunctionInputValue::ELayoutMode::CompactInline) .CompactActionMenuButtonVisibility(this, &SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility, InputId);
334   Если (FunctionInput->GetHasEditCondition())
336     Вызывает InputValueBorder->SetContent(SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Visibility(this, &SNiagaraStackInlineDynamicInput::GetEditConditionCheckBoxVisibility, FunctionInput) .IsChecked(this, &SNiagaraStackInlineDynamicInput::GetEditConditionCheckState, FunctionInput) .OnCheckStateChanged(this, &SNiagaraStackInlineDynamicInput::OnEditConditionCheckStateChanged, FunctionInput) ] + SHorizontalBox::Slot() [ InputValueWidget ])
350   Иначе
352     Вызывает InputValueBorder->SetContent(InputValueWidget)
355   Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Data)
357     Объявляет — UNiagaraStackObject* ChildDataObject = FunctionInput->GetChildDataObject();
358     Если (ChildDataObject != nullptr)
360       Вызывает ConstructDataInterfaceWidgets(DataInterfaceVerticalBox, InputDisplayEntries, InputId)
```

<a id="sym-402316"></a>

## ConstructDecoratorText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 366 · function

```
TSharedRef<SWidget> ConstructDecoratorText(const FString & DisplayString)
```

AST · строки 366–372

```
368 Возвращает SNew(STextBlock) .Text(FText::FromString(DisplayString)) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.InlineDynamicInputFormatText") .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)))
```

<a id="sym-402317"></a>

## ConstructDynamicInputLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 374 · function

```
TSharedRef<SWidget> ConstructDynamicInputLabel(const UNiagaraStackFunctionInput * FunctionInput)
```

AST · строки 374–417

```
376 Возвращает SNew(SHorizontalBox) .ToolTipText(FunctionInput->GetValueToolTip()) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SBorder) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.InputTypeBorder")) .BorderBackgroundColor(FLinearColor::White) .Padding(FMargin(2, 2, 2, 2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(FunctionInput->GetInputType())) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) .ColorAndOpacity(FLinearColor::White) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.DynamicInput")) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetDynamicInputFunctionDisplayName(FunctionInput->GetDynamicInputNode())) ]
```

<a id="sym-402318"></a>

## SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionDynamicInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 419 · function

```
void SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionDynamicInputWidgets(TSharedRef<SWrapBox> ExpressionWrapBox,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId,bool bIsRootInput)
```

AST · строки 419–558

```
421 Объявляет — UNiagaraStackFunctionInput* FunctionInput = InputDisplayEntries.InputEntry;
423 Объявляет — TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>> OutMatchedFormatInputs;
424 Если (FunctionInput->GetDynamicInputNode() != nullptr && TryMatchFormatInputs(InputDisplayEntries.ChildInputDisplayEntries, FunctionInput->GetDynamicInputNode()->GetScriptData()->InlineExpressionFormat, OutMatchedFormatInputs))
427   Объявляет — bool bAddParentheses = bIsRootInput == false && OutMatchedFormatInputs.Num() > 2 && (OutMatchedFormatInputs[0].Key.Usage != ENiagaraInlineDynamicInputFormatTokenUsage::Decorator || OutMatchedFormatInputs.Last(0).Key.Usage != ENiagaraInlineDynamicInputFormatTokenUsage::Decorator);
432   Если (bAddParentheses)
434     Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0)) [ ConstructDecoratorText("(") ] ]
447   Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& FormatTokenInputPair : OutMatchedFormatInputs)
449     Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
451       Вызывает ConstructWrappedExpressionInputWidgets(ExpressionWrapBox, DataInterfaceVerticalBox, FormatTokenInputPair.Value, FGuid::NewGuid(), false)
453     Иначе
453       Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Decorator)
455         Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0, 6, 0)) [ ConstructDecoratorText(FormatTokenInputPair.Key.Value) ] ]
469   Если (bAddParentheses)
471     Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0)) [ ConstructDecoratorText(")") ] ]
484 Иначе
486   Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .Padding(FMargin(3, 0)) [ ConstructDynamicInputLabel(FunctionInput) ] ]
497   Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0)) [ ConstructDecoratorText("(") ] ]
509   Объявляет — bool bFirst = true;
510   Перебор — for (const FInputDisplayEntries& ChildInputDisplayEntries : InputDisplayEntries.ChildInputDisplayEntries)
512     Если (bFirst)
514       Записывает в bFirst значение false
516     Иначе
518       Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0, 6, 0)) [ ConstructDecoratorText(",") ] ]
530     Вызывает ConstructWrappedExpressionInputWidgets(ExpressionWrapBox, DataInterfaceVerticalBox, ChildInputDisplayEntries, FGuid::NewGuid(), false)
533   Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) .Padding(FMargin(3, 0)) [ ConstructDecoratorText(")") ] ]
546 Операция — ExpressionWrapBox->AddSlot() [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText(GetDynamicInputToolTip(FunctionInput)) [ SNew(SNiagaraStackFunctionInputValue, FunctionInput) .LayoutMode(SNiagaraStackFunctionInputValue::ELayoutMode::EditDropDownOnly) .CompactActionMenuButtonVisibility(this, &SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility, InputId) ] ]
```

<a id="sym-402319"></a>

## GetHorizontalGraphNodeBorderBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 560 · function

```
const FSlateBrush * GetHorizontalGraphNodeBorderBrush(int32 RowIndex,int32 TotalRows)
```

AST · строки 560–585

```
562 Если (TotalRows == 1)
565   Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Single")
567 Иначе
569   Если (RowIndex == 0)
572     Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Top")
574   Иначе
574     Если (RowIndex < TotalRows - 1)
577       Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Middle")
579     Иначе
582       Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Bottom")
```

<a id="sym-402320"></a>

## GetVerticalGraphNodeBorderBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 587 · function

```
const FSlateBrush * GetVerticalGraphNodeBorderBrush(int32 ColumnIndex,int32 TotalColumns,bool bHasHeaderRow)
```

AST · строки 587–620

```
589 Если (TotalColumns == 1)
592   Возвращает bHasHeaderRow ? FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Bottom") : FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Single")
596 Иначе
598   Если (ColumnIndex == 0)
601     Возвращает bHasHeaderRow ? FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Corner.BottomLeft") : FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Left")
605   Иначе
605     Если (ColumnIndex < TotalColumns - 1)
608       Возвращает bHasHeaderRow ? FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Edge.Bottom") : FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Middle")
612     Иначе
615       Возвращает bHasHeaderRow ? FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Corner.BottomRight") : FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Right")
```

<a id="sym-402321"></a>

## GetHybridGraphNodeBorderBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 622 · function

```
const FSlateBrush * GetHybridGraphNodeBorderBrush(int32 NodeColumnIndex,int32 TotalNodeColumns,int32 ColumnColumnIndex,int32 TotalColumnColumns)
```

AST · строки 622–647

```
624 Если (TotalNodeColumns == 1 && TotalColumnColumns == 1)
627   Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Single")
629 Иначе
631   Если (NodeColumnIndex == 0 && ColumnColumnIndex == 0)
634     Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Left")
636   Иначе
636     Если (NodeColumnIndex < TotalNodeColumns - 1 || ColumnColumnIndex < TotalColumnColumns - 1)
639       Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Middle")
641     Иначе
644       Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Right")
```

<a id="sym-402322"></a>

## GetHorizontalGraphNodeBorderPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 649 · function

```
FMargin GetHorizontalGraphNodeBorderPadding(int32 RowIndex,int32 TotalRows,bool bHasChildren)
```

AST · строки 649–674

```
651 Если (TotalRows == 1 || bHasChildren)
654   Возвращает FMargin(8, 4)
656 Иначе
658   Если (RowIndex == 0)
661     Возвращает FMargin(8, 4, 8, 2)
663   Иначе
663     Если (RowIndex < TotalRows - 1)
666       Возвращает FMargin(8, 2)
668     Иначе
671       Возвращает FMargin(8, 2, 8, 4)
```

<a id="sym-402323"></a>

## GetVerticalGraphNodeBorderPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 676 · function

```
FMargin GetVerticalGraphNodeBorderPadding(int32 ColumnIndex,int32 TotalColumns)
```

AST · строки 676–701

```
678 Если (TotalColumns == 1)
681   Возвращает FMargin(6, 4)
683 Иначе
685   Если (ColumnIndex == 0)
688     Возвращает FMargin(6, 4, 2, 4)
690   Иначе
690     Если (ColumnIndex < TotalColumns - 1)
693       Возвращает FMargin(2, 4)
695     Иначе
698       Возвращает FMargin(2, 4, 6, 4)
```

<a id="sym-402324"></a>

## GetHybridGraphNodeBorderPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 703 · function

```
FMargin GetHybridGraphNodeBorderPadding(int32 NodeColumnIndex,int32 TotalNodeColumns,int32 ColumnColumnIndex,int32 TotalColumnColumns)
```

AST · строки 703–728

```
705 Если (TotalNodeColumns == 1 && TotalColumnColumns == 1)
708   Возвращает FMargin(6, 4)
710 Иначе
712   Если (NodeColumnIndex == 0 && ColumnColumnIndex == 0)
715     Возвращает FMargin(6, 4, 2, 4)
717   Иначе
717     Если (NodeColumnIndex < TotalNodeColumns - 1 || ColumnColumnIndex < TotalColumnColumns - 1)
720       Возвращает FMargin(2, 4)
722     Иначе
725       Возвращает FMargin(2, 4, 6, 4)
```

<a id="sym-402325"></a>

## GetHorizontalGraphNodeGridVerticalAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 730 · function

```
EVerticalAlignment GetHorizontalGraphNodeGridVerticalAlignment(int32 RowIndex,int32 TotalRows)
```

AST · строки 730–743

```
732 Если (TotalRows == 1)
734   Возвращает VAlign_Top
737 Если (RowIndex == TotalRows - 1)
739   Возвращает VAlign_Top
742 Возвращает VAlign_Fill
```

<a id="sym-402326"></a>

## GetVerticalGraphNodeGridHorizontalAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 745 · function

```
EHorizontalAlignment GetVerticalGraphNodeGridHorizontalAlignment(int32 ColumnIndex,int32 TotalColumns)
```

AST · строки 745–758

```
747 Если (TotalColumns == 1)
749   Возвращает HAlign_Left
752 Если (ColumnIndex == TotalColumns - 1)
754   Возвращает HAlign_Left
757 Возвращает HAlign_Fill
```

<a id="sym-402327"></a>

## GetHybridGraphNodeGridHorizontalAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 760 · function

```
EHorizontalAlignment GetHybridGraphNodeGridHorizontalAlignment(int32 NodeColumnIndex,int32 TotalNodeColumns,int32 ColumnColumnIndex,int32 TotalColumnColumns)
```

AST · строки 760–767

```
762 Если (NodeColumnIndex < TotalNodeColumns - 1 && ColumnColumnIndex == TotalColumnColumns - 1)
764   Возвращает HAlign_Fill
766 Возвращает HAlign_Left
```

<a id="sym-402328"></a>

## GetHorizontalGraphNodeGridPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 769 · function

```
FMargin GetHorizontalGraphNodeGridPadding(int32 RowIndex,int32 TotalRows)
```

AST · строки 769–794

```
771 Если (TotalRows == 1)
774   Возвращает FMargin(0, 2, 0, 2)
776 Иначе
778   Если (RowIndex == 0)
781     Возвращает FMargin(0, 2, 0, 0)
783   Иначе
783     Если (RowIndex < TotalRows - 1)
786       Возвращает FMargin(0)
788     Иначе
791       Возвращает FMargin(0, 0, 0, 2)
```

<a id="sym-402329"></a>

## GetVerticalGraphNodeGridPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 796 · function

```
FMargin GetVerticalGraphNodeGridPadding(int32 ColumnIndex,int32 TotalColumns)
```

AST · строки 796–821

```
798 Если (TotalColumns == 1)
801   Возвращает FMargin(2, 0, 2, 0)
803 Иначе
805   Если (ColumnIndex == 0)
808     Возвращает FMargin(2, 0, 0, 0)
810   Иначе
810     Если (ColumnIndex < TotalColumns - 1)
813       Возвращает FMargin(0)
815     Иначе
818       Возвращает FMargin(0, 0, 2, 0)
```

<a id="sym-402330"></a>

## SNiagaraStackInlineDynamicInput::FWidthSynchronize::AddWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 823 · function

```
void SNiagaraStackInlineDynamicInput::FWidthSynchronize::AddWidget(TSharedRef<SWidget> InWidget)
```

Границы Ctags · строки 823–826

```
825 Вызывает WeakWidgets.Add(TWeakPtr<SWidget>(InWidget))
```

<a id="sym-402331"></a>

## SNiagaraStackInlineDynamicInput::FWidthSynchronize::GetMaxDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 828 · function

```
FOptionalSize SNiagaraStackInlineDynamicInput::FWidthSynchronize::GetMaxDesiredWidth() const
```

Границы Ctags · строки 828–842

```
830 Объявляет — float MaxDesiredWidth = TNumericLimits<float>::Lowest();
831 Перебор — for (const TWeakPtr<SWidget>& WeakWidget : WeakWidgets)
833   Объявляет — TSharedPtr<SWidget> Widget = WeakWidget.Pin();
834   Если (Widget.IsValid())
836     Записывает в MaxDesiredWidth значение FMath::Max(MaxDesiredWidth, Widget->GetDesiredSize().X)
839 Возвращает MaxDesiredWidth > 0 ? FOptionalSize(MaxDesiredWidth) : FOptionalSize()
```

<a id="sym-402332"></a>

## SNiagaraStackInlineDynamicInput::ConstructGraphInputWidgetForFormatTokenInputPair

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 844 · function

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructGraphInputWidgetForFormatTokenInputPair(const TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries> & FormatTokenInputPair,const UNiagaraStackFunctionInput * OwningInput,FGuid InputId)
```

AST · строки 844–917

```
849 Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
851   Объявляет — UNiagaraStackFunctionInput* FunctionInput = FormatTokenInputPair.Value.InputEntry;
852   Объявляет — TSharedPtr<SWidget> InputWidget;
853   Если (FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic)
856     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_UObject(FunctionInput, &UNiagaraStackEntry::GetDisplayName) ] //+ SHorizontalBox::Slot() //[ // SNew //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SNiagaraStackFunctionInputValue, FunctionInput) .LayoutMode(SNiagaraStackFunctionInputValue::ELayoutMode::EditDropDownOnly) ]
877   Иначе
880     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Text_UObject(FunctionInput, &UNiagaraStackEntry::GetDisplayName) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 2, 0, 2) [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) .ToolTipText_UObject(FunctionInput, &UNiagaraStackFunctionInput::GetDisplayName) [ SNew(SNiagaraStackFunctionInputValue, FunctionInput) .LayoutMode(SNiagaraStackFunctionInputValue::ELayoutMode::CompactInline) ] ]
906 Иначе
906   Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Decorator)
908     Возвращает SNew(SBox) .ToolTipText(GetDynamicInputToolTip(OwningInput)) .Padding(2) [ ConstructDecoratorText(FormatTokenInputPair.Key.Value) ]
916 Возвращает SNullWidget::NullWidget
```

<a id="sym-402333"></a>

## SNiagaraStackInlineDynamicInput::GenerateFormattedGroups

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 919 · function

```
void SNiagaraStackInlineDynamicInput::GenerateFormattedGroups(const TArray<FInputDisplayEntries> & InputDisplayEntries,const TArray<FNiagaraInlineDynamicInputFormatToken> & InlineFormat,bool bIgnoreLinebreaks,bool bTreatInputsWithoutChildrenLikeDecorators,bool & bOutFormatMatched,TArray<TArray<TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries>>> & OutFormattedGroups)
```

AST · строки 919–986

```
928 Объявляет — TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>> FormattedInputs;
929 Записывает в bOutFormatMatched значение TryMatchFormatInputs(InputDisplayEntries, InlineFormat, FormattedInputs)
930 Если (bOutFormatMatched == false)
932   Перебор — for (const FInputDisplayEntries& InputDisplayEntry : InputDisplayEntries)
934     Вызывает FormattedInputs.Add(TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>( FNiagaraInlineDynamicInputFormatToken(ENiagaraInlineDynamicInputFormatTokenUsage::Input, FString()), InputDisplayEntry))
941 Объявляет — TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>> CurrentFormattedGroup;
942 Объявляет — bool bCurrentGroupHasInput = false;
943 Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& FormatTokenInputPair : FormattedInputs)
945   Объявляет — ENiagaraInlineDynamicInputFormatTokenUsage PairMode;
946   Если (bTreatInputsWithoutChildrenLikeDecorators && FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && FormatTokenInputPair.Value.ChildInputDisplayEntries.Num() == 0)
950     Записывает в PairMode значение ENiagaraInlineDynamicInputFormatTokenUsage::Decorator
952   Иначе
954     Записывает в PairMode значение FormatTokenInputPair.Key.Usage
957   Выбор ветви — switch (PairMode)
959     Ветка ENiagaraInlineDynamicInputFormatTokenUsage::Input
960       Если (bCurrentGroupHasInput)
962         Вызывает OutFormattedGroups.Add(CurrentFormattedGroup)
963         Вызывает CurrentFormattedGroup.Empty()
965       Вызывает CurrentFormattedGroup.Add(FormatTokenInputPair)
966       Записывает в bCurrentGroupHasInput значение true
967       Выходит из ближайшего цикла или switch — break;
968     Ветка ENiagaraInlineDynamicInputFormatTokenUsage::Decorator
969       Вызывает CurrentFormattedGroup.Add(FormatTokenInputPair)
970       Выходит из ближайшего цикла или switch — break;
971     Ветка ENiagaraInlineDynamicInputFormatTokenUsage::LineBreak
972       Если (bIgnoreLinebreaks == false && CurrentFormattedGroup.Num() > 0)
974         Вызывает OutFormattedGroups.Add(CurrentFormattedGroup)
975         Вызывает CurrentFormattedGroup.Empty()
976         Записывает в bCurrentGroupHasInput значение false
978       Выходит из ближайшего цикла или switch — break;
981 Если (CurrentFormattedGroup.Num() > 0)
983   Вызывает OutFormattedGroups.Add(CurrentFormattedGroup)
984   Вызывает CurrentFormattedGroup.Empty()
```

<a id="sym-402334"></a>

## SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 988 · function

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,TSharedPtr<FWidthSynchronize> InputWidthSynchronizer)
```

AST · строки 988–1155

```
994 Объявляет — const UNiagaraNodeFunctionCall* DynamicInputFunctionCall = OwningInput != nullptr && OwningInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic ? OwningInput->GetDynamicInputNode() : nullptr;
997 Объявляет — bool bFormatMatched;
998 Объявляет — TArray<TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>> FormattedRows;
999 Объявляет — TArray<FNiagaraInlineDynamicInputFormatToken> InlineFormat = DynamicInputFunctionCall != nullptr ? DynamicInputFunctionCall->GetScriptData()->InlineGraphFormat : TArray<FNiagaraInlineDynamicInputFormatToken>();
1003 Объявляет — bool bIgnoreLinebreaks = false;
1004 Объявляет — bool bTreatInputsWithoutChildrenLikeDecorators = false;
1005 Вызывает GenerateFormattedGroups(InputDisplayEntries, InlineFormat, bIgnoreLinebreaks, bTreatInputsWithoutChildrenLikeDecorators, bFormatMatched, FormattedRows)
1008 Объявляет — TSharedRef<SGridPanel> InputGrid = SNew(SGridPanel);
1009 Объявляет — int32 GraphNodeRowIndex = 0;
1010 Объявляет — int32 GraphNodeHeaderRowCount = bFormatMatched == false && DynamicInputFunctionCall != nullptr ? 1 : 0;
1011 Объявляет — int32 TotalGraphNodeRowCount = FormattedRows.Num() + GraphNodeHeaderRowCount;
1012 Объявляет — int32 ChildInputsRowIndex = 0;
1014 Объявляет — auto AddGraphNodeRow = [InputGrid, TotalGraphNodeRowCount, InputWidthSynchronizer](int32 GraphNodeRowIndex, bool bHasChildren, TSharedRef<SWidget> Widget) { TSharedPtr<SWidget> RowWidget; if (InputWidthSynchronizer.IsValid()) { InputWidthSynchronizer->AddWidget(Widget); RowWidget = SNew(SBox) .WidthOverride(InputWidthSynchronizer.ToSharedRef(), &FWidthSynchronize::GetMaxDesiredWidth) .Content() [ Widget ]; } else { RowWidget = Widget; } InputGrid->AddSlot(2, GraphNodeRowIndex) .VAlign(GetHorizontalGraphNodeGridVerticalAlignment(GraphNodeRowIndex, TotalGraphNodeRowCount)) .Padding(GetHorizontalGraphNodeGridPadding(GraphNodeRowIndex, TotalGraphNodeRowCount)) [ SNew(SBorder) .BorderImage(GetHorizontalGraphNodeBorderBrush(GraphNodeRowIndex, TotalGraphNodeRowCount)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(GetHorizontalGraphNodeBorderPadding(GraphNodeRowIndex, TotalGraphNodeRowCount, bHasChildren)) [ RowWidget.ToSharedRef() ] ]; };
1047 Если (bFormatMatched == false && DynamicInputFunctionCall != nullptr)
1050   Вызывает AddGraphNodeRow(GraphNodeRowIndex, false, ConstructDynamicInputLabel(OwningInput))
1051   Операция — GraphNodeRowIndex++
1055 Объявляет — TSharedRef<FWidthSynchronize> ChildInputWidthSynchronizer = MakeShared<FWidthSynchronize>();
1056 Вызывает WidthSynchronizers.Add(ChildInputWidthSynchronizer)
1057 Перебор — for (const TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>& FormattedRow : FormattedRows)
1059   Объявляет — FGuid InputId = FGuid::NewGuid();
1060   Объявляет — TOptional<FInputDisplayEntries> RowDisplayEntries;
1061   Объявляет — TSharedPtr<SWidget> RowWidget;
1062   Если (FormattedRow.Num() == 1)
1064     Записывает в RowWidget значение ConstructGraphInputWidgetForFormatTokenInputPair(FormattedRow[0], OwningInput, InputId)
1065     Если (FormattedRow[0].Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
1067       Записывает в RowDisplayEntries значение FormattedRow[0].Value
1070   Иначе
1072     Объявляет — TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
1073     Записывает в RowWidget значение RowBox
1074     Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& FormatTokenInputPair : FormattedRow)
1076       Операция — RowBox->AddSlot() .AutoWidth() [ ConstructGraphInputWidgetForFormatTokenInputPair(FormatTokenInputPair, OwningInput, InputId) ]
1081       Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
1083         Записывает в RowDisplayEntries значение FormatTokenInputPair.Value
1088   Если (RowDisplayEntries.IsSet() && RowDisplayEntries->InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Data)
1090     Объявляет — UNiagaraStackObject* ChildDataObject = RowDisplayEntries->InputEntry->GetChildDataObject();
1091     Если (ChildDataObject != nullptr)
1093       Вызывает ConstructDataInterfaceWidgets(DataInterfaceVerticalBox, RowDisplayEntries.GetValue(), InputId)
1097   Объявляет — bool bIsDynamicInput = RowDisplayEntries.IsSet() && RowDisplayEntries->InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic;
1098   Вызывает AddGraphNodeRow(GraphNodeRowIndex, bIsDynamicInput, RowWidget.ToSharedRef())
1101   Если (RowDisplayEntries.IsSet() && bIsDynamicInput)
1104     Объявляет — FMargin BoxPadding = GetHorizontalGraphNodeBorderPadding(GraphNodeRowIndex, TotalGraphNodeRowCount, true);
1105     Записывает в BoxPadding.Left значение 2
1106     Записывает в BoxPadding.Right значение 2
1107     Операция — InputGrid->AddSlot(1, GraphNodeRowIndex) .VAlign(GetHorizontalGraphNodeGridVerticalAlignment(GraphNodeRowIndex, TotalGraphNodeRowCount)) .Padding(GetHorizontalGraphNodeGridPadding(GraphNodeRowIndex, TotalGraphNodeRowCount)) [ SNew(SBox) .VAlign(VAlign_Top) .Padding(BoxPadding) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Long_Arrow_Right) ] ]
1122     Объявляет — auto FindNextNodeRowWithChildren = [FormattedRows](int32 StartRow) -> int32 { for (int32 NodeRow = StartRow; NodeRow < FormattedRows.Num(); NodeRow++) { for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& RowItem : FormattedRows[NodeRow]) { if (RowItem.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && RowItem.Value.ChildInputDisplayEntries.Num() > 0) { return NodeRow; } } } return INDEX_NONE; };
1137     Объявляет — int32 StartRow = ChildInputsRowIndex;
1138     Объявляет — int32 NextRowWithChildren = FindNextNodeRowWithChildren(GraphNodeRowIndex + 1);
1139     Объявляет — int32 EndRow = GraphNodeHeaderRowCount + (NextRowWithChildren == INDEX_NONE ? FormattedRows.Num() - 1 : NextRowWithChildren - 1);
1142     Объявляет — int32 RowSpan = EndRow - StartRow + 1;
1143     Операция — InputGrid->AddSlot(0, StartRow) .RowSpan(RowSpan) .HAlign(HAlign_Right) [ ConstructHorizontalGraphInputWidgets(RowDisplayEntries->ChildInputDisplayEntries, RowDisplayEntries->InputEntry, DataInterfaceVerticalBox, ChildInputWidthSynchronizer) ]
1149     Обновляет ChildInputsRowIndex операцией += с RowSpan
1151   Операция — GraphNodeRowIndex++
1154 Возвращает InputGrid
```

<a id="sym-402335"></a>

## SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets::__anon7eceacd50202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1015 · function

```
SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets::__anon7eceacd50202(int32 GraphNodeRowIndex, bool bHasChildren, TSharedRef<SWidget> Widget)
```

Лямбда AST · строки 1015–1045

```
1014 Захват лямбды — [InputGrid, TotalGraphNodeRowCount, InputWidthSynchronizer]
1016 Объявляет — TSharedPtr<SWidget> RowWidget;
1017 Если (InputWidthSynchronizer.IsValid())
1019   Вызывает InputWidthSynchronizer->AddWidget(Widget)
1020   Записывает в RowWidget значение SNew(SBox) .WidthOverride(InputWidthSynchronizer.ToSharedRef(), &FWidthSynchronize::GetMaxDesiredWidth) .Content() [ Widget ]
1027 Иначе
1029   Записывает в RowWidget значение Widget
1031 Операция — InputGrid->AddSlot(2, GraphNodeRowIndex) .VAlign(GetHorizontalGraphNodeGridVerticalAlignment(GraphNodeRowIndex, TotalGraphNodeRowCount)) .Padding(GetHorizontalGraphNodeGridPadding(GraphNodeRowIndex, TotalGraphNodeRowCount)) [ SNew(SBorder) .BorderImage(GetHorizontalGraphNodeBorderBrush(GraphNodeRowIndex, TotalGraphNodeRowCount)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(GetHorizontalGraphNodeBorderPadding(GraphNodeRowIndex, TotalGraphNodeRowCount, bHasChildren)) [ RowWidget.ToSharedRef() ] ]
```

<a id="sym-402336"></a>

## SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets::__anon7eceacd50302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1123 · function

```
int32 SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets::__anon7eceacd50302(int32 StartRow)
```

Лямбда AST · строки 1123–1135

```
1122 Захват лямбды — [FormattedRows]
1124 Цикл — for (int32 NodeRow = StartRow; NodeRow < FormattedRows.Num(); NodeRow++)
1126   Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& RowItem : FormattedRows[NodeRow])
1128     Если (RowItem.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && RowItem.Value.ChildInputDisplayEntries.Num() > 0)
1130       Возвращает NodeRow
1134 Возвращает INDEX_NONE
```

<a id="sym-402337"></a>

## SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1157 · function

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox)
```

AST · строки 1157–1318

```
1162 Объявляет — const UNiagaraNodeFunctionCall* DynamicInputFunctionCall = OwningInput != nullptr && OwningInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic ? OwningInput->GetDynamicInputNode() : nullptr;
1165 Объявляет — bool bFormatMatched;
1166 Объявляет — TArray<TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>> FormattedColumns;
1167 Объявляет — TArray<FNiagaraInlineDynamicInputFormatToken> InlineFormat = DynamicInputFunctionCall != nullptr ? DynamicInputFunctionCall->GetScriptData()->InlineGraphFormat : TArray<FNiagaraInlineDynamicInputFormatToken>();
1171 Объявляет — bool bIgnoreLinebreaks = true;
1172 Объявляет — bool bTreatInputsWithoutChildrenLikeDecorators = false;
1173 Вызывает GenerateFormattedGroups(InputDisplayEntries, InlineFormat, bIgnoreLinebreaks, bTreatInputsWithoutChildrenLikeDecorators, bFormatMatched, FormattedColumns)
1176 Объявляет — TSharedRef<SGridPanel> InputGrid = SNew(SGridPanel);
1177 Объявляет — int32 GraphNodeColumnIndex = 0;
1178 Объявляет — int32 ChildInputsColumnIndex = 0;
1179 Объявляет — int32 TotalGraphNodeColumnCount = FormattedColumns.Num();
1180 Объявляет — bool bHasHeaderRow;
1182 Если (bFormatMatched == false && DynamicInputFunctionCall != nullptr)
1185   Записывает в bHasHeaderRow значение true
1186   Объявляет — bool bHasInputs = FormattedColumns.Num() > 0;
1187   Операция — InputGrid->AddSlot(0, 0) .ColumnSpan(TotalGraphNodeColumnCount) .Padding(GetVerticalGraphNodeGridPadding(0, 1)) [ SNew(SBorder) .BorderImage(bHasInputs ? FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Top") : FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Single")) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(bHasInputs ? FMargin(6, 4, 6, 0) : FMargin(6, 4)) [ ConstructDynamicInputLabel(OwningInput) ] ]
1204 Иначе
1206   Записывает в bHasHeaderRow значение false
1209 Объявляет — auto AddGraphNodeColumn = [InputGrid, TotalGraphNodeColumnCount, bHasHeaderRow](int32 GraphNodeColumnIndex, bool bHasChildren, TSharedRef<SWidget> Widget) { InputGrid->AddSlot(GraphNodeColumnIndex, 1) .Padding(GetVerticalGraphNodeGridPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount)) [ SNew(SBorder) .BorderImage(GetVerticalGraphNodeBorderBrush(GraphNodeColumnIndex, TotalGraphNodeColumnCount, bHasHeaderRow)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(GetVerticalGraphNodeBorderPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount)) [ Widget ] ]; };
1227 Объявляет — int32 LastDynamicInputColumnIndex = INDEX_NONE;
1228 Цикл — for (int32 FormattedColumnIndex = 0; FormattedColumnIndex < FormattedColumns.Num(); FormattedColumnIndex++)
1230   Объявляет — TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>* DynamicInputPair = FormattedColumns[FormattedColumnIndex].FindByPredicate([](const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& Pair) { return Pair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && Pair.Value.InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic; });
1232   Если (DynamicInputPair != nullptr)
1234     Записывает в LastDynamicInputColumnIndex значение FormattedColumnIndex
1239 Объявляет — TSharedRef<FWidthSynchronize> ChildInputWidthSynchronizer = MakeShared<FWidthSynchronize>();
1240 Вызывает WidthSynchronizers.Add(ChildInputWidthSynchronizer)
1241 Перебор — for (const TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>& FormattedColumn : FormattedColumns)
1243   Объявляет — FGuid InputId = FGuid::NewGuid();
1244   Объявляет — TOptional<FInputDisplayEntries> ColumnDisplayEntries;
1245   Объявляет — TSharedPtr<SWidget> ColumnWidget;
1246   Если (FormattedColumn.Num() == 1)
1248     Записывает в ColumnWidget значение ConstructGraphInputWidgetForFormatTokenInputPair(FormattedColumn[0], OwningInput, InputId)
1249     Если (FormattedColumn[0].Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
1251       Записывает в ColumnDisplayEntries значение FormattedColumn[0].Value
1254   Иначе
1256     Объявляет — TSharedRef<SHorizontalBox> ColumnBox = SNew(SHorizontalBox);
1257     Записывает в ColumnWidget значение ColumnBox
1258     Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& FormatTokenInputPair : FormattedColumn)
1260       Операция — ColumnBox->AddSlot() .AutoWidth() [ ConstructGraphInputWidgetForFormatTokenInputPair(FormatTokenInputPair, OwningInput, InputId) ]
1265       Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input)
1267         Записывает в ColumnDisplayEntries значение FormatTokenInputPair.Value
1272   Если (ColumnDisplayEntries.IsSet() && ColumnDisplayEntries->InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Data)
1274     Объявляет — UNiagaraStackObject* ChildDataObject = ColumnDisplayEntries->InputEntry->GetChildDataObject();
1275     Если (ChildDataObject != nullptr)
1277       Вызывает ConstructDataInterfaceWidgets(DataInterfaceVerticalBox, ColumnDisplayEntries.GetValue(), InputId)
1281   Объявляет — bool bIsDynamicInput = ColumnDisplayEntries.IsSet() && ColumnDisplayEntries->InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic;
1282   Вызывает AddGraphNodeColumn(GraphNodeColumnIndex, bIsDynamicInput, ColumnWidget.ToSharedRef())
1285   Если (ColumnDisplayEntries.IsSet() && bIsDynamicInput)
1288     Операция — InputGrid->AddSlot(GraphNodeColumnIndex, 3) .VAlign(VAlign_Top) [ ConstructVerticalGraphInputWidgets(ColumnDisplayEntries->ChildInputDisplayEntries, ColumnDisplayEntries->InputEntry, DataInterfaceVerticalBox) ]
1295     Объявляет — FMargin BoxPadding = GetVerticalGraphNodeBorderPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount);
1296     Записывает в BoxPadding.Top значение 2
1297     Записывает в BoxPadding.Bottom значение 2
1298     Операция — InputGrid->AddSlot(GraphNodeColumnIndex, 2) .HAlign(HAlign_Center) .Padding(FMargin(0, -2)) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(12.0f) [ SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Pointer")) .ColorAndOpacity(FStyleColors::DropdownOutline) ] ]
1312     Операция — ChildInputsColumnIndex++
1314   Операция — GraphNodeColumnIndex++
1317 Возвращает InputGrid
```

<a id="sym-402338"></a>

## SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets::__anon7eceacd50402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1210 · function

```
SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets::__anon7eceacd50402(int32 GraphNodeColumnIndex, bool bHasChildren, TSharedRef<SWidget> Widget)
```

Лямбда AST · строки 1210–1224

```
1209 Захват лямбды — [InputGrid, TotalGraphNodeColumnCount, bHasHeaderRow]
1211 Операция — InputGrid->AddSlot(GraphNodeColumnIndex, 1) .Padding(GetVerticalGraphNodeGridPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount)) [ SNew(SBorder) .BorderImage(GetVerticalGraphNodeBorderBrush(GraphNodeColumnIndex, TotalGraphNodeColumnCount, bHasHeaderRow)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(GetVerticalGraphNodeBorderPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount)) [ Widget ] ]
```

<a id="sym-402339"></a>

## SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets::__anon7eceacd50502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1231 · function

```
SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets::__anon7eceacd50502(const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& Pair)
```

Лямбда AST · строки 1231–1231

```
1230 Захват лямбды — []
1231 Возвращает Pair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && Pair.Value.InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic
```

<a id="sym-402340"></a>

## SNiagaraStackInlineDynamicInput::ConstructHybridGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1320 · function

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructHybridGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox)
```

AST · строки 1320–1456

```
1325 Объявляет — const UNiagaraNodeFunctionCall* DynamicInputFunctionCall = OwningInput != nullptr && OwningInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic ? OwningInput->GetDynamicInputNode() : nullptr;
1328 Объявляет — bool bFormatMatched;
1329 Объявляет — TArray<TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>> FormattedColumns;
1330 Объявляет — TArray<FNiagaraInlineDynamicInputFormatToken> InlineFormat = DynamicInputFunctionCall != nullptr ? DynamicInputFunctionCall->GetScriptData()->InlineExpressionFormat : TArray<FNiagaraInlineDynamicInputFormatToken>();
1334 Объявляет — bool bIgnoreLinebreaks = true;
1335 Объявляет — bool bTreatInputsWithoutChildrenLikeDecorators = true;
1336 Вызывает GenerateFormattedGroups(InputDisplayEntries, InlineFormat, bIgnoreLinebreaks, bTreatInputsWithoutChildrenLikeDecorators, bFormatMatched, FormattedColumns)
1339 Объявляет — TSharedRef<SGridPanel> InputGrid = SNew(SGridPanel);
1340 Объявляет — int32 GraphNodeColumnIndex = 0;
1341 Объявляет — bool bNeedsDynamicInputLabel = bFormatMatched == false && DynamicInputFunctionCall != nullptr ? 1 : 0;
1342 Объявляет — int32 TotalGraphNodeColumnCount = FormattedColumns.Num();
1344 Если (bNeedsDynamicInputLabel && FormattedColumns.Num() == 0)
1346   Операция — InputGrid->AddSlot(0, 0) [ SNew(SBorder) .BorderImage(GetHybridGraphNodeBorderBrush(0, 1, 0, 1)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(GetHybridGraphNodeBorderPadding(0, 1, 0, 1)) [ ConstructDynamicInputLabel(OwningInput) ] ]
1361 Перебор — for (const TArray<TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>>& FormattedColumn : FormattedColumns)
1363   Объявляет — FGuid InputId = FGuid::NewGuid();
1364   Объявляет — TOptional<FInputDisplayEntries> ColumnDisplayEntries;
1365   Объявляет — TSharedRef<SGridPanel> ColumnGrid = SNew(SGridPanel);
1366   Вызывает ColumnGrid->SetRowFill(0, 1)
1367   Объявляет — int32 ColumnGridColumnIndex = 0;
1368   Объявляет — int32 TotalColumnGridColumns = FormattedColumn.Num();
1369   Если (bNeedsDynamicInputLabel && GraphNodeColumnIndex == 0)
1371     Операция — TotalColumnGridColumns++
1372     Операция — ColumnGrid->AddSlot(0, 0) [ SNew(SBorder) .BorderImage(GetHybridGraphNodeBorderBrush(GraphNodeColumnIndex, TotalGraphNodeColumnCount, ColumnGridColumnIndex, TotalColumnGridColumns)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(GetHybridGraphNodeBorderPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount, ColumnGridColumnIndex, TotalColumnGridColumns) + FMargin(0, 0, 5, 0)) [ ConstructDynamicInputLabel(OwningInput) ] ]
1384     Операция — ColumnGridColumnIndex++
1387   Перебор — for (const TPair<FNiagaraInlineDynamicInputFormatToken, FInputDisplayEntries>& FormatTokenInputPair : FormattedColumn)
1389     Операция — ColumnGrid->AddSlot(ColumnGridColumnIndex, 0) .HAlign(GetHybridGraphNodeGridHorizontalAlignment(GraphNodeColumnIndex, TotalGraphNodeColumnCount, ColumnGridColumnIndex, TotalColumnGridColumns)) [ SNew(SBorder) .BorderImage(GetHybridGraphNodeBorderBrush(GraphNodeColumnIndex, TotalGraphNodeColumnCount, ColumnGridColumnIndex, TotalColumnGridColumns)) .BorderBackgroundColor(FStyleColors::DropdownOutline) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(GetHybridGraphNodeBorderPadding(GraphNodeColumnIndex, TotalGraphNodeColumnCount, ColumnGridColumnIndex, TotalColumnGridColumns)) [ ConstructGraphInputWidgetForFormatTokenInputPair(FormatTokenInputPair, OwningInput, InputId) ] ]
1402     Если (FormatTokenInputPair.Key.Usage == ENiagaraInlineDynamicInputFormatTokenUsage::Input && FormatTokenInputPair.Value.InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic)
1405       Операция — ColumnGrid->AddSlot(ColumnGridColumnIndex, 1, SGridPanel::Layer(10)) .Padding(FMargin(0.0f, -2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(12.0f) [ SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Pointer")) .ColorAndOpacity(FStyleColors::DropdownOutline) ] ]
1419       Записывает в ColumnDisplayEntries значение FormatTokenInputPair.Value
1421     Если (GraphNodeColumnIndex < TotalGraphNodeColumnCount - 1 && ColumnGridColumnIndex == TotalColumnGridColumns - 1)
1423       Вызывает ColumnGrid->SetColumnFill(ColumnGridColumnIndex, 1)
1425     Операция — ColumnGridColumnIndex++
1428   Если (ColumnDisplayEntries.IsSet() && ColumnDisplayEntries->InputEntry->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Data)
1430     Объявляет — UNiagaraStackObject* ChildDataObject = ColumnDisplayEntries->InputEntry->GetChildDataObject();
1431     Если (ChildDataObject != nullptr)
1433       Вызывает ConstructDataInterfaceWidgets(DataInterfaceVerticalBox, ColumnDisplayEntries.GetValue(), InputId)
1437   Операция — InputGrid->AddSlot(GraphNodeColumnIndex, 0) .VAlign(VAlign_Fill) [ ColumnGrid ]
1444   Если (ColumnDisplayEntries.IsSet())
1446     Операция — InputGrid->AddSlot(GraphNodeColumnIndex, 1) .HAlign(HAlign_Left) [ ConstructHybridGraphInputWidgets(ColumnDisplayEntries->ChildInputDisplayEntries, ColumnDisplayEntries->InputEntry, DataInterfaceVerticalBox) ]
1452   Операция — GraphNodeColumnIndex++
1455 Возвращает InputGrid
```

<a id="sym-402341"></a>

## SNiagaraStackInlineDynamicInput::ConstructDataInterfaceWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1458 · function

```
void SNiagaraStackInlineDynamicInput::ConstructDataInterfaceWidgets(TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId)
```

AST · строки 1458–1511

```
1460 Объявляет — UNiagaraStackFunctionInput* FunctionInput = InputDisplayEntries.InputEntry;
1461 Объявляет — UNiagaraStackObject* DataInterfaceObject = InputDisplayEntries.ChildObjectEntry;
1462 Если (DataInterfaceObject->GetObject() == nullptr)
1464   Завершает вызов без значения
1467 Объявляет — TSharedRef<FNiagaraObjectSelection> SelectedObject = MakeShared<FNiagaraObjectSelection>();
1468 Вызывает SelectedObject->SetSelectedObject(DataInterfaceObject->GetObject())
1469 Операция — DataInterfaceVerticalBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0, 5, 0, 0) [ SNew(SNiagaraStackInlineDynamicInputExpressionTokenBorder, FunctionInput, InputId) .HoveredInputId(this, &SNiagaraStackInlineDynamicInput::GetHoveredInputId) .OnHoveredChanged(this, &SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SBox) .WidthOverride(TextIconSize) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(UNiagaraStackFunctionInput::EValueMode::Data)) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Data)) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode::Data))) ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(FunctionInput->GetInputType().GetClass()->GetDisplayNameText()) ] ] ] + SVerticalBox::Slot() .Padding(0, 5, 0, 0) [ SNew(SNiagaraSelectedObjectsDetails, SelectedObject) ] ]
```

<a id="sym-402342"></a>

## SNiagaraStackInlineDynamicInput::GetHoveredInputId

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1513 · function

```
FGuid SNiagaraStackInlineDynamicInput::GetHoveredInputId() const
```

AST · строки 1513–1516

```
1515 Возвращает HoveredInputId
```

<a id="sym-402343"></a>

## SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1518 · function

```
void SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged(FGuid InputId,bool bOutlineIsHovered)
```

AST · строки 1518–1531

```
1520 Если (bOutlineIsHovered)
1522   Записывает в HoveredInputId значение InputId
1524 Иначе
1526   Если (HoveredInputId == InputId)
1528     Записывает в HoveredInputId значение FGuid()
```

<a id="sym-402344"></a>

## SNiagaraStackInlineDynamicInput::GetEditConditionCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1533 · function

```
EVisibility SNiagaraStackInlineDynamicInput::GetEditConditionCheckBoxVisibility(UNiagaraStackFunctionInput * FunctionInput) const
```

AST · строки 1533–1536

```
1535 Возвращает FunctionInput->GetHasEditCondition() && FunctionInput->GetShowEditConditionInline() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402345"></a>

## SNiagaraStackInlineDynamicInput::GetEditConditionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1538 · function

```
ECheckBoxState SNiagaraStackInlineDynamicInput::GetEditConditionCheckState(UNiagaraStackFunctionInput * FunctionInput) const
```

AST · строки 1538–1541

```
1540 Возвращает FunctionInput->GetHasEditCondition() && FunctionInput->GetEditConditionEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402346"></a>

## SNiagaraStackInlineDynamicInput::OnEditConditionCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1543 · function

```
void SNiagaraStackInlineDynamicInput::OnEditConditionCheckStateChanged(ECheckBoxState InCheckState,UNiagaraStackFunctionInput * FunctionInput)
```

Передаёт управление FunctionInput->SetEditConditionEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 1543–1546

```
1545 Вызывает FunctionInput->SetEditConditionEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-402347"></a>

## SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.cpp, строка 1548 · function

```
EVisibility SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility(FGuid InputId) const
```

AST · строки 1548–1551

```
1550 Возвращает InputId == HoveredInputId ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-402348"></a>

## SNiagaraStackInlineDynamicInput::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 16 · function

```
SNiagaraStackInlineDynamicInput::SLATE_BEGIN_ARGS(SNiagaraStackInlineDynamicInput)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-402349"></a>

## SNiagaraStackInlineDynamicInput::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 17 · prototype

```
SNiagaraStackInlineDynamicInput::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402350"></a>

## SNiagaraStackInlineDynamicInput::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 19 · prototype

```
void SNiagaraStackInlineDynamicInput::Construct(const FArguments & InArgs,UNiagaraStackFunctionInput * InFunctionInput)
```

[Разбор связанной реализации](symbols-0403.md#sym-402305)

<a id="sym-402351"></a>

## SNiagaraStackInlineDynamicInput::FInputDisplayEntries::FInputDisplayEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 24 · function

```
SNiagaraStackInlineDynamicInput::FInputDisplayEntries::FInputDisplayEntries()
```

AST · строки 24–28

```
25 Инициализирует — : InputEntry(nullptr) , ChildObjectEntry(nullptr)
27 Пустое тело функции.
```

<a id="sym-402352"></a>

## SNiagaraStackInlineDynamicInput::FInputDisplayEntries::operator ==

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 30 · function

```
bool SNiagaraStackInlineDynamicInput::FInputDisplayEntries::operator ==(const FInputDisplayEntries & Other) const
```

AST · строки 30–36

```
32 Возвращает InputEntry == Other.InputEntry && ChildInputDisplayEntries == Other.ChildInputDisplayEntries && ChildObjectEntry == Other.ChildObjectEntry
```

<a id="sym-402353"></a>

## SNiagaraStackInlineDynamicInput::FInputDisplayEntries::operator !=

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 38 · function

```
bool SNiagaraStackInlineDynamicInput::FInputDisplayEntries::operator !=(const FInputDisplayEntries & Other) const
```

AST · строки 38–38

```
38 Возвращает !(*this == Other)
```

<a id="sym-402354"></a>

## SNiagaraStackInlineDynamicInput::FWidthSynchronize::AddWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 48 · prototype

```
void SNiagaraStackInlineDynamicInput::FWidthSynchronize::AddWidget(TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0403.md#sym-402330)

<a id="sym-402355"></a>

## SNiagaraStackInlineDynamicInput::FWidthSynchronize::GetMaxDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 49 · prototype

```
FOptionalSize SNiagaraStackInlineDynamicInput::FWidthSynchronize::GetMaxDesiredWidth() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402331)

<a id="sym-402356"></a>

## SNiagaraStackInlineDynamicInput::CollectInputDisplayEntriesRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 55 · prototype

```
FInputDisplayEntries SNiagaraStackInlineDynamicInput::CollectInputDisplayEntriesRecursive(UNiagaraStackFunctionInput * Input)
```

[Разбор связанной реализации](symbols-0403.md#sym-402306)

<a id="sym-402357"></a>

## SNiagaraStackInlineDynamicInput::RootFunctionInputStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 57 · prototype

```
void SNiagaraStackInlineDynamicInput::RootFunctionInputStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0403.md#sym-402307)

<a id="sym-402358"></a>

## SNiagaraStackInlineDynamicInput::RootFunctionInputValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 59 · prototype

```
void SNiagaraStackInlineDynamicInput::RootFunctionInputValueChanged()
```

[Разбор связанной реализации](symbols-0403.md#sym-402308)

<a id="sym-402359"></a>

## SNiagaraStackInlineDynamicInput::TryMatchFormatInputs

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 61 · prototype

```
bool SNiagaraStackInlineDynamicInput::TryMatchFormatInputs(const TArray<FInputDisplayEntries> & ChildInputs,const TArray<FNiagaraInlineDynamicInputFormatToken> & InlineFormat,TArray<TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries>> & OutMatchedFormatInputs)
```

[Разбор связанной реализации](symbols-0403.md#sym-402309)

<a id="sym-402360"></a>

## SNiagaraStackInlineDynamicInput::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 66 · prototype

```
void SNiagaraStackInlineDynamicInput::ConstructChildren()
```

[Разбор связанной реализации](symbols-0403.md#sym-402311)

<a id="sym-402361"></a>

## SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 68 · prototype

```
void SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionInputWidgets(TSharedRef<SWrapBox> ExpressionWrapBox,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId,bool bIsRootInput)
```

[Разбор связанной реализации](symbols-0403.md#sym-402315)

<a id="sym-402362"></a>

## SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionDynamicInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 70 · prototype

```
void SNiagaraStackInlineDynamicInput::ConstructWrappedExpressionDynamicInputWidgets(TSharedRef<SWrapBox> ExpressionWrapBox,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId,bool bIsRootInput)
```

[Разбор связанной реализации](symbols-0403.md#sym-402318)

<a id="sym-402363"></a>

## SNiagaraStackInlineDynamicInput::ConstructGraphInputWidgetForFormatTokenInputPair

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 72 · prototype

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructGraphInputWidgetForFormatTokenInputPair(const TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries> & FormatTokenInputPair,const UNiagaraStackFunctionInput * OwningInput,FGuid InputId)
```

[Разбор связанной реализации](symbols-0403.md#sym-402332)

<a id="sym-402364"></a>

## SNiagaraStackInlineDynamicInput::GenerateFormattedGroups

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 77 · prototype

```
void SNiagaraStackInlineDynamicInput::GenerateFormattedGroups(const TArray<FInputDisplayEntries> & InputDisplayEntries,const TArray<FNiagaraInlineDynamicInputFormatToken> & InlineFormat,bool bIgnoreLinebreaks,bool bTreatInputsWithoutChildrenLikeDecorators,bool & bOutFormatMatched,TArray<TArray<TPair<FNiagaraInlineDynamicInputFormatToken,FInputDisplayEntries>>> & OutFormattedGroups)
```

[Разбор связанной реализации](symbols-0403.md#sym-402333)

<a id="sym-402365"></a>

## SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 85 · prototype

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructHorizontalGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox,TSharedPtr<FWidthSynchronize> InputWidthSynchronizer)
```

[Разбор связанной реализации](symbols-0403.md#sym-402334)

<a id="sym-402366"></a>

## SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 91 · prototype

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructVerticalGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402337)

<a id="sym-402367"></a>

## SNiagaraStackInlineDynamicInput::ConstructHybridGraphInputWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 96 · prototype

```
TSharedRef<SWidget> SNiagaraStackInlineDynamicInput::ConstructHybridGraphInputWidgets(const TArray<FInputDisplayEntries> & InputDisplayEntries,const UNiagaraStackFunctionInput * OwningInput,TSharedRef<SVerticalBox> DataInterfaceVerticalBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402340)

<a id="sym-402368"></a>

## SNiagaraStackInlineDynamicInput::ConstructDataInterfaceWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 101 · prototype

```
void SNiagaraStackInlineDynamicInput::ConstructDataInterfaceWidgets(TSharedRef<SVerticalBox> DataInterfaceVerticalBox,const FInputDisplayEntries & InputDisplayEntries,FGuid InputId)
```

[Разбор связанной реализации](symbols-0403.md#sym-402341)

<a id="sym-402369"></a>

## SNiagaraStackInlineDynamicInput::GetHoveredInputId

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 103 · prototype

```
FGuid SNiagaraStackInlineDynamicInput::GetHoveredInputId() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402342)

<a id="sym-402370"></a>

## SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 105 · prototype

```
void SNiagaraStackInlineDynamicInput::OnFormatTokenOutlineHoveredChanged(FGuid InputId,bool bIsHovered)
```

[Разбор связанной реализации](symbols-0403.md#sym-402343)

<a id="sym-402371"></a>

## SNiagaraStackInlineDynamicInput::GetEditConditionCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 107 · prototype

```
EVisibility SNiagaraStackInlineDynamicInput::GetEditConditionCheckBoxVisibility(UNiagaraStackFunctionInput * FunctionInput) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402344)

<a id="sym-402372"></a>

## SNiagaraStackInlineDynamicInput::GetEditConditionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 109 · prototype

```
ECheckBoxState SNiagaraStackInlineDynamicInput::GetEditConditionCheckState(UNiagaraStackFunctionInput * FunctionInput) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402345)

<a id="sym-402373"></a>

## SNiagaraStackInlineDynamicInput::OnEditConditionCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 111 · prototype

```
void SNiagaraStackInlineDynamicInput::OnEditConditionCheckStateChanged(ECheckBoxState InCheckState,UNiagaraStackFunctionInput * FunctionInput)
```

[Разбор связанной реализации](symbols-0403.md#sym-402346)

<a id="sym-402374"></a>

## SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackInlineDynamicInput.h, строка 113 · prototype

```
EVisibility SNiagaraStackInlineDynamicInput::GetCompactActionMenuButtonVisibility(FGuid InputId) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402347)

<a id="sym-402375"></a>

## SNiagaraStackIssueIcon::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 21 · function

```
void SNiagaraStackIssueIcon::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel,UNiagaraStackEntry * InStackEntry)
```

AST · строки 21–88

```
23 Записывает в StackViewModel значение InStackViewModel
24 Записывает в StackEntry значение InStackEntry
25 Записывает в IconMode значение InArgs._IconMode
26 Если (StackEntry != nullptr)
28   Вызывает StackEntry->OnStructureChanged().AddSP(this, &SNiagaraStackIssueIcon::UpdateFromEntry)
31 Объявляет — TSharedPtr<SWidget> IconWidget;
32 Если (IconMode == EIconMode::Normal)
34   Записывает в IconWidget значение SNew(SBox) .IsEnabled(this, &SNiagaraStackIssueIcon::GetIconIsEnabled) .ToolTipText(this, &SNiagaraStackIssueIcon::GetIconToolTip) .HeightOverride(this, &SNiagaraStackIssueIcon::GetIconHeight) .WidthOverride(NormalSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SNiagaraStackIssueIcon::GetIconBrush) ]
47   Если (InArgs._OnClicked.IsBound())
49     Объявляет — TSharedRef<SButton> IconButton = SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(InArgs._OnClicked) .Content() [ IconWidget.ToSharedRef() ];
59     Записывает в IconWidget значение IconButton
62 Иначе
62   Если (IconMode == EIconMode::Compact)
64     Записывает в IconWidget значение SNew(SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.ModuleHighlightLarge")) .BorderBackgroundColor(FStyleColors::Panel) .IsEnabled(this, &SNiagaraStackIssueIcon::GetIconIsEnabled) .ToolTipText(this, &SNiagaraStackIssueIcon::GetIconToolTip) [ SNew(SBox) .HeightOverride(this, &SNiagaraStackIssueIcon::GetIconHeight) .WidthOverride(CompactSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SNiagaraStackIssueIcon::GetIconBrush) ] ]
83 Операция — ChildSlot [ IconWidget.ToSharedRef() ]
87 Вызывает UpdateFromEntry(ENiagaraStructureChangedFlags::StructureChanged)
```

<a id="sym-402376"></a>

## SNiagaraStackIssueIcon::~SNiagaraStackIssueIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 90 · function

```
SNiagaraStackIssueIcon::~SNiagaraStackIssueIcon()
```

AST · строки 90–96

```
92 Если (StackEntry.IsValid())
94   Вызывает StackEntry->OnStructureChanged().RemoveAll(this)
```

<a id="sym-402377"></a>

## SNiagaraStackIssueIcon::GetIconIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 98 · function

```
bool SNiagaraStackIssueIcon::GetIconIsEnabled() const
```

AST · строки 98–101

```
100 Возвращает StackEntry.IsValid() && StackEntry->IsFinalized() == false && StackEntry->GetOwnerIsEnabled() && StackEntry->GetIsEnabled()
```

<a id="sym-402378"></a>

## SNiagaraStackIssueIcon::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 103 · function

```
const FSlateBrush * SNiagaraStackIssueIcon::GetIconBrush() const
```

AST · строки 103–106

```
105 Возвращает IconBrush
```

<a id="sym-402379"></a>

## SNiagaraStackIssueIcon::GetIconToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 108 · function

```
FText SNiagaraStackIssueIcon::GetIconToolTip() const
```

AST · строки 108–229

```
110 Если (IconToolTipCache.IsSet() == false)
112   Если (StackEntry.IsValid() == false || StackEntry->IsFinalized())
114     Записывает в IconToolTipCache значение FText()
116   Иначе
118     Объявляет — FTextBuilder ToolTipBuilder;
119     Объявляет — TArray<FText> ToolTipParts;
120     Если (StackEntry->GetTotalNumberOfErrorIssues() > 0)
122       Если (StackEntry->GetTotalNumberOfErrorIssues() == 1)
124         Вызывает ToolTipParts.Add(LOCTEXT("ErrorFormatSingle", "1 error"))
126       Иначе
128         Вызывает ToolTipParts.Add(FText::Format(LOCTEXT("ErrorFormatMultiple", "{0} errors"), FText::AsNumber(StackEntry->GetTotalNumberOfErrorIssues())))
131     Если (StackEntry->GetTotalNumberOfWarningIssues() > 0)
133       Если (StackEntry->GetTotalNumberOfWarningIssues() == 1)
135         Вызывает ToolTipParts.Add(LOCTEXT("WarningFormatSingle", "1 warning"))
137       Иначе
139         Вызывает ToolTipParts.Add(FText::Format(LOCTEXT("WarningFormatMultiple", "{0} warnings"), FText::AsNumber(StackEntry->GetTotalNumberOfWarningIssues())))
142     Если (StackEntry->GetTotalNumberOfInfoIssues() > 0)
144       Если (StackEntry->GetTotalNumberOfInfoIssues() == 1)
146         Вызывает ToolTipParts.Add(LOCTEXT("InfoFormatSingle", "1 info"))
148       Иначе
150         Вызывает ToolTipParts.Add(FText::Format(LOCTEXT("InfoFormatMultiple", "{0} infos"), FText::AsNumber(StackEntry->GetTotalNumberOfInfoIssues())))
154     Если (ToolTipParts.Num() == 4)
156       Вызывает ToolTipBuilder.AppendLineFormat(LOCTEXT("FourPartFormat", "{0}, {1}, {2}, and {3}"), ToolTipParts[0], ToolTipParts[1], ToolTipParts[2], ToolTipParts[3])
158     Иначе
158       Если (ToolTipParts.Num() == 3)
160         Вызывает ToolTipBuilder.AppendLineFormat(LOCTEXT("ThreePartFormat", "{0}, {1}, and {2}"), ToolTipParts[0], ToolTipParts[1], ToolTipParts[2])
162       Иначе
162         Если (ToolTipParts.Num() == 2)
164           Вызывает ToolTipBuilder.AppendLineFormat(LOCTEXT("TwoPartFormat", "{0} and {1}"), ToolTipParts[0], ToolTipParts[1])
166         Иначе
166           Если (ToolTipParts.Num() == 1)
168             Вызывает ToolTipBuilder.AppendLine(ToolTipParts[0])
171     Объявляет — FText IssueLineFormat = LOCTEXT("IssueLineFormat", "{0} - {1} - {2}");
172     Объявляет — auto SeverityToText = [](EStackIssueSeverity Severity) { switch (Severity) { case EStackIssueSeverity::Error: return LOCTEXT("Error", "Error"); case EStackIssueSeverity::Warning: return LOCTEXT("Warning", "Warning"); case EStackIssueSeverity::Info: return LOCTEXT("Issue", "Issue"); default: return FText(); } };
187     Объявляет — auto GetFullDisplayName = [](const UNiagaraStackViewModel* InStackViewModel, UNiagaraStackEntry* EntryWithIssue) { TArray<UNiagaraStackEntry*> EntryPath; InStackViewModel->GetPathForEntry(EntryWithIssue, EntryPath); EntryPath.Add(EntryWithIssue); TArray<FText> DisplayNameParts; for (UNiagaraStackEntry* Entry : EntryPath) { if (Entry->GetDisplayName().IsEmpty() == false) { DisplayNameParts.Add(Entry->GetDisplayName()); } } return FText::Join(LOCTEXT("DisplayNameJoinDelimiter", " - "), DisplayNameParts); };
203     Объявляет — int32 IssueLinesAppended = 0;
204     Объявляет — int32 MaxIssueLines = 5;
205     Объявляет — int32 TotalIssues = 0;
206     Объявляет — TArray<UNiagaraStackEntry*> EntriesToCheck;
207     Вызывает EntriesToCheck.Add(StackEntry.Get())
208     Вызывает EntriesToCheck.Append(StackEntry->GetAllChildrenWithIssues())
209     Перебор — for (UNiagaraStackEntry* EntryToCheck : EntriesToCheck)
211       Цикл — for (int32 IssueIndex = 0; IssueIndex < EntryToCheck->GetIssues().Num() && IssueLinesAppended < MaxIssueLines; IssueIndex++, IssueLinesAppended++)
213         Объявляет — const UNiagaraStackEntry::FStackIssue& Issue = EntryToCheck->GetIssues()[IssueIndex];
214         Вызывает ToolTipBuilder.AppendLineFormat(IssueLineFormat, GetFullDisplayName(StackViewModel, EntryToCheck), SeverityToText(Issue.GetSeverity()), Issue.GetShortDescription())
216       Обновляет TotalIssues операцией += с EntryToCheck->GetIssues().Num()
219     Если (TotalIssues > MaxIssueLines)
221       Вызывает ToolTipBuilder.AppendLineFormat(LOCTEXT("MoreIssuesFormat", "(And {0} more {0}|plural(one=issue,other=issues)...)"), FText::AsNumber(TotalIssues - MaxIssueLines))
225     Записывает в IconToolTipCache значение ToolTipBuilder.ToText()
228 Возвращает IconToolTipCache.GetValue()
```

<a id="sym-402380"></a>

## SNiagaraStackIssueIcon::GetIconToolTip::__anon2b3ac2330102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 173 · function

```
SNiagaraStackIssueIcon::GetIconToolTip::__anon2b3ac2330102(EStackIssueSeverity Severity)
```

Лямбда AST · строки 173–185

```
172 Захват лямбды — []
174 Выбор ветви — switch (Severity)
176   Ветка EStackIssueSeverity::Error
177     Возвращает LOCTEXT("Error", "Error")
178   Ветка EStackIssueSeverity::Warning
179     Возвращает LOCTEXT("Warning", "Warning")
180   Ветка EStackIssueSeverity::Info
181     Возвращает LOCTEXT("Issue", "Issue")
182   Ветка default
183     Возвращает FText()
```

<a id="sym-402381"></a>

## SNiagaraStackIssueIcon::GetIconToolTip::__anon2b3ac2330202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 188 · function

```
SNiagaraStackIssueIcon::GetIconToolTip::__anon2b3ac2330202(const UNiagaraStackViewModel* InStackViewModel, UNiagaraStackEntry* EntryWithIssue)
```

Лямбда AST · строки 188–201

```
187 Захват лямбды — []
189 Объявляет — TArray<UNiagaraStackEntry*> EntryPath;
190 Вызывает InStackViewModel->GetPathForEntry(EntryWithIssue, EntryPath)
191 Вызывает EntryPath.Add(EntryWithIssue)
192 Объявляет — TArray<FText> DisplayNameParts;
193 Перебор — for (UNiagaraStackEntry* Entry : EntryPath)
195   Если (Entry->GetDisplayName().IsEmpty() == false)
197     Вызывает DisplayNameParts.Add(Entry->GetDisplayName())
200 Возвращает FText::Join(LOCTEXT("DisplayNameJoinDelimiter", " - "), DisplayNameParts)
```

<a id="sym-402382"></a>

## SNiagaraStackIssueIcon::GetIconHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 231 · function

```
FOptionalSize SNiagaraStackIssueIcon::GetIconHeight() const
```

AST · строки 231–234

```
233 Возвращает IconHeight
```

<a id="sym-402383"></a>

## SNiagaraStackIssueIcon::UpdateFromEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.cpp, строка 236 · function

```
void SNiagaraStackIssueIcon::UpdateFromEntry(ENiagaraStructureChangedFlags Flags)
```

AST · строки 236–267

```
238 Если (StackEntry.IsValid() == false || StackEntry->IsFinalized() || StackEntry->HasIssuesOrAnyChildHasIssues() == false)
240   Записывает в IconBrush значение FAppStyle::GetBrush("NoBrush")
241   Записывает в IconHeight значение 0
242   Записывает в IconToolTipCache значение FText()
243   Завершает вызов без значения
246 Записывает в IconHeight значение IconMode == EIconMode::Compact ? CompactSize : NormalSize
247 Если (StackEntry->GetTotalNumberOfErrorIssues() > 0)
249   Записывает в IconBrush значение IconMode == EIconMode::Compact ? FNiagaraEditorWidgetsStyle::Get().GetBrush("Niagara.CompactStackIssue.Error") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
253 Иначе
253   Если (StackEntry->GetTotalNumberOfWarningIssues() > 0)
255     Записывает в IconBrush значение IconMode == EIconMode::Compact ? FNiagaraEditorWidgetsStyle::Get().GetBrush("Niagara.CompactStackIssue.Warning") : FAppStyle::Get().GetBrush("Icons.WarningWithColor")
259   Иначе
259     Если (StackEntry->GetTotalNumberOfInfoIssues() > 0)
261       Записывает в IconBrush значение IconMode == EIconMode::Compact ? FNiagaraEditorWidgetsStyle::Get().GetBrush("Niagara.CompactStackIssue.Info") : FAppStyle::Get().GetBrush("Icons.InfoWithColor")
266 Вызывает IconToolTipCache.Reset()
```

<a id="sym-402384"></a>

## SNiagaraStackIssueIcon::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 24 · function

```
SNiagaraStackIssueIcon::SLATE_BEGIN_ARGS(SNiagaraStackIssueIcon)
```

AST · строки 24–26

```
25 Инициализирует — : _IconMode(EIconMode::Normal)
26 Пустое тело функции.
```

<a id="sym-402385"></a>

## SNiagaraStackIssueIcon::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 27 · prototype

```
SNiagaraStackIssueIcon::SLATE_ARGUMENT(EIconMode,IconMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-402386"></a>

## SNiagaraStackIssueIcon::~SNiagaraStackIssueIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 33 · prototype

```
SNiagaraStackIssueIcon::~SNiagaraStackIssueIcon()
```

[Разбор связанной реализации](symbols-0403.md#sym-402376)

<a id="sym-402387"></a>

## SNiagaraStackIssueIcon::GetIconIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 36 · prototype

```
bool SNiagaraStackIssueIcon::GetIconIsEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402377)

<a id="sym-402388"></a>

## SNiagaraStackIssueIcon::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 38 · prototype

```
const FSlateBrush * SNiagaraStackIssueIcon::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402378)

<a id="sym-402389"></a>

## SNiagaraStackIssueIcon::GetIconToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 39 · prototype

```
FText SNiagaraStackIssueIcon::GetIconToolTip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402379)

<a id="sym-402390"></a>

## SNiagaraStackIssueIcon::GetIconHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 40 · prototype

```
FOptionalSize SNiagaraStackIssueIcon::GetIconHeight() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402382)

<a id="sym-402391"></a>

## SNiagaraStackIssueIcon::GetCompactIconBorderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 41 · prototype

```
EVisibility SNiagaraStackIssueIcon::GetCompactIconBorderVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-402392"></a>

## SNiagaraStackIssueIcon::UpdateFromEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackIssueIcon.h, строка 43 · prototype

```
void SNiagaraStackIssueIcon::UpdateFromEntry(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0403.md#sym-402383)

<a id="sym-402393"></a>

## SNiagaraStackItemHeaderValue::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 28 · function

```
SNiagaraStackItemHeaderValue::SLATE_BEGIN_ARGS(SNiagaraStackItemHeaderValue)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-402394"></a>

## SNiagaraStackItemHeaderValue::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 29 · prototype

```
SNiagaraStackItemHeaderValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402395"></a>

## SNiagaraStackItemHeaderValue::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 31 · function

```
void SNiagaraStackItemHeaderValue::Construct(const FArguments & InArgs,TSharedRef<INiagaraStackItemHeaderValueHandler> InHeaderValueHandler)
```

AST · строки 31–53

```
33 Записывает в HeaderValueHandler значение InHeaderValueHandler
35 Объявляет — TSharedPtr<SWidget> ChildWidget;
36 Если (HeaderValueHandler->GetMode() == INiagaraStackItemHeaderValueHandler::EValueMode::BoolToggle)
38   Записывает в ChildWidget значение ConstructBoolToggle()
40 Иначе
40   Если (HeaderValueHandler->GetMode() == INiagaraStackItemHeaderValueHandler::EValueMode::EnumDropDown)
42     Записывает в ChildWidget значение ConstructEnumDropDown()
44   Иначе
46     Записывает в ChildWidget значение SNullWidget::NullWidget
49 Операция — ChildSlot [ ChildWidget.ToSharedRef() ]
```

<a id="sym-402396"></a>

## SNiagaraStackItemHeaderValue::ConstructEnumDropDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 56 · function

```
TSharedRef<SWidget> SNiagaraStackItemHeaderValue::ConstructEnumDropDown()
```

AST · строки 56–123

```
58 Объявляет — TSharedRef<SWidget> EnumWidget = SNew(SEnumComboBox, HeaderValueHandler->GetEnum()) .ComboButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FComboButtonStyle>("NiagaraEditor.Stack.CompactComboButton")) .CurrentValue(HeaderValueHandler.ToSharedRef(), &INiagaraStackItemHeaderValueHandler::GetEnumValue) .ContentPadding(FMargin(2, 0)) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemHeaderValueText") .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &SNiagaraStackItemHeaderValue::EnumValueChanged));
65 Объявляет — TSharedPtr<SWidget> IconWidget;
66 Если (HeaderValueHandler->GetIconBrush() != nullptr)
68   Записывает в IconWidget значение SNew(SImage) .Image(HeaderValueHandler->GetIconBrush()) .DesiredSizeOverride(FVector2D(14.0f, 14.0f))
73 Объявляет — TSharedPtr<SWidget> LabelWidget;
74 Если (HeaderValueHandler->GetLabelText().IsEmpty() == false)
76   Записывает в LabelWidget значение SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemHeaderValueLabelText") .Text(HeaderValueHandler->GetLabelText())
81 Если (IconWidget.IsValid() || LabelWidget.IsValid())
83   Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
84   Если (IconWidget.IsValid())
86     Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 5, 0) [ IconWidget.ToSharedRef() ]
95   Если (LabelWidget.IsValid())
97     Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 5, 0) [ LabelWidget.ToSharedRef() ]
106   Операция — ContentBox->AddSlot() .AutoWidth() [ EnumWidget ]
112   Возвращает SNew(SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush(TEXT("NiagaraEditor.Stack.ItemHeaderValue.BackgroundBrush"))) .Padding(7, 2, 2, 2) [ ContentBox ]
119 Иначе
121   Возвращает EnumWidget
```

<a id="sym-402397"></a>

## SNiagaraStackItemHeaderValue::ConstructBoolToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 125 · function

```
TSharedRef<SWidget> SNiagaraStackItemHeaderValue::ConstructBoolToggle()
```

AST · строки 125–156

```
127 Если (HeaderValueHandler->GetIconBrush() != nullptr)
129   Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .ToolTipText(HeaderValueHandler->GetLabelText()) .OnCheckStateChanged(this, &SNiagaraStackItemHeaderValue::BoolCheckStateChanged) .IsChecked(this, &SNiagaraStackItemHeaderValue::GetBoolCheckState) .Padding(FMargin(4, 2)) [ SNew(SImage) .Image(HeaderValueHandler->GetIconBrush()) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) ]
142 Если (HeaderValueHandler->GetLabelText().IsEmpty() == false)
144   Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SNiagaraStackItemHeaderValue::BoolCheckStateChanged) .IsChecked(this, &SNiagaraStackItemHeaderValue::GetBoolCheckState) [ SNew(STextBlock) .Text(HeaderValueHandler->GetLabelText()) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") ]
155 Возвращает SNullWidget::NullWidget
```

<a id="sym-402398"></a>

## SNiagaraStackItemHeaderValue::EnumValueChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 158 · function

```
void SNiagaraStackItemHeaderValue::EnumValueChanged(int32 Value,ESelectInfo::Type SelectionType)
```

Передаёт управление HeaderValueHandler->NotifyEnumValueChanged с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает HeaderValueHandler->NotifyEnumValueChanged(Value)
```

<a id="sym-402399"></a>

## SNiagaraStackItemHeaderValue::GetBoolCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 163 · function

```
ECheckBoxState SNiagaraStackItemHeaderValue::GetBoolCheckState() const
```

AST · строки 163–166

```
165 Возвращает HeaderValueHandler->GetBoolValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402400"></a>

## SNiagaraStackItemHeaderValue::BoolCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 168 · function

```
void SNiagaraStackItemHeaderValue::BoolCheckStateChanged(ECheckBoxState InCheckState)
```

Передаёт управление HeaderValueHandler->NotifyBoolValueChanged с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает HeaderValueHandler->NotifyBoolValueChanged(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-402401"></a>

## SNiagaraStackItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 177 · function

```
void SNiagaraStackItem::Construct(const FArguments & InArgs,UNiagaraStackItem & InItem,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 177–344

```
179 Записывает в Item значение &InItem
180 Записывает в StackEntryItem значение Item
181 Записывает в StackViewModel значение InStackViewModel
183 Объявляет — TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
186 Если (Item->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Brush)
188   Операция — RowBox->AddSlot() .Padding(2, 0, 3, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image_UObject(Item, &UNiagaraStackItem::GetIconBrush) ]
199 Если (Item->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Text)
201   Операция — RowBox->AddSlot() .Padding(2, 0, 3, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(Item->GetIconText()) ]
213 Операция — RowBox->AddSlot() .Padding(2, 0, 10, 0) .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(DisplayNameWidget, SNiagaraStackDisplayName, InItem, *InStackViewModel) .NameStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemText") .EditableNameStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.EditableItemText") ]
224 Вызывает ConstructHeaderValues(RowBox)
227 Вызывает AddCustomRowWidgets(RowBox)
230 Если (Item->SupportsEditMode())
232   Объявляет — TSharedPtr<SButton> EditButton;
234   Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SAssignNew(EditButton, SButton) .IsFocusable(false) .ToolTipText(this, &SNiagaraStackItem::GetEditModeButtonToolTipText) .ButtonStyle(FAppStyle::Get(), "RoundButton") .OnClicked(this, &SNiagaraStackItem::EditModeButtonClicked) .ContentPadding(1) .Visibility(this, &SNiagaraStackItem::IsEditButtonVisible) ]
248   Если (Item->GetEditModeButtonText().IsSet())
250     Вызывает EditButton->SetContent ( SNew(STextBlock) .Text(Item->GetEditModeButtonText().GetValue()) )
256   Иначе
258     Вызывает EditButton->SetContent ( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) )
267 Если (Item->SupportsResetToBase())
269   Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SButton) .Visibility(this, &SNiagaraStackItem::GetResetToBaseButtonVisibility) .IsFocusable(false) .ToolTipText(this, &SNiagaraStackItem::GetResetToBaseButtonToolTipText) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .OnClicked(this, &SNiagaraStackItem::ResetToBaseButtonClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor(FLinearColor::Green)) ] ]
291 Если (Item->SupportsInheritance())
293   Операция — RowBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SNiagaraStackInheritanceIcon, Item) ]
303 Если (Item->SupportsDelete())
305   Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(this, &SNiagaraStackItem::GetDeleteButtonToolTipText) .Visibility(this, &SNiagaraStackItem::GetDeleteButtonVisibility) .OnClicked(this, &SNiagaraStackItem::DeleteClicked) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
326 Если (Item->SupportsChangeEnabled())
328   Операция — RowBox->AddSlot() .Padding(0) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SNiagaraStackItem::CheckEnabledStatus) .OnCheckStateChanged(this, &SNiagaraStackItem::OnCheckStateChanged) .IsEnabled(this, &SNiagaraStackItem::GetEnabledCheckBoxEnabled) ]
339 Операция — ChildSlot [ // Allow derived classes add a container for the row widgets, e.g. a drop target. AddContainerForRowWidgets(RowBox) ]
```

<a id="sym-402402"></a>

## SNiagaraStackItem::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 346 · function

```
void SNiagaraStackItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 346–357

```
348 Если (Item->GetIsRenamePending())
350   Если (DisplayNameWidget.IsValid())
352     Вызывает DisplayNameWidget->StartRename()
354   Вызывает Item->SetIsRenamePending(false)
356 Вызывает SNiagaraStackEntryWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-402403"></a>

## SNiagaraStackItem::AddContainerForRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 359 · function

```
TSharedRef<SWidget> SNiagaraStackItem::AddContainerForRowWidgets(TSharedRef<SWidget> RowWidgets)
```

AST · строки 359–362

```
361 Возвращает RowWidgets
```

<a id="sym-402404"></a>

## SNiagaraStackItem::ConstructHeaderValues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 364 · function

```
void SNiagaraStackItem::ConstructHeaderValues(TSharedRef<SHorizontalBox> HorizontalBox)
```

AST · строки 364–424

```
366 Объявляет — TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> HeaderValueHandlers;
368 Если (Item->SupportsHeaderValues())
370   Вызывает Item->GetHeaderValueHandlers(HeaderValueHandlers)
373 Объявляет — TArray<TSharedRef<SWidget>> AlignLeft;
374 Объявляет — TArray<TSharedRef<SWidget>> AlignCenterAlignFill;
375 Объявляет — TArray<TSharedRef<SWidget>> AlignRight;
377 Перебор — for (TSharedRef<INiagaraStackItemHeaderValueHandler> HeaderValueHandler : HeaderValueHandlers)
379   Объявляет — TSharedRef<SWidget> HeaderValueWidget = SNew(SNiagaraStackItemHeaderValue, HeaderValueHandler) .IsEnabled(this, &SNiagaraStackItem::GetEntryIsEnabled);
381   Если (HeaderValueHandler->GetHAlign() == HAlign_Left)
383     Вызывает AlignLeft.Add(HeaderValueWidget)
385   Иначе
385     Если (HeaderValueHandler->GetHAlign() == HAlign_Right)
387       Вызывает AlignRight.Add(HeaderValueWidget)
389     Иначе
391       Вызывает AlignCenterAlignFill.Add(HeaderValueWidget)
395 Если (AlignCenterAlignFill.Num() == 0)
397   Вызывает AlignCenterAlignFill.Add(SNew(SSpacer))
400 Объявляет — auto AddWidgets = [](TSharedRef<SHorizontalBox> HorizontalBox, TArray<TSharedRef<SWidget>> Widgets, EHorizontalAlignment HorizontalAlignment, bool bAutoWidth) { for (TSharedRef<SWidget> Widget : Widgets) { SHorizontalBox::FScopedWidgetSlotArguments Slot = HorizontalBox->AddSlot(); Slot .HAlign(HorizontalAlignment) .VAlign(VAlign_Center) .Padding(5, 0) [ Widget ]; if (bAutoWidth) { Slot.AutoWidth(); } } };
421 Вызывает AddWidgets(HorizontalBox, AlignLeft, HAlign_Left, true)
422 Вызывает AddWidgets(HorizontalBox, AlignCenterAlignFill, HAlign_Fill, false)
423 Вызывает AddWidgets(HorizontalBox, AlignRight, HAlign_Right, true)
```

<a id="sym-402405"></a>

## SNiagaraStackItem::ConstructHeaderValues::__anonfb8e30300102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 401 · function

```
SNiagaraStackItem::ConstructHeaderValues::__anonfb8e30300102(TSharedRef<SHorizontalBox> HorizontalBox, TArray<TSharedRef<SWidget>> Widgets, EHorizontalAlignment HorizontalAlignment, bool bAutoWidth)
```

Лямбда AST · строки 401–419

```
400 Захват лямбды — []
402 Перебор — for (TSharedRef<SWidget> Widget : Widgets)
404   Объявляет — SHorizontalBox::FScopedWidgetSlotArguments Slot = HorizontalBox->AddSlot();
406   Операция — Slot .HAlign(HorizontalAlignment) .VAlign(VAlign_Center) .Padding(5, 0) [ Widget ]
414   Если (bAutoWidth)
416     Вызывает Slot.AutoWidth()
```

<a id="sym-402406"></a>

## SNiagaraStackItem::GetEditModeButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 426 · function

```
FText SNiagaraStackItem::GetEditModeButtonToolTipText() const
```

AST · строки 426–429

```
428 Возвращает Item->GetEditModeButtonTooltip().IsSet() ? Item->GetEditModeButtonTooltip().GetValue() : LOCTEXT("EditButtonDefaultTooltip", "Activate Edit Mode")
```

<a id="sym-402407"></a>

## SNiagaraStackItem::EditModeButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 431 · function

```
FReply SNiagaraStackItem::EditModeButtonClicked()
```

AST · строки 431–438

```
433 Если (Item->SupportsEditMode())
435   Вызывает Item->OnEditButtonClicked()
437 Возвращает FReply::Handled()
```

<a id="sym-402408"></a>

## SNiagaraStackItem::IsEditButtonVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 440 · function

```
EVisibility SNiagaraStackItem::IsEditButtonVisible() const
```

AST · строки 440–448

```
442 Если (Item->SupportsEditMode())
444   Возвращает Item->IsEditButtonVisible()
447 Возвращает EVisibility::Collapsed
```

<a id="sym-402409"></a>

## SNiagaraStackItem::GetResetToBaseButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 450 · function

```
EVisibility SNiagaraStackItem::GetResetToBaseButtonVisibility() const
```

AST · строки 450–454

```
452 Объявляет — FText Unused;
453 Возвращает Item->TestCanResetToBaseWithMessage(Unused) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402410"></a>

## SNiagaraStackItem::GetResetToBaseButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 456 · function

```
FText SNiagaraStackItem::GetResetToBaseButtonToolTipText() const
```

AST · строки 456–461

```
458 Объявляет — FText CanResetToBaseMessage;
459 Вызывает Item->TestCanResetToBaseWithMessage(CanResetToBaseMessage)
460 Возвращает CanResetToBaseMessage
```

<a id="sym-402411"></a>

## SNiagaraStackItem::ResetToBaseButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 463 · function

```
FReply SNiagaraStackItem::ResetToBaseButtonClicked()
```

AST · строки 463–467

```
465 Вызывает Item->ResetToBase()
466 Возвращает FReply::Handled()
```

<a id="sym-402412"></a>

## SNiagaraStackItem::GetDeleteButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 469 · function

```
FText SNiagaraStackItem::GetDeleteButtonToolTipText() const
```

AST · строки 469–474

```
471 Объявляет — FText CanDeleteMessage;
472 Вызывает Item->TestCanDeleteWithMessage(CanDeleteMessage)
473 Возвращает CanDeleteMessage
```

<a id="sym-402413"></a>

## SNiagaraStackItem::GetDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 476 · function

```
EVisibility SNiagaraStackItem::GetDeleteButtonVisibility() const
```

AST · строки 476–480

```
478 Объявляет — FText Unused;
479 Возвращает Item->TestCanDeleteWithMessage(Unused) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402414"></a>

## SNiagaraStackItem::DeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 482 · function

```
FReply SNiagaraStackItem::DeleteClicked()
```

AST · строки 482–488

```
484 Объявляет — TArray<UNiagaraStackEntry*> EntriesToDelete;
485 Вызывает EntriesToDelete.Add(Item)
486 Вызывает FNiagaraStackClipboardUtilities::DeleteSelection(EntriesToDelete)
487 Возвращает FReply::Handled()
```

<a id="sym-402415"></a>

## SNiagaraStackItem::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 490 · function

```
void SNiagaraStackItem::OnCheckStateChanged(ECheckBoxState InCheckState)
```

Передаёт управление Item->SetIsEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает Item->SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-402416"></a>

## SNiagaraStackItem::CheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 495 · function

```
ECheckBoxState SNiagaraStackItem::CheckEnabledStatus() const
```

AST · строки 495–498

```
497 Возвращает Item->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402417"></a>

## SNiagaraStackItem::GetEnabledCheckBoxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 500 · function

```
bool SNiagaraStackItem::GetEnabledCheckBoxEnabled() const
```

AST · строки 500–503

```
502 Возвращает Item->IsFinalized() == false && Item->GetOwnerIsEnabled()
```

<a id="sym-402418"></a>

## SNiagaraStackItem::GetEntryIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.cpp, строка 505 · function

```
bool SNiagaraStackItem::GetEntryIsEnabled() const
```

AST · строки 505–508

```
507 Возвращает Item->IsFinalized() == false && Item->GetIsEnabledAndOwnerIsEnabled()
```

<a id="sym-402419"></a>

## SNiagaraStackItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 15 · function

```
SNiagaraStackItem::SLATE_BEGIN_ARGS(SNiagaraStackItem)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-402420"></a>

## SNiagaraStackItem::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 16 · prototype

```
SNiagaraStackItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402421"></a>

## SNiagaraStackItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 18 · prototype

```
void SNiagaraStackItem::Construct(const FArguments & InArgs,UNiagaraStackItem & InItem,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402401)

<a id="sym-402422"></a>

## SNiagaraStackItem::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 20 · prototype

```
void SNiagaraStackItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0403.md#sym-402402)

<a id="sym-402423"></a>

## SNiagaraStackItem::AddCustomRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 23 · function

```
void SNiagaraStackItem::AddCustomRowWidgets(TSharedRef<SHorizontalBox> HorizontalBox)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-402424"></a>

## SNiagaraStackItem::AddContainerForRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 25 · prototype

```
TSharedRef<SWidget> SNiagaraStackItem::AddContainerForRowWidgets(TSharedRef<SWidget> RowWidgets)
```

[Разбор связанной реализации](symbols-0403.md#sym-402403)

<a id="sym-402425"></a>

## SNiagaraStackItem::ConstructHeaderValues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 28 · prototype

```
void SNiagaraStackItem::ConstructHeaderValues(TSharedRef<SHorizontalBox> HorizontalBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402404)

<a id="sym-402426"></a>

## SNiagaraStackItem::EditModeButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 30 · prototype

```
FReply SNiagaraStackItem::EditModeButtonClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402407)

<a id="sym-402427"></a>

## SNiagaraStackItem::IsEditButtonVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 31 · prototype

```
EVisibility SNiagaraStackItem::IsEditButtonVisible() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402408)

<a id="sym-402428"></a>

## SNiagaraStackItem::GetEditModeButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 32 · prototype

```
FText SNiagaraStackItem::GetEditModeButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402406)

<a id="sym-402429"></a>

## SNiagaraStackItem::GetResetToBaseButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 34 · prototype

```
EVisibility SNiagaraStackItem::GetResetToBaseButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402409)

<a id="sym-402430"></a>

## SNiagaraStackItem::GetResetToBaseButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 36 · prototype

```
FText SNiagaraStackItem::GetResetToBaseButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402410)

<a id="sym-402431"></a>

## SNiagaraStackItem::ResetToBaseButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 38 · prototype

```
FReply SNiagaraStackItem::ResetToBaseButtonClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402411)

<a id="sym-402432"></a>

## SNiagaraStackItem::GetDeleteButtonToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 40 · prototype

```
FText SNiagaraStackItem::GetDeleteButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402412)

<a id="sym-402433"></a>

## SNiagaraStackItem::GetDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 42 · prototype

```
EVisibility SNiagaraStackItem::GetDeleteButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402413)

<a id="sym-402434"></a>

## SNiagaraStackItem::DeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 44 · prototype

```
FReply SNiagaraStackItem::DeleteClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402414)

<a id="sym-402435"></a>

## SNiagaraStackItem::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 46 · prototype

```
void SNiagaraStackItem::OnCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0403.md#sym-402415)

<a id="sym-402436"></a>

## SNiagaraStackItem::CheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 48 · prototype

```
ECheckBoxState SNiagaraStackItem::CheckEnabledStatus() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402416)

<a id="sym-402437"></a>

## SNiagaraStackItem::GetEnabledCheckBoxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 50 · prototype

```
bool SNiagaraStackItem::GetEnabledCheckBoxEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402417)

<a id="sym-402438"></a>

## SNiagaraStackItem::GetEntryIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItem.h, строка 52 · prototype

```
bool SNiagaraStackItem::GetEntryIsEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402418)

<a id="sym-402439"></a>

## SNiagaraStackItemFooter::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 12 · function

```
void SNiagaraStackItemFooter::Construct(const FArguments & InArgs,UNiagaraStackItemFooter & InItemFooter)
```

AST · строки 12–50

```
14 Записывает в ItemFooter значение &InItemFooter
15 Записывает в ExpandedToolTipText значение LOCTEXT("HideAdvancedToolTip", "Hide Advanced")
16 Записывает в CollapsedToolTipText значение LOCTEXT("ShowAdvancedToolTip", "Show Advanced")
18 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Visibility(this, &SNiagaraStackItemFooter::GetExpandButtonVisibility) .HAlign(HAlign_Center) .ContentPadding(2) .ToolTipText(this, &SNiagaraStackItemFooter::GetToolTipText) .OnClicked(this, &SNiagaraStackItemFooter::ExpandButtonClicked) .IsFocusable(false) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ // add the dropdown button for advanced properties SNew(SImage) .Image(this, &SNiagaraStackItemFooter::GetButtonBrush) ] +SHorizontalBox::Slot() [ // add a little star next to the button if any advanced properties were changed SNew(STextBlock) .LineHeightPercentage(0.5f) .RenderTransform(FSlateRenderTransform(FVector2D(3, -8))) .Text(FText::FromString("*")) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.HeadingTextBlock") .ColorAndOpacity(FSlateColor(FLinearColor(0.855f, 0.855f, 0.855f))) .Visibility(this, &SNiagaraStackItemFooter::GetOverrideIconVisibility) ] ] ]
```

<a id="sym-402440"></a>

## SNiagaraStackItemFooter::GetExpandButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 52 · function

```
EVisibility SNiagaraStackItemFooter::GetExpandButtonVisibility() const
```

AST · строки 52–55

```
54 Возвращает ItemFooter->GetHasAdvancedContent() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402441"></a>

## SNiagaraStackItemFooter::GetOverrideIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 57 · function

```
EVisibility SNiagaraStackItemFooter::GetOverrideIconVisibility() const
```

AST · строки 57–60

```
59 Возвращает ItemFooter->GetHasAdvancedContent() && ItemFooter->HasChangedAdvancedContent() ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-402442"></a>

## SNiagaraStackItemFooter::GetButtonBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 62 · function

```
const FSlateBrush * SNiagaraStackItemFooter::GetButtonBrush() const
```

AST · строки 62–76

```
64 Если (IsHovered())
66   Возвращает ItemFooter->GetShowAdvanced() ? FAppStyle::GetBrush("DetailsView.PulldownArrow.Up.Hovered") : FAppStyle::GetBrush("DetailsView.PulldownArrow.Down.Hovered")
70 Иначе
72   Возвращает ItemFooter->GetShowAdvanced() ? FAppStyle::GetBrush("DetailsView.PulldownArrow.Up") : FAppStyle::GetBrush("DetailsView.PulldownArrow.Down")
```

<a id="sym-402443"></a>

## SNiagaraStackItemFooter::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 78 · function

```
FText SNiagaraStackItemFooter::GetToolTipText() const
```

AST · строки 78–87

```
82 Если (ItemFooter->IsFinalized())
84   Возвращает FText()
86 Возвращает ItemFooter->GetShowAdvanced() ? ExpandedToolTipText : CollapsedToolTipText
```

<a id="sym-402444"></a>

## SNiagaraStackItemFooter::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.cpp, строка 89 · function

```
FReply SNiagaraStackItemFooter::ExpandButtonClicked()
```

AST · строки 89–93

```
91 Вызывает ItemFooter->ToggleShowAdvanced()
92 Возвращает FReply::Handled()
```

<a id="sym-402445"></a>

## SNiagaraStackItemFooter::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 13 · function

```
SNiagaraStackItemFooter::SLATE_BEGIN_ARGS(SNiagaraStackItemFooter)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-402446"></a>

## SNiagaraStackItemFooter::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 14 · prototype

```
SNiagaraStackItemFooter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402447"></a>

## SNiagaraStackItemFooter::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 16 · prototype

```
void SNiagaraStackItemFooter::Construct(const FArguments & InArgs,UNiagaraStackItemFooter & InItemFooter)
```

[Разбор связанной реализации](symbols-0403.md#sym-402439)

<a id="sym-402448"></a>

## SNiagaraStackItemFooter::GetExpandButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 19 · prototype

```
EVisibility SNiagaraStackItemFooter::GetExpandButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402440)

<a id="sym-402449"></a>

## SNiagaraStackItemFooter::GetOverrideIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 21 · prototype

```
EVisibility SNiagaraStackItemFooter::GetOverrideIconVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402441)

<a id="sym-402450"></a>

## SNiagaraStackItemFooter::GetButtonBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 23 · prototype

```
const struct FSlateBrush * SNiagaraStackItemFooter::GetButtonBrush() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402442)

<a id="sym-402451"></a>

## SNiagaraStackItemFooter::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 25 · prototype

```
FText SNiagaraStackItemFooter::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402443)

<a id="sym-402452"></a>

## SNiagaraStackItemFooter::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemFooter.h, строка 27 · prototype

```
FReply SNiagaraStackItemFooter::ExpandButtonClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402444)

<a id="sym-402453"></a>

## SNiagaraStackItemGroup::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 20 · function

```
void SNiagaraStackItemGroup::Construct(const FArguments & InArgs,UNiagaraStackItemGroup & InGroup,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 20–100

```
22 Записывает в Group значение &InGroup
23 Записывает в StackEntryItem значение Group
24 Записывает в StackViewModel значение InStackViewModel
26 Объявляет — TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
29 Операция — RowBox->AddSlot() .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ SNew(SNiagaraStackDisplayName, InGroup, *InStackViewModel) .NameStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.GroupText") .EditableNameStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.EditableGroupText") ]
39 Если (Group->SupportsInheritance())
41   Операция — RowBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SNiagaraStackInheritanceIcon, Group) ]
51 Если (Group->SupportsDelete())
53   Операция — RowBox->AddSlot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(this, &SNiagaraStackItemGroup::GetDeleteButtonToolTip) .OnClicked(this, &SNiagaraStackItemGroup::DeleteClicked) .Visibility(this, &SNiagaraStackItemGroup::GetDeleteButtonVisibility) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
73 Если (Group->SupportsChangeEnabled())
75   Операция — RowBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &SNiagaraStackItemGroup::CheckEnabledStatus) .OnCheckStateChanged(this, &SNiagaraStackItemGroup::OnCheckStateChanged) .IsEnabled(this, &SNiagaraStackItemGroup::GetEnabledCheckBoxEnabled) ]
88 Операция — RowBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .Padding(2, 0, 0, 0) [ ConstructAddButton() ]
96 Операция — ChildSlot [ RowBox ]
```

<a id="sym-402454"></a>

## SNiagaraStackItemGroup::ConstructAddButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 102 · function

```
TSharedRef<SWidget> SNiagaraStackItemGroup::ConstructAddButton()
```

AST · строки 102–110

```
104 Объявляет — INiagaraStackItemGroupAddUtilities* AddUtilities = Group->GetAddUtilities();
105 Если (AddUtilities != nullptr)
107   Возвращает SNew(SNiagaraStackItemGroupAddButton, Group, AddUtilities)
109 Возвращает SNullWidget::NullWidget
```

<a id="sym-402455"></a>

## SNiagaraStackItemGroup::GetDeleteButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 112 · function

```
FText SNiagaraStackItemGroup::GetDeleteButtonToolTip() const
```

AST · строки 112–117

```
114 Объявляет — FText Message;
115 Вызывает Group->TestCanDeleteWithMessage(Message)
116 Возвращает Message
```

<a id="sym-402456"></a>

## SNiagaraStackItemGroup::GetDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 119 · function

```
EVisibility SNiagaraStackItemGroup::GetDeleteButtonVisibility() const
```

AST · строки 119–124

```
121 Объявляет — FText UnusedMessage;
122 Возвращает Group->SupportsDelete() && Group->TestCanDeleteWithMessage(UnusedMessage) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402457"></a>

## SNiagaraStackItemGroup::DeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 126 · function

```
FReply SNiagaraStackItemGroup::DeleteClicked()
```

AST · строки 126–130

```
128 Вызывает Group->Delete()
129 Возвращает FReply::Handled()
```

<a id="sym-402458"></a>

## SNiagaraStackItemGroup::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 132 · function

```
void SNiagaraStackItemGroup::OnCheckStateChanged(ECheckBoxState InCheckState)
```

Передаёт управление Group->SetIsEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает Group->SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-402459"></a>

## SNiagaraStackItemGroup::CheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 137 · function

```
ECheckBoxState SNiagaraStackItemGroup::CheckEnabledStatus() const
```

AST · строки 137–140

```
139 Возвращает Group->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402460"></a>

## SNiagaraStackItemGroup::GetEnabledCheckBoxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.cpp, строка 142 · function

```
bool SNiagaraStackItemGroup::GetEnabledCheckBoxEnabled() const
```

Возвращает результат Group->GetOwnerIsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Group->GetOwnerIsEnabled()
```

<a id="sym-402461"></a>

## SNiagaraStackItemGroup::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 14 · function

```
SNiagaraStackItemGroup::SLATE_BEGIN_ARGS(SNiagaraStackItemGroup)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-402462"></a>

## SNiagaraStackItemGroup::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 15 · prototype

```
SNiagaraStackItemGroup::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402463"></a>

## SNiagaraStackItemGroup::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 17 · prototype

```
void SNiagaraStackItemGroup::Construct(const FArguments & InArgs,UNiagaraStackItemGroup & InGroup,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402453)

<a id="sym-402464"></a>

## SNiagaraStackItemGroup::ConstructAddButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 20 · prototype

```
TSharedRef<SWidget> SNiagaraStackItemGroup::ConstructAddButton()
```

[Разбор связанной реализации](symbols-0403.md#sym-402454)

<a id="sym-402465"></a>

## SNiagaraStackItemGroup::GetDeleteButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 22 · prototype

```
FText SNiagaraStackItemGroup::GetDeleteButtonToolTip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402455)

<a id="sym-402466"></a>

## SNiagaraStackItemGroup::GetDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 24 · prototype

```
EVisibility SNiagaraStackItemGroup::GetDeleteButtonVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402456)

<a id="sym-402467"></a>

## SNiagaraStackItemGroup::DeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 26 · prototype

```
FReply SNiagaraStackItemGroup::DeleteClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402457)

<a id="sym-402468"></a>

## SNiagaraStackItemGroup::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 28 · prototype

```
void SNiagaraStackItemGroup::OnCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0403.md#sym-402458)

<a id="sym-402469"></a>

## SNiagaraStackItemGroup::CheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 29 · prototype

```
ECheckBoxState SNiagaraStackItemGroup::CheckEnabledStatus() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402459)

<a id="sym-402470"></a>

## SNiagaraStackItemGroup::GetEnabledCheckBoxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroup.h, строка 30 · prototype

```
bool SNiagaraStackItemGroup::GetEnabledCheckBoxEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402460)

<a id="sym-402471"></a>

## SNiagaraStackItemGroupAddButton::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.cpp, строка 22 · function

```
void SNiagaraStackItemGroupAddButton::Construct(const FArguments & InArgs,UNiagaraStackEntry * InSourceEntry,INiagaraStackItemGroupAddUtilities * InAddUtilities)
```

AST · строки 22–105

```
24 Записывает в SourceEntryWeak значение InSourceEntry
25 Записывает в AddUtilities значение InAddUtilities
26 Объявляет — TSharedPtr<SWidget> Content;
27 Если (InSourceEntry != nullptr && InAddUtilities != nullptr)
29   Объявляет — TSharedPtr<SWidget> ButtonContent;
30   Объявляет — const FButtonStyle* ButtonStyle = nullptr;
31   Если (AddUtilities->GetShowLabel())
33     Записывает в ButtonContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(1.0f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Plus) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor( FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(InSourceEntry->GetExecutionCategoryName()))) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .Text(AddUtilities->GetAddItemName()) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") ]
54     Записывает в ButtonStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.Stack.LabeledAddItemButton")
56   Иначе
58     Записывает в ButtonContent значение SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground())
61     Записывает в ButtonStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>( FNiagaraStackEditorWidgetsUtilities::GetAddItemButtonStyleNameForExecutionCategory(InSourceEntry->GetExecutionCategoryName()))
65   Объявляет — FText AddToGroupFormat = LOCTEXT("AddToGroupFormat", "Add a new {0} to this group.");
66   Если (AddUtilities->GetAddMode() == INiagaraStackItemGroupAddUtilities::AddFromAction)
68     Записывает в Content значение SAssignNew(AddActionButton, SComboButton) .ButtonStyle(ButtonStyle) .ToolTipText(FText::Format(AddToGroupFormat, AddUtilities->GetAddItemName())) .HasDownArrow(false) .OnGetMenuContent(this, &SNiagaraStackItemGroupAddButton::GetAddMenu) .IsEnabled_UObject(InSourceEntry, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .ContentPadding(1.0f) .MenuPlacement(MenuPlacement_BelowRightAnchor) .ButtonContent() [ ButtonContent.ToSharedRef() ]
81   Иначе
81     Если (AddUtilities->GetAddMode() == INiagaraStackItemGroupAddUtilities::AddDirectly)
83       Записывает в Content значение SNew(SButton) .ButtonStyle(ButtonStyle) .ToolTipText(FText::Format(AddToGroupFormat, AddUtilities->GetAddItemName())) .IsEnabled_UObject(InSourceEntry, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .ContentPadding(1.0f) .OnClicked(this, &SNiagaraStackItemGroupAddButton::AddDirectlyButtonClicked) .Content() [ ButtonContent.ToSharedRef() ]
95 Иначе
98   Записывает в Content значение SNullWidget::NullWidget
101 Операция — ChildSlot [ Content.ToSharedRef() ]
```

<a id="sym-402472"></a>

## SNiagaraStackItemGroupAddButton::GetAddMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.cpp, строка 107 · function

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddButton::GetAddMenu()
```

AST · строки 107–116

```
109 Если (SourceEntryWeak.IsValid())
111   Объявляет — TSharedRef<SNiagaraStackItemGroupAddMenu> AddMenu = SNew(SNiagaraStackItemGroupAddMenu, SourceEntryWeak.Get(), AddUtilities, INDEX_NONE);
112   Вызывает AddActionButton->SetMenuContentWidgetToFocus(AddMenu->GetFilterTextBox()->AsShared())
113   Возвращает AddMenu
115 Возвращает SNullWidget::NullWidget
```

<a id="sym-402473"></a>

## SNiagaraStackItemGroupAddButton::AddDirectlyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.cpp, строка 118 · function

```
FReply SNiagaraStackItemGroupAddButton::AddDirectlyButtonClicked()
```

AST · строки 118–126

```
120 Если (SourceEntryWeak.IsValid())
122   Вызывает AddUtilities->AddItemDirectly()
123   Вызывает SourceEntryWeak->SetIsExpandedInOverview(true)
125 Возвращает FReply::Handled()
```

<a id="sym-402474"></a>

## SNiagaraStackItemGroupAddButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.h, строка 15 · function

```
SNiagaraStackItemGroupAddButton::SLATE_BEGIN_ARGS(SNiagaraStackItemGroupAddButton)
```

AST · строки 15–17

```
16 Инициализирует — :_Width(TextIconSize * 2)
17 Пустое тело функции.
```

<a id="sym-402475"></a>

## SNiagaraStackItemGroupAddButton::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.h, строка 18 · prototype

```
SNiagaraStackItemGroupAddButton::SLATE_ARGUMENT(float,Width)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-402476"></a>

## SNiagaraStackItemGroupAddButton::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.h, строка 21 · prototype

```
void SNiagaraStackItemGroupAddButton::Construct(const FArguments & InArgs,UNiagaraStackEntry * InSourceEntry,INiagaraStackItemGroupAddUtilities * InAddUtilities)
```

[Разбор связанной реализации](symbols-0403.md#sym-402471)

<a id="sym-402477"></a>

## SNiagaraStackItemGroupAddButton::GetAddMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.h, строка 24 · prototype

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddButton::GetAddMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402472)

<a id="sym-402478"></a>

## SNiagaraStackItemGroupAddButton::AddDirectlyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddButton.h, строка 26 · prototype

```
FReply SNiagaraStackItemGroupAddButton::AddDirectlyButtonClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402473)

<a id="sym-402479"></a>

## SNiagaraStackItemGroupAddMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 19 · function

```
void SNiagaraStackItemGroupAddMenu::Construct(const FArguments & InArgs,UNiagaraStackEntry * InSourceEntry,INiagaraStackItemGroupAddUtilities * InAddUtilities,int32 InInsertIndex)
```

AST · строки 19–97

```
21 Записывает в SourceEntry значение InSourceEntry
22 Записывает в AddUtilities значение InAddUtilities
23 Записывает в InsertIndex значение InInsertIndex
24 Записывает в bSetFocusOnNextTick значение true
26 Объявляет — SNiagaraFilterBox::FFilterOptions FilterOptions;
27 Вызывает FilterOptions.SetAddSourceFilter(AddUtilities->SupportsSourceFilter())
28 Вызывает FilterOptions.SetAddLibraryFilter(AddUtilities->SupportsLibraryFilter())
31 Вызывает SAssignNew(FilterBox, SNiagaraFilterBox, FilterOptions) .bLibraryOnly(this, &SNiagaraStackItemGroupAddMenu::GetLibraryOnly) .OnLibraryOnlyChanged(this, &SNiagaraStackItemGroupAddMenu::SetLibraryOnly) .OnSourceFiltersChanged(this, &SNiagaraStackItemGroupAddMenu::TriggerRefresh)
36 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AddToGroupFormatTitle", "Add new {0}"), AddUtilities->GetAddItemName())) ] +SVerticalBox::Slot() .AutoHeight() [ FilterBox.ToSharedRef() ] +SVerticalBox::Slot() [ SNew(SBox) .WidthOverride(450) .HeightOverride(400) [ SAssignNew(ActionSelector, SNiagaraStackAddSelector) .Items(CollectActions()) .OnGetCategoriesForItem(this, &SNiagaraStackItemGroupAddMenu::OnGetCategoriesForItem) .OnGetSectionsForItem(this, &SNiagaraStackItemGroupAddMenu::OnGetSectionsForItem) .OnCompareSectionsForEquality(this, &SNiagaraStackItemGroupAddMenu::OnCompareSectionsForEquality) .OnCompareSectionsForSorting(this, &SNiagaraStackItemGroupAddMenu::OnCompareSectionsForSorting) .OnCompareCategoriesForEquality(this, &SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForSorting) .OnCompareItemsForSorting(this, &SNiagaraStackItemGroupAddMenu::OnCompareItemsForSorting) .OnDoesItemMatchFilterText_Static(&FNiagaraEditorUtilities::DoesItemMatchFilterText) .OnGenerateWidgetForSection(this, &SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForSection) .OnGenerateWidgetForCategory(this, &SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForItem) .OnGetItemWeight_Lambda([](const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms) { return FNiagaraEditorUtilities::GetWeightForItem(Item, INiagaraStackItemGroupAddAction::FavoriteActionsProfile, FilterTerms); }) .OnItemActivated(this, &SNiagaraStackItemGroupAddMenu::OnItemActivated) .AllowMultiselect(false) .OnDoesItemPassCustomFilter(this, &SNiagaraStackItemGroupAddMenu::DoesItemPassCustomFilter) .ClickActivateMode(EItemSelectorClickActivateMode::SingleClick) .ExpandInitially(AddUtilities->GetAutoExpandAddActions()) .OnItemRowHoverEvent(this, &SNiagaraStackItemGroupAddMenu::OnItemRowHoverEvent) .OnGetSectionData_Lambda([](const ENiagaraMenuSections& Section) { if(Section == ENiagaraMenuSections::Suggested) { return SNiagaraStackAddSelector::FSectionData(SNiagaraStackAddSelector::FSectionData::List, true); } return SNiagaraStackAddSelector::FSectionData(SNiagaraStackAddSelector::FSectionData::Tree, false); }) ] ] ] ]
```

<a id="sym-402480"></a>

## SNiagaraStackItemGroupAddMenu::Construct::__anon5b6159fb0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 75 · function

```
SNiagaraStackItemGroupAddMenu::Construct::__anon5b6159fb0102(const TSharedPtr<FNiagaraMenuAction_Generic>& Item, const TArray<FString>& FilterTerms)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает FNiagaraEditorUtilities::GetWeightForItem(Item, INiagaraStackItemGroupAddAction::FavoriteActionsProfile, FilterTerms)
```

<a id="sym-402481"></a>

## SNiagaraStackItemGroupAddMenu::Construct::__anon5b6159fb0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 85 · function

```
SNiagaraStackItemGroupAddMenu::Construct::__anon5b6159fb0202(const ENiagaraMenuSections& Section)
```

Лямбда AST · строки 85–92

```
84 Захват лямбды — []
86 Если (Section == ENiagaraMenuSections::Suggested)
88   Возвращает SNiagaraStackAddSelector::FSectionData(SNiagaraStackAddSelector::FSectionData::List, true)
91 Возвращает SNiagaraStackAddSelector::FSectionData(SNiagaraStackAddSelector::FSectionData::Tree, false)
```

<a id="sym-402482"></a>

## SNiagaraStackItemGroupAddMenu::GetFilterTextBox

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 99 · function

```
TSharedPtr<SWidget> SNiagaraStackItemGroupAddMenu::GetFilterTextBox()
```

Возвращает результат ActionSelector->GetSearchBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает ActionSelector->GetSearchBox()
```

<a id="sym-402483"></a>

## SNiagaraStackItemGroupAddMenu::CollectActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 104 · function

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackItemGroupAddMenu::CollectActions()
```

AST · строки 104–132

```
106 Объявляет — TArray<TSharedPtr<FNiagaraMenuAction_Generic>> OutActions;
108 Объявляет — FNiagaraStackItemGroupAddOptions AddOptions;
109 Записывает в AddOptions.bIncludeDeprecated значение false
110 Записывает в AddOptions.bIncludeNonLibrary значение true
114 Объявляет — TArray<TSharedRef<INiagaraStackItemGroupAddAction>> AddActions;
115 Вызывает AddUtilities->GenerateAddActions(AddActions, AddOptions)
118 Перебор — for (TSharedRef<INiagaraStackItemGroupAddAction> AddAction : AddActions)
120   Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> NewNodeAction( new FNiagaraMenuAction_Generic( FNiagaraMenuAction_Generic::FOnExecuteAction::CreateRaw(AddUtilities, &INiagaraStackItemGroupAddUtilities::ExecuteAddAction, AddAction, InsertIndex), AddAction->GetDisplayName(), AddAction->GetCategories(), AddAction->GetFavoritesData(), AddAction->GetDescription(), AddAction->GetKeywords()));
124   Записывает в NewNodeAction->SourceData значение AddAction->GetSourceData()
125   Записывает в NewNodeAction->bIsInLibrary значение AddAction->IsInLibrary()
126   Записывает в NewNodeAction->PreviewMoviePath значение AddAction->GetPreviewMoviePath()
128   Вызывает OutActions.Add(NewNodeAction)
131 Возвращает OutActions
```

<a id="sym-402484"></a>

## SNiagaraStackItemGroupAddMenu::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 134 · function

```
void SNiagaraStackItemGroupAddMenu::OnItemActivated(const TSharedPtr<FNiagaraMenuAction_Generic> & SelectedAction)
```

AST · строки 134–148

```
136 Объявляет — TSharedPtr<FNiagaraMenuAction_Generic> CurrentAction = StaticCastSharedPtr<FNiagaraMenuAction_Generic>(SelectedAction);
138 Если (CurrentAction.IsValid())
140   Вызывает FSlateApplication::Get().DismissAllMenus()
141   Вызывает CurrentAction->Execute()
143   Если (SourceEntry.IsValid())
145     Вызывает SourceEntry->SetIsExpandedInOverview(true)
```

<a id="sym-402485"></a>

## SNiagaraStackItemGroupAddMenu::OnItemRowHoverEvent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 150 · function

```
void SNiagaraStackItemGroupAddMenu::OnItemRowHoverEvent(const TSharedPtr<FNiagaraMenuAction_Generic> & Item,bool bHover) const
```

Выполняет присваивание Item->bIsHovered из bHover. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в Item->bIsHovered значение bHover
```

<a id="sym-402486"></a>

## SNiagaraStackItemGroupAddMenu::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 155 · function

```
void SNiagaraStackItemGroupAddMenu::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

AST · строки 155–172

```
157 Вызывает ActionSelector->RefreshAllCurrentItems()
159 Объявляет — TArray<bool> States;
160 Вызывает SourceState.GenerateValueArray(States)
162 Объявляет — int32 NumActive = 0;
163 Перебор — for(bool& State : States)
165   Если (State == true)
167     Операция — NumActive++
171 Вызывает ActionSelector->ExpandTree()
```

<a id="sym-402487"></a>

## SNiagaraStackItemGroupAddMenu::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 174 · function

```
bool SNiagaraStackItemGroupAddMenu::GetLibraryOnly() const
```

AST · строки 174–177

```
176 Возвращает bLibraryOnly
```

<a id="sym-402488"></a>

## SNiagaraStackItemGroupAddMenu::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 179 · function

```
void SNiagaraStackItemGroupAddMenu::SetLibraryOnly(bool bInLibraryOnly)
```

AST · строки 179–183

```
181 Записывает в bLibraryOnly значение bInLibraryOnly
182 Вызывает ActionSelector->RefreshAllCurrentItems(true)
```

<a id="sym-402489"></a>

## SNiagaraStackItemGroupAddMenu::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 185 · function

```
TArray<FString> SNiagaraStackItemGroupAddMenu::OnGetCategoriesForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 185–189

```
188 Возвращает Item->Categories
```

<a id="sym-402490"></a>

## SNiagaraStackItemGroupAddMenu::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 191 · function

```
TArray<ENiagaraMenuSections> SNiagaraStackItemGroupAddMenu::OnGetSectionsForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 191–206

```
194 Объявляет — TArray<ENiagaraMenuSections> Sections{ENiagaraMenuSections::General};
196 Если (Item->FavoritesActionData.IsSet())
198   Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(INiagaraStackItemGroupAddAction::FavoriteActionsProfile);
199   Если (ActionsProfile.IsFavorite(Item->FavoritesActionData.GetValue()))
201     Вызывает Sections.Add(ENiagaraMenuSections::Suggested)
205 Возвращает Sections
```

<a id="sym-402491"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 208 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор == для левого операнда SectionA и правого операнда SectionB.

AST · строки 208–212

```
211 Возвращает SectionA == SectionB
```

<a id="sym-402492"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 214 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор < для левого операнда SectionA и правого операнда SectionB.

AST · строки 214–218

```
217 Возвращает SectionA < SectionB
```

<a id="sym-402493"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 220 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 220–223

```
222 Возвращает CategoryA.Compare(CategoryB) == 0
```

<a id="sym-402494"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 225 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 225–228

```
227 Возвращает CategoryA.Compare(CategoryB) < 0
```

<a id="sym-402495"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 230 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareItemsForEquality(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

Возвращает результат ItemA->DisplayName.EqualTo с аргументами ItemB->DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–234

```
233 Возвращает ItemA->DisplayName.EqualTo(ItemB->DisplayName)
```

<a id="sym-402496"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 236 · function

```
bool SNiagaraStackItemGroupAddMenu::OnCompareItemsForSorting(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

AST · строки 236–240

```
239 Возвращает ItemA->DisplayName.CompareTo(ItemB->DisplayName) == -1
```

<a id="sym-402497"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 242 · function

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

AST · строки 242–250

```
244 Объявляет — UEnum* SectionEnum = StaticEnum<ENiagaraMenuSections>();
245 Объявляет — FText TextContent = SectionEnum->GetDisplayNameTextByValue((int64) Section);
247 Возвращает SNew(STextBlock) .Text(TextContent) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.AssetPickerAssetCategoryText")
```

<a id="sym-402498"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 252 · function

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForCategory(const FString & Category)
```

AST · строки 252–260

```
254 Объявляет — FText TextContent = FText::FromString(Category);
256 Возвращает SNew(SRichTextBlock) .Text(TextContent) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FNiagaraEditorStyle::Get(), "ActionMenu.HeadingTextBlock")
```

<a id="sym-402499"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 262 · function

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 262–270

```
265 Объявляет — FCreateNiagaraWidgetForActionData ActionData(Item);
266 Записывает в ActionData.FavoriteActionsProfileName значение INiagaraStackItemGroupAddAction::FavoriteActionsProfile
267 Записывает в ActionData.HighlightText значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SNiagaraStackItemGroupAddMenu::GetFilterText))
268 Записывает в ActionData.PreviewMovieViewModel значение SourceEntry.IsValid() ? SourceEntry->GetSystemViewModel()->GetPreviewMovieViewModel() : nullptr
269 Возвращает SNew(SNiagaraActionWidget, ActionData)
```

<a id="sym-402500"></a>

## SNiagaraStackItemGroupAddMenu::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.cpp, строка 272 · function

```
bool SNiagaraStackItemGroupAddMenu::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

AST · строки 272–277

```
274 Объявляет — bool bLibraryConditionFulfilled = !AddUtilities->SupportsLibraryFilter() || (bLibraryOnly && Item->bIsInLibrary) || !bLibraryOnly;
275 Объявляет — bool bSourceConditionFulfilled = !AddUtilities->SupportsSourceFilter() || FilterBox->IsSourceFilterActive(Item->SourceData.Source);
276 Возвращает bSourceConditionFulfilled && bLibraryConditionFulfilled
```

<a id="sym-402501"></a>

## SNiagaraStackItemGroupAddMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 21 · function

```
SNiagaraStackItemGroupAddMenu::SLATE_BEGIN_ARGS(SNiagaraStackItemGroupAddMenu)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-402502"></a>

## SNiagaraStackItemGroupAddMenu::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 22 · prototype

```
SNiagaraStackItemGroupAddMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402503"></a>

## SNiagaraStackItemGroupAddMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 24 · prototype

```
void SNiagaraStackItemGroupAddMenu::Construct(const FArguments & InArgs,UNiagaraStackEntry * InSourceEntry,INiagaraStackItemGroupAddUtilities * InAddUtilities,int32 InInsertIndex)
```

[Разбор связанной реализации](symbols-0403.md#sym-402479)

<a id="sym-402504"></a>

## SNiagaraStackItemGroupAddMenu::GetFilterTextBox

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 26 · prototype

```
TSharedPtr<SWidget> SNiagaraStackItemGroupAddMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0403.md#sym-402482)

<a id="sym-402505"></a>

## SNiagaraStackItemGroupAddMenu::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 29 · prototype

```
bool SNiagaraStackItemGroupAddMenu::GetLibraryOnly() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402487)

<a id="sym-402506"></a>

## SNiagaraStackItemGroupAddMenu::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 31 · prototype

```
void SNiagaraStackItemGroupAddMenu::SetLibraryOnly(bool bInLibraryOnly)
```

[Разбор связанной реализации](symbols-0403.md#sym-402488)

<a id="sym-402507"></a>

## SNiagaraStackItemGroupAddMenu::CollectActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 46 · prototype

```
TArray<TSharedPtr<FNiagaraMenuAction_Generic>> SNiagaraStackItemGroupAddMenu::CollectActions()
```

[Разбор связанной реализации](symbols-0403.md#sym-402483)

<a id="sym-402508"></a>

## SNiagaraStackItemGroupAddMenu::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 47 · prototype

```
TArray<FString> SNiagaraStackItemGroupAddMenu::OnGetCategoriesForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402489)

<a id="sym-402509"></a>

## SNiagaraStackItemGroupAddMenu::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 48 · prototype

```
TArray<ENiagaraMenuSections> SNiagaraStackItemGroupAddMenu::OnGetSectionsForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402490)

<a id="sym-402510"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 49 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402491)

<a id="sym-402511"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 50 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402492)

<a id="sym-402512"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 51 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402493)

<a id="sym-402513"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 52 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402494)

<a id="sym-402514"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 53 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareItemsForEquality(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402495)

<a id="sym-402515"></a>

## SNiagaraStackItemGroupAddMenu::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 54 · prototype

```
bool SNiagaraStackItemGroupAddMenu::OnCompareItemsForSorting(const TSharedPtr<FNiagaraMenuAction_Generic> & ItemA,const TSharedPtr<FNiagaraMenuAction_Generic> & ItemB)
```

[Разбор связанной реализации](symbols-0403.md#sym-402496)

<a id="sym-402516"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 55 · prototype

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

[Разбор связанной реализации](symbols-0403.md#sym-402497)

<a id="sym-402517"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 56 · prototype

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForCategory(const FString & Category)
```

[Разбор связанной реализации](symbols-0403.md#sym-402498)

<a id="sym-402518"></a>

## SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 57 · prototype

```
TSharedRef<SWidget> SNiagaraStackItemGroupAddMenu::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402499)

<a id="sym-402519"></a>

## SNiagaraStackItemGroupAddMenu::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 58 · prototype

```
bool SNiagaraStackItemGroupAddMenu::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402500)

<a id="sym-402520"></a>

## SNiagaraStackItemGroupAddMenu::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 59 · prototype

```
void SNiagaraStackItemGroupAddMenu::OnItemActivated(const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402484)

<a id="sym-402521"></a>

## SNiagaraStackItemGroupAddMenu::OnItemRowHoverEvent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 60 · prototype

```
void SNiagaraStackItemGroupAddMenu::OnItemRowHoverEvent(const TSharedPtr<FNiagaraMenuAction_Generic> & Item,bool bHover) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402485)

<a id="sym-402522"></a>

## SNiagaraStackItemGroupAddMenu::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 62 · prototype

```
void SNiagaraStackItemGroupAddMenu::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

[Разбор связанной реализации](symbols-0403.md#sym-402486)

<a id="sym-402523"></a>

## SNiagaraStackItemGroupAddMenu::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackItemGroupAddMenu.h, строка 64 · function

```
FText SNiagaraStackItemGroupAddMenu::GetFilterText() const
```

Возвращает результат ActionSelector->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает ActionSelector->GetFilterText()
```

<a id="sym-402524"></a>

## SNiagaraStackModuleItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 40 · function

```
void SNiagaraStackModuleItem::Construct(const FArguments & InArgs,UNiagaraStackModuleItem & InModuleItem,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 40–44

```
42 Записывает в ModuleItem значение &InModuleItem
43 Вызывает SNiagaraStackItem::Construct(SNiagaraStackItem::FArguments(), InModuleItem, InStackViewModel)
```

<a id="sym-402525"></a>

## SNiagaraStackModuleItem::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 46 · function

```
void SNiagaraStackModuleItem::FillRowContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 46–50

```
48 Вызывает FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions(MenuBuilder, *ModuleItem, this->AsShared())
49 Вызывает FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions(MenuBuilder, *ModuleItem)
```

<a id="sym-402526"></a>

## SNiagaraStackModuleItem::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 52 · function

```
FReply SNiagaraStackModuleItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 52–60

```
54 Если (ModuleItem->OpenSourceAsset())
56   Возвращает FReply::Handled()
59 Возвращает FReply::Unhandled()
```

<a id="sym-402527"></a>

## SNiagaraStackModuleItem::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 62 · function

```
void SNiagaraStackModuleItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 62–70

```
64 Если (ModuleItem->GetIsModuleScriptReassignmentPending())
66   Вызывает ModuleItem->SetIsModuleScriptReassignmentPending(false)
67   Вызывает ShowReassignModuleScriptMenu()
69 Вызывает SNiagaraStackItem::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-402528"></a>

## SNiagaraStackModuleItem::AddCustomRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 72 · function

```
void SNiagaraStackModuleItem::AddCustomRowWidgets(TSharedRef<SHorizontalBox> HorizontalBox)
```

AST · строки 72–160

```
75 Если (ModuleItem->IsScratchModule())
77   Операция — HorizontalBox->AddSlot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .OnClicked(this, &SNiagaraStackModuleItem::ScratchButtonPressed) .ToolTipText(LOCTEXT("OpenInScratchToolTip", "Open this module in the scratch pad.")) .ContentPadding(FMargin(1.0f, 0.0f)) .Content() [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("Tab.ScratchPad")) ] ]
94 Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu) .ContentPadding(FMargin(2)) .ToolTipText(this, &SNiagaraStackModuleItem::GetVersionSelectionMenuTooltip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SNiagaraStackModuleItem::GetVersionSelectionMenuVisibility) .IsEnabled(this, &SNiagaraStackModuleItem::GetVersionSelectionMenuEnabled) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(this, &SNiagaraStackModuleItem::GetVersionSelectorColor) .Text(FEditorFontGlyphs::Random) ] ]
119 Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(AddButton, SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(this, &SNiagaraStackModuleItem::RaiseActionMenuClicked) .ContentPadding(FMargin(2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SNiagaraStackModuleItem::GetRaiseActionMenuVisibility) .IsEnabled(this, &SNiagaraStackModuleItem::GetButtonsEnabled) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
141 Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsFocusable(false) .ToolTipText(LOCTEXT("RefreshTooltip", "Refresh this module")) .Visibility(this, &SNiagaraStackModuleItem::GetRefreshVisibility) .IsEnabled(this, &SNiagaraStackModuleItem::GetButtonsEnabled) .OnClicked(this, &SNiagaraStackModuleItem::RefreshClicked) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Refresh) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-402529"></a>

## SNiagaraStackModuleItem::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 162 · function

```
FSlateColor SNiagaraStackModuleItem::GetVersionSelectorColor() const
```

AST · строки 162–175

```
164 Объявляет — UNiagaraScript* Script = ModuleItem->GetModuleNode().FunctionScript;
166 Если (Script && Script->IsVersioningEnabled())
168   Объявляет — FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(ModuleItem->GetModuleNode().SelectedScriptVersion);
169   Если (ScriptData && ScriptData->Version < Script->GetExposedVersion())
171     Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.IconColor.VersionUpgrade")
174 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.FlatButtonColor")
```

<a id="sym-402530"></a>

## SNiagaraStackModuleItem::AddContainerForRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 177 · function

```
TSharedRef<SWidget> SNiagaraStackModuleItem::AddContainerForRowWidgets(TSharedRef<SWidget> RowWidgets)
```

AST · строки 177–188

```
179 Возвращает SNew(SDropTarget) .OnAllowDrop(this, &SNiagaraStackModuleItem::OnModuleItemAllowDrop) .OnDropped(this, &SNiagaraStackModuleItem::OnModuleItemDrop) .HorizontalImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.DropTarget.BorderHorizontal")) .VerticalImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.DropTarget.BorderVertical")) .Content() [ RowWidgets ]
```

<a id="sym-402531"></a>

## SNiagaraStackModuleItem::GetButtonsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 190 · function

```
bool SNiagaraStackModuleItem::GetButtonsEnabled() const
```

AST · строки 190–193

```
192 Возвращает ModuleItem->GetOwnerIsEnabled() && ModuleItem->GetIsEnabled()
```

<a id="sym-402532"></a>

## SNiagaraStackModuleItem::GetRaiseActionMenuVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 195 · function

```
EVisibility SNiagaraStackModuleItem::GetRaiseActionMenuVisibility() const
```

AST · строки 195–198

```
197 Возвращает CanRaiseActionMenu() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402533"></a>

## SNiagaraStackModuleItem::GetRefreshVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 200 · function

```
EVisibility SNiagaraStackModuleItem::GetRefreshVisibility() const
```

AST · строки 200–209

```
202 Объявляет — bool bShowRefresh = false;
203 Если (UNiagaraGraph* Graph = ModuleItem->GetModuleNode().GetCalledGraph())
205   Объявляет — FString OutVal;
206   Записывает в bShowRefresh значение Graph->GetPropertyMetadata(TEXT("DisplayNameArg0"), OutVal)
208 Возвращает bShowRefresh && ModuleItem->CanRefresh() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402534"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 211 · function

```
EVisibility SNiagaraStackModuleItem::GetVersionSelectionMenuVisibility() const
```

AST · строки 211–219

```
213 Объявляет — UNiagaraScript* Script = ModuleItem->GetModuleNode().FunctionScript;
214 Если (Script && Script->IsVersioningEnabled() && Script->GetAllAvailableVersions().Num() > 1)
216   Возвращает EVisibility::Visible
218 Возвращает EVisibility::Collapsed
```

<a id="sym-402535"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 221 · function

```
bool SNiagaraStackModuleItem::GetVersionSelectionMenuEnabled() const
```

Возвращает результат ModuleItem->CanMoveAndDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–225

```
224 Возвращает ModuleItem->CanMoveAndDelete()
```

<a id="sym-402536"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 227 · function

```
FText SNiagaraStackModuleItem::GetVersionSelectionMenuTooltip() const
```

AST · строки 227–249

```
229 Объявляет — FText BaseText;
230 Если (ModuleItem->CanMoveAndDelete())
232   Записывает в BaseText значение LOCTEXT("VersionTooltip", "Change the version of this module script.")
234 Иначе
236   Записывает в BaseText значение LOCTEXT("VersionTooltipDisabled", "The version of this module script can only be changed in the parent emitter.")
239 Если (UNiagaraScript* Script = ModuleItem->GetModuleNode().FunctionScript; Script && Script->IsVersioningEnabled())
241   Если (FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(ModuleItem->GetModuleNode().SelectedScriptVersion))
244     Объявляет — FText VersionText = FText::Format(FText::FromString("{0}.{1}"), ScriptData->Version.MajorVersion, ScriptData->Version.MinorVersion);
245     Возвращает FText::Format(LOCTEXT("VersionTooltipFormat", "{0}\nCurrently used module version: {1}"), BaseText, VersionText)
248 Возвращает BaseText
```

<a id="sym-402537"></a>

## SNiagaraStackModuleItem::ScratchButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 251 · function

```
FReply SNiagaraStackModuleItem::ScratchButtonPressed() const
```

AST · строки 251–261

```
253 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchModuleViewModel = ModuleItem->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetViewModelForScript(ModuleItem->GetModuleNode().FunctionScript);
255 Если (ScratchModuleViewModel.IsValid())
257   Вызывает ModuleItem->GetSystemViewModel()->GetScriptScratchPadViewModel()->FocusScratchPadScriptViewModel(ScratchModuleViewModel.ToSharedRef())
258   Возвращает FReply::Handled()
260 Возвращает FReply::Unhandled()
```

<a id="sym-402538"></a>

## OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 263 · function

```
void OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 263–274

```
265 Если (SelectedActions.Num() == 1 && (InSelectionType == ESelectInfo::OnKeyPress || InSelectionType == ESelectInfo::OnMouseClick))
267   Объявляет — TSharedPtr<FNiagaraMenuAction> Action = StaticCastSharedPtr<FNiagaraMenuAction>(SelectedActions[0]);
268   Если (Action.IsValid())
270     Вызывает FSlateApplication::Get().DismissAllMenus()
271     Вызывает Action->ExecuteAction()
```

<a id="sym-402539"></a>

## SNiagaraStackModuleItem::RaiseActionMenuClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 276 · function

```
TSharedRef<SWidget> SNiagaraStackModuleItem::RaiseActionMenuClicked()
```

AST · строки 276–287

```
278 Если (CanRaiseActionMenu())
280   Объявляет — UNiagaraNodeAssignment* AssignmentNode = Cast<UNiagaraNodeAssignment>(&ModuleItem->GetModuleNode());
281   Если (AssignmentNode != nullptr)
283     Возвращает AssignmentNode->CreateAddParameterMenu(AddButton)
286 Возвращает SNullWidget::NullWidget
```

<a id="sym-402540"></a>

## SNiagaraStackModuleItem::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 289 · function

```
void SNiagaraStackModuleItem::SwitchToVersion(FNiagaraAssetVersion Version)
```

Передаёт управление ModuleItem->ChangeScriptVersion с аргументами Version.VersionGuid. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает ModuleItem->ChangeScriptVersion(Version.VersionGuid)
```

<a id="sym-402541"></a>

## SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 294 · function

```
TSharedRef<SWidget> SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu()
```

AST · строки 294–325

```
296 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
297 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
299 Объявляет — UNiagaraScript* Script = ModuleItem->GetModuleNode().FunctionScript;
300 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = Script->GetAllAvailableVersions();
301 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
303   Если (!Version.bIsVisibleInVersionSelector)
305     Переходит к следующей итерации — continue;
307   Объявляет — FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(Version.VersionGuid);
308   Объявляет — bool bIsSelected = ModuleItem->GetModuleNode().SelectedScriptVersion == Version.VersionGuid;
310   Объявляет — FText Tooltip = LOCTEXT("NiagaraSelectVersion_Tooltip", "Select this version to use for the module");
311   Если (!ScriptData->VersionChangeDescription.IsEmpty())
313     Записывает в Tooltip значение FText::Format(LOCTEXT("NiagaraSelectVersionChangelist_Tooltip", "Select this version to use for the module. Change description for this version:\n{0}"), ScriptData->VersionChangeDescription)
316   Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &SNiagaraStackModuleItem::SwitchToVersion, Version), FCanExecuteAction(), FIsActionChecked::CreateLambda([bIsSelected]() { return bIsSelected; }));
319   Объявляет — FText Format = (Version == Script->GetExposedVersion()) ? FText::FromString("{0}.{1}*") : FText::FromString("{0}.{1}");
320   Объявляет — FText Label = FText::Format(Format, Version.MajorVersion, Version.MinorVersion);
321   Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
324 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-402542"></a>

## SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu::__anonaf4788760102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 318 · function

```
SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu::__anonaf4788760102()
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [bIsSelected]
318 Возвращает bIsSelected
```

<a id="sym-402543"></a>

## SNiagaraStackModuleItem::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 327 · function

```
TSharedRef<SExpanderArrow> SNiagaraStackModuleItem::CreateCustomActionExpander(const FCustomExpanderData & ActionMenuData)
```

Возвращает результат SNew с аргументами SNiagaraActionMenuExpander, ActionMenuData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает SNew(SNiagaraActionMenuExpander, ActionMenuData)
```

<a id="sym-402544"></a>

## SNiagaraStackModuleItem::CanRaiseActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 332 · function

```
bool SNiagaraStackModuleItem::CanRaiseActionMenu() const
```

AST · строки 332–335

```
334 Возвращает Cast<UNiagaraNodeAssignment>(&ModuleItem->GetModuleNode()) != nullptr
```

<a id="sym-402545"></a>

## SNiagaraStackModuleItem::RefreshClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 337 · function

```
FReply SNiagaraStackModuleItem::RefreshClicked()
```

AST · строки 337–341

```
339 Вызывает ModuleItem->Refresh()
340 Возвращает FReply::Handled()
```

<a id="sym-402546"></a>

## SNiagaraStackModuleItem::OnModuleItemDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 343 · function

```
FReply SNiagaraStackModuleItem::OnModuleItemDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 343–354

```
345 Объявляет — TSharedPtr<FDragDropOperation> DragDropOperation = InDragDropEvent.GetOperation();
346 Если (DragDropOperation)
348   Объявляет — UNiagaraStackEntry::FDropRequest DropRequest(DragDropOperation.ToSharedRef(), EItemDropZone::OntoItem, UNiagaraStackEntry::EDragOptions::None, UNiagaraStackEntry::EDropOptions::None);
349   Объявляет — TOptional<UNiagaraStackEntry::FDropRequestResponse> DropResponse = ModuleItem->Drop(DropRequest);
350   Возвращает (DropResponse.IsSet() && (DropResponse->DropZone == EItemDropZone::OntoItem)) ? FReply::Handled() : FReply::Unhandled()
353 Возвращает FReply::Unhandled()
```

<a id="sym-402547"></a>

## SNiagaraStackModuleItem::OnModuleItemAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 356 · function

```
bool SNiagaraStackModuleItem::OnModuleItemAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 356–361

```
358 Объявляет — UNiagaraStackEntry::FDropRequest AllowDropRequest(DragDropOperation.ToSharedRef(), EItemDropZone::OntoItem, UNiagaraStackEntry::EDragOptions::None, UNiagaraStackEntry::EDropOptions::None);
359 Объявляет — TOptional<UNiagaraStackEntry::FDropRequestResponse> AllowDropResponse = ModuleItem->CanDrop(AllowDropRequest);
360 Возвращает AllowDropResponse.IsSet() && AllowDropResponse->DropZone == EItemDropZone::OntoItem
```

<a id="sym-402548"></a>

## ReassignModuleScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 363 · function

```
void ReassignModuleScript(UNiagaraStackModuleItem * ModuleItem,FAssetData NewModuleScriptAsset)
```

AST · строки 363–370

```
365 Объявляет — UNiagaraScript* NewModuleScript = Cast<UNiagaraScript>(NewModuleScriptAsset.GetAsset());
366 Если (NewModuleScript != nullptr)
368   Вызывает ModuleItem->ReassignModuleScript(NewModuleScript)
```

<a id="sym-402549"></a>

## SNiagaraStackModuleItem::CollectModuleActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 372 · function

```
void SNiagaraStackModuleItem::CollectModuleActions(FGraphActionListBuilderBase & ModuleActions)
```

AST · строки 372–404

```
374 Объявляет — TArray<FAssetData> ModuleAssets;
375 Объявляет — FNiagaraEditorUtilities::FGetFilteredScriptAssetsOptions ModuleScriptFilterOptions;
376 Записывает в ModuleScriptFilterOptions.ScriptUsageToInclude значение ENiagaraScriptUsage::Module
377 Записывает в ModuleScriptFilterOptions.TargetUsageToMatch значение ModuleItem->GetOutputNode()->GetUsage()
378 Записывает в ModuleScriptFilterOptions.bIncludeNonLibraryScripts значение bLibraryOnly == false
379 Вызывает FNiagaraEditorUtilities::GetFilteredScriptAssets(ModuleScriptFilterOptions, ModuleAssets)
380 Перебор — for (const FAssetData& ModuleAsset : ModuleAssets)
382   Объявляет — FText Category;
383   Вызывает ModuleAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Category), Category)
384   Если (Category.IsEmptyOrWhitespace())
386     Записывает в Category значение LOCTEXT("ModuleNotCategorized", "Uncategorized Modules")
389   Объявляет — bool bIsInLibrary = FNiagaraEditorUtilities::IsScriptAssetInLibrary(ModuleAsset);
391   Объявляет — FText DisplayName = FNiagaraEditorUtilities::FormatScriptName(ModuleAsset.AssetName, bIsInLibrary);
393   Объявляет — FText AssetDescription;
394   Вызывает ModuleAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Description), AssetDescription)
395   Объявляет — FText Description = FNiagaraEditorUtilities::FormatScriptDescription(AssetDescription, ModuleAsset.GetSoftObjectPath(), bIsInLibrary);
397   Объявляет — FText Keywords;
398   Вызывает ModuleAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Keywords), Keywords)
400   Объявляет — TSharedPtr<FNiagaraMenuAction> ModuleAction(new FNiagaraMenuAction(Category, DisplayName, Description, 0, Keywords, FNiagaraMenuAction::FOnExecuteStackAction::CreateStatic(&ReassignModuleScript, ModuleItem, ModuleAsset)));
402   Вызывает ModuleActions.AddAction(ModuleAction)
```

<a id="sym-402550"></a>

## SNiagaraStackModuleItem::ShowReassignModuleScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 406 · function

```
void SNiagaraStackModuleItem::ShowReassignModuleScriptMenu()
```

AST · строки 406–445

```
408 Объявляет — TSharedPtr<SNiagaraLibraryOnlyToggleHeader> LibraryOnlyToggle;
409 Объявляет — TSharedPtr<SGraphActionMenu> GraphActionMenu;
411 Объявляет — TSharedRef<SBorder> MenuWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) .WidthOverride(300) .HeightOverride(400) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(1.0f) [ SAssignNew(LibraryOnlyToggle, SNiagaraLibraryOnlyToggleHeader) .HeaderLabelText(LOCTEXT("ReassignModuleLabel", "Select a new module")) .LibraryOnly(this, &SNiagaraStackModuleItem::GetLibraryOnly) .LibraryOnlyChanged(this, &SNiagaraStackModuleItem::SetLibraryOnly) ] +SVerticalBox::Slot() .FillHeight(15) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected_Static(OnActionSelected) .OnCollectAllActions(this, &SNiagaraStackModuleItem::CollectModuleActions) .ShowFilterTextBox(true) ] ] ];
439 Вызывает LibraryOnlyToggle->SetActionMenu(GraphActionMenu.ToSharedRef())
441 Объявляет — FGeometry ThisGeometry = GetCachedGeometry();
442 Объявляет — bool bAutoAdjustForDpiScale = false;
443 Объявляет — FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition(ThisGeometry.GetLayoutBoundingRect(), MenuWidget->GetDesiredSize(), bAutoAdjustForDpiScale);
444 Вызывает FSlateApplication::Get().PushMenu(AsShared(), FWidgetPath(), MenuWidget, MenuPosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-402551"></a>

## SNiagaraStackModuleItem::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 447 · function

```
bool SNiagaraStackModuleItem::GetLibraryOnly() const
```

AST · строки 447–450

```
449 Возвращает bLibraryOnly
```

<a id="sym-402552"></a>

## SNiagaraStackModuleItem::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.cpp, строка 452 · function

```
void SNiagaraStackModuleItem::SetLibraryOnly(bool bInLibraryOnly)
```

Выполняет присваивание bLibraryOnly из bInLibraryOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в bLibraryOnly значение bInLibraryOnly
```

<a id="sym-402553"></a>

## SNiagaraStackModuleItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 20 · function

```
SNiagaraStackModuleItem::SLATE_BEGIN_ARGS(SNiagaraStackModuleItem)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-402554"></a>

## SNiagaraStackModuleItem::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 21 · prototype

```
SNiagaraStackModuleItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402555"></a>

## SNiagaraStackModuleItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 23 · prototype

```
void SNiagaraStackModuleItem::Construct(const FArguments & InArgs,UNiagaraStackModuleItem & InModuleItem,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402524)

<a id="sym-402556"></a>

## SNiagaraStackModuleItem::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 25 · prototype

```
void SNiagaraStackModuleItem::FillRowContextMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0403.md#sym-402525)

<a id="sym-402557"></a>

## SNiagaraStackModuleItem::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 28 · prototype

```
FReply SNiagaraStackModuleItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402526)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-402558"></a>

## SNiagaraStackModuleItem::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 29 · prototype

```
void SNiagaraStackModuleItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0403.md#sym-402527)

<a id="sym-402559"></a>

## SNiagaraStackModuleItem::AddCustomRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 32 · prototype

```
void SNiagaraStackModuleItem::AddCustomRowWidgets(TSharedRef<SHorizontalBox> HorizontalBox)
```

[Разбор связанной реализации](symbols-0403.md#sym-402528)

<a id="sym-402560"></a>

## SNiagaraStackModuleItem::AddContainerForRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 34 · prototype

```
TSharedRef<SWidget> SNiagaraStackModuleItem::AddContainerForRowWidgets(TSharedRef<SWidget> RowWidgets)
```

[Разбор связанной реализации](symbols-0403.md#sym-402530)

<a id="sym-402561"></a>

## SNiagaraStackModuleItem::GetButtonsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 37 · prototype

```
bool SNiagaraStackModuleItem::GetButtonsEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402531)

<a id="sym-402562"></a>

## SNiagaraStackModuleItem::GetRaiseActionMenuVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 39 · prototype

```
EVisibility SNiagaraStackModuleItem::GetRaiseActionMenuVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402532)

<a id="sym-402563"></a>

## SNiagaraStackModuleItem::GetRefreshVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 41 · prototype

```
EVisibility SNiagaraStackModuleItem::GetRefreshVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402533)

<a id="sym-402564"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 43 · prototype

```
EVisibility SNiagaraStackModuleItem::GetVersionSelectionMenuVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402534)

<a id="sym-402565"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 44 · prototype

```
bool SNiagaraStackModuleItem::GetVersionSelectionMenuEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402535)

<a id="sym-402566"></a>

## SNiagaraStackModuleItem::GetVersionSelectionMenuTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 45 · prototype

```
FText SNiagaraStackModuleItem::GetVersionSelectionMenuTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402536)

<a id="sym-402567"></a>

## SNiagaraStackModuleItem::ScratchButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 47 · prototype

```
FReply SNiagaraStackModuleItem::ScratchButtonPressed() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402537)

<a id="sym-402568"></a>

## SNiagaraStackModuleItem::RaiseActionMenuClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 49 · prototype

```
TSharedRef<SWidget> SNiagaraStackModuleItem::RaiseActionMenuClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402539)

<a id="sym-402569"></a>

## SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 51 · prototype

```
TSharedRef<SWidget> SNiagaraStackModuleItem::GetVersionSelectorDropdownMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402541)

<a id="sym-402570"></a>

## SNiagaraStackModuleItem::CanRaiseActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 53 · prototype

```
bool SNiagaraStackModuleItem::CanRaiseActionMenu() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402544)

<a id="sym-402571"></a>

## SNiagaraStackModuleItem::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 55 · prototype

```
TSharedRef<SExpanderArrow> SNiagaraStackModuleItem::CreateCustomActionExpander(const struct FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-0403.md#sym-402543)

<a id="sym-402572"></a>

## SNiagaraStackModuleItem::RefreshClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 57 · prototype

```
FReply SNiagaraStackModuleItem::RefreshClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402545)

<a id="sym-402573"></a>

## SNiagaraStackModuleItem::OnModuleItemDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 59 · prototype

```
FReply SNiagaraStackModuleItem::OnModuleItemDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402546)

<a id="sym-402574"></a>

## SNiagaraStackModuleItem::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 61 · prototype

```
FSlateColor SNiagaraStackModuleItem::GetVersionSelectorColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402529)

<a id="sym-402575"></a>

## SNiagaraStackModuleItem::OnModuleItemAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 63 · prototype

```
bool SNiagaraStackModuleItem::OnModuleItemAllowDrop(TSharedPtr<class FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0403.md#sym-402547)

<a id="sym-402576"></a>

## SNiagaraStackModuleItem::CollectModuleActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 65 · prototype

```
void SNiagaraStackModuleItem::CollectModuleActions(FGraphActionListBuilderBase & ModuleActions)
```

[Разбор связанной реализации](symbols-0403.md#sym-402549)

<a id="sym-402577"></a>

## SNiagaraStackModuleItem::ShowReassignModuleScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 67 · prototype

```
void SNiagaraStackModuleItem::ShowReassignModuleScriptMenu()
```

[Разбор связанной реализации](symbols-0403.md#sym-402550)

<a id="sym-402578"></a>

## SNiagaraStackModuleItem::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 69 · prototype

```
bool SNiagaraStackModuleItem::GetLibraryOnly() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402551)

<a id="sym-402579"></a>

## SNiagaraStackModuleItem::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 71 · prototype

```
void SNiagaraStackModuleItem::SetLibraryOnly(bool bInLibraryOnly)
```

[Разбор связанной реализации](symbols-0403.md#sym-402552)

<a id="sym-402580"></a>

## SNiagaraStackModuleItem::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackModuleItem.h, строка 73 · prototype

```
void SNiagaraStackModuleItem::SwitchToVersion(FNiagaraAssetVersion Version)
```

[Разбор связанной реализации](symbols-0403.md#sym-402540)

<a id="sym-402581"></a>

## SNiagaraStackRowPerfWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 27 · function

```
void SNiagaraStackRowPerfWidget::Construct(const FArguments & InArgs,UNiagaraStackEntry * InStackEntry,ENiagaraPerformanceStateScopeMode InStatScopeMode)
```

AST · строки 27–109

```
29 Записывает в StackEntry значение InStackEntry
30 Записывает в StatScopeMode значение InStatScopeMode
32 Вызывает SetToolTipText(CreateTooltipText())
33 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SNiagaraStackRowPerfWidget::IsVisible))
35 Объявляет — TSharedRef<SWidget> PerfWidget = SNew(SBox) .HeightOverride(16) .WidthOverride(70) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ // displaying evaluation type SNew(STextBlock) .Margin(FMargin(0, 0, 3, 1)) .Justification(ETextJustify::Right) .Font(FNiagaraEditorWidgetsStyle::Get().GetFontStyle("NiagaraEditor.Stack.Stats.EvalTypeFont")) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.EvalTypeColor")) .Text(this, &SNiagaraStackRowPerfWidget::GetEvalTypeDisplayText) ] + SHorizontalBox::Slot() [ // displaying perf cost SNew(STextBlock) .Justification(ETextJustify::Right) .Margin(FMargin(0, 0, 0, 1)) .Font(this, &SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextFont) .ColorAndOpacity(this, &SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextColor) .Text(this, &SNiagaraStackRowPerfWidget::GetPerformanceDisplayText) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(70 - GetFullBarWidth(), 0, 0, 2)) .VAlign(VAlign_Bottom) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() [ // Placeholder brush to fill the remaining space SNew(SBox) .HeightOverride(2) .WidthOverride(this, &SNiagaraStackRowPerfWidget::GetPlaceholderBrushWidth) .Visibility(this, &SNiagaraStackRowPerfWidget::GetPerfBarVisibility) [ SNew(SColorBlock) .Color(this, &SNiagaraStackRowPerfWidget::GetPlaceholderBrushColor) ] ] +SWrapBox::Slot() [ // Colored visualization brush SNew(SBox) .HeightOverride(2) .WidthOverride(this, &SNiagaraStackRowPerfWidget::GetVisualizationBrushWidth) .Visibility(this, &SNiagaraStackRowPerfWidget::GetPerfBarVisibility) [ SNew(SColorBlock) .Color(this, &SNiagaraStackRowPerfWidget::GetVisualizationBrushColor) ] ] ] ];
105 Операция — ChildSlot [ PerfWidget ]
```

<a id="sym-402582"></a>

## SNiagaraStackRowPerfWidget::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 111 · function

```
void SNiagaraStackRowPerfWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 111–152

```
113 Если (!HasPerformanceData())
115   Завершает вызов без значения
117 Записывает в GroupOverallTime значение CalculateGroupOverallTime(IsEmitterStack() ? GetEmitter().Emitter->GetUniqueEmitterName() : "Main")
118 Если (IsSystemStack())
120   Записывает в EmitterTimeTotal значение 0
121   Перебор — for (const FNiagaraEmitterHandle& Handle : StackEntry->GetSystemViewModel()->GetSystem().GetEmitterHandles())
123     Обновляет EmitterTimeTotal операцией += с CalculateGroupOverallTime(Handle.GetInstance().Emitter->GetUniqueEmitterName())
126 Если (IsGpuEmitter())
128   Если (GetUsage() == ENiagaraScriptUsage::ParticleUpdateScript)
130     Объявляет — static const FString GpuStatName = TEXT("GPU_Stage_") + UNiagaraSimulationStageBase::ParticleSpawnUpdateName.ToString();
131     Записывает в GroupOverallTime значение CalculateGroupOverallTime(GpuStatName)
133   Если (GetUsage() == ENiagaraScriptUsage::ParticleSimulationStageScript)
135     Объявляет — FString SimStageName = "";
136     Объявляет — UNiagaraStackSimulationStageGroup* SimStageGroup = Cast<UNiagaraStackSimulationStageGroup>(StackEntry);
137     Если (SimStageGroup)
139       Объявляет — UNiagaraSimulationStageBase* SimStage = SimStageGroup->GetSimulationStage();
140       Записывает в SimStageName значение SimStage->SimulationStageName.ToString()
143     Записывает в GroupOverallTime значение CalculateGroupOverallTime("GPU_Stage_" + SimStageName)
147 Записывает в StackEntryTime значение CalculateStackEntryTime()
148 Если (GetUsage() == ENiagaraScriptUsage::ParticleSpawnScript && IsInterpolatedSpawnEnabled())
150   Записывает в UpdateInSpawnTime значение CalculateGroupOverallTime("MapUpdateMain")
```

<a id="sym-402583"></a>

## SNiagaraStackRowPerfWidget::GetFullBarWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 154 · function

```
float SNiagaraStackRowPerfWidget::GetFullBarWidth() const
```

AST · строки 154–157

```
156 Возвращает IsGroupHeaderEntry() ? 54 : 40
```

<a id="sym-402584"></a>

## SNiagaraStackRowPerfWidget::GetPerfBarVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 159 · function

```
EVisibility SNiagaraStackRowPerfWidget::GetPerfBarVisibility() const
```

AST · строки 159–162

```
161 Возвращает StatScopeMode == ENiagaraPerformanceStateScopeMode::Detailed ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-402585"></a>

## SNiagaraStackRowPerfWidget::GetVisualizationBrushWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 164 · function

```
FOptionalSize SNiagaraStackRowPerfWidget::GetVisualizationBrushWidth() const
```

AST · строки 164–182

```
166 Если (IsGroupHeaderEntry())
168   Если (GetUsage() == ENiagaraScriptUsage::ParticleSpawnScript && IsInterpolatedSpawnEnabled())
170     Объявляет — float Factor = GroupOverallTime == 0 ? 1 : (1 - UpdateInSpawnTime / GroupOverallTime);
171     Возвращает GetFullBarWidth() * FMath::Min(Factor, 1.0f)
173   Если (IsSystemStack())
175     Объявляет — float Factor = GroupOverallTime == 0 ? 1 : (1 - EmitterTimeTotal / GroupOverallTime);
176     Возвращает GetFullBarWidth() * FMath::Min(Factor, 1.0f)
178   Возвращает GetFullBarWidth()
180 Объявляет — float PercentageFactor = GroupOverallTime == 0 ? 0 : StackEntryTime / GroupOverallTime;
181 Возвращает GetFullBarWidth() * FMath::Min(PercentageFactor, 1.0f)
```

<a id="sym-402586"></a>

## SNiagaraStackRowPerfWidget::GetPlaceholderBrushWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 184 · function

```
FOptionalSize SNiagaraStackRowPerfWidget::GetPlaceholderBrushWidth() const
```

AST · строки 184–187

```
186 Возвращает GetFullBarWidth() - GetVisualizationBrushWidth().Get()
```

<a id="sym-402587"></a>

## SNiagaraStackRowPerfWidget::GetVisualizationBrushColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 189 · function

```
FLinearColor SNiagaraStackRowPerfWidget::GetVisualizationBrushColor() const
```

AST · строки 189–217

```
191 Объявляет — ENiagaraScriptUsage Usage = GetUsage();
192 Если (Usage == ENiagaraScriptUsage::ParticleUpdateScript)
194   Если (IsGpuEmitter())
196     Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleSpawn")
198   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleUpdate")
200 Если (Usage == ENiagaraScriptUsage::ParticleSpawnScript)
202   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleSpawn")
204 Если (Usage == ENiagaraScriptUsage::SystemSpawnScript || Usage == ENiagaraScriptUsage::SystemUpdateScript)
206   Если (IsEmitterStack())
208     Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorEmitter")
210   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorSystem")
212 Если (Usage == ENiagaraScriptUsage::ParticleSimulationStageScript)
214   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleUpdate")
216 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorDefault")
```

<a id="sym-402588"></a>

## SNiagaraStackRowPerfWidget::GetPlaceholderBrushColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 219 · function

```
FLinearColor SNiagaraStackRowPerfWidget::GetPlaceholderBrushColor() const
```

AST · строки 219–234

```
221 Если (IsGroupHeaderEntry() && GetUsage() == ENiagaraScriptUsage::ParticleSpawnScript && IsInterpolatedSpawnEnabled())
223   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleUpdate")
225 Если (IsGroupHeaderEntry() && GetUsage() == ENiagaraScriptUsage::SystemUpdateScript && IsSystemStack())
227   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimeUsageColorEmitter")
229 Если (IsGroupHeaderEntry() && GetUsage() == ENiagaraScriptUsage::SystemSpawnScript && IsSystemStack())
231   Возвращает FLinearColor(FColor(241, 99, 6))
233 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.RuntimePlaceholderColor")
```

<a id="sym-402589"></a>

## SNiagaraStackRowPerfWidget::HasPerformanceData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 236 · function

```
bool SNiagaraStackRowPerfWidget::HasPerformanceData() const
```

AST · строки 236–257

```
238 Ветка препроцессора — #if STATS
239   Если (IsFinalized())
241     Возвращает false
244   Объявляет — const bool IsPerfCaptureEnabled = StackEntry->GetSystemViewModel()->IsPerformanceStatsEnabled() && (StackEntry->GetSystemViewModel()->GetPerformanceStateScopeMode() >= StatScopeMode);
245   Если (IsPerfCaptureEnabled && (IsSystemStack() || IsEmitterStack()))
247     Возвращает (IsGroupHeaderEntry() || IsModuleEntry()) && (StackEntry->GetExecutionSubcategoryName() != UNiagaraStackEntry::FExecutionSubcategoryNames::Settings)
249   Если (IsPerfCaptureEnabled && IsParticleStack())
251     Возвращает IsGpuEmitter() ? (IsGroupHeaderEntry() && GetUsage() != ENiagaraScriptUsage::ParticleSpawnScript) : (IsGroupHeaderEntry() || IsModuleEntry())
253   Возвращает false
254   Ветка препроцессора — #else
255     Возвращает false
```

<a id="sym-402590"></a>

## SNiagaraStackRowPerfWidget::IsSystemStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 259 · function

```
bool SNiagaraStackRowPerfWidget::IsSystemStack() const
```

AST · строки 259–262

```
261 Возвращает StackEntry.IsValid() && StackEntry->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::System
```

<a id="sym-402591"></a>

## SNiagaraStackRowPerfWidget::IsEmitterStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 264 · function

```
bool SNiagaraStackRowPerfWidget::IsEmitterStack() const
```

AST · строки 264–267

```
266 Возвращает StackEntry.IsValid() && StackEntry->GetEmitterViewModel().IsValid() && StackEntry->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Emitter
```

<a id="sym-402592"></a>

## SNiagaraStackRowPerfWidget::IsParticleStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 269 · function

```
bool SNiagaraStackRowPerfWidget::IsParticleStack() const
```

AST · строки 269–272

```
271 Возвращает StackEntry.IsValid() && StackEntry->GetEmitterViewModel().IsValid() && StackEntry->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Particle
```

<a id="sym-402593"></a>

## SNiagaraStackRowPerfWidget::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 274 · function

```
EVisibility SNiagaraStackRowPerfWidget::IsVisible() const
```

AST · строки 274–277

```
276 Возвращает HasPerformanceData() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402594"></a>

## SNiagaraStackRowPerfWidget::IsFinalized

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 279 · function

```
bool SNiagaraStackRowPerfWidget::IsFinalized() const
```

AST · строки 279–282

```
281 Возвращает !StackEntry.IsValid() || StackEntry->IsFinalized()
```

<a id="sym-402595"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 284 · function

```
FText SNiagaraStackRowPerfWidget::GetPerformanceDisplayText() const
```

AST · строки 284–325

```
287 Если (IsFinalized())
289   Возвращает FText::FromString("N/A")
292 Объявляет — FNumberFormattingOptions TimeFormatOptions;
293 Записывает в TimeFormatOptions.MinimumIntegralDigits значение 1
294 Записывает в TimeFormatOptions.MinimumFractionalDigits значение 3
295 Записывает в TimeFormatOptions.MaximumFractionalDigits значение 3
296 Записывает в TimeFormatOptions.UseGrouping значение false
298 Если (IsGroupHeaderEntry())
300   Если (GroupOverallTime == 0)
302     Возвращает FText::FromString("N/A")
304   Если (GroupOverallTime >= 1000)
306     Возвращает FText::Format(FText::FromString("{0}s"), FText::AsNumber(GroupOverallTime / 1000, &TimeFormatOptions))
308   Возвращает FText::Format(FText::FromString("{0}ms"), FText::AsNumber(GroupOverallTime, &TimeFormatOptions))
310 Если (GetDisplayMode() == ENiagaraStatDisplayMode::Absolute)
312   Если (StackEntryTime >= 1000)
314     Возвращает FText::Format(FText::FromString("{0}s"), FText::AsNumber(StackEntryTime / 1000, &TimeFormatOptions))
316   Возвращает FText::Format(FText::FromString("{0}ms"), FText::AsNumber(StackEntryTime, &TimeFormatOptions))
318 Объявляет — FNumberFormattingOptions PercentFormatOptions;
319 Записывает в PercentFormatOptions.MinimumIntegralDigits значение 1
320 Записывает в PercentFormatOptions.MinimumFractionalDigits значение 1
321 Записывает в PercentFormatOptions.MaximumFractionalDigits значение 1
322 Записывает в PercentFormatOptions.RoundingMode значение HalfToZero
323 Объявляет — float RuntimeFactor = GroupOverallTime == 0 ? 0 : StackEntryTime / GroupOverallTime;
324 Возвращает FText::Format(FText::FromString("{0}%"), FText::AsNumber(RuntimeFactor * 100, &PercentFormatOptions))
```

<a id="sym-402596"></a>

## SNiagaraStackRowPerfWidget::GetEvalTypeDisplayText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 327 · function

```
FText SNiagaraStackRowPerfWidget::GetEvalTypeDisplayText() const
```

AST · строки 327–334

```
329 Если (!IsGroupHeaderEntry() || GroupOverallTime == 0)
331   Возвращает FText()
333 Возвращает FText::FromString(GetEvaluationType() == ENiagaraStatEvaluationType::Maximum ? "Max" : "Avg")
```

<a id="sym-402597"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 336 · function

```
FSlateColor SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextColor() const
```

AST · строки 336–365

```
339 Если (IsFinalized())
341   Возвращает FSlateColor(FLinearColor::Black)
343 Если (IsEntrySelected())
345   Возвращает FSlateColor(FLinearColor::Black)
347 Если (IsGroupHeaderEntry())
349   Возвращает FSlateColor(FLinearColor::White)
351 Объявляет — float RuntimeFactor = GroupOverallTime == 0 ? 0 : StackEntryTime / GroupOverallTime;
352 Если (RuntimeFactor < 0.25)
354   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.LowCostColor")
356 Если (RuntimeFactor < 0.5)
358   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.MediumCostColor")
360 Если (RuntimeFactor < 0.75)
362   Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.HighCostColor")
364 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.Stats.MaxCostColor")
```

<a id="sym-402598"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextFont

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 367 · function

```
FSlateFontInfo SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextFont() const
```

AST · строки 367–374

```
369 Если (IsGroupHeaderEntry())
371   Возвращает FNiagaraEditorWidgetsStyle::Get().GetFontStyle("NiagaraEditor.Stack.Stats.GroupFont")
373 Возвращает FNiagaraEditorWidgetsStyle::Get().GetFontStyle("NiagaraEditor.Stack.Stats.DetailFont")
```

<a id="sym-402599"></a>

## SNiagaraStackRowPerfWidget::CreateTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 376 · function

```
FText SNiagaraStackRowPerfWidget::CreateTooltipText() const
```

AST · строки 376–418

```
378 Если (IsModuleEntry())
380   Если (IsEmitterStack())
382     Возвращает LOCTEXT("EmitterEntryTooltip", "This shows the module runtime cost in percent.\nThe displayed percentages relate only to the parent emitter script, not the whole system script.\nNote that the module calls do not add up to 100% because the emitter script itself has some overhead as well.")
384   Если (IsSystemStack())
386     Возвращает LOCTEXT("SystemEntryTooltip", "This shows the module runtime cost in percent.\nThe displayed percentages relate to the full system script, which has the emitter scripts embedded.\nNote that even without emitter cost, the module calls do not add up to 100% because the system script itself has some overhead as well.")
388   Возвращает LOCTEXT("ModuleEntryTooltip", "This shows the module runtime cost in percent.\nThe displayed percentage relates only to the parent script, not the whole emitter.\nThe module cost does not include work from DI calls to other threads, e.g. async collision traces.")
390 Если (IsGroupHeaderEntry())
392   Если (IsSystemStack())
394     Возвращает LOCTEXT("GroupHeaderSystemTooltip", "This is the total runtime cost of the system script and its module calls.\nSince the emitter scripts are embedded in the system scripts, they are part of this cost as well and visualized in a different color.\nNote that the module calls do not add up to 100% because the system script itself has some overhead as well.")
396   Если (IsEmitterStack())
398     Возвращает LOCTEXT("GroupHeaderEmitterTooltip", "This is the total runtime cost of the emitter script and its module calls.\nNote that the module calls do not add up to 100% because the script itself has some overhead as well.")
400   Если (GetUsage() == ENiagaraScriptUsage::ParticleSpawnScript)
402     Возвращает LOCTEXT("GroupHeaderSpawnTooltip", "This is the total runtime cost of the spawn script and its module calls.\nNote that the module calls do not add up to 100% because the script itself has some overhead as well.\nWhen interpolated spawn is enabled, this also includes the cost of running the update script on the spawned particles.")
404   Если (IsGpuEmitter())
406     Если (GetUsage() == ENiagaraScriptUsage::ParticleUpdateScript)
408       Возвращает LOCTEXT("GroupHeaderUpdateGPUTooltip", "This is the total GPU runtime cost of the combined spawn and update script call.\nThere are no individual module costs because the gpu stats cannot be measured on that level.")
410     Если (GetUsage() == ENiagaraScriptUsage::ParticleSimulationStageScript)
412       Возвращает LOCTEXT("GroupHeaderSimStageGPUTooltip", "This is the total GPU runtime cost of the simulation stage script.\nIf the simulation stage has more than one iteration then this is the combined sum of all iterations.")
415   Возвращает LOCTEXT("GroupHeaderTooltip", "This is the total runtime cost of the script and its module calls.\nNote that the module calls do not add up to 100% because the script itself has some overhead as well.")
417 Возвращает FText()
```

<a id="sym-402600"></a>

## SNiagaraStackRowPerfWidget::IsGroupHeaderEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 420 · function

```
bool SNiagaraStackRowPerfWidget::IsGroupHeaderEntry() const
```

AST · строки 420–423

```
422 Возвращает StackEntry.IsValid() && StackEntry->IsA(UNiagaraStackScriptItemGroup::StaticClass())
```

<a id="sym-402601"></a>

## SNiagaraStackRowPerfWidget::IsModuleEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 425 · function

```
bool SNiagaraStackRowPerfWidget::IsModuleEntry() const
```

AST · строки 425–428

```
427 Возвращает StackEntry.IsValid() && StackEntry->IsA(UNiagaraStackModuleItem::StaticClass())
```

<a id="sym-402602"></a>

## SNiagaraStackRowPerfWidget::IsEntrySelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 430 · function

```
bool SNiagaraStackRowPerfWidget::IsEntrySelected() const
```

AST · строки 430–441

```
432 Если (!StackEntry.IsValid())
434   Возвращает false
436 Если (!StackEntry->GetSystemViewModel()->GetSelectionViewModel())
438   Возвращает false
440 Возвращает StackEntry->GetSystemViewModel()->GetSelectionViewModel()->ContainsEntry(StackEntry.Get())
```

<a id="sym-402603"></a>

## SNiagaraStackRowPerfWidget::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 443 · function

```
FVersionedNiagaraEmitter SNiagaraStackRowPerfWidget::GetEmitter() const
```

AST · строки 443–450

```
445 Если (!StackEntry->GetEmitterViewModel())
447   Возвращает FVersionedNiagaraEmitter()
449 Возвращает StackEntry->GetEmitterViewModel().Get()->GetEmitter()
```

<a id="sym-402604"></a>

## SNiagaraStackRowPerfWidget::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 452 · function

```
ENiagaraScriptUsage SNiagaraStackRowPerfWidget::GetUsage() const
```

AST · строки 452–464

```
454 Объявляет — FName SubcategoryName = StackEntry->GetExecutionSubcategoryName();
455 Если (SubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::SimulationStage)
457   Возвращает ENiagaraScriptUsage::ParticleSimulationStageScript
459 Если (SubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn)
461   Возвращает StackEntry->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Particle ? ENiagaraScriptUsage::ParticleSpawnScript : ENiagaraScriptUsage::SystemSpawnScript
463 Возвращает StackEntry->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Particle ? ENiagaraScriptUsage::ParticleUpdateScript : ENiagaraScriptUsage::SystemUpdateScript
```

<a id="sym-402605"></a>

## SNiagaraStackRowPerfWidget::GetEvaluationType

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 466 · function

```
ENiagaraStatEvaluationType SNiagaraStackRowPerfWidget::GetEvaluationType() const
```

AST · строки 466–470

```
468 Объявляет — TSharedPtr<FNiagaraSystemViewModel> ViewModel = StackEntry.IsValid() ? StackEntry->GetSystemViewModelPtr() : nullptr;
469 Возвращает ViewModel.IsValid() ? ViewModel->StatEvaluationType : ENiagaraStatEvaluationType::Average
```

<a id="sym-402606"></a>

## SNiagaraStackRowPerfWidget::GetDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 472 · function

```
ENiagaraStatDisplayMode SNiagaraStackRowPerfWidget::GetDisplayMode() const
```

AST · строки 472–476

```
474 Объявляет — TSharedPtr<FNiagaraSystemViewModel> ViewModel = StackEntry.IsValid() ? StackEntry->GetSystemViewModelPtr() : nullptr;
475 Возвращает ViewModel.IsValid() ? ViewModel->StatDisplayMode : ENiagaraStatDisplayMode::Percent
```

<a id="sym-402607"></a>

## SNiagaraStackRowPerfWidget::IsInterpolatedSpawnEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 478 · function

```
bool SNiagaraStackRowPerfWidget::IsInterpolatedSpawnEnabled() const
```

AST · строки 478–486

```
480 Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitter().GetEmitterData();
481 Если (!EmitterData)
483   Возвращает false
485 Возвращает EmitterData->UsesInterpolatedSpawning()
```

<a id="sym-402608"></a>

## SNiagaraStackRowPerfWidget::IsGpuEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 488 · function

```
bool SNiagaraStackRowPerfWidget::IsGpuEmitter() const
```

AST · строки 488–492

```
490 Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitter().GetEmitterData();
491 Возвращает EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-402609"></a>

## SNiagaraStackRowPerfWidget::CalculateGroupOverallTime

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 494 · function

```
float SNiagaraStackRowPerfWidget::CalculateGroupOverallTime(FString StatScopeName) const
```

AST · строки 494–525

```
496 Ветка препроцессора — #if STATS
497   Если (!HasPerformanceData())
499     Возвращает 0
501   Если (IsParticleStack())
503     Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitter().GetEmitterData();
504     Если (!EmitterData)
506       Возвращает 0
508     Объявляет — TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraDetailed>(StatScopeName);
509     Если (IsGpuEmitter())
511       Возвращает EmitterData->GetStatData().GetRuntimeStat(StatId.GetName(), ENiagaraScriptUsage::ParticleGPUComputeScript, GetEvaluationType()) / 1000.0f
513     Возвращает FPlatformTime::ToMilliseconds(EmitterData->GetStatData().GetRuntimeStat(StatId.GetName(), GetUsage(), GetEvaluationType()))
515   Если (IsSystemStack() || IsEmitterStack())
517     Объявляет — UNiagaraSystem& System = StackEntry->GetSystemViewModel()->GetSystem();
518     Объявляет — TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraDetailed>(StatScopeName);
519     Возвращает FPlatformTime::ToMilliseconds(System.GetStatData().GetRuntimeStat(StatId.GetName(), GetUsage(), GetEvaluationType()))
521   Возвращает 0
522   Ветка препроцессора — #else
523     Возвращает 0
```

<a id="sym-402610"></a>

## SNiagaraStackRowPerfWidget::CalculateStackEntryTime

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.cpp, строка 527 · function

```
float SNiagaraStackRowPerfWidget::CalculateStackEntryTime() const
```

AST · строки 527–578

```
529 Ветка препроцессора — #if STATS
530   Если (!HasPerformanceData())
532     Возвращает 0
534   Если (IsGroupHeaderEntry())
536     Возвращает GroupOverallTime
539   Объявляет — UNiagaraStackModuleItem* ModuleItem = Cast<UNiagaraStackModuleItem>(StackEntry);
540   Объявляет — UNiagaraNodeFunctionCall& FunctionNode = ModuleItem->GetModuleNode();
541   Если (IsParticleStack())
543     Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitter().GetEmitterData();
544     Если (!EmitterData)
546       Возвращает 0
549     Объявляет — FString StatScopeName = FunctionNode.GetFunctionName() + "_Emitter";
550     Объявляет — TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraDetailed>(StatScopeName);
551     Объявляет — FString StatName = StatId.GetName().ToString();
552     Возвращает FPlatformTime::ToMilliseconds(EmitterData->GetStatData().GetRuntimeStat(StatId.GetName(), GetUsage(), GetEvaluationType()))
554   Если (IsEmitterStack())
556     Объявляет — UNiagaraEmitter* Emitter = GetEmitter().Emitter;
557     Если (!Emitter)
559       Возвращает 0
561     Объявляет — FString StatScopeName = FunctionNode.GetFunctionName() + "_" + Emitter->GetUniqueEmitterName();
562     Объявляет — TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraDetailed>(StatScopeName);
563     Объявляет — FString StatName = StatId.GetName().ToString();
564     Объявляет — UNiagaraSystem& System = StackEntry->GetSystemViewModel()->GetSystem();
565     Возвращает FPlatformTime::ToMilliseconds(System.GetStatData().GetRuntimeStat(StatId.GetName(), GetUsage(), GetEvaluationType()))
567   Если (IsSystemStack())
569     Объявляет — TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_NiagaraDetailed>(FunctionNode.GetFunctionName());
570     Объявляет — FString StatName = StatId.GetName().ToString();
571     Объявляет — UNiagaraSystem& System = StackEntry->GetSystemViewModel()->GetSystem();
572     Возвращает FPlatformTime::ToMilliseconds(System.GetStatData().GetRuntimeStat(StatId.GetName(), GetUsage(), GetEvaluationType()))
574   Возвращает 0
575   Ветка препроцессора — #else
576     Возвращает 0
```

<a id="sym-402611"></a>

## SNiagaraStackRowPerfWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 16 · function

```
SNiagaraStackRowPerfWidget::SLATE_BEGIN_ARGS(SNiagaraStackRowPerfWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-402612"></a>

## SNiagaraStackRowPerfWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 17 · prototype

```
SNiagaraStackRowPerfWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402613"></a>

## SNiagaraStackRowPerfWidget::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 21 · prototype

```
void SNiagaraStackRowPerfWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0403.md#sym-402582)

<a id="sym-402614"></a>

## SNiagaraStackRowPerfWidget::GetFullBarWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 24 · prototype

```
float SNiagaraStackRowPerfWidget::GetFullBarWidth() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402583)

<a id="sym-402615"></a>

## SNiagaraStackRowPerfWidget::GetPerfBarVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 25 · prototype

```
EVisibility SNiagaraStackRowPerfWidget::GetPerfBarVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402584)

<a id="sym-402616"></a>

## SNiagaraStackRowPerfWidget::GetVisualizationBrushWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 26 · prototype

```
FOptionalSize SNiagaraStackRowPerfWidget::GetVisualizationBrushWidth() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402585)

<a id="sym-402617"></a>

## SNiagaraStackRowPerfWidget::GetPlaceholderBrushWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 27 · prototype

```
FOptionalSize SNiagaraStackRowPerfWidget::GetPlaceholderBrushWidth() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402586)

<a id="sym-402618"></a>

## SNiagaraStackRowPerfWidget::GetVisualizationBrushColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 28 · prototype

```
FLinearColor SNiagaraStackRowPerfWidget::GetVisualizationBrushColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402587)

<a id="sym-402619"></a>

## SNiagaraStackRowPerfWidget::GetPlaceholderBrushColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 29 · prototype

```
FLinearColor SNiagaraStackRowPerfWidget::GetPlaceholderBrushColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402588)

<a id="sym-402620"></a>

## SNiagaraStackRowPerfWidget::HasPerformanceData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 30 · prototype

```
bool SNiagaraStackRowPerfWidget::HasPerformanceData() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402589)

<a id="sym-402621"></a>

## SNiagaraStackRowPerfWidget::IsSystemStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 31 · prototype

```
bool SNiagaraStackRowPerfWidget::IsSystemStack() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402590)

<a id="sym-402622"></a>

## SNiagaraStackRowPerfWidget::IsEmitterStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 32 · prototype

```
bool SNiagaraStackRowPerfWidget::IsEmitterStack() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402591)

<a id="sym-402623"></a>

## SNiagaraStackRowPerfWidget::IsParticleStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 33 · prototype

```
bool SNiagaraStackRowPerfWidget::IsParticleStack() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402592)

<a id="sym-402624"></a>

## SNiagaraStackRowPerfWidget::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 34 · prototype

```
EVisibility SNiagaraStackRowPerfWidget::IsVisible() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402593)

<a id="sym-402625"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 35 · prototype

```
FText SNiagaraStackRowPerfWidget::GetPerformanceDisplayText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402595)

<a id="sym-402626"></a>

## SNiagaraStackRowPerfWidget::GetEvalTypeDisplayText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 36 · prototype

```
FText SNiagaraStackRowPerfWidget::GetEvalTypeDisplayText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402596)

<a id="sym-402627"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 37 · prototype

```
FSlateColor SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402597)

<a id="sym-402628"></a>

## SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextFont

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 38 · prototype

```
FSlateFontInfo SNiagaraStackRowPerfWidget::GetPerformanceDisplayTextFont() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402598)

<a id="sym-402629"></a>

## SNiagaraStackRowPerfWidget::CreateTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 39 · prototype

```
FText SNiagaraStackRowPerfWidget::CreateTooltipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402599)

<a id="sym-402630"></a>

## SNiagaraStackRowPerfWidget::IsGroupHeaderEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 41 · prototype

```
bool SNiagaraStackRowPerfWidget::IsGroupHeaderEntry() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402600)

<a id="sym-402631"></a>

## SNiagaraStackRowPerfWidget::IsModuleEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 42 · prototype

```
bool SNiagaraStackRowPerfWidget::IsModuleEntry() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402601)

<a id="sym-402632"></a>

## SNiagaraStackRowPerfWidget::IsEntrySelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 43 · prototype

```
bool SNiagaraStackRowPerfWidget::IsEntrySelected() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402602)

<a id="sym-402633"></a>

## SNiagaraStackRowPerfWidget::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 44 · prototype

```
FVersionedNiagaraEmitter SNiagaraStackRowPerfWidget::GetEmitter() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402603)

<a id="sym-402634"></a>

## SNiagaraStackRowPerfWidget::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 45 · prototype

```
ENiagaraScriptUsage SNiagaraStackRowPerfWidget::GetUsage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402604)

<a id="sym-402635"></a>

## SNiagaraStackRowPerfWidget::GetEvaluationType

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 46 · prototype

```
ENiagaraStatEvaluationType SNiagaraStackRowPerfWidget::GetEvaluationType() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402605)

<a id="sym-402636"></a>

## SNiagaraStackRowPerfWidget::GetDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 47 · prototype

```
ENiagaraStatDisplayMode SNiagaraStackRowPerfWidget::GetDisplayMode() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402606)

<a id="sym-402637"></a>

## SNiagaraStackRowPerfWidget::IsInterpolatedSpawnEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 48 · prototype

```
bool SNiagaraStackRowPerfWidget::IsInterpolatedSpawnEnabled() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402607)

<a id="sym-402638"></a>

## SNiagaraStackRowPerfWidget::IsGpuEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 49 · prototype

```
bool SNiagaraStackRowPerfWidget::IsGpuEmitter() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402608)

<a id="sym-402639"></a>

## SNiagaraStackRowPerfWidget::IsFinalized

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 50 · prototype

```
bool SNiagaraStackRowPerfWidget::IsFinalized() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402594)

<a id="sym-402640"></a>

## SNiagaraStackRowPerfWidget::CalculateGroupOverallTime

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 52 · prototype

```
float SNiagaraStackRowPerfWidget::CalculateGroupOverallTime(FString StatScopeName) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402609)

<a id="sym-402641"></a>

## SNiagaraStackRowPerfWidget::CalculateStackEntryTime

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackRowPerfWidget.h, строка 53 · prototype

```
float SNiagaraStackRowPerfWidget::CalculateStackEntryTime() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402610)

<a id="sym-402642"></a>

## SNiagaraStackHierarchySection::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 15 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNiagaraStackHierarchySection::Construct(const FArguments & InArgs,const UHierarchySection * InSection)
```

AST · строки 15–32

```
17 Записывает в Section значение InSection
19 Операция — ChildSlot [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(InArgs._OnCheckStateChanged) .IsChecked(InArgs._IsChecked) .ToolTipText(this, &SNiagaraStackHierarchySection::GetTooltipText) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(this, &SNiagaraStackHierarchySection::GetSectionNameAsText) ] ]
```

<a id="sym-402643"></a>

## SNiagaraStackHierarchySection::GetSectionNameAsText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 34 · function

```
FText SNiagaraStackHierarchySection::GetSectionNameAsText() const
```

AST · строки 34–37

```
36 Возвращает Section.IsValid() ? Section->GetSectionNameAsText() : LOCTEXT("AllSection", "All")
```

<a id="sym-402644"></a>

## SNiagaraStackHierarchySection::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 39 · function

```
FText SNiagaraStackHierarchySection::GetTooltipText() const
```

AST · строки 39–42

```
41 Возвращает Section.IsValid() ? Section->GetTooltip() : FText::GetEmpty()
```

<a id="sym-402645"></a>

## SNiagaraStackScriptHierarchyRoot::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 44 · function

```
void SNiagaraStackScriptHierarchyRoot::Construct(const FArguments & InArgs,UNiagaraStackScriptHierarchyRoot * InModuleHierarchyRoot)
```

AST · строки 44–75

```
46 Записывает в ModuleHierarchyRoot значение InModuleHierarchyRoot
48 Вызывает ModuleHierarchyRoot->OnStructureChanged().AddSP(this, &SNiagaraStackScriptHierarchyRoot::HierarchyStructureChanged)
50 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemText") .ToolTipText_UObject(InModuleHierarchyRoot, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(InModuleHierarchyRoot, &UNiagaraStackEntry::GetDisplayName) .IsEnabled_UObject(InModuleHierarchyRoot, &UNiagaraStackEntry::GetOwnerIsEnabled) .Visibility(this, &SNiagaraStackScriptHierarchyRoot::GetLabelVisibility) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4, 2) [ SAssignNew(SectionSelectorBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4, 4)) ] ]
74 Вызывает ConstructSectionButtons()
```

<a id="sym-402646"></a>

## SNiagaraStackScriptHierarchyRoot::GetLabelVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 77 · function

```
EVisibility SNiagaraStackScriptHierarchyRoot::GetLabelVisibility() const
```

AST · строки 77–80

```
79 Возвращает ModuleHierarchyRoot->GetShouldDisplayLabel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402647"></a>

## SNiagaraStackScriptHierarchyRoot::IsSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 82 · function

```
ECheckBoxState SNiagaraStackScriptHierarchyRoot::IsSectionChecked(const UHierarchySection * NiagaraHierarchySection) const
```

AST · строки 82–85

```
84 Возвращает ModuleHierarchyRoot->GetActiveHierarchySection() == NiagaraHierarchySection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402648"></a>

## SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 87 · function

```
void SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged(ECheckBoxState CheckBoxState,const UHierarchySection * NiagaraHierarchySection)
```

AST · строки 87–93

```
89 Если (CheckBoxState == ECheckBoxState::Checked)
91   Вызывает ModuleHierarchyRoot->SetActiveHierarchySection(NiagaraHierarchySection)
```

<a id="sym-402649"></a>

## SNiagaraStackScriptHierarchyRoot::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 95 · function

```
void SNiagaraStackScriptHierarchyRoot::ConstructSectionButtons()
```

AST · строки 95–114

```
97 Вызывает SectionSelectorBox->ClearChildren()
98 Перебор — for (const UHierarchySection* Section : ModuleHierarchyRoot->GerHierarchySectionData())
100   Операция — SectionSelectorBox->AddSlot() [ SNew(SNiagaraStackHierarchySection, Section) .IsChecked(this, &SNiagaraStackScriptHierarchyRoot::IsSectionChecked, Section) .OnCheckStateChanged(this, &SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged, Section) ]
108 Операция — SectionSelectorBox->AddSlot() [ SNew(SNiagaraStackHierarchySection, nullptr) .OnCheckStateChanged(this, &SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged, (const UHierarchySection*) nullptr) .IsChecked(this, &SNiagaraStackScriptHierarchyRoot::IsSectionChecked, (const UHierarchySection*) nullptr) ]
```

<a id="sym-402650"></a>

## SNiagaraStackScriptHierarchyRoot::HierarchyStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.cpp, строка 116 · function

```
void SNiagaraStackScriptHierarchyRoot::HierarchyStructureChanged(ENiagaraStructureChangedFlags StructureChangedFlags)
```

Передаёт управление ConstructSectionButtons без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает ConstructSectionButtons()
```

<a id="sym-402651"></a>

## SNiagaraStackHierarchySection::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 15 · function

```
SNiagaraStackHierarchySection::SLATE_BEGIN_ARGS(SNiagaraStackHierarchySection)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-402652"></a>

## SNiagaraStackHierarchySection::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 16 · prototype

```
SNiagaraStackHierarchySection::SLATE_EVENT(FOnCheckStateChanged,OnCheckStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-402653"></a>

## SNiagaraStackHierarchySection::GetSectionNameAsText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 23 · prototype

```
FText SNiagaraStackHierarchySection::GetSectionNameAsText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402643)

<a id="sym-402654"></a>

## SNiagaraStackHierarchySection::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 24 · prototype

```
FText SNiagaraStackHierarchySection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402644)

<a id="sym-402655"></a>

## SNiagaraStackScriptHierarchyRoot::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 32 · function

```
SNiagaraStackScriptHierarchyRoot::SLATE_BEGIN_ARGS(SNiagaraStackScriptHierarchyRoot)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-402656"></a>

## SNiagaraStackScriptHierarchyRoot::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 33 · prototype

```
SNiagaraStackScriptHierarchyRoot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402657"></a>

## SNiagaraStackScriptHierarchyRoot::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 35 · prototype

```
void SNiagaraStackScriptHierarchyRoot::Construct(const FArguments & InArgs,UNiagaraStackScriptHierarchyRoot * InModuleHierarchyRoot)
```

[Разбор связанной реализации](symbols-0403.md#sym-402645)

<a id="sym-402658"></a>

## SNiagaraStackScriptHierarchyRoot::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 38 · prototype

```
void SNiagaraStackScriptHierarchyRoot::ConstructSectionButtons()
```

[Разбор связанной реализации](symbols-0403.md#sym-402649)

<a id="sym-402659"></a>

## SNiagaraStackScriptHierarchyRoot::GetLabelVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 40 · prototype

```
EVisibility SNiagaraStackScriptHierarchyRoot::GetLabelVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402646)

<a id="sym-402660"></a>

## SNiagaraStackScriptHierarchyRoot::IsSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 42 · prototype

```
ECheckBoxState SNiagaraStackScriptHierarchyRoot::IsSectionChecked(const UHierarchySection * NiagaraHierarchySection) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402647)

<a id="sym-402661"></a>

## SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 43 · prototype

```
void SNiagaraStackScriptHierarchyRoot::OnCheckStateChanged(ECheckBoxState CheckBoxState,const UHierarchySection * NiagaraHierarchySection)
```

[Разбор связанной реализации](symbols-0403.md#sym-402648)

<a id="sym-402662"></a>

## SNiagaraStackScriptHierarchyRoot::HierarchyStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackScriptHierarchyRoot.h, строка 45 · prototype

```
void SNiagaraStackScriptHierarchyRoot::HierarchyStructureChanged(ENiagaraStructureChangedFlags StructureChangedFlags)
```

[Разбор связанной реализации](symbols-0403.md#sym-402650)

<a id="sym-402663"></a>

## SNiagaraStackTableRow::~SNiagaraStackTableRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 42 · function

```
SNiagaraStackTableRow::~SNiagaraStackTableRow()
```

AST · строки 42–48

```
44 Если (StackEntry && StackEntry->IsFinalized() == false)
46   Вызывает StackEntry->OnPulseRequested().Unbind()
```

<a id="sym-402664"></a>

## SNiagaraStackTableRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 50 · function

```
void SNiagaraStackTableRow::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel,UNiagaraStackEntry * InStackEntry,TSharedRef<FNiagaraStackCommandContext> InStackCommandContext,const TSharedRef<STreeView<UNiagaraStackEntry * >> & InOwnerTree)
```

AST · строки 50–88

```
52 Записывает в DefaultContentPadding значение InArgs._ContentPadding
53 Записывает в bIsCategoryIconHighlighted значение InArgs._IsCategoryIconHighlighted
54 Записывает в bShowExecutionCategoryIcon значение InArgs._ShowExecutionCategoryIcon
55 Записывает в NameColumnWidth значение InArgs._NameColumnWidth
56 Записывает в ValueColumnWidth значение InArgs._ValueColumnWidth
57 Записывает в NameColumnWidthChanged значение InArgs._OnNameColumnWidthChanged
58 Записывает в ValueColumnWidthChanged значение InArgs._OnValueColumnWidthChanged
59 Записывает в IssueIconVisibility значение InArgs._IssueIconVisibility
60 Записывает в StackViewModel значение InStackViewModel
61 Записывает в StackEntry значение InStackEntry
62 Записывает в StackCommandContext значение InStackCommandContext
63 Записывает в OwnerTree значение InOwnerTree
65 Вызывает Reset()
67 Записывает в ExpandedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Expanded")
68 Записывает в CollapsedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Collapsed")
70 Вызывает PulseAnimation.AddCurve(0.f, 0.5f, ECurveEaseFunction::CubicInOut)
72 Вызывает InStackEntry->OnPulseRequested().BindSP(this, &SNiagaraStackTableRow::Pulse)
74 Записывает в IndicatorColor значение InArgs._IndicatorColor
76 Записывает в ExecutionCategoryToolTipText значение (InStackEntry->GetExecutionSubcategoryName() != NAME_None) ? FText::Format(LOCTEXT("ExecutionCategoryToolTipFormat", "{0} - {1}"), FText::FromName(InStackEntry->GetExecutionCategoryName()), FText::FromName(InStackEntry->GetExecutionSubcategoryName())) : FText::FromName(InStackEntry->GetExecutionCategoryName())
80 Вызывает ConstructInternal( STableRow<UNiagaraStackEntry*>::FArguments() .Style(InArgs._Style) .OnDragDetected(InArgs._OnDragDetected) .OnDragLeave(InArgs._OnDragLeave) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) , OwnerTree.ToSharedRef())
```

<a id="sym-402665"></a>

## SNiagaraStackTableRow::Reset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 90 · function

```
void SNiagaraStackTableRow::Reset()
```

AST · строки 90–103

```
92 Операция — ChildSlot[SNullWidget::NullWidget]
93 Записывает в ContentPadding значение DefaultContentPadding
94 Вызывает NameMinWidth.Reset()
95 Вызывает NameMaxWidth.Reset()
96 Записывает в NameVerticalAlignment значение VAlign_Center
97 Записывает в NameHorizontalAlignment значение HAlign_Fill
98 Вызывает ValueMinWidth.Reset()
99 Вызывает ValueMaxWidth.Reset()
100 Записывает в ValueVerticalAlignment значение VAlign_Center
101 Записывает в ValueHorizontalAlignment значение HAlign_Fill
102 Вызывает OnFillRowContextMenuHanders.Empty()
```

<a id="sym-402666"></a>

## SNiagaraStackTableRow::SetOverrideNameWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 105 · function

```
void SNiagaraStackTableRow::SetOverrideNameWidth(TOptional<float> InMinWidth,TOptional<float> InMaxWidth)
```

AST · строки 105–109

```
107 Записывает в NameMinWidth значение InMinWidth
108 Записывает в NameMaxWidth значение InMaxWidth
```

<a id="sym-402667"></a>

## SNiagaraStackTableRow::SetOverrideNameAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 111 · function

```
void SNiagaraStackTableRow::SetOverrideNameAlignment(EHorizontalAlignment InHAlign,EVerticalAlignment InVAlign)
```

AST · строки 111–115

```
113 Записывает в NameHorizontalAlignment значение InHAlign
114 Записывает в NameVerticalAlignment значение InVAlign
```

<a id="sym-402668"></a>

## SNiagaraStackTableRow::SetOverrideValueWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 117 · function

```
void SNiagaraStackTableRow::SetOverrideValueWidth(TOptional<float> InMinWidth,TOptional<float> InMaxWidth)
```

AST · строки 117–121

```
119 Записывает в ValueMinWidth значение InMinWidth
120 Записывает в ValueMaxWidth значение InMaxWidth
```

<a id="sym-402669"></a>

## SNiagaraStackTableRow::SetOverrideValueAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 123 · function

```
void SNiagaraStackTableRow::SetOverrideValueAlignment(EHorizontalAlignment InHAlign,EVerticalAlignment InVAlign)
```

AST · строки 123–127

```
125 Записывает в ValueHorizontalAlignment значение InHAlign
126 Записывает в ValueVerticalAlignment значение InVAlign
```

<a id="sym-402670"></a>

## SNiagaraStackTableRow::GetContentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 129 · function

```
FMargin SNiagaraStackTableRow::GetContentPadding() const
```

AST · строки 129–132

```
131 Возвращает ContentPadding
```

<a id="sym-402671"></a>

## SNiagaraStackTableRow::SetContentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 134 · function

```
void SNiagaraStackTableRow::SetContentPadding(FMargin InContentPadding)
```

Выполняет присваивание ContentPadding из InContentPadding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в ContentPadding значение InContentPadding
```

<a id="sym-402672"></a>

## SNiagaraStackTableRow::SetNameAndValueContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 139 · function

```
void SNiagaraStackTableRow::SetNameAndValueContent(TSharedRef<SWidget> InNameWidget,TSharedPtr<SWidget> InValueWidget)
```

AST · строки 139–360

```
141 Объявляет — FSlateColor IconColor = FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(StackEntry->GetExecutionCategoryName()));
142 Если (bIsCategoryIconHighlighted)
144   Записывает в IconColor значение FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(StackEntry->GetExecutionCategoryName()))
147 Объявляет — FName IconName = FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(StackEntry->GetExecutionSubcategoryName(), bIsCategoryIconHighlighted);
148 Объявляет — const FSlateBrush* IconBrush = nullptr;
150 Если (IconName != NAME_None)
152   Записывает в IconBrush значение FNiagaraEditorWidgetsStyle::Get().GetBrush(IconName)
155 Объявляет — TSharedRef<SHorizontalBox> NameContent = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Indent + SHorizontalBox::Slot() .AutoWidth() .Padding(0) [ SNew(SNiagaraStackIndent, StackEntry, ENiagaraStackIndentMode::Name) ] // Expand button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .ButtonStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.SimpleButton") .Visibility(this, &SNiagaraStackTableRow::GetExpanderVisibility) .OnClicked(this, &SNiagaraStackTableRow::ExpandButtonClicked) .ContentPadding(FMargin(1, 2, 1, 2)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SNiagaraStackTableRow::GetExpandButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Execution sub-category icon + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1, 1, 2, 1)) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SBox) .WidthOverride(FNiagaraEditorWidgetsStyle::Get().GetFloat("NiagaraEditor.Stack.IconHighlightedSize")) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .ToolTipText(ExecutionCategoryToolTipText) .Visibility(this, &SNiagaraStackTableRow::GetExecutionCategoryIconVisibility) .IsEnabled_UObject(StackEntry, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) [ SNew(SImage) .Visibility(this, &SNiagaraStackTableRow::GetExecutionCategoryIconVisibility) .Image(IconBrush ? IconBrush : FCoreStyle::Get().GetDefaultBrush()) .ColorAndOpacity(IconColor) ] ] // Name content + SHorizontalBox::Slot() .HAlign(NameHorizontalAlignment) .VAlign(NameVerticalAlignment) .Padding(FMargin(0, ContentPadding.Top, 0, ContentPadding.Bottom)) [ InNameWidget ];
212 Объявляет — TSharedPtr<SWidget> ChildContent;
213 Если (InValueWidget.IsValid())
215   Записывает в ChildContent значение SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(NameColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraStackTableRow::OnNameColumnWidthChanged)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBox) .Padding(FMargin(ContentPadding.Left, 0, 5, 0)) .MinDesiredWidth(NameMinWidth.IsSet() ? NameMinWidth.GetValue() : FOptionalSize()) .MaxDesiredWidth(NameMaxWidth.IsSet() ? NameMaxWidth.GetValue() : FOptionalSize()) [ NameContent ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SNiagaraStackInlineNote, StackEntry) .Visibility(this, &SNiagaraStackTableRow::GetInlineNoteVisibility) ] ] // Value + SSplitter::Slot() .Value(ValueColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraStackTableRow::OnValueColumnWidthChanged)) [ SNew(SBox) .Padding(FMargin(4, ContentPadding.Top, ContentPadding.Right, ContentPadding.Bottom)) .HAlign(ValueHorizontalAlignment) .VAlign(ValueVerticalAlignment) .MinDesiredWidth(ValueMinWidth.IsSet() ? ValueMinWidth.GetValue() : FOptionalSize()) .MaxDesiredWidth(ValueMaxWidth.IsSet() ? ValueMaxWidth.GetValue() : FOptionalSize()) [ InValueWidget.ToSharedRef() ] ]
262 Иначе
264   Записывает в ChildContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBox) .Padding(FMargin(ContentPadding.Left, 0, ContentPadding.Right, 0)) .MinDesiredWidth(NameMinWidth.IsSet() ? NameMinWidth.GetValue() : FOptionalSize()) .MaxDesiredWidth(NameMaxWidth.IsSet() ? NameMaxWidth.GetValue() : FOptionalSize()) [ NameContent ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SNiagaraStackInlineNote, StackEntry) .Visibility(this, &SNiagaraStackTableRow::GetInlineNoteVisibility) ]
286 Объявляет — FName AccentColorName = FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(StackEntry->GetExecutionCategoryName());
287 Объявляет — TOptional<FSlateColor> AccentColor = (AccentColorName != NAME_None) ? FNiagaraEditorWidgetsStyle::Get().GetColor(AccentColorName) : FStyleColors::Transparent;
289 Объявляет — TSharedRef<SOverlay> RowOverlay = SNew(SOverlay) .Visibility(this, &SNiagaraStackTableRow::GetRowVisibility) + SOverlay::Slot() [ // Row content SNew(SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("Niagara.TableViewRowBorder")) .ToolTipText_UObject(StackEntry, &UNiagaraStackEntry::GetTooltipText) .Padding(FMargin(5, 0, 0, 1)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f) [ ChildContent.ToSharedRef() ] // Issue Icon + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0) [ SNew(SNiagaraStackIssueIcon, StackViewModel, StackEntry) .Visibility(IssueIconVisibility) ] ] ];
316 Если (AccentColor.IsSet())
318   Операция — RowOverlay->AddSlot() .HAlign(HAlign_Left) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(AccentColor.GetValue()) .Padding(0) [ SNew(SBox) .WidthOverride(4) ] ]
332 Если (IndicatorColor.IsSet())
334   Операция — RowOverlay->AddSlot() .HAlign(HAlign_Right) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(IndicatorColor.GetValue()) .Padding(0) [ SNew(SBox) .WidthOverride(2) ] ]
349 Операция — RowOverlay->AddSlot() [ SNew(SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.SearchResult")) .Visibility(this, &SNiagaraStackTableRow::GetSearchResultBorderVisibility) ]
356 Операция — ChildSlot [ RowOverlay ]
```

<a id="sym-402673"></a>

## SNiagaraStackTableRow::AddFillRowContextMenuHandler

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 362 · function

```
void SNiagaraStackTableRow::AddFillRowContextMenuHandler(FOnFillRowContextMenu FillRowContextMenuHandler)
```

Передаёт управление OnFillRowContextMenuHanders.Add с аргументами FillRowContextMenuHandler. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает OnFillRowContextMenuHanders.Add(FillRowContextMenuHandler)
```

<a id="sym-402674"></a>

## SNiagaraStackTableRow::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 367 · function

```
FReply SNiagaraStackTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 367–379

```
369 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
371   Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(StackEntry))
373     Вызывает RendererItem->OpenSourceCodeLocation()
374     Возвращает FReply::Handled()
378 Возвращает FReply::Unhandled()
```

<a id="sym-402675"></a>

## SNiagaraStackTableRow::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 381 · function

```
FReply SNiagaraStackTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 381–499

```
383 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
385   Объявляет — TSharedPtr<ITypedTableView<UNiagaraStackEntry*>> OwnerTable = OwnerTablePtr.Pin();
386   Если (OwnerTable.IsValid())
388     Если (OwnerTable->GetSelectedItems().Contains(StackEntry) == false)
390       Вызывает OwnerTable->Private_ClearSelection()
391       Вызывает OwnerTable->Private_SetItemSelection(StackEntry, true, true)
392       Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
396   Объявляет — FMenuBuilder MenuBuilder(true, StackCommandContext->GetCommands());
397   Перебор — for (FOnFillRowContextMenu& OnFillRowContextMenuHandler : OnFillRowContextMenuHanders)
399     Вызывает OnFillRowContextMenuHandler.ExecuteIfBound(MenuBuilder)
402   Вызывает FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions(MenuBuilder, *StackEntry)
403   Вызывает StackCommandContext->AddEditMenuItems(MenuBuilder)
405   Объявляет — TArray<UNiagaraStackEntry*> EntriesToProcess;
406   Объявляет — TArray<UNiagaraStackEntry*> NavigationEntries;
407   Вызывает StackViewModel->GetPathForEntry(StackEntry, EntriesToProcess)
408   Перебор — for (UNiagaraStackEntry* Parent : EntriesToProcess)
410     Объявляет — UNiagaraStackItemGroup* GroupParent = Cast<UNiagaraStackItemGroup>(Parent);
411     Объявляет — UNiagaraStackItem* ItemParent = Cast<UNiagaraStackItem>(Parent);
412     Если (GroupParent != nullptr || ItemParent != nullptr)
414       Вызывает MenuBuilder.BeginSection("StackRowNavigation", LOCTEXT("NavigationMenuSection", "Navigation"))
416       Если (GroupParent != nullptr)
418         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TopOfSection", "Top of Section"), FText::Format(LOCTEXT("NavigateToFormatted", "Navigate to {0}"), Parent->GetDisplayName()), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::NavigateTo, Parent)))
424       Если (ItemParent != nullptr)
426         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TopOfModule", "Top of Module"), FText::Format(LOCTEXT("NavigateToFormatted", "Navigate to {0}"), Parent->GetDisplayName()), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::NavigateTo, Parent)))
433       Вызывает MenuBuilder.EndSection()
437   Вызывает MenuBuilder.BeginSection("StackActions", LOCTEXT("StackActions", "Stack Actions"))
438   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExpandAllItems", "Expand All"), LOCTEXT("ExpandAllItemsToolTip", "Expand all items under this header."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::ExpandChildren)))
443   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseAllItems", "Collapse All"), LOCTEXT("CollapseAllItemsToolTip", "Collapse all items under this header."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::CollapseChildren)))
449   Вызывает MenuBuilder.EndSection()
451   Вызывает FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions(MenuBuilder, *StackEntry)
453   Если (StackEntry->GetEmitterViewModel().IsValid() && StackEntry->GetEmitterViewModel())
455     Если (StackEntry->SupportsSummaryView())
457       Объявляет — FHierarchyElementIdentity Identity = StackEntry->DetermineSummaryIdentity();
458       Если (Identity.IsValid())
460         Объявляет — FUIAction ShowHideSummaryViewAction( FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::ToggleShowInSummaryView), FCanExecuteAction::CreateSP(this, &SNiagaraStackTableRow::CanToggleShowInSummary), FIsActionChecked::CreateSP(this, &SNiagaraStackTableRow::IsStackEntryInSummary));
465         Вызывает MenuBuilder.BeginSection("SummaryViewActions", LOCTEXT("SummaryViewActions", "Emitter Summary"))
466         Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>::CreateLambda([this] { bool bIsInSummaryView = StackEntry->IsInSummaryView(); FText BaseText = LOCTEXT("SummaryViewShow", "{0} Emitter Summary"); return FText::FormatOrdered(BaseText, bIsInSummaryView ? LOCTEXT("HideSummaryItem", "Remove from") : LOCTEXT("AddSummaryItem", "Add to")); }), TAttribute<FText>::CreateSP(this, &SNiagaraStackTableRow::GetToggleShowSummaryActionTooltip), FSlateIcon(), ShowHideSummaryViewAction, NAME_None, EUserInterfaceActionType::ToggleButton)
478         Объявляет — FUIAction ShowInSummaryViewAction( FExecuteAction::CreateSP(this, &SNiagaraStackTableRow::NavigateToSummaryView), FCanExecuteAction::CreateSP(this, &SNiagaraStackTableRow::IsStackEntryInSummary));
482         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInSummaryEditorLabel", "Show in Summary Editor"), LOCTEXT("ShowInSummaryEditorTooltip", "Summon the Summary Editor and navigate to the selected item"), FSlateIcon(), ShowInSummaryViewAction, NAME_None, EUserInterfaceActionType::Button)
488         Вызывает MenuBuilder.EndSection()
493   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
494   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
495   Возвращает FReply::Handled()
498 Возвращает STableRow<UNiagaraStackEntry*>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-402676"></a>

## SNiagaraStackTableRow::OnMouseButtonUp::__anond24d57010102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 468 · function

```
SNiagaraStackTableRow::OnMouseButtonUp::__anond24d57010102
```

Лямбда AST · строки 468–472

```
467 Захват лямбды — [this]
469 Объявляет — bool bIsInSummaryView = StackEntry->IsInSummaryView();
470 Объявляет — FText BaseText = LOCTEXT("SummaryViewShow", "{0} Emitter Summary");
471 Возвращает FText::FormatOrdered(BaseText, bIsInSummaryView ? LOCTEXT("HideSummaryItem", "Remove from") : LOCTEXT("AddSummaryItem", "Add to"))
```

<a id="sym-402677"></a>

## SNiagaraStackTableRow::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 501 · function

```
int32 SNiagaraStackTableRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 501–533

```
503 Записывает в LayerId значение PaintSelection(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
504 Объявляет — const FSlateBrush* BrushResource = GetBorderImage();
506 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
508 Если ( BrushResource && BrushResource->DrawAs != ESlateBrushDrawType::NoDrawType )
510   Объявляет — FLinearColor PulseAlpha = FLinearColor(1.f, 1.f, 1.f, 1.f);
511   Если (PulseAnimation.IsPlaying())
513     Объявляет — float Lerp = PulseAnimation.GetLerp();
514     Записывает в PulseAlpha значение FMath::Lerp(FAppStyle::Get().GetSlateColor("Colors.Hover2").GetSpecifiedColor(), PulseAlpha, Lerp)
517   Объявляет — const bool bShowDisabledEffect = GetShowDisabledEffect();
518   Объявляет — const ESlateDrawEffect DrawEffects = (bShowDisabledEffect && !bEnabled) ? ESlateDrawEffect::DisabledEffect : ESlateDrawEffect::None;
519   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BrushResource, DrawEffects, BrushResource->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() * GetBorderBackgroundColor().GetColor(InWidgetStyle) * PulseAlpha )
529 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled )
530 Записывает в LayerId значение PaintDropIndicator(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
532 Возвращает LayerId
```

<a id="sym-402678"></a>

## SNiagaraStackTableRow::Pulse

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 535 · function

```
void SNiagaraStackTableRow::Pulse()
```

AST · строки 535–538

```
537 Вызывает PulseAnimation.Play(AsShared())
```

<a id="sym-402679"></a>

## SetExpansionStateRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 540 · function

```
void SetExpansionStateRecursive(UNiagaraStackEntry * StackEntry,bool bIsExpanded)
```

AST · строки 540–553

```
542 Если (StackEntry->GetCanExpand())
544   Вызывает StackEntry->SetIsExpanded(bIsExpanded)
547 Объявляет — TArray<UNiagaraStackEntry*> Children;
548 Вызывает StackEntry->GetUnfilteredChildren(Children)
549 Перебор — for (UNiagaraStackEntry* Child : Children)
551   Вызывает SetExpansionStateRecursive(Child, bIsExpanded)
```

<a id="sym-402680"></a>

## SNiagaraStackTableRow::CollapseChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 555 · function

```
void SNiagaraStackTableRow::CollapseChildren()
```

AST · строки 555–559

```
557 Объявляет — bool bIsExpanded = false;
558 Вызывает SetExpansionStateRecursive(StackEntry, bIsExpanded)
```

<a id="sym-402681"></a>

## SNiagaraStackTableRow::ExpandChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 561 · function

```
void SNiagaraStackTableRow::ExpandChildren()
```

AST · строки 561–565

```
563 Объявляет — bool bIsExpanded = true;
564 Вызывает SetExpansionStateRecursive(StackEntry, bIsExpanded)
```

<a id="sym-402682"></a>

## SNiagaraStackTableRow::GetRowVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 567 · function

```
EVisibility SNiagaraStackTableRow::GetRowVisibility() const
```

AST · строки 567–572

```
569 Возвращает StackEntry->GetShouldShowInStack() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402683"></a>

## SNiagaraStackTableRow::GetExecutionCategoryIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 574 · function

```
EVisibility SNiagaraStackTableRow::GetExecutionCategoryIconVisibility() const
```

AST · строки 574–579

```
576 Возвращает bShowExecutionCategoryIcon && (StackEntry->GetExecutionSubcategoryName() != NAME_None) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402684"></a>

## SNiagaraStackTableRow::GetExpanderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 581 · function

```
EVisibility SNiagaraStackTableRow::GetExpanderVisibility() const
```

AST · строки 581–595

```
583 Если (StackEntry->GetCanExpand())
585   Объявляет — TArray<UNiagaraStackEntry*> Children;
586   Вызывает StackEntry->GetFilteredChildren(Children)
587   Возвращает Children.Num() > 0 ? EVisibility::Visible : EVisibility::Hidden
591 Иначе
593   Возвращает StackEntry->KeepExpanderIndentation() ? EVisibility::Hidden : EVisibility::Collapsed
```

<a id="sym-402685"></a>

## SNiagaraStackTableRow::GetInlineNoteVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 597 · function

```
EVisibility SNiagaraStackTableRow::GetInlineNoteVisibility() const
```

AST · строки 597–605

```
599 Если (StackEntry->GetStackNote() == nullptr || StackEntry->GetStackNote()->GetShouldShowInStack())
601   Возвращает EVisibility::Collapsed
604 Возвращает StackEntry->GetStackNote()->GetTargetStackNoteData().GetValue().bInlineNote == true ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402686"></a>

## SNiagaraStackTableRow::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 607 · function

```
FReply SNiagaraStackTableRow::ExpandButtonClicked()
```

AST · строки 607–621

```
609 Объявляет — const bool bWillBeExpanded = !StackEntry->GetIsExpanded();
611 Объявляет — const FModifierKeysState ModKeyState = FSlateApplication::Get().GetModifierKeys();
612 Если (ModKeyState.IsShiftDown())
614   Вызывает StackEntry->SetIsExpanded_Recursive(bWillBeExpanded)
616 Иначе
618   Вызывает StackEntry->SetIsExpanded(bWillBeExpanded)
620 Возвращает FReply::Handled()
```

<a id="sym-402687"></a>

## SNiagaraStackTableRow::GetExpandButtonImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 623 · function

```
const FSlateBrush * SNiagaraStackTableRow::GetExpandButtonImage() const
```

AST · строки 623–626

```
625 Возвращает StackEntry->GetIsExpanded() ? ExpandedImage : CollapsedImage
```

<a id="sym-402688"></a>

## SNiagaraStackTableRow::OnNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 628 · function

```
void SNiagaraStackTableRow::OnNameColumnWidthChanged(float Width)
```

Передаёт управление NameColumnWidthChanged.ExecuteIfBound с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает NameColumnWidthChanged.ExecuteIfBound(Width)
```

<a id="sym-402689"></a>

## SNiagaraStackTableRow::OnValueColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 633 · function

```
void SNiagaraStackTableRow::OnValueColumnWidthChanged(float Width)
```

Передаёт управление ValueColumnWidthChanged.ExecuteIfBound с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает ValueColumnWidthChanged.ExecuteIfBound(Width)
```

<a id="sym-402690"></a>

## SNiagaraStackTableRow::GetSearchResultBorderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 638 · function

```
EVisibility SNiagaraStackTableRow::GetSearchResultBorderVisibility() const
```

AST · строки 638–641

```
640 Возвращает StackViewModel->GetCurrentFocusedEntry() == StackEntry ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-402691"></a>

## SNiagaraStackTableRow::GetInnerBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 643 · function

```
FSlateColor SNiagaraStackTableRow::GetInnerBackgroundColor() const
```

AST · строки 643–653

```
645 Объявляет — FSlateColor Color(FLinearColor(0.f, 0.f, 0.f, 1.f));
646 Если (PulseAnimation.IsPlaying())
648   Объявляет — float Lerp = PulseAnimation.GetLerp();
649   Возвращает FMath::Lerp(FAppStyle::Get().GetSlateColor("Colors.Hover2").GetSpecifiedColor(), Color.GetSpecifiedColor(), Lerp)
652 Возвращает Color
```

<a id="sym-402692"></a>

## SNiagaraStackTableRow::NavigateTo

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 655 · function

```
void SNiagaraStackTableRow::NavigateTo(UNiagaraStackEntry * Item)
```

Передаёт управление OwnerTree->RequestNavigateToItem с аргументами Item, 0. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает OwnerTree->RequestNavigateToItem(Item, 0)
```

<a id="sym-402693"></a>

## SNiagaraStackTableRow::ToggleShowInSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 660 · function

```
void SNiagaraStackTableRow::ToggleShowInSummaryView() const
```

AST · строки 660–681

```
662 Если (StackEntry->GetEmitterViewModel().IsValid())
664   Объявляет — FHierarchyElementIdentity Identity = StackEntry->DetermineSummaryIdentity();
665   Если (Identity.IsValid())
667     Объявляет — bool bItemExistsInHierarchy = StackEntry->GetEmitterViewModel()->GetSummaryHierarchyViewModel()->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, true) != nullptr;
668     Если (bItemExistsInHierarchy)
670       Вызывает StackEntry->GetEmitterViewModel()->GetSummaryHierarchyViewModel()->DeleteElementWithIdentity(Identity)
672     Иначе
674       Объявляет — UClass* HierarchyClass = DetermineHierarchyClassForSummaryView();
675       Вызывает check(HierarchyClass)
676       Объявляет — UHierarchyElement* Element = StackEntry->GetEmitterViewModel()->GetSummaryHierarchyViewModel()->GetHierarchyRoot()->AddChild<UHierarchyElement>(HierarchyClass);
677       Вызывает Element->SetIdentity(Identity)
```

<a id="sym-402694"></a>

## SNiagaraStackTableRow::IsStackEntryInSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 683 · function

```
bool SNiagaraStackTableRow::IsStackEntryInSummary() const
```

Возвращает результат StackEntry->IsInSummaryView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает StackEntry->IsInSummaryView()
```

<a id="sym-402695"></a>

## SNiagaraStackTableRow::CanToggleShowInSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 688 · function

```
bool SNiagaraStackTableRow::CanToggleShowInSummary() const
```

AST · строки 688–691

```
690 Возвращает StackEntry->IsAnyParentInSummaryView() == false && StackEntry->IsAnyChildInSummaryView() == false && StackEntry->ExistsInParentEmitterSummary() == false
```

<a id="sym-402696"></a>

## SNiagaraStackTableRow::GetToggleShowSummaryActionTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 693 · function

```
FText SNiagaraStackTableRow::GetToggleShowSummaryActionTooltip() const
```

AST · строки 693–730

```
695 Если (CanToggleShowInSummary())
697   Возвращает LOCTEXT("CanToggleSummaryStatus", "You can add or remove this item to or from summary view.\nTo view the emitter summary, please collapse the emitter node.")
700 Объявляет — FString ResultMessage;
701 Объявляет — FText CantToggleMessage = LOCTEXT("CantToggleSummaryViewBaseMessage", "You can not add or remove this item due to:\n");
702 Объявляет — FHierarchyElementIdentity Identity = StackEntry->DetermineSummaryIdentity();
704 Объявляет — bool bExistsInParentEmitter = StackEntry->ExistsInParentEmitterSummary();
705 Объявляет — bool bIsAnyParentInSummaryView = StackEntry->IsAnyParentInSummaryView();
706 Объявляет — bool bIsAnyChildInSummaryView = StackEntry->IsAnyChildInSummaryView(true);
708 Объявляет — FText StackEntryAddedInParentEmitter = LOCTEXT("CantToggleSummaryDueToAddedInParentEmitter", "This item was added in the parent emitter and can't me modified.\n");
709 Объявляет — FText ParentStackEntryIsInSummaryText = LOCTEXT("CantToggleSummaryDueToParentStackEntryInSummary", "One of the parent items of this item was already added to the summary view, which prevents you from adding this separately.\nIf you wish to add or remove it, remove the parent item first.\n");
710 Объявляет — FText ChildStackEntryIsInSummaryText = LOCTEXT("CantToggleSummaryDueToChildStackEntryInSummary", "One of the child items of this item was already added to the summary view, which prevents you from adding this separately.\nIf you wish to add or remove it, remove the child item first.\n");
712 Вызывает ResultMessage.Append(CantToggleMessage.ToString())
713 Если (bExistsInParentEmitter)
715   Вызывает ResultMessage.Append(StackEntryAddedInParentEmitter.ToString())
718 Если (bIsAnyParentInSummaryView)
720   Вызывает ResultMessage.Append(ParentStackEntryIsInSummaryText.ToString())
723 Если (bIsAnyChildInSummaryView)
725   Вызывает ResultMessage.Append(ChildStackEntryIsInSummaryText.ToString())
728 Вызывает ResultMessage.RemoveFromEnd("\n")
729 Возвращает FText::FromString(ResultMessage)
```

<a id="sym-402697"></a>

## SNiagaraStackTableRow::DoesItemExistInParentSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 732 · function

```
bool SNiagaraStackTableRow::DoesItemExistInParentSummary() const
```

Возвращает результат StackEntry->ExistsInParentEmitterSummary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает StackEntry->ExistsInParentEmitterSummary()
```

<a id="sym-402698"></a>

## SNiagaraStackTableRow::NavigateToSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 737 · function

```
void SNiagaraStackTableRow::NavigateToSummaryView() const
```

AST · строки 737–742

```
739 Вызывает StackEntry->GetSystemViewModel()->FocusTab(FName("NiagaraSystemEditor_SummaryViewHierarchyEditor"), true)
740 Вызывает StackEntry->GetEmitterViewModel()->GetSummaryHierarchyViewModel()->SetActiveHierarchySection(nullptr)
741 Вызывает StackEntry->GetEmitterViewModel()->GetSummaryHierarchyViewModel()->NavigateToElementInHierarchy(StackEntry->DetermineSummaryIdentity())
```

<a id="sym-402699"></a>

## SNiagaraStackTableRow::DetermineHierarchyClassForSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.cpp, строка 744 · function

```
TSubclassOf<UHierarchyElement> SNiagaraStackTableRow::DetermineHierarchyClassForSummaryView() const
```

AST · строки 744–777

```
746 Если (UNiagaraStackFunctionInput* FunctionInput = Cast<UNiagaraStackFunctionInput>(StackEntry))
748   Если (FunctionInput->GetInputFunctionCallNode().IsA<UNiagaraNodeAssignment>())
750     Возвращает UNiagaraHierarchyAssignmentInput::StaticClass()
753   Возвращает UNiagaraHierarchyModuleInput::StaticClass()
755 Иначе
755   Если (StackEntry->IsA<UNiagaraStackModuleItem>())
757     Возвращает UNiagaraHierarchyModule::StaticClass()
759   Иначе
759     Если (StackEntry->IsA<UNiagaraStackRendererItem>())
761       Возвращает UNiagaraHierarchyRenderer::StaticClass()
763     Иначе
763       Если (StackEntry->IsA<UNiagaraStackPropertyRow>())
765         Возвращает UNiagaraHierarchyObjectProperty::StaticClass()
767       Иначе
767         Если (StackEntry->IsA<UNiagaraStackSimulationStageGroup>())
769           Возвращает UNiagaraHierarchySimStage::StaticClass()
771         Иначе
771           Если (StackEntry->IsA<UNiagaraStackSimulationStagePropertiesItem>())
773             Возвращает UNiagaraHierarchySimStageProperties::StaticClass()
776 Возвращает nullptr
```

<a id="sym-402700"></a>

## SNiagaraStackTableRow::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 22 · prototype

```
SNiagaraStackTableRow::DECLARE_DELEGATE_OneParam(FOnColumnWidthChanged,float)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColumnWidthChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-402701"></a>

## SNiagaraStackTableRow::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 23 · prototype

```
SNiagaraStackTableRow::DECLARE_DELEGATE_OneParam(FOnFillRowContextMenu,FMenuBuilder &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFillRowContextMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-402702"></a>

## SNiagaraStackTableRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 26 · function

```
SNiagaraStackTableRow::SLATE_BEGIN_ARGS(SNiagaraStackTableRow)
```

AST · строки 26–30

```
27 Инициализирует — : _ContentPadding(FMargin(2, 0, 2, 0)) , _IsCategoryIconHighlighted(false) , _ShowExecutionCategoryIcon(false)
30 Пустое тело функции.
```

<a id="sym-402703"></a>

## SNiagaraStackTableRow::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 31 · prototype

```
SNiagaraStackTableRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-402704"></a>

## SNiagaraStackTableRow::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 45 · prototype

```
SNiagaraStackTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402705"></a>

## SNiagaraStackTableRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 49 · prototype

```
void SNiagaraStackTableRow::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel,UNiagaraStackEntry * InStackEntry,TSharedRef<FNiagaraStackCommandContext> InStackCommandContext,const TSharedRef<STreeView<UNiagaraStackEntry * >> & InOwnerTree)
```

[Разбор связанной реализации](symbols-0403.md#sym-402664)

<a id="sym-402706"></a>

## SNiagaraStackTableRow::Reset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 51 · prototype

```
void SNiagaraStackTableRow::Reset()
```

[Разбор связанной реализации](symbols-0403.md#sym-402665)

<a id="sym-402707"></a>

## SNiagaraStackTableRow::SetOverrideNameWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 53 · prototype

```
void SNiagaraStackTableRow::SetOverrideNameWidth(TOptional<float> InMinWidth,TOptional<float> InMaxWidth)
```

[Разбор связанной реализации](symbols-0403.md#sym-402666)

<a id="sym-402708"></a>

## SNiagaraStackTableRow::SetOverrideNameAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 55 · prototype

```
void SNiagaraStackTableRow::SetOverrideNameAlignment(EHorizontalAlignment InHAlign,EVerticalAlignment InVAlign)
```

[Разбор связанной реализации](symbols-0403.md#sym-402667)

<a id="sym-402709"></a>

## SNiagaraStackTableRow::SetOverrideValueWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 57 · prototype

```
void SNiagaraStackTableRow::SetOverrideValueWidth(TOptional<float> InMinWidth,TOptional<float> InMaxWidth)
```

[Разбор связанной реализации](symbols-0403.md#sym-402668)

<a id="sym-402710"></a>

## SNiagaraStackTableRow::SetOverrideValueAlignment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 59 · prototype

```
void SNiagaraStackTableRow::SetOverrideValueAlignment(EHorizontalAlignment InHAlign,EVerticalAlignment InVAlign)
```

[Разбор связанной реализации](symbols-0403.md#sym-402669)

<a id="sym-402711"></a>

## SNiagaraStackTableRow::GetContentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 61 · prototype

```
FMargin SNiagaraStackTableRow::GetContentPadding() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402670)

<a id="sym-402712"></a>

## SNiagaraStackTableRow::SetContentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 63 · prototype

```
void SNiagaraStackTableRow::SetContentPadding(FMargin InContentPadding)
```

[Разбор связанной реализации](symbols-0403.md#sym-402671)

<a id="sym-402713"></a>

## SNiagaraStackTableRow::SetNameAndValueContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 65 · prototype

```
void SNiagaraStackTableRow::SetNameAndValueContent(TSharedRef<SWidget> InNameWidget,TSharedPtr<SWidget> InValueWidget)
```

[Разбор связанной реализации](symbols-0403.md#sym-402672)

<a id="sym-402714"></a>

## SNiagaraStackTableRow::AddFillRowContextMenuHandler

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 67 · prototype

```
void SNiagaraStackTableRow::AddFillRowContextMenuHandler(FOnFillRowContextMenu FillRowContextMenuHandler)
```

[Разбор связанной реализации](symbols-0403.md#sym-402673)

<a id="sym-402715"></a>

## SNiagaraStackTableRow::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 69 · prototype

```
FReply SNiagaraStackTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402674)

<a id="sym-402716"></a>

## SNiagaraStackTableRow::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 71 · prototype

```
FReply SNiagaraStackTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0403.md#sym-402675)

<a id="sym-402717"></a>

## SNiagaraStackTableRow::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 73 · prototype

```
int32 SNiagaraStackTableRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402677)

<a id="sym-402718"></a>

## SNiagaraStackTableRow::Pulse

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 75 · prototype

```
void SNiagaraStackTableRow::Pulse()
```

[Разбор связанной реализации](symbols-0403.md#sym-402678)

<a id="sym-402719"></a>

## SNiagaraStackTableRow::CollapseChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 77 · prototype

```
void SNiagaraStackTableRow::CollapseChildren()
```

[Разбор связанной реализации](symbols-0403.md#sym-402680)

<a id="sym-402720"></a>

## SNiagaraStackTableRow::ExpandChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 78 · prototype

```
void SNiagaraStackTableRow::ExpandChildren()
```

[Разбор связанной реализации](symbols-0403.md#sym-402681)

<a id="sym-402721"></a>

## SNiagaraStackTableRow::GetRowVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 80 · prototype

```
EVisibility SNiagaraStackTableRow::GetRowVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402682)

<a id="sym-402722"></a>

## SNiagaraStackTableRow::GetExecutionCategoryIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 82 · prototype

```
EVisibility SNiagaraStackTableRow::GetExecutionCategoryIconVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402683)

<a id="sym-402723"></a>

## SNiagaraStackTableRow::GetExpanderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 84 · prototype

```
EVisibility SNiagaraStackTableRow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402684)

<a id="sym-402724"></a>

## SNiagaraStackTableRow::GetInlineNoteVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 86 · prototype

```
EVisibility SNiagaraStackTableRow::GetInlineNoteVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402685)

<a id="sym-402725"></a>

## SNiagaraStackTableRow::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 88 · prototype

```
FReply SNiagaraStackTableRow::ExpandButtonClicked()
```

[Разбор связанной реализации](symbols-0403.md#sym-402686)

<a id="sym-402726"></a>

## SNiagaraStackTableRow::GetExpandButtonImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 90 · prototype

```
const FSlateBrush * SNiagaraStackTableRow::GetExpandButtonImage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402687)

<a id="sym-402727"></a>

## SNiagaraStackTableRow::OnNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 92 · prototype

```
void SNiagaraStackTableRow::OnNameColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0403.md#sym-402688)

<a id="sym-402728"></a>

## SNiagaraStackTableRow::OnValueColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 94 · prototype

```
void SNiagaraStackTableRow::OnValueColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0403.md#sym-402689)

<a id="sym-402729"></a>

## SNiagaraStackTableRow::GetSearchResultBorderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 96 · prototype

```
EVisibility SNiagaraStackTableRow::GetSearchResultBorderVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402690)

<a id="sym-402730"></a>

## SNiagaraStackTableRow::GetInnerBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 98 · prototype

```
FSlateColor SNiagaraStackTableRow::GetInnerBackgroundColor() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402691)

<a id="sym-402731"></a>

## SNiagaraStackTableRow::NavigateTo

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 100 · prototype

```
void SNiagaraStackTableRow::NavigateTo(UNiagaraStackEntry * Item)
```

[Разбор связанной реализации](symbols-0403.md#sym-402692)

<a id="sym-402732"></a>

## SNiagaraStackTableRow::ToggleShowInSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 102 · prototype

```
void SNiagaraStackTableRow::ToggleShowInSummaryView() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402693)

<a id="sym-402733"></a>

## SNiagaraStackTableRow::IsStackEntryInSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 103 · prototype

```
bool SNiagaraStackTableRow::IsStackEntryInSummary() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402694)

<a id="sym-402734"></a>

## SNiagaraStackTableRow::CanToggleShowInSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 104 · prototype

```
bool SNiagaraStackTableRow::CanToggleShowInSummary() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402695)

<a id="sym-402735"></a>

## SNiagaraStackTableRow::GetToggleShowSummaryActionTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 105 · prototype

```
FText SNiagaraStackTableRow::GetToggleShowSummaryActionTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402696)

<a id="sym-402736"></a>

## SNiagaraStackTableRow::DoesItemExistInParentSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 106 · prototype

```
bool SNiagaraStackTableRow::DoesItemExistInParentSummary() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402697)

<a id="sym-402737"></a>

## SNiagaraStackTableRow::NavigateToSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 108 · prototype

```
void SNiagaraStackTableRow::NavigateToSummaryView() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402698)

<a id="sym-402738"></a>

## SNiagaraStackTableRow::DetermineHierarchyClassForSummaryView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackTableRow.h, строка 110 · prototype

```
TSubclassOf<UHierarchyElement> SNiagaraStackTableRow::DetermineHierarchyClassForSummaryView() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402699)

<a id="sym-402739"></a>

## SNiagaraStackValueCollection::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 12 · function

```
void SNiagaraStackValueCollection::Construct(const FArguments & InArgs,UNiagaraStackValueCollection * PropertyCollectionBase)
```

AST · строки 12–42

```
14 Записывает в PropertyCollection значение PropertyCollectionBase
15 Вызывает PropertyCollection->OnStructureChanged().AddSP(this, &SNiagaraStackValueCollection::InputCollectionStructureChanged)
17 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemText") .ToolTipText_UObject(PropertyCollection, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(PropertyCollection, &UNiagaraStackEntry::GetDisplayName) .IsEnabled_UObject(PropertyCollection, &UNiagaraStackEntry::GetOwnerIsEnabled) .Visibility(this, &SNiagaraStackValueCollection::GetLabelVisibility) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4, 2) [ SAssignNew(SectionSelectorBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4, 4)) ] ]
41 Вызывает ConstructSectionButtons()
```

<a id="sym-402740"></a>

## SNiagaraStackValueCollection::GetLabelVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 44 · function

```
EVisibility SNiagaraStackValueCollection::GetLabelVisibility() const
```

AST · строки 44–47

```
46 Возвращает PropertyCollection->GetShouldDisplayLabel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-402741"></a>

## SNiagaraStackValueCollection::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 49 · function

```
void SNiagaraStackValueCollection::ConstructSectionButtons()
```

AST · строки 49–68

```
51 Вызывает SectionSelectorBox->ClearChildren()
52 Перебор — for (FText Section : PropertyCollection->GetSections())
54   Операция — SectionSelectorBox->AddSlot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SNiagaraStackValueCollection::OnSectionChecked, Section) .IsChecked(this, &SNiagaraStackValueCollection::GetSectionCheckState, Section) .ToolTipText(this, &SNiagaraStackValueCollection::GetTooltipText, Section) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Section) ] ]
```

<a id="sym-402742"></a>

## SNiagaraStackValueCollection::InputCollectionStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 70 · function

```
void SNiagaraStackValueCollection::InputCollectionStructureChanged(ENiagaraStructureChangedFlags StructureChangedFlags)
```

Передаёт управление ConstructSectionButtons без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ConstructSectionButtons()
```

<a id="sym-402743"></a>

## SNiagaraStackValueCollection::GetSectionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 75 · function

```
ECheckBoxState SNiagaraStackValueCollection::GetSectionCheckState(FText Section) const
```

AST · строки 75–78

```
77 Возвращает Section.EqualTo(PropertyCollection->GetActiveSection()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-402744"></a>

## SNiagaraStackValueCollection::OnSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 80 · function

```
void SNiagaraStackValueCollection::OnSectionChecked(ECheckBoxState CheckState,FText Section)
```

AST · строки 80–86

```
82 Если (CheckState == ECheckBoxState::Checked)
84   Вызывает PropertyCollection->SetActiveSection(Section)
```

<a id="sym-402745"></a>

## SNiagaraStackValueCollection::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.cpp, строка 88 · function

```
FText SNiagaraStackValueCollection::GetTooltipText(FText Section) const
```

AST · строки 88–91

```
90 Возвращает PropertyCollection->GetTooltipForSection(Section.ToString())
```

<a id="sym-402746"></a>

## SNiagaraStackValueCollection::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 17 · function

```
SNiagaraStackValueCollection::SLATE_BEGIN_ARGS(SNiagaraStackValueCollection)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-402747"></a>

## SNiagaraStackValueCollection::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 18 · prototype

```
SNiagaraStackValueCollection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402748"></a>

## SNiagaraStackValueCollection::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 20 · prototype

```
void SNiagaraStackValueCollection::Construct(const FArguments & InArgs,UNiagaraStackValueCollection * PropertyCollectionBase)
```

[Разбор связанной реализации](symbols-0403.md#sym-402739)

<a id="sym-402749"></a>

## SNiagaraStackValueCollection::GetLabelVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 23 · prototype

```
EVisibility SNiagaraStackValueCollection::GetLabelVisibility() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402740)

<a id="sym-402750"></a>

## SNiagaraStackValueCollection::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 25 · prototype

```
void SNiagaraStackValueCollection::ConstructSectionButtons()
```

[Разбор связанной реализации](symbols-0403.md#sym-402741)

<a id="sym-402751"></a>

## SNiagaraStackValueCollection::InputCollectionStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 27 · prototype

```
void SNiagaraStackValueCollection::InputCollectionStructureChanged(ENiagaraStructureChangedFlags StructureChangedFlags)
```

[Разбор связанной реализации](symbols-0403.md#sym-402742)

<a id="sym-402752"></a>

## SNiagaraStackValueCollection::GetSectionCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 29 · prototype

```
ECheckBoxState SNiagaraStackValueCollection::GetSectionCheckState(FText Section) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402743)

<a id="sym-402753"></a>

## SNiagaraStackValueCollection::OnSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 31 · prototype

```
void SNiagaraStackValueCollection::OnSectionChecked(ECheckBoxState CheckState,FText Section)
```

[Разбор связанной реализации](symbols-0403.md#sym-402744)

<a id="sym-402754"></a>

## SNiagaraStackValueCollection::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraStackValueCollection.h, строка 33 · prototype

```
FText SNiagaraStackValueCollection::GetTooltipText(FText Section) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402745)

<a id="sym-402755"></a>

## SNiagaraSummaryViewToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.cpp, строка 13 · function

```
void SNiagaraSummaryViewToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 13–34

```
15 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
17 Если (EmitterHandleViewModel.IsValid() == false)
19   Завершает вызов без значения
22 Операция — ChildSlot [ SNew(SButton) .OnClicked(this, &SNiagaraSummaryViewToggle::ToggleShowSummaryForUI) .ToolTipText(this, &SNiagaraSummaryViewToggle::GetSummaryToggleTooltip) .ContentPadding(1.f) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) [ SNew(SImage) .Image(this, &SNiagaraSummaryViewToggle::GetSummaryToggleImage) ] ]
```

<a id="sym-402756"></a>

## SNiagaraSummaryViewToggle::ToggleShowSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.cpp, строка 36 · function

```
void SNiagaraSummaryViewToggle::ToggleShowSummary() const
```

AST · строки 36–39

```
38 Вызывает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEditorData().ToggleShowSummaryView()
```

<a id="sym-402757"></a>

## SNiagaraSummaryViewToggle::ToggleShowSummaryForUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.cpp, строка 41 · function

```
FReply SNiagaraSummaryViewToggle::ToggleShowSummaryForUI() const
```

AST · строки 41–45

```
43 Вызывает ToggleShowSummary()
44 Возвращает FReply::Handled()
```

<a id="sym-402758"></a>

## SNiagaraSummaryViewToggle::GetSummaryToggleImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.cpp, строка 47 · function

```
const FSlateBrush * SNiagaraSummaryViewToggle::GetSummaryToggleImage() const
```

AST · строки 47–51

```
49 Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEditorData().ShouldShowSummaryView() ? FAppStyle::GetBrush("TreeArrow_Collapsed") : FAppStyle::GetBrush("TreeArrow_Expanded")
```

<a id="sym-402759"></a>

## SNiagaraSummaryViewToggle::GetSummaryToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.cpp, строка 53 · function

```
FText SNiagaraSummaryViewToggle::GetSummaryToggleTooltip() const
```

AST · строки 53–60

```
55 Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEditorData().ShouldShowSummaryView() ? LOCTEXT("ToggleSummaryViewButtonTooltip_IsShowingSummaryView", "This emitter is displayed in summary view. To see the full emitter, return to the full view first.") : LOCTEXT("ToggleSummaryViewButtonTooltip_IsShowingDefaultView", "This emitter is displayed in default view. Collapse the node to see the summary view instead.")
```

<a id="sym-402760"></a>

## SNiagaraSummaryViewToggle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 12 · function

```
SNiagaraSummaryViewToggle::SLATE_BEGIN_ARGS(SNiagaraSummaryViewToggle)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-402761"></a>

## SNiagaraSummaryViewToggle::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 13 · prototype

```
SNiagaraSummaryViewToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-402762"></a>

## SNiagaraSummaryViewToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 15 · prototype

```
void SNiagaraSummaryViewToggle::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0403.md#sym-402755)

<a id="sym-402763"></a>

## SNiagaraSummaryViewToggle::ToggleShowSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 18 · prototype

```
void SNiagaraSummaryViewToggle::ToggleShowSummary() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402756)

<a id="sym-402764"></a>

## SNiagaraSummaryViewToggle::ToggleShowSummaryForUI

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 19 · prototype

```
FReply SNiagaraSummaryViewToggle::ToggleShowSummaryForUI() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402757)

<a id="sym-402765"></a>

## SNiagaraSummaryViewToggle::GetSummaryToggleImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 21 · prototype

```
const FSlateBrush * SNiagaraSummaryViewToggle::GetSummaryToggleImage() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402758)

<a id="sym-402766"></a>

## SNiagaraSummaryViewToggle::GetSummaryToggleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/SNiagaraSummaryViewToggle.h, строка 22 · prototype

```
FText SNiagaraSummaryViewToggle::GetSummaryToggleTooltip() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402759)

<a id="sym-402767"></a>

## FNiagaraStackCurveEditorOptions::FNiagaraStackCurveEditorOptions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 19 · prototype

```
FNiagaraStackCurveEditorOptions::FNiagaraStackCurveEditorOptions()
```

[Разбор связанной реализации](symbols-0401.md#sym-400940)

<a id="sym-402768"></a>

## FNiagaraStackCurveEditorOptions::GetNeedsInitializeView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 21 · prototype

```
bool FNiagaraStackCurveEditorOptions::GetNeedsInitializeView() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400941)

<a id="sym-402769"></a>

## FNiagaraStackCurveEditorOptions::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 22 · prototype

```
void FNiagaraStackCurveEditorOptions::InitializeView(float InViewMinInput,float InViewMaxInput,float InViewMinOutput,float InViewMaxOutput)
```

[Разбор связанной реализации](symbols-0401.md#sym-400942)

<a id="sym-402770"></a>

## FNiagaraStackCurveEditorOptions::GetViewMinInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 24 · prototype

```
float FNiagaraStackCurveEditorOptions::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400943)

<a id="sym-402771"></a>

## FNiagaraStackCurveEditorOptions::GetViewMaxInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 25 · prototype

```
float FNiagaraStackCurveEditorOptions::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400944)

<a id="sym-402772"></a>

## FNiagaraStackCurveEditorOptions::SetInputViewRange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 26 · prototype

```
void FNiagaraStackCurveEditorOptions::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-0401.md#sym-400945)

<a id="sym-402773"></a>

## FNiagaraStackCurveEditorOptions::GetViewMinOutput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 28 · prototype

```
float FNiagaraStackCurveEditorOptions::GetViewMinOutput() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400946)

<a id="sym-402774"></a>

## FNiagaraStackCurveEditorOptions::GetViewMaxOutput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 29 · prototype

```
float FNiagaraStackCurveEditorOptions::GetViewMaxOutput() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400947)

<a id="sym-402775"></a>

## FNiagaraStackCurveEditorOptions::SetOutputViewRange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 30 · prototype

```
void FNiagaraStackCurveEditorOptions::SetOutputViewRange(float InViewMinOutput,float InViewMaxOutput)
```

[Разбор связанной реализации](symbols-0401.md#sym-400948)

<a id="sym-402776"></a>

## FNiagaraStackCurveEditorOptions::GetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 32 · prototype

```
bool FNiagaraStackCurveEditorOptions::GetIsGradientVisible() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400952)

<a id="sym-402777"></a>

## FNiagaraStackCurveEditorOptions::SetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 33 · prototype

```
void FNiagaraStackCurveEditorOptions::SetIsGradientVisible(bool bInIsGradientVisible)
```

[Разбор связанной реализации](symbols-0401.md#sym-400953)

<a id="sym-402778"></a>

## FNiagaraStackCurveEditorOptions::GetTimelineLength

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 35 · prototype

```
float FNiagaraStackCurveEditorOptions::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400949)

<a id="sym-402779"></a>

## FNiagaraStackCurveEditorOptions::GetHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 37 · prototype

```
float FNiagaraStackCurveEditorOptions::GetHeight() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400950)

<a id="sym-402780"></a>

## FNiagaraStackCurveEditorOptions::SetHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 38 · prototype

```
void FNiagaraStackCurveEditorOptions::SetHeight(float InHeight)
```

[Разбор связанной реализации](symbols-0401.md#sym-400951)

<a id="sym-402781"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 57 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackView(UNiagaraStackViewModel & StackViewModel) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400959)

<a id="sym-402782"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 58 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateSystemOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,const FAssetData & EditedAsset) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400960)

<a id="sym-402783"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackIssueIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 59 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackIssueIcon(UNiagaraStackViewModel & StackViewModel,UNiagaraStackEntry & StackEntry) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400961)

<a id="sym-402784"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateScriptScratchPadManager

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 60 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateScriptScratchPadManager(UNiagaraScratchPadViewModel & ScriptScratchPadViewModel) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400962)

<a id="sym-402785"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 61 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400963)

<a id="sym-402786"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveKeySelector

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 62 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveKeySelector(TSharedPtr<FCurveEditor> InCurveEditor,const TArray<FCurveEditorTreeItemID> & InCurveTreeItemIds,TSharedPtr<SCurveEditorTree> InCurveEditorTree) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400964)

<a id="sym-402787"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveThumbnail

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 63 · prototype

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveThumbnail(const FRichCurve & Curve) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400965)

<a id="sym-402788"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::GetColorForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 64 · prototype

```
FLinearColor FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::GetColorForExecutionCategory(FName ExecutionCategory) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400966)

<a id="sym-402789"></a>

## FNiagaraEditorWidgetsModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 69 · prototype

```
void FNiagaraEditorWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0401.md#sym-400954)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-402790"></a>

## FNiagaraEditorWidgetsModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 70 · prototype

```
void FNiagaraEditorWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0401.md#sym-400955)

<a id="sym-402791"></a>

## FNiagaraEditorWidgetsModule::Get

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 72 · prototype

```
FNiagaraEditorWidgetsModule & FNiagaraEditorWidgetsModule::Get()
```

[Разбор связанной реализации](symbols-0401.md#sym-400956)

<a id="sym-402792"></a>

## FNiagaraEditorWidgetsModule::GetOrCreateStackCurveEditorOptionsForObject

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 74 · prototype

```
TSharedRef<FNiagaraStackCurveEditorOptions> FNiagaraEditorWidgetsModule::GetOrCreateStackCurveEditorOptionsForObject(UObject * Object,float DefaultHeight)
```

[Разбор связанной реализации](symbols-0401.md#sym-400958)

<a id="sym-402793"></a>

## FNiagaraEditorWidgetsModule::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Public/NiagaraEditorWidgetsModule.h, строка 77 · prototype

```
void FNiagaraEditorWidgetsModule::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-0401.md#sym-400957)

<a id="sym-402794"></a>

## FNiagaraLWCTileShiftPositionsCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Internal/NiagaraLWCTileShiftPositions.h, строка 13 · prototype

```
FNiagaraLWCTileShiftPositionsCS::DECLARE_GLOBAL_SHADER(FNiagaraLWCTileShiftPositionsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402795"></a>

## FNiagaraLWCTileShiftPositionsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Internal/NiagaraLWCTileShiftPositions.h, строка 14 · prototype

```
FNiagaraLWCTileShiftPositionsCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraLWCTileShiftPositionsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402796"></a>

## FNiagaraLWCTileShiftPositionsCS::SHADER_PARAMETER_UAV

Plugins/FX/Niagara/Source/NiagaraShader/Internal/NiagaraLWCTileShiftPositions.h, строка 20 · prototype

```
FParameters, FNiagaraLWCTileShiftPositionsCS::SHADER_PARAMETER_UAV(RWBuffer<float>,FloatBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1792)

<a id="sym-402797"></a>

## FNiagaraLWCTileShiftPositionsCS::Execute

Plugins/FX/Niagara/Source/NiagaraShader/Internal/NiagaraLWCTileShiftPositions.h, строка 33 · prototype

```
void FNiagaraLWCTileShiftPositionsCS::Execute(FRHIComputeCommandList & RHICmdList,const FParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402953)

<a id="sym-402798"></a>

## NiagaraStateless::FSimulationShaderDefaultCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Internal/Stateless/NiagaraStatelessEmitterShaders.h, строка 23 · prototype

```
NiagaraStateless::FSimulationShaderDefaultCS::SHADER_USE_PARAMETER_STRUCT(FSimulationShaderDefaultCS,FSimulationShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402799"></a>

## NiagaraStateless::FSimulationShader::FSimulationShader

Plugins/FX/Niagara/Source/NiagaraShader/Internal/Stateless/NiagaraStatelessSimulationShader.h, строка 51 · function

```
NiagaraStateless::FSimulationShader::FSimulationShader()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-402800"></a>

## NiagaraStateless::FSimulationShader::FSimulationShader

Plugins/FX/Niagara/Source/NiagaraShader/Internal/Stateless/NiagaraStatelessSimulationShader.h, строка 52 · function

```
NiagaraStateless::FSimulationShader::FSimulationShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 52–52

```
52 Инициализирует — : FGlobalShader(Initializer)
52 Пустое тело функции.
```

<a id="sym-402801"></a>

## NiagaraStateless::FSimulationShader::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Internal/Stateless/NiagaraStatelessSimulationShader.h, строка 54 · function

```
void NiagaraStateless::FSimulationShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 54–60

```
56 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
57 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
58 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_MAX_GPU_SPAWN_INFOS"), NiagaraStateless::MaxGpuSpawnInfos)
59 Вызывает OutEnvironment.SetDefine(TEXT("GPU_SIMULATION"), 1)
```

<a id="sym-402802"></a>

## FNiagaraClearAsyncGpuTraceCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 24 · prototype

```
FNiagaraClearAsyncGpuTraceCS::DECLARE_GLOBAL_SHADER(FNiagaraClearAsyncGpuTraceCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402803"></a>

## FNiagaraClearAsyncGpuTraceCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 25 · prototype

```
FNiagaraClearAsyncGpuTraceCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearAsyncGpuTraceCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402804"></a>

## FNiagaraClearAsyncGpuTraceCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 29 · function

```
void FNiagaraClearAsyncGpuTraceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 29–33

```
31 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
32 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), kThreadGroupSizeX)
```

<a id="sym-402805"></a>

## FNiagaraUpdateCollisionGroupMapCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 50 · prototype

```
FNiagaraUpdateCollisionGroupMapCS::DECLARE_GLOBAL_SHADER(FNiagaraUpdateCollisionGroupMapCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402806"></a>

## FNiagaraUpdateCollisionGroupMapCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 51 · prototype

```
FNiagaraUpdateCollisionGroupMapCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraUpdateCollisionGroupMapCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402807"></a>

## FNiagaraUpdateCollisionGroupMapCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 62 · function

```
void FNiagaraUpdateCollisionGroupMapCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 62–66

```
64 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
65 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), THREAD_COUNT)
```

<a id="sym-402808"></a>

## FNiagaraAsyncGpuTraceProvider::ResolveSupportedType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 77 · function

```
FNiagaraAsyncGpuTraceProvider::EProviderType FNiagaraAsyncGpuTraceProvider::ResolveSupportedType(EProviderType InType,const FProviderPriorityArray & Priorities)
```

AST · строки 77–120

```
79 Выбор ветви — switch (InType)
81   Ветка препроцессора — #if RHI_RAYTRACING
82     Ветка ENDICollisionQuery_AsyncGpuTraceProvider::HWRT
83       Возвращает FNiagaraAsyncGpuTraceProviderHwrt::IsSupported() ? InType : ENDICollisionQuery_AsyncGpuTraceProvider::None
86   Ветка ENDICollisionQuery_AsyncGpuTraceProvider::GSDF
87     Возвращает FNiagaraAsyncGpuTraceProviderGsdf::IsSupported() ? InType : ENDICollisionQuery_AsyncGpuTraceProvider::None
89   Ветка ENDICollisionQuery_AsyncGpuTraceProvider::Default
91     Объявляет — ENDICollisionQuery_AsyncGpuTraceProvider::Type CurrentType = ENDICollisionQuery_AsyncGpuTraceProvider::None;
93     Перебор — for (auto ProviderType : Priorities)
95       Если (ENDICollisionQuery_AsyncGpuTraceProvider::Default == ProviderType)
97         Переходит к следующей итерации — continue;
100       Объявляет — EProviderType ResolvedType = ResolveSupportedType(ProviderType, Priorities);
101       Если (ResolvedType != ENDICollisionQuery_AsyncGpuTraceProvider::None)
103         Если (CurrentType == ENDICollisionQuery_AsyncGpuTraceProvider::None)
105           Записывает в CurrentType значение ResolvedType
107         Иначе
107           Если (CurrentType != ResolvedType)
110             Возвращает ENDICollisionQuery_AsyncGpuTraceProvider::Default
115     Возвращает CurrentType
119 Возвращает ENDICollisionQuery_AsyncGpuTraceProvider::None
```

<a id="sym-402809"></a>

## CheckProviderIsRequestedAndSupported

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 123 · function

```
bool CheckProviderIsRequestedAndSupported(FNiagaraAsyncGpuTraceProvider::EProviderType InType,const FNiagaraAsyncGpuTraceProvider::FProviderPriorityArray & Priorities)
```

AST · строки 123–132

```
125 Если ((InType == T::Type) || (InType == ENDICollisionQuery_AsyncGpuTraceProvider::Default && Priorities.Contains(T::Type)))
128   Возвращает T::IsSupported()
131 Возвращает false
```

<a id="sym-402810"></a>

## FNiagaraAsyncGpuTraceProvider::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 134 · function

```
bool FNiagaraAsyncGpuTraceProvider::RequiresGlobalDistanceField(EProviderType InType,const FProviderPriorityArray & Priorities)
```

AST · строки 134–137

```
136 Возвращает CheckProviderIsRequestedAndSupported<FNiagaraAsyncGpuTraceProviderGsdf>(InType, Priorities)
```

<a id="sym-402811"></a>

## FNiagaraAsyncGpuTraceProvider::RequiresRayTracingScene

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 139 · function

```
bool FNiagaraAsyncGpuTraceProvider::RequiresRayTracingScene(EProviderType InType,const FProviderPriorityArray & Priorities)
```

AST · строки 139–146

```
141 Ветка препроцессора — #if RHI_RAYTRACING
142   Возвращает CheckProviderIsRequestedAndSupported<FNiagaraAsyncGpuTraceProviderHwrt>(InType, Priorities)
143   Ветка препроцессора — #else
144     Возвращает false
```

<a id="sym-402812"></a>

## FNiagaraAsyncGpuTraceProvider::CreateSupportedProviders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 148 · function

```
TArray<TUniquePtr<FNiagaraAsyncGpuTraceProvider>> FNiagaraAsyncGpuTraceProvider::CreateSupportedProviders(EShaderPlatform ShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher,const FProviderPriorityArray & Priorities)
```

AST · строки 148–175

```
150 Объявляет — TArray<TUniquePtr<FNiagaraAsyncGpuTraceProvider>> Providers;
152 Перебор — for (auto ProviderType : Priorities)
154   Выбор ветви — switch (ProviderType)
156     Ветка препроцессора — #if RHI_RAYTRACING
157       Ветка ENDICollisionQuery_AsyncGpuTraceProvider::HWRT
158         Если (FNiagaraAsyncGpuTraceProviderHwrt::IsSupported())
160           Вызывает Providers.Emplace(MakeUnique<FNiagaraAsyncGpuTraceProviderHwrt>(ShaderPlatform, Dispatcher))
162         Выходит из ближайшего цикла или switch — break;
165     Ветка ENDICollisionQuery_AsyncGpuTraceProvider::GSDF
166       Если (FNiagaraAsyncGpuTraceProviderGsdf::IsSupported())
168         Вызывает Providers.Emplace(MakeUnique<FNiagaraAsyncGpuTraceProviderGsdf>(ShaderPlatform, Dispatcher))
170       Выходит из ближайшего цикла или switch — break;
174 Возвращает Providers
```

<a id="sym-402813"></a>

## FNiagaraAsyncGpuTraceProvider::ClearResults

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 177 · function

```
void FNiagaraAsyncGpuTraceProvider::ClearResults(FRHICommandList & RHICmdList,EShaderPlatform ShaderPlatform,const FDispatchRequest & Request)
```

AST · строки 177–201

```
179 Вызывает SCOPED_DRAW_EVENT(RHICmdList, NiagaraClearAsyncGpuTraceResults)
181 Если (Request.MaxTraceCount == 0)
183   Завершает вызов без значения
186 Объявляет — TShaderMapRef<FNiagaraClearAsyncGpuTraceCS> TraceShader(GetGlobalShaderMap(ShaderPlatform));
188 Объявляет — FNiagaraClearAsyncGpuTraceCS::FParameters Params;
189 Записывает в Params.Results значение Request.ResultsBuffer->UAV
190 Записывает в Params.ResultsOffset значение Request.ResultsOffset
191 Записывает в Params.TraceCount значение Request.MaxTraceCount
193 Вызывает SetComputePipelineState(RHICmdList, TraceShader.GetComputeShader())
195 Вызывает SetShaderParameters(RHICmdList, TraceShader, TraceShader.GetComputeShader(), Params)
197 Объявляет — const FIntVector ThreadGroupCount = FComputeShaderUtils::GetGroupCount(Request.MaxTraceCount, FNiagaraClearAsyncGpuTraceCS::kThreadGroupSizeX);
198 Вызывает DispatchComputeShader(RHICmdList, TraceShader.GetShader(), ThreadGroupCount.X, ThreadGroupCount.Y, ThreadGroupCount.Z)
200 Вызывает UnsetShaderUAVs(RHICmdList, TraceShader, TraceShader.GetComputeShader())
```

<a id="sym-402814"></a>

## FNiagaraAsyncGpuTraceProvider::BuildCollisionGroupHashMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 203 · function

```
void FNiagaraAsyncGpuTraceProvider::BuildCollisionGroupHashMap(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FSceneInterface * Scene,const TMap<FPrimitiveComponentId,uint32> & CollisionGroupMap,FCollisionGroupHashMap & Result)
```

AST · строки 203–284

```
205 Объявляет — const int32 CollisionMapEntryCount = CollisionGroupMap.Num();
207 Если (!CollisionMapEntryCount)
209   Записывает в Result.HashTableSize значение 0
210   Вызывает Result.PrimIdHashTable.Release()
211   Вызывает Result.HashToCollisionGroups.Release()
212   Завершает вызов без значения
215 Вызывает SCOPED_DRAW_EVENT(RHICmdList, NiagaraUpdateCollisionGroupsMap)
217 Объявляет — uint32 MinBufferInstances = FNiagaraUpdateCollisionGroupMapCS::THREAD_COUNT;
218 Объявляет — uint32 NeededInstances = FMath::Max((uint32)CollisionMapEntryCount, MinBufferInstances);
219 Объявляет — uint32 AllocInstances = Align(NeededInstances, FNiagaraUpdateCollisionGroupMapCS::THREAD_COUNT);
223 Объявляет — FReadBuffer NewPrimIdCollisionGroupPairs;
224 Вызывает NewPrimIdCollisionGroupPairs.Initialize(RHICmdList, TEXT("NewPrimIdCollisionGroupPairs"), sizeof(uint32) * 2, AllocInstances, EPixelFormat::PF_R32G32_UINT, BUF_Volatile)
226 Объявляет — uint32* PrimIdCollisionGroupPairPtr = (uint32*)RHICmdList.LockBuffer(NewPrimIdCollisionGroupPairs.Buffer, 0, AllocInstances * sizeof(uint32) * 2, RLM_WriteOnly);
227 Вызывает FMemory::Memset(PrimIdCollisionGroupPairPtr, 0, AllocInstances * sizeof(uint32) * 2)
229 Перебор — for (auto Entry : CollisionGroupMap)
231   Объявляет — FPrimitiveComponentId PrimId = Entry.Key;
232   Объявляет — uint32 CollisionGroup = Entry.Value;
234   Объявляет — const FPrimitiveSceneInfo* const PrimitiveSceneInfo = Scene->GetPrimitiveSceneInfo(PrimId);
235   Объявляет — const uint32 GPUSceneInstanceIndex = PrimitiveSceneInfo ? PrimitiveSceneInfo->GetInstanceSceneDataOffset() : INDEX_NONE;
237   Записывает в PrimIdCollisionGroupPairPtr[0] значение GPUSceneInstanceIndex
238   Записывает в PrimIdCollisionGroupPairPtr[1] значение CollisionGroup
239   Обновляет PrimIdCollisionGroupPairPtr операцией += с 2
241 Вызывает RHICmdList.UnlockBuffer(NewPrimIdCollisionGroupPairs.Buffer)
244 Если (Result.HashTableSize < AllocInstances)
246   Записывает в Result.HashTableSize значение AllocInstances
248   Вызывает Result.PrimIdHashTable.Release()
249   Вызывает Result.PrimIdHashTable.Initialize(RHICmdList, TEXT("NiagaraPrimIdHashTable"), sizeof(uint32), AllocInstances, BUF_Static)
251   Вызывает Result.HashToCollisionGroups.Release()
252   Вызывает Result.HashToCollisionGroups.Initialize(RHICmdList, TEXT("NiagaraPrimIdHashToCollisionGroups"), sizeof(uint32), AllocInstances, EPixelFormat::PF_R32_UINT, BUF_Static)
255 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.PrimIdHashTable.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
256 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.HashToCollisionGroups.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
259 Вызывает NiagaraFillGPUIntBuffer(RHICmdList, FeatureLevel, Result.PrimIdHashTable.UAV, Result.PrimIdHashTable.NumBytes / sizeof(uint32), 0)
260 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.PrimIdHashTable.UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
261 Вызывает NiagaraFillGPUIntBuffer(RHICmdList, FeatureLevel, Result.HashToCollisionGroups.UAV, Result.HashToCollisionGroups.NumBytes / sizeof(uint32), INDEX_NONE)
262 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.HashToCollisionGroups.UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
264 Объявляет — TShaderMapRef<FNiagaraUpdateCollisionGroupMapCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
265 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
267 Объявляет — FNiagaraUpdateCollisionGroupMapCS::FParameters Params;
268 Записывает в Params.RWHashTable значение Result.PrimIdHashTable.UAV
269 Записывает в Params.HashTableSize значение Result.HashTableSize
270 Записывает в Params.RWHashToCollisionGroups значение Result.HashToCollisionGroups.UAV
271 Записывает в Params.NewPrimIdCollisionGroupPairs значение NewPrimIdCollisionGroupPairs.SRV
272 Записывает в Params.NumNewPrims значение CollisionGroupMap.Num()
275 Вызывает check(Result.HashTableSize % FNiagaraUpdateCollisionGroupMapCS::THREAD_COUNT == 0)
277 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
278 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ShaderRHI, Params)
279 Вызывает RHICmdList.DispatchComputeShader(FMath::DivideAndRoundUp(CollisionGroupMap.Num(), (int32)FNiagaraUpdateCollisionGroupMapCS::THREAD_COUNT), 1, 1)
280 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ShaderRHI)
282 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.PrimIdHashTable.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
283 Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.HashToCollisionGroups.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
```

<a id="sym-402815"></a>

## FNiagaraAsyncGpuTraceProvider::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProvider.cpp, строка 286 · function

```
void FNiagaraAsyncGpuTraceProvider::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

AST · строки 286–288

```
287 Пустое тело функции.
```

<a id="sym-402816"></a>

## FNiagaraRayMarchGlobalSdfCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 28 · prototype

```
FNiagaraRayMarchGlobalSdfCS::DECLARE_GLOBAL_SHADER(FNiagaraRayMarchGlobalSdfCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402817"></a>

## FNiagaraRayMarchGlobalSdfCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 29 · prototype

```
FNiagaraRayMarchGlobalSdfCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRayMarchGlobalSdfCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402818"></a>

## FNiagaraRayMarchGlobalSdfCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 34 · function

```
bool FNiagaraRayMarchGlobalSdfCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 34–53

```
36 Если (!FGlobalShader::ShouldCompilePermutation(Parameters))
38   Возвращает false
41 Если (!ShouldCompileDistanceFieldShaders(Parameters.Platform))
43   Возвращает false
47 Если (!IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
49   Возвращает false
52 Возвращает true
```

<a id="sym-402819"></a>

## FNiagaraRayMarchGlobalSdfCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 55 · function

```
void FNiagaraRayMarchGlobalSdfCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 55–60

```
57 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
58 Вызывает OutEnvironment.SetDefine(TEXT("MAX_MARCH_COUNT"), kMaxMarchCount)
59 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), kThreadGroupSizeX)
```

<a id="sym-402820"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::FNiagaraAsyncGpuTraceProviderGsdf

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 84 · function

```
FNiagaraAsyncGpuTraceProviderGsdf::FNiagaraAsyncGpuTraceProviderGsdf(EShaderPlatform InShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

AST · строки 84–87

```
85 Инициализирует — : FNiagaraAsyncGpuTraceProvider(InShaderPlatform, Dispatcher)
86 Пустое тело функции.
```

<a id="sym-402821"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IsSupported

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 89 · function

```
bool FNiagaraAsyncGpuTraceProviderGsdf::IsSupported()
```

AST · строки 89–93

```
91 Возвращает GNiagaraAsyncGpuTraceGsdfEnabled && DoesProjectSupportDistanceFields()
```

<a id="sym-402822"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IsAvailable

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 95 · function

```
bool FNiagaraAsyncGpuTraceProviderGsdf::IsAvailable() const
```

AST · строки 95–109

```
97 Если (!GNiagaraAsyncGpuTraceGsdfEnabled)
99   Возвращает false
103 Если (Dispatcher->GetSceneInterface()->GetFeatureLevel() < ERHIFeatureLevel::SM5)
105   Возвращает false
108 Возвращает true
```

<a id="sym-402823"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 111 · function

```
void FNiagaraAsyncGpuTraceProviderGsdf::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

AST · строки 111–122

```
113 Если (const FGlobalDistanceFieldParameterData* DistanceFieldData = UE::FXRenderingUtils::GetGlobalDistanceFieldParameterData(Views))
115   Записывает в m_DistanceFieldData значение *DistanceFieldData
117 Иначе
119   Записывает в m_DistanceFieldData значение {}
121 Записывает в m_ViewUniformBuffer значение Views[0].ViewUniformBuffer
```

<a id="sym-402824"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IssueTraces

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 124 · function

```
void FNiagaraAsyncGpuTraceProviderGsdf::IssueTraces(FRHICommandList & RHICmdList,const FDispatchRequest & Request,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionHashMap)
```

AST · строки 124–156

```
126 Вызывает check(IsAvailable())
128 Если (Request.MaxTraceCount == 0)
130   Завершает вызов без значения
133 Вызывает SCOPED_DRAW_EVENT(RHICmdList, NiagaraIssueTracesGsdf)
135 Объявляет — TShaderMapRef<FNiagaraRayMarchGlobalSdfCS> TraceShader(GetGlobalShaderMap(ShaderPlatform));
137 Объявляет — FNiagaraRayMarchGlobalSdfCS::FParameters Params;
138 Записывает в Params.View значение GetShaderBinding(m_ViewUniformBuffer)
139 Записывает в Params.Traces значение Request.TracesBuffer->SRV
140 Записывает в Params.TraceCounts значение Request.TraceCountsBuffer->SRV
141 Записывает в Params.Results значение Request.ResultsBuffer->UAV
142 Вызывает FNiagaraDistanceFieldHelper::SetGlobalDistanceFieldParameters(&m_DistanceFieldData, Params.GlobalDistanceFieldParameters)
143 Записывает в Params.TracesOffset значение Request.TracesOffset
144 Записывает в Params.TraceCountsOffset значение Request.TraceCountsOffset
145 Записывает в Params.ResultsOffset значение Request.ResultsOffset
146 Записывает в Params.DistanceThreshold значение 1.0f
148 Вызывает SetComputePipelineState(RHICmdList, TraceShader.GetComputeShader())
150 Вызывает SetShaderParameters(RHICmdList, TraceShader, TraceShader.GetComputeShader(), Params)
152 Объявляет — const FIntVector ThreadGroupCount = FComputeShaderUtils::GetGroupCount(Request.MaxTraceCount, FNiagaraRayMarchGlobalSdfCS::kThreadGroupSizeX);
153 Вызывает DispatchComputeShader(RHICmdList, TraceShader.GetShader(), ThreadGroupCount.X, ThreadGroupCount.Y, ThreadGroupCount.Z)
155 Вызывает UnsetShaderUAVs(RHICmdList, TraceShader, TraceShader.GetComputeShader())
```

<a id="sym-402825"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::Reset

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.cpp, строка 158 · function

```
void FNiagaraAsyncGpuTraceProviderGsdf::Reset()
```

AST · строки 158–162

```
160 Записывает в m_DistanceFieldData значение FGlobalDistanceFieldParameterData()
161 Записывает в m_ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>()
```

<a id="sym-402826"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::FNiagaraAsyncGpuTraceProviderGsdf

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 15 · prototype

```
FNiagaraAsyncGpuTraceProviderGsdf::FNiagaraAsyncGpuTraceProviderGsdf(EShaderPlatform InShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

[Разбор связанной реализации](symbols-0403.md#sym-402820)

<a id="sym-402827"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IsSupported

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 17 · prototype

```
bool FNiagaraAsyncGpuTraceProviderGsdf::IsSupported()
```

[Разбор связанной реализации](symbols-0403.md#sym-402821)

<a id="sym-402828"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 18 · prototype

```
void FNiagaraAsyncGpuTraceProviderGsdf::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

[Разбор связанной реализации](symbols-0403.md#sym-402823)

<a id="sym-402829"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IsAvailable

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 19 · prototype

```
bool FNiagaraAsyncGpuTraceProviderGsdf::IsAvailable() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402822)

<a id="sym-402830"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::IssueTraces

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 20 · prototype

```
void FNiagaraAsyncGpuTraceProviderGsdf::IssueTraces(FRHICommandList & RHICmdList,const FDispatchRequest & Request,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

[Разбор связанной реализации](symbols-0403.md#sym-402824)

<a id="sym-402831"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::Reset

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 21 · prototype

```
void FNiagaraAsyncGpuTraceProviderGsdf::Reset()
```

[Разбор связанной реализации](symbols-0403.md#sym-402825)

<a id="sym-402832"></a>

## FNiagaraAsyncGpuTraceProviderGsdf::GetType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderGsdf.h, строка 22 · function

```
EProviderType FNiagaraAsyncGpuTraceProviderGsdf::GetType() const
```

AST · строки 22–22

```
22 Возвращает Type
```

<a id="sym-402833"></a>

## SupportsNiagaraAsyncGpuTraceHwrtInline

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 41 · function

```
bool SupportsNiagaraAsyncGpuTraceHwrtInline()
```

AST · строки 41–44

```
43 Возвращает GRHISupportsInlineRayTracing && GNiagaraAsyncGpuTraceHwrtInline
```

<a id="sym-402834"></a>

## PlatformRequiresInlineSBTForAsyncGpuTraceHwrtInline

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 46 · function

```
bool PlatformRequiresInlineSBTForAsyncGpuTraceHwrtInline(EShaderPlatform Platform)
```

Возвращает результат IsPCPlatform с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–51

```
50 Возвращает IsPCPlatform(Platform)
```

<a id="sym-402835"></a>

## IMPLEMENT_RT_PAYLOAD_TYPE

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 66 · prototype

```
IMPLEMENT_RT_PAYLOAD_TYPE(ERayTracingPayloadType::VFX,sizeof (FVFXTracePayload))
```

[Одноимённые определения макроса](macros.md#macro-663)

<a id="sym-402836"></a>

## FNiagaraCollisionRayTrace::FNiagaraCollisionRayTrace

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 71 · prototype

```
FNiagaraCollisionRayTrace::FNiagaraCollisionRayTrace()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-402837"></a>

## FNiagaraCollisionRayTrace::FNiagaraCollisionRayTrace

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 72 · function

```
FNiagaraCollisionRayTrace::FNiagaraCollisionRayTrace(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 72–75

```
73 Инициализирует — : FGlobalShader(Initializer)
74 Пустое тело функции.
```

<a id="sym-402838"></a>

## FNiagaraCollisionRayTraceRG::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 106 · prototype

```
bool FNiagaraCollisionRayTraceRG::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402859)

<a id="sym-402839"></a>

## FNiagaraCollisionRayTraceRG::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 107 · prototype

```
void FNiagaraCollisionRayTraceRG::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402860)

<a id="sym-402840"></a>

## FNiagaraCollisionRayTraceRG::GetRayTracingPayloadType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 108 · function

```
ERayTracingPayloadType FNiagaraCollisionRayTraceRG::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 108–111

```
110 Возвращает ERayTracingPayloadType::VFX
```

<a id="sym-402841"></a>

## FNiagaraCollisionRayTraceRG::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 113 · prototype

```
TShaderRef<FNiagaraCollisionRayTraceRG> FNiagaraCollisionRayTraceRG::GetShader(FGlobalShaderMap * ShaderMap,bool SupportsCollisionGroups)
```

[Разбор связанной реализации](symbols-0403.md#sym-402863)

<a id="sym-402842"></a>

## FNiagaraCollisionRayTraceRG::GetRayTracingShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 114 · prototype

```
FRHIRayTracingShader * FNiagaraCollisionRayTraceRG::GetRayTracingShader(FGlobalShaderMap * ShaderMap,bool SupportCollisionGroups)
```

[Разбор связанной реализации](symbols-0403.md#sym-402864)

<a id="sym-402843"></a>

## FNiagaraCollisionRayTraceRG::SupportsIndirectDispatch

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 115 · prototype

```
bool FNiagaraCollisionRayTraceRG::SupportsIndirectDispatch()
```

[Разбор связанной реализации](symbols-0403.md#sym-402865)

<a id="sym-402844"></a>

## FNiagaraCollisionRayTraceCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 121 · prototype

```
FNiagaraCollisionRayTraceCS FNiagaraCollisionRayTraceCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraCollisionRayTraceCS,FNiagaraCollisionRayTrace)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402845"></a>

## FNiagaraCollisionRayTraceCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 126 · prototype

```
bool FNiagaraCollisionRayTraceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402861)

<a id="sym-402846"></a>

## FNiagaraCollisionRayTraceCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 127 · prototype

```
void FNiagaraCollisionRayTraceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402862)

<a id="sym-402847"></a>

## FNiagaraCollisionRayTraceCH::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 134 · prototype

```
FNiagaraCollisionRayTraceCH::DECLARE_GLOBAL_SHADER(FNiagaraCollisionRayTraceCH)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402848"></a>

## FNiagaraCollisionRayTraceCH::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 136 · prototype

```
bool FNiagaraCollisionRayTraceCH::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402866)

<a id="sym-402849"></a>

## FNiagaraCollisionRayTraceCH::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 137 · prototype

```
void FNiagaraCollisionRayTraceCH::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402867)

<a id="sym-402850"></a>

## FNiagaraCollisionRayTraceCH::GetRayTracingPayloadType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 138 · function

```
ERayTracingPayloadType FNiagaraCollisionRayTraceCH::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 138–141

```
140 Возвращает ERayTracingPayloadType::VFX
```

<a id="sym-402851"></a>

## FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 143 · prototype

```
FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-402852"></a>

## FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 144 · prototype

```
FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-0403.md#sym-402868)

<a id="sym-402853"></a>

## FNiagaraCollisionRayTraceMiss::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 149 · prototype

```
FNiagaraCollisionRayTraceMiss::DECLARE_GLOBAL_SHADER(FNiagaraCollisionRayTraceMiss)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402854"></a>

## FNiagaraCollisionRayTraceMiss::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 151 · prototype

```
bool FNiagaraCollisionRayTraceMiss::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402869)

<a id="sym-402855"></a>

## FNiagaraCollisionRayTraceMiss::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 152 · prototype

```
void FNiagaraCollisionRayTraceMiss::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402870)

<a id="sym-402856"></a>

## FNiagaraCollisionRayTraceMiss::GetRayTracingPayloadType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 153 · function

```
ERayTracingPayloadType FNiagaraCollisionRayTraceMiss::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 153–156

```
155 Возвращает ERayTracingPayloadType::VFX
```

<a id="sym-402857"></a>

## FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 158 · prototype

```
FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-402858"></a>

## FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 159 · prototype

```
FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-0403.md#sym-402871)

<a id="sym-402859"></a>

## FNiagaraCollisionRayTraceRG::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 162 · function

```
bool FNiagaraCollisionRayTraceRG::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-402860"></a>

## FNiagaraCollisionRayTraceRG::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 167 · function

```
void FNiagaraCollisionRayTraceRG::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 167–172

```
169 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
170 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_SUPPORTS_RAY_TRACING"), 1)
171 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
```

<a id="sym-402861"></a>

## FNiagaraCollisionRayTraceCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 174 · function

```
bool FNiagaraCollisionRayTraceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 174–177

```
176 Возвращает IsRayTracingEnabledForProject(Parameters.Platform) && RHISupportsRayTracing(Parameters.Platform) && RHISupportsInlineRayTracing(Parameters.Platform)
```

<a id="sym-402862"></a>

## FNiagaraCollisionRayTraceCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 179 · function

```
void FNiagaraCollisionRayTraceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 179–189

```
181 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
182 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_InlineRayTracing)
183 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Wave32)
185 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_THREAD_GROUP_SIZE_X"), FNiagaraCollisionRayTraceCS::DispatchSize)
186 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_SUPPORTS_RAY_TRACING"), 1)
187 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
188 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_RAYTRACE_FAKE_INDIRECT"), 0)
```

<a id="sym-402863"></a>

## FNiagaraCollisionRayTraceRG::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 191 · function

```
TShaderRef<FNiagaraCollisionRayTraceRG> FNiagaraCollisionRayTraceRG::GetShader(FGlobalShaderMap * ShaderMap,bool SupportsCollisionGroups)
```

AST · строки 191–198

```
193 Объявляет — FPermutationDomain PermutationVector;
194 Вызывает PermutationVector.Set<FFakeIndirectDispatch>(!SupportsIndirectDispatch())
195 Вызывает PermutationVector.Set<FSupportsCollisionGroups>(SupportsCollisionGroups)
197 Возвращает ShaderMap->GetShader<FNiagaraCollisionRayTraceRG>(PermutationVector)
```

<a id="sym-402864"></a>

## FNiagaraCollisionRayTraceRG::GetRayTracingShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 200 · function

```
FRHIRayTracingShader * FNiagaraCollisionRayTraceRG::GetRayTracingShader(FGlobalShaderMap * ShaderMap,bool SupportCollisionGroups)
```

AST · строки 200–203

```
202 Возвращает GetShader(ShaderMap, SupportCollisionGroups).GetRayTracingShader()
```

<a id="sym-402865"></a>

## FNiagaraCollisionRayTraceRG::SupportsIndirectDispatch

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 205 · function

```
bool FNiagaraCollisionRayTraceRG::SupportsIndirectDispatch()
```

AST · строки 205–208

```
207 Возвращает GRHISupportsRayTracingDispatchIndirect
```

<a id="sym-402866"></a>

## FNiagaraCollisionRayTraceCH::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 210 · function

```
bool FNiagaraCollisionRayTraceCH::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-402867"></a>

## FNiagaraCollisionRayTraceCH::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 215 · function

```
void FNiagaraCollisionRayTraceCH::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 215–219

```
217 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
218 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_SUPPORTS_RAY_TRACING"), 1)
```

<a id="sym-402868"></a>

## FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 221 · function

```
FNiagaraCollisionRayTraceCH::FNiagaraCollisionRayTraceCH(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 221–223

```
222 Инициализирует — : FGlobalShader(Initializer)
223 Пустое тело функции.
```

<a id="sym-402869"></a>

## FNiagaraCollisionRayTraceMiss::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 225 · function

```
bool FNiagaraCollisionRayTraceMiss::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-402870"></a>

## FNiagaraCollisionRayTraceMiss::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 230 · function

```
void FNiagaraCollisionRayTraceMiss::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 230–234

```
232 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
233 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_SUPPORTS_RAY_TRACING"), 1)
```

<a id="sym-402871"></a>

## FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 236 · function

```
FNiagaraCollisionRayTraceMiss::FNiagaraCollisionRayTraceMiss(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 236–238

```
237 Инициализирует — : FGlobalShader(Initializer)
238 Пустое тело функции.
```

<a id="sym-402872"></a>

## CreateNiagaraRayTracingPipelineState

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 249 · function

```
FRayTracingPipelineState * CreateNiagaraRayTracingPipelineState(EShaderPlatform Platform,FRHICommandList & RHICmdList,FRHIRayTracingShader * RayGenShader,FRHIRayTracingShader * ClosestHitShader,FRHIRayTracingShader * MissShader,uint32 & OutMaxLocalBindingDataSize)
```

AST · строки 249–272

```
257 Объявляет — FRayTracingPipelineStateInitializer Initializer;
258 Записывает в Initializer.MaxPayloadSizeInBytes значение sizeof(FVFXTracePayload)
260 Объявляет — FRHIRayTracingShader* RayGenShaderTable[] = { RayGenShader };
261 Вызывает Initializer.SetRayGenShaderTable(RayGenShaderTable)
263 Объявляет — FRHIRayTracingShader* HitGroupTable[] = { ClosestHitShader };
264 Вызывает Initializer.SetHitGroupTable(HitGroupTable)
266 Объявляет — FRHIRayTracingShader* MissTable[] = { MissShader };
267 Вызывает Initializer.SetMissShaderTable(MissTable)
269 Записывает в OutMaxLocalBindingDataSize значение Initializer.GetMaxLocalBindingDataSize()
271 Возвращает PipelineStateCache::GetAndOrCreateRayTracingPipelineState(RHICmdList, Initializer)
```

<a id="sym-402873"></a>

## BindNiagaraRayTracingMeshCommands

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 274 · function

```
void BindNiagaraRayTracingMeshCommands(FRHICommandList & RHICmdList,FRHIShaderBindingTable * SBT,FRHIUniformBuffer * ViewUniformBuffer,TConstArrayView<FRayTracingShaderBindingData> DirtyShaderBindings,const FRayTracingMeshCommandStorage & MeshCommands,FRayTracingPipelineState * Pipeline,TFunctionRef<uint32 (const FRayTracingMeshCommand &)> PackUserData)
```

AST · строки 274–335

```
283 Объявляет — const int32 NumTotalBindings = DirtyShaderBindings.Num();
285 Объявляет — const uint32 MergedBindingsSize = sizeof(FRayTracingLocalShaderBindings) * NumTotalBindings;
287 Объявляет — const uint32 NumUniformBuffers = 1;
288 Объявляет — const uint32 UniformBufferArraySize = sizeof(FRHIUniformBuffer*) * NumUniformBuffers;
290 Объявляет — FConcurrentLinearBulkObjectAllocator Allocator;
291 Объявляет — FRayTracingLocalShaderBindings* Bindings = nullptr;
292 Объявляет — FRHIUniformBuffer** UniformBufferArray = nullptr;
294 Если (RHICmdList.Bypass())
296   Записывает в Bindings значение reinterpret_cast<FRayTracingLocalShaderBindings*>(Allocator.Malloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings)))
297   Записывает в UniformBufferArray значение reinterpret_cast<FRHIUniformBuffer**>(Allocator.Malloc(UniformBufferArraySize, alignof(FRHIUniformBuffer*)))
299 Иначе
301   Записывает в Bindings значение reinterpret_cast<FRayTracingLocalShaderBindings*>(RHICmdList.Alloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings)))
302   Записывает в UniformBufferArray значение reinterpret_cast<FRHIUniformBuffer**>(RHICmdList.Alloc(UniformBufferArraySize, alignof(FRHIUniformBuffer*)))
305 Записывает в UniformBufferArray[0] значение ViewUniformBuffer
307 Объявляет — const uint32 NumShaderSlotsPerGeometrySegment = SBT->GetInitializer().NumShaderSlotsPerGeometrySegment;
309 Объявляет — uint32 BindingIndex = 0;
310 Перебор — for (const FRayTracingShaderBindingData DirtyShaderBinding : DirtyShaderBindings)
312   Объявляет — const FRayTracingMeshCommand& MeshCommand = DirtyShaderBinding.GetRayTracingMeshCommand(MeshCommands);
314   Объявляет — FRayTracingLocalShaderBindings Binding = {};
315   Записывает в Binding.RecordIndex значение DirtyShaderBinding.SBTRecordIndex
316   Записывает в Binding.Geometry значение DirtyShaderBinding.RayTracingGeometry
317   Записывает в Binding.SegmentIndex значение MeshCommand.GeometrySegmentIndex
318   Записывает в Binding.UserData значение PackUserData(MeshCommand)
319   Записывает в Binding.UniformBuffers значение UniformBufferArray
320   Записывает в Binding.NumUniformBuffers значение NumUniformBuffers
322   Записывает в Bindings[BindingIndex] значение Binding
323   Операция — BindingIndex++
326 Объявляет — const bool bCopyDataToInlineStorage = false;
327 Вызывает RHICmdList.SetRayTracingHitGroups( SBT, Pipeline, NumTotalBindings, Bindings, bCopyDataToInlineStorage)
333 Вызывает RHICmdList.SetRayTracingMissShader(SBT, 0, Pipeline, 0 /* ShaderIndexInPipeline */, 0, nullptr, 0)
334 Вызывает RHICmdList.CommitShaderBindingTable(SBT)
```

<a id="sym-402874"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::FNiagaraAsyncGpuTraceProviderHwrt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 343 · function

```
FNiagaraAsyncGpuTraceProviderHwrt::FNiagaraAsyncGpuTraceProviderHwrt(EShaderPlatform InShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

AST · строки 343–346

```
344 Инициализирует — : FNiagaraAsyncGpuTraceProvider(InShaderPlatform, Dispatcher)
345 Пустое тело функции.
```

<a id="sym-402875"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IsSupported

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 348 · function

```
bool FNiagaraAsyncGpuTraceProviderHwrt::IsSupported()
```

AST · строки 348–351

```
350 Возвращает GNiagaraAsyncGpuTraceHwrtEnabled && IsRayTracingEnabled()
```

<a id="sym-402876"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IsAvailable

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 353 · function

```
bool FNiagaraAsyncGpuTraceProviderHwrt::IsAvailable() const
```

AST · строки 353–377

```
357 Если (!GNiagaraAsyncGpuTraceHwrtEnabled ||Dispatcher->IsOutsideSceneRenderer())
359   Возвращает false
362 Если (!Dispatcher->RequiresRayTracingScene())
364   Возвращает false
367 Если (PlatformRequiresInlineSBTForAsyncGpuTraceHwrtInline(GMaxRHIShaderPlatform))
369   Объявляет — FSceneInterface* Scene = Dispatcher->GetSceneInterface();
370   Если (UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer(*Scene) == nullptr)
372     Возвращает false
376 Возвращает UE::FXRenderingUtils::RayTracing::HasRayTracingScene(*Dispatcher->GetSceneInterface())
```

<a id="sym-402877"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 379 · function

```
void FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

AST · строки 379–432

```
381 Вызывает check(IsAvailable())
382 Вызывает check(Views.Num() > 0)
384 Объявляет — const FSceneView& ReferenceView = Views[0];
385 Объявляет — FSceneInterface* Scene = Dispatcher->GetSceneInterface();
387 Если (UE::FXRenderingUtils::RayTracing::HasRayTracingScene(*Scene))
389   Записывает в TLASSRV значение UE::FXRenderingUtils::RayTracing::GetRayTracingSceneView(RHICmdList, *Scene, ReferenceView)
391   Записывает в InlineRayTracingBindingDataBufferSRV значение UE::FXRenderingUtils::RayTracing::GetInlineRayTracingBindingDataBuffer(*Scene)
393   Записывает в ViewUniformBuffer значение ReferenceView.ViewUniformBuffer
395   Если (!SupportsNiagaraAsyncGpuTraceHwrtInline() && GRHISupportsRayTracingShaders)
397     Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(ShaderPlatform);
398     Объявляет — auto RayGenShader = FNiagaraCollisionRayTraceRG::GetRayTracingShader(ShaderMap, CollisionGroupHash != nullptr);
399     Объявляет — auto ClosestHitShader = ShaderMap->GetShader<FNiagaraCollisionRayTraceCH>().GetRayTracingShader();
400     Объявляет — auto MissShader = ShaderMap->GetShader<FNiagaraCollisionRayTraceMiss>().GetRayTracingShader();
402     Объявляет — uint32 MaxLocalBindingDataSize = 0;
403     Записывает в RayTracingPipelineState значение CreateNiagaraRayTracingPipelineState( ShaderPlatform, RHICmdList, RayGenShader, ClosestHitShader, MissShader, MaxLocalBindingDataSize)
411     Записывает в RayTracingSBT значение UE::FXRenderingUtils::RayTracing::CreateShaderBindingTable(RHICmdList, Scene, MaxLocalBindingDataSize)
415     Объявляет — auto BakeTranslucent = [&](const FRayTracingMeshCommand& MeshCommand) { return (MeshCommand.bIsTranslucent != 0) & 0x1; };
416     Объявляет — auto BakeDefault = [&](const FRayTracingMeshCommand& MeshCommand) { return 0; };
418     Вызывает BindNiagaraRayTracingMeshCommands( RHICmdList, RayTracingSBT, ViewUniformBuffer, UE::FXRenderingUtils::RayTracing::GetVisibleRayTracingShaderBindings(ReferenceView), *UE::FXRenderingUtils::RayTracing::GetRayTracingMeshCommands(Scene), RayTracingPipelineState, BakeDefault)
428 Иначе
430   Вызывает Reset()
```

<a id="sym-402878"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque::__anonceb62d750102

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 415 · function

```
FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque::__anonceb62d750102(const FRayTracingMeshCommand& MeshCommand)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [&]
415 Возвращает (MeshCommand.bIsTranslucent != 0) & 0x1
```

<a id="sym-402879"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque::__anonceb62d750202

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 416 · function

```
FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque::__anonceb62d750202(const FRayTracingMeshCommand& MeshCommand)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [&]
416 Возвращает 0
```

<a id="sym-402880"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IssueTraces

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 434 · function

```
void FNiagaraAsyncGpuTraceProviderHwrt::IssueTraces(FRHICommandList & RHICmdList,const FDispatchRequest & Request,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

AST · строки 434–528

```
436 Вызывает check(IsAvailable())
438 Если (Request.MaxTraceCount == 0)
440   Завершает вызов без значения
443 Вызывает SCOPED_DRAW_EVENT(RHICmdList, NiagaraIssueTracesHwrt)
445 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(ShaderPlatform);
447 Объявляет — FNiagaraCollisionRayTrace::FParameters Params;
449 Записывает в Params.View значение GetShaderBinding(ViewUniformBuffer)
450 Записывает в Params.Scene значение SceneUniformBufferRHI
452 Если (CollisionGroupHash)
454   Записывает в Params.HashTable значение CollisionGroupHash->PrimIdHashTable.SRV
455   Записывает в Params.HashTableSize значение CollisionGroupHash->HashTableSize
456   Записывает в Params.HashToCollisionGroups значение CollisionGroupHash->HashToCollisionGroups.SRV
459 Объявляет — FSceneInterface* Scene = Dispatcher->GetSceneInterface();
460 Записывает в Params.TLAS значение TLASSRV
461 Записывает в Params.Rays значение Request.TracesBuffer->SRV
462 Записывает в Params.RaysOffset значение Request.TracesOffset
463 Записывает в Params.CollisionOutput значение Request.ResultsBuffer->UAV
464 Записывает в Params.CollisionOutputOffset значение Request.ResultsOffset
465 Записывает в Params.MaxRetraces значение Request.MaxRetraceCount
466 Записывает в Params.RayTraceCountsOffset значение Request.TraceCountsOffset
468 Объявляет — FRHIShaderResourceView* NullSRVBinding = GEmptyStructuredBufferWithUAV->ShaderResourceViewRHI.GetReference();
469 Объявляет — bool bValidInlineRaytracingBindingDataBufferFound = InlineRayTracingBindingDataBufferSRV != nullptr;
470 Записывает в Params.RayTracingSceneMetadata значение InlineRayTracingBindingDataBufferSRV ? InlineRayTracingBindingDataBufferSRV : NullSRVBinding
472 Если (SupportsNiagaraAsyncGpuTraceHwrtInline())
474   Вызывает check(bValidInlineRaytracingBindingDataBufferFound || !PlatformRequiresInlineSBTForAsyncGpuTraceHwrtInline(GMaxRHIShaderPlatform))
476   Объявляет — FNiagaraCollisionRayTraceCS::FPermutationDomain PermutationVector;
477   Вызывает PermutationVector.Set<FNiagaraCollisionRayTraceCS::FSupportsCollisionGroups>(CollisionGroupHash != nullptr)
478   Объявляет — TShaderRef<FNiagaraCollisionRayTraceCS> Shader = ShaderMap->GetShader<FNiagaraCollisionRayTraceCS>(PermutationVector);
479   Объявляет — FRHIComputeShader* ShaderRHI = Shader.GetComputeShader();
481   Записывает в Params.RayTraceCounts значение Request.TraceCountsBuffer->SRV
483   Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
484   Вызывает SetShaderParameters(RHICmdList, Shader, ShaderRHI, Params)
487   Вызывает RHICmdList.DispatchComputeShader(FMath::DivideAndRoundUp(Request.MaxTraceCount, FNiagaraCollisionRayTraceCS::DispatchSize), 1, 1)
489   Вызывает UnsetShaderUAVs(RHICmdList, Shader, ShaderRHI)
491 Иначе
491   Если (GRHISupportsRayTracingShaders)
493     Вызывает check(RayTracingPipelineState)
495     Объявляет — TShaderRef<FNiagaraCollisionRayTraceRG> RGShader = FNiagaraCollisionRayTraceRG::GetShader(ShaderMap, CollisionGroupHash != nullptr);
496     Если (FNiagaraCollisionRayTraceRG::SupportsIndirectDispatch())
498       Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
499       Вызывает SetShaderParameters(GlobalResources, RGShader, Params)
503       Вызывает RHICmdList.RayTraceDispatchIndirect( RayTracingPipelineState, RGShader.GetRayTracingShader(), RayTracingSBT, GlobalResources, Request.TraceCountsBuffer->Buffer, Request.TraceCountsOffset * sizeof(uint32))
511     Иначе
513       Записывает в Params.RayTraceCounts значение Request.TraceCountsBuffer->SRV
515       Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
516       Вызывает SetShaderParameters(GlobalResources, RGShader, Params)
518       Вызывает RHICmdList.RayTraceDispatch( RayTracingPipelineState, RGShader.GetRayTracingShader(), RayTracingSBT, GlobalResources, Request.MaxTraceCount, 1 )
```

<a id="sym-402881"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::Reset

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.cpp, строка 530 · function

```
void FNiagaraAsyncGpuTraceProviderHwrt::Reset()
```

AST · строки 530–537

```
532 Записывает в RayTracingPipelineState значение nullptr
533 Записывает в RayTracingSBT значение nullptr
534 Записывает в TLASSRV значение nullptr
535 Записывает в ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>()
536 Записывает в InlineRayTracingBindingDataBufferSRV значение nullptr
```

<a id="sym-402882"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::FNiagaraAsyncGpuTraceProviderHwrt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 17 · prototype

```
FNiagaraAsyncGpuTraceProviderHwrt::FNiagaraAsyncGpuTraceProviderHwrt(EShaderPlatform InShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

[Разбор связанной реализации](symbols-0403.md#sym-402874)

<a id="sym-402883"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IsSupported

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 19 · prototype

```
bool FNiagaraAsyncGpuTraceProviderHwrt::IsSupported()
```

[Разбор связанной реализации](symbols-0403.md#sym-402875)

<a id="sym-402884"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 20 · prototype

```
void FNiagaraAsyncGpuTraceProviderHwrt::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

[Разбор связанной реализации](symbols-0403.md#sym-402877)

<a id="sym-402885"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IsAvailable

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 21 · prototype

```
bool FNiagaraAsyncGpuTraceProviderHwrt::IsAvailable() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402876)

<a id="sym-402886"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::IssueTraces

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 22 · prototype

```
void FNiagaraAsyncGpuTraceProviderHwrt::IssueTraces(FRHICommandList & RHICmdList,const FDispatchRequest & Request,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

[Разбор связанной реализации](symbols-0403.md#sym-402880)

<a id="sym-402887"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::Reset

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 23 · prototype

```
void FNiagaraAsyncGpuTraceProviderHwrt::Reset()
```

[Разбор связанной реализации](symbols-0403.md#sym-402881)

<a id="sym-402888"></a>

## FNiagaraAsyncGpuTraceProviderHwrt::GetType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraAsyncGpuTraceProviderHwrt.h, строка 24 · function

```
EProviderType FNiagaraAsyncGpuTraceProviderHwrt::GetType() const
```

AST · строки 24–24

```
24 Возвращает Type
```

<a id="sym-402889"></a>

## FNiagaraSimpleElement2DArrayAttribute::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 17 · prototype

```
FNiagaraSimpleElement2DArrayAttribute::DECLARE_GLOBAL_SHADER(FNiagaraSimpleElement2DArrayAttribute)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402890"></a>

## FNiagaraSimpleElement2DArrayAttribute::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 18 · prototype

```
FNiagaraSimpleElement2DArrayAttribute::SHADER_USE_PARAMETER_STRUCT(FNiagaraSimpleElement2DArrayAttribute,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402891"></a>

## FNiagaraSimpleElement2DArrayAttribute::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 20 · function

```
bool FNiagaraSimpleElement2DArrayAttribute::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-402892"></a>

## FNiagaraSimpleElement2DArrayAttribute::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 25 · function

```
void FNiagaraSimpleElement2DArrayAttribute::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 25–29

```
27 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
28 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_2DARRAY_ATTRIBUTE_PS"), 1)
```

<a id="sym-402893"></a>

## FBatchedElementNiagara2DArrayAttribute::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 42 · function

```
void FBatchedElementNiagara2DArrayAttribute::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 42–77

```
44 Объявляет — FRHITexture* RHITexture = nullptr;
45 Объявляет — FRHISamplerState* RHISamplerState = nullptr;
46 Если (GetTextureAndSampler != nullptr)
48   Вызывает GetTextureAndSampler(RHITexture, RHISamplerState)
50 Иначе
50   Если ( Texture != nullptr )
52     Записывает в RHITexture значение Texture->TextureRHI
53     Записывает в RHISamplerState значение Texture->SamplerStateRHI
56 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
57 Объявляет — TShaderMapRef<FNiagaraSimpleElement2DArrayAttribute> PixelShader(GetGlobalShaderMap(InFeatureLevel));
59 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
60 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
61 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
62 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
63 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
65 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
66 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
68 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
70 Объявляет — FNiagaraSimpleElement2DArrayAttribute::FParameters PassParameters;
71 Записывает в PassParameters.InAttributeSlices значение AttributeSlices
72 Записывает в PassParameters.InColorWeights значение FMatrix44f(ColorWeights)
73 Записывает в PassParameters.InGamma значение InGamma
74 Записывает в PassParameters.InTexture значение RHITexture ? RHITexture : GWhiteTexture->TextureRHI.GetReference()
75 Записывает в PassParameters.InTextureSampler значение RHISamplerState ? RHISamplerState : TStaticSamplerState<SF_Bilinear>::GetRHI()
76 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters)
```

<a id="sym-402894"></a>

## FNiagaraSimpleElementVolumeAttribute::DECLARE_SHADER_TYPE

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 84 · prototype

```
FNiagaraSimpleElementVolumeAttribute::DECLARE_SHADER_TYPE(FNiagaraSimpleElementVolumeAttribute,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-402895"></a>

## FNiagaraSimpleElementVolumeAttribute::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 85 · prototype

```
FNiagaraSimpleElementVolumeAttribute::SHADER_USE_PARAMETER_STRUCT(FNiagaraSimpleElementVolumeAttribute,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402896"></a>

## FNiagaraSimpleElementVolumeAttribute::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 87 · function

```
bool FNiagaraSimpleElementVolumeAttribute::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-402897"></a>

## FNiagaraSimpleElementVolumeAttribute::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 92 · function

```
void FNiagaraSimpleElementVolumeAttribute::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 92–96

```
94 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
95 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_VOLUME_ATTRIBUTE_PS"), 1)
```

<a id="sym-402898"></a>

## FBatchedElementNiagaraVolumeAttribute::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 112 · function

```
void FBatchedElementNiagaraVolumeAttribute::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 112–157

```
114 Объявляет — FRHITexture* RHITexture = nullptr;
115 Объявляет — FRHISamplerState* RHISamplerState = nullptr;
116 Если (GetTextureAndSampler != nullptr)
118   Вызывает GetTextureAndSampler(RHITexture, RHISamplerState)
120 Иначе
120   Если (Texture != nullptr)
122     Записывает в RHITexture значение Texture->TextureRHI
123     Записывает в RHISamplerState значение Texture->SamplerStateRHI
126 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
127 Объявляет — TShaderMapRef<FNiagaraSimpleElementVolumeAttribute> PixelShader(GetGlobalShaderMap(InFeatureLevel));
129 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
130 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
131 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
132 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
133 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
135 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
136 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
138 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
140 Объявляет — FNiagaraSimpleElementVolumeAttribute::FParameters PassParameters;
141 Записывает в PassParameters.InNumAttributes значение AttributeUVs.Num()
142 Цикл — for (int32 i=0; i < 4; ++i)
144   Объявляет — const FVector3f AttributeUV = AttributeUVs.IsValidIndex(i) ? AttributeUVs[i] : FVector3f::ZeroVector;
145   Объявляет — const int AttributeChannel = AttributeChannels.IsValidIndex(i) ? AttributeChannels[i] : 0;
146   Записывает в PassParameters.InAttributeUVAndChannel[i].X значение AttributeUV.X
147   Записывает в PassParameters.InAttributeUVAndChannel[i].Y значение AttributeUV.Y
148   Записывает в PassParameters.InAttributeUVAndChannel[i].Z значение AttributeUV.Z
149   Вызывает FMemory::Memcpy(&PassParameters.InAttributeUVAndChannel[i].W, &AttributeChannel, sizeof(int32))
151 Записывает в PassParameters.InTileUV значение TileUVs
152 Записывает в PassParameters.InColorWeights значение FMatrix44f(ColorWeights)
153 Записывает в PassParameters.InGamma значение InGamma
154 Записывает в PassParameters.InTexture значение RHITexture ? RHITexture : GWhiteTexture->TextureRHI.GetReference()
155 Записывает в PassParameters.InTextureSampler значение RHISamplerState ? RHISamplerState : TStaticSamplerState<SF_Bilinear>::GetRHI()
156 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters)
```

<a id="sym-402899"></a>

## FNiagaraSimpleElementPS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 163 · prototype

```
FNiagaraSimpleElementPS::DECLARE_GLOBAL_SHADER(FNiagaraSimpleElementPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402900"></a>

## FNiagaraSimpleElementPS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 164 · prototype

```
FNiagaraSimpleElementPS::SHADER_USE_PARAMETER_STRUCT(FNiagaraSimpleElementPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402901"></a>

## FNiagaraSimpleElementPS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 166 · function

```
bool FNiagaraSimpleElementPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–169

```
168 Возвращает true
```

<a id="sym-402902"></a>

## FNiagaraSimpleElementPS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 171 · function

```
void FNiagaraSimpleElementPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 171–175

```
173 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
174 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_SIMPLE_PS"), 1)
```

<a id="sym-402903"></a>

## FBatchedElementNiagaraInvertColorChannel::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 187 · function

```
void FBatchedElementNiagaraInvertColorChannel::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 187–209

```
189 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
190 Объявляет — TShaderMapRef<FNiagaraSimpleElementPS> PixelShader(GetGlobalShaderMap(InFeatureLevel));
192 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
193 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
194 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
195 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
196 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_ALPHA, BO_Subtract, BF_One, BF_DestColor, BO_Subtract, BF_One, BF_DestAlpha>::GetRHI()
198 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
199 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
201 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
203 Объявляет — FNiagaraSimpleElementPS::FParameters PassParameters;
204 Записывает в PassParameters.InColorWeights значение FMatrix44f::Identity
205 Записывает в PassParameters.InGamma значение InGamma
206 Записывает в PassParameters.InTexture значение GWhiteTexture->TextureRHI
207 Записывает в PassParameters.InTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
208 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters)
```

<a id="sym-402904"></a>

## FBatchedElementNiagaraSimple::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraBatchedElements.cpp, строка 211 · function

```
void FBatchedElementNiagaraSimple::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 211–233

```
213 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
214 Объявляет — TShaderMapRef<FNiagaraSimpleElementPS> PixelShader(GetGlobalShaderMap(InFeatureLevel));
216 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
217 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
218 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
219 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
220 Записывает в GraphicsPSOInit.BlendState значение bAlphaBlend ? TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI() : TStaticBlendState<>::GetRHI()
222 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
223 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
225 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
227 Объявляет — FNiagaraSimpleElementPS::FParameters PassParameters;
228 Записывает в PassParameters.InColorWeights значение FMatrix44f(ColorTransform)
229 Записывает в PassParameters.InGamma значение InGamma
230 Записывает в PassParameters.InTexture значение Texture ? Texture->TextureRHI : GWhiteTexture->TextureRHI
231 Записывает в PassParameters.InTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
232 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters)
```

<a id="sym-402905"></a>

## FNiagaraClearCountsIntCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 15 · prototype

```
FNiagaraClearCountsIntCS::DECLARE_GLOBAL_SHADER(FNiagaraClearCountsIntCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402906"></a>

## FNiagaraClearCountsIntCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 16 · prototype

```
FNiagaraClearCountsIntCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearCountsIntCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402907"></a>

## FNiagaraClearCountsIntCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 20 · function

```
void FNiagaraClearCountsIntCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 20–25

```
22 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
23 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_CLEAR_COUNTS_INT_CS"), 1)
24 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402908"></a>

## FNiagaraClearCountsUIntCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 36 · prototype

```
FNiagaraClearCountsUIntCS::DECLARE_GLOBAL_SHADER(FNiagaraClearCountsUIntCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402909"></a>

## FNiagaraClearCountsUIntCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 37 · prototype

```
FNiagaraClearCountsUIntCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearCountsUIntCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402910"></a>

## FNiagaraClearCountsUIntCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 41 · function

```
void FNiagaraClearCountsUIntCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 41–46

```
43 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
44 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_CLEAR_COUNTS_UINT_CS"), 1)
45 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402911"></a>

## NiagaraClearCounts::ClearCountsInt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 58 · function

```
void NiagaraClearCounts::ClearCountsInt(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,TConstArrayView<TPair<uint32,int32>> IndexAndValueArray)
```

AST · строки 58–80

```
60 Объявляет — const int32 NumInts = IndexAndValueArray.Num() * 2;
61 Объявляет — FRDGBufferRef CountsAndValuesBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(int32), NumInts), TEXT("NiagaraClearCountsInt::CountsAndValuesBuffer"));
62 Вызывает GraphBuilder.QueueBufferUpload(CountsAndValuesBuffer, IndexAndValueArray.GetData(), sizeof(int32) * NumInts)
64 Объявляет — TShaderMapRef<FNiagaraClearCountsIntCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
65 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(IndexAndValueArray.Num(), FNiagaraClearCountsIntCS::ThreadGroupSize);
67 Объявляет — FNiagaraClearCountsIntCS::FParameters* Parameters = GraphBuilder.AllocParameters<FNiagaraClearCountsIntCS::FParameters>();
68 Записывает в Parameters->CountBuffer значение UAV
69 Записывает в Parameters->CountsAndValuesBuffer значение GraphBuilder.CreateSRV(CountsAndValuesBuffer, PF_R32_SINT)
70 Записывает в Parameters->NumCounts значение IndexAndValueArray.Num()
72 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraClearCountsInt"), ERDGPassFlags::Compute, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1) )
```

<a id="sym-402912"></a>

## NiagaraClearCounts::ClearCountsUInt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 82 · function

```
void NiagaraClearCounts::ClearCountsUInt(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,TConstArrayView<TPair<uint32,uint32>> IndexAndValueArray)
```

AST · строки 82–104

```
84 Объявляет — const int32 NumInts = IndexAndValueArray.Num() * 2;
85 Объявляет — FRDGBufferRef CountsAndValuesBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(int32), NumInts), TEXT("NiagaraClearCountsInt::CountsAndValuesBuffer"));
86 Вызывает GraphBuilder.QueueBufferUpload(CountsAndValuesBuffer, IndexAndValueArray.GetData(), sizeof(int32) * NumInts)
88 Объявляет — TShaderMapRef<FNiagaraClearCountsUIntCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
89 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(IndexAndValueArray.Num(), FNiagaraClearCountsUIntCS::ThreadGroupSize);
91 Объявляет — FNiagaraClearCountsUIntCS::FParameters* Parameters = GraphBuilder.AllocParameters<FNiagaraClearCountsUIntCS::FParameters>();
92 Записывает в Parameters->CountBuffer значение UAV
93 Записывает в Parameters->CountsAndValuesBuffer значение GraphBuilder.CreateSRV(CountsAndValuesBuffer, PF_R32_UINT)
94 Записывает в Parameters->NumCounts значение IndexAndValueArray.Num()
96 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraClearCountsUInt"), ERDGPassFlags::Compute, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1) )
```

<a id="sym-402913"></a>

## FNiagaraClearCountsIntCS_Legacy::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 110 · prototype

```
FNiagaraClearCountsIntCS_Legacy::DECLARE_GLOBAL_SHADER(FNiagaraClearCountsIntCS_Legacy)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402914"></a>

## FNiagaraClearCountsIntCS_Legacy::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 111 · prototype

```
FNiagaraClearCountsIntCS_Legacy::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearCountsIntCS_Legacy,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402915"></a>

## FNiagaraClearCountsIntCS_Legacy::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 115 · function

```
void FNiagaraClearCountsIntCS_Legacy::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 115–120

```
117 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
118 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_CLEAR_COUNTS_INT_CS"), 1)
119 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402916"></a>

## FNiagaraClearCountsUIntCS_Legacy::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 131 · prototype

```
FNiagaraClearCountsUIntCS_Legacy::DECLARE_GLOBAL_SHADER(FNiagaraClearCountsUIntCS_Legacy)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402917"></a>

## FNiagaraClearCountsUIntCS_Legacy::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 132 · prototype

```
FNiagaraClearCountsUIntCS_Legacy::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearCountsUIntCS_Legacy,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402918"></a>

## FNiagaraClearCountsUIntCS_Legacy::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 136 · function

```
void FNiagaraClearCountsUIntCS_Legacy::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 136–141

```
138 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
139 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_CLEAR_COUNTS_UINT_CS"), 1)
140 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402919"></a>

## NiagaraClearCounts::ClearCountsInt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 153 · function

```
void NiagaraClearCounts::ClearCountsInt(FRHICommandList & RHICmdList,FRHIUnorderedAccessView * UAV,TConstArrayView<TPair<uint32,int32>> IndexAndValueArray)
```

AST · строки 153–182

```
155 Вызывает check(UAV != nullptr)
156 Вызывает check(IndexAndValueArray.Num() > 0)
158 Объявляет — FReadBuffer IndexAndValueBuffer;
159 Вызывает IndexAndValueBuffer.Initialize(RHICmdList, TEXT("NiagaraClearCounts"), sizeof(int32), IndexAndValueArray.Num() * 2, PF_R32_SINT)
161 Объявляет — const uint32 BufferSize = IndexAndValueArray.Num() * sizeof(int32) * 2;
162 Объявляет — void* GPUMemory = RHICmdList.LockBuffer(IndexAndValueBuffer.Buffer, 0, BufferSize, RLM_WriteOnly);
163 Вызывает FMemory::Memcpy(GPUMemory, IndexAndValueArray.GetData(), BufferSize)
164 Вызывает RHICmdList.UnlockBuffer(IndexAndValueBuffer.Buffer)
167 Объявляет — FNiagaraClearCountsIntCS_Legacy::FParameters ShaderParameters;
168 Записывает в ShaderParameters.CountBuffer значение UAV
169 Записывает в ShaderParameters.CountsAndValuesBuffer значение IndexAndValueBuffer.SRV
170 Записывает в ShaderParameters.NumCounts значение IndexAndValueArray.Num()
172 Объявляет — TShaderMapRef<FNiagaraClearCountsIntCS_Legacy> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
173 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
174 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(IndexAndValueArray.Num(), FNiagaraClearCountsIntCS_Legacy::ThreadGroupSize);
176 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
177 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
178 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ShaderRHI, ShaderParameters)
179 Вызывает RHICmdList.DispatchComputeShader(NumThreadGroups, 1, 1)
180 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ShaderRHI)
181 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
```

<a id="sym-402920"></a>

## NiagaraClearCounts::ClearCountsUInt

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraClearCounts.cpp, строка 184 · function

```
void NiagaraClearCounts::ClearCountsUInt(FRHICommandList & RHICmdList,FRHIUnorderedAccessView * UAV,TConstArrayView<TPair<uint32,uint32>> IndexAndValueArray)
```

AST · строки 184–213

```
186 Вызывает check(UAV != nullptr)
187 Вызывает check(IndexAndValueArray.Num() > 0)
189 Объявляет — FReadBuffer IndexAndValueBuffer;
190 Вызывает IndexAndValueBuffer.Initialize(RHICmdList, TEXT("NiagaraClearCounts"), sizeof(int32), IndexAndValueArray.Num() * 2, PF_R32_UINT)
192 Объявляет — const uint32 BufferSize = IndexAndValueArray.Num() * sizeof(int32) * 2;
193 Объявляет — void* GPUMemory = RHICmdList.LockBuffer(IndexAndValueBuffer.Buffer, 0, BufferSize, RLM_WriteOnly);
194 Вызывает FMemory::Memcpy(GPUMemory, IndexAndValueArray.GetData(), BufferSize)
195 Вызывает RHICmdList.UnlockBuffer(IndexAndValueBuffer.Buffer)
198 Объявляет — FNiagaraClearCountsUIntCS_Legacy::FParameters ShaderParameters;
199 Записывает в ShaderParameters.CountBuffer значение UAV
200 Записывает в ShaderParameters.CountsAndValuesBuffer значение IndexAndValueBuffer.SRV
201 Записывает в ShaderParameters.NumCounts значение IndexAndValueArray.Num()
203 Объявляет — TShaderMapRef<FNiagaraClearCountsUIntCS_Legacy> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
204 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
205 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(IndexAndValueArray.Num(), FNiagaraClearCountsUIntCS_Legacy::ThreadGroupSize);
207 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
208 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
209 Вызывает SetShaderParameters(RHICmdList, ComputeShader, ShaderRHI, ShaderParameters)
210 Вызывает RHICmdList.DispatchComputeShader(NumThreadGroups, 1, 1)
211 Вызывает UnsetShaderUAVs(RHICmdList, ComputeShader, ShaderRHI)
212 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
```

<a id="sym-402921"></a>

## NiagaraDebugShaders::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 47 · function

```
bool NiagaraDebugShaders::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 47–51

```
49 Объявляет — const bool bTargetIsEditor = EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData);
50 Возвращает (bTargetIsEditor && NIAGARA_COMPUTEDEBUG_ENABLED_IN_EDITOR) || (!bTargetIsEditor && NIAGARA_COMPUTEDEBUG_ENABLED_IN_COOKED)
```

<a id="sym-402922"></a>

## FNiagaraVisualizeTexturePS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 58 · prototype

```
FNiagaraVisualizeTexturePS::DECLARE_GLOBAL_SHADER(FNiagaraVisualizeTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402923"></a>

## FNiagaraVisualizeTexturePS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 59 · prototype

```
FNiagaraVisualizeTexturePS::SHADER_USE_PARAMETER_STRUCT(FNiagaraVisualizeTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402924"></a>

## FNiagaraVisualizeTexturePS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 66 · function

```
bool FNiagaraVisualizeTexturePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат NiagaraDebugShaders::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает NiagaraDebugShaders::ShouldCompilePermutation(Parameters)
```

<a id="sym-402925"></a>

## FNiagaraClearUAVCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 98 · prototype

```
FNiagaraClearUAVCS::DECLARE_GLOBAL_SHADER(FNiagaraClearUAVCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402926"></a>

## FNiagaraClearUAVCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 99 · prototype

```
FNiagaraClearUAVCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraClearUAVCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402927"></a>

## FNiagaraClearUAVCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 103 · function

```
void FNiagaraClearUAVCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 103–108

```
105 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
106 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DEBUGDRAW_CLEARUAV_UINT_CS"), 1)
107 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402928"></a>

## FNiagaraDebugDrawLineVS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 123 · prototype

```
FNiagaraDebugDrawLineVS::DECLARE_GLOBAL_SHADER(FNiagaraDebugDrawLineVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402929"></a>

## FNiagaraDebugDrawLineVS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 124 · prototype

```
FNiagaraDebugDrawLineVS::SHADER_USE_PARAMETER_STRUCT(FNiagaraDebugDrawLineVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402930"></a>

## FNiagaraDebugDrawLineVS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 126 · function

```
bool FNiagaraDebugDrawLineVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат NiagaraDebugShaders::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает NiagaraDebugShaders::ShouldCompilePermutation(Parameters)
```

<a id="sym-402931"></a>

## FNiagaraDebugDrawLineVS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 131 · function

```
void FNiagaraDebugDrawLineVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 131–135

```
133 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
134 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DEBUGDRAW_DRAWLINE_VS"), 1)
```

<a id="sym-402932"></a>

## FNiagaraDebugDrawLinePS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 145 · prototype

```
FNiagaraDebugDrawLinePS::DECLARE_GLOBAL_SHADER(FNiagaraDebugDrawLinePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402933"></a>

## FNiagaraDebugDrawLinePS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 146 · prototype

```
FNiagaraDebugDrawLinePS::SHADER_USE_PARAMETER_STRUCT(FNiagaraDebugDrawLinePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402934"></a>

## FNiagaraDebugDrawLinePS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 148 · function

```
bool FNiagaraDebugDrawLinePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат NiagaraDebugShaders::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает NiagaraDebugShaders::ShouldCompilePermutation(Parameters)
```

<a id="sym-402935"></a>

## FNiagaraDebugDrawLinePS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 153 · function

```
void FNiagaraDebugDrawLinePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 153–157

```
155 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
156 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DEBUGDRAW_DRAWLINE_PS"), 1)
```

<a id="sym-402936"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 173 · prototype

```
FNiagaraDebugDrawLineParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FNiagaraDebugDrawLineVS::FParameters,VSParameters)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-402937"></a>

## NiagaraDebugShaders::ClearUAV

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 189 · function

```
void NiagaraDebugShaders::ClearUAV(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,FUintVector4 ClearValues,uint32 UIntsToSet)
```

AST · строки 189–210

```
191 Вызывает check(UIntsToSet > 0)
192 Вызывает check(UAV != nullptr)
194 Объявляет — TShaderMapRef<FNiagaraClearUAVCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
195 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(UIntsToSet, FNiagaraClearUAVCS::ThreadGroupSize);
197 Объявляет — FNiagaraClearUAVCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FNiagaraClearUAVCS::FParameters>();
198 Записывает в PassParameters->BufferToClear значение UAV
199 Записывает в PassParameters->ClearValue значение ClearValues
200 Записывает в PassParameters->ClearSize значение UIntsToSet
202 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraDebugShaders::ClearUAV"), ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(NumThreadGroups, 1, 1) )
```

<a id="sym-402938"></a>

## NiagaraDebugShaders::DrawDebugLines

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 212 · function

```
void NiagaraDebugShaders::DrawDebugLines(class FRDGBuilder & GraphBuilder,const class FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth,const uint32 LineInstanceCount,FRDGBufferRef LineBuffer)
```

AST · строки 212–264

```
217 Объявляет — const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
219 Объявляет — TOptionalShaderMapRef<FNiagaraDebugDrawLineVS> VertexShader(ShaderMap);
220 Объявляет — TOptionalShaderMapRef<FNiagaraDebugDrawLinePS> PixelShader(ShaderMap);
221 Если (VertexShader.IsNull() || PixelShader.IsNull())
223   Завершает вызов без значения
226 Объявляет — const FIntRect ViewRect = UE::FXRenderingUtils::GetRawViewRectUnsafe(View);
228 Объявляет — FNiagaraDebugDrawLineParameters* PassParameters = GraphBuilder.AllocParameters<FNiagaraDebugDrawLineParameters>();
229 Записывает в PassParameters->VSParameters.View значение View.ViewUniformBuffer
230 Записывает в PassParameters->VSParameters.GpuLineBuffer значение GraphBuilder.CreateSRV(LineBuffer, PF_R32_UINT)
232 Записывает в PassParameters->PSParameters.OutputInvResolution значение FVector2f(1.0f / View.UnscaledViewRect.Width(), 1.0f / View.UnconstrainedViewRect.Height())
233 Записывает в PassParameters->PSParameters.OriginalViewRectMin значение FVector2f(ViewRect.Min)
234 Записывает в PassParameters->PSParameters.OriginalViewSize значение FVector2f(ViewRect.Width(), ViewRect.Height())
235 Записывает в PassParameters->PSParameters.OriginalBufferInvSize значение FVector2f(1.f / SceneDepth->Desc.Extent.X, 1.f / SceneDepth->Desc.Extent.Y)
236 Записывает в PassParameters->PSParameters.OccludedColorScale значение GNiagaraGpuComputeDebug_OccludedLineColorScale
237 Записывает в PassParameters->PSParameters.DepthTexture значение SceneDepth
238 Записывает в PassParameters->PSParameters.DepthSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
239 Записывает в PassParameters->PSParameters.RenderTargets[0] значение FRenderTargetBinding(SceneColor, ERenderTargetLoadAction::ELoad)
241 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("NiagaraDrawDebugLines"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, LineInstanceCount, PassParameters, ViewRect=View.UnscaledViewRect](FRHICommandListImmediate& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI(); // Premultiplied-alpha composition GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_LineList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VSParameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PSParameters); RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); RHICmdList.DrawPrimitive(0, 2, LineInstanceCount); } )
```

<a id="sym-402939"></a>

## NiagaraDebugShaders::DrawDebugLines::__anona52af4fd0102

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 246 · function

```
NiagaraDebugShaders::DrawDebugLines::__anona52af4fd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 246–262

```
245 Захват лямбды — [VertexShader, PixelShader, LineInstanceCount, PassParameters, ViewRect=View.UnscaledViewRect]
247 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
248 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
249 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
250 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
251 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
252 Записывает в GraphicsPSOInit.PrimitiveType значение PT_LineList
253 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
254 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
255 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
256 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
258 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VSParameters)
259 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PSParameters)
260 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
261 Вызывает RHICmdList.DrawPrimitive(0, 2, LineInstanceCount)
```

<a id="sym-402940"></a>

## NiagaraDebugShaders::DrawDebugLines

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 266 · function

```
void NiagaraDebugShaders::DrawDebugLines(FRDGBuilder & GraphBuilder,const FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth,FRDGBufferRef ArgsBuffer,FRDGBufferRef LineBuffer)
```

AST · строки 266–317

```
268 Объявляет — const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
270 Объявляет — TOptionalShaderMapRef<FNiagaraDebugDrawLineVS> VertexShader(ShaderMap);
271 Объявляет — TOptionalShaderMapRef<FNiagaraDebugDrawLinePS> PixelShader(ShaderMap);
272 Если (VertexShader.IsNull() || PixelShader.IsNull())
274   Завершает вызов без значения
277 Объявляет — const FIntRect ViewRect = UE::FXRenderingUtils::GetRawViewRectUnsafe(View);
279 Объявляет — FNiagaraDebugDrawLineIndirectParameters* PassParameters = GraphBuilder.AllocParameters<FNiagaraDebugDrawLineIndirectParameters>();
280 Записывает в PassParameters->AccessIndirectDrawArgsBuffer значение ArgsBuffer
282 Записывает в PassParameters->VSParameters.View значение View.ViewUniformBuffer
283 Записывает в PassParameters->VSParameters.GpuLineBuffer значение GraphBuilder.CreateSRV(LineBuffer, PF_R32_UINT)
285 Записывает в PassParameters->PSParameters.OutputInvResolution значение FVector2f(1.0f / View.UnscaledViewRect.Width(), 1.0f / View.UnconstrainedViewRect.Height())
286 Записывает в PassParameters->PSParameters.OriginalViewRectMin значение FVector2f(ViewRect.Min)
287 Записывает в PassParameters->PSParameters.OriginalViewSize значение FVector2f(ViewRect.Width(), ViewRect.Height())
288 Записывает в PassParameters->PSParameters.OriginalBufferInvSize значение FVector2f(1.f / SceneDepth->Desc.Extent.X, 1.f / SceneDepth->Desc.Extent.Y)
289 Записывает в PassParameters->PSParameters.OccludedColorScale значение GNiagaraGpuComputeDebug_OccludedLineColorScale
290 Записывает в PassParameters->PSParameters.DepthTexture значение SceneDepth
291 Записывает в PassParameters->PSParameters.DepthSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
292 Записывает в PassParameters->PSParameters.RenderTargets[0] значение FRenderTargetBinding(SceneColor, ERenderTargetLoadAction::ELoad)
294 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("NiagaraDrawDebugLines"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, ArgsBuffer, PassParameters, ViewRect=View.UnscaledViewRect](FRHICommandListImmediate& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI(); // Premultiplied-alpha composition GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_LineList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VSParameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PSParameters); RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); RHICmdList.DrawPrimitiveIndirect(ArgsBuffer->GetIndirectRHICallBuffer(), 0); } )
```

<a id="sym-402941"></a>

## NiagaraDebugShaders::DrawDebugLines::__anona52af4fd0202

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 299 · function

```
NiagaraDebugShaders::DrawDebugLines::__anona52af4fd0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 299–315

```
298 Захват лямбды — [VertexShader, PixelShader, ArgsBuffer, PassParameters, ViewRect=View.UnscaledViewRect]
300 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
301 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
302 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
303 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
304 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
305 Записывает в GraphicsPSOInit.PrimitiveType значение PT_LineList
306 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
307 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
308 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
309 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
311 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VSParameters)
312 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PSParameters)
313 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
314 Вызывает RHICmdList.DrawPrimitiveIndirect(ArgsBuffer->GetIndirectRHICallBuffer(), 0)
```

<a id="sym-402942"></a>

## NiagaraDebugShaders::VisualizeTexture

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 319 · function

```
void NiagaraDebugShaders::VisualizeTexture(class FRDGBuilder & GraphBuilder,const FSceneView & View,const FScreenPassRenderTarget & Output,const FIntPoint & Location,const int32 & DisplayHeight,const FIntVector4 & InAttributesToVisualize,FRDGTextureRef Texture,const FIntVector4 & NumTextureAttributes,uint32 TickCounter,const FVector2D & PreviewDisplayRange)
```

AST · строки 319–489

```
326 Объявляет — FIntVector TextureSize = Texture->Desc.GetSize();
327 Если (NumTextureAttributes.X > 0)
329   Вызывает check(NumTextureAttributes.Y > 0)
330   Обновляет TextureSize.X операцией /= с NumTextureAttributes.X
331   Обновляет TextureSize.Y операцией /= с NumTextureAttributes.Y
335 Объявляет — int32 NumAttributesToVisualizeValue = 0;
336 Объявляет — FIntVector4 AttributesToVisualize = InAttributesToVisualize;
337 Цикл — for (NumAttributesToVisualizeValue = 0; NumAttributesToVisualizeValue < 4; ++NumAttributesToVisualizeValue)
339   Если (AttributesToVisualize[NumAttributesToVisualizeValue] == INDEX_NONE)
341     Выходит из ближайшего цикла или switch — break;
345 Если (NumAttributesToVisualizeValue == 4)
347   Выбор ветви — switch (GNiagaraGpuComputeDebug_FourComponentMode)
350     Ветка default
351     Ветка 0
352       Записывает в AttributesToVisualize[3] значение INDEX_NONE
353       Записывает в NumAttributesToVisualizeValue значение 3
354       Выходит из ближайшего цикла или switch — break;
357     Ветка 1
358       Записывает в AttributesToVisualize[0] значение AttributesToVisualize[3]
359       Записывает в AttributesToVisualize[1] значение INDEX_NONE
360       Записывает в AttributesToVisualize[2] значение INDEX_NONE
361       Записывает в AttributesToVisualize[3] значение INDEX_NONE
362       Записывает в NumAttributesToVisualizeValue значение 1
363       Выходит из ближайшего цикла или switch — break;
368 Объявляет — FNiagaraVisualizeTexturePS::FPermutationDomain PermutationVector;
369 Если (Texture->Desc.Dimension == ETextureDimension::Texture2D)
371   Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FTextureType>(0)
373 Иначе
373   Если (Texture->Desc.Dimension == ETextureDimension::Texture2DArray)
375     Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FTextureType>(1)
376     Записывает в TextureSize.Z значение NumAttributesToVisualizeValue == 0 ? Texture->Desc.ArraySize : 1
378   Иначе
378     Если (Texture->Desc.Dimension == ETextureDimension::Texture3D)
380       Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FTextureType>(2)
382     Иначе
382       Если (Texture->Desc.Dimension == ETextureDimension::TextureCube)
384         Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FTextureType>(3)
385         Обновляет TextureSize.X операцией *= с 3
387       Иначе
390         Завершает вызов без значения
393 Выбор ветви — switch (Texture->Desc.Format)
395   Ветка PF_R32_UINT
396   Ветка PF_R32_SINT
397   Ветка PF_R16_UINT
398   Ветка PF_R16_SINT
399   Ветка PF_R16G16B16A16_UINT
400   Ветка PF_R16G16B16A16_SINT
401     Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FIntegerTexture>(true)
402     Выходит из ближайшего цикла или switch — break;
403   Ветка default
404     Вызывает PermutationVector.Set<FNiagaraVisualizeTexturePS::FIntegerTexture>(false)
405     Выходит из ближайшего цикла или switch — break;
408 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
409 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
410 Объявляет — TOptionalShaderMapRef<FNiagaraVisualizeTexturePS> PixelShader(ShaderMap, PermutationVector);
411 Если (PixelShader.IsNull())
413   Завершает вызов без значения
416 Объявляет — FIntPoint DisplaySize(TextureSize.X, TextureSize.Y);
417 Если (DisplayHeight > 0)
419   Записывает в DisplaySize.Y значение DisplayHeight
420   Записывает в DisplaySize.X значение int32(float(TextureSize.X) * (float(DisplaySize.Y) / float(TextureSize.Y)))
424 Объявляет — const FIntPoint RenderTargetSize = View.Family->RenderTarget->GetSizeXY();
426 Объявляет — const int32 AvailableWidth = RenderTargetSize.X - Location.X;
427 Объявляет — const int32 SlicesWidth = FMath::Clamp(FMath::DivideAndRoundUp(AvailableWidth, DisplaySize.X + 1), 1, TextureSize.Z);
429 Объявляет — const FVector2D::FReal DisplayScale = (PreviewDisplayRange.Y > PreviewDisplayRange.X) ? (1.0f / (PreviewDisplayRange.Y - PreviewDisplayRange.X)) : 1.0f;
430 Объявляет — const FVector4f PerChannelScale(DisplayScale, DisplayScale, DisplayScale, DisplayScale);
431 Объявляет — const FVector4f PerChannelBias(-PreviewDisplayRange.X, -PreviewDisplayRange.X, -PreviewDisplayRange.X, -PreviewDisplayRange.X);
433 Цикл — for (int32 iSlice = 0; iSlice < SlicesWidth; ++iSlice)
435   Объявляет — FNiagaraVisualizeTexturePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FNiagaraVisualizeTexturePS::FParameters>();
436   Записывает в PassParameters->NumTextureAttributes значение NumTextureAttributes
437   Записывает в PassParameters->NumAttributesToVisualize значение NumAttributesToVisualizeValue
438   Записывает в PassParameters->AttributesToVisualize значение AttributesToVisualize
439   Записывает в PassParameters->TextureDimensions значение TextureSize
440   Записывает в PassParameters->PerChannelScale значение PerChannelScale
441   Записывает в PassParameters->PerChannelBias значение PerChannelBias
442   Записывает в PassParameters->DebugFlags значение GNiagaraGpuComputeDebug_ShowNaNInf != 0 ? 1 : 0
443   Записывает в PassParameters->TickCounter значение TickCounter
444   Записывает в PassParameters->TextureSlice значение iSlice
445   Записывает в PassParameters->Texture2DObject значение Texture
446   Записывает в PassParameters->Texture2DArrayObject значение Texture
447   Записывает в PassParameters->Texture3DObject значение Texture
448   Записывает в PassParameters->TextureCubeObject значение Texture
449   Записывает в PassParameters->TextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
450   Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
452   Объявляет — const float OffsetX = float(iSlice) * DisplaySize.X + 1;
454   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("NiagaraVisualizeTexture"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, Location=FIntPoint(Location.X+OffsetX, Location.Y), DisplaySize, TextureSize, RenderTargetSize](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, RenderTargetSize.X, RenderTargetSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer"); RendererModule->DrawRectangle( RHICmdList, Location.X, Location.Y, // Dest X, Y DisplaySize.X, DisplaySize.Y, // Dest Width, Height 0.0f, 0.0f, // Source U, V TextureSize.X, TextureSize.Y, // Source USize, VSize RenderTargetSize, // TargetSize FIntPoint(TextureSize.X, TextureSize.Y), // Source texture size VertexShader, EDRF_Default); } )
```

<a id="sym-402943"></a>

## NiagaraDebugShaders::VisualizeTexture::__anona52af4fd0302

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDebugShaders.cpp, строка 459 · function

```
NiagaraDebugShaders::VisualizeTexture::__anona52af4fd0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 459–486

```
458 Захват лямбды — [VertexShader, PixelShader, PassParameters, Location=FIntPoint(Location.X+OffsetX, Location.Y), DisplaySize, TextureSize, RenderTargetSize]
460 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, RenderTargetSize.X, RenderTargetSize.Y, 1.0f)
462 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
463 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
464 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
465 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
466 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
467 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
468 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
469 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
470 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
471 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
473 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
475 Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
476 Вызывает RendererModule->DrawRectangle( RHICmdList, Location.X, Location.Y, // Dest X, Y DisplaySize.X, DisplaySize.Y, // Dest Width, Height 0.0f, 0.0f, // Source U, V TextureSize.X, TextureSize.Y, // Source USize, VSize RenderTargetSize, // TargetSize FIntPoint(TextureSize.X, TextureSize.Y), // Source texture size VertexShader, EDRF_Default)
```

<a id="sym-402944"></a>

## FNiagaraDistanceFieldHelper::SetGlobalDistanceFieldParameters

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraDistanceFieldHelper.cpp, строка 8 · function

```
void FNiagaraDistanceFieldHelper::SetGlobalDistanceFieldParameters(const FGlobalDistanceFieldParameterData * OptionalParameterData,FGlobalDistanceFieldParameters2 & ShaderParameters)
```

AST · строки 8–69

```
10 Если (OptionalParameterData != nullptr)
12   Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTexture значение OrBlack3DIfNull(OptionalParameterData->PageAtlasTexture)
13   Записывает в ShaderParameters.GlobalDistanceFieldCoverageAtlasTexture значение OrBlack3DIfNull(OptionalParameterData->CoverageAtlasTexture)
14   Записывает в ShaderParameters.GlobalDistanceFieldPageTableTexture значение OrBlack3DUintIfNull(OptionalParameterData->PageTableTexture)
15   Записывает в ShaderParameters.GlobalDistanceFieldMipTexture значение OrBlack3DIfNull(OptionalParameterData->MipTexture)
17   Цикл — for (int32 Index = 0; Index < GlobalDistanceField::MaxClipmaps; Index++)
19     Записывает в ShaderParameters.GlobalVolumeTranslatedCenterAndExtent[Index] значение OptionalParameterData->TranslatedCenterAndExtent[Index]
20     Записывает в ShaderParameters.GlobalVolumeTranslatedWorldToUVAddAndMul[Index] значение OptionalParameterData->TranslatedWorldToUVAddAndMul[Index]
21     Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVScale[Index] значение OptionalParameterData->MipTranslatedWorldToUVScale[Index]
22     Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVBias[Index] значение OptionalParameterData->MipTranslatedWorldToUVBias[Index]
25   Записывает в ShaderParameters.GlobalDistanceFieldMipFactor значение OptionalParameterData->MipFactor
26   Записывает в ShaderParameters.GlobalDistanceFieldMipTransition значение OptionalParameterData->MipTransition
27   Записывает в ShaderParameters.GlobalDistanceFieldClipmapSizeInPages значение OptionalParameterData->ClipmapSizeInPages
28   Записывает в ShaderParameters.GlobalDistanceFieldInvPageAtlasSize значение (FVector3f)OptionalParameterData->InvPageAtlasSize
29   Записывает в ShaderParameters.GlobalDistanceFieldInvCoverageAtlasSize значение (FVector3f)OptionalParameterData->InvCoverageAtlasSize
30   Записывает в ShaderParameters.GlobalVolumeDimension значение OptionalParameterData->GlobalDFResolution
31   Записывает в ShaderParameters.GlobalVolumeTexelSize значение FMath::IsNearlyZero(OptionalParameterData->GlobalDFResolution) ? 0.0f : 1.0f / OptionalParameterData->GlobalDFResolution
32   Записывает в ShaderParameters.MaxGlobalDFAOConeDistance значение OptionalParameterData->MaxDFAOConeDistance
33   Записывает в ShaderParameters.NumGlobalSDFClipmaps значение OptionalParameterData->NumGlobalSDFClipmaps
35 Иначе
37   Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTexture значение GBlackVolumeTexture->TextureRHI
38   Записывает в ShaderParameters.GlobalDistanceFieldCoverageAtlasTexture значение GBlackVolumeTexture->TextureRHI
39   Записывает в ShaderParameters.GlobalDistanceFieldPageTableTexture значение GBlackUintVolumeTexture->TextureRHI
40   Записывает в ShaderParameters.GlobalDistanceFieldMipTexture значение GBlackVolumeTexture->TextureRHI
42   Цикл — for (int32 Index = 0; Index < GlobalDistanceField::MaxClipmaps; Index++)
44     Записывает в ShaderParameters.GlobalVolumeTranslatedCenterAndExtent[Index] значение FVector4f::Zero()
45     Записывает в ShaderParameters.GlobalVolumeTranslatedWorldToUVAddAndMul[Index] значение FVector4f::Zero()
46     Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVScale[Index] значение FVector4f::Zero()
47     Записывает в ShaderParameters.GlobalDistanceFieldMipTranslatedWorldToUVBias[Index] значение FVector4f::Zero()
50   Записывает в ShaderParameters.GlobalDistanceFieldMipFactor значение 0.0f
51   Записывает в ShaderParameters.GlobalDistanceFieldMipTransition значение 0.0f
52   Записывает в ShaderParameters.GlobalDistanceFieldClipmapSizeInPages значение 0
53   Записывает в ShaderParameters.GlobalDistanceFieldInvPageAtlasSize значение FVector3f::ZeroVector
54   Записывает в ShaderParameters.GlobalDistanceFieldInvCoverageAtlasSize значение FVector3f::ZeroVector
55   Записывает в ShaderParameters.GlobalVolumeDimension значение 0.0f
56   Записывает в ShaderParameters.GlobalVolumeTexelSize значение 0.0f
57   Записывает в ShaderParameters.MaxGlobalDFAOConeDistance значение 0.0f
58   Записывает в ShaderParameters.NumGlobalSDFClipmaps значение 0
61 Записывает в ShaderParameters.CoveredExpandSurfaceScale значение 0.0f
62 Записывает в ShaderParameters.NotCoveredExpandSurfaceScale значение 0.0f
63 Записывает в ShaderParameters.NotCoveredMinStepScale значение 0.0f
64 Записывает в ShaderParameters.DitheredTransparencyStepThreshold значение 0.0f
65 Записывает в ShaderParameters.DitheredTransparencyTraceThreshold значение 0.0f
66 Записывает в ShaderParameters.GlobalDistanceFieldCoverageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
67 Записывает в ShaderParameters.GlobalDistanceFieldPageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
68 Записывает в ShaderParameters.GlobalDistanceFieldMipTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
```

<a id="sym-402945"></a>

## FNiagaraUpdateMeshGPUSceneInstancesCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGPUSceneUtils.cpp, строка 14 · prototype

```
FNiagaraUpdateMeshGPUSceneInstancesCS::DECLARE_GLOBAL_SHADER(FNiagaraUpdateMeshGPUSceneInstancesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402946"></a>

## FNiagaraUpdateMeshGPUSceneInstancesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGPUSceneUtils.cpp, строка 15 · prototype

```
FNiagaraUpdateMeshGPUSceneInstancesCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraUpdateMeshGPUSceneInstancesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402947"></a>

## FNiagaraUpdateMeshGPUSceneInstancesCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGPUSceneUtils.cpp, строка 22 · function

```
bool FNiagaraUpdateMeshGPUSceneInstancesCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат UseGPUScene с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UseGPUScene(Parameters.Platform)
```

<a id="sym-402948"></a>

## FNiagaraUpdateMeshGPUSceneInstancesCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGPUSceneUtils.cpp, строка 27 · function

```
void FNiagaraUpdateMeshGPUSceneInstancesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 27–33

```
29 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
31 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
32 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-402949"></a>

## FNiagaraGPUSceneUtils::AddUpdateMeshParticleInstancesPass

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGPUSceneUtils.cpp, строка 38 · function

```
void FNiagaraGPUSceneUtils::AddUpdateMeshParticleInstancesPass(FRDGBuilder & GraphBuilder,FUpdateMeshParticleInstancesParams & Params,ERHIFeatureLevel::Type FeatureLevel,bool bPreciseMotionVectors)
```

AST · строки 38–57

```
45 Объявляет — FNiagaraUpdateMeshGPUSceneInstancesCS::FPermutationDomain PermutationVector;
46 Вызывает PermutationVector.Set<FNiagaraUpdateMeshGPUSceneInstancesCS::FPreciseMotionVectors>(bPreciseMotionVectors)
48 Объявляет — TShaderMapRef<FNiagaraUpdateMeshGPUSceneInstancesCS> UpdateMeshInstancesCS(GetGlobalShaderMap(FeatureLevel), PermutationVector);
50 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Niagara.UpdateMeshParticleInstances (%u Instances)", Params.ParticleCount), UpdateMeshInstancesCS, &Params, FComputeShaderUtils::GetGroupCountWrapped(Params.ParticleCount, FNiagaraUpdateMeshGPUSceneInstancesCS::ThreadGroupSize) )
```

<a id="sym-402950"></a>

## FNiagaraGenerateMipsCS::SHADER_PARAMETER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGenerateMips.cpp, строка 24 · function

```
FParameters, FNiagaraGenerateMipsCS::SHADER_PARAMETER(FVector2f,SrcTexelSize)
```

Границы Ctags · строки 24–37

```
35 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
36 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-402951"></a>

## NiagaraGenerateMips::GenerateMips

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraGenerateMips.cpp, строка 42 · function

```
void NiagaraGenerateMips::GenerateMips(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGTexture,ENiagaraMipMapGenerationType GenType)
```

AST · строки 42–91

```
44 Вызывает RDG_RHI_EVENT_SCOPE(GraphBuilder, NiagaraGenerateMips)
46 Объявляет — const FRDGTextureDesc& TextureDesc = RDGTexture->Desc;
47 Вызывает check(TextureDesc.Dimension == ETextureDimension::Texture2D)
50 Объявляет — bool bMipsSRGB = EnumHasAnyFlags(TextureDesc.Flags, TexCreate_SRGB);
51 Ветка препроцессора — #if PLATFORM_ANDROID
52   Если (IsVulkanPlatform(GMaxRHIShaderPlatform))
55     Записывает в bMipsSRGB значение false
59 Объявляет — const bool bBlurMips = GenType >= ENiagaraMipMapGenerationType::Blur1;
61 Объявляет — FNiagaraGenerateMipsCS::FPermutationDomain PermutationVector;
62 Вызывает PermutationVector.Set<FNiagaraGenerateMipsCS::FGenMipsSRGB>(bMipsSRGB)
63 Вызывает PermutationVector.Set<FNiagaraGenerateMipsCS::FGaussianBlur>(bBlurMips)
64 Объявляет — TShaderMapRef<FNiagaraGenerateMipsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
66 Объявляет — const int32 KernelHWidth = bBlurMips ? (int32(GenType) + 1 - int32(ENiagaraMipMapGenerationType::Blur1)) : 1;
68 Цикл — for ( int32 iDstMip=1; iDstMip < TextureDesc.NumMips; ++iDstMip)
70   Объявляет — const int32 iSrcMip = iDstMip - 1;
71   Объявляет — const FIntPoint SrcMipSize(FMath::Max<int32>(TextureDesc.GetSize().X >> iSrcMip, 1), FMath::Max<int32>(TextureDesc.GetSize().Y >> iSrcMip, 1));
72   Объявляет — const FIntPoint DstMipSize(FMath::Max<int32>(TextureDesc.GetSize().X >> iDstMip, 1), FMath::Max<int32>(TextureDesc.GetSize().Y >> iDstMip, 1));
74   Объявляет — FNiagaraGenerateMipsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FNiagaraGenerateMipsCS::FParameters>();
75   Записывает в PassParameters->SrcTexelSize значение FVector2f(1.0f / float(SrcMipSize.X), 1.0f / float(SrcMipSize.Y))
76   Записывает в PassParameters->DstTexelSize значение FVector2f(1.0f / float(DstMipSize.X), 1.0f / float(DstMipSize.Y))
77   Записывает в PassParameters->KernelHWidth значение KernelHWidth
78   Записывает в PassParameters->MipOutSize значение DstMipSize
79   Записывает в PassParameters->MipInSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(RDGTexture, iSrcMip))
80   Записывает в PassParameters->MipInSampler значение GenType == ENiagaraMipMapGenerationType::Unfiltered ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI()
81   Записывает в PassParameters->MipOutUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(RDGTexture, iDstMip))
83   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, {}, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DstMipSize, FComputeShaderUtils::kGolden2DGroupSize) )
```

<a id="sym-402952"></a>

## FNiagaraLWCTileShiftPositionsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraLWCTileShiftPositions.cpp, строка 9 · function

```
void FNiagaraLWCTileShiftPositionsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 9–14

```
11 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
13 Вызывает OutEnvironment.SetDefine(TEXT("MaxPositions"), MaxPositions)
```

<a id="sym-402953"></a>

## FNiagaraLWCTileShiftPositionsCS::Execute

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraLWCTileShiftPositions.cpp, строка 16 · function

```
void FNiagaraLWCTileShiftPositionsCS::Execute(FRHIComputeCommandList & RHICmdList,const FParameters & Parameters)
```

AST · строки 16–23

```
18 Объявляет — TShaderMapRef<FNiagaraLWCTileShiftPositionsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
20 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(Parameters.NumInstances, ThreadGroupSize);
21 Объявляет — const FIntVector NumWrappedThreadGroups = FComputeShaderUtils::GetGroupCountWrapped(NumThreadGroups);
22 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, NumWrappedThreadGroups)
```

<a id="sym-402954"></a>

## FNiagaraNeighborQueryHistogramCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 15 · prototype

```
FNiagaraNeighborQueryHistogramCS::DECLARE_GLOBAL_SHADER(FNiagaraNeighborQueryHistogramCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402955"></a>

## FNiagaraNeighborQueryHistogramCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 16 · prototype

```
FNiagaraNeighborQueryHistogramCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraNeighborQueryHistogramCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402956"></a>

## FNiagaraNeighborQueryHistogramCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 20 · function

```
void FNiagaraNeighborQueryHistogramCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 20–26

```
22 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
23 Вызывает OutEnvironment.SetDefine(TEXT("NEIGHBOR_QUERY_HISTOGRAM_CS"), 1)
24 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
25 Вызывает OutEnvironment.SetDefine(TEXT("NQ_DIST_BITS"), NiagaraNeighborQuerySort::NQDistBits)
```

<a id="sym-402957"></a>

## FNiagaraNeighborQueryPrefixSumLocalScanCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 56 · prototype

```
FNiagaraNeighborQueryPrefixSumLocalScanCS::DECLARE_GLOBAL_SHADER(FNiagaraNeighborQueryPrefixSumLocalScanCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402958"></a>

## FNiagaraNeighborQueryPrefixSumLocalScanCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 57 · prototype

```
FNiagaraNeighborQueryPrefixSumLocalScanCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraNeighborQueryPrefixSumLocalScanCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402959"></a>

## FNiagaraNeighborQueryPrefixSumLocalScanCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 59 · function

```
void FNiagaraNeighborQueryPrefixSumLocalScanCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 59–66

```
61 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
62 Вызывает OutEnvironment.SetDefine(TEXT("NEIGHBOR_QUERY_PREFIX_SUM_LOCAL_SCAN_CS"), 1)
63 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), PrefixSumConstants::ThreadGroupSize)
64 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTS_PER_THREAD"), PrefixSumConstants::ElementsPerThread)
65 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTS_PER_GROUP"), PrefixSumConstants::ElementsPerGroup)
```

<a id="sym-402960"></a>

## FNiagaraNeighborQueryPrefixSumPropagateCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 82 · prototype

```
FNiagaraNeighborQueryPrefixSumPropagateCS::DECLARE_GLOBAL_SHADER(FNiagaraNeighborQueryPrefixSumPropagateCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402961"></a>

## FNiagaraNeighborQueryPrefixSumPropagateCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 83 · prototype

```
FNiagaraNeighborQueryPrefixSumPropagateCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraNeighborQueryPrefixSumPropagateCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402962"></a>

## FNiagaraNeighborQueryPrefixSumPropagateCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 85 · function

```
void FNiagaraNeighborQueryPrefixSumPropagateCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 85–92

```
87 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
88 Вызывает OutEnvironment.SetDefine(TEXT("NEIGHBOR_QUERY_PREFIX_SUM_PROPAGATE_CS"), 1)
89 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), PrefixSumConstants::ThreadGroupSize)
90 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTS_PER_THREAD"), PrefixSumConstants::ElementsPerThread)
91 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTS_PER_GROUP"), PrefixSumConstants::ElementsPerGroup)
```

<a id="sym-402963"></a>

## FNiagaraNeighborQueryScatterCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 110 · prototype

```
FNiagaraNeighborQueryScatterCS::DECLARE_GLOBAL_SHADER(FNiagaraNeighborQueryScatterCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-402964"></a>

## FNiagaraNeighborQueryScatterCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 111 · prototype

```
FNiagaraNeighborQueryScatterCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraNeighborQueryScatterCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-402965"></a>

## FNiagaraNeighborQueryScatterCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 115 · function

```
void FNiagaraNeighborQueryScatterCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 115–121

```
117 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
118 Вызывает OutEnvironment.SetDefine(TEXT("NEIGHBOR_QUERY_SCATTER_CS"), 1)
119 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
120 Вызывает OutEnvironment.SetDefine(TEXT("NQ_DIST_BITS"), NiagaraNeighborQuerySort::NQDistBits)
```

<a id="sym-402966"></a>

## GetDispatchSize

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 143 · function

```
FIntVector GetDispatchSize(uint32 NumGroups)
```

AST · строки 143–152

```
145 Если (NumGroups <= 65535)
147   Возвращает FIntVector(NumGroups, 1, 1)
149 Объявляет — const uint32 GroupsX = FMath::DivideAndRoundUp(NumGroups, (uint32)FMath::CeilToInt32(FMath::Sqrt((float)NumGroups)));
150 Объявляет — const uint32 GroupsY = FMath::DivideAndRoundUp(NumGroups, GroupsX);
151 Возвращает FIntVector(GroupsX, GroupsY, 1)
```

<a id="sym-402967"></a>

## NiagaraNeighborQuerySort::Histogram

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 154 · function

```
void NiagaraNeighborQuerySort::Histogram(FRDGBuilder & GraphBuilder,FRDGBufferSRVRef CellIdSRV,FRDGBufferUAVRef CellCountUAV,uint32 NumSlots)
```

AST · строки 154–179

```
156 Если (NumSlots == 0)
158   Завершает вызов без значения
161 Объявляет — TShaderMapRef<FNiagaraNeighborQueryHistogramCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
162 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NumSlots, FNiagaraNeighborQueryHistogramCS::ThreadGroupSize);
163 Объявляет — const FIntVector DispatchSize = GetDispatchSize(NumThreadGroups);
165 Объявляет — FNiagaraNeighborQueryHistogramCS::FParameters* Parameters = GraphBuilder.AllocParameters<FNiagaraNeighborQueryHistogramCS::FParameters>();
166 Записывает в Parameters->CellIdBuffer значение CellIdSRV
167 Записывает в Parameters->CellCountBuffer значение CellCountUAV
168 Записывает в Parameters->NumSlots значение NumSlots
169 Записывает в Parameters->GroupsX значение DispatchSize.X
171 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNeighborQuerySort::Histogram NumSlots(%u) DispatchCount(%ux%ux1) NumThreads(%ux1x1)", NumSlots, DispatchSize.X, DispatchSize.Y, FNiagaraNeighborQueryHistogramCS::ThreadGroupSize), ERDGPassFlags::Compute, ComputeShader, Parameters, DispatchSize )
```

<a id="sym-402968"></a>

## PrefixSumRecursive

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 184 · function

```
void PrefixSumRecursive(FRDGBuilder & GraphBuilder,FRDGBufferRef InputBuffer,FRDGBufferUAVRef OutputUAV,uint32 NumElements)
```

AST · строки 184–275

```
186 Если (NumElements == 0)
188   Завершает вызов без значения
191 Объявляет — using namespace PrefixSumConstants;
193 Объявляет — const uint32 NumGroups = FMath::DivideAndRoundUp(NumElements, ElementsPerGroup);
196 Если (NumGroups == 1)
198   Объявляет — TShaderMapRef<FNiagaraNeighborQueryPrefixSumLocalScanCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
201   Объявляет — FRDGBufferRef DummyBlockSums = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(int32), 1), TEXT("NiagaraNeighborQuerySort::DummyBlockSums"));
203   Объявляет — auto* Parameters = GraphBuilder.AllocParameters<FNiagaraNeighborQueryPrefixSumLocalScanCS::FParameters>();
204   Записывает в Parameters->InputBuffer значение GraphBuilder.CreateSRV(InputBuffer, PF_R32_SINT)
205   Записывает в Parameters->OutputBuffer значение OutputUAV
206   Записывает в Parameters->BlockSumsBuffer значение GraphBuilder.CreateUAV(DummyBlockSums, PF_R32_SINT)
207   Записывает в Parameters->NumElements значение NumElements
208   Записывает в Parameters->GroupsX значение 1
209   Записывает в Parameters->NumGroups значение 1
211   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNeighborQuerySort::PrefixSum NumElements(%u) DispatchCount(1x1x1) NumThreads(%ux1x1)", NumElements, ThreadGroupSize), ERDGPassFlags::Compute, ComputeShader, Parameters, FIntVector(1, 1, 1) )
219   Завершает вызов без значения
223 Объявляет — const FIntVector LocalScanDispatch = GetDispatchSize(NumGroups);
225 Объявляет — FRDGBufferRef BlockSumsBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(int32), NumGroups), TEXT("NiagaraNeighborQuerySort::BlockSums"));
229 Объявляет — TShaderMapRef<FNiagaraNeighborQueryPrefixSumLocalScanCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
231 Объявляет — auto* Parameters = GraphBuilder.AllocParameters<FNiagaraNeighborQueryPrefixSumLocalScanCS::FParameters>();
232 Записывает в Parameters->InputBuffer значение GraphBuilder.CreateSRV(InputBuffer, PF_R32_SINT)
233 Записывает в Parameters->OutputBuffer значение OutputUAV
234 Записывает в Parameters->BlockSumsBuffer значение GraphBuilder.CreateUAV(BlockSumsBuffer, PF_R32_SINT)
235 Записывает в Parameters->NumElements значение NumElements
236 Записывает в Parameters->GroupsX значение LocalScanDispatch.X
237 Записывает в Parameters->NumGroups значение NumGroups
239 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNeighborQuerySort::PrefixSum::LocalScan NumElements(%u) DispatchCount(%ux%ux1) NumThreads(%ux1x1)", NumElements, LocalScanDispatch.X, LocalScanDispatch.Y, ThreadGroupSize), ERDGPassFlags::Compute, ComputeShader, Parameters, LocalScanDispatch )
250 Объявляет — FRDGBufferRef ScannedBlockSums = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(int32), NumGroups), TEXT("NiagaraNeighborQuerySort::ScannedBlockSums"));
251 Объявляет — FRDGBufferUAVRef ScannedBlockSumsUAV = GraphBuilder.CreateUAV(ScannedBlockSums, PF_R32_SINT);
252 Вызывает PrefixSumRecursive(GraphBuilder, BlockSumsBuffer, ScannedBlockSumsUAV, NumGroups)
256 Объявляет — TShaderMapRef<FNiagaraNeighborQueryPrefixSumPropagateCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
257 Объявляет — const FIntVector PropagateDispatch = GetDispatchSize(NumGroups);
259 Объявляет — auto* Parameters = GraphBuilder.AllocParameters<FNiagaraNeighborQueryPrefixSumPropagateCS::FParameters>();
260 Записывает в Parameters->BlockSumsBuffer значение GraphBuilder.CreateSRV(ScannedBlockSums, PF_R32_SINT)
261 Записывает в Parameters->OutputBuffer значение OutputUAV
262 Записывает в Parameters->NumElements значение NumElements
263 Записывает в Parameters->GroupsX значение PropagateDispatch.X
264 Записывает в Parameters->NumGroups значение NumGroups
266 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNeighborQuerySort::PrefixSum::Propagate NumElements(%u) DispatchCount(%ux%ux1) NumThreads(%ux1x1)", NumElements, PropagateDispatch.X, PropagateDispatch.Y, ThreadGroupSize), ERDGPassFlags::Compute, ComputeShader, Parameters, PropagateDispatch )
```

<a id="sym-402969"></a>

## NiagaraNeighborQuerySort::PrefixSum

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 277 · function

```
void NiagaraNeighborQuerySort::PrefixSum(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef CellCountUAV,FRDGBufferUAVRef CellOffsetUAV,uint32 NumCells)
```

AST · строки 277–280

```
279 Вызывает PrefixSumRecursive(GraphBuilder, CellCountUAV->GetParent(), CellOffsetUAV, NumCells)
```

<a id="sym-402970"></a>

## NiagaraNeighborQuerySort::Scatter

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraNeighborQuerySort.cpp, строка 282 · function

```
void NiagaraNeighborQuerySort::Scatter(FRDGBuilder & GraphBuilder,FRDGBufferSRVRef CellIdSRV,FRDGBufferSRVRef ParticleIdIndexSRV,FRDGBufferUAVRef CellOffsetUAV,FRDGBufferUAVRef ParticleListUAV,FRDGBufferSRVRef AcquireTagSRV,FRDGBufferUAVRef AcquireTagListUAV,uint32 NumSlots,uint32 MaxCellsPerParticle,bool bHasPersistentIDBuffers)
```

AST · строки 282–313

```
284 Если (NumSlots == 0)
286   Завершает вызов без значения
289 Объявляет — TShaderMapRef<FNiagaraNeighborQueryScatterCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
290 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NumSlots, FNiagaraNeighborQueryScatterCS::ThreadGroupSize);
291 Объявляет — const FIntVector DispatchSize = GetDispatchSize(NumThreadGroups);
293 Объявляет — FNiagaraNeighborQueryScatterCS::FParameters* Parameters = GraphBuilder.AllocParameters<FNiagaraNeighborQueryScatterCS::FParameters>();
294 Записывает в Parameters->CellIdBuffer значение CellIdSRV
295 Записывает в Parameters->ParticleIdIndexBuffer значение ParticleIdIndexSRV
296 Записывает в Parameters->CellOffsetBuffer значение CellOffsetUAV
297 Записывает в Parameters->ParticleListBuffer значение ParticleListUAV
298 Записывает в Parameters->AcquireTagBuffer значение AcquireTagSRV
299 Записывает в Parameters->AcquireTagListBuffer значение AcquireTagListUAV
300 Записывает в Parameters->NumSlots значение NumSlots
301 Записывает в Parameters->MaxCellsPerParticle значение MaxCellsPerParticle
302 Записывает в Parameters->GroupsX значение DispatchSize.X
303 Записывает в Parameters->bHasPersistentIDBuffers значение bHasPersistentIDBuffers ? 1u : 0u
305 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNeighborQuerySort::Scatter NumSlots(%u) DispatchCount(%ux%ux1) NumThreads(%ux1x1)", NumSlots, DispatchSize.X, DispatchSize.Y, FNiagaraNeighborQueryScatterCS::ThreadGroupSize), ERDGPassFlags::Compute, ComputeShader, Parameters, DispatchSize )
```

<a id="sym-402971"></a>

## FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 14 · function

```
void FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment,int32 ThreadGroupSize)
```

AST · строки 14–26

```
16 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
18 Вызывает OutEnvironment.SetDefine(TEXT("GPU_SIMULATION"), true)
19 Если (ThreadGroupSize > 0)
21   Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
25 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_PrecompileWithDXC)
```

<a id="sym-402972"></a>

## FNiagaraRibbonSortPhase1CS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 28 · function

```
void FNiagaraRibbonSortPhase1CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 28–32

```
30 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
31 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, BubbleSortGroupWidth)
```

<a id="sym-402973"></a>

## FNiagaraRibbonSortPhase2CS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 34 · function

```
void FNiagaraRibbonSortPhase2CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 34–38

```
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
37 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, ThreadGroupSize)
```

<a id="sym-402974"></a>

## FNiagaraRibbonVertexReductionInitializationCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 41 · function

```
void FNiagaraRibbonVertexReductionInitializationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 41–45

```
43 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
44 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::VertexGenReductionInitializationThreadSize)
```

<a id="sym-402975"></a>

## FNiagaraRibbonVertexReductionFinalizeCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 47 · function

```
void FNiagaraRibbonVertexReductionFinalizeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 47–51

```
49 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
50 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::VertexGenReductionFinalizationThreadSize)
```

<a id="sym-402976"></a>

## FNiagaraRibbonUVParamCalculationCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 53 · function

```
void FNiagaraRibbonUVParamCalculationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 53–57

```
55 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
56 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::VertexGenFinalizationThreadSize)
```

<a id="sym-402977"></a>

## FNiagaraRibbonCreateIndexBufferParamsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 59 · function

```
void FNiagaraRibbonCreateIndexBufferParamsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 59–63

```
61 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
62 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, 1)
```

<a id="sym-402978"></a>

## FNiagaraRibbonCreateIndexBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 65 · function

```
void FNiagaraRibbonCreateIndexBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 65–78

```
67 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
68 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::IndexGenThreadSize)
74 Объявляет — const uint32 LoopUnrollSize = FNiagaraRibbonComputeCommon::IndexGenOptimalLoopVertexLimit / 2 / 2;
76 Вызывает OutEnvironment.SetDefine(TEXT("LOOP_UNROLL_SIZE"), LoopUnrollSize)
```

<a id="sym-402979"></a>

## FNiagaraRibbonAggregationStepCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 80 · function

```
void FNiagaraRibbonAggregationStepCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 80–84

```
82 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
83 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::VertexGenReductionInitializationThreadSize)
```

<a id="sym-402980"></a>

## FNiagaraRibbonAggregationApplyCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraRibbonCompute.cpp, строка 86 · function

```
void FNiagaraRibbonAggregationApplyCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 86–90

```
88 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
89 Вызывает FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(Parameters, OutEnvironment, FNiagaraRibbonComputeCommon::VertexGenReductionInitializationThreadSize)
```

<a id="sym-402981"></a>

## FNiagaraCopySVTToDenseBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraSVTShaders.cpp, строка 5 · function

```
void FNiagaraCopySVTToDenseBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-402982"></a>

## FNiagaraBlendSVTsToDenseBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraSVTShaders.cpp, строка 12 · function

```
void FNiagaraBlendSVTsToDenseBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-402983"></a>

## FNiagaraBlendSVTsToDenseBufferCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraSVTShaders.cpp, строка 17 · function

```
bool FNiagaraBlendSVTsToDenseBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат EnumHasAllFlags с аргументами Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-402984"></a>

## UNiagaraScriptBase::UNiagaraScriptBase

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraScriptBase.cpp, строка 7 · function

```
UNiagaraScriptBase::UNiagaraScriptBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-402985"></a>

## FSimulationStageMetaData::FSimulationStageMetaData

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraScriptBase.cpp, строка 12 · function

```
FSimulationStageMetaData::FSimulationStageMetaData()
```

AST · строки 12–18

```
13 Инициализирует — : bWritesParticles(0) , bPartialParticleUpdate(0) , bParticleIterationStateEnabled(0) , bGpuIndirectDispatch(0)
17 Пустое тело функции.
```

<a id="sym-402986"></a>

## NiagaraShaderCookStats::__anon035725630102

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 69 · function

```
NiagaraShaderCookStats::__anon035725630102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — []
70 Вызывает UsageStats.LogStats(AddStat, TEXT("NiagaraShader.Usage"), TEXT(""))
71 Вызывает AddStat(TEXT("NiagaraShader.Misc"), FCookStatsManager::CreateKeyValueArray( TEXT("ShadersCompiled"), ShadersCompiled ))
```

<a id="sym-402987"></a>

## ShouldCacheNiagaraShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 88 · function

```
bool ShouldCacheNiagaraShader(const FNiagaraShaderType * ShaderType,EShaderPlatform Platform,const FNiagaraShaderScript * Script)
```

AST · строки 88–91

```
90 Возвращает ShaderType->ShouldCache(Platform, Script) && Script->ShouldCache(Platform, ShaderType)
```

<a id="sym-402988"></a>

## UpdateNiagaraShaderCompilingStats

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 96 · function

```
void UpdateNiagaraShaderCompilingStats(const FNiagaraShaderScript * Script)
```

Передаёт управление INC_DWORD_STAT_BY с аргументами STAT_ShaderCompiling_NumTotalNiagaraShaders,1. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumTotalNiagaraShaders,1)
```

<a id="sym-402989"></a>

## FNiagaraShaderMapPointerTable::AddIndexedPointer

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 101 · function

```
int32 FNiagaraShaderMapPointerTable::AddIndexedPointer(const FTypeLayoutDesc & TypeDesc,void * Ptr)
```

AST · строки 101–106

```
103 Объявляет — int32 Index = INDEX_NONE;
104 Если (DITypes.TryAddIndexedPtr(TypeDesc, Ptr, Index))
104   Возвращает Index
105 Возвращает Super::AddIndexedPointer(TypeDesc, Ptr)
```

<a id="sym-402990"></a>

## FNiagaraShaderMapPointerTable::GetIndexedPointer

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 108 · function

```
void * FNiagaraShaderMapPointerTable::GetIndexedPointer(const FTypeLayoutDesc & TypeDesc,uint32 i) const
```

AST · строки 108–113

```
110 Объявляет — void* Ptr = nullptr;
111 Если (DITypes.TryGetIndexedPtr(TypeDesc, i, Ptr))
111   Возвращает Ptr
112 Возвращает Super::GetIndexedPointer(TypeDesc, i)
```

<a id="sym-402991"></a>

## FNiagaraShaderMapPointerTable::SaveToArchive

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 115 · function

```
void FNiagaraShaderMapPointerTable::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

AST · строки 115–129

```
117 Вызывает Super::SaveToArchive(Ar, LayoutParams, FrozenObject)
119 Объявляет — int32 NumDITypes = DITypes.Num();
121 Операция — Ar << NumDITypes
123 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumDITypes; ++TypeIndex)
125   Объявляет — const UNiagaraDataInterfaceBase* DIType = DITypes.GetIndexedPointer(TypeIndex);
126   Объявляет — FString DIClassName = DIType->GetClass()->GetFullName();
127   Операция — Ar << DIClassName
```

<a id="sym-402992"></a>

## FNiagaraShaderMapPointerTable::LoadFromArchive

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 131 · function

```
bool FNiagaraShaderMapPointerTable::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

AST · строки 131–150

```
133 Объявляет — const bool bResult = Super::LoadFromArchive(Ar, LayoutParams, FrozenObject);
134 Объявляет — INiagaraShaderModule * Module = INiagaraShaderModule::Get();
136 Объявляет — int32 NumDITypes = 0;
138 Операция — Ar << NumDITypes
140 Вызывает DITypes.Empty(NumDITypes)
141 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumDITypes; ++TypeIndex)
143   Объявляет — FString DIClassName;
144   Операция — Ar << DIClassName
145   Объявляет — UNiagaraDataInterfaceBase* DIType = Module->RequestDefaultDataInterface(*DIClassName);
146   Вызывает DITypes.LoadIndexedPointer(DIType)
149 Возвращает bResult
```

<a id="sym-402993"></a>

## FNiagaraShaderMapId::GetScriptHash

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 154 · function

```
uint64 FNiagaraShaderMapId::GetScriptHash() const
```

AST · строки 154–182

```
156 Объявляет — FXxHash64Builder HashState;
157 Вызывает HashState.Update((const uint8*)&CompilerVersionID, sizeof(CompilerVersionID))
158 Вызывает HashState.Update(BaseCompileHash.Hash, FNiagaraCompileHash::HashSize)
159 Вызывает HashState.Update((const uint8*)&FeatureLevel, sizeof(FeatureLevel))
161 Цикл — for (int32 Index = 0; Index < AdditionalDefines.Num(); Index++)
163   Вызывает HashState.Update(*AdditionalDefines[Index], AdditionalDefines[Index].Len() * sizeof(FMemoryImageString::ElementType))
166 Цикл — for (int32 Index = 0; Index < AdditionalVariables.Num(); Index++)
168   Вызывает HashState.Update(*AdditionalVariables[Index], AdditionalVariables[Index].Len() * sizeof(FMemoryImageString::ElementType))
171 Цикл — for (int32 Index = 0; Index < ReferencedCompileHashes.Num(); Index++)
173   Вызывает HashState.Update(ReferencedCompileHashes[Index].Hash, FNiagaraCompileHash::HashSize)
176 Перебор — for (const FShaderTypeDependency& Dependency : ShaderTypeDependencies)
178   Вызывает HashState.Update(Dependency.SourceHash.Hash, sizeof(Dependency.SourceHash))
181 Возвращает HashState.Finalize().Hash
```

<a id="sym-402994"></a>

## FNiagaraShaderMapId::operator ==

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 190 · function

```
bool FNiagaraShaderMapId::operator ==(const FNiagaraShaderMapId & ReferenceSet) const
```

AST · строки 190–250

```
192 Если ( BaseCompileHash != ReferenceSet.BaseCompileHash || FeatureLevel != ReferenceSet.FeatureLevel || CompilerVersionID != ReferenceSet.CompilerVersionID || bUsesRapidIterationParams != ReferenceSet.bUsesRapidIterationParams || LayoutParams != ReferenceSet.LayoutParams)
198   Возвращает false
201 Если (AdditionalDefines.Num() != ReferenceSet.AdditionalDefines.Num())
203   Возвращает false
206 Если (AdditionalVariables.Num() != ReferenceSet.AdditionalVariables.Num())
208   Возвращает false
211 Если (ReferencedCompileHashes.Num() != ReferenceSet.ReferencedCompileHashes.Num())
213   Возвращает false
216 Цикл — for (int32 Idx = 0; Idx < ReferenceSet.AdditionalDefines.Num(); Idx++)
218   Объявляет — const FString& ReferenceStr = ReferenceSet.AdditionalDefines[Idx];
220   Если (AdditionalDefines[Idx] != ReferenceStr)
222     Возвращает false
226 Цикл — for (int32 Idx = 0; Idx < ReferenceSet.AdditionalVariables.Num(); Idx++)
228   Объявляет — const FString& ReferenceStr = ReferenceSet.AdditionalVariables[Idx];
230   Если (AdditionalVariables[Idx] != ReferenceStr)
232     Возвращает false
236 Цикл — for (int32 i = 0; i < ReferencedCompileHashes.Num(); i++)
238   Если (ReferencedCompileHashes[i] != ReferenceSet.ReferencedCompileHashes[i])
240     Возвращает false
244 Если (ShaderTypeDependencies != ReferenceSet.ShaderTypeDependencies)
246   Возвращает false
249 Возвращает true
```

<a id="sym-402995"></a>

## FNiagaraShaderMapId::AppendKeyString

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 253 · function

```
void FNiagaraShaderMapId::AppendKeyString(FString & KeyString) const
```

AST · строки 253–318

```
255 Вызывает BaseCompileHash.AppendString(KeyString)
256 Вызывает KeyString.AppendChar('_')
259 Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FNiagaraShaderMapContent>(), LayoutParams);
260 Вызывает KeyString.AppendChar('_')
261 Вызывает LayoutHash.AppendString(KeyString)
262 Вызывает KeyString.AppendChar('_')
266 Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FNiagaraShader>(), LayoutParams);
267 Вызывает KeyString.AppendChar('_')
268 Вызывает LayoutHash.AppendString(KeyString)
269 Вызывает KeyString.AppendChar('_')
273 Вызывает LayoutParams.AppendKeyString(KeyString)
275 Объявляет — FName FeatureLevelName;
276 Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
278 Вызывает FeatureLevelName.AppendString(KeyString)
279 Вызывает KeyString.AppendChar('_')
280 Вызывает CompilerVersionID.AppendString(KeyString)
281 Вызывает KeyString.AppendChar('_')
283 Если (bUsesRapidIterationParams)
285   Обновляет KeyString операцией += с TEXT("USESRI_")
287 Иначе
289   Обновляет KeyString операцией += с TEXT("NORI_")
293 Вызывает KeyString.Appendf(TEXT("%08x"), TShaderParameterStructTypeInfo<FNiagaraShader::FParameters>::GetStructMetadata()->GetLayoutHash())
296 Перебор — for (const FMemoryImageString& Define : AdditionalDefines)
298   Вызывает KeyString.AppendChar('_')
299   Вызывает KeyString.Append(Define)
303 Перебор — for (const FMemoryImageString& Var : AdditionalVariables)
305   Вызывает KeyString.AppendChar('_')
306   Вызывает KeyString.Append(Var)
310 Перебор — for (const FSHAHash& Hash : ReferencedCompileHashes)
312   Вызывает KeyString.AppendChar('_')
313   Вызывает Hash.AppendString(KeyString)
317 Вызывает AppendKeyStringShaderDependencies(MakeArrayView(ShaderTypeDependencies), LayoutParams, KeyString)
```

<a id="sym-402996"></a>

## FNiagaraShaderType::BeginCompileShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 324 · function

```
void FNiagaraShaderType::BeginCompileShader(uint32 ShaderMapId,int32 PermutationId,const FNiagaraShaderScript * Script,FSharedShaderCompilerEnvironment * CompilationEnvironment,EShaderPlatform Platform,TArray<FShaderCommonCompileJobPtr> & NewJobs,FShaderTarget Target)
```

AST · строки 324–402

```
334 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob(ShaderMapId, FShaderCompileJobKey(this, Platform, nullptr, PermutationId), EShaderCompileJobPriority::Normal);
335 Если (!NewJob)
337   Завершает вызов без значения
340 Записывает в NewJob->ShaderParameters значение MakeShared<const FParameters, ESPMode::ThreadSafe>(Script->GetScriptParametersMetadata())
341 Записывает в NewJob->Input.SharedEnvironment значение CompilationEnvironment
342 Записывает в NewJob->Input.Target значение Target
343 Записывает в NewJob->Input.ShaderFormat значение LegacyShaderPlatformToShaderFormat(Platform)
344 Записывает в NewJob->Input.VirtualSourceFilePath значение TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf")
345 Записывает в NewJob->Input.EntryPointName значение TEXT("SimulateMainComputeCS")
346 Вызывает NewJob->Input.Environment.SetDefine(TEXT("GPU_SIMULATION"), 1)
347 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_MAX_GPU_SPAWN_INFOS"), NIAGARA_MAX_GPU_SPAWN_INFOS)
348 Вызывает Script->GetScriptHLSLSource(NewJob->Input.Environment.IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/NiagaraEmitterInstance.ush")))
350 Вызывает NewJob->Input.Environment.SetDefine(TEXT("SimulationStageIndex"), PermutationId)
352 Объявляет — TConstArrayView<FSimulationStageMetaData> SimStageMetaDataArray = Script->GetBaseVMScript()->GetSimulationStageMetaData();
353 Объявляет — const FSimulationStageMetaData& SimStageMetaData = SimStageMetaDataArray[PermutationId];
354 Если (SimStageMetaData.bWritesParticles && SimStageMetaData.bPartialParticleUpdate)
356   Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_PARTICLE_PARTIAL_ENABLED"), 1)
359 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_COMPRESSED_ATTRIBUTES_ENABLED"), Script->GetUsesCompressedAttributes() ? 1 : 0)
361 Объявляет — const FIntVector ThreadGroupSize = SimStageMetaData.GpuDispatchNumThreads;
362 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_DISPATCH_TYPE"), int(SimStageMetaData.GpuDispatchType))
363 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_DISPATCH_INDIRECT"), SimStageMetaData.bGpuIndirectDispatch ? 1 : 0)
364 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize.X * ThreadGroupSize.Y * ThreadGroupSize.Z)
365 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSize.X)
366 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSize.Y)
367 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_Z"), ThreadGroupSize.Z)
369 Если (GNiagaraEnableHLSL2021)
371   Вызывает NewJob->Input.Environment.CompilerFlags.Add(CFLAG_HLSL2021)
374 Вызывает Script->ModifyCompilationEnvironment(Platform, NewJob->Input.Environment)
376 Вызывает AddUniformBufferIncludesToEnvironment(NewJob->Input.Environment, Platform)
378 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
380 Вызывает UE_LOGF(LogShaders, Verbose, "			%ls", GetName())
381 Вызывает COOK_STAT(NiagaraShaderCookStats::ShadersCompiled++)
384 Вызывает UpdateNiagaraShaderCompilingStats(Script)
387 Вызывает SetupCompileEnvironment(Platform, Script, ShaderEnvironment)
389 Вызывает ::GlobalBeginCompileShader( Script->GetFriendlyName(), nullptr, this, nullptr,//ShaderPipeline, PermutationId, TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf"), TEXT("SimulateMainComputeCS"), FShaderTarget(GetFrequency(), Platform), NewJob->Input )
401 Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewJob))
```

<a id="sym-402997"></a>

## FNiagaraShaderType::BeginCompileShaderFromSource

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 409 · function

```
void FNiagaraShaderType::BeginCompileShaderFromSource(FStringView FriendlyName,uint32 ShaderMapId,int32 PermutationId,TSharedRef<FNiagaraShaderScriptParametersMetadata> ShaderParameters,FSharedShaderCompilerEnvironment * CompilationEnvironment,FStringView ScriptSource,EShaderPlatform Platform,const FSimulationStageMetaData & SimStageMetaData,FShaderTarget Target,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs) const
```

AST · строки 409–481

```
422 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob(ShaderMapId, FShaderCompileJobKey(this, Platform, nullptr, PermutationId), EShaderCompileJobPriority::Normal);
423 Если (!NewJob)
425   Завершает вызов без значения
427 Записывает в NewJob->ShaderParameters значение MakeShared<const FParameters, ESPMode::ThreadSafe>(ShaderParameters)
428 Если (CompilationEnvironment)
431   Записывает в NewJob->Input.Environment значение *CompilationEnvironment
433 Записывает в NewJob->Input.Target значение Target
434 Записывает в NewJob->Input.ShaderFormat значение LegacyShaderPlatformToShaderFormat(Platform)
435 Записывает в NewJob->Input.VirtualSourceFilePath значение TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf")
436 Записывает в NewJob->Input.EntryPointName значение TEXT("SimulateMainComputeCS")
437 Вызывает NewJob->Input.Environment.SetDefine(TEXT("GPU_SIMULATION"), 1)
438 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_MAX_GPU_SPAWN_INFOS"), NIAGARA_MAX_GPU_SPAWN_INFOS)
439 Вызывает NewJob->Input.Environment.IncludeVirtualPathToContentsMap.Emplace(TEXT("/Engine/Generated/NiagaraEmitterInstance.ush"), ScriptSource)
441 Вызывает NewJob->Input.Environment.SetDefine(TEXT("SimulationStageIndex"), PermutationId)
443 Если (SimStageMetaData.bWritesParticles && SimStageMetaData.bPartialParticleUpdate)
445   Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_PARTICLE_PARTIAL_ENABLED"), 1)
448 Объявляет — const FIntVector ThreadGroupSize = SimStageMetaData.GpuDispatchNumThreads;
449 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_DISPATCH_TYPE"), int(SimStageMetaData.GpuDispatchType))
450 Вызывает NewJob->Input.Environment.SetDefine(TEXT("NIAGARA_DISPATCH_INDIRECT"), SimStageMetaData.bGpuIndirectDispatch ? 1 : 0)
451 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize.X * ThreadGroupSize.Y * ThreadGroupSize.Z)
452 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSize.X)
453 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSize.Y)
454 Вызывает NewJob->Input.Environment.SetDefine(TEXT("THREADGROUP_SIZE_Z"), ThreadGroupSize.Z)
456 Если (GNiagaraEnableHLSL2021)
458   Вызывает NewJob->Input.Environment.CompilerFlags.Add(CFLAG_HLSL2021)
461 Вызывает AddUniformBufferIncludesToEnvironment(NewJob->Input.Environment, Platform)
463 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
466 Вызывает ModifyCompilationEnvironment(FShaderPermutationParameters(Platform), ShaderEnvironment)
468 Вызывает ::GlobalBeginCompileShader( FString(FriendlyName), nullptr, this, nullptr,//ShaderPipeline, PermutationId, TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf"), TEXT("SimulateMainComputeCS"), FShaderTarget(GetFrequency(), Platform), NewJob->Input )
480 Вызывает NewJobs.Emplace(NewJob)
```

<a id="sym-402998"></a>

## FNiagaraShaderType::AddUniformBufferIncludesToEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 483 · function

```
void FNiagaraShaderType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

Передаёт управление UE::ShaderParameters::AddUniformBufferIncludesToEnvironment с аргументами OutEnvironment, ReferencedUniformBuffers. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает UE::ShaderParameters::AddUniformBufferIncludesToEnvironment(OutEnvironment, ReferencedUniformBuffers)
```

<a id="sym-402999"></a>

## FNiagaraShaderType::FinishCompileShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 488 · function

```
FShader * FNiagaraShaderType::FinishCompileShader(uint64 ShaderMapHash,const FShaderCompileJob & CurrentJob) const
```

AST · строки 488–506

```
493 Вызывает check(CurrentJob.bSucceeded)
495 Объявляет — FShader* Shader = ConstructCompiled( FNiagaraShaderType::CompiledShaderInitializerType( this, static_cast<const FParameters*>(CurrentJob.ShaderParameters.Get()), CurrentJob.Key.PermutationId, CurrentJob.Output, ShaderMapHash ) );
505 Возвращает Shader
```

<a id="sym-403000"></a>

## FNiagaraShaderMap::FindId

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 515 · function

```
FNiagaraShaderMap * FNiagaraShaderMap::FindId(const FNiagaraShaderMapId & ShaderMapId,EShaderPlatform InPlatform)
```

AST · строки 515–520

```
517 Объявляет — FNiagaraShaderMap* Result = GIdToNiagaraShaderMap[InPlatform].FindRef(ShaderMapId);
518 Вызывает check(Result == nullptr || !Result->bDeletedThroughDeferredCleanup)
519 Возвращает Result
```

