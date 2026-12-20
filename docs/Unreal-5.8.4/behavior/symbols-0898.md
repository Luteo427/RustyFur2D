# Записи 897001–898000

[По модулям](README.md) · [Предыдущий том](symbols-0897.md) · [Следующий том](symbols-0899.md)

<a id="sym-897001"></a>

## FRemoteControlExposeMenuStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.h, строка 27 · prototype

```
TSharedPtr<ISlateStyle> FRemoteControlExposeMenuStyle::Get()
```

[Разбор связанной реализации](symbols-0897.md#sym-896996)

Комментарий исходника

```
Static getter for the style set.
```

<a id="sym-897002"></a>

## FRemoteControlExposeMenuStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.h, строка 32 · prototype

```
FName FRemoteControlExposeMenuStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0897.md#sym-896997)

Комментарий исходника

```
Static getter for the style set name.
```

<a id="sym-897003"></a>

## FRemoteControlExposeMenuStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlExposeMenuStyle.h, строка 35 · prototype

```
FString FRemoteControlExposeMenuStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0897.md#sym-896998)

Комментарий исходника

```
Get a path to the module's resources folder.
```

<a id="sym-897004"></a>

## FRemoteControlPanelStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 23 · function

```
void FRemoteControlPanelStyle::Initialize()
```

AST · строки 23–111

```
25 Если (StyleSet.IsValid())
27   Завершает вызов без значения
30 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
31 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
32 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
33 Объявляет — const FVector2D Icon32x32(32.f);
34 Объявляет — const FVector2D Icon28x14(28.0f, 14.0f);
35 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
37 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
38 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
39 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
41 Вызывает StyleSet->Set("ClassThumbnail.RemoteControlPreset", new IMAGE_PLUGIN_BRUSH("Icons/RemoteControlAPI_64x", Icon64x64))
42 Вызывает StyleSet->Set("Icons.RemoteControlPanel", new IMAGE_PLUGIN_BRUSH_SVG("Icons/RemoteControlPanel_16", Icon16x16))
44 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
46 Объявляет — FButtonStyle ExposeFunctionButtonStyle = AppStyle.GetWidgetStyle<FButtonStyle>("PropertyEditor.AssetComboStyle");
47 Записывает в ExposeFunctionButtonStyle.Normal значение BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f))
48 Записывает в ExposeFunctionButtonStyle.Normal.TintColor значение FLinearColor(0, 0, 0, 0.1f)
49 Вызывает StyleSet->Set("RemoteControlPanel.ExposeFunctionButton", ExposeFunctionButtonStyle)
51 Объявляет — FHyperlinkStyle ObjectSectionNameStyle = AppStyle.GetWidgetStyle<FHyperlinkStyle>("Hyperlink");
52 Объявляет — FButtonStyle SectionNameButtonStyle = ObjectSectionNameStyle.UnderlineStyle;
53 Записывает в SectionNameButtonStyle.Normal значение ObjectSectionNameStyle.UnderlineStyle.Hovered
54 Вызывает StyleSet->Set("RemoteControlPanel.SectionNameButton", SectionNameButtonStyle)
56 Объявляет — FTextBlockStyle SectionNameTextStyle = ObjectSectionNameStyle.TextStyle;
57 Записывает в SectionNameTextStyle.Font значение AppStyle.GetFontStyle("DetailsView.CategoryFontStyle")
58 Вызывает StyleSet->Set("RemoteControlPanel.SectionName", SectionNameTextStyle)
60 Объявляет — FButtonStyle UnexposeButtonStyle = AppStyle.GetWidgetStyle<FButtonStyle>("FlatButton");
61 Записывает в UnexposeButtonStyle.Normal значение FSlateNoResource()
62 Записывает в UnexposeButtonStyle.NormalPadding значение FMargin(0, 1.5f)
63 Записывает в UnexposeButtonStyle.PressedPadding значение FMargin(0, 1.5f)
64 Вызывает StyleSet->Set("RemoteControlPanel.UnexposeButton", UnexposeButtonStyle)
66 Объявляет — FTextBlockStyle ButtonTextStyle = AppStyle.GetWidgetStyle<FTextBlockStyle>("ContentBrowser.TopBar.Font");
67 Объявляет — FLinearColor ButtonTextColor = ButtonTextStyle.ColorAndOpacity.GetSpecifiedColor();
68 Обновляет ButtonTextColor.A операцией /= с 2
69 Записывает в ButtonTextStyle.ColorAndOpacity значение ButtonTextColor
70 Обновляет ButtonTextStyle.ShadowColorAndOpacity.A операцией /= с 2
71 Вызывает StyleSet->Set("RemoteControlPanel.Button.TextStyle", ButtonTextStyle)
74 Вызывает StyleSet->Set("RemoteControlPanel.ExposedFieldBorder", new FSlateNoResource())
76 Объявляет — FEditableTextBoxStyle SectionNameTextBoxStyle = AppStyle.GetWidgetStyle< FEditableTextBoxStyle >("NormalEditableTextBox");
77 Записывает в SectionNameTextBoxStyle.BackgroundImageNormal значение BOX_BRUSH("Common/GroupBorderLight", FMargin(4.0f / 16.0f))
78 Вызывает StyleSet->Set("RemoteControlPanel.SectionNameTextBox", SectionNameTextBoxStyle)
80 Вызывает StyleSet->Set("RemoteControlPanel.Settings", new IMAGE_BRUSH("Icons/GeneralTools/Settings_40x", Icon20x20))
82 Вызывает StyleSet->Set("RemoteControlPanel.GroupBorder", new BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f), FLinearColor(.5,.5,.5, 1.0f)))
83 Вызывает StyleSet->Set("RemoteControlPanel.HorizontalDash", new IMAGE_BRUSH("Common/HorizontalDottedLine_16x1px", FVector2D(16.0f, 1.0f), FLinearColor::White, ESlateBrushTileType::Horizontal))
84 Вызывает StyleSet->Set("RemoteControlPanel.VerticalDash", new IMAGE_BRUSH("Common/VerticalDottedLine_1x16px", FVector2D(1.0f, 16.0f), FLinearColor::White, ESlateBrushTileType::Vertical))
86 Объявляет — FLinearColor NewSelectionColor = AppStyle.GetWidgetStyle<FTableRowStyle>("TableView.Row").ActiveBrush.TintColor.GetSpecifiedColor();
87 Обновляет NewSelectionColor.R операцией *= с 1.8f
88 Обновляет NewSelectionColor.G операцией *= с 1.8f
89 Обновляет NewSelectionColor.B операцией *= с 1.8f
90 Записывает в NewSelectionColor.A значение 0.4f
93 Вызывает StyleSet->Set("RemoteControlPanel.GroupRowSelected", new BOX_BRUSH("Common/GroupBorderLight", FMargin(4.0f / 16.0f), NewSelectionColor))
94 Вызывает StyleSet->Set("RemoteControlPanel.TransparentBorder", new FSlateColorBrush(FColor::Transparent))
96 Вызывает StyleSet->Set("RemoteControlPanel.EntityInUseBorder", new FSlateColorBrush(FStyleColors::SelectInactive.GetSpecifiedColor()))
99 Вызывает StyleSet->Set("Switch.ToggleOff", new IMAGE_PLUGIN_BRUSH("Icons/Switch_OFF", Icon28x14))
100 Вызывает StyleSet->Set("Switch.ToggleOn", new IMAGE_PLUGIN_BRUSH("Icons/Switch_ON", Icon28x14))
103 Вызывает StyleSet->Set("RemoteControlPanel.Behaviours.BehaviourDescription", FCoreStyle::GetDefaultFontStyle("Regular", 10))
104 Вызывает StyleSet->Set("RemoteControlPanel.Behaviours.CustomBlueprint", new IMAGE_BRUSH_SVG("Starship/MainToolbar/blueprints", Icon20x20))
105 Вызывает StyleSet->Set("RemoteControlPanel.Actions.ValuePanelHeader", FCoreStyle::GetDefaultFontStyle("Bold", 12))
108 Вызывает SetupPanelStyles(StyleSet.ToSharedRef())
110 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-897005"></a>

## FRemoteControlPanelStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 113 · function

```
void FRemoteControlPanelStyle::Shutdown()
```

AST · строки 113–121

```
115 Если (StyleSet.IsValid())
117   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
118   Вызывает ensure(StyleSet.IsUnique())
119   Вызывает StyleSet.Reset()
```

<a id="sym-897006"></a>

## FRemoteControlPanelStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 123 · function

```
TSharedPtr<ISlateStyle> FRemoteControlPanelStyle::Get()
```

AST · строки 123–126

```
125 Возвращает StyleSet
```

<a id="sym-897007"></a>

## FRemoteControlPanelStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 128 · function

```
FName FRemoteControlPanelStyle::GetStyleSetName()
```

AST · строки 128–132

```
130 Объявляет — static const FName RemoteControlPanelStyleName(TEXT("RemoteControlPanelStyle"));
131 Возвращает RemoteControlPanelStyleName
```

<a id="sym-897008"></a>

## FRemoteControlPanelStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 134 · function

```
FString FRemoteControlPanelStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 134–138

```
136 Объявляет — static const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("RemoteControl"))->GetBaseDir() + TEXT("/Resources");
137 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-897009"></a>

## FRemoteControlPanelStyle::SetupPanelStyles

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.cpp, строка 140 · function

```
void FRemoteControlPanelStyle::SetupPanelStyles(TSharedRef<FSlateStyleSet> InStyle)
```

AST · строки 140–249

```
142 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
145 Объявляет — FButtonStyle FlatButtonStyle = AppStyle.GetWidgetStyle<FButtonStyle>("DetailsView.NameAreaButton");
146 Записывает в FlatButtonStyle.Normal значение *AppStyle.GetBrush("NoBorder")
147 Записывает в FlatButtonStyle.Disabled значение *AppStyle.GetBrush("NoBorder")
150 Объявляет — FCheckBoxStyle ToggleButtonStyle = FCheckBoxStyle() .SetForegroundColor(FLinearColor::White) .SetUncheckedImage(*StyleSet->GetBrush("Switch.ToggleOff")) .SetUncheckedHoveredImage(*StyleSet->GetBrush("Switch.ToggleOff")) .SetUncheckedPressedImage(*StyleSet->GetBrush("Switch.ToggleOff")) .SetCheckedImage(*StyleSet->GetBrush("Switch.ToggleOn")) .SetCheckedHoveredImage(*StyleSet->GetBrush("Switch.ToggleOn")) .SetCheckedPressedImage(*StyleSet->GetBrush("Switch.ToggleOn")) .SetPadding(FMargin(1, 1, 1, 1));
161 Объявляет — FTableViewStyle TableViewStyle = AppStyle.GetWidgetStyle<FTableViewStyle>("SimpleListView");
162 Записывает в TableViewStyle.BackgroundBrush значение FSlateColorBrush(FStyleColors::Background)
165 Объявляет — FHeaderRowStyle HeaderRowStyle = AppStyle.GetWidgetStyle<FHeaderRowStyle>("PropertyTable.HeaderRow");
166 Записывает в HeaderRowStyle.BackgroundBrush значение FSlateColorBrush(FStyleColors::Background)
167 Записывает в HeaderRowStyle.SplitterHandleSize значение 1.f
168 Записывает в HeaderRowStyle.ColumnSplitterStyle значение FSplitterStyle() .SetHandleNormalBrush(FSlateColorBrush(FStyleColors::AccentGray)) .SetHandleHighlightBrush(FSlateColorBrush(FStyleColors::AccentGray))
171 Записывает в HeaderRowStyle.HorizontalSeparatorBrush значение FSlateColorBrush(FStyleColors::Background)
174 Объявляет — FTableRowStyle TableRowStyle = AppStyle.GetWidgetStyle<FTableRowStyle>("DetailsView.TreeView.TableRow");
175 Вызывает TableRowStyle.SetSelectorFocusedBrush(FSlateColorBrush(FStyleColors::Highlight))
177 Вызывает TableRowStyle.SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel))
178 Вызывает TableRowStyle.SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel))
179 Вызывает TableRowStyle.SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::Background))
180 Вызывает TableRowStyle.SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::Background))
181 Вызывает TableRowStyle.SetActiveHoveredBrush(FSlateColorBrush(FStyleColors::Select))
182 Вызывает TableRowStyle.SetInactiveHoveredBrush(FSlateColorBrush(FStyleColors::SelectInactive))
183 Вызывает TableRowStyle.SetActiveBrush(FSlateColorBrush(FStyleColors::Select))
184 Вызывает TableRowStyle.SetInactiveBrush(FSlateColorBrush(FStyleColors::SelectInactive))
186 Вызывает StyleSet->Set("RemoteControlPanel.GroupRow", TableRowStyle)
189 Объявляет — FSlateBrush ContentAreaBrushDark = BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.f / 16.f), FLinearColor(0.5f, 0.5f, 0.5f, 1.f));
190 Объявляет — FSlateBrush ContentAreaBrushLight = BOX_BRUSH("Common/LightGroupBorder", FMargin(4.f / 16.f));
192 Объявляет — FCheckBoxStyle SwitchButtonStyle = AppStyle.GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
193 Вызывает SwitchButtonStyle.SetCheckBoxType(ESlateCheckBoxType::ToggleButton)
194 Вызывает SwitchButtonStyle.SetPadding(FMargin(4.f, 2.f))
196 Объявляет — FCheckBoxStyle AssetPathToggleButtonStyle = AppStyle.GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
197 Вызывает AssetPathToggleButtonStyle.SetCheckBoxType(ESlateCheckBoxType::ToggleButton)
198 Вызывает AssetPathToggleButtonStyle.SetUncheckedImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FStyleColors::Background))
200 Вызывает StyleSet->Set("RemoteControlPathBehaviour.AssetCheckBox", AssetPathToggleButtonStyle)
202 Объявляет — const FStyleFonts& StyleFonts = FStyleFonts::Get();
204 Объявляет — const FTextBlockStyle& NormalText = AppStyle.GetWidgetStyle<FTextBlockStyle>("NormalText");
206 Объявляет — const FTextBlockStyle HeaderText = FTextBlockStyle(NormalText) .SetFont(StyleFonts.Large);
209 Объявляет — FRCPanelStyle RCMinorPanelStyle = FRCPanelStyle() .SetFlatButtonStyle(FlatButtonStyle) .SetSwitchButtonStyle(SwitchButtonStyle) .SetToggleButtonStyle(ToggleButtonStyle) .SetContentAreaBrush(FSlateColorBrush(FStyleColors::Panel)) .SetContentAreaBrushDark(ContentAreaBrushDark) .SetContentAreaBrushLight(ContentAreaBrushLight) .SetSectionHeaderBrush(FSlateColorBrush(FStyleColors::Foldout)) .SetHeaderRowStyle(HeaderRowStyle) .SetTableRowStyle(TableRowStyle) .SetTableViewStyle(TableViewStyle) .SetHeaderTextStyle(HeaderText) .SetPanelTextStyle(NormalText) .SetSectionHeaderTextStyle(HeaderText);
227 Вызывает StyleSet->Set("RemoteControlPanel.MinorPanel", RCMinorPanelStyle)
229 Объявляет — FRCPanelStyle RCLogicControllersPanelStyle = RCMinorPanelStyle;
230 Вызывает RCLogicControllersPanelStyle.SetHeaderRowPadding(FMargin(15.f, 2.f))
233 Объявляет — FTableRowStyle ControllersTableRowStyle = RCLogicControllersPanelStyle.TableRowStyle;
234 Вызывает ControllersTableRowStyle.SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::WindowBorder))
235 Вызывает ControllersTableRowStyle.SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::WindowBorder))
237 Вызывает RCLogicControllersPanelStyle.SetTableRowStyle(ControllersTableRowStyle)
239 Вызывает StyleSet->Set("RemoteControlPanel.LogicControllersPanel", RCLogicControllersPanelStyle)
242 Объявляет — FRCPanelStyle RCBehaviourPanelStyle = RCMinorPanelStyle;
244 Объявляет — const FTextBlockStyle BehaviourPanelHeaderText = FTextBlockStyle(NormalText) .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 12));
246 Вызывает RCBehaviourPanelStyle.SetHeaderTextStyle(BehaviourPanelHeaderText)
248 Вызывает StyleSet->Set("RemoteControlPanel.BehaviourPanel", RCBehaviourPanelStyle)
```

<a id="sym-897010"></a>

## FRemoteControlPanelStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 15 · prototype

```
void FRemoteControlPanelStyle::Initialize()
```

[Разбор связанной реализации](symbols-0898.md#sym-897004)

Комментарий исходника

```
Initialize the style set.
```

<a id="sym-897011"></a>

## FRemoteControlPanelStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 20 · prototype

```
void FRemoteControlPanelStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0898.md#sym-897005)

Комментарий исходника

```
Shutdown the style set.
```

<a id="sym-897012"></a>

## FRemoteControlPanelStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 25 · prototype

```
TSharedPtr<ISlateStyle> FRemoteControlPanelStyle::Get()
```

[Разбор связанной реализации](symbols-0898.md#sym-897006)

Комментарий исходника

```
Static getter for the style set.
```

<a id="sym-897013"></a>

## FRemoteControlPanelStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 30 · prototype

```
FName FRemoteControlPanelStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0898.md#sym-897007)

Комментарий исходника

```
Static getter for the style set name.
```

<a id="sym-897014"></a>

## FRemoteControlPanelStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 33 · prototype

```
FString FRemoteControlPanelStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0898.md#sym-897008)

Комментарий исходника

```
Get a path to the module's resources folder.
```

<a id="sym-897015"></a>

## FRemoteControlPanelStyle::SetupPanelStyles

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/RemoteControlPanelStyle.h, строка 35 · prototype

```
void FRemoteControlPanelStyle::SetupPanelStyles(TSharedRef<FSlateStyleSet> InStyle)
```

[Разбор связанной реализации](symbols-0898.md#sym-897009)

<a id="sym-897016"></a>

## SRCHeaderRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 9 · function

```
void SRCHeaderRow::Construct(const FArguments & InArgs)
```

AST · строки 9–28

```
11 Записывает в bOverrideCanSelectGeneratedColumn значение InArgs._CanSelectGeneratedColumn
13 Объявляет — TArray<SHeaderRow::FColumn*> Slots;
14 Перебор — for (FColumn* const Column : InArgs.Slots)
16   Записывает в Column->bIsVisible значение !InArgs._HiddenColumnsList.Contains(Column->ColumnId)
17   Вызывает Columns.Add(Column)
18   Объявляет — SHeaderRow::FColumn* HeaderRowSlot = CreateHeaderRowColumn(*Column);
19   Вызывает Slots.Add(HeaderRowSlot)
22 Объявляет — SHeaderRow::FArguments HeaderRowArgs;
23 Записывает в HeaderRowArgs._Style значение InArgs._Style
24 Записывает в HeaderRowArgs.Slots значение Slots
25 Записывает в HeaderRowArgs._CanSelectGeneratedColumn значение InArgs._CanSelectGeneratedColumn
26 Записывает в HeaderRowArgs._HiddenColumnsList значение InArgs._HiddenColumnsList
27 Вызывает SHeaderRow::Construct(HeaderRowArgs)
```

<a id="sym-897017"></a>

## SRCHeaderRow::OnMouseButtonUp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 30 · function

```
FReply SRCHeaderRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 30–47

```
32 Если (bOverrideCanSelectGeneratedColumn && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
34   Объявляет — FVector2f SummonLocation = MouseEvent.GetScreenSpacePosition();
35   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
37   Объявляет — const bool CloseAfterSelection = true;
38   Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, nullptr);
39   Вызывает OnOverrideGenerateSelectColumnsSubMenu(MenuBuilder)
41   Вызывает FSlateApplication::Get().CloseToolTip()
42   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
43   Возвращает FReply::Handled()
46 Возвращает FReply::Unhandled()
```

<a id="sym-897018"></a>

## SRCHeaderRow::CreateHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 49 · function

```
SHeaderRow::FColumn * SRCHeaderRow::CreateHeaderRowColumn(const FColumn InColumn)
```

AST · строки 49–68

```
51 Объявляет — SHeaderRow::FColumn::FArguments SlotsArgument;
52 Записывает в SlotsArgument._ColumnId значение InColumn.ColumnId
53 Записывает в SlotsArgument._DefaultLabel значение InColumn.DefaultText
54 Записывает в SlotsArgument._HAlignHeader значение InColumn.HeaderHAlignment
55 Записывает в SlotsArgument._VAlignHeader значение InColumn.HeaderVAlignment
56 Записывает в SlotsArgument._HAlignCell значение InColumn.CellHAlignment
57 Записывает в SlotsArgument._VAlignCell значение InColumn.CellVAlignment
58 Записывает в SlotsArgument._HeaderContentPadding значение InColumn.HeaderContentPadding
59 Записывает в SlotsArgument._ShouldGenerateWidget значение InColumn.ShouldGenerateWidget
61 Объявляет — SHeaderRow::FColumn* HeaderRowSlot = new SHeaderRow::FColumn(SlotsArgument);
63 Записывает в HeaderRowSlot->Width значение InColumn.DefaultWidth
64 Записывает в HeaderRowSlot->DefaultWidth значение InColumn.DefaultWidth
65 Записывает в HeaderRowSlot->SizeRule значение InColumn.SizeRule
66 Записывает в HeaderRowSlot->bIsVisible значение InColumn.bIsVisible
67 Возвращает HeaderRowSlot
```

<a id="sym-897019"></a>

## SRCHeaderRow::RegenerateOverriddenWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 70 · function

```
void SRCHeaderRow::RegenerateOverriddenWidgets()
```

AST · строки 70–81

```
72 Вызывает ClearColumns()
74 Перебор — for (const FColumn& Column : Columns)
76   Объявляет — SHeaderRow::FColumn* HeaderRowSlot = CreateHeaderRowColumn(Column);
77   Вызывает AddColumn(*HeaderRowSlot)
80 Вызывает RefreshColumns()
```

<a id="sym-897020"></a>

## SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 83 · function

```
void SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 83–107

```
85 Перебор — for (const SRCHeaderRow::FColumn& SomeColumn : Columns)
87   Если (SomeColumn.ShouldGenerateSubMenuEntry.IsSet() && !SomeColumn.ShouldGenerateSubMenuEntry.Get())
89     Переходит к следующей итерации — continue;
92   Объявляет — const bool bCanExecuteAction = !SomeColumn.ShouldGenerateWidget.IsSet();
93   Объявляет — const FName ColumnId = SomeColumn.ColumnId;
95   Вызывает InSubMenuBuilder.AddMenuEntry( SomeColumn.DefaultText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCHeaderRow::ToggleOverriddenGeneratedColumn, ColumnId), FCanExecuteAction::CreateLambda([bCanExecuteAction]() { return bCanExecuteAction; }), FGetActionCheckState::CreateSP(this, &SRCHeaderRow::GetOverriddenGeneratedColumnCheckedState, ColumnId) ), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-897021"></a>

## SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu::__anonba8f871a0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 101 · function

```
SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu::__anonba8f871a0102()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [bCanExecuteAction]
101 Возвращает bCanExecuteAction
```

<a id="sym-897022"></a>

## SRCHeaderRow::ToggleOverriddenGeneratedColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 109 · function

```
void SRCHeaderRow::ToggleOverriddenGeneratedColumn(FName ColumnId)
```

AST · строки 109–126

```
111 Перебор — for (FColumn& SomeColumn : Columns)
113   Если (SomeColumn.ColumnId == ColumnId)
115     Если (!SomeColumn.ShouldGenerateWidget.IsSet())
117       Записывает в SomeColumn.bIsVisible значение !SomeColumn.bIsVisible
118       Вызывает RegenerateOverriddenWidgets()
121     Выходит из ближайшего цикла или switch — break;
125 Вызывает StoreHiddenColumnsSettings()
```

<a id="sym-897023"></a>

## SRCHeaderRow::GetOverriddenGeneratedColumnCheckedState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 128 · function

```
ECheckBoxState SRCHeaderRow::GetOverriddenGeneratedColumnCheckedState(FName ColumnId) const
```

AST · строки 128–131

```
130 Возвращает IsColumnGenerated(ColumnId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-897024"></a>

## SRCHeaderRow::StoreHiddenColumnsSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.cpp, строка 133 · function

```
void SRCHeaderRow::StoreHiddenColumnsSettings()
```

AST · строки 133–159

```
135 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
137 Если (!Settings)
139   Завершает вызов без значения
142 Объявляет — TSet<FName> HiddenColumns;
144 Перебор — for (const FColumn& SomeColumn : Columns)
146   Если (!SomeColumn.bIsVisible)
148     Объявляет — const FName& ColumnName = SomeColumn.ColumnId;
149     Если (URemoteControlSettings::GetExposedEntitiesColumnNames().Contains(ColumnName))
151       Вызывает HiddenColumns.Add(ColumnName)
156 Записывает в Settings->EntitiesListHiddenColumns значение HiddenColumns
157 Вызывает Settings->PostEditChange()
158 Вызывает Settings->SaveConfig()
```

<a id="sym-897025"></a>

## SRCHeaderRow::FColumn::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 22 · function

```
SRCHeaderRow::FColumn::SLATE_BEGIN_ARGS(FColumn)
```

AST · строки 22–32

```
23 Инициализирует — : _ColumnId() , _DefaultLabel() , _FillWidth(1.f) , _FixedWidth() , _HAlignHeader(HAlign_Fill) , _VAlignHeader(VAlign_Fill) , _HeaderContentPadding() , _HAlignCell(HAlign_Fill) , _VAlignCell(VAlign_Fill)
32 Пустое тело функции.
```

<a id="sym-897026"></a>

## SRCHeaderRow::FColumn::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 34 · function

```
SRCHeaderRow::FColumn::SLATE_ARGUMENT(FName,ColumnId)
```

Границы Ctags · строки 34–77

```
65 Если (InArgs._FixedWidth.IsSet())
67   Записывает в Width значение InArgs._FixedWidth.GetValue()
68   Записывает в SizeRule значение EColumnSizeMode::Fixed
70 Иначе
72   Записывает в Width значение InArgs._FillWidth
73   Записывает в SizeRule значение EColumnSizeMode::Fill
76 Записывает в DefaultWidth значение Width.Get()
```

<a id="sym-897027"></a>

## SRCHeaderRow::Column

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 96 · function

```
FColumn::FArguments SRCHeaderRow::Column(const FName & InColumnId)
```

AST · строки 96–101

```
98 Объявляет — FColumn::FArguments NewArgs;
99 Вызывает NewArgs.ColumnId(InColumnId)
100 Возвращает NewArgs
```

<a id="sym-897028"></a>

## SRCHeaderRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 103 · function

```
SRCHeaderRow::SLATE_BEGIN_ARGS(SRCHeaderRow)
```

AST · строки 103–106

```
104 Инициализирует — : _CanSelectGeneratedColumn(false) , _HiddenColumnsList({})
106 Пустое тело функции.
```

<a id="sym-897029"></a>

## SRCHeaderRow::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 108 · prototype

```
SRCHeaderRow::SLATE_STYLE_ARGUMENT(FHeaderRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-897030"></a>

## SRCHeaderRow::OnMouseButtonUp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 123 · prototype

```
FReply SRCHeaderRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897017)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-897031"></a>

## SRCHeaderRow::CreateHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 131 · prototype

```
SHeaderRow::FColumn * SRCHeaderRow::CreateHeaderRowColumn(const FColumn InColumn)
```

[Разбор связанной реализации](symbols-0898.md#sym-897018)

Комментарий исходника

```
Creates and returns a customized column object.
```

<a id="sym-897032"></a>

## SRCHeaderRow::RegenerateOverriddenWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 136 · prototype

```
void SRCHeaderRow::RegenerateOverriddenWidgets()
```

[Разбор связанной реализации](symbols-0898.md#sym-897019)

Комментарий исходника

```
Overridden method that is used to regenerate the custom column(s).
```

<a id="sym-897033"></a>

## SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 141 · prototype

```
void SRCHeaderRow::OnOverrideGenerateSelectColumnsSubMenu(FMenuBuilder & InSubMenuBuilder)
```

[Разбор связанной реализации](symbols-0898.md#sym-897020)

Комментарий исходника

```
Overridden method that is called when the user perform right click on custom column(s).
```

<a id="sym-897034"></a>

## SRCHeaderRow::ToggleOverriddenGeneratedColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 146 · prototype

```
void SRCHeaderRow::ToggleOverriddenGeneratedColumn(FName ColumnId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897022)

Комментарий исходника

```
Toggles the visibility of the overridden custom column(s).
```

<a id="sym-897035"></a>

## SRCHeaderRow::GetOverriddenGeneratedColumnCheckedState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 151 · prototype

```
ECheckBoxState SRCHeaderRow::GetOverriddenGeneratedColumnCheckedState(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897023)

Комментарий исходника

```
Rretrieves the check box state of the overridden custom column(s).
```

<a id="sym-897036"></a>

## SRCHeaderRow::StoreHiddenColumnsSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCHeaderRow.h, строка 154 · prototype

```
void SRCHeaderRow::StoreHiddenColumnsSettings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897024)

Комментарий исходника

```
Save the current settings for shown/hidden columns to Remote Control Config
```

<a id="sym-897037"></a>

## SRCLogger::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCLogger.cpp, строка 11 · function

```
void SRCLogger::Construct(const FArguments & InArgs)
```

AST · строки 11–36

```
13 Объявляет — FRemoteControlLogger& RemoteControlLogger = FRemoteControlLogger::Get();
16 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
17 Записывает в LogListingWidget значение MessageLogModule.CreateLogListingWidget(RemoteControlLogger.GetMessageLogListing().ToSharedRef())
19 Вызывает SetVisibility ( TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([]() { return FRemoteControlLogger::Get().IsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) )
27 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(2.f) [ LogListingWidget.ToSharedRef() ] ]
```

<a id="sym-897038"></a>

## SRCLogger::Construct::__anon1eb243390102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCLogger.cpp, строка 22 · function

```
SRCLogger::Construct::__anon1eb243390102()
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает FRemoteControlLogger::Get().IsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897039"></a>

## SRCLogger::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCLogger.h, строка 18 · function

```
SRCLogger::SLATE_BEGIN_ARGS(SRCLogger)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-897040"></a>

## SRCLogger::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCLogger.h, строка 21 · prototype

```
SRCLogger::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-897041"></a>

## SRCModeSwitcher::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 16 · function

```
void SRCModeSwitcher::Construct(const FArguments & InArgs)
```

AST · строки 16–58

```
18 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
20 Записывает в ActiveMode значение InArgs._DefaultMode
22 Записывает в ModeSwitched значение InArgs._OnModeSwitched
24 Если (InArgs._OnModesChanged.IsBound())
26   Вызывает ModesChanged.Add(InArgs._OnModesChanged)
29 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(RCPanelStyle->PanelPadding) .BorderImage(&RCPanelStyle->ContentAreaBrushDark) )
34 Объявляет — FRCMode* ActiveModeElem = nullptr;
37 Перебор — for (FRCMode* const Mode : InArgs.Slots)
39   Вызывает RCModes.Add(*Mode)
41   Записывает в Mode->bIsVisible значение true
43   Если (Mode->ModeId == ActiveMode)
45     Записывает в ActiveModeElem значение Mode
50 Вызывает RegenerateWidgets()
53 Если (ActiveModeElem)
55   Объявляет — constexpr bool bForceModeEnable = true;
56   Вызывает SetModeEnabled_Internal(ECheckBoxState::Checked, ActiveModeElem, bForceModeEnable)
```

<a id="sym-897042"></a>

## SRCModeSwitcher::IsModeEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 60 · function

```
ECheckBoxState SRCModeSwitcher::IsModeEnabled(FRCMode * InMode) const
```

AST · строки 60–65

```
62 Вызывает check(InMode)
64 Возвращает ActiveMode == InMode->ModeId ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-897043"></a>

## SRCModeSwitcher::RegenerateWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 67 · function

```
void SRCModeSwitcher::RegenerateWidgets()
```

AST · строки 67–184

```
69 Объявляет — TSharedRef<SHorizontalBox> ModeSwitcher = SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds);
74 Цикл — for (int32 SlotIndex = 0; SlotIndex < RCModes.Num(); ++SlotIndex)
76   Объявляет — FRCMode& SomeMode = RCModes[SlotIndex];
78   Если (SomeMode.ShouldGenerateWidget.Get(true) && SomeMode.bIsVisible)
80     Объявляет — const FText ModeLabel = FText::Format(LOCTEXT("ModeLabel", "{0}"), { SomeMode.DefaultText.IsSet() ? SomeMode.DefaultText.Get() : FText::FromString(SomeMode.ModeId.ToString() + TEXT("[LabelMissing]")) });
82     Объявляет — TSharedRef<SWidget> ContentWidget = SNullWidget::NullWidget;
84     Если (SomeMode.bShowIcon)
87       Объявляет — TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Visibility(EVisibility::HitTestInvisible) .Image(SomeMode.OptionalIcon.Get().GetIcon());
92       Записывает в ContentWidget значение SNew(SHorizontalBox) // Icon Widget + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.f, 4.f) [ IconWidget ] // Label Text + SHorizontalBox::Slot() .AutoWidth() .Padding(RCPanelStyle->HeaderRowPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ModeLabel) .TextStyle(&RCPanelStyle->PanelTextStyle) ]
115     Иначе
117       Записывает в ContentWidget значение SNew(STextBlock) .Text(ModeLabel) .TextStyle(&RCPanelStyle->PanelTextStyle)
122     Объявляет — TSharedRef<SWidget> NewModeSwitcher = SNew(SCheckBox) .Style(&RCPanelStyle->SwitchButtonStyle) .IsChecked(this, &SRCModeSwitcher::IsModeEnabled, &SomeMode) .OnCheckStateChanged(this, &SRCModeSwitcher::SetModeEnabled, &SomeMode) .HAlign(HAlign_Center) .ToolTip(SomeMode.ToolTip) .ToolTipText(SomeMode.ToolTip.IsSet() ? TAttribute<FText>() : SomeMode.DefaultTooltip.IsSet() ? SomeMode.DefaultTooltip : ModeLabel) .Padding(FMargin(4.f, 0.f)) [ ContentWidget ];
135     Выбор ветви — switch (SomeMode.SizeRule)
137       Ветка EModeWidgetSizing::Fill
138       Ветка default
141         Операция — ModeSwitcher->AddSlot() .FillWidth(SomeMode.GetWidth()) .HAlign(SomeMode.CellHAlignment) .VAlign(SomeMode.CellVAlignment) [ NewModeSwitcher ]
149         Выходит из ближайшего цикла или switch — break;
150       Ветка EModeWidgetSizing::Fixed
153         Операция — ModeSwitcher->AddSlot() .AutoWidth() .HAlign(SomeMode.CellHAlignment) .VAlign(SomeMode.CellVAlignment) [ SNew(SBox) .WidthOverride(SomeMode.GetWidth()) [ NewModeSwitcher ] ]
165         Выходит из ближайшего цикла или switch — break;
166       Ветка EModeWidgetSizing::Auto
169         Операция — ModeSwitcher->AddSlot() .AutoWidth() .HAlign(SomeMode.CellHAlignment) .VAlign(SomeMode.CellVAlignment) [ NewModeSwitcher ]
177         Выходит из ближайшего цикла или switch — break;
183 Вызывает SetContent(ModeSwitcher)
```

<a id="sym-897044"></a>

## SRCModeSwitcher::SetModeEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 186 · function

```
void SRCModeSwitcher::SetModeEnabled(ECheckBoxState NewState,FRCMode * NewMode)
```

Передаёт управление SetModeEnabled_Internal с аргументами NewState, NewMode. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает SetModeEnabled_Internal(NewState, NewMode)
```

<a id="sym-897045"></a>

## SRCModeSwitcher::SetModeEnabled_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 191 · function

```
void SRCModeSwitcher::SetModeEnabled_Internal(ECheckBoxState NewState,FRCMode * NewMode,bool bInForceModeEnabled)
```

AST · строки 191–204

```
193 Вызывает check(NewMode)
195 Если (ActiveMode != NewMode->ModeId || bInForceModeEnabled)
197   Если (NewState == ECheckBoxState::Checked)
199     Записывает в ActiveMode значение NewMode->ModeId
201     Вызывает OnModeSwitched().ExecuteIfBound(*NewMode)
```

<a id="sym-897046"></a>

## SRCModeSwitcher::GetModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 206 · function

```
const TArray<SRCModeSwitcher::FRCMode> & SRCModeSwitcher::GetModes() const
```

Границы Ctags · строки 206–209

```
208 Возвращает RCModes
```

<a id="sym-897047"></a>

## SRCModeSwitcher::AddMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 211 · function

```
void SRCModeSwitcher::AddMode(const FRCMode::FArguments & NewModeArgs)
```

AST · строки 211–216

```
213 Объявляет — SRCModeSwitcher::FRCMode NewMode = SRCModeSwitcher::FRCMode(NewModeArgs);
215 Вызывает AddMode(NewMode)
```

<a id="sym-897048"></a>

## SRCModeSwitcher::AddMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 218 · function

```
void SRCModeSwitcher::AddMode(FRCMode & NewMode)
```

AST · строки 218–223

```
220 Объявляет — int32 InsertIdx = RCModes.Num();
222 Вызывает InsertMode(NewMode, InsertIdx)
```

<a id="sym-897049"></a>

## SRCModeSwitcher::InsertMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 225 · function

```
void SRCModeSwitcher::InsertMode(const FRCMode::FArguments & NewModeArgs,int32 InsertIdx)
```

AST · строки 225–230

```
227 Объявляет — SRCModeSwitcher::FRCMode NewMode = SRCModeSwitcher::FRCMode(NewModeArgs);
229 Вызывает InsertMode(NewMode, InsertIdx)
```

<a id="sym-897050"></a>

## SRCModeSwitcher::InsertMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 232 · function

```
void SRCModeSwitcher::InsertMode(FRCMode & NewMode,int32 InsertIdx)
```

AST · строки 232–246

```
234 Вызывает check(NewMode.ModeId != NAME_None)
236 Если (NewMode.bIsDefault)
238   Записывает в ActiveMode значение NewMode.ModeId
241 Вызывает RCModes.Insert(NewMode, InsertIdx)
243 Вызывает ModesChanged.Broadcast(SharedThis(this))
245 Вызывает RegenerateWidgets()
```

<a id="sym-897051"></a>

## SRCModeSwitcher::RemoveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 248 · function

```
void SRCModeSwitcher::RemoveMode(const FName & InModeId)
```

AST · строки 248–265

```
250 Вызывает check(InModeId != NAME_None)
252 Цикл — for (int32 SlotIndex = RCModes.Num() - 1; SlotIndex >= 0; --SlotIndex)
254   Объявляет — FRCMode& RCMode = RCModes[SlotIndex];
256   Если (RCMode.ModeId == InModeId)
258     Вызывает RCModes.RemoveAt(SlotIndex)
262 Вызывает ModesChanged.Broadcast(SharedThis(this))
264 Вызывает RegenerateWidgets()
```

<a id="sym-897052"></a>

## SRCModeSwitcher::RefreshModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 267 · function

```
void SRCModeSwitcher::RefreshModes()
```

Передаёт управление RegenerateWidgets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает RegenerateWidgets()
```

<a id="sym-897053"></a>

## SRCModeSwitcher::ClearModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.cpp, строка 272 · function

```
void SRCModeSwitcher::ClearModes()
```

AST · строки 272–284

```
274 Объявляет — const bool bHadModeSwitches = RCModes.Num() > 0;
276 Вызывает RCModes.Empty()
278 Если (bHadModeSwitches)
280   Вызывает ModesChanged.Broadcast(SharedThis(this))
283 Вызывает RegenerateWidgets()
```

<a id="sym-897054"></a>

## SRCModeSwitcher::FRCMode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 38 · function

```
SRCModeSwitcher::FRCMode::SLATE_BEGIN_ARGS(FRCMode)
```

AST · строки 38–48

```
39 Инициализирует — : _ModeId() , _DefaultLabel() , _DefaultTooltip() , _ToolTip() , _FillWidth(1.0f) , _FixedWidth() , _HAlignCell(HAlign_Fill) , _VAlignCell(VAlign_Fill) , _IsDefault(false)
48 Пустое тело функции.
```

<a id="sym-897055"></a>

## SRCModeSwitcher::FRCMode::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 50 · function

```
SRCModeSwitcher::FRCMode::SLATE_ARGUMENT(FName,ModeId)
```

Границы Ctags · строки 50–105

```
86 Если ( InArgs._FixedWidth.IsSet() )
88   Записывает в Width значение InArgs._FixedWidth.GetValue()
89   Записывает в SizeRule значение EModeWidgetSizing::Fixed
91 Иначе
91   Если ( InArgs._FillWidth.IsSet() )
93     Записывает в Width значение InArgs._FillWidth
94     Записывает в SizeRule значение EModeWidgetSizing::Fill
96   Иначе
98     Записывает в SizeRule значение EModeWidgetSizing::Auto
101 Если (OptionalIcon.IsSet())
103   Записывает в bShowIcon значение true
```

<a id="sym-897056"></a>

## SRCModeSwitcher::FRCMode::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 107 · function

```
bool SRCModeSwitcher::FRCMode::operator ==(const FRCMode & OtherMode)
```

Результат определяет оператор == для левого операнда ModeId и правого операнда OtherMode.ModeId.

AST · строки 107–110

```
109 Возвращает ModeId == OtherMode.ModeId
```

<a id="sym-897057"></a>

## SRCModeSwitcher::FRCMode::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 112 · function

```
bool SRCModeSwitcher::FRCMode::operator ==(const FRCMode & OtherMode) const
```

Результат определяет оператор == для левого операнда ModeId и правого операнда OtherMode.ModeId.

AST · строки 112–115

```
114 Возвращает ModeId == OtherMode.ModeId
```

<a id="sym-897058"></a>

## SRCModeSwitcher::FRCMode::SetWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 119 · function

```
void SRCModeSwitcher::FRCMode::SetWidth(float NewWidth)
```

Выполняет присваивание Width из NewWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в Width значение NewWidth
```

<a id="sym-897059"></a>

## SRCModeSwitcher::FRCMode::GetWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 124 · function

```
float SRCModeSwitcher::FRCMode::GetWidth() const
```

Возвращает результат Width.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Width.Get()
```

<a id="sym-897060"></a>

## SRCModeSwitcher::Mode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 170 · function

```
FRCMode::FArguments SRCModeSwitcher::Mode(const FName & InModeId)
```

AST · строки 170–175

```
172 Объявляет — FRCMode::FArguments NewArgs;
173 Вызывает NewArgs.ModeId(InModeId)
174 Возвращает NewArgs
```

<a id="sym-897061"></a>

## SRCModeSwitcher::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 178 · prototype

```
SRCModeSwitcher::DECLARE_DELEGATE_OneParam(FOnModeSwitched,const FRCMode &)
```

Явное объявление · строки 178–178

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModeSwitched,const FRCMode &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897062"></a>

## SRCModeSwitcher::OnModeSwitched

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 179 · function

```
FOnModeSwitched & SRCModeSwitcher::OnModeSwitched()
```

Границы Ctags · строки 179–179

```
179 Возвращает ModeSwitched
```

<a id="sym-897063"></a>

## SRCModeSwitcher::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 182 · prototype

```
SRCModeSwitcher::DECLARE_EVENT_OneParam(SRCModeSwitcher,FModesChanged,const TSharedRef<SRCModeSwitcher> &)
```

Явное объявление · строки 182–182

```
Объявляет событие. Аргументы объявления — (SRCModeSwitcher,FModesChanged,const TSharedRef<SRCModeSwitcher> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-897064"></a>

## SRCModeSwitcher::OnModesChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 183 · function

```
FModesChanged * SRCModeSwitcher::OnModesChanged()
```

Применяет унарный оператор & к ModesChanged и возвращает результат.

AST · строки 183–183

```
183 Возвращает &ModesChanged
```

<a id="sym-897065"></a>

## SRCModeSwitcher::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 185 · function

```
SRCModeSwitcher::SLATE_BEGIN_ARGS(SRCModeSwitcher)
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-897066"></a>

## SRCModeSwitcher::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 190 · prototype

```
FRCMode SRCModeSwitcher::SLATE_ARGUMENT(FName,DefaultMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-897067"></a>

## SRCModeSwitcher::GetModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 201 · prototype

```
const TArray<FRCMode> & SRCModeSwitcher::GetModes() const
```

Комментарий исходника

```
@return the Modes driven by the mode switcher.
```

<a id="sym-897068"></a>

## SRCModeSwitcher::AddMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 204 · prototype

```
void SRCModeSwitcher::AddMode(const FRCMode::FArguments & NewModeArgs)
```

[Разбор связанной реализации](symbols-0898.md#sym-897047)

Комментарий исходника

```
Adds a mode to the mode switcher.
```

<a id="sym-897069"></a>

## SRCModeSwitcher::AddMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 205 · prototype

```
void SRCModeSwitcher::AddMode(FRCMode & NewMode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897048)

<a id="sym-897070"></a>

## SRCModeSwitcher::InsertMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 208 · prototype

```
void SRCModeSwitcher::InsertMode(const FRCMode::FArguments & NewModeArgs,int32 InsertIdx)
```

[Разбор связанной реализации](symbols-0898.md#sym-897049)

Комментарий исходника

```
Inserts a mode at the specified index in the mode switcher.
```

<a id="sym-897071"></a>

## SRCModeSwitcher::InsertMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 209 · prototype

```
void SRCModeSwitcher::InsertMode(FRCMode & NewMode,int32 InsertIdx)
```

[Разбор связанной реализации](symbols-0898.md#sym-897050)

<a id="sym-897072"></a>

## SRCModeSwitcher::RemoveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 212 · prototype

```
void SRCModeSwitcher::RemoveMode(const FName & InModeId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897051)

Комментарий исходника

```
Removes a mode from the mode switcher.
```

<a id="sym-897073"></a>

## SRCModeSwitcher::RefreshModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 215 · prototype

```
void SRCModeSwitcher::RefreshModes()
```

[Разбор связанной реализации](symbols-0898.md#sym-897052)

Комментарий исходника

```
Force refreshing of the mode widgets
```

<a id="sym-897074"></a>

## SRCModeSwitcher::ClearModes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 218 · prototype

```
void SRCModeSwitcher::ClearModes()
```

[Разбор связанной реализации](symbols-0898.md#sym-897053)

Комментарий исходника

```
Removes all modes from the mode switcher.
```

<a id="sym-897075"></a>

## SRCModeSwitcher::IsModeEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 223 · prototype

```
ECheckBoxState SRCModeSwitcher::IsModeEnabled(FRCMode * InMode) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897042)

Комментарий исходника

```
Retrieves whether the given mode is enabled or not.
```

<a id="sym-897076"></a>

## SRCModeSwitcher::RegenerateWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 226 · prototype

```
void SRCModeSwitcher::RegenerateWidgets()
```

[Разбор связанной реализации](symbols-0898.md#sym-897043)

Комментарий исходника

```
Regenerates all widgets in the mode switcher.
```

<a id="sym-897077"></a>

## SRCModeSwitcher::SetModeEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 229 · prototype

```
void SRCModeSwitcher::SetModeEnabled(ECheckBoxState NewState,FRCMode * NewMode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897044)

Комментарий исходника

```
Sets the given mode as active.
```

<a id="sym-897078"></a>

## SRCModeSwitcher::SetModeEnabled_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCModeSwitcher.h, строка 237 · prototype

```
void SRCModeSwitcher::SetModeEnabled_Internal(ECheckBoxState NewState,FRCMode * NewMode,bool bInForceModeEnabled=false)
```

[Разбор связанной реализации](symbols-0898.md#sym-897045)

Комментарий исходника

```
Sets the given mode as active. Also allows to force the operation.
Useful e.g. when Widget is being created and the current mode already matches the required one.
```

<a id="sym-897079"></a>

## SRCPanelDragHandle::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelDragHandle.h, строка 21 · function

```
SRCPanelDragHandle::SLATE_BEGIN_ARGS(SRCPanelDragHandle)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-897080"></a>

## SRCPanelDragHandle::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelDragHandle.h, строка 23 · function

```
SRCPanelDragHandle::SLATE_ARGUMENT(TSharedPtr<DragDropWidgetType>,Widget)
```

Границы Ctags · строки 23–49

```
28 Записывает в Widget значение InArgs._Widget
29 Записывает в Id значение MoveTemp(InId)
31 Вызывает SetCursor(EMouseCursor::GrabHand)
33 Операция — ChildSlot [ SNew(SBox) .WidthOverride(25.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] ]
```

<a id="sym-897081"></a>

## SRCPanelDragHandle::OnMouseButtonDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelDragHandle.h, строка 51 · function

```
FReply SRCPanelDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–54

```
53 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-897082"></a>

## SRCPanelDragHandle::OnDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelDragHandle.h, строка 56 · function

```
FReply SRCPanelDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 56–68

```
58 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
60   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = CreateDragDropOperation();
61   Если (DragDropOp.IsValid())
63     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
67 Возвращает FReply::Unhandled()
```

<a id="sym-897083"></a>

## SRCPanelDragHandle::CreateDragDropOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelDragHandle.h, строка 70 · function

```
TSharedPtr<FDragDropOperation> SRCPanelDragHandle::CreateDragDropOperation()
```

AST · строки 70–79

```
72 Если (TSharedPtr<DragDropWidgetType> WidgetPtr = Widget.Pin())
74   Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOperation = MakeShared<DragDropType>(Widget.Pin(), Id);
75   Вызывает DragDropOperation->Construct()
76   Возвращает DragDropOperation
78 Возвращает nullptr
```

<a id="sym-897084"></a>

## SRCPanelExposedActor::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 18 · function

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedActor::MakeInstance(const FGenerateWidgetArgs & Args)
```

AST · строки 18–23

```
20 Возвращает SNew(SRCPanelExposedActor, StaticCastSharedPtr<FRemoteControlActor>(Args.Entity), Args.Preset, Args.ColumnSizeData) .LiveMode(Args.bIsInLiveMode) .CommandList(Args.CommandList)
```

<a id="sym-897085"></a>

## SRCPanelExposedActor::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 25 · function

```
void SRCPanelExposedActor::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlActor> InWeakActor,URemoteControlPreset * InPreset,FRCColumnSizeData InColumnSizeData)
```

AST · строки 25–54

```
27 Объявляет — FString ActorPath;
29 Объявляет — const TSharedPtr<FRemoteControlActor> Actor = InWeakActor.Pin();
30 Если (ensure(Actor))
32   Объявляет — FInitParams InitParams;
33   Записывает в InitParams.Preset значение InPreset
34   Записывает в InitParams.EntityId значение Actor->GetId()
35   Записывает в InitParams.bLiveMode значение InArgs._LiveMode
36   Записывает в InitParams.CommandList значение InArgs._CommandList
37   Вызывает Initialize(InitParams)
39   Записывает в ColumnSizeData значение MoveTemp(InColumnSizeData)
40   Записывает в WeakPreset значение InPreset
41   Записывает в bLiveMode значение InArgs._LiveMode
42   Записывает в WeakActor значение MoveTemp(InWeakActor)
44   Если (AActor* ResolvedActor = Actor->GetActor())
46     Записывает в ActorPath значение ResolvedActor->GetPathName()
50 Операция — ChildSlot [ RecreateWidget(MoveTemp(ActorPath)) ]
```

<a id="sym-897086"></a>

## SRCPanelExposedActor::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 56 · function

```
SRCPanelTreeNode::ENodeType SRCPanelExposedActor::GetRCType() const
```

AST · строки 56–59

```
58 Возвращает ENodeType::Actor
```

<a id="sym-897087"></a>

## SRCPanelExposedActor::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 61 · function

```
void SRCPanelExposedActor::Refresh()
```

AST · строки 61–77

```
63 Вызывает SRCPanelExposedEntity::Refresh()
65 Если (TSharedPtr<FRemoteControlActor> RCActor = WeakActor.Pin())
67   Записывает в CachedLabel значение RCActor->GetLabel()
69   Если (AActor* Actor = RCActor->GetActor())
71     Вызывает ChildSlot.AttachWidget(RecreateWidget(Actor->GetPathName()))
72     Завершает вызов без значения
76 Вызывает ChildSlot.AttachWidget(RecreateWidget(FString()))
```

<a id="sym-897088"></a>

## SRCPanelExposedActor::RecreateWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 79 · function

```
TSharedRef<SWidget> SRCPanelExposedActor::RecreateWidget(const FString & Path)
```

AST · строки 79–132

```
82 Если (Preset.IsValid() && Preset->IsEmbeddedPreset())
84   Объявляет — FText ActorName = LOCTEXT("MissingReference", "Unable to find reference");
86   Если (TSharedPtr<FRemoteControlActor> RCActor = WeakActor.Pin())
88     Если (RCActor->GetActor())
90       Записывает в ActorName значение FText::AsCultureInvariant(RCActor->GetActor()->GetActorLabel())
94   Объявляет — TSharedRef<STextBlock> ActorNameText = SNew(STextBlock) .Text(ActorName) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8));
98   Объявляет — TSharedRef<SComboButton> ActorButton = SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ButtonContent() [ ActorNameText ] .OnGetMenuContent(this, &SRCPanelExposedActor::CreateEmbeddedPresetActorPicker);
106   Возвращает CreateEntityWidget(MoveTemp(ActorButton))
110 Объявляет — TSharedRef<SObjectPropertyEntryBox> EntryBox = SNew(SObjectPropertyEntryBox) .ObjectPath(Path) .AllowedClass(AActor::StaticClass()) .OnObjectChanged(this, &SRCPanelExposedActor::OnChangeActor) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .NewAssetFactories(TArray<UFactory*>());
119 Объявляет — float MinWidth = 0.f;
120 Объявляет — float MaxWidth = 0.f;
121 Вызывает EntryBox->GetDesiredWidth(MinWidth, MaxWidth)
123 Объявляет — TSharedRef<SWidget> ValueWidget = SNew(SBox) .MinDesiredWidth(MinWidth) .MaxDesiredWidth(MaxWidth) [ MoveTemp(EntryBox) ];
131 Возвращает CreateEntityWidget(MoveTemp(ValueWidget))
```

<a id="sym-897089"></a>

## SRCPanelExposedActor::OnChangeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 134 · function

```
void SRCPanelExposedActor::OnChangeActor(const FAssetData & AssetData)
```

AST · строки 134–140

```
136 Если (AActor* Actor = Cast<AActor>(AssetData.GetAsset()))
138   Вызывает OnChangeActor(Actor)
```

<a id="sym-897090"></a>

## SRCPanelExposedActor::OnChangeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 142 · function

```
void SRCPanelExposedActor::OnChangeActor(AActor * Actor)
```

AST · строки 142–150

```
144 Если (TSharedPtr<FRemoteControlActor> RCActor = WeakActor.Pin())
146   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeExposedActor", "Change Exposed Actor"));
147   Вызывает RCActor->SetActor(Actor)
148   Вызывает ChildSlot.AttachWidget(RecreateWidget(Actor->GetPathName()))
```

<a id="sym-897091"></a>

## SRCPanelExposedActor::CreateEmbeddedPresetActorPicker

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.cpp, строка 152 · function

```
TSharedRef<SWidget> SRCPanelExposedActor::CreateEmbeddedPresetActorPicker()
```

AST · строки 152–167

```
154 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
155 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
156 Объявляет — constexpr bool bAllowPIE = false;
157 Объявляет — UWorld* PresetWorld = URemoteControlPreset::GetWorld(Preset.Get(), bAllowPIE);
159 Объявляет — TSharedRef<SWidget> ActorPicker = SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateSP(this, &SRCPanelExposedActor::OnChangeActor), PresetWorld );
166 Возвращает ActorPicker
```

<a id="sym-897092"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUnexposeActor,const FGuid &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUnexposeActor,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897093"></a>

## SRCPanelExposedActor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 24 · function

```
SRCPanelExposedActor::SLATE_BEGIN_ARGS(SRCPanelExposedActor)
```

AST · строки 24–26

```
25 Инициализирует — : _LiveMode(false)
26 Пустое тело функции.
```

<a id="sym-897094"></a>

## SRCPanelExposedActor::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 27 · prototype

```
SRCPanelExposedActor::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-897095"></a>

## SRCPanelExposedActor::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 33 · prototype

```
void SRCPanelExposedActor::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlActor> InWeakActor,URemoteControlPreset * InPreset,FRCColumnSizeData InColumnSizeData)
```

[Разбор связанной реализации](symbols-0898.md#sym-897085)

<a id="sym-897096"></a>

## SRCPanelExposedActor::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 36 · prototype

```
ENodeType SRCPanelExposedActor::GetRCType() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897086)

Комментарий исходника

```
~ Begin SRCPanelTreeNode interface
```

<a id="sym-897097"></a>

## SRCPanelExposedActor::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 37 · prototype

```
void SRCPanelExposedActor::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897087)

<a id="sym-897098"></a>

## SRCPanelExposedActor::RecreateWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 42 · prototype

```
TSharedRef<SWidget> SRCPanelExposedActor::RecreateWidget(const FString & Path)
```

[Разбор связанной реализации](symbols-0898.md#sym-897088)

Комментарий исходника

```
Regenerate this row's content.
```

<a id="sym-897099"></a>

## SRCPanelExposedActor::OnChangeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 44 · prototype

```
void SRCPanelExposedActor::OnChangeActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0898.md#sym-897089)

Комментарий исходника

```
Handle the user selecting a different actor to expose.
```

<a id="sym-897100"></a>

## SRCPanelExposedActor::OnChangeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 46 · prototype

```
void SRCPanelExposedActor::OnChangeActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897090)

Комментарий исходника

```
Handle direct actor value event instead of by asset.
```

<a id="sym-897101"></a>

## SRCPanelExposedActor::CreateEmbeddedPresetActorPicker

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedActor.h, строка 48 · prototype

```
TSharedRef<SWidget> SRCPanelExposedActor::CreateEmbeddedPresetActorPicker()
```

[Разбор связанной реализации](symbols-0898.md#sym-897091)

Комментарий исходника

```
Creates an actor picker for hosted presets because the engine default one cannot use custom worlds.
```

<a id="sym-897102"></a>

## SRCPanelExposedEntitiesGroup::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 14 · function

```
void SRCPanelExposedEntitiesGroup::Construct(const FArguments & InArgs,ERCFieldGroupType InFieldGroupType,URemoteControlPreset * Preset)
```

AST · строки 14–23

```
16 Записывает в FieldKey значение InArgs._FieldKey
17 Записывает в GroupType значение InFieldGroupType
18 Записывает в PresetWeak значение Preset
19 Записывает в OnGroupPropertyIdChangedDelegate значение InArgs._OnGroupPropertyIdChanged
21 Объявляет — const FMakeNodeWidgetArgs Args = CreateNodeWidgetArgs();
22 Вызывает MakeNodeWidget(Args)
```

<a id="sym-897103"></a>

## SRCPanelExposedEntitiesGroup::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 25 · function

```
TSharedRef<SWidget> SRCPanelExposedEntitiesGroup::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

AST · строки 25–42

```
27 Объявляет — const FRemoteControlUIModule& RemoteControlUIModule = FModuleManager::GetModuleChecked<FRemoteControlUIModule>("RemoteControlUI");
28 Объявляет — const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory>* CustomFactoryPtr = RemoteControlUIModule.GetExposedEntitiesGroupWidgetFactory(ForColumnName, InActiveProtocol);
29 Если (CustomFactoryPtr)
31   Объявляет — const FRCPanelExposedEntitiesGroupWidgetFactoryArgs Args( PresetWeak, GetChildProperties() );
36   Возвращает (*CustomFactoryPtr)->MakeWidget(Args)
38 Иначе
40   Возвращает SRCPanelTreeNode::GetWidget(ForColumnName, InActiveProtocol)
```

<a id="sym-897104"></a>

## SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 44 · function

```
SRCPanelTreeNode::FMakeNodeWidgetArgs SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs()
```

AST · строки 44–94

```
46 Объявляет — FMakeNodeWidgetArgs Args;
48 Записывает в Args.PropertyIdWidget значение SNew(SBox) [ SNew(SEditableTextBox) .Justification(ETextJustify::Left) .MinDesiredWidth(50.f) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .ClearKeyboardFocusOnCommit(true) .Text_Lambda([this]{ return FText::FromName(PropertyIdName); }) .OnTextCommitted(this, &SRCPanelExposedEntitiesGroup::OnPropertyIdTextCommitted) ]
60 Записывает в Args.OwnerNameWidget значение SNew(SBox) .HeightOverride(25) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]{ return OwnerDisplayName; }) ]
68 Объявляет — FText GroupText;
70 Выбор ветви — switch (GroupType)
72   Ветка ERCFieldGroupType::PropertyId
73     Записывает в GroupText значение LOCTEXT("GroupPropertyId", "Group by Id")
74     Выходит из ближайшего цикла или switch — break;
76   Ветка ERCFieldGroupType::Owner
77     Записывает в GroupText значение LOCTEXT("GroupOwner", "Group by Owner")
78     Выходит из ближайшего цикла или switch — break;
81 Записывает в Args.NameWidget значение SNew(SBox) .HeightOverride(25) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GroupText) ]
89 Записывает в Args.SubObjectPathWidget значение SNullWidget::NullWidget
90 Записывает в Args.ValueWidget значение SNullWidget::NullWidget
91 Записывает в Args.ResetButton значение SNullWidget::NullWidget
93 Возвращает Args
```

<a id="sym-897105"></a>

## SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs::__anon271886330102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 56 · function

```
SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs::__anon271886330102
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Возвращает FText::FromName(PropertyIdName)
```

<a id="sym-897106"></a>

## SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs::__anon271886330202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 65 · function

```
SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs::__anon271886330202
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает OwnerDisplayName
```

<a id="sym-897107"></a>

## SRCPanelExposedEntitiesGroup::OnPropertyIdTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 96 · function

```
void SRCPanelExposedEntitiesGroup::OnPropertyIdTextCommitted(const FText & InText,ETextCommit::Type InTextCommitType)
```

AST · строки 96–125

```
98 Если (!PresetWeak.IsValid() || PresetWeak.IsStale())
100   Завершает вызов без значения
103 Объявляет — const FName NewId = FName(InText.ToString());
105 Если (FieldKey.Compare(NewId) == 0)
107   Завершает вызов без значения
110 Объявляет — URemoteControlPreset* Preset = PresetWeak.Get();
111 Записывает в FieldKey значение NewId
113 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Child : ChildWidgets)
115   Объявляет — TWeakPtr<FRemoteControlField> ExposedField = Preset->GetExposedEntity<FRemoteControlField>(Child->GetRCId());
116   Если (ExposedField.IsValid())
118     Записывает в ExposedField.Pin()->PropertyId значение NewId
119     Вызывает Child->SetPropertyId(NewId)
120     Вызывает Preset->UpdateIdentifiedField(ExposedField.Pin().ToSharedRef())
124 Вызывает OnGroupPropertyIdChangedDelegate.ExecuteIfBound()
```

<a id="sym-897108"></a>

## SRCPanelExposedEntitiesGroup::AssignChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 127 · function

```
void SRCPanelExposedEntitiesGroup::AssignChildren(const TArray<TSharedPtr<SRCPanelTreeNode>> & InFieldEntities)
```

AST · строки 127–168

```
129 Вызывает ChildWidgets.Empty()
131 Записывает в OwnerDisplayName значение FText::GetEmpty()
132 Записывает в PropertyIdName значение NAME_None
134 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Entity : InFieldEntities)
136   Если (const TSharedPtr<SRCPanelExposedField> ExposedField = StaticCastSharedPtr<SRCPanelExposedField>(Entity))
138     Объявляет — const FName FieldPropertyId = ExposedField->GetPropertyId();
140     Объявляет — const bool bOwnerMatch = GroupType == ERCFieldGroupType::Owner && ExposedField->GetOwnerPathName() == FieldKey;
141     Объявляет — const bool bPropertyIdMatch = GroupType == ERCFieldGroupType::PropertyId && FieldPropertyId == FieldKey;
143     Если (bOwnerMatch || bPropertyIdMatch)
145       Вызывает ChildWidgets.Add(Entity)
147       Объявляет — const FText FieldOwnerDisplayName = ExposedField->GetOwnerDisplayName();
148       Если (OwnerDisplayName.IsEmpty())
150         Записывает в OwnerDisplayName значение FieldOwnerDisplayName
152       Иначе
152         Если (!OwnerDisplayName.EqualTo(FieldOwnerDisplayName))
154           Записывает в OwnerDisplayName значение LOCTEXT("MultipleValues", "Multiple Values")
157       Если (PropertyIdName == NAME_None)
159         Записывает в PropertyIdName значение FieldPropertyId
161       Иначе
161         Если (PropertyIdName != FieldPropertyId)
163           Записывает в PropertyIdName значение TEXT("Multiple Values")
```

<a id="sym-897109"></a>

## SRCPanelExposedEntitiesGroup::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 170 · function

```
void SRCPanelExposedEntitiesGroup::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

AST · строки 170–174

```
172 Вызывает OutChildren.Append(ChildWidgets)
173 Вызывает SRCPanelTreeNode::GetNodeChildren(OutChildren)
```

<a id="sym-897110"></a>

## SRCPanelExposedEntitiesGroup::GetChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.cpp, строка 176 · function

```
TArray<TSharedRef<FRemoteControlProperty>> SRCPanelExposedEntitiesGroup::GetChildProperties() const
```

AST · строки 176–198

```
178 Объявляет — URemoteControlPreset* Preset = PresetWeak.Get();
179 Если (!Preset)
181   Возвращает {}
184 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> Children;
185 Вызывает GetNodeChildren(Children)
187 Объявляет — TArray<TSharedRef<FRemoteControlProperty>> ChildProperties;
188 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Child : Children)
190   Объявляет — const TWeakPtr<FRemoteControlProperty> WeakProperty = Child.IsValid() ? Preset->GetExposedEntity<FRemoteControlProperty>(Child->GetRCId()) : nullptr;
191   Если (WeakProperty.IsValid())
193     Вызывает ChildProperties.Add(WeakProperty.Pin().ToSharedRef())
197 Возвращает ChildProperties
```

<a id="sym-897111"></a>

## SRCPanelExposedEntitiesGroup::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 19 · function

```
SRCPanelExposedEntitiesGroup::SLATE_BEGIN_ARGS(SRCPanelExposedEntitiesGroup)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-897112"></a>

## SRCPanelExposedEntitiesGroup::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 22 · function

```
SRCPanelExposedEntitiesGroup::SLATE_EVENT(FOnGroupPropertyIdChanged,OnGroupPropertyIdChanged)
```

Границы Ctags · строки 22–30

```
30 Возвращает ENodeType::FieldGroup
```

<a id="sym-897113"></a>

## SRCPanelExposedEntitiesGroup::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 34 · prototype

```
void SRCPanelExposedEntitiesGroup::Construct(const FArguments & InArgs,ERCFieldGroupType InFieldGroupType,URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0898.md#sym-897102)

<a id="sym-897114"></a>

## SRCPanelExposedEntitiesGroup::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 37 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntitiesGroup::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

[Разбор связанной реализации](symbols-0898.md#sym-897103)

Комментарий исходника

```
~ Begin SRCPanelTreeNode interface
```

<a id="sym-897115"></a>

## SRCPanelExposedEntitiesGroup::AssignChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 44 · prototype

```
void SRCPanelExposedEntitiesGroup::AssignChildren(const TArray<TSharedPtr<SRCPanelTreeNode>> & InFieldEntities)
```

[Разбор связанной реализации](symbols-0898.md#sym-897108)

Комментарий исходника

```
Take the current fields in RC and assign them to its child widgets based on the group key
@param InFieldEntities Current fields exposed in RC
```

<a id="sym-897116"></a>

## SRCPanelExposedEntitiesGroup::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 47 · prototype

```
void SRCPanelExposedEntitiesGroup::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897109)

Комментарий исходника

```
Get this tree node's children.
```

<a id="sym-897117"></a>

## SRCPanelExposedEntitiesGroup::HasChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 50 · function

```
bool SRCPanelExposedEntitiesGroup::HasChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-897118"></a>

## SRCPanelExposedEntitiesGroup::GetGroupType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 53 · function

```
ERCFieldGroupType SRCPanelExposedEntitiesGroup::GetGroupType() const
```

AST · строки 53–53

```
53 Возвращает GroupType
```

<a id="sym-897119"></a>

## SRCPanelExposedEntitiesGroup::GetFieldKey

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 56 · function

```
FName SRCPanelExposedEntitiesGroup::GetFieldKey() const
```

AST · строки 56–56

```
56 Возвращает FieldKey
```

<a id="sym-897120"></a>

## SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 60 · prototype

```
FMakeNodeWidgetArgs SRCPanelExposedEntitiesGroup::CreateNodeWidgetArgs()
```

[Разбор связанной реализации](symbols-0898.md#sym-897104)

Комментарий исходника

```
Create the node Args for this class that will be used to create the widget
```

<a id="sym-897121"></a>

## SRCPanelExposedEntitiesGroup::OnPropertyIdTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 67 · prototype

```
void SRCPanelExposedEntitiesGroup::OnPropertyIdTextCommitted(const FText & InText,ETextCommit::Type InTextCommitType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897107)

Комментарий исходника

```
Called when the text label is renamed
@param InText New Text
@param InTextCommitType Type of commit, look at ETextCommit for more information
```

<a id="sym-897122"></a>

## SRCPanelExposedEntitiesGroup::GetChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesGroup.h, строка 70 · prototype

```
TArray<TSharedRef<FRemoteControlProperty>> SRCPanelExposedEntitiesGroup::GetChildProperties() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897110)

Комментарий исходника

```
Returns the properties that are children of this group
```

<a id="sym-897123"></a>

## SEntityRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 60 · function

```
SEntityRow::SLATE_BEGIN_ARGS(SEntityRow)
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-897124"></a>

## SEntityRow::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 63 · function

```
SEntityRow::SLATE_ATTRIBUTE(FName,ActiveProtocol)
```

Границы Ctags · строки 63–98

```
79 Записывает в ActiveProtocol значение InArgs._ActiveProtocol
80 Записывает в Entity значение InArgs._Entity
82 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments() .OnCanAcceptDrop_Lambda( [](const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<SRCPanelTreeNode> Node) { return InDropZone; }) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .OnDragEnter(InArgs._OnDragEnter) .OnDragLeave(InArgs._OnDragLeave) .ExpanderStyleSet(&FCoreStyle::Get()) .Padding(InArgs._Padding) .ShowWires(false) .Style(InArgs._Style);
97 Вызывает FSuperRowType::Construct(SuperArgs, OwnerTableView)
```

<a id="sym-897125"></a>

## SEntityRow::SLATE_ATTRIBUTE::__anoneb099b220102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 85 · function

```
SEntityRow::SLATE_ATTRIBUTE::__anoneb099b220102(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<SRCPanelTreeNode> Node)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает InDropZone
```

<a id="sym-897126"></a>

## SEntityRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 100 · function

```
TSharedRef<SWidget> SEntityRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 100–140

```
102 Если (Entity.IsValid())
104   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand);
107   Если (InColumnName == RemoteControlPresetColumns::OwnerName)
109     Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) .ShouldDrawWires(false) ]
121   Объявляет — EHorizontalAlignment HorizontalAlignment = HAlign_Fill;
122   Если (InColumnName == RemoteControlPresetColumns::Status || InColumnName == RemoteControlPresetColumns::BindingStatus)
124     Записывает в HorizontalAlignment значение HAlign_Center
127   Операция — HorizontalBox->AddSlot() .FillWidth(1.f) .Padding(2.f, 0.f) .HAlign(HorizontalAlignment) .VAlign(VAlign_Center) [ Entity->GetWidget(InColumnName, ActiveProtocol.Get(NAME_None)) ]
136   Возвращает HorizontalBox
139 Возвращает SNullWidget::NullWidget
```

<a id="sym-897127"></a>

## SEntityRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 144 · function

```
FReply SEntityRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 144–158

```
146 Если (Entity.IsValid() && Entity->GetRCType() != SRCPanelTreeNode::FieldGroup)
148   Если (const TSharedPtr<SRCPanelExposedEntity> ExposedEntityWidget = StaticCastSharedPtr<SRCPanelExposedEntity>(Entity))
150     Если (const TSharedPtr<FRemoteControlEntity> ExposedEntity = ExposedEntityWidget->GetEntity())
152       Вызывает FRemoteControlUIModule::Get().SelectSource(ExposedEntity)
157 Возвращает FSuperRowType::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-897128"></a>

## SRCPanelExposedEntitiesList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 169 · function

```
void SRCPanelExposedEntitiesList::Construct(const FArguments & InArgs,URemoteControlPreset * InPreset,TWeakPtr<FRCPanelWidgetRegistry> InWidgetRegistry)
```

AST · строки 169–505

```
171 Записывает в CommandList значение MakeShared<FUICommandList>()
173 Если (InArgs._CommandList.IsValid())
175   Вызывает CommandList->Append(InArgs._CommandList.ToSharedRef())
178 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
180 Вызывает CommandList->MapAction( Commands.SelectSource, FUIAction(FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::SelectSource_Execute)) )
185 Записывает в bIsInLiveMode значение InArgs._LiveMode
186 Записывает в bIsInProtocolsMode значение InArgs._ProtocolsMode
187 Записывает в PresetWeak значение InPreset
188 Записывает в OnEntityListUpdatedDelegate значение InArgs._OnEntityListUpdated
189 Записывает в WidgetRegistry значение MoveTemp(InWidgetRegistry)
191 Записывает в OnActorLabelChangedHandle значение FCoreDelegates::OnActorLabelChanged.AddSP(this, &SRCPanelExposedEntitiesList::OnActorLabelChanged)
193 Вызывает WidgetRegistry.Pin()->OnObjectRefreshed().AddSP(this, &SRCPanelExposedEntitiesList::OnWidgetRegistryRefreshed)
195 Записывает в ColumnSizeData.LeftColumnWidth значение TAttribute<float>(this, &SRCPanelExposedEntitiesList::OnGetLeftColumnWidth)
196 Записывает в ColumnSizeData.RightColumnWidth значение TAttribute<float>(this, &SRCPanelExposedEntitiesList::OnGetRightColumnWidth)
197 Записывает в ColumnSizeData.OnWidthChanged значение SSplitter::FOnSlotResized::CreateSP(this, &SRCPanelExposedEntitiesList::OnSetColumnWidth)
199 Записывает в bFilterApplicationRequested значение false
200 Записывает в bSearchRequested значение false
201 Записывает в bUpdateEntityUsage значение false
203 Вызывает RecallListSettings()
206 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const SRCPanelTreeNode&>>(TTextFilter<const SRCPanelTreeNode&>::FItemToStringArray::CreateSP(this, &SRCPanelExposedEntitiesList::PopulateSearchStrings))
207 Записывает в SearchedText значение MakeShared<FText>(FText::GetEmpty())
209 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
210 Записывает в ActiveListMode значение EEntitiesListMode::Default
213 Объявляет — const URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
214 Объявляет — const TArray<FName>& HiddenColumns = Settings->EntitiesListHiddenColumns.Array();
217 Если (InPreset)
219   Объявляет — const FRemoteControlPresetGroup& DefaultGroup = InPreset->Layout.GetDefaultGroup();
221   Записывает в CurrentlySelectedGroup значение DefaultGroup.Id
225 Объявляет — TSharedPtr<SRCMajorPanel> ExposePanel = SNew(SRCMajorPanel) .EnableHeader(false) .EnableFooter(false);
230 Вызывает SAssignNew(GroupsListView, SListView<TSharedPtr<SRCPanelTreeNode>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(reinterpret_cast<TArray<TSharedPtr<SRCPanelTreeNode>>*>(&FieldGroups)) .ClearSelectionOnClick(true) .OnGenerateRow(this, &SRCPanelExposedEntitiesList::OnGenerateRow) .OnSelectionChanged(this, &SRCPanelExposedEntitiesList::OnSelectionChanged) .OnContextMenuOpening(this, &SRCPanelExposedEntitiesList::OnContextMenuOpening, SRCPanelTreeNode::Group)
239 Объявляет — TSharedPtr<SRCMinorPanel> GroupDockPanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("GroupLabel", "Group")) .EnableFooter(false) [ GroupsListView.ToSharedRef() ];
247 Объявляет — TSharedPtr<SWidget> NewGroupButton = SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Group"))) .IsEnabled_Lambda([this]() { return !bIsInLiveMode.Get(); }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ToolTipText(LOCTEXT("NewGroupToolTip", "Create new group.")) .OnClicked(this, &SRCPanelExposedEntitiesList::OnCreateGroup) [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ];
267 Вызывает GroupDockPanel->AddHeaderToolbarItem(EToolbar::Left, NewGroupButton.ToSharedRef())
269 Вызывает ExposePanel->AddPanel(GroupDockPanel.ToSharedRef(), 0.25f)
272 Вызывает SAssignNew(FieldsListView, STreeView<TSharedPtr<SRCPanelTreeNode>>) .OnGenerateRow(this, &SRCPanelExposedEntitiesList::OnGenerateRow) .OnSelectionChanged(this, &SRCPanelExposedEntitiesList::OnSelectionChanged) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FieldEntities) .OnContextMenuOpening(this, &SRCPanelExposedEntitiesList::OnContextMenuOpening, SRCPanelTreeNode::Field) .ClearSelectionOnClick(true) .TreeViewStyle(&RCPanelStyle->TableViewStyle) .OnGetChildren(this, &SRCPanelExposedEntitiesList::OnGetNodeChildren) .HeaderRow( SAssignNew(FieldsHeaderRow, SRCHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) .CanSelectGeneratedColumn(true) //To show/hide columns .HiddenColumnsList(HiddenColumns) // List of columns to hide by default. User can un-hide via context menu list + SRCHeaderRow::Column(RemoteControlPresetColumns::PropertyIdentifier) .DefaultLabel(LOCTEXT("RCPresetPropertyIdColumnHeader", "Property ID")) .HAlignHeader(HAlign_Center) .FillWidth(0.15f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SRCHeaderRow::Column(RemoteControlPresetColumns::OwnerName) .DefaultLabel(LOCTEXT("RCPresetOwnerNameColumnHeader", "Owner")) .HAlignHeader(HAlign_Center) .FillWidth(0.1f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SRCHeaderRow::Column(RemoteControlPresetColumns::SubobjectPath) .DefaultLabel(LOCTEXT("RCPresetSubobjectPathColumnHeader", "Subobject Path")) .HAlignHeader(HAlign_Center) .FillWidth(0.15f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SRCHeaderRow::Column(RemoteControlPresetColumns::Description) .DefaultLabel(LOCTEXT("RCPresetDescColumnHeader", "Description")) .HAlignHeader(HAlign_Center) .FillWidth(0.25f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SRCHeaderRow::Column(RemoteControlPresetColumns::Value) .DefaultLabel(LOCTEXT("RCPresetValueColumnHeader", "Value")) .HAlignHeader(HAlign_Center) .FillWidth(0.35f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SRCHeaderRow::Column(RemoteControlPresetColumns::Reset) .DefaultLabel(FText()) .FixedWidth(48.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) .ShouldGenerateWidget(true) .ShouldGenerateSubMenuEntry(false) )
326 Объявляет — const TSharedRef<SVerticalBox> ExposedEntitiesPanelContent = SNew(SVerticalBox);
328 Объявляет — const FRemoteControlUIModule& RemoteControlUIModule = FModuleManager::Get().GetModuleChecked<FRemoteControlUIModule>("RemoteControlUI");
329 Перебор — for (const TSharedRef<IRCExposedEntitiesPanelExtender>& Extender : RemoteControlUIModule.GetExposedEntitiesPanelExtenders())
332   Объявляет — IRCExposedEntitiesPanelExtender::FArgs Args;
333   Записывает в Args.ActiveProtocolAttribute значение TAttribute<FName>::CreateLambda([this]() { return bIsInProtocolsMode.Get() ? ActiveProtocol : NAME_None; })
337   Объявляет — const TSharedRef<SWidget> ExtenderWidget = Extender->MakeWidget(InPreset, Args);
339   Операция — ExposedEntitiesPanelContent->AddSlot() .AutoHeight() [ ExtenderWidget ]
347 Операция — ExposedEntitiesPanelContent->AddSlot() .FillHeight(1.f) [ FieldsListView.ToSharedRef() ]
353 Объявляет — const TSharedPtr<SRCMinorPanel> ExposeDockPanel = SNew(SRCMinorPanel) .HeaderLabel(this, &SRCPanelExposedEntitiesList::HandleEntityListHeaderLabel) .Visibility_Lambda([this]() {return bIsInLiveMode.Get() ? EVisibility::Collapsed : EVisibility::Visible; }) .EnableFooter(false) [ ExposedEntitiesPanelContent ];
362 Объявляет — TSharedPtr<SRCModeSwitcher> ModeSwitcher = SNew(SRCModeSwitcher) .OnModeSwitched_Lambda([this](const SRCModeSwitcher::FRCMode& NewMode) { if (ActiveProtocol != NewMode.ModeId) { StoreListSettings(); ActiveListMode = EEntitiesListMode::Default; // Hack to trigger mode change via mode switcher. ActiveProtocol = NewMode.ModeId; IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get(); RCProtocolWidgetsModule.OnActiveProtocolChanged().Broadcast(ActiveProtocol); if (bIsInProtocolsMode.Get()) { RebuildListWithColumns(EEntitiesListMode::Protocols); } } } ) .Visibility_Lambda([this]() { return (bIsInProtocolsMode.Get() && !ActiveProtocol.IsNone()) ? EVisibility::Visible : EVisibility::Collapsed; } );
391 Объявляет — IRemoteControlProtocolModule& RCProtocolModule = IRemoteControlProtocolModule::Get();
393 Объявляет — TArray<FName> Protocols = RCProtocolModule.GetProtocolNames();
396 Вызывает Algo::Sort(Protocols, [&](const FName& ThisProtocol, const FName& OtherProtocol) { return ThisProtocol.LexicalLess(OtherProtocol); })
398 Цикл — for (int32 ProtocolIndex = 0; ProtocolIndex < Protocols.Num(); ProtocolIndex++)
400   Объявляет — const FName& ProtocolName = Protocols[ProtocolIndex];
402   Объявляет — const bool bIsDefault = ProtocolIndex == 0;
404   Если (bIsDefault)
406     Записывает в ActiveProtocol значение ProtocolName
408     Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
410     Вызывает RCProtocolWidgetsModule.OnActiveProtocolChanged().Broadcast(ActiveProtocol)
413   Объявляет — SRCModeSwitcher::FRCMode::FArguments NewMode = SRCModeSwitcher::Mode(ProtocolName) .DefaultLabel(FText::FromName(ProtocolName)) .DefaultTooltip(FText::FromName(ProtocolName)) .HAlignCell(HAlign_Fill) .IsDefault(bIsDefault) .VAlignCell(VAlign_Fill) .FixedWidth(48.f);
421   Вызывает ModeSwitcher->AddMode(NewMode)
426 Записывает в FilterPtr значение SNew(SRCPanelFilter) .OnFilterChanged(this, &SRCPanelExposedEntitiesList::OnFilterChanged) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("RemoteControlFilters")))
431 Объявляет — const TSharedPtr<SWidget> FilterComboButton = SRCPanelFilter::MakeAddFilterButton(FilterPtr.ToSharedRef());
433 Объявляет — const TSharedPtr<ISlateMetaData> FilterComboButtonMetaData = MakeShared<FTagMetaData>(TEXT("ContentBrowserFiltersCombo"));
434 Вызывает FilterComboButton->AddMetadata(FilterComboButtonMetaData.ToSharedRef())
437 Вызывает SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SRCPanelExposedEntitiesList::OnSearchTextChanged) .OnTextCommitted(this, &SRCPanelExposedEntitiesList::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true)
444 Записывает в ComboButtonGroupButton значение SNew(SComboButton) .ToolTipText(LOCTEXT("RCFieldsGroupingTooltip", "Select grouping type for the fields")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("InputBindingEditor.LevelViewport")) ] ] .MenuContent() [ GetGroupMenuContentWidget() ]
470 Объявляет — const TSharedRef<SRCPanelPerPresetProtocolSettings> PerPresetProtocolSettings = SNew(SRCPanelPerPresetProtocolSettings, InPreset) .Visibility_Lambda([this]() { return bIsInProtocolsMode.Get() ? EVisibility::Visible : EVisibility::Collapsed; });
478 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Center, SearchBoxPtr.ToSharedRef())
479 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Right, SNew(SSearchToggleButton, SearchBoxPtr.ToSharedRef()))
480 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Right, ComboButtonGroupButton.ToSharedRef())
481 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Right, FilterComboButton.ToSharedRef())
482 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Right, ModeSwitcher.ToSharedRef())
483 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Right, PerPresetProtocolSettings)
484 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Left, InArgs._ExposeActorsComboButton.Get().ToSharedRef())
485 Вызывает ExposeDockPanel->AddHeaderToolbarItem(EToolbar::Left, InArgs._ExposeFunctionsComboButton.Get().ToSharedRef())
487 Вызывает ExposePanel->AddPanel(ExposeDockPanel.ToSharedRef(), 0.75f)
489 Операция — ChildSlot .Padding(RCPanelStyle->PanelPadding) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(1.f) [ ExposePanel.ToSharedRef() ] ]
502 Вызывает RegisterEvents()
503 Вызывает RegisterPresetDelegates()
504 Вызывает Refresh()
```

<a id="sym-897129"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 249 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220202()
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Возвращает !bIsInLiveMode.Get()
```

<a id="sym-897130"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 334 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220302()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this]
335 Возвращает bIsInProtocolsMode.Get() ? ActiveProtocol : NAME_None
```

<a id="sym-897131"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 355 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220402()
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Возвращает bIsInLiveMode.Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-897132"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 364 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220502(const SRCModeSwitcher::FRCMode& NewMode)
```

Лямбда AST · строки 364–382

```
363 Захват лямбды — [this]
365 Если (ActiveProtocol != NewMode.ModeId)
367   Вызывает StoreListSettings()
369   Записывает в ActiveListMode значение EEntitiesListMode::Default
371   Записывает в ActiveProtocol значение NewMode.ModeId
373   Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
375   Вызывает RCProtocolWidgetsModule.OnActiveProtocolChanged().Broadcast(ActiveProtocol)
377   Если (bIsInProtocolsMode.Get())
379     Вызывает RebuildListWithColumns(EEntitiesListMode::Protocols)
```

<a id="sym-897133"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 385 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220602()
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Возвращает (bIsInProtocolsMode.Get() && !ActiveProtocol.IsNone()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897134"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 396 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220702(const FName& ThisProtocol, const FName& OtherProtocol)
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — [&]
396 Возвращает ThisProtocol.LexicalLess(OtherProtocol)
```

<a id="sym-897135"></a>

## SRCPanelExposedEntitiesList::Construct::__anoneb099b220802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 473 · function

```
SRCPanelExposedEntitiesList::Construct::__anoneb099b220802()
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [this]
474 Возвращает bIsInProtocolsMode.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897136"></a>

## SRCPanelExposedEntitiesList::~SRCPanelExposedEntitiesList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 507 · function

```
SRCPanelExposedEntitiesList::~SRCPanelExposedEntitiesList()
```

AST · строки 507–521

```
509 Если (TSharedPtr<FRCPanelWidgetRegistry> Registry = WidgetRegistry.Pin())
511   Вызывает Registry->OnObjectRefreshed().RemoveAll(this)
514 Вызывает UnregisterPresetDelegates()
515 Вызывает UnregisterEvents()
517 Вызывает StoreListSettings()
519 Вызывает FCoreDelegates::OnActorLabelChanged.Remove(OnActorLabelChangedHandle)
520 Вызывает OnActorLabelChangedHandle.Reset()
```

<a id="sym-897137"></a>

## SRCPanelExposedEntitiesList::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 523 · function

```
void SRCPanelExposedEntitiesList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 523–562

```
525 Если (bSearchRequested)
527   Вызывает TryRefreshingSearch(*SearchedText)
529   Записывает в bSearchRequested значение false
532 Если (bFilterApplicationRequested)
534   Вызывает ApplyFilters()
536   Записывает в bFilterApplicationRequested значение false
539 Если (bRefreshRequested)
541   Вызывает ProcessRefresh()
542   Записывает в bRefreshRequested значение false
545 Если (bRefreshEntitiesGroups)
547   Вызывает RefreshGroupsAndRestoreExpansions()
548   Записывает в bRefreshEntitiesGroups значение false
551 Вызывает ExposedEntitiesNodesRefresh()
553 Если (bUpdateEntityUsage)
555   Если (URemoteControlPreset* Preset = GetPreset())
557     Вызывает Preset->UpdateEntityUsage()
560   Записывает в bUpdateEntityUsage значение false
```

<a id="sym-897138"></a>

## SRCPanelExposedEntitiesList::GetSelectedGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 564 · function

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedEntitiesList::GetSelectedGroup() const
```

AST · строки 564–576

```
566 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedNodes;
568 Вызывает GroupsListView->GetSelectedItems(SelectedNodes)
570 Если (SelectedNodes.Num())
572   Возвращает SelectedNodes[0]
575 Возвращает nullptr
```

<a id="sym-897139"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 578 · function

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedEntitiesList::GetSelectedEntity() const
```

AST · строки 578–590

```
580 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedNodes;
582 Вызывает FieldsListView->GetSelectedItems(SelectedNodes)
584 Если (SelectedNodes.Num())
586   Возвращает SelectedNodes[0]
589 Возвращает nullptr
```

<a id="sym-897140"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 592 · function

```
TArray<TSharedPtr<SRCPanelTreeNode>> SRCPanelExposedEntitiesList::GetSelectedEntities() const
```

AST · строки 592–600

```
594 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedNodes;
595 Если (FieldsListView.IsValid())
597   Вызывает FieldsListView->GetSelectedItems(SelectedNodes)
599 Возвращает SelectedNodes
```

<a id="sym-897141"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntitiesNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 602 · function

```
int32 SRCPanelExposedEntitiesList::GetSelectedEntitiesNum() const
```

AST · строки 602–609

```
604 Если (FieldsListView.IsValid())
606   Возвращает FieldsListView->GetNumItemsSelected()
608 Возвращает -1
```

<a id="sym-897142"></a>

## SRCPanelExposedEntitiesList::IsEntitySelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 611 · function

```
bool SRCPanelExposedEntitiesList::IsEntitySelected(const TSharedPtr<SRCPanelTreeNode> & InNode) const
```

AST · строки 611–618

```
613 Если (FieldsListView.IsValid())
615   Возвращает FieldsListView->IsItemSelected(InNode)
617 Возвращает false
```

<a id="sym-897143"></a>

## SRCPanelExposedEntitiesList::SetSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 620 · function

```
void SRCPanelExposedEntitiesList::SetSelection(const TSharedPtr<SRCPanelTreeNode> & Node,const bool bForceMouseClick)
```

AST · строки 620–637

```
622 Если (Node)
624   Объявляет — const ESelectInfo::Type SelectInfo = bForceMouseClick ? ESelectInfo::OnMouseClick : ESelectInfo::Direct;
626   Если (TSharedPtr<SRCPanelTreeNode>* FoundTreeNode = FieldWidgetMap.Find(Node->GetRCId()))
628     Вызывает FieldsListView->SetItemSelection(*FoundTreeNode, true, SelectInfo)
629     Завершает вызов без значения
632   Если (TSharedPtr<SRCPanelGroup> SRCGroup = FindGroupById(Node->GetRCId()))
634     Вызывает GroupsListView->SetSelection(SRCGroup, SelectInfo)
```

<a id="sym-897144"></a>

## SRCPanelExposedEntitiesList::SetBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 639 · function

```
void SRCPanelExposedEntitiesList::SetBackendFilter(const FRCFilter & InBackendFilter)
```

AST · строки 639–644

```
641 Записывает в BackendFilter значение InBackendFilter
643 Записывает в bFilterApplicationRequested значение true
```

<a id="sym-897145"></a>

## SRCPanelExposedEntitiesList::RebuildListWithColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 646 · function

```
void SRCPanelExposedEntitiesList::RebuildListWithColumns(EEntitiesListMode InListMode)
```

AST · строки 646–720

```
648 Вызывает RecallListSettings()
652 Если (ActiveListMode != InListMode && !ActiveProtocol.IsNone())
654   Записывает в ActiveListMode значение InListMode
656   Объявляет — TSet<FName> ExisitingColumns;
658   Если (FieldsListView.IsValid() && FieldsHeaderRow.IsValid())
660     Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = FieldsHeaderRow->GetColumns();
662     Если (!Columns.IsEmpty())
664       Вызывает Algo::TransformIf(Columns, ExisitingColumns , [](const SHeaderRow::FColumn& InColumn) { return !InColumn.ColumnId.IsNone() && !SRCPanelTreeNode::DefaultColumns.Contains(InColumn.ColumnId); } , [](const SHeaderRow::FColumn& InColumn) { return InColumn.ColumnId; } )
671   Объявляет — const bool bShouldRemoveColumns = !ExisitingColumns.IsEmpty();
673   Объявляет — TSet<FName> ColumnsToBeRemoved = ExisitingColumns;
675   Объявляет — const bool bShouldAddColumns = InListMode == EEntitiesListMode::Protocols;
677   Объявляет — TSet<FName> ColumnsToBeAdded;
679   Объявляет — IRemoteControlProtocolModule& RCProtocolModule = IRemoteControlProtocolModule::Get();
681   Объявляет — TSet<FName> ActiveProtocolColumns;
683   Объявляет — TSet<FName> OtherProtocolColumns;
685   Перебор — for (const FName& ProtocolName : RCProtocolModule.GetProtocolNames())
687     Если (TSharedPtr<IRemoteControlProtocol> RCProtocol = RCProtocolModule.GetProtocolByName(ProtocolName))
689       Если (ActiveProtocol == ProtocolName)
691         Вызывает RCProtocol->GetRegisteredColumns(ActiveProtocolColumns)
693       Иначе
695         Вызывает RCProtocol->GetRegisteredColumns(OtherProtocolColumns)
700   Если (bShouldRemoveColumns)
702     Вызывает ColumnsToBeRemoved.Append(ActiveProtocolColumns.Intersect(OtherProtocolColumns))
704     Перебор — for (const FName& ColumnToBeRemoved : ColumnsToBeRemoved)
706       Вызывает RemoveColumn(ColumnToBeRemoved)
710   Если (bShouldAddColumns)
712     Записывает в ColumnsToBeAdded значение DefaultProtocolColumns.Union(ActiveProtocolColumns)
714     Перебор — for (const FName& ColumnToBeAdded : ColumnsToBeAdded)
716       Вызывает InsertColumn(ColumnToBeAdded)
```

<a id="sym-897146"></a>

## SRCPanelExposedEntitiesList::RebuildListWithColumns::__anoneb099b220902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 665 · function

```
SRCPanelExposedEntitiesList::RebuildListWithColumns::__anoneb099b220902(const SHeaderRow::FColumn& InColumn)
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — []
665 Возвращает !InColumn.ColumnId.IsNone() && !SRCPanelTreeNode::DefaultColumns.Contains(InColumn.ColumnId)
```

<a id="sym-897147"></a>

## SRCPanelExposedEntitiesList::RebuildListWithColumns::__anoneb099b220a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 666 · function

```
SRCPanelExposedEntitiesList::RebuildListWithColumns::__anoneb099b220a02(const SHeaderRow::FColumn& InColumn)
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — []
666 Возвращает InColumn.ColumnId
```

<a id="sym-897148"></a>

## SRCPanelExposedEntitiesList::UpdateSearch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 722 · function

```
void SRCPanelExposedEntitiesList::UpdateSearch()
```

AST · строки 722–728

```
724 Если (SearchedText.IsValid() && !SearchedText->IsEmptyOrWhitespace() && SearchedText->ToString().Len() > 3)
726   Вызывает OnSearchTextChanged(*SearchedText)
```

<a id="sym-897149"></a>

## SRCPanelExposedEntitiesList::HandleEntityListHeaderLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 730 · function

```
FText SRCPanelExposedEntitiesList::HandleEntityListHeaderLabel() const
```

AST · строки 730–740

```
732 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
734 Если (bIsInProtocolsMode.Get() && Commands.ActivateProtocolsMode.IsValid())
736   Возвращает Commands.ActivateProtocolsMode->GetLabel()
739 Возвращает LOCTEXT("PropertiesLabel", "Properties")
```

<a id="sym-897150"></a>

## SRCPanelExposedEntitiesList::ExposedEntitiesNodesRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 742 · function

```
void SRCPanelExposedEntitiesList::ExposedEntitiesNodesRefresh()
```

AST · строки 742–753

```
744 Если (bNodesRefreshRequested)
746   Перебор — for (const TPair <FGuid, TSharedPtr<SRCPanelTreeNode>>& Node : FieldWidgetMap)
748     Вызывает Node.Value->Refresh()
751   Записывает в bNodesRefreshRequested значение false
```

<a id="sym-897151"></a>

## SRCPanelExposedEntitiesList::OnPropertyIdRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 755 · function

```
void SRCPanelExposedEntitiesList::OnPropertyIdRenamed(const FName InNewId,TSharedPtr<SRCPanelTreeNode> InNode)
```

AST · строки 755–778

```
757 Объявляет — URemoteControlPreset* const Preset = GetPreset();
758 Если (Preset && IsEntitySelected(InNode))
760   Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedEntities = GetSelectedEntities();
761   Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Entity : SelectedEntities)
763     Объявляет — TWeakPtr<FRemoteControlField> ExposedField = Preset->GetExposedEntity<FRemoteControlField>(Entity->GetRCId());
764     Если (ExposedField.IsValid())
766       Записывает в ExposedField.Pin()->PropertyId значение InNewId
767       Вызывает Entity->SetPropertyId(InNewId)
768       Вызывает Preset->UpdateIdentifiedField(ExposedField.Pin().ToSharedRef())
773 Если (CurrentGroupType == ERCFieldGroupType::PropertyId)
775   Вызывает CreateFieldGroup()
776   Вызывает OrderGroups()
```

<a id="sym-897152"></a>

## SRCPanelExposedEntitiesList::OnLabelModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 780 · function

```
void SRCPanelExposedEntitiesList::OnLabelModified(const FName InOldName,const FName InNewName)
```

AST · строки 780–807

```
782 Объявляет — URemoteControlPreset* const Preset = GetPreset();
783 Если (!Preset)
785   Завершает вызов без значения
788 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedEntities = GetSelectedEntities();
789 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& EntityNode : SelectedEntities)
791   Объявляет — TWeakPtr<FRemoteControlField> ExposedField = Preset->GetExposedEntity<FRemoteControlField>(EntityNode->GetRCId());
792   Если (ExposedField.IsValid())
794     Объявляет — const bool bIsLabelAlreadyNew = ExposedField.Pin()->GetLabel() == InNewName;
795     Объявляет — FName OldLabel = InOldName;
796     Если (!bIsLabelAlreadyNew)
798       Записывает в OldLabel значение ExposedField.Pin()->GetLabel()
801     Вызывает ExposedField.Pin()->Rename(InNewName)
802     Объявляет — const FName NewName = ExposedField.Pin()->GetLabel();
803     Вызывает EntityNode->SetName(NewName)
804     Вызывает Preset->OnFieldRenamed().Broadcast(Preset, OldLabel, NewName)
```

<a id="sym-897153"></a>

## SRCPanelExposedEntitiesList::OnNodeDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 809 · function

```
FReply SRCPanelExposedEntitiesList::OnNodeDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TSharedPtr<SRCPanelTreeNode> InNode)
```

AST · строки 809–834

```
811 Если (InNode.IsValid())
813   Объявляет — const SRCPanelTreeNode::ENodeType FirstNodeType = InNode->GetRCType();
814   Если (FirstNodeType == SRCPanelTreeNode::Field || FirstNodeType == SRCPanelTreeNode::FieldGroup)
816     Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedEntities;
817     Вызывает Algo::TransformIf(GetSelectedEntities(), SelectedEntities , [] (const TSharedPtr<SRCPanelTreeNode>& TreeNode) { const SRCPanelTreeNode::ENodeType NodeType = TreeNode->GetRCType(); return NodeType == SRCPanelTreeNode::Field || NodeType == SRCPanelTreeNode::FieldGroup; } , [] (const TSharedPtr<SRCPanelTreeNode>& TreeNode) { return TreeNode; })
828     Объявляет — const TSharedRef<FExposedEntityDragDrop> DragDropOp = MakeShared<FExposedEntityDragDrop>(InNode->GetDragAndDropWidget(SelectedEntities.Num()), InNode->GetRCId(), SelectedEntities);
829     Вызывает DragDropOp->Construct()
830     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
833 Возвращает FReply::Unhandled()
```

<a id="sym-897154"></a>

## SRCPanelExposedEntitiesList::OnNodeDragDetected::__anoneb099b220b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 819 · function

```
SRCPanelExposedEntitiesList::OnNodeDragDetected::__anoneb099b220b02(const TSharedPtr<SRCPanelTreeNode>& TreeNode)
```

Лямбда AST · строки 819–822

```
818 Захват лямбды — []
820 Объявляет — const SRCPanelTreeNode::ENodeType NodeType = TreeNode->GetRCType();
821 Возвращает NodeType == SRCPanelTreeNode::Field || NodeType == SRCPanelTreeNode::FieldGroup
```

<a id="sym-897155"></a>

## SRCPanelExposedEntitiesList::OnNodeDragDetected::__anoneb099b220c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 824 · function

```
SRCPanelExposedEntitiesList::OnNodeDragDetected::__anoneb099b220c02(const TSharedPtr<SRCPanelTreeNode>& TreeNode)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — []
825 Возвращает TreeNode
```

<a id="sym-897156"></a>

## SRCPanelExposedEntitiesList::StoreListSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 836 · function

```
void SRCPanelExposedEntitiesList::StoreListSettings()
```

AST · строки 836–860

```
838 Объявляет — const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol>* SettingsPtr = bIsInProtocolsMode.Get() ? FRemoteControlUIModule::Get().GetExposedEntitiesListSettingsForProtocol(ActiveProtocol) : nullptr;
843 Объявляет — const TOptional<FScopedTransaction> ChangeListSettingsTransaction = !GIsTransacting ? FScopedTransaction(LOCTEXT("ChangeListSettingsTransaction", "Change Remote Control List Order")) : TOptional<FScopedTransaction>{};
847 Если (SettingsPtr)
849   Объявляет — FRCPanelExposedEntitiesListSettingsData Settings;
850   Записывает в Settings.FieldGroupType значение CurrentGroupType
851   Записывает в Settings.FieldGroupOrder значение CurrentGroupSortType
853   Вызывает (*SettingsPtr)->OnSettingsChanged(GetPreset(), Settings)
855 Иначе
857   Записывает в DefaultSettings.FieldGroupType значение CurrentGroupType
858   Записывает в DefaultSettings.FieldGroupOrder значение CurrentGroupSortType
```

<a id="sym-897157"></a>

## SRCPanelExposedEntitiesList::RecallListSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 862 · function

```
void SRCPanelExposedEntitiesList::RecallListSettings()
```

AST · строки 862–882

```
864 Объявляет — const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol>* SettingsPtr = bIsInProtocolsMode.Get() ? FRemoteControlUIModule::Get().GetExposedEntitiesListSettingsForProtocol(ActiveProtocol) : nullptr;
868 Если (SettingsPtr)
870   Объявляет — const FRCPanelExposedEntitiesListSettingsData Settings = (*SettingsPtr)->GetListSettings(GetPreset());
871   Записывает в CurrentGroupType значение Settings.FieldGroupType
872   Записывает в CurrentGroupSortType значение Settings.FieldGroupOrder
874 Иначе
876   Записывает в CurrentGroupType значение DefaultSettings.FieldGroupType
877   Записывает в CurrentGroupSortType значение DefaultSettings.FieldGroupOrder
880 Вызывает CreateFieldGroup()
881 Вызывает OrderGroups()
```

<a id="sym-897158"></a>

## SRCPanelExposedEntitiesList::SelectSource_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 884 · function

```
void SRCPanelExposedEntitiesList::SelectSource_Execute()
```

AST · строки 884–901

```
886 Объявляет — TSharedPtr<SRCPanelTreeNode> SelectedEntity = GetSelectedEntity();
888 Если (!SelectedEntity.IsValid() || SelectedEntity->GetRCType() == SRCPanelTreeNode::FieldGroup)
890   Завершает вызов без значения
893 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = StaticCastSharedPtr<SRCPanelExposedEntity>(SelectedEntity)->GetEntity();
895 Если (!Entity.IsValid())
897   Завершает вызов без значения
900 Вызывает FRemoteControlUIModule::Get().SelectSource(Entity)
```

<a id="sym-897159"></a>

## SRCPanelExposedEntitiesList::UpdateEntityUsage_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 903 · function

```
void SRCPanelExposedEntitiesList::UpdateEntityUsage_Execute()
```

AST · строки 903–909

```
905 Если (URemoteControlPreset* Preset = GetPreset())
907   Вызывает Preset->UpdateEntityUsage()
```

<a id="sym-897160"></a>

## SRCPanelExposedEntitiesList::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 911 · function

```
void SRCPanelExposedEntitiesList::UpdateEntityUsage()
```

Выполняет присваивание bUpdateEntityUsage из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 911–914

```
913 Записывает в bUpdateEntityUsage значение true
```

<a id="sym-897161"></a>

## SRCPanelExposedEntitiesList::OnObjectPropertyChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 916 · function

```
void SRCPanelExposedEntitiesList::OnObjectPropertyChange(UObject * InObject,FPropertyChangedEvent & InChangeEvent)
```

AST · строки 916–984

```
918 Если (!InObject)
920   Завершает вызов без значения
923 Объявляет — static constexpr EPropertyChangeType::Type TypesNeedingRefresh = EPropertyChangeType::ArrayAdd | EPropertyChangeType::ArrayClear | EPropertyChangeType::ArrayRemove | EPropertyChangeType::ValueSet | EPropertyChangeType::Duplicate;
924 Объявляет — auto IsRelevantProperty = [](FFieldClass* PropertyClass) { return PropertyClass && (PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass()); };
929 Если ((InChangeEvent.ChangeType & TypesNeedingRefresh) != 0 && ((InChangeEvent.MemberProperty && IsRelevantProperty(InChangeEvent.MemberProperty->GetClass())) || (InChangeEvent.Property && IsRelevantProperty(InChangeEvent.Property->GetClass()))))
933   Если (TSharedPtr<FRCPanelWidgetRegistry> Registry = WidgetRegistry.Pin())
935     Если (InChangeEvent.Property)
938       Вызывает Registry->Refresh(InObject, IsRelevantProperty(InChangeEvent.Property->GetClass()))
940     Иначе
942       Вызывает Registry->Refresh(InObject)
946   Если (URemoteControlPreset* const Preset = GetPreset())
950     Перебор — for (TWeakPtr<FRemoteControlProperty> WeakProp : Preset->GetExposedEntities<FRemoteControlProperty>())
952       Если (TSharedPtr<FRemoteControlProperty> RCProp = WeakProp.Pin())
954         Если (RCProp->FieldPathInfo.IsResolved() && InObject && InObject->GetClass()->IsChildOf(RCProp->GetSupportedBindingClass()))
956           Цикл — for (int32 SegmentIndex = 0; SegmentIndex < RCProp->FieldPathInfo.GetSegmentCount(); SegmentIndex++)
958             Объявляет — FProperty* ResolvedField = RCProp->FieldPathInfo.GetFieldSegment(SegmentIndex).ResolvedData.Field;
959             Если (ResolvedField == InChangeEvent.MemberProperty || ResolvedField == InChangeEvent.Property)
961               Вызывает RCProp->EnableEditCondition()
962               Выходит из ближайшего цикла или switch — break;
970   Объявляет — bool bShouldRefreshNodes = true;
971   Если (const URemoteControlSettings* Settings = GetDefault<URemoteControlSettings>())
973     Записывает в bShouldRefreshNodes значение Settings->bRefreshExposedEntitiesOnObjectPropertyUpdate
976   Если (bShouldRefreshNodes)
978     Записывает в bNodesRefreshRequested значение true
982 Вызывает GroupsListView->RequestListRefresh()
983 Вызывает FieldsListView->RequestListRefresh()
```

<a id="sym-897162"></a>

## SRCPanelExposedEntitiesList::OnObjectPropertyChange::__anoneb099b220d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 925 · function

```
SRCPanelExposedEntitiesList::OnObjectPropertyChange::__anoneb099b220d02(FFieldClass* PropertyClass)
```

Лямбда AST · строки 925–927

```
924 Захват лямбды — []
926 Возвращает PropertyClass && (PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass())
```

<a id="sym-897163"></a>

## SRCPanelExposedEntitiesList::OnActorLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 986 · function

```
void SRCPanelExposedEntitiesList::OnActorLabelChanged(AActor * InActor)
```

AST · строки 986–992

```
988 Если (CachedEntityOwners.Contains(InActor))
990   Вызывает Refresh()
```

<a id="sym-897164"></a>

## SRCPanelExposedEntitiesList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 994 · function

```
void SRCPanelExposedEntitiesList::Refresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 994–997

```
996 Записывает в bRefreshRequested значение true
```

<a id="sym-897165"></a>

## SRCPanelExposedEntitiesList::TryRefreshingSearch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 999 · function

```
void SRCPanelExposedEntitiesList::TryRefreshingSearch(const FText & InSearchText,bool bApplyFilter)
```

AST · строки 999–1048

```
1001 Вызывает FieldEntities.Reset()
1003 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1004 Если (FieldWidgetMap.IsEmpty() || !Preset)
1006   Вызывает FieldsListView->RequestListRefresh()
1008   Записывает в *SearchedText значение FText::GetEmpty()
1010   Завершает вызов без значения
1013 Записывает в *SearchedText значение InSearchText
1015 Перебор — for (TWeakPtr<FRemoteControlEntity> WeakEntity : Preset->GetExposedEntities())
1017   Если (const TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
1019     Если (TSharedPtr<SRCPanelTreeNode> SelectedGroup = GetSelectedGroup())
1021       Если (FRemoteControlPresetGroup* EntityGroup = Preset->Layout.FindGroupFromField(Entity->GetId()))
1023         Объявляет — const FString& EntityLabel = Entity->GetLabel().ToString();
1025         Если (EntityLabel.Contains(*InSearchText.ToString()) && (SelectedGroup->GetRCId() == EntityGroup->Id || Preset->Layout.IsDefaultGroup(SelectedGroup->GetRCId())))
1029           Если (TSharedPtr<SRCPanelTreeNode>* FoundNode = FieldWidgetMap.Find(Entity->GetId()))
1031             Вызывает (*FoundNode)->SetHighlightText(InSearchText)
1033             Вызывает FieldEntities.Add(*FoundNode)
1042 Если (BackendFilter.HasAnyActiveFilters() && bApplyFilter)
1044   Записывает в bFilterApplicationRequested значение true
1047 Вызывает FieldsListView->RequestListRefresh()
```

<a id="sym-897166"></a>

## SRCPanelExposedEntitiesList::GenerateListWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1050 · function

```
void SRCPanelExposedEntitiesList::GenerateListWidgets()
```

AST · строки 1050–1106

```
1052 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedEntitiesList::GenerateListWidgets)
1054 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1055 Если (!Preset)
1057   Завершает вызов без значения
1060 Объявляет — TArray<FGuid> OrderMap = Preset->Layout.GetDefaultGroupOrder();
1061 Вызывает FieldWidgetMap.Reset()
1062 Вызывает CachedEntityOwners.Reset()
1064 Объявляет — TArray<TWeakPtr<FRemoteControlEntity>> ExposedEntities = Preset->GetExposedEntities();
1065 Вызывает CachedEntityOwners.Reserve(ExposedEntities.Num())
1067 Перебор — for (TWeakPtr<FRemoteControlEntity> WeakEntity : ExposedEntities)
1069   Если (const TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
1071     Если (const UObject* EntityOwner = UE::RCUIHelpers::GetEntityOwner(Entity))
1073       Вызывает CachedEntityOwners.Add(EntityOwner)
1076     Объявляет — FGenerateWidgetArgs Args;
1077     Записывает в Args.Entity значение Entity
1078     Записывает в Args.Preset значение Preset
1079     Записывает в Args.WidgetRegistry значение WidgetRegistry
1080     Записывает в Args.ColumnSizeData значение ColumnSizeData
1081     Записывает в Args.bIsInLiveMode значение bIsInLiveMode
1082     Записывает в Args.CommandList значение CommandList
1084     Вызывает FieldWidgetMap.Add(Entity->GetId(), FRemoteControlUIModule::Get().GenerateEntityWidget(Args))
1089 Если (OrderMap.Num() && FieldWidgetMap.Num())
1091   Вызывает FieldWidgetMap.KeySort( [&OrderMap] (const FGuid& A, const FGuid& B) { if (!OrderMap.Contains(A)) { return false; } if (!OrderMap.Contains(B)) { return true; } return OrderMap.IndexOfByKey(A) < OrderMap.IndexOfByKey(B); })
```

<a id="sym-897167"></a>

## SRCPanelExposedEntitiesList::GenerateListWidgets::__anoneb099b220e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1094 · function

```
SRCPanelExposedEntitiesList::GenerateListWidgets::__anoneb099b220e02(const FGuid& A, const FGuid& B)
```

Лямбда AST · строки 1094–1104

```
1092 Захват лямбды — [&OrderMap]
1095 Если (!OrderMap.Contains(A))
1097   Возвращает false
1099 Если (!OrderMap.Contains(B))
1101   Возвращает true
1103 Возвращает OrderMap.IndexOfByKey(A) < OrderMap.IndexOfByKey(B)
```

<a id="sym-897168"></a>

## SRCPanelExposedEntitiesList::GenerateListWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1108 · function

```
void SRCPanelExposedEntitiesList::GenerateListWidgets(const FRemoteControlPresetGroup & FromGroup)
```

AST · строки 1108–1135

```
1110 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedEntitiesList::GenerateListWidgetsFromGroup)
1112 Вызывает FieldEntities.Reset()
1113 Вызывает CachedFieldEntities.Reset()
1115 Если (FieldWidgetMap.IsEmpty())
1117   Вызывает FieldsListView->RequestListRefresh()
1119   Завершает вызов без значения
1122 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1123 Если (Preset && Preset->Layout.IsDefaultGroup(FromGroup.Id))
1125   Вызывает FieldWidgetMap.GenerateValueArray(CachedFieldEntities)
1126   Вызывает CreateGroupsAndSort()
1128 Иначе
1128   Если (TSharedPtr<SRCPanelGroup> SRCGroup = FindGroupById(FromGroup.Id))
1130     Вызывает SRCGroup->GetNodeChildren(CachedFieldEntities)
1131     Вызывает CreateGroupsAndSort()
1134 Вызывает FieldsListView->RequestListRefresh()
```

<a id="sym-897169"></a>

## SRCPanelExposedEntitiesList::RefreshGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1137 · function

```
void SRCPanelExposedEntitiesList::RefreshGroups()
```

AST · строки 1137–1171

```
1139 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1140 Если (!Preset)
1142   Завершает вызов без значения
1145 Вызывает FieldGroups.Reset(Preset->Layout.GetGroups().Num())
1147 Перебор — for (const FRemoteControlPresetGroup& RCGroup : Preset->Layout.GetGroups())
1149   Объявляет — TSharedRef<SRCPanelGroup> FieldGroup = SNew(SRCPanelGroup, Preset, ColumnSizeData) .Id(RCGroup.Id) .Name(RCGroup.Name) .OnFieldDropEvent(this, &SRCPanelExposedEntitiesList::OnDropOnGroup) .OnGetGroupId(this, &SRCPanelExposedEntitiesList::GetGroupId) .OnDeleteGroup(this, &SRCPanelExposedEntitiesList::OnDeleteGroup) .LiveMode(bIsInLiveMode) .CommandList(CommandList);
1158   Вызывает FieldGroups.Add(FieldGroup)
1159   Вызывает FieldGroup->GetNodes().Reserve(RCGroup.GetFields().Num())
1161   Перебор — for (const FGuid& FieldId : RCGroup.GetFields())
1163     Если (TSharedPtr<SRCPanelTreeNode>* Widget = FieldWidgetMap.Find(FieldId))
1165       Вызывает FieldGroup->GetNodes().Add(*Widget)
1170 Вызывает GroupsListView->RequestListRefresh()
```

<a id="sym-897170"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1173 · function

```
TSharedRef<ITableRow> SRCPanelExposedEntitiesList::OnGenerateRow(TSharedPtr<SRCPanelTreeNode> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1173–1224

```
1175 Объявляет — const TSharedRef<SWidget> NodeWidget = Node->AsShared();
1177 Объявляет — auto OnAcceptDropLambda = [this] (const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, const TSharedPtr<SRCPanelTreeNode>& InNode) { if (const TSharedPtr<FExposedEntityDragDrop> DragDropOp = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>()) { if (const TSharedPtr<SRCPanelGroup> Group = FindGroupById(GetGroupId(InNode->GetRCId()))) { if (DragDropOp->IsOfType<FExposedEntityDragDrop>()) { return OnDropOnGroup(DragDropOp, InNode, Group); } else if (DragDropOp->IsOfType<FFieldGroupDragDropOp>()) { return OnDropOnGroup(DragDropOp, nullptr, Group); } } } return FReply::Unhandled(); };
1198 Если (Node->GetRCType() == SRCPanelTreeNode::Group)
1200   Возвращает SNew(STableRow<TSharedPtr<SWidget>>, OwnerTable) .Padding(1.f) .Style(&RCPanelStyle->TableRowStyle) [ NodeWidget ]
1207 Иначе
1209   Объявляет — constexpr float LeftPadding = 3.f;
1210   Объявляет — const FMargin Margin = Node->GetRCType() == SRCPanelTreeNode::FieldChild ? FMargin(LeftPadding + 10.f, 1.f, 1.f, 1.f) : FMargin(LeftPadding, 1.f, 1.f, 1.f);
1211   Вызывает Node->OnPropertyIdRenamed().BindSP(this, &SRCPanelExposedEntitiesList::OnPropertyIdRenamed, Node)
1212   Вызывает Node->OnLabelModified().BindSP(this, &SRCPanelExposedEntitiesList::OnLabelModified)
1214   Возвращает SNew(SEntityRow, OwnerTable) .OnDragDetected(FOnDragDetected::CreateSP(this, &SRCPanelExposedEntitiesList::OnNodeDragDetected, Node)) .OnDragEnter_Lambda([Node](const FDragDropEvent& Event) { if (Node && Node->GetRCType() == SRCPanelTreeNode::Field) StaticCastSharedPtr<SRCPanelExposedField>(Node)->SetIsHovered(true); }) .OnDragLeave_Lambda([Node](const FDragDropEvent& Event) { if (Node && Node->GetRCType() == SRCPanelTreeNode::Field) StaticCastSharedPtr<SRCPanelExposedField>(Node)->SetIsHovered(false); }) .OnAcceptDrop_Lambda(OnAcceptDropLambda) .Padding(Margin) .Style(&RCPanelStyle->TableRowStyle) .ActiveProtocol_Lambda([this]() { return ActiveProtocol; }) .Entity(Node)
```

<a id="sym-897171"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b220f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1179 · function

```
SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b220f02(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, const TSharedPtr<SRCPanelTreeNode>& InNode)
```

Лямбда AST · строки 1179–1196

```
1177 Захват лямбды — [this]
1180 Если (const TSharedPtr<FExposedEntityDragDrop> DragDropOp = InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
1182   Если (const TSharedPtr<SRCPanelGroup> Group = FindGroupById(GetGroupId(InNode->GetRCId())))
1184     Если (DragDropOp->IsOfType<FExposedEntityDragDrop>())
1186       Возвращает OnDropOnGroup(DragDropOp, InNode, Group)
1188     Иначе
1188       Если (DragDropOp->IsOfType<FFieldGroupDragDropOp>())
1190         Возвращает OnDropOnGroup(DragDropOp, nullptr, Group)
1195 Возвращает FReply::Unhandled()
```

<a id="sym-897172"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1216 · function

```
SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221002(const FDragDropEvent& Event)
```

Лямбда AST · строки 1216–1216

```
1216 Захват лямбды — [Node]
1216 Если (Node && Node->GetRCType() == SRCPanelTreeNode::Field)
1216   Вызывает StaticCastSharedPtr<SRCPanelExposedField>(Node)->SetIsHovered(true)
```

<a id="sym-897173"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1217 · function

```
SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221102(const FDragDropEvent& Event)
```

Лямбда AST · строки 1217–1217

```
1217 Захват лямбды — [Node]
1217 Если (Node && Node->GetRCType() == SRCPanelTreeNode::Field)
1217   Вызывает StaticCastSharedPtr<SRCPanelExposedField>(Node)->SetIsHovered(false)
```

<a id="sym-897174"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1221 · function

```
SRCPanelExposedEntitiesList::OnGenerateRow::__anoneb099b221202()
```

Лямбда AST · строки 1221–1221

```
1221 Захват лямбды — [this]
1221 Возвращает ActiveProtocol
```

<a id="sym-897175"></a>

## SRCPanelExposedEntitiesList::OnGetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1226 · function

```
void SRCPanelExposedEntitiesList::OnGetNodeChildren(TSharedPtr<SRCPanelTreeNode> Node,TArray<TSharedPtr<SRCPanelTreeNode>> & OutNodes)
```

AST · строки 1226–1232

```
1228 Если (Node.IsValid())
1230   Вызывает Node->GetNodeChildren(OutNodes)
```

<a id="sym-897176"></a>

## SRCPanelExposedEntitiesList::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1234 · function

```
void SRCPanelExposedEntitiesList::OnSelectionChanged(TSharedPtr<SRCPanelTreeNode> Node,ESelectInfo::Type SelectInfo)
```

AST · строки 1234–1264

```
1236 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1237 Если (!Node || SelectInfo != ESelectInfo::OnMouseClick || !Preset)
1239   Вызывает FieldsListView->ClearSelection()
1241   Вызывает OnSelectionChangeDelegate.Broadcast(nullptr)
1243   Завершает вызов без значения
1246 Если (Node->GetRCType() == SRCPanelTreeNode::Group)
1248   Если (FRemoteControlPresetGroup* RCGroup = Preset->Layout.GetGroup(Node->GetRCId()))
1250     Записывает в CurrentlySelectedGroup значение RCGroup->Id
1252     Вызывает GenerateListWidgets(*RCGroup)
1254     Если (BackendFilter.HasAnyActiveFilters())
1256       Записывает в bFilterApplicationRequested значение true
1260   Вызывает FieldsListView->ClearSelection()
1263 Вызывает OnSelectionChangeDelegate.Broadcast(Node)
```

<a id="sym-897177"></a>

## SRCPanelExposedEntitiesList::OnDropOnGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1266 · function

```
FReply SRCPanelExposedEntitiesList::OnDropOnGroup(const TSharedPtr<FDragDropOperation> & DragDropOperation,const TSharedPtr<SRCPanelTreeNode> & TargetEntity,const TSharedPtr<SRCPanelTreeNode> & DragTargetGroup)
```

AST · строки 1266–1361

```
1268 Вызывает checkSlow(DragTargetGroup)
1270 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1271 Если (!Preset)
1273   Возвращает FReply::Unhandled()
1277 Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>() && CurrentGroupType == ERCFieldGroupType::None)
1279   Если (TSharedPtr<FExposedEntityDragDrop> DragDropOp = StaticCastSharedPtr<FExposedEntityDragDrop>(DragDropOperation))
1281     Если (Preset->Layout.IsDefaultGroup(GetSelectedGroup()->GetRCId()))
1283       Объявляет — FRemoteControlPresetLayout::FFieldSwapArgs Args;
1284       Записывает в Args.OriginGroupId значение GetSelectedGroup()->GetRCId()
1285       Записывает в Args.TargetGroupId значение DragTargetGroup->GetRCId()
1286       Записывает в Args.DraggedFieldsIds значение DragDropOp->GetSelectedFieldsId()
1288       Если (TargetEntity)
1290         Записывает в Args.TargetFieldId значение TargetEntity->GetRCId()
1293       Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveFieldDefaultGroup", "Move exposed field"));
1294       Вызывает Preset->Modify()
1295       Объявляет — TArray<FGuid> OrderEntities;
1297       Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Entity : FieldEntities)
1299         Вызывает OrderEntities.Add(Entity->GetRCId())
1302       Вызывает Preset->Layout.SwapFieldsDefaultGroup(Args, GetGroupId(DragDropOp->GetNodeId()), OrderEntities)
1303       Объявляет — constexpr bool bForceMouseClick = true;
1304       Вызывает SetSelection(FindGroupById(Args.OriginGroupId), bForceMouseClick)
1305       Возвращает FReply::Handled()
1308     Объявляет — FGuid DragOriginGroupId = GetGroupId(DragDropOp->GetNodeId());
1309     Если (!DragOriginGroupId.IsValid())
1311       Возвращает FReply::Unhandled()
1314     Объявляет — FRemoteControlPresetLayout::FFieldSwapArgs Args;
1315     Записывает в Args.OriginGroupId значение DragOriginGroupId
1316     Записывает в Args.TargetGroupId значение DragTargetGroup->GetRCId()
1317     Записывает в Args.DraggedFieldsIds значение DragDropOp->GetSelectedFieldsId()
1319     Если (TargetEntity)
1321       Записывает в Args.TargetFieldId значение TargetEntity->GetRCId()
1323     Иначе
1325       Если (Args.OriginGroupId == Args.TargetGroupId)
1328         Возвращает FReply::Unhandled()
1332     Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveField", "Move exposed field"));
1333     Вызывает Preset->Modify()
1334     Вызывает Preset->Layout.SwapFields(Args)
1335     Объявляет — constexpr bool bForceMouseClick = true;
1336     Вызывает SetSelection(FindGroupById(Args.OriginGroupId), bForceMouseClick)
1337     Возвращает FReply::Handled()
1340 Иначе
1340   Если (DragDropOperation->IsOfType<FFieldGroupDragDropOp>())
1342     Если (TSharedPtr<FFieldGroupDragDropOp> DragDropOp = StaticCastSharedPtr<FFieldGroupDragDropOp>(DragDropOperation))
1344       Объявляет — FGuid DragOriginGroupId = DragDropOp->GetGroupId();
1345       Объявляет — FGuid DragTargetGroupId = DragTargetGroup->GetRCId();
1347       Если (DragOriginGroupId == DragTargetGroupId)
1350         Возвращает FReply::Unhandled()
1353       Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveGroup", "Move Group"));
1354       Вызывает Preset->Modify()
1355       Вызывает Preset->Layout.SwapGroups(DragOriginGroupId, DragTargetGroupId)
1356       Возвращает FReply::Handled()
1360 Возвращает FReply::Unhandled()
```

<a id="sym-897178"></a>

## SRCPanelExposedEntitiesList::GetGroupId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1363 · function

```
FGuid SRCPanelExposedEntitiesList::GetGroupId(const FGuid & EntityId)
```

AST · строки 1363–1374

```
1365 Объявляет — FGuid GroupId;
1366 Если (URemoteControlPreset* Preset = GetPreset())
1368   Если (FRemoteControlPresetGroup* Group = Preset->Layout.FindGroupFromField(EntityId))
1370     Записывает в GroupId значение Group->Id
1373 Возвращает GroupId
```

<a id="sym-897179"></a>

## SRCPanelExposedEntitiesList::OnCreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1376 · function

```
FReply SRCPanelExposedEntitiesList::OnCreateGroup()
```

AST · строки 1376–1386

```
1378 Если (URemoteControlPreset* Preset = GetPreset())
1380   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateGroup", "Create Group"));
1381   Вызывает Preset->Modify()
1382   Вызывает Preset->Layout.CreateGroup()
1383   Возвращает FReply::Handled()
1385 Возвращает FReply::Unhandled()
```

<a id="sym-897180"></a>

## SRCPanelExposedEntitiesList::OnDeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1388 · function

```
void SRCPanelExposedEntitiesList::OnDeleteGroup(const FGuid & GroupId)
```

AST · строки 1388–1396

```
1390 Если (URemoteControlPreset* Preset = GetPreset())
1392   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteGroup", "Delete Group"));
1393   Вызывает Preset->Modify()
1394   Вызывает Preset->Layout.DeleteGroup(GroupId)
```

<a id="sym-897181"></a>

## SRCPanelExposedEntitiesList::OnEntityRebind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1398 · function

```
void SRCPanelExposedEntitiesList::OnEntityRebind(const FGuid & InEntityGuid)
```

AST · строки 1398–1408

```
1400 Объявляет — const TSharedPtr<SRCPanelTreeNode>* FoundNode = FieldEntities.FindByPredicate([InEntityGuid] (const TSharedPtr<SRCPanelTreeNode>& InNode) { return InNode->GetRCId() == InEntityGuid; } );
1401 Если (FoundNode && FoundNode->IsValid())
1403   Если (const TSharedPtr<SRCPanelExposedEntity>& Entity = StaticCastSharedPtr<SRCPanelExposedEntity>(*FoundNode))
1405     Вызывает Entity->Refresh()
```

<a id="sym-897182"></a>

## SRCPanelExposedEntitiesList::OnEntityRebind::__anoneb099b221302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1400 · function

```
SRCPanelExposedEntitiesList::OnEntityRebind::__anoneb099b221302(const TSharedPtr<SRCPanelTreeNode>& InNode)
```

Лямбда AST · строки 1400–1400

```
1400 Захват лямбды — [InEntityGuid]
1400 Возвращает InNode->GetRCId() == InEntityGuid
```

<a id="sym-897183"></a>

## SRCPanelExposedEntitiesList::SelectActorsInlevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1410 · function

```
void SRCPanelExposedEntitiesList::SelectActorsInlevel(const TArray<UObject * > & Objects)
```

AST · строки 1410–1435

```
1412 Если (GEditor)
1415   Объявляет — USelection* Selection = GEditor->GetSelectedComponents();
1417   Если (Selection->Num() == 1 && Objects.Num() == 1 && Selection->GetSelectedObject(0) != nullptr && Selection->GetSelectedObject(0)->GetTypedOuter<AActor>() == Objects[0])
1422     Завершает вызов без значения
1425   Вызывает GEditor->SelectNone(false, true, false)
1427   Перебор — for (UObject* Object : Objects)
1429     Если (AActor* Actor = Cast<AActor>(Object))
1431       Вызывает GEditor->SelectActor(Actor, true, true, true)
```

<a id="sym-897184"></a>

## SRCPanelExposedEntitiesList::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1437 · function

```
void SRCPanelExposedEntitiesList::RegisterEvents()
```

AST · строки 1437–1442

```
1439 Записывает в OnPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SRCPanelExposedEntitiesList::OnObjectPropertyChange)
1441 Записывает в OnProtocolBindingAddedOrRemovedHandle значение IRemoteControlProtocolWidgetsModule::Get().OnProtocolBindingAddedOrRemoved().AddSP(this, &SRCPanelExposedEntitiesList::OnProtocolBindingAddedOrRemoved)
```

<a id="sym-897185"></a>

## SRCPanelExposedEntitiesList::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1444 · function

```
void SRCPanelExposedEntitiesList::UnregisterEvents()
```

AST · строки 1444–1449

```
1446 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedHandle)
1448 Вызывает IRemoteControlProtocolWidgetsModule::Get().OnProtocolBindingAddedOrRemoved().Remove(OnProtocolBindingAddedOrRemovedHandle)
```

<a id="sym-897186"></a>

## SRCPanelExposedEntitiesList::OnFilterChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1451 · function

```
void SRCPanelExposedEntitiesList::OnFilterChanged()
```

AST · строки 1451–1458

```
1453 Вызывает check(FilterPtr.IsValid())
1455 Объявляет — const FRCFilter Filter = FilterPtr->GetCombinedBackendFilter();
1457 Вызывает SetBackendFilter(Filter)
```

<a id="sym-897187"></a>

## SRCPanelExposedEntitiesList::OnSearchTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1460 · function

```
void SRCPanelExposedEntitiesList::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 1460–1478

```
1462 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
1463 Вызывает SearchBoxPtr->SetError(SearchTextFilter->GetFilterErrorText())
1464 Записывает в *SearchedText значение InFilterText
1466 Объявляет — const int32 Length = InFilterText.ToString().Len();
1468 Если (Length > 3)
1470   Вызывает TryRefreshingSearch(InFilterText)
1472 Иначе
1472   Если (Length == 3 || Length == 0)
1474     Вызывает ResetSearch()
1476     Вызывает Refresh()
```

<a id="sym-897188"></a>

## SRCPanelExposedEntitiesList::OnSearchTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1480 · function

```
void SRCPanelExposedEntitiesList::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

AST · строки 1480–1492

```
1482 Если (InCommitType == ETextCommit::OnCleared || InFilterText.IsEmpty())
1484   Вызывает ResetSearch()
1486   Вызывает Refresh()
1488   Завершает вызов без значения
1491 Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-897189"></a>

## SRCPanelExposedEntitiesList::PopulateSearchStrings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1494 · function

```
void SRCPanelExposedEntitiesList::PopulateSearchStrings(const SRCPanelTreeNode & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 1494–1503

```
1496 Если (const URemoteControlPreset* Preset = GetPreset())
1498   Если (const TSharedPtr<const FRemoteControlEntity> Entity = Preset->GetExposedEntity<FRemoteControlEntity>(Item.GetRCId()).Pin())
1500     Вызывает OutSearchStrings.Add(Entity->GetLabel().ToString())
```

<a id="sym-897190"></a>

## SRCPanelExposedEntitiesList::FindGroupById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1505 · function

```
TSharedPtr<SRCPanelGroup> SRCPanelExposedEntitiesList::FindGroupById(const FGuid & Id)
```

AST · строки 1505–1513

```
1507 Объявляет — TSharedPtr<SRCPanelGroup> TargetGroup;
1508 Если (TSharedPtr<SRCPanelGroup>* FoundGroup = FieldGroups.FindByPredicate([Id](const TSharedPtr<SRCPanelGroup>& InGroup) {return InGroup->GetRCId() == Id; }))
1510   Записывает в TargetGroup значение *FoundGroup
1512 Возвращает TargetGroup
```

<a id="sym-897191"></a>

## SRCPanelExposedEntitiesList::FindGroupById::__anoneb099b221402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1508 · function

```
SRCPanelExposedEntitiesList::FindGroupById::__anoneb099b221402(const TSharedPtr<SRCPanelGroup>& InGroup)
```

Лямбда AST · строки 1508–1508

```
1508 Захват лямбды — [Id]
1508 Возвращает InGroup->GetRCId() == Id
```

<a id="sym-897192"></a>

## SRCPanelExposedEntitiesList::OnContextMenuOpening

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1515 · function

```
TSharedPtr<SWidget> SRCPanelExposedEntitiesList::OnContextMenuOpening(SRCPanelTreeNode::ENodeType InType)
```

AST · строки 1515–1523

```
1517 Если (TSharedPtr<SRCPanelTreeNode> SelectedNode = InType == SRCPanelTreeNode::Group ? SRCPanelExposedEntitiesList::GetSelectedGroup() : SRCPanelExposedEntitiesList::GetSelectedEntity())
1519   Возвращает SelectedNode->GetContextMenu()
1522 Возвращает nullptr
```

<a id="sym-897193"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1525 · function

```
TSharedRef<SWidget> SRCPanelExposedEntitiesList::GetGroupMenuContentWidget()
```

AST · строки 1525–1600

```
1527 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = false;
1528 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1531 Вызывает MenuBuilder.BeginSection(FName(TEXT("RCGroupingType")), LOCTEXT("RCGroupingTypeHeader", "Group by"))
1533 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCNoGroupingLabel", "No Grouping"), LOCTEXT("RCNoGroupingTooltip", "No grouping set. Show items as a flat list"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::OnCreateFieldGroup, ERCFieldGroupType::None), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]{ return CurrentGroupType == ERCFieldGroupType::None; })), NAME_None, EUserInterfaceActionType::RadioButton)
1544 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCGroupPropertyIdLabel", "Property Id"), LOCTEXT("RCGroupPropertyIdTooltip", "Group by Property Id"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::OnCreateFieldGroup, ERCFieldGroupType::PropertyId), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]{ return CurrentGroupType == ERCFieldGroupType::PropertyId; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1556 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCGroupOwnerLabel", "Owner"), LOCTEXT("RCGroupOwnerTooltip", "Group by Owner"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::OnCreateFieldGroup, ERCFieldGroupType::Owner), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]{ return CurrentGroupType == ERCFieldGroupType::Owner; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1568 Вызывает MenuBuilder.EndSection()
1571 Вызывает MenuBuilder.BeginSection(FName(TEXT("RCSortingType")), LOCTEXT("RCSortingTypeHeader", "Sort by"))
1573 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCSortAscendingGroupLabel", "Ascending"), LOCTEXT("RCSortAscendingGroupTooltip", "Sort groups ascending"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::OnGroupOrderChanged, ERCFieldGroupOrder::Ascending), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]{ return CurrentGroupSortType == ERCFieldGroupOrder::Ascending; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1585 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCSortDescendingGroupLabel", "Descending"), LOCTEXT("RCSortDescendingGroupTooltip", "Sort groups descending"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRCPanelExposedEntitiesList::OnGroupOrderChanged, ERCFieldGroupOrder::Descending), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]{ return CurrentGroupSortType == ERCFieldGroupOrder::Descending; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1597 Вызывает MenuBuilder.EndSection()
1599 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-897194"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1540 · function

```
SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221502
```

Лямбда AST · строки 1540–1540

```
1540 Захват лямбды — [this]
1540 Возвращает CurrentGroupType == ERCFieldGroupType::None
```

<a id="sym-897195"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1551 · function

```
SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221602
```

Лямбда AST · строки 1551–1551

```
1551 Захват лямбды — [this]
1551 Возвращает CurrentGroupType == ERCFieldGroupType::PropertyId
```

<a id="sym-897196"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1563 · function

```
SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221702
```

Лямбда AST · строки 1563–1563

```
1563 Захват лямбды — [this]
1563 Возвращает CurrentGroupType == ERCFieldGroupType::Owner
```

<a id="sym-897197"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1580 · function

```
SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221802
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — [this]
1580 Возвращает CurrentGroupSortType == ERCFieldGroupOrder::Ascending
```

<a id="sym-897198"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1592 · function

```
SRCPanelExposedEntitiesList::GetGroupMenuContentWidget::__anoneb099b221902
```

Лямбда AST · строки 1592–1592

```
1592 Захват лямбды — [this]
1592 Возвращает CurrentGroupSortType == ERCFieldGroupOrder::Descending
```

<a id="sym-897199"></a>

## SRCPanelExposedEntitiesList::OnCreateFieldGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1602 · function

```
void SRCPanelExposedEntitiesList::OnCreateFieldGroup(ERCFieldGroupType InFieldGroupType)
```

AST · строки 1602–1609

```
1604 Записывает в CurrentGroupType значение InFieldGroupType
1605 Вызывает CreateFieldGroup()
1606 Вызывает OrderGroups()
1608 Вызывает StoreListSettings()
```

<a id="sym-897200"></a>

## SRCPanelExposedEntitiesList::CreateFieldGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1611 · function

```
void SRCPanelExposedEntitiesList::CreateFieldGroup()
```

AST · строки 1611–1678

```
1613 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1614 Если (!Preset)
1616   Завершает вызов без значения
1619 Вызывает FieldEntitiesGroups.Reset()
1620 Объявляет — TSet<FName> GroupKeys;
1621 Если (CurrentGroupType == ERCFieldGroupType::PropertyId)
1623   Перебор — for (TSharedPtr<SRCPanelTreeNode> Entity : CachedFieldEntities)
1625     Если (TSharedPtr<SRCPanelExposedField> ExposedField = StaticCastSharedPtr<SRCPanelExposedField>(Entity))
1627       Если (!GroupKeys.Contains(ExposedField->GetPropertyId()))
1629         Вызывает GroupKeys.Add(ExposedField->GetPropertyId())
1630         Объявляет — TSharedRef<SRCPanelExposedEntitiesGroup> GroupWidget = SNew(SRCPanelExposedEntitiesGroup, CurrentGroupType, Preset) .FieldKey(ExposedField->GetPropertyId()) .OnGroupPropertyIdChanged(this, &SRCPanelExposedEntitiesList::CreateGroupsAndSort);
1634         Вызывает GroupWidget->AssignChildren(CachedFieldEntities)
1635         Вызывает FieldEntitiesGroups.Add(GroupWidget)
1640 Иначе
1640   Если (CurrentGroupType == ERCFieldGroupType::Owner)
1642     Перебор — for (TSharedPtr<SRCPanelTreeNode> Entity : CachedFieldEntities)
1644       Если (TSharedPtr<SRCPanelExposedField> ExposedField = StaticCastSharedPtr<SRCPanelExposedField>(Entity))
1646         Объявляет — const FName OwnerPathName = ExposedField->GetOwnerPathName();
1648         Если (!GroupKeys.Contains(OwnerPathName))
1650           Вызывает GroupKeys.Add(OwnerPathName)
1652           Объявляет — TSharedRef<SRCPanelExposedEntitiesGroup> GroupWidget = SNew(SRCPanelExposedEntitiesGroup, CurrentGroupType, Preset) .FieldKey(OwnerPathName);
1655           Вызывает GroupWidget->AssignChildren(CachedFieldEntities)
1656           Вызывает FieldEntitiesGroups.Add(GroupWidget)
1662 Если (CurrentGroupType == ERCFieldGroupType::None && FieldsListView.IsValid())
1665   Записывает в FieldEntities значение CachedFieldEntities
1666   Вызывает FieldsListView->RequestTreeRefresh()
1668 Иначе
1668   Если (FieldEntitiesGroups.Num())
1670     Вызывает FieldEntities.Empty()
1671     Перебор — for (const TSharedPtr<SRCPanelExposedEntitiesGroup>& Group : FieldEntitiesGroups)
1673       Вызывает FieldEntities.Add(Group)
1676     Записывает в bRefreshEntitiesGroups значение true
```

<a id="sym-897201"></a>

## SRCPanelExposedEntitiesList::OnGroupOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1680 · function

```
void SRCPanelExposedEntitiesList::OnGroupOrderChanged(ERCFieldGroupOrder InGroupOrder)
```

AST · строки 1680–1684

```
1682 Записывает в CurrentGroupSortType значение CurrentGroupSortType == InGroupOrder? ERCFieldGroupOrder::None : InGroupOrder
1683 Вызывает OrderGroups()
```

<a id="sym-897202"></a>

## SRCPanelExposedEntitiesList::OrderGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1686 · function

```
void SRCPanelExposedEntitiesList::OrderGroups()
```

AST · строки 1686–1723

```
1688 Если (CurrentGroupType == ERCFieldGroupType::None)
1690   Завершает вызов без значения
1693 Если (CurrentGroupSortType == ERCFieldGroupOrder::Ascending)
1695   Вызывает FieldEntities.Sort([](const TSharedPtr<SRCPanelTreeNode>& InFirst, const TSharedPtr<SRCPanelTreeNode>& InSecond) { if (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupFirst = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InFirst)) { if (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupSecond = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InSecond)) { return FieldGroupFirst->GetFieldKey().Compare(FieldGroupSecond->GetFieldKey()) <= 0; } } return false; })
1707 Иначе
1707   Если (CurrentGroupSortType == ERCFieldGroupOrder::Descending)
1709     Вызывает FieldEntities.Sort([](const TSharedPtr<SRCPanelTreeNode>& InFirst, const TSharedPtr<SRCPanelTreeNode>& InSecond) { if (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupFirst = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InFirst)) { if (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupSecond = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InSecond)) { return FieldGroupFirst->GetFieldKey().Compare(FieldGroupSecond->GetFieldKey()) > 0; } } return false; })
1722 Записывает в bRefreshEntitiesGroups значение true
```

<a id="sym-897203"></a>

## SRCPanelExposedEntitiesList::OrderGroups::__anoneb099b221a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1696 · function

```
SRCPanelExposedEntitiesList::OrderGroups::__anoneb099b221a02(const TSharedPtr<SRCPanelTreeNode>& InFirst, const TSharedPtr<SRCPanelTreeNode>& InSecond)
```

Лямбда AST · строки 1696–1705

```
1695 Захват лямбды — []
1697 Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupFirst = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InFirst))
1699   Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupSecond = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InSecond))
1701     Возвращает FieldGroupFirst->GetFieldKey().Compare(FieldGroupSecond->GetFieldKey()) <= 0
1704 Возвращает false
```

<a id="sym-897204"></a>

## SRCPanelExposedEntitiesList::OrderGroups::__anoneb099b221b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1710 · function

```
SRCPanelExposedEntitiesList::OrderGroups::__anoneb099b221b02(const TSharedPtr<SRCPanelTreeNode>& InFirst, const TSharedPtr<SRCPanelTreeNode>& InSecond)
```

Лямбда AST · строки 1710–1719

```
1709 Захват лямбды — []
1711 Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupFirst = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InFirst))
1713   Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroupSecond = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(InSecond))
1715     Возвращает FieldGroupFirst->GetFieldKey().Compare(FieldGroupSecond->GetFieldKey()) > 0
1718 Возвращает false
```

<a id="sym-897205"></a>

## SRCPanelExposedEntitiesList::RefreshGroupsAndRestoreExpansions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1725 · function

```
void SRCPanelExposedEntitiesList::RefreshGroupsAndRestoreExpansions()
```

AST · строки 1725–1751

```
1727 Объявляет — TSet<TSharedPtr<SRCPanelTreeNode>> ExpandedItems;
1728 Вызывает FieldsListView->GetExpandedItems(ExpandedItems)
1729 Вызывает FieldsListView->RequestTreeRefresh()
1730 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& ExpandedItem : ExpandedItems)
1732   Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroup = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(ExpandedItem))
1734     Если (FieldGroup->GetGroupType() == CurrentGroupType)
1736       Перебор — for (const TSharedPtr<SRCPanelExposedEntitiesGroup>& Group : FieldEntitiesGroups)
1738         Если (Group->GetFieldKey() == FieldGroup->GetFieldKey())
1740           Вызывает FieldsListView->SetItemExpansion(Group, true)
1741           Выходит из ближайшего цикла или switch — break;
1746   Иначе
1748     Вызывает FieldsListView->SetItemExpansion(ExpandedItem, true)
```

<a id="sym-897206"></a>

## SRCPanelExposedEntitiesList::CreateGroupsAndSort

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1753 · function

```
void SRCPanelExposedEntitiesList::CreateGroupsAndSort()
```

AST · строки 1753–1759

```
1755 Вызывает CreateFieldGroup()
1756 Вызывает OrderGroups()
1758 Вызывает StoreListSettings()
```

<a id="sym-897207"></a>

## SRCPanelExposedEntitiesList::RegisterPresetDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1761 · function

```
void SRCPanelExposedEntitiesList::RegisterPresetDelegates()
```

AST · строки 1761–1779

```
1763 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1764 Если (!Preset)
1766   Завершает вызов без значения
1769 Объявляет — FRemoteControlPresetLayout& Layout = Preset->Layout;
1770 Вызывает Layout.OnGroupAdded().AddSP(this, &SRCPanelExposedEntitiesList::OnGroupAdded)
1771 Вызывает Layout.OnGroupDeleted().AddSP(this, &SRCPanelExposedEntitiesList::OnGroupDeleted)
1772 Вызывает Layout.OnGroupOrderChanged().AddSP(this, &SRCPanelExposedEntitiesList::OnGroupOrderChanged)
1773 Вызывает Layout.OnGroupRenamed().AddSP(this, &SRCPanelExposedEntitiesList::OnGroupRenamed)
1774 Вызывает Layout.OnFieldAdded().AddSP(this, &SRCPanelExposedEntitiesList::OnFieldAdded)
1775 Вызывает Layout.OnFieldDeleted().AddSP(this, &SRCPanelExposedEntitiesList::OnFieldDeleted)
1776 Вызывает Layout.OnFieldOrderChanged().AddSP(this, &SRCPanelExposedEntitiesList::OnFieldOrderChanged)
1777 Вызывает Preset->OnEntitiesUpdated().AddSP(this, &SRCPanelExposedEntitiesList::OnEntitiesUpdated)
1778 Вызывает Preset->OnEntityRebind().AddSP(this, &SRCPanelExposedEntitiesList::OnEntityRebind)
```

<a id="sym-897208"></a>

## SRCPanelExposedEntitiesList::UnregisterPresetDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1781 · function

```
void SRCPanelExposedEntitiesList::UnregisterPresetDelegates()
```

AST · строки 1781–1796

```
1783 Если (URemoteControlPreset* Preset = GetPreset())
1785   Объявляет — FRemoteControlPresetLayout& Layout = Preset->Layout;
1786   Вызывает Preset->OnEntitiesUpdated().RemoveAll(this)
1787   Вызывает Preset->OnEntityRebind().RemoveAll(this)
1788   Вызывает Layout.OnFieldOrderChanged().RemoveAll(this)
1789   Вызывает Layout.OnFieldDeleted().RemoveAll(this)
1790   Вызывает Layout.OnFieldAdded().RemoveAll(this)
1791   Вызывает Layout.OnGroupRenamed().RemoveAll(this)
1792   Вызывает Layout.OnGroupOrderChanged().RemoveAll(this)
1793   Вызывает Layout.OnGroupDeleted().RemoveAll(this)
1794   Вызывает Layout.OnGroupAdded().RemoveAll(this)
```

<a id="sym-897209"></a>

## SRCPanelExposedEntitiesList::OnEntityAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1798 · function

```
void SRCPanelExposedEntitiesList::OnEntityAdded(const FGuid & InEntityId)
```

AST · строки 1798–1829

```
1800 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1801 Если (!Preset)
1803   Завершает вызов без значения
1806 Объявляет — auto ExposeEntity = [This=this, Preset, InEntityId](TSharedPtr<SRCPanelTreeNode>&& Node) { if (Node) { This->FieldWidgetMap.Add(InEntityId, Node); if (TSharedPtr<SRCPanelGroup> SRCGroup = This->FindGroupById(This->GetGroupId(InEntityId))) { SRCGroup->GetNodes().Add(MoveTemp(Node)); This->GenerateListWidgets(*Preset->Layout.GetGroup(This->GetGroupId(InEntityId))); } } };
1820 Объявляет — FGenerateWidgetArgs Args;
1821 Записывает в Args.Preset значение Preset
1822 Записывает в Args.WidgetRegistry значение WidgetRegistry
1823 Записывает в Args.ColumnSizeData значение ColumnSizeData
1824 Записывает в Args.bIsInLiveMode значение bIsInLiveMode
1825 Записывает в Args.Entity значение Preset->GetExposedEntity(InEntityId).Pin()
1826 Записывает в Args.CommandList значение CommandList
1828 Вызывает ExposeEntity(FRemoteControlUIModule::Get().GenerateEntityWidget(Args))
```

<a id="sym-897210"></a>

## SRCPanelExposedEntitiesList::OnEntityAdded::__anoneb099b221c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1807 · function

```
SRCPanelExposedEntitiesList::OnEntityAdded::__anoneb099b221c02(TSharedPtr<SRCPanelTreeNode>&& Node)
```

Лямбда AST · строки 1807–1818

```
1806 Захват лямбды — [This=this, Preset, InEntityId]
1808 Если (Node)
1810   Вызывает This->FieldWidgetMap.Add(InEntityId, Node)
1812   Если (TSharedPtr<SRCPanelGroup> SRCGroup = This->FindGroupById(This->GetGroupId(InEntityId)))
1814     Вызывает SRCGroup->GetNodes().Add(MoveTemp(Node))
1815     Вызывает This->GenerateListWidgets(*Preset->Layout.GetGroup(This->GetGroupId(InEntityId)))
```

<a id="sym-897211"></a>

## SRCPanelExposedEntitiesList::OnEntityRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1831 · function

```
void SRCPanelExposedEntitiesList::OnEntityRemoved(const FGuid & InGroupId,const FGuid & InEntityId)
```

AST · строки 1831–1856

```
1833 Если (TSharedPtr<SRCPanelGroup> PanelGroup = FindGroupById(InGroupId))
1835   Объявляет — const int32 EntityIndex = PanelGroup->GetNodes().IndexOfByPredicate([InEntityId](const TSharedPtr<SRCPanelTreeNode>& Node) { return Node->GetRCId() == InEntityId; });
1836   Если (EntityIndex != INDEX_NONE)
1838     Вызывает PanelGroup->GetNodes().RemoveAt(EntityIndex)
1842 Если (const TSharedPtr<SRCPanelTreeNode> Node = GetSelectedEntity())
1844   Если (Node->GetRCId() == InEntityId)
1846     Вызывает OnSelectionChangeDelegate.Broadcast(nullptr)
1850 Вызывает FieldWidgetMap.Remove(InEntityId)
1852 Если (URemoteControlPreset* Preset = GetPreset())
1854   Вызывает GenerateListWidgets(*Preset->Layout.GetGroup(InGroupId))
```

<a id="sym-897212"></a>

## SRCPanelExposedEntitiesList::OnEntityRemoved::__anoneb099b221d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1835 · function

```
SRCPanelExposedEntitiesList::OnEntityRemoved::__anoneb099b221d02(const TSharedPtr<SRCPanelTreeNode>& Node)
```

Лямбда AST · строки 1835–1835

```
1835 Захват лямбды — [InEntityId]
1835 Возвращает Node->GetRCId() == InEntityId
```

<a id="sym-897213"></a>

## SRCPanelExposedEntitiesList::OnGroupAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1858 · function

```
void SRCPanelExposedEntitiesList::OnGroupAdded(const FRemoteControlPresetGroup & Group)
```

AST · строки 1858–1893

```
1860 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1861 Если (!Preset)
1863   Завершает вызов без значения
1866 Объявляет — TSharedRef<SRCPanelGroup> FieldGroup = SNew(SRCPanelGroup, Preset, ColumnSizeData) .Id(Group.Id) .Name(Group.Name) .OnFieldDropEvent(this, &SRCPanelExposedEntitiesList::OnDropOnGroup) .OnGetGroupId(this, &SRCPanelExposedEntitiesList::GetGroupId) .OnDeleteGroup(this, &SRCPanelExposedEntitiesList::OnDeleteGroup) .LiveMode(bIsInLiveMode) .CommandList(CommandList);
1875 Вызывает FieldGroups.Add(FieldGroup)
1877 Вызывает FieldGroup->GetNodes().Reserve(Group.GetFields().Num())
1879 Перебор — for (FGuid FieldId : Group.GetFields())
1881   Если (TSharedPtr<SRCPanelTreeNode>* Widget = FieldWidgetMap.Find(FieldId))
1883     Вызывает FieldGroup->GetNodes().Add(*Widget)
1887 Вызывает FieldGroup->EnterRenameMode()
1888 Вызывает GroupsListView->SetSelection(FieldGroup, ESelectInfo::OnMouseClick)
1889 Вызывает GroupsListView->ScrollToBottom()
1890 Вызывает GroupsListView->RequestListRefresh()
1892 Вызывает RequestSearchOrFilter()
```

<a id="sym-897214"></a>

## SRCPanelExposedEntitiesList::OnGroupDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1895 · function

```
void SRCPanelExposedEntitiesList::OnGroupDeleted(FRemoteControlPresetGroup DeletedGroup)
```

AST · строки 1895–1914

```
1897 Объявляет — int32 Index = FieldGroups.IndexOfByPredicate([&DeletedGroup](const TSharedPtr<SRCPanelGroup>& Group) { return Group->GetRCId() == DeletedGroup.Id; });
1899 Если (TSharedPtr<SRCPanelTreeNode> Node = GetSelectedEntity())
1901   Если (DeletedGroup.GetFields().Contains(Node->GetRCId()))
1903     Вызывает OnSelectionChangeDelegate.Broadcast(nullptr)
1907 Если (Index != INDEX_NONE)
1909   Вызывает FieldGroups.RemoveAt(Index)
1910   Вызывает GroupsListView->RequestListRefresh()
1913 Вызывает RequestSearchOrFilter()
```

<a id="sym-897215"></a>

## SRCPanelExposedEntitiesList::OnGroupDeleted::__anoneb099b221e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1897 · function

```
SRCPanelExposedEntitiesList::OnGroupDeleted::__anoneb099b221e02(const TSharedPtr<SRCPanelGroup>& Group)
```

Лямбда AST · строки 1897–1897

```
1897 Захват лямбды — [&DeletedGroup]
1897 Возвращает Group->GetRCId() == DeletedGroup.Id
```

<a id="sym-897216"></a>

## SRCPanelExposedEntitiesList::OnGroupOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1916 · function

```
void SRCPanelExposedEntitiesList::OnGroupOrderChanged(const TArray<FGuid> & GroupIds)
```

AST · строки 1916–1933

```
1918 Объявляет — TMap<FGuid, int32> IndicesMap;
1919 Вызывает IndicesMap.Reserve(GroupIds.Num())
1920 Цикл — for (auto It = GroupIds.CreateConstIterator(); It; ++It)
1922   Вызывает IndicesMap.Add(*It, It.GetIndex())
1925 Объявляет — auto SortFunc = [&IndicesMap] (const TSharedPtr<SRCPanelGroup>& A, const TSharedPtr<SRCPanelGroup>& B) { return IndicesMap.FindChecked(A->GetRCId()) < IndicesMap.FindChecked(B->GetRCId()); };
1931 Вызывает FieldGroups.Sort(SortFunc)
1932 Вызывает GroupsListView->RequestListRefresh()
```

<a id="sym-897217"></a>

## SRCPanelExposedEntitiesList::OnGroupOrderChanged::__anoneb099b221f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1927 · function

```
SRCPanelExposedEntitiesList::OnGroupOrderChanged::__anoneb099b221f02(const TSharedPtr<SRCPanelGroup>& A, const TSharedPtr<SRCPanelGroup>& B)
```

Лямбда AST · строки 1927–1929

```
1925 Захват лямбды — [&IndicesMap]
1928 Возвращает IndicesMap.FindChecked(A->GetRCId()) < IndicesMap.FindChecked(B->GetRCId())
```

<a id="sym-897218"></a>

## SRCPanelExposedEntitiesList::OnGroupRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1935 · function

```
void SRCPanelExposedEntitiesList::OnGroupRenamed(const FGuid & GroupId,FName NewName)
```

AST · строки 1935–1941

```
1937 Если (TSharedPtr<SRCPanelGroup> Group = FindGroupById(GroupId))
1939   Вызывает Group->SetName(NewName)
```

<a id="sym-897219"></a>

## SRCPanelExposedEntitiesList::OnFieldAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1943 · function

```
void SRCPanelExposedEntitiesList::OnFieldAdded(const FGuid & GroupId,const FGuid & FieldId,int32 FieldPosition)
```

AST · строки 1943–1948

```
1945 Вызывает OnEntityAdded(FieldId)
1947 Вызывает RequestSearchOrFilter()
```

<a id="sym-897220"></a>

## SRCPanelExposedEntitiesList::OnFieldDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1950 · function

```
void SRCPanelExposedEntitiesList::OnFieldDeleted(const FGuid & GroupId,const FGuid & FieldId,int32 FieldPosition)
```

AST · строки 1950–1955

```
1952 Вызывает OnEntityRemoved(GroupId, FieldId)
1954 Вызывает RequestSearchOrFilter()
```

<a id="sym-897221"></a>

## SRCPanelExposedEntitiesList::OnFieldOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1957 · function

```
void SRCPanelExposedEntitiesList::OnFieldOrderChanged(const FGuid & GroupId,const TArray<FGuid> & Fields)
```

AST · строки 1957–1999

```
1959 Если (TSharedPtr<SRCPanelGroup>* Group = FieldGroups.FindByPredicate([GroupId](const TSharedPtr<SRCPanelGroup>& InGroup) {return InGroup->GetRCId() == GroupId; }))
1962   Объявляет — TMap<FGuid, int32> OrderMap;
1963   Вызывает OrderMap.Reserve(Fields.Num())
1964   Цикл — for (auto It = Fields.CreateConstIterator(); It; ++It)
1966     Вызывает OrderMap.Add(*It, It.GetIndex())
1969   Если (*Group)
1971     Объявляет — URemoteControlPreset* const Preset = GetPreset();
1972     Если (Preset && Preset->Layout.IsDefaultGroup((*Group)->GetRCId()))
1974       Вызывает FieldWidgetMap.ValueSort( [&OrderMap] (const TSharedPtr<SRCPanelTreeNode>& A, const TSharedPtr<SRCPanelTreeNode>& B) { return OrderMap.FindChecked(A->GetRCId()) < OrderMap.FindChecked(B->GetRCId()); })
1980       Объявляет — TArray<FGuid> OrderedGuid;
1981       Вызывает FieldWidgetMap.GenerateKeyArray(OrderedGuid)
1983       Вызывает Preset->Layout.SetDefaultGroupOrder(OrderedGuid)
1985     Иначе
1987       Вызывает (*Group)->GetNodes().Sort( [&OrderMap] (const TSharedPtr<SRCPanelTreeNode>& A, const TSharedPtr<SRCPanelTreeNode>& B) { return OrderMap.FindChecked(A->GetRCId()) < OrderMap.FindChecked(B->GetRCId()); })
1997 Вызывает GroupsListView->RequestListRefresh()
1998 Вызывает FieldsListView->RequestListRefresh()
```

<a id="sym-897222"></a>

## SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1959 · function

```
SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222002(const TSharedPtr<SRCPanelGroup>& InGroup)
```

Лямбда AST · строки 1959–1959

```
1959 Захват лямбды — [GroupId]
1959 Возвращает InGroup->GetRCId() == GroupId
```

<a id="sym-897223"></a>

## SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1977 · function

```
SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222102(const TSharedPtr<SRCPanelTreeNode>& A, const TSharedPtr<SRCPanelTreeNode>& B)
```

Лямбда AST · строки 1977–1979

```
1975 Захват лямбды — [&OrderMap]
1978 Возвращает OrderMap.FindChecked(A->GetRCId()) < OrderMap.FindChecked(B->GetRCId())
```

<a id="sym-897224"></a>

## SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 1990 · function

```
SRCPanelExposedEntitiesList::OnFieldOrderChanged::__anoneb099b222202(const TSharedPtr<SRCPanelTreeNode>& A, const TSharedPtr<SRCPanelTreeNode>& B)
```

Лямбда AST · строки 1990–1992

```
1988 Захват лямбды — [&OrderMap]
1991 Возвращает OrderMap.FindChecked(A->GetRCId()) < OrderMap.FindChecked(B->GetRCId())
```

<a id="sym-897225"></a>

## SRCPanelExposedEntitiesList::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2001 · function

```
void SRCPanelExposedEntitiesList::OnEntitiesUpdated(URemoteControlPreset *,const TSet<FGuid> & UpdatedEntities)
```

AST · строки 2001–2015

```
2003 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([WeakListPtr = TWeakPtr<SRCPanelExposedEntitiesList>(StaticCastSharedRef<SRCPanelExposedEntitiesList>(AsShared()))]() { if (TSharedPtr<SRCPanelExposedEntitiesList> ListPtr = WeakListPtr.Pin()) { ListPtr->GroupsListView->RebuildList(); ListPtr->FieldsListView->RebuildList(); } }))
2012 Вызывает OnEntityListUpdatedDelegate.ExecuteIfBound()
2014 Вызывает RequestSearchOrFilter()
```

<a id="sym-897226"></a>

## SRCPanelExposedEntitiesList::OnEntitiesUpdated::__anoneb099b222302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2004 · function

```
SRCPanelExposedEntitiesList::OnEntitiesUpdated::__anoneb099b222302()
```

Лямбда AST · строки 2004–2010

```
2003 Захват лямбды — [WeakListPtr = TWeakPtr<SRCPanelExposedEntitiesList>(StaticCastSharedRef<SRCPanelExposedEntitiesList>(AsShared()))]
2005 Если (TSharedPtr<SRCPanelExposedEntitiesList> ListPtr = WeakListPtr.Pin())
2007   Вызывает ListPtr->GroupsListView->RebuildList()
2008   Вызывает ListPtr->FieldsListView->RebuildList()
```

<a id="sym-897227"></a>

## SRCPanelExposedEntitiesList::ApplyFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2017 · function

```
void SRCPanelExposedEntitiesList::ApplyFilters()
```

AST · строки 2017–2071

```
2019 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2020 Если (!Preset)
2022   Завершает вызов без значения
2025 Если (BackendFilter.HasAnyActiveFilters())
2028   Если (SearchedText.IsValid() && SearchedText->IsEmpty())
2030     Перебор — for (TWeakPtr<FRemoteControlEntity> WeakEntity : Preset->GetExposedEntities())
2032       Если (const TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
2034         Если (TSharedPtr<SRCPanelTreeNode> SelectedGroup = GetSelectedGroup())
2036           Если (FRemoteControlPresetGroup* EntityGroup = Preset->Layout.FindGroupFromField(Entity->GetId()))
2038             Если (SelectedGroup->GetRCId() == EntityGroup->Id || Preset->Layout.IsDefaultGroup(SelectedGroup->GetRCId()))
2041               Если (TSharedPtr<SRCPanelTreeNode>* FoundNode = FieldWidgetMap.Find(Entity->GetId()))
2043                 Если (BackendFilter.DoesPassFilters(FoundNode->ToSharedRef()))
2045                   Вызывает FieldEntities.AddUnique(*FoundNode)
2054   Иначе
2057     Объявляет — constexpr bool bApplyFilter = false;
2059     Вызывает TryRefreshingSearch(*SearchedText, bApplyFilter)
2063   Вызывает FieldEntities.RemoveAll([&](TSharedPtr<const SRCPanelTreeNode> InEntity) { return !BackendFilter.DoesPassFilters(InEntity.ToSharedRef()); })
2065   Вызывает FieldsListView->RequestListRefresh()
2067 Иначе
2069   Вызывает Refresh()
```

<a id="sym-897228"></a>

## SRCPanelExposedEntitiesList::ApplyFilters::__anoneb099b222402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2063 · function

```
SRCPanelExposedEntitiesList::ApplyFilters::__anoneb099b222402(TSharedPtr<const SRCPanelTreeNode> InEntity)
```

Лямбда AST · строки 2063–2063

```
2063 Захват лямбды — [&]
2063 Возвращает !BackendFilter.DoesPassFilters(InEntity.ToSharedRef())
```

<a id="sym-897229"></a>

## SRCPanelExposedEntitiesList::RequestSearchOrFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2073 · function

```
void SRCPanelExposedEntitiesList::RequestSearchOrFilter()
```

AST · строки 2073–2078

```
2075 Записывает в bSearchRequested значение SearchedText.IsValid() && !SearchedText->IsEmpty()
2077 Записывает в bFilterApplicationRequested значение BackendFilter.HasAnyActiveFilters()
```

<a id="sym-897230"></a>

## SRCPanelExposedEntitiesList::RequestDeleteAllEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2080 · function

```
FReply SRCPanelExposedEntitiesList::RequestDeleteAllEntities()
```

AST · строки 2080–2104

```
2082 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2083 Если (!FieldsListView.IsValid() || !Preset)
2085   Возвращает FReply::Unhandled()
2088 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("DeleteAllEntitiesWarning", "You are about to delete '{0}' entities. This action might not be undone.\nAre you sure you want to proceed?"), FieldWidgetMap.Num());
2090 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
2092 Если (UserResponse == EAppReturnType::Yes)
2094   Объявляет — FScopedTransaction Transaction(LOCTEXT("UnexposeAll", "Unexpose all remote control entities"));
2095   Вызывает Preset->Modify()
2097   Цикл — for (TMap<FGuid, TSharedPtr<SRCPanelTreeNode>>::TConstIterator EntityItr = FieldWidgetMap.CreateConstIterator(); EntityItr; ++EntityItr)
2099     Вызывает Preset->Unexpose(EntityItr->Key)
2103 Возвращает FReply::Handled()
```

<a id="sym-897231"></a>

## SRCPanelExposedEntitiesList::RequestDeleteAllGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2106 · function

```
FReply SRCPanelExposedEntitiesList::RequestDeleteAllGroups()
```

AST · строки 2106–2142

```
2108 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2109 Если (!GroupsListView.IsValid() || !Preset)
2111   Возвращает FReply::Unhandled()
2114 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("DeleteAllGroupsWarning", "You are about to delete '{0}' groups. This action might not be undone.\nAre you sure you want to proceed?"), FieldGroups.Num() - 1);
2116 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
2118 Если (UserResponse == EAppReturnType::Yes)
2120   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteAllGroups", "Delete all remote control groups"));
2121   Вызывает Preset->Modify()
2123   Объявляет — const TArray<FRemoteControlPresetGroup>& RCGroups = Preset->Layout.GetGroups();
2126   Цикл — for (int32 GroupIndex = RCGroups.Num() - 1; GroupIndex >= 0; GroupIndex--)
2128     Объявляет — const FRemoteControlPresetGroup& RCGroup = RCGroups[GroupIndex];
2130     Если (Preset->Layout.IsDefaultGroup(RCGroup.Id))
2132       Переходит к следующей итерации — continue;
2135     Вызывает Preset->Layout.DeleteGroup(RCGroup.Id)
2138   Вызывает Refresh()
2141 Возвращает FReply::Handled()
```

<a id="sym-897232"></a>

## SRCPanelExposedEntitiesList::CreateColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2144 · function

```
SHeaderRow::FColumn::FArguments SRCPanelExposedEntitiesList::CreateColumn(const FName ForColumnName)
```

AST · строки 2144–2166

```
2146 Объявляет — const FText DefaultColumnLabel = GetColumnLabel(ForColumnName);
2148 Если (ForColumnName == RemoteControlPresetColumns::Status || ForColumnName == RemoteControlPresetColumns::BindingStatus)
2150   Объявляет — const SHeaderRow::FColumn::FArguments ColumnArgs = SHeaderRow::Column(ForColumnName) .DefaultLabel(DefaultColumnLabel) .FixedWidth(33.f) .HAlignHeader(HAlign_Center) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding);
2156   Возвращает ColumnArgs
2159 Объявляет — const SHeaderRow::FColumn::FArguments ColumnArgs = SHeaderRow::Column(ForColumnName) .DefaultLabel(DefaultColumnLabel) .FillWidth(this, &SRCPanelExposedEntitiesList::GetColumnSize, ForColumnName) .HAlignHeader(HAlign_Center) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding);
2165 Возвращает ColumnArgs
```

<a id="sym-897233"></a>

## SRCPanelExposedEntitiesList::GetColumnIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2168 · function

```
int32 SRCPanelExposedEntitiesList::GetColumnIndex(const FName & ForColumn) const
```

Возвращает результат GetColumnIndex_Internal с аргументами ForColumn, RemoteControlPresetColumns::Value, ERCColumn::ERC_After. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2168–2171

```
2170 Возвращает GetColumnIndex_Internal(ForColumn, RemoteControlPresetColumns::Value, ERCColumn::ERC_After)
```

<a id="sym-897234"></a>

## SRCPanelExposedEntitiesList::GetColumnIndex_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2173 · function

```
int32 SRCPanelExposedEntitiesList::GetColumnIndex_Internal(const FName & ForColumn,const FName & ExistingColumnName,ERCColumn::Position InPosition) const
```

AST · строки 2173–2223

```
2175 Объявляет — int32 InsertIndex = INDEX_NONE;
2177 Если (FieldsListView.IsValid() && FieldsHeaderRow.IsValid())
2179   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& ExistingColumns = FieldsHeaderRow->GetColumns();
2181   Если (ExistingColumns.IsEmpty())
2183     Возвращает InsertIndex
2186   Объявляет — auto ColumnItr = ExistingColumns.CreateConstIterator();
2188   Цикл с условием — while (ColumnItr)
2191     Если (ColumnItr->ColumnId == ForColumn)
2193       Записывает в InsertIndex значение INDEX_NONE
2195       Выходит из ближайшего цикла или switch — break;
2198     Выбор ветви — switch (InPosition)
2200       Ветка ERCColumn::ERC_After
2201         Если (ColumnItr->ColumnId == ExistingColumnName)
2203           Записывает в InsertIndex значение ColumnItr.GetIndex() + 1
2205           Выходит из ближайшего цикла или switch — break;
2207         Выходит из ближайшего цикла или switch — break;
2208       Ветка ERCColumn::ERC_Before
2209         Если (ColumnItr->ColumnId == ExistingColumnName)
2211           Записывает в InsertIndex значение ColumnItr.GetIndex() - 1
2213           Выходит из ближайшего цикла или switch — break;
2215         Выходит из ближайшего цикла или switch — break;
2218     Операция — ++ColumnItr
2222 Возвращает InsertIndex
```

<a id="sym-897235"></a>

## SRCPanelExposedEntitiesList::GetColumnLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2225 · function

```
FText SRCPanelExposedEntitiesList::GetColumnLabel(const FName & ForColumn) const
```

AST · строки 2225–2253

```
2227 Если (ForColumn == RemoteControlPresetColumns::BindingStatus)
2229   Возвращает LOCTEXT("RCPresetBindingStatusColumnHeader", "REC")
2231 Иначе
2231   Если (ForColumn == RemoteControlPresetColumns::PropertyIdentifier)
2233     Возвращает LOCTEXT("RCPresetPropertyIdColumnHeader_Label", "Property ID")
2235   Иначе
2235     Если (ForColumn == RemoteControlPresetColumns::Status)
2237       Возвращает FText()
2239     Иначе
2241       Объявляет — IRemoteControlProtocolModule& RCProtocolModule = IRemoteControlProtocolModule::Get();
2243       Если (TSharedPtr<IRemoteControlProtocol> RCProtocol = RCProtocolModule.GetProtocolByName(ActiveProtocol))
2245         Если (const FProtocolColumnPtr& ProtocolColumn = RCProtocol->GetRegisteredColumn(ForColumn))
2247           Возвращает ProtocolColumn->DisplayText
2252 Возвращает FText::GetEmpty()
```

<a id="sym-897236"></a>

## SRCPanelExposedEntitiesList::GetColumnSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2255 · function

```
float SRCPanelExposedEntitiesList::GetColumnSize(const FName ForColumn) const
```

AST · строки 2255–2277

```
2257 Объявляет — float ColumnSize = ProtocolColumnConstants::ColumnSizeNormal;
2259 Если (ForColumn == RemoteControlPresetColumns::PropertyIdentifier)
2261   Записывает в ColumnSize значение ProtocolColumnConstants::ColumnSizeMini
2263 Иначе
2265   Объявляет — IRemoteControlProtocolModule& RCProtocolModule = IRemoteControlProtocolModule::Get();
2267   Если (TSharedPtr<IRemoteControlProtocol> RCProtocol = RCProtocolModule.GetProtocolByName(ActiveProtocol))
2269     Если (const FProtocolColumnPtr& ProtocolColumn = RCProtocol->GetRegisteredColumn(ForColumn))
2271       Записывает в ColumnSize значение ProtocolColumn->ColumnSize
2276 Возвращает ColumnSize
```

<a id="sym-897237"></a>

## SRCPanelExposedEntitiesList::InsertColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2279 · function

```
void SRCPanelExposedEntitiesList::InsertColumn(const FName & InColumnName)
```

AST · строки 2279–2292

```
2281 Если (FieldsListView.IsValid() && FieldsHeaderRow.IsValid())
2283   Объявляет — int32 InsertIndex = GetColumnIndex(InColumnName);
2285   Если (InsertIndex != INDEX_NONE)
2287     Объявляет — const SHeaderRow::FColumn::FArguments NewColumn = CreateColumn(InColumnName);
2289     Вызывает FieldsHeaderRow->InsertColumn(NewColumn, InsertIndex)
```

<a id="sym-897238"></a>

## SRCPanelExposedEntitiesList::RemoveColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2294 · function

```
void SRCPanelExposedEntitiesList::RemoveColumn(const FName & InColumnName)
```

AST · строки 2294–2300

```
2296 Если (FieldsListView.IsValid() && FieldsHeaderRow.IsValid())
2298   Вызывает FieldsHeaderRow->RemoveColumn(InColumnName)
```

<a id="sym-897239"></a>

## SRCPanelExposedEntitiesList::OnProtocolBindingAddedOrRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2302 · function

```
void SRCPanelExposedEntitiesList::OnProtocolBindingAddedOrRemoved(ERCProtocolBinding::Op BindingOperation)
```

AST · строки 2302–2310

```
2304 Записывает в ActiveListMode значение EEntitiesListMode::Default
2306 Если (bIsInProtocolsMode.Get())
2308   Вызывает RebuildListWithColumns(EEntitiesListMode::Protocols)
```

<a id="sym-897240"></a>

## SRCPanelExposedEntitiesList::OnWidgetRegistryRefreshed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2312 · function

```
void SRCPanelExposedEntitiesList::OnWidgetRegistryRefreshed(const TArray<UObject * > & Objects)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2312–2315

```
2314 Вызывает Refresh()
```

<a id="sym-897241"></a>

## SRCPanelExposedEntitiesList::ProcessRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2317 · function

```
void SRCPanelExposedEntitiesList::ProcessRefresh()
```

AST · строки 2317–2348

```
2319 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedEntitiesList::Refresh)
2321 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> SelectedItems;
2322 Вызывает FieldsListView->GetSelectedItems(SelectedItems)
2323 Вызывает GenerateListWidgets()
2325 Вызывает RefreshGroups()
2327 Если (URemoteControlPreset* const Preset = GetPreset())
2329   Объявляет — constexpr bool bForceMouseClick = true;
2331   Если (const FRemoteControlPresetGroup* SelectedGroup = Preset->Layout.GetGroup(CurrentlySelectedGroup))
2333     Вызывает GenerateListWidgets(*SelectedGroup)
2334     Вызывает SetSelection(FindGroupById(SelectedGroup->Id), bForceMouseClick)
2336   Иначе
2338     Объявляет — const FRemoteControlPresetGroup& DefaultGroup = Preset->Layout.GetDefaultGroup();
2339     Вызывает GenerateListWidgets(DefaultGroup)
2340     Вызывает SetSelection(FindGroupById(DefaultGroup.Id), bForceMouseClick)
2343   Перебор — for (TSharedPtr<SRCPanelTreeNode> SelectedItem : SelectedItems)
2345     Вызывает SetSelection(SelectedItem, bForceMouseClick)
```

<a id="sym-897242"></a>

## FGroupDragEvent::IsDraggedFromSameGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.cpp, строка 2350 · function

```
bool FGroupDragEvent::IsDraggedFromSameGroup() const
```

AST · строки 2350–2353

```
2352 Возвращает DragOriginGroup->GetId() == DragTargetGroup->GetId()
```

<a id="sym-897243"></a>

## FGroupDragEvent::FGroupDragEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 53 · function

```
FGroupDragEvent::FGroupDragEvent(TSharedPtr<SRCPanelGroup> InDragOriginGroup,TSharedPtr<SRCPanelGroup> InDragTargetGroup)
```

AST · строки 53–57

```
54 Инициализирует — : DragOriginGroup(MoveTemp(InDragOriginGroup)) , DragTargetGroup(MoveTemp(InDragTargetGroup))
56 Пустое тело функции.
```

<a id="sym-897244"></a>

## FGroupDragEvent::IsDraggedFromSameGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 59 · prototype

```
bool FGroupDragEvent::IsDraggedFromSameGroup() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897242)

<a id="sym-897245"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChange,const TSharedPtr<SRCPanelTreeNode> &)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChange,const TSharedPtr<SRCPanelTreeNode> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897246"></a>

## SRCPanelExposedEntitiesList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 72 · function

```
SRCPanelExposedEntitiesList::SLATE_BEGIN_ARGS(SRCPanelExposedEntitiesList)
```

AST · строки 72–75

```
73 Инициализирует — : _LiveMode(false) , _ProtocolsMode(false)
75 Пустое тело функции.
```

<a id="sym-897247"></a>

## SRCPanelExposedEntitiesList::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 76 · prototype

```
SRCPanelExposedEntitiesList::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-897248"></a>

## SRCPanelExposedEntitiesList::~SRCPanelExposedEntitiesList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 86 · prototype

```
SRCPanelExposedEntitiesList::~SRCPanelExposedEntitiesList()
```

[Разбор связанной реализации](symbols-0898.md#sym-897136)

<a id="sym-897249"></a>

## SRCPanelExposedEntitiesList::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 89 · prototype

```
void SRCPanelExposedEntitiesList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0898.md#sym-897137)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-897250"></a>

## SRCPanelExposedEntitiesList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 92 · function

```
URemoteControlPreset * SRCPanelExposedEntitiesList::GetPreset() const
```

Возвращает результат PresetWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает PresetWeak.Get()
```

<a id="sym-897251"></a>

## SRCPanelExposedEntitiesList::GetSelectedGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 98 · prototype

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedEntitiesList::GetSelectedGroup() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897138)

Комментарий исходника

```
Get the currently selected group.
```

<a id="sym-897252"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 101 · prototype

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedEntitiesList::GetSelectedEntity() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897139)

Комментарий исходника

```
Get the currently selected exposed entity.
```

<a id="sym-897253"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 104 · prototype

```
TArray<TSharedPtr<SRCPanelTreeNode>> SRCPanelExposedEntitiesList::GetSelectedEntities() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897140)

Комментарий исходника

```
Get the currently selected exposed entities.
```

<a id="sym-897254"></a>

## SRCPanelExposedEntitiesList::GetSelectedEntitiesNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 107 · prototype

```
int32 SRCPanelExposedEntitiesList::GetSelectedEntitiesNum() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897141)

Комментарий исходника

```
Get the currently selected exposed entities.
```

<a id="sym-897255"></a>

## SRCPanelExposedEntitiesList::IsEntitySelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 110 · prototype

```
bool SRCPanelExposedEntitiesList::IsEntitySelected(const TSharedPtr<SRCPanelTreeNode> & InNode) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897142)

Комментарий исходника

```
Return true if the given node is currently selected.
```

<a id="sym-897256"></a>

## SRCPanelExposedEntitiesList::SetSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 113 · prototype

```
void SRCPanelExposedEntitiesList::SetSelection(const TSharedPtr<SRCPanelTreeNode> & Node,const bool bForceMouseClick=false)
```

[Разбор связанной реализации](symbols-0898.md#sym-897143)

Комментарий исходника

```
Set the currently selected group or exposed entity.
```

<a id="sym-897257"></a>

## SRCPanelExposedEntitiesList::SetBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 116 · prototype

```
void SRCPanelExposedEntitiesList::SetBackendFilter(const FRCFilter & InBackendFilter)
```

[Разбор связанной реализации](symbols-0898.md#sym-897144)

Комментарий исходника

```
Notifies the entities list view that the filter-list filter has changed
```

<a id="sym-897258"></a>

## SRCPanelExposedEntitiesList::RebuildListWithColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 119 · prototype

```
void SRCPanelExposedEntitiesList::RebuildListWithColumns(EEntitiesListMode InListMode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897145)

Комментарий исходника

```
Recreate the list with dynamic columns.
```

<a id="sym-897259"></a>

## SRCPanelExposedEntitiesList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 122 · prototype

```
void SRCPanelExposedEntitiesList::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897164)

Комментарий исходника

```
Recreate everything in the panel.
```

<a id="sym-897260"></a>

## SRCPanelExposedEntitiesList::TryRefreshingSearch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 125 · prototype

```
void SRCPanelExposedEntitiesList::TryRefreshingSearch(const FText & InSearchText,bool bApplyFilter=true)
```

[Разбор связанной реализации](symbols-0898.md#sym-897165)

Комментарий исходника

```
Tries to refresh the list according to the provided search text.
```

<a id="sym-897261"></a>

## SRCPanelExposedEntitiesList::ResetSearch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 128 · function

```
void SRCPanelExposedEntitiesList::ResetSearch()
```

AST · строки 128–128

```
128 Записывает в *SearchedText значение FText::GetEmpty()
128 Вызывает RequestSearchOrFilter()
```

<a id="sym-897262"></a>

## SRCPanelExposedEntitiesList::OnSelectionChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 131 · function

```
FOnSelectionChange & SRCPanelExposedEntitiesList::OnSelectionChange()
```

Границы Ctags · строки 131–131

```
131 Возвращает OnSelectionChangeDelegate
```

<a id="sym-897263"></a>

## SRCPanelExposedEntitiesList::OnEntityListUpdated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 134 · function

```
FSimpleDelegate SRCPanelExposedEntitiesList::OnEntityListUpdated()
```

AST · строки 134–134

```
134 Возвращает OnEntityListUpdatedDelegate
```

<a id="sym-897264"></a>

## SRCPanelExposedEntitiesList::GetFilterPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 137 · function

```
TSharedPtr<SRCPanelFilter> SRCPanelExposedEntitiesList::GetFilterPtr() const
```

AST · строки 137–137

```
137 Возвращает FilterPtr
```

<a id="sym-897265"></a>

## SRCPanelExposedEntitiesList::UpdateSearch

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 140 · prototype

```
void SRCPanelExposedEntitiesList::UpdateSearch()
```

[Разбор связанной реализации](symbols-0898.md#sym-897148)

Комментарий исходника

```
Update the Search
```

<a id="sym-897266"></a>

## SRCPanelExposedEntitiesList::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 143 · prototype

```
void SRCPanelExposedEntitiesList::UpdateEntityUsage()
```

[Разбор связанной реализации](symbols-0898.md#sym-897160)

Комментарий исходника

```
Update the In Use flag on entities.
```

<a id="sym-897267"></a>

## SRCPanelExposedEntitiesList::HandleEntityListHeaderLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 147 · prototype

```
FText SRCPanelExposedEntitiesList::HandleEntityListHeaderLabel() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897149)

Комментарий исходника

```
Handles label to be shown in the entity list header.
```

<a id="sym-897268"></a>

## SRCPanelExposedEntitiesList::OnObjectPropertyChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 149 · prototype

```
void SRCPanelExposedEntitiesList::OnObjectPropertyChange(UObject * InObject,FPropertyChangedEvent & InChangeEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897161)

Комментарий исходника

```
Handles object property changes, used to update arrays correctly.
```

<a id="sym-897269"></a>

## SRCPanelExposedEntitiesList::OnActorLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 151 · prototype

```
void SRCPanelExposedEntitiesList::OnActorLabelChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897163)

Комментарий исходника

```
Called when the label of an actor has changed
```

<a id="sym-897270"></a>

## SRCPanelExposedEntitiesList::GenerateListWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 153 · prototype

```
void SRCPanelExposedEntitiesList::GenerateListWidgets()
```

[Разбор связанной реализации](symbols-0898.md#sym-897166)

Комментарий исходника

```
Create exposed entity widgets.
```

<a id="sym-897271"></a>

## SRCPanelExposedEntitiesList::GenerateListWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 155 · prototype

```
void SRCPanelExposedEntitiesList::GenerateListWidgets(const FRemoteControlPresetGroup & FromGroup)
```

[Разбор связанной реализации](symbols-0898.md#sym-897168)

Комментарий исходника

```
Create exposed entity widgets.
```

<a id="sym-897272"></a>

## SRCPanelExposedEntitiesList::RefreshGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 157 · prototype

```
void SRCPanelExposedEntitiesList::RefreshGroups()
```

[Разбор связанной реализации](symbols-0898.md#sym-897169)

Комментарий исходника

```
Generate the groups using the preset's layout data.
```

<a id="sym-897273"></a>

## SRCPanelExposedEntitiesList::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 159 · prototype

```
TSharedRef<ITableRow> SRCPanelExposedEntitiesList::OnGenerateRow(TSharedPtr<SRCPanelTreeNode> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0898.md#sym-897170)

Комментарий исходника

```
Generate row widgets for groups and exposed entities.
```

<a id="sym-897274"></a>

## SRCPanelExposedEntitiesList::OnGetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 161 · prototype

```
void SRCPanelExposedEntitiesList::OnGetNodeChildren(TSharedPtr<SRCPanelTreeNode> Node,TArray<TSharedPtr<SRCPanelTreeNode>> & OutNodes)
```

[Разбор связанной реализации](symbols-0898.md#sym-897175)

Комментарий исходника

```
Handle getting a node's children.
```

<a id="sym-897275"></a>

## SRCPanelExposedEntitiesList::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 163 · prototype

```
void SRCPanelExposedEntitiesList::OnSelectionChanged(TSharedPtr<SRCPanelTreeNode> Node,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0898.md#sym-897176)

Комментарий исходника

```
Handle selection changes.
```

<a id="sym-897276"></a>

## SRCPanelExposedEntitiesList::OnDropOnGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 165 · prototype

```
FReply SRCPanelExposedEntitiesList::OnDropOnGroup(const TSharedPtr<FDragDropOperation> & DragDropOperation,const TSharedPtr<SRCPanelTreeNode> & TargetEntity,const TSharedPtr<SRCPanelTreeNode> & DragTargetGroup)
```

[Разбор связанной реализации](symbols-0898.md#sym-897177)

Комментарий исходника

```
Handlers for drag/drop events.
```

<a id="sym-897277"></a>

## SRCPanelExposedEntitiesList::OnFilterChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 167 · prototype

```
void SRCPanelExposedEntitiesList::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0898.md#sym-897186)

Комментарий исходника

```
Handler for when a filter in the filter list has changed
```

<a id="sym-897278"></a>

## SRCPanelExposedEntitiesList::GetGroupId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 169 · prototype

```
FGuid SRCPanelExposedEntitiesList::GetGroupId(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897178)

Комментарий исходника

```
Get the id of the group that holds a particular widget.
```

<a id="sym-897279"></a>

## SRCPanelExposedEntitiesList::OnCreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 171 · prototype

```
FReply SRCPanelExposedEntitiesList::OnCreateGroup()
```

[Разбор связанной реализации](symbols-0898.md#sym-897179)

Комментарий исходника

```
Handles creating a new group.
```

<a id="sym-897280"></a>

## SRCPanelExposedEntitiesList::OnDeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 173 · prototype

```
void SRCPanelExposedEntitiesList::OnDeleteGroup(const FGuid & GroupId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897180)

Комментарий исходника

```
Handles group deletion.
```

<a id="sym-897281"></a>

## SRCPanelExposedEntitiesList::OnEntityRebind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 175 · prototype

```
void SRCPanelExposedEntitiesList::OnEntityRebind(const FGuid & InEntityGuid)
```

[Разбор связанной реализации](symbols-0898.md#sym-897181)

Комментарий исходника

```
Called when an Entity is rebound
```

<a id="sym-897282"></a>

## SRCPanelExposedEntitiesList::SelectActorsInlevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 177 · prototype

```
void SRCPanelExposedEntitiesList::SelectActorsInlevel(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0898.md#sym-897183)

Комментарий исходника

```
Select actors in the current level.
```

<a id="sym-897283"></a>

## SRCPanelExposedEntitiesList::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 179 · prototype

```
void SRCPanelExposedEntitiesList::RegisterEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897184)

Комментарий исходника

```
~ Register to engine/editor events in order to correctly update widgets.
```

<a id="sym-897284"></a>

## SRCPanelExposedEntitiesList::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 180 · prototype

```
void SRCPanelExposedEntitiesList::UnregisterEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897185)

<a id="sym-897285"></a>

## SRCPanelExposedEntitiesList::OnGetLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 183 · function

```
float SRCPanelExposedEntitiesList::OnGetLeftColumnWidth() const
```

AST · строки 183–183

```
183 Возвращает 1.0f - ColumnWidth
```

<a id="sym-897286"></a>

## SRCPanelExposedEntitiesList::OnGetRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 184 · function

```
float SRCPanelExposedEntitiesList::OnGetRightColumnWidth() const
```

AST · строки 184–184

```
184 Возвращает ColumnWidth
```

<a id="sym-897287"></a>

## SRCPanelExposedEntitiesList::OnSetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 185 · function

```
void SRCPanelExposedEntitiesList::OnSetColumnWidth(float InWidth)
```

Выполняет присваивание ColumnWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в ColumnWidth значение InWidth
```

<a id="sym-897288"></a>

## SRCPanelExposedEntitiesList::OnSearchTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 188 · prototype

```
void SRCPanelExposedEntitiesList::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0898.md#sym-897187)

Комментарий исходника

```
Exposed Entities filtering. (Filters the Exposed Entities view)
```

<a id="sym-897289"></a>

## SRCPanelExposedEntitiesList::OnSearchTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 189 · prototype

```
void SRCPanelExposedEntitiesList::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897188)

<a id="sym-897290"></a>

## SRCPanelExposedEntitiesList::PopulateSearchStrings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 190 · prototype

```
void SRCPanelExposedEntitiesList::PopulateSearchStrings(const SRCPanelTreeNode & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897189)

<a id="sym-897291"></a>

## SRCPanelExposedEntitiesList::FindGroupById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 193 · prototype

```
TSharedPtr<SRCPanelGroup> SRCPanelExposedEntitiesList::FindGroupById(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0898.md#sym-897190)

Комментарий исходника

```
Find a group using its id.
```

<a id="sym-897292"></a>

## SRCPanelExposedEntitiesList::OnContextMenuOpening

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 196 · prototype

```
TSharedPtr<SWidget> SRCPanelExposedEntitiesList::OnContextMenuOpening(SRCPanelTreeNode::ENodeType InType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897192)

Комментарий исходника

```
Handle context menu opening on a row.
```

<a id="sym-897293"></a>

## SRCPanelExposedEntitiesList::GetGroupMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 198 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntitiesList::GetGroupMenuContentWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897193)

<a id="sym-897294"></a>

## SRCPanelExposedEntitiesList::OnCreateFieldGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 204 · prototype

```
void SRCPanelExposedEntitiesList::OnCreateFieldGroup(ERCFieldGroupType InFieldGroupType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897199)

Комментарий исходника

```
Called when the group type changed, if the new group type is the same as the current one it will be set to none
@param InFieldGroupType New grouping type
```

<a id="sym-897295"></a>

## SRCPanelExposedEntitiesList::CreateFieldGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 207 · prototype

```
void SRCPanelExposedEntitiesList::CreateFieldGroup()
```

[Разбор связанной реализации](symbols-0898.md#sym-897200)

Комментарий исходника

```
Group fields based on the current group type (PropertyId/Owner)
```

<a id="sym-897296"></a>

## SRCPanelExposedEntitiesList::OnGroupOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 213 · prototype

```
void SRCPanelExposedEntitiesList::OnGroupOrderChanged(ERCFieldGroupOrder InGroupOrder)
```

[Разбор связанной реализации](symbols-0898.md#sym-897201)

Комментарий исходника

```
Called when the order type changed, if the new order type is the same as the current one it will be set to none
@param InGroupOrder New group order
```

<a id="sym-897297"></a>

## SRCPanelExposedEntitiesList::OrderGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 216 · prototype

```
void SRCPanelExposedEntitiesList::OrderGroups()
```

[Разбор связанной реализации](symbols-0898.md#sym-897202)

Комментарий исходника

```
Order the groups based on the current order assigned (Ascending/Descending)
```

<a id="sym-897298"></a>

## SRCPanelExposedEntitiesList::RefreshGroupsAndRestoreExpansions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 219 · prototype

```
void SRCPanelExposedEntitiesList::RefreshGroupsAndRestoreExpansions()
```

[Разбор связанной реализации](symbols-0898.md#sym-897205)

Комментарий исходника

```
Refresh the fields groups and restore the expansion
```

<a id="sym-897299"></a>

## SRCPanelExposedEntitiesList::CreateGroupsAndSort

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 222 · prototype

```
void SRCPanelExposedEntitiesList::CreateGroupsAndSort()
```

[Разбор связанной реализации](symbols-0898.md#sym-897206)

Комментарий исходника

```
Calls both the CreateFieldGroup and the OrderGroups
```

<a id="sym-897300"></a>

## SRCPanelExposedEntitiesList::RegisterPresetDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 225 · prototype

```
void SRCPanelExposedEntitiesList::RegisterPresetDelegates()
```

[Разбор связанной реализации](symbols-0898.md#sym-897207)

Комментарий исходника

```
~ Register and handle preset delegates.
```

<a id="sym-897301"></a>

## SRCPanelExposedEntitiesList::UnregisterPresetDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 226 · prototype

```
void SRCPanelExposedEntitiesList::UnregisterPresetDelegates()
```

[Разбор связанной реализации](symbols-0898.md#sym-897208)

<a id="sym-897302"></a>

## SRCPanelExposedEntitiesList::OnEntityAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 227 · prototype

```
void SRCPanelExposedEntitiesList::OnEntityAdded(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897209)

<a id="sym-897303"></a>

## SRCPanelExposedEntitiesList::OnEntityRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 228 · prototype

```
void SRCPanelExposedEntitiesList::OnEntityRemoved(const FGuid & InGroupId,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897211)

<a id="sym-897304"></a>

## SRCPanelExposedEntitiesList::OnGroupAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 229 · prototype

```
void SRCPanelExposedEntitiesList::OnGroupAdded(const FRemoteControlPresetGroup & Group)
```

[Разбор связанной реализации](symbols-0898.md#sym-897213)

<a id="sym-897305"></a>

## SRCPanelExposedEntitiesList::OnGroupDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 230 · prototype

```
void SRCPanelExposedEntitiesList::OnGroupDeleted(FRemoteControlPresetGroup DeletedGroup)
```

[Разбор связанной реализации](symbols-0898.md#sym-897214)

<a id="sym-897306"></a>

## SRCPanelExposedEntitiesList::OnGroupOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 231 · prototype

```
void SRCPanelExposedEntitiesList::OnGroupOrderChanged(const TArray<FGuid> & GroupIds)
```

[Разбор связанной реализации](symbols-0898.md#sym-897216)

<a id="sym-897307"></a>

## SRCPanelExposedEntitiesList::OnGroupRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 232 · prototype

```
void SRCPanelExposedEntitiesList::OnGroupRenamed(const FGuid & GroupId,FName NewName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897218)

<a id="sym-897308"></a>

## SRCPanelExposedEntitiesList::OnFieldAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 233 · prototype

```
void SRCPanelExposedEntitiesList::OnFieldAdded(const FGuid & GroupId,const FGuid & FieldId,int32 FieldPosition)
```

[Разбор связанной реализации](symbols-0898.md#sym-897219)

<a id="sym-897309"></a>

## SRCPanelExposedEntitiesList::OnFieldDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 234 · prototype

```
void SRCPanelExposedEntitiesList::OnFieldDeleted(const FGuid & GroupId,const FGuid & FieldId,int32 FieldPosition)
```

[Разбор связанной реализации](symbols-0898.md#sym-897220)

<a id="sym-897310"></a>

## SRCPanelExposedEntitiesList::OnFieldOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 235 · prototype

```
void SRCPanelExposedEntitiesList::OnFieldOrderChanged(const FGuid & GroupId,const TArray<FGuid> & Fields)
```

[Разбор связанной реализации](symbols-0898.md#sym-897221)

<a id="sym-897311"></a>

## SRCPanelExposedEntitiesList::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 236 · prototype

```
void SRCPanelExposedEntitiesList::OnEntitiesUpdated(URemoteControlPreset *,const TSet<FGuid> & UpdatedEntities)
```

[Разбор связанной реализации](symbols-0898.md#sym-897225)

<a id="sym-897312"></a>

## SRCPanelExposedEntitiesList::ApplyFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 239 · prototype

```
void SRCPanelExposedEntitiesList::ApplyFilters()
```

[Разбор связанной реализации](symbols-0898.md#sym-897227)

Комментарий исходника

```
Requests that the entities view refreshes all it's items.
```

<a id="sym-897313"></a>

## SRCPanelExposedEntitiesList::RequestSearchOrFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 242 · prototype

```
void SRCPanelExposedEntitiesList::RequestSearchOrFilter()
```

[Разбор связанной реализации](symbols-0898.md#sym-897229)

Комментарий исходника

```
Notifies us that we need to do a search or filter in the next tick.
```

<a id="sym-897314"></a>

## SRCPanelExposedEntitiesList::RequestDeleteAllEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 245 · prototype

```
FReply SRCPanelExposedEntitiesList::RequestDeleteAllEntities()
```

[Разбор связанной реализации](symbols-0898.md#sym-897230)

Комментарий исходника

```
Delete all operation for entities list.
```

<a id="sym-897315"></a>

## SRCPanelExposedEntitiesList::RequestDeleteAllGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 247 · prototype

```
FReply SRCPanelExposedEntitiesList::RequestDeleteAllGroups()
```

[Разбор связанной реализации](symbols-0898.md#sym-897231)

Комментарий исходника

```
Delete all operation for groups list.
```

<a id="sym-897316"></a>

## SRCPanelExposedEntitiesList::CreateColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 249 · prototype

```
SHeaderRow::FColumn::FArguments SRCPanelExposedEntitiesList::CreateColumn(const FName ForColumnName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897232)

<a id="sym-897317"></a>

## SRCPanelExposedEntitiesList::GetColumnIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 250 · prototype

```
int32 SRCPanelExposedEntitiesList::GetColumnIndex(const FName & ForColumn) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897233)

<a id="sym-897318"></a>

## SRCPanelExposedEntitiesList::GetColumnIndex_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 251 · prototype

```
int32 SRCPanelExposedEntitiesList::GetColumnIndex_Internal(const FName & ForColumn,const FName & ExistingColumnName,ERCColumn::Position InPosition) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897234)

<a id="sym-897319"></a>

## SRCPanelExposedEntitiesList::GetColumnLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 252 · prototype

```
FText SRCPanelExposedEntitiesList::GetColumnLabel(const FName & ForColumn) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897235)

<a id="sym-897320"></a>

## SRCPanelExposedEntitiesList::GetColumnSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 253 · prototype

```
float SRCPanelExposedEntitiesList::GetColumnSize(const FName ForColumn) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897236)

<a id="sym-897321"></a>

## SRCPanelExposedEntitiesList::InsertColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 254 · prototype

```
void SRCPanelExposedEntitiesList::InsertColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897237)

<a id="sym-897322"></a>

## SRCPanelExposedEntitiesList::RemoveColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 255 · prototype

```
void SRCPanelExposedEntitiesList::RemoveColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897238)

<a id="sym-897323"></a>

## SRCPanelExposedEntitiesList::OnProtocolBindingAddedOrRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 257 · prototype

```
void SRCPanelExposedEntitiesList::OnProtocolBindingAddedOrRemoved(ERCProtocolBinding::Op BindingOperation)
```

[Разбор связанной реализации](symbols-0898.md#sym-897239)

<a id="sym-897324"></a>

## SRCPanelExposedEntitiesList::OnWidgetRegistryRefreshed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 260 · prototype

```
void SRCPanelExposedEntitiesList::OnWidgetRegistryRefreshed(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0898.md#sym-897240)

Комментарий исходника

```
Called when the widget registry is refreshed by an underlying property generator.
```

<a id="sym-897325"></a>

## SRCPanelExposedEntitiesList::ProcessRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 262 · prototype

```
void SRCPanelExposedEntitiesList::ProcessRefresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897241)

<a id="sym-897326"></a>

## SRCPanelExposedEntitiesList::ExposedEntitiesNodesRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 267 · prototype

```
void SRCPanelExposedEntitiesList::ExposedEntitiesNodesRefresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897150)

Комментарий исходника

```
If necessary, will perform a refresh of the exposed entities nodes widgets.
```

<a id="sym-897327"></a>

## SRCPanelExposedEntitiesList::OnPropertyIdRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 270 · prototype

```
void SRCPanelExposedEntitiesList::OnPropertyIdRenamed(const FName InNewId,TSharedPtr<SRCPanelTreeNode> InNode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897151)

Комментарий исходника

```
Executed when a property Id is changed, will set all selected node(s) property id to the new one
```

<a id="sym-897328"></a>

## SRCPanelExposedEntitiesList::OnLabelModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 273 · prototype

```
void SRCPanelExposedEntitiesList::OnLabelModified(const FName InOldName,const FName InNewName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897152)

Комментарий исходника

```
Executed when a property Name is changed, will set all selected node(s) property Name to the new one
```

<a id="sym-897329"></a>

## SRCPanelExposedEntitiesList::OnNodeDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 276 · prototype

```
FReply SRCPanelExposedEntitiesList::OnNodeDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TSharedPtr<SRCPanelTreeNode> InNode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897153)

Комментарий исходника

```
Executed when a drag is detected, will create the Drag and Drop widget of the node(s)
```

<a id="sym-897330"></a>

## SRCPanelExposedEntitiesList::StoreListSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 279 · prototype

```
void SRCPanelExposedEntitiesList::StoreListSettings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897156)

Комментарий исходника

```
Stores the list settings
```

<a id="sym-897331"></a>

## SRCPanelExposedEntitiesList::RecallListSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 282 · prototype

```
void SRCPanelExposedEntitiesList::RecallListSettings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897157)

Комментарий исходника

```
Recalls the list settings
```

<a id="sym-897332"></a>

## SRCPanelExposedEntitiesList::SelectSource_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 285 · prototype

```
void SRCPanelExposedEntitiesList::SelectSource_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897158)

Комментарий исходника

```
Selects the source of the currently selected entity.
```

<a id="sym-897333"></a>

## SRCPanelExposedEntitiesList::UpdateEntityUsage_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntitiesList.h, строка 287 · prototype

```
void SRCPanelExposedEntitiesList::UpdateEntityUsage_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897159)

<a id="sym-897334"></a>

## RebindingUtils::GetLevelSubObjectsOfClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 48 · function

```
TMap<AActor *,TArray<UObject * >> RebindingUtils::GetLevelSubObjectsOfClass(UClass * TargetClass,UWorld * PresetWorld)
```

AST · строки 48–70

```
50 Объявляет — TMap<AActor*, TArray<UObject*>> ObjectMap;
52 Цикл — for (TActorIterator<AActor> It(PresetWorld, AActor::StaticClass(), EActorIteratorFlags::SkipPendingKill); It; ++It)
54   Если (UE::RemoteControlBinding::IsValidActorForRebinding(*It, PresetWorld))
56     Объявляет — TArray<UObject*> SubObjects;
57     Вызывает GetObjectsWithOuter(*It, SubObjects)
59     Перебор — for (UObject* SubObject : SubObjects)
61       Если (SubObject->IsA(TargetClass) && UE::RemoteControlBinding::IsValidSubObjectForRebinding(SubObject, PresetWorld))
63         Вызывает ObjectMap.FindOrAdd(*It).Add(SubObject)
69 Возвращает ObjectMap
```

<a id="sym-897335"></a>

## SRCPanelExposedEntity::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 75 · function

```
TSharedPtr<FRemoteControlEntity> SRCPanelExposedEntity::GetEntity() const
```

AST · строки 75–82

```
77 Если (Preset.IsValid())
79   Возвращает Preset->GetExposedEntity(EntityId).Pin()
81 Возвращает nullptr
```

<a id="sym-897336"></a>

## SRCPanelExposedEntity::GetContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 84 · function

```
TSharedPtr<SWidget> SRCPanelExposedEntity::GetContextMenu()
```

AST · строки 84–137

```
86 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection*/true, CommandList);
88 Вызывает MenuBuilder.BeginSection("Common")
90 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().RenameEntity, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Rename")))
91 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().ChangePropId, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Edit")))
92 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().DeleteEntity, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Delete")))
93 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().SelectSource, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.SelectInViewport")))
95 Вызывает MenuBuilder.EndSection()
97 Вызывает MenuBuilder.AddSeparator()
99 Объявляет — constexpr bool bNoIndent = true;
100 Вызывает MenuBuilder.AddWidget(CreateUseContextCheckbox(), LOCTEXT("UseContextLabel", "Use Context"), bNoIndent)
102 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EntityRebindSubmenuLabel", "Rebind"), LOCTEXT("EntityRebindSubmenuToolTip", "Pick an object to rebind this exposed entity."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { constexpr bool bNoIndent = true; SubMenuBuilder.AddWidget(CreateRebindMenuContent(), FText::GetEmpty(), bNoIndent); }))
111 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EntityRebindComponentSubmenuLabel", "Rebind Component"), LOCTEXT("EntityRebindComponentSubmenuToolTip", "Pick a component to rebind this exposed entity."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { CreateRebindComponentMenuContent(SubMenuBuilder); }))
119 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EntityRebindSubObjectSubmenuLabel", "Rebind SubObject"), LOCTEXT("EntityRebindSubObjectSubmenuToolTip", "Pick a subobject to rebind this exposed entity."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { CreateRebindSubObjectMenuContent(SubMenuBuilder); }))
127 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EntityRebindAllUnderActorSubmenuLabel", "Rebind all properties for this actor"), LOCTEXT("EntityRebindAllUnderActorSubmenuToolTip", "Pick an actor to rebind."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { constexpr bool bNoIndent = true; SubMenuBuilder.AddWidget(CreateRebindAllPropertiesForActorMenuContent(), FText::GetEmpty(), bNoIndent); }))
136 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-897337"></a>

## SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 106 · function

```
SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [this]
107 Объявляет — constexpr bool bNoIndent = true;
108 Вызывает SubMenuBuilder.AddWidget(CreateRebindMenuContent(), FText::GetEmpty(), bNoIndent)
```

<a id="sym-897338"></a>

## SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 115 · function

```
SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает CreateRebindComponentMenuContent(SubMenuBuilder)
```

<a id="sym-897339"></a>

## SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 123 · function

```
SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0302(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Вызывает CreateRebindSubObjectMenuContent(SubMenuBuilder)
```

<a id="sym-897340"></a>

## SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 131 · function

```
SRCPanelExposedEntity::GetContextMenu::__anon501c0b3e0402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [this]
132 Объявляет — constexpr bool bNoIndent = true;
133 Вызывает SubMenuBuilder.AddWidget(CreateRebindAllPropertiesForActorMenuContent(), FText::GetEmpty(), bNoIndent)
```

<a id="sym-897341"></a>

## SRCPanelExposedEntity::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 139 · function

```
void SRCPanelExposedEntity::EnterRenameMode()
```

AST · строки 139–145

```
141 Если (NameTextBox.IsValid())
143   Вызывает NameTextBox->EnterEditingMode()
```

<a id="sym-897342"></a>

## SRCPanelExposedEntity::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 147 · function

```
FName SRCPanelExposedEntity::GetPropertyId()
```

AST · строки 147–150

```
149 Возвращает PropertyIdLabel
```

<a id="sym-897343"></a>

## SRCPanelExposedEntity::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 152 · function

```
void SRCPanelExposedEntity::Refresh()
```

AST · строки 152–163

```
154 Если (EntityId.IsValid() && Preset.IsValid())
156   Объявляет — FInitParams InitParams;
157   Записывает в InitParams.Preset значение Preset.Get()
158   Записывает в InitParams.EntityId значение EntityId
159   Записывает в InitParams.bLiveMode значение bLiveMode
160   Записывает в InitParams.CommandList значение CommandList
161   Вызывает Initialize(InitParams)
```

<a id="sym-897344"></a>

## SRCPanelExposedEntity::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 165 · function

```
void SRCPanelExposedEntity::Initialize(const FInitParams & InParams)
```

AST · строки 165–223

```
167 Записывает в EntityId значение InParams.EntityId
168 Записывает в Preset значение InParams.Preset
169 Записывает в bLiveMode значение InParams.bLiveMode
170 Записывает в CommandList значение InParams.CommandList
172 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
174 Если (ensure(InParams.Preset))
176   Если (const TSharedPtr<FRemoteControlEntity> RCEntity = InParams.Preset->GetExposedEntity(InParams.EntityId).Pin())
178     Объявляет — const FString BindingPath = RCEntity->GetLastBindingPath().ToString();
179     Записывает в CachedLabel значение RCEntity->GetLabel()
180     Записывает в CachedBindingPath значение *BindingPath
182     Если (RCEntity->GetStruct() == FRemoteControlProperty::StaticStruct())
184       Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(RCEntity);
185       Записывает в CachedFieldPath значение RCProperty->FieldPathInfo.ToString()
188     Записывает в CachedOwnerPathName значение NAME_None
191     Если (UObject* Owner = UE::RCUIHelpers::GetEntityOwner(RCEntity))
193       Записывает в bValidBinding значение true
194       Записывает в CachedOwnerPathName значение *Owner->GetPathName()
195       Записывает в CachedOwnerDisplayName значение FText::FromString(UKismetSystemLibrary::GetDisplayName(Owner))
197     Иначе
200       Записывает в bValidBinding значение false
202       Объявляет — static const FString PersistentLevelString = TEXT(":PersistentLevel.");
203       Объявляет — int32 PersistentLevelIndex = BindingPath.Find(PersistentLevelString);
204       Если (PersistentLevelIndex != INDEX_NONE)
206         Записывает в CachedOwnerPathName значение *BindingPath.RightChop(PersistentLevelIndex + PersistentLevelString.Len())
207         Записывает в CachedOwnerDisplayName значение FText::FromName(CachedOwnerPathName)
211     Объявляет — const int32 OwnerNameIndex = BindingPath.Find(CachedOwnerPathName.ToString() + TEXT("."));
212     Если (OwnerNameIndex != INDEX_NONE)
214       Записывает в CachedSubobjectPath значение *BindingPath.RightChop(OwnerNameIndex + CachedOwnerPathName.GetStringLength() + 1)
217     Если (CachedOwnerPathName.IsNone())
219       Записывает в CachedOwnerPathName значение *LOCTEXT("InvalidOwner", "Invalid Owner").ToString()
```

<a id="sym-897345"></a>

## SRCPanelExposedEntity::CreateRebindComponentMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 225 · function

```
void SRCPanelExposedEntity::CreateRebindComponentMenuContent(FMenuBuilder & SubMenuBuilder)
```

AST · строки 225–261

```
227 Объявляет — TInlineComponentArray<UActorComponent*> ComponentArray;
229 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
231   Объявляет — TArray<UObject*> BoundObjects = Entity->GetBoundObjects();
232   Если (BoundObjects.Num() && BoundObjects[0])
234     Если (BoundObjects[0]->IsA<UActorComponent>())
236       Если (AActor* OwnerActor = BoundObjects[0]->GetTypedOuter<AActor>())
238         Вызывает OwnerActor->GetComponents(Entity->GetSupportedBindingClass(), ComponentArray)
243   Перебор — for (UActorComponent* Component : ComponentArray)
245     Вызывает SubMenuBuilder.AddMenuEntry( FText::FromString(Component->GetName()), FText::GetEmpty(), FSlateIconFinder::FindIconForClass(Component->GetClass(), TEXT("SCS.Component")), FUIAction( FExecuteAction::CreateLambda([Entity, Component] { if (Entity) { Entity->BindObject(Component); } }), FCanExecuteAction()) )
```

<a id="sym-897346"></a>

## SRCPanelExposedEntity::CreateRebindComponentMenuContent::__anon501c0b3e0502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 251 · function

```
SRCPanelExposedEntity::CreateRebindComponentMenuContent::__anon501c0b3e0502
```

Лямбда AST · строки 251–256

```
250 Захват лямбды — [Entity, Component]
252 Если (Entity)
254   Вызывает Entity->BindObject(Component)
```

<a id="sym-897347"></a>

## SRCPanelExposedEntity::CreateRebindSubObjectMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 263 · function

```
void SRCPanelExposedEntity::CreateRebindSubObjectMenuContent(FMenuBuilder & SubMenuBuilder)
```

AST · строки 263–309

```
265 Объявляет — TInlineComponentArray<UActorComponent*> ComponentArray;
267 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
269   Объявляет — constexpr bool bAllowPie = false;
270   Объявляет — TMap<AActor*, TArray<UObject*>> GroupedObjects = RebindingUtils::GetLevelSubObjectsOfClass(Entity->GetSupportedBindingClass(), Preset->GetWorld(bAllowPie));
271   Перебор — for (const TPair<AActor*, TArray<UObject*>>& ActorsAndSubobjects : GroupedObjects)
273     Вызывает SubMenuBuilder.BeginSection(NAME_None, FText::FromString(ActorsAndSubobjects.Key->GetActorLabel()))
274     Перебор — for (UObject* SubObject : ActorsAndSubobjects.Value)
276       Объявляет — FString EntryLabel = SubObject->GetName();
277       Объявляет — const FString ToolTip = SubObject->GetPathName();
280       Объявляет — static const FName NDisplayViewportClassName = "DisplayClusterConfigurationViewport";
281       Если (SubObject->GetClass()->GetFName() == NDisplayViewportClassName)
283         Объявляет — static const FTopLevelAssetPath DisplayClusterConfigurationPath = FTopLevelAssetPath(TEXT("/Script/DisplayClusterConfiguration"), TEXT("DisplayClusterConfigurationClusterNode"));
284         Если (UClass* ClusterNodeClass = FindObject<UClass>(DisplayClusterConfigurationPath); UObject * ClusterNodeOuter = SubObject->GetTypedOuter(ClusterNodeClass))
287           Записывает в EntryLabel значение SubObject->GetPathName(ClusterNodeOuter->GetOuter())
291       Вызывает SubMenuBuilder.AddMenuEntry( FText::FromString(EntryLabel), FText::FromString(ToolTip), FSlateIconFinder::FindIconForClass(SubObject->GetClass(), TEXT("SCS.Component")), FUIAction( FExecuteAction::CreateLambda([Entity, SubObject] { if (Entity) { Entity->BindObject(SubObject); } }), FCanExecuteAction()) )
306     Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-897348"></a>

## SRCPanelExposedEntity::CreateRebindSubObjectMenuContent::__anon501c0b3e0602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 297 · function

```
SRCPanelExposedEntity::CreateRebindSubObjectMenuContent::__anon501c0b3e0602
```

Лямбда AST · строки 297–302

```
296 Захват лямбды — [Entity, SubObject]
298 Если (Entity)
300   Вызывает Entity->BindObject(SubObject)
```

<a id="sym-897349"></a>

## SRCPanelExposedEntity::CreateRebindAllPropertiesForActorMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 311 · function

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateRebindAllPropertiesForActorMenuContent()
```

AST · строки 311–331

```
313 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
314 Объявляет — FSceneOutlinerInitializationOptions Options;
315 Записывает в Options.bFocusSearchBoxWhenOpened значение true
316 Записывает в Options.Filters значение MakeShared<FSceneOutlinerFilters>()
318 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
320   Вызывает Options.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateSP(this, &SRCPanelExposedEntity::IsActorSelectable))
323 Объявляет — constexpr bool bAllowPIE = false;
325 Возвращает SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker(Options, FOnActorPicked::CreateSP(this, &SRCPanelExposedEntity::OnActorSelectedForRebindAllProperties), URemoteControlPreset::GetWorld(Preset.Get(), bAllowPIE)) ]
```

<a id="sym-897350"></a>

## SRCPanelExposedEntity::CreateInvalidWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 333 · function

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateInvalidWidget(const FText & InErrorText)
```

AST · строки 333–371

```
335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedEntity::CreateInvalidWidget)
337 Объявляет — TSharedRef<SPopupErrorText> ErrorText = SNew(SPopupErrorText) .Visibility(InErrorText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible);
340 Вызывает ErrorText->SetError(InErrorText)
342 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(20.0) [ ErrorText ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("RebindLabel", "Rebind")) ] .OnGetMenuContent_Lambda([this]() { return SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ CreateRebindMenuContent() ]; }) ]
```

<a id="sym-897351"></a>

## SRCPanelExposedEntity::CreateInvalidWidget::__anon501c0b3e0702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 362 · function

```
SRCPanelExposedEntity::CreateInvalidWidget::__anon501c0b3e0702()
```

Лямбда AST · строки 362–369

```
361 Захват лямбды — [this]
363 Возвращает SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ CreateRebindMenuContent() ]
```

<a id="sym-897352"></a>

## SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 373 · function

```
EVisibility SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode(EVisibility NonEditModeVisibility) const
```

AST · строки 373–376

```
375 Возвращает !bLiveMode.Get() ? EVisibility::Visible : NonEditModeVisibility
```

<a id="sym-897353"></a>

## SRCPanelExposedEntity::CreateRebindMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 378 · function

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateRebindMenuContent()
```

AST · строки 378–395

```
380 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedEntity::CreateRebindMenuContent)
382 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
383 Объявляет — FSceneOutlinerInitializationOptions Options;
384 Записывает в Options.Filters значение MakeShared<FSceneOutlinerFilters>()
385 Вызывает Options.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateSP(this, &SRCPanelExposedEntity::IsActorSelectable))
386 Объявляет — constexpr bool bAllowPIE = false;
387 Объявляет — UWorld* PresetWorld = URemoteControlPreset::GetWorld(Preset.Get(), bAllowPIE);
389 Возвращает SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker(Options, FOnActorPicked::CreateSP(this, &SRCPanelExposedEntity::OnActorSelected), PresetWorld) ]
```

<a id="sym-897354"></a>

## SRCPanelExposedEntity::OnVerifyItemLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 397 · function

```
bool SRCPanelExposedEntity::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 397–410

```
399 Если (URemoteControlPreset* RCPreset = Preset.Get())
401   Если (InLabel.ToString() != CachedLabel.ToString() && RCPreset->GetExposedEntityId(*InLabel.ToString()).IsValid())
403     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyExists", "This name already exists.")
404     Вызывает IRemoteControlModule::BroadcastError(OutErrorMessage.ToString())
405     Возвращает false
409 Возвращает true
```

<a id="sym-897355"></a>

## SRCPanelExposedEntity::OnLabelCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 412 · function

```
void SRCPanelExposedEntity::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 412–422

```
414 Если (URemoteControlPreset* RCPreset = Preset.Get())
416   Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyEntityLabel", "Modify exposed entity's label."));
417   Вызывает RCPreset->Modify()
418   Объявляет — FName OldName = CachedLabel;
419   Записывает в CachedLabel значение RCPreset->RenameExposedEntity(EntityId, *InLabel.ToString())
420   Вызывает OnLabelModified().ExecuteIfBound(OldName, CachedLabel)
```

<a id="sym-897356"></a>

## SRCPanelExposedEntity::OnActorSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 424 · function

```
void SRCPanelExposedEntity::OnActorSelected(AActor * InActor) const
```

AST · строки 424–432

```
426 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
428   Вызывает Entity->BindObject(InActor)
431 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-897357"></a>

## SRCPanelExposedEntity::GetBorderImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 434 · function

```
const FSlateBrush * SRCPanelExposedEntity::GetBorderImage() const
```

AST · строки 434–437

```
436 Возвращает FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.ExposedFieldBorder")
```

<a id="sym-897358"></a>

## SRCPanelExposedEntity::IsActorSelectable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 439 · function

```
bool SRCPanelExposedEntity::IsActorSelectable(const AActor * Actor) const
```

AST · строки 439–469

```
441 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
443   Если (Entity->GetBindings().Num() && Entity->GetBindings()[0].IsValid())
446     Если (UObject* Component = Entity->GetBindings()[0]->Resolve())
448       Если (Component == Actor || Component->GetTypedOuter<AActor>() == Actor)
450         Возвращает false
454     Если (ShouldUseRebindingContext())
456       Если (URemoteControlLevelDependantBinding* Binding = Cast<URemoteControlLevelDependantBinding>(Entity->GetBindings()[0].Get()))
458         Если (UClass* SupportedClass = Binding->GetSupportedOwnerClass())
460           Возвращает Actor->GetClass()->IsChildOf(SupportedClass)
465     Возвращает Entity->CanBindObject(Actor)
468 Возвращает false
```

<a id="sym-897359"></a>

## SRCPanelExposedEntity::CreateEntityWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 471 · function

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateEntityWidget(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget,const FText & OptionalWarningMessage,TSharedRef<SWidget> EditConditionWidget)
```

AST · строки 471–481

```
473 Объявляет — const FMakeNodeWidgetArgs Args = CreateEntityWidgetInternal(ValueWidget, ResetWidget, OptionalWarningMessage, EditConditionWidget);
475 Объявляет — TSharedRef<SBorder> Widget = SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SRCPanelExposedEntity::GetBorderImage);
479 Вызывает Widget->SetContent(MakeNodeWidget(Args))
480 Возвращает Widget
```

<a id="sym-897360"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 483 · function

```
SRCPanelTreeNode::FMakeNodeWidgetArgs SRCPanelExposedEntity::CreateEntityWidgetInternal(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget,const FText & OptionalWarningMessage,TSharedRef<SWidget> EditConditionWidget)
```

AST · строки 483–561

```
485 Объявляет — FMakeNodeWidgetArgs Args;
487 Объявляет — const FSlateBrush* TrashBrush = FAppStyle::Get().GetBrush("Icons.Delete");
489 Записывает в Args.OwnerNameWidget значение SNew(SBox) .Visibility(this, &SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode, EVisibility::Collapsed) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0, 0.0, 4.0, 0.0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Visibility_Lambda([this]() { return bValidBinding ? EVisibility::Collapsed : EVisibility::Visible; }) .Image(TrashBrush) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity_Lambda([this]() { return bValidBinding ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground(); }) .Text(CachedOwnerDisplayName) .ToolTipText(FText::FromString(CachedBindingPath.ToString() + SelectInOutliner.ToString())) ] ]
512 Записывает в Args.SubObjectPathWidget значение SNew(SBox) .Visibility(this, &SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode, EVisibility::Collapsed) [ SNew(STextBlock) .ColorAndOpacity_Lambda([this]() { return bValidBinding ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground(); }) .Text(CachedSubobjectPath.IsNone() ? FText::GetEmpty() : FText::FromName(CachedSubobjectPath)) .ToolTipText(FText::Format(LOCTEXT("SubobjectPathToolTip", "The path from the owner actor to the uobject holding the exposed property.{0}"), SelectInOutliner)) ]
521 Записывает в Args.NameWidget значение SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 2.0f, 0.f) .AutoWidth() [ SNew(STextBlock) .Visibility(!OptionalWarningMessage.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .TextStyle(FRemoteControlPanelStyle::Get(), "RemoteControlPanel.Button.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .ToolTipText(OptionalWarningMessage) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] + SHorizontalBox::Slot() .AutoWidth() [ EditConditionWidget ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 2.0f, 0.f) .AutoWidth() [ SAssignNew(NameTextBox, SInlineEditableTextBlock) .Text_Lambda([this] () { return FText::FromName(CachedLabel); }) .ToolTipText(FText::FromString(CachedFieldPath + SelectInOutliner.ToString())) .OnTextCommitted(this, &SRCPanelExposedEntity::OnLabelCommitted) .OnVerifyTextChanged(this, &SRCPanelExposedEntity::OnVerifyItemLabelChanged) .IsReadOnly_Lambda([this]() { return bLiveMode.Get(); }) .HighlightText_Lambda([this]() { return HighlightText.Get().ToString().Len() > 3 ? HighlightText.Get() : FText::GetEmpty(); }) ]
554 Записывает в Args.PropertyIdWidget значение SNullWidget::NullWidget
556 Записывает в Args.ValueWidget значение ValueWidget
558 Записывает в Args.ResetButton значение ResetWidget
560 Возвращает Args
```

<a id="sym-897361"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 499 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0802()
```

Лямбда AST · строки 499–499

```
499 Захват лямбды — [this]
499 Возвращает bValidBinding ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-897362"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 506 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0902()
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [this]
506 Возвращает bValidBinding ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-897363"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 516 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0a02()
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [this]
516 Возвращает bValidBinding ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-897364"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 546 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0b02()
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [this]
546 Возвращает FText::FromName(CachedLabel)
```

<a id="sym-897365"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 550 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0c02()
```

Лямбда AST · строки 550–550

```
550 Захват лямбды — [this]
550 Возвращает bLiveMode.Get()
```

<a id="sym-897366"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 551 · function

```
SRCPanelExposedEntity::CreateEntityWidgetInternal::__anon501c0b3e0d02()
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [this]
551 Возвращает HighlightText.Get().ToString().Len() > 3 ? HighlightText.Get() : FText::GetEmpty()
```

<a id="sym-897367"></a>

## SRCPanelExposedEntity::OnActorSelectedForRebindAllProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 563 · function

```
void SRCPanelExposedEntity::OnActorSelectedForRebindAllProperties(AActor * InActor) const
```

AST · строки 563–574

```
565 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity())
567   Объявляет — const bool bShouldUseRebindingContext = ShouldUseRebindingContext();
569   Вызывает Preset->RebindAllEntitiesUnderSameActor(Entity->GetId(), InActor, bShouldUseRebindingContext)
570   Вызывает SelectActor(InActor)
573 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-897368"></a>

## SRCPanelExposedEntity::HandleUnexposeEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 576 · function

```
void SRCPanelExposedEntity::HandleUnexposeEntity()
```

AST · строки 576–584

```
578 Если (URemoteControlPreset* RCPreset = Preset.Get())
580   Объявляет — FScopedTransaction Transaction(LOCTEXT("UnexposeFunction", "Unexpose remote control entity"));
581   Вызывает RCPreset->Modify()
582   Вызывает RCPreset->Unexpose(EntityId)
```

<a id="sym-897369"></a>

## SRCPanelExposedEntity::SelectActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 586 · function

```
void SRCPanelExposedEntity::SelectActor(AActor * InActor) const
```

AST · строки 586–610

```
588 Если (GEditor)
591   Объявляет — USelection* Selection = GEditor->GetSelectedComponents();
593   Объявляет — const bool bComponentSelected = Selection->Num() == 1 && Selection->GetSelectedObject(0) != nullptr && Selection->GetSelectedObject(0)->GetTypedOuter<AActor>() == InActor;
597   Если (!bComponentSelected)
599     Объявляет — constexpr bool bNoteSelectionChange = false;
600     Объявляет — constexpr bool bDeselectBSPSurfs = true;
601     Объявляет — constexpr bool WarnAboutManyActors = false;
602     Вызывает GEditor->SelectNone(bNoteSelectionChange, bDeselectBSPSurfs, WarnAboutManyActors)
604     Объявляет — constexpr bool bInSelected = true;
605     Объявляет — constexpr bool bNotify = true;
606     Объявляет — constexpr bool bSelectEvenIfHidden = true;
607     Вызывает GEditor->SelectActor(InActor, bInSelected, bNotify, bSelectEvenIfHidden)
```

<a id="sym-897370"></a>

## SRCPanelExposedEntity::CreateUseContextCheckbox

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 612 · function

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateUseContextCheckbox()
```

AST · строки 612–622

```
614 Возвращает SNew(SCheckBox) .ToolTipText(LOCTEXT("UseRebindingContextTooltip", "Unchecking this will allow you to rebind this property to any object regardless of the underlying supported class.")) // Bind the button's "on checked" event to our object's method for this .OnCheckStateChanged(this, &SRCPanelExposedEntity::OnUseContextChanged) // Bind the check box's "checked" state to our user interface action .IsChecked(this, &SRCPanelExposedEntity::IsUseContextEnabled)
```

<a id="sym-897371"></a>

## SRCPanelExposedEntity::OnUseContextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 624 · function

```
void SRCPanelExposedEntity::OnUseContextChanged(ECheckBoxState State)
```

AST · строки 624–637

```
626 Если (URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>())
628   Если (State == ECheckBoxState::Unchecked)
630     Записывает в Settings->bUseRebindingContext значение false
632   Иначе
632     Если (State == ECheckBoxState::Checked)
634       Записывает в Settings->bUseRebindingContext значение true
```

<a id="sym-897372"></a>

## SRCPanelExposedEntity::IsUseContextEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 639 · function

```
ECheckBoxState SRCPanelExposedEntity::IsUseContextEnabled() const
```

AST · строки 639–642

```
641 Возвращает ShouldUseRebindingContext() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-897373"></a>

## SRCPanelExposedEntity::ShouldUseRebindingContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.cpp, строка 644 · function

```
bool SRCPanelExposedEntity::ShouldUseRebindingContext() const
```

AST · строки 644–652

```
646 Если (const URemoteControlSettings* Settings = GetDefault<URemoteControlSettings>())
648   Возвращает Settings->bUseRebindingContext
651 Возвращает false
```

<a id="sym-897374"></a>

## SRCPanelExposedEntity::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 25 · prototype

```
TSharedPtr<FRemoteControlEntity> SRCPanelExposedEntity::GetEntity() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897335)

Комментарий исходника

```
~ SRCPanelTreeNode interface
```

<a id="sym-897375"></a>

## SRCPanelExposedEntity::GetContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 26 · prototype

```
TSharedPtr<SWidget> SRCPanelExposedEntity::GetContextMenu()
```

[Разбор связанной реализации](symbols-0898.md#sym-897336)

<a id="sym-897376"></a>

## SRCPanelExposedEntity::GetRCId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 27 · function

```
FGuid SRCPanelExposedEntity::GetRCId() const
```

AST · строки 27–27

```
27 Возвращает EntityId
```

<a id="sym-897377"></a>

## SRCPanelExposedEntity::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 29 · prototype

```
void SRCPanelExposedEntity::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0898.md#sym-897341)

Комментарий исходника

```
Make the group name's text box editable.
```

<a id="sym-897378"></a>

## SRCPanelExposedEntity::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 31 · prototype

```
FName SRCPanelExposedEntity::GetPropertyId()
```

[Разбор связанной реализации](symbols-0898.md#sym-897342)

Комментарий исходника

```
Get the PropertyId of this Node.
```

<a id="sym-897379"></a>

## SRCPanelExposedEntity::SetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 33 · function

```
void SRCPanelExposedEntity::SetPropertyId(FName InNewPropertyId)
```

Выполняет присваивание PropertyIdLabel из InNewPropertyId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в PropertyIdLabel значение InNewPropertyId
```

<a id="sym-897380"></a>

## SRCPanelExposedEntity::SetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 35 · function

```
void SRCPanelExposedEntity::SetName(FName InNewName)
```

Выполняет присваивание CachedLabel из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в CachedLabel значение InNewName
```

<a id="sym-897381"></a>

## SRCPanelExposedEntity::SetHighlightText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 37 · function

```
void SRCPanelExposedEntity::SetHighlightText(const FText & InHightlightText=FText::GetEmpty ())
```

Выполняет присваивание HighlightText из InHightlightText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в HighlightText значение InHightlightText
```

<a id="sym-897382"></a>

## SRCPanelExposedEntity::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 39 · prototype

```
void SRCPanelExposedEntity::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897343)

<a id="sym-897383"></a>

## SRCPanelExposedEntity::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 49 · prototype

```
void SRCPanelExposedEntity::Initialize(const FInitParams & InParams)
```

[Разбор связанной реализации](symbols-0898.md#sym-897344)

<a id="sym-897384"></a>

## SRCPanelExposedEntity::CreateInvalidWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 52 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateInvalidWidget(const FText & InErrorText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0898.md#sym-897350)

Комментарий исходника

```
Create a widget that displays the rebind button.
```

<a id="sym-897385"></a>

## SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 55 · prototype

```
EVisibility SRCPanelExposedEntity::GetVisibilityAccordingToLiveMode(EVisibility NonEditModeVisibility) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897352)

Комментарий исходника

```
Get the widget's visibility according to the panel's mode.
```

<a id="sym-897386"></a>

## SRCPanelExposedEntity::CreateEntityWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 58 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateEntityWidget(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget=SNullWidget::NullWidget,const FText & OptionalWarningMessage=FText::GetEmpty (),TSharedRef<SWidget> EditConditionWidget=SNullWidget::NullWidget)
```

[Разбор связанной реализации](symbols-0898.md#sym-897359)

Комментарий исходника

```
Create an exposed entity widget with a drag handle and unexpose button.
```

<a id="sym-897387"></a>

## SRCPanelExposedEntity::CreateEntityWidgetInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 61 · prototype

```
FMakeNodeWidgetArgs SRCPanelExposedEntity::CreateEntityWidgetInternal(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget=SNullWidget::NullWidget,const FText & OptionalWarningMessage=FText::GetEmpty (),TSharedRef<SWidget> EditConditionWidget=SNullWidget::NullWidget)
```

[Разбор связанной реализации](symbols-0898.md#sym-897360)

Комментарий исходника

```
Returns populated args to display this widget.
```

<a id="sym-897388"></a>

## SRCPanelExposedEntity::OnActorSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 96 · prototype

```
void SRCPanelExposedEntity::OnActorSelected(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897356)

Комментарий исходника

```
Handles changing the object this entity is bound to upon selecting an actor in the rebinding dropdown.
```

<a id="sym-897389"></a>

## SRCPanelExposedEntity::GetBorderImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 99 · prototype

```
const FSlateBrush * SRCPanelExposedEntity::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897357)

Комментарий исходника

```
Get the widget's border.
```

<a id="sym-897390"></a>

## SRCPanelExposedEntity::CreateRebindMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 101 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateRebindMenuContent()
```

[Разбор связанной реализации](symbols-0898.md#sym-897353)

Комментарий исходника

```
Create the content of the rebind button.
```

<a id="sym-897391"></a>

## SRCPanelExposedEntity::CreateRebindComponentMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 104 · prototype

```
void SRCPanelExposedEntity::CreateRebindComponentMenuContent(FMenuBuilder & SubMenuBuilder)
```

[Разбор связанной реализации](symbols-0898.md#sym-897345)

Комментарий исходника

```
Create the content of the rebind component button.
```

<a id="sym-897392"></a>

## SRCPanelExposedEntity::CreateRebindSubObjectMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 107 · prototype

```
void SRCPanelExposedEntity::CreateRebindSubObjectMenuContent(FMenuBuilder & SubMenuBuilder)
```

[Разбор связанной реализации](symbols-0898.md#sym-897347)

Комментарий исходника

```
Create the content of the rebind subobject button.
```

<a id="sym-897393"></a>

## SRCPanelExposedEntity::CreateRebindAllPropertiesForActorMenuContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 110 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateRebindAllPropertiesForActorMenuContent()
```

[Разбор связанной реализации](symbols-0898.md#sym-897349)

Комментарий исходника

```
Create the content for the menu used to rebind all properties for the actor that owns this entity.
```

<a id="sym-897394"></a>

## SRCPanelExposedEntity::OnActorSelectedForRebindAllProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 113 · prototype

```
void SRCPanelExposedEntity::OnActorSelectedForRebindAllProperties(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897367)

Комментарий исходника

```
Handle selecting an actor for a rebind for all properties under an actor.
```

<a id="sym-897395"></a>

## SRCPanelExposedEntity::OnVerifyItemLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 116 · prototype

```
bool SRCPanelExposedEntity::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0898.md#sym-897354)

Комментарий исходника

```
Verifies that the entity's label doesn't already exist.
```

<a id="sym-897396"></a>

## SRCPanelExposedEntity::OnLabelCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 118 · prototype

```
void SRCPanelExposedEntity::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0898.md#sym-897355)

Комментарий исходника

```
Handles committing a entity label.
```

<a id="sym-897397"></a>

## SRCPanelExposedEntity::IsActorSelectable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 120 · prototype

```
bool SRCPanelExposedEntity::IsActorSelectable(const AActor * Parent) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897358)

Комментарий исходника

```
Returns whether or not the actor is selectable for a binding replacement.
```

<a id="sym-897398"></a>

## SRCPanelExposedEntity::HandleUnexposeEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 122 · prototype

```
void SRCPanelExposedEntity::HandleUnexposeEntity()
```

[Разбор связанной реализации](symbols-0898.md#sym-897368)

Комментарий исходника

```
Handle clicking on the unexpose button.
```

<a id="sym-897399"></a>

## SRCPanelExposedEntity::SelectActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 124 · prototype

```
void SRCPanelExposedEntity::SelectActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897369)

<a id="sym-897400"></a>

## SRCPanelExposedEntity::CreateUseContextCheckbox

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 127 · prototype

```
TSharedRef<SWidget> SRCPanelExposedEntity::CreateUseContextCheckbox()
```

[Разбор связанной реализации](symbols-0898.md#sym-897370)

Комментарий исходника

```
~ Use context widget functions.
```

<a id="sym-897401"></a>

## SRCPanelExposedEntity::OnUseContextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 128 · prototype

```
void SRCPanelExposedEntity::OnUseContextChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0898.md#sym-897371)

<a id="sym-897402"></a>

## SRCPanelExposedEntity::IsUseContextEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 129 · prototype

```
ECheckBoxState SRCPanelExposedEntity::IsUseContextEnabled() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897372)

<a id="sym-897403"></a>

## SRCPanelExposedEntity::ShouldUseRebindingContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 130 · prototype

```
bool SRCPanelExposedEntity::ShouldUseRebindingContext() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897373)

<a id="sym-897404"></a>

## FExposedEntityDragDrop::FExposedEntityDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 143 · function

```
FExposedEntityDragDrop::FExposedEntityDragDrop(const TSharedPtr<SWidget> & InWidget,const FGuid & InNodeId,const TArray<TSharedPtr<SRCPanelTreeNode>> & InSelectedEntities)
```

AST · строки 143–166

```
144 Инициализирует — : NodeId(InNodeId) , SelectedEntities(InSelectedEntities)
147 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
149 Вызывает Algo::TransformIf(SelectedEntities, SelectedFieldsIds, [] (const TSharedPtr<SRCPanelTreeNode>& InNode) { return InNode->GetRCType() == SRCPanelTreeNode::Field; }, [] (const TSharedPtr<SRCPanelTreeNode>& InNode) { return InNode->GetRCId(); })
159 Записывает в DecoratorWidget значение SNew(SBorder) .Padding(1.0f) .BorderImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.ExposedFieldBorder")) .Content() [ InWidget.ToSharedRef() ]
```

<a id="sym-897405"></a>

## FExposedEntityDragDrop::FExposedEntityDragDrop::__anon95954ce30102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 151 · function

```
FExposedEntityDragDrop::FExposedEntityDragDrop::__anon95954ce30102(const TSharedPtr<SRCPanelTreeNode>& InNode)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Возвращает InNode->GetRCType() == SRCPanelTreeNode::Field
```

<a id="sym-897406"></a>

## FExposedEntityDragDrop::FExposedEntityDragDrop::__anon95954ce30202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 155 · function

```
FExposedEntityDragDrop::FExposedEntityDragDrop::__anon95954ce30202(const TSharedPtr<SRCPanelTreeNode>& InNode)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает InNode->GetRCId()
```

<a id="sym-897407"></a>

## FExposedEntityDragDrop::GetNodeId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 169 · function

```
FGuid FExposedEntityDragDrop::GetNodeId() const
```

AST · строки 169–172

```
171 Возвращает NodeId
```

<a id="sym-897408"></a>

## FExposedEntityDragDrop::GetSelectedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 175 · function

```
const TArray<TSharedPtr<SRCPanelTreeNode>> & FExposedEntityDragDrop::GetSelectedEntities() const
```

Границы Ctags · строки 175–178

```
177 Возвращает SelectedEntities
```

<a id="sym-897409"></a>

## FExposedEntityDragDrop::GetSelectedFieldsId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 181 · function

```
const TArray<FGuid> & FExposedEntityDragDrop::GetSelectedFieldsId() const
```

Границы Ctags · строки 181–184

```
183 Возвращает SelectedFieldsIds
```

<a id="sym-897410"></a>

## FExposedEntityDragDrop::OnDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 186 · function

```
void FExposedEntityDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

Передаёт управление FDecoratedDragDropOp::OnDrop с аргументами bDropWasHandled, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-897411"></a>

## FExposedEntityDragDrop::GetDefaultDecorator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedEntity.h, строка 191 · function

```
TSharedPtr<SWidget> FExposedEntityDragDrop::GetDefaultDecorator() const
```

AST · строки 191–194

```
193 Возвращает DecoratorWidget
```

<a id="sym-897412"></a>

## ExposedFieldUtils::CreateWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 51 · function

```
void ExposedFieldUtils::CreateWidgets(const TSharedPtr<IDetailTreeNode> & Node,TSharedPtr<SWidget> & OutValueWidget,TSharedPtr<SWidget> & OutEditConditionWidget)
```

AST · строки 51–77

```
53 Объявляет — FNodeWidgets NodeWidgets = Node->CreateNodeWidgets();
55 Объявляет — TSharedRef<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
57 Если (NodeWidgets.ValueWidget)
59   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Left) [ NodeWidgets.ValueWidget.ToSharedRef() ]
66 Иначе
66   Если (NodeWidgets.WholeRowWidget)
68     Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
75 Записывает в OutValueWidget значение FieldWidget
76 Записывает в OutEditConditionWidget значение NodeWidgets.EditConditionWidget
```

<a id="sym-897413"></a>

## ExposedFieldUtils::IsFieldPathMatchingWithNodePath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 79 · function

```
bool ExposedFieldUtils::IsFieldPathMatchingWithNodePath(const TSharedPtr<IDetailTreeNode> & InNode,const TSharedPtr<FRemoteControlField> & InField)
```

AST · строки 79–92

```
81 Если (!InField.IsValid())
84   Возвращает true
86 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = InNode->CreatePropertyHandle();
87 Объявляет — const FStringView ParentPath = ParentHandle->GetPropertyPath();
88 Объявляет — FString PropPath = InField->FieldPathInfo.ToPathPropertyString();
89 Записывает в PropPath значение PropPath.Replace(TEXT("."), TEXT("->"))
90 Объявляет — const FName ParentPathName = FName(ParentPath);
91 Возвращает ParentPathName == FName(PropPath)
```

<a id="sym-897414"></a>

## ExposedFieldUtils::TryCreateWidgetForChildProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 94 · function

```
bool ExposedFieldUtils::TryCreateWidgetForChildProperty(const TSharedPtr<IDetailTreeNode> & InNode,const TSharedPtr<FRemoteControlField> & InField,TSharedPtr<IPropertyHandle> & OutChildHandle,TSharedPtr<SWidget> & OutValueWidget,TSharedPtr<SWidget> & OutEditConditionWidget)
```

AST · строки 94–127

```
96 Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = InNode->CreatePropertyHandle();
97 Объявляет — uint32 ChildNum;
98 Вызывает ParentHandle->GetNumChildren(ChildNum)
99 Объявляет — const FStringView ParentPath = ParentHandle->GetPropertyPath();
100 Объявляет — FString FieldPath = InField->FieldPathInfo.ToPathPropertyString();
101 Записывает в FieldPath значение FieldPath.Replace(TEXT("."), TEXT("->"))
102 Объявляет — const FName FieldPathName = FName(FieldPath);
103 Объявляет — const FName ParentPathName = FName(ParentPath);
105 Объявляет — const bool bIsLocation = ParentPathName == USceneComponent::GetRelativeLocationPropertyName() || ParentPathName == USceneComponent::GetAbsoluteLocationPropertyName();
107 Цикл — for (uint32 ChildHandleIndex = 0; ChildHandleIndex < ChildNum; ++ChildHandleIndex)
109   Объявляет — const TSharedPtr<IPropertyHandle> ChildHandle = ParentHandle->GetChildHandle(ChildHandleIndex);
110   Объявляет — const FName ChildPathName = FName(ChildHandle->GetPropertyPath());
111   Если (ChildPathName == FieldPathName)
113     Вызывает ExposedFieldUtils::CreateWidgets(InNode, OutValueWidget, OutEditConditionWidget)
114     Записывает в OutChildHandle значение ChildHandle
115     Если (bIsLocation)
117       Вызывает OutChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([]() { GUnrealEd->UpdatePivotLocationForSelection(); }))
122     Записывает в OutValueWidget значение OutChildHandle->CreatePropertyValueWidget()
123     Возвращает true
126 Возвращает false
```

<a id="sym-897415"></a>

## ExposedFieldUtils::TryCreateWidgetForChildProperty::__anona27e56e50102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 118 · function

```
ExposedFieldUtils::TryCreateWidgetForChildProperty::__anona27e56e50102()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — []
119 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-897416"></a>

## SRCPanelExposedField::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 130 · function

```
TSharedPtr<SRCPanelTreeNode> SRCPanelExposedField::MakeInstance(const FGenerateWidgetArgs & Args)
```

AST · строки 130–137

```
132 Возвращает SNew(SRCPanelExposedField, StaticCastSharedPtr<FRemoteControlField>(Args.Entity), Args.ColumnSizeData, Args.WidgetRegistry) .Preset(Args.Preset) .LiveMode(Args.bIsInLiveMode) .HighlightText(Args.HighlightText) .CommandList(Args.CommandList)
```

<a id="sym-897417"></a>

## SRCPanelExposedField::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 139 · function

```
void SRCPanelExposedField::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlField> InField,FRCColumnSizeData InColumnSizeData,TWeakPtr<FRCPanelWidgetRegistry> InWidgetRegistry)
```

AST · строки 139–174

```
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedField::Construct)
143 Записывает в WeakField значение MoveTemp(InField)
145 Записывает в ColumnSizeData значение MoveTemp(InColumnSizeData)
146 Записывает в WidgetRegistry значение MoveTemp(InWidgetRegistry)
148 Записывает в HighlightText значение InArgs._HighlightText
150 Записывает в ResetButtonWidget значение SNullWidget::NullWidget
152 Если (TSharedPtr<FRemoteControlField> FieldPtr = WeakField.Pin())
154   Объявляет — FInitParams InitParams;
155   Записывает в InitParams.Preset значение InArgs._Preset.Get()
156   Записывает в InitParams.EntityId значение FieldPtr->GetId()
157   Записывает в InitParams.bLiveMode значение InArgs._LiveMode
158   Записывает в InitParams.CommandList значение InArgs._CommandList
159   Вызывает Initialize(InitParams)
161   Записывает в CachedLabel значение FieldPtr->GetLabel()
162   Записывает в PropertyIdLabel значение FieldPtr->PropertyId
163   Записывает в EntityId значение FieldPtr->GetId()
165   Если (FieldPtr->FieldType == EExposedFieldType::Property)
167     Вызывает ConstructPropertyWidget()
169   Иначе
171     Вызывает ConstructFunctionWidget()
```

<a id="sym-897418"></a>

## SRCPanelExposedField::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 176 · function

```
void SRCPanelExposedField::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами ChildWidgets. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает OutChildren.Append(ChildWidgets)
```

<a id="sym-897419"></a>

## SRCPanelExposedField::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 181 · function

```
SRCPanelTreeNode::ENodeType SRCPanelExposedField::GetRCType() const
```

AST · строки 181–184

```
183 Возвращает SRCPanelTreeNode::Field
```

<a id="sym-897420"></a>

## SRCPanelExposedField::FocusPropertyIdWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 186 · function

```
void SRCPanelExposedField::FocusPropertyIdWidget() const
```

AST · строки 186–192

```
188 Если (GetFieldType() == EExposedFieldType::Property && PropertyIdWidget.IsValid())
190   Вызывает FSlateApplication::Get().SetUserFocus(0, PropertyIdWidget)
```

<a id="sym-897421"></a>

## SRCPanelExposedField::HasChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 194 · function

```
bool SRCPanelExposedField::HasChildren() const
```

AST · строки 194–197

```
196 Возвращает ChildWidgets.Num() > 0
```

<a id="sym-897422"></a>

## SRCPanelExposedField::GetFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 199 · function

```
FName SRCPanelExposedField::GetFieldLabel() const
```

AST · строки 199–202

```
201 Возвращает CachedLabel
```

<a id="sym-897423"></a>

## SRCPanelExposedField::GetOwnerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 204 · function

```
FText SRCPanelExposedField::GetOwnerDisplayName() const
```

AST · строки 204–207

```
206 Возвращает CachedOwnerDisplayName
```

<a id="sym-897424"></a>

## SRCPanelExposedField::GetOwnerPathName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 209 · function

```
FName SRCPanelExposedField::GetOwnerPathName() const
```

AST · строки 209–212

```
211 Возвращает CachedOwnerPathName
```

<a id="sym-897425"></a>

## SRCPanelExposedField::CreateEntityWidgetInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 214 · function

```
SRCPanelTreeNode::FMakeNodeWidgetArgs SRCPanelExposedField::CreateEntityWidgetInternal(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget,const FText & OptionalWarningMessage,TSharedRef<SWidget> EditConditionWidget)
```

AST · строки 214–234

```
216 Объявляет — FMakeNodeWidgetArgs Args = SRCPanelExposedEntity::CreateEntityWidgetInternal(ValueWidget, ResetWidget, OptionalWarningMessage, EditConditionWidget);
219 Если (GetFieldType() == EExposedFieldType::Property)
221   Записывает в Args.PropertyIdWidget значение SNew(SBox) [ SAssignNew(PropertyIdWidget, SEditableTextBox) .MinDesiredWidth(50.f) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .ClearKeyboardFocusOnCommit(true) .Text_Lambda([this] () { return GetPropertyIdText(); }) .OnTextCommitted(this, &SRCPanelExposedField::OnPropertyIdTextCommitted) ]
233 Возвращает Args
```

<a id="sym-897426"></a>

## SRCPanelExposedField::CreateEntityWidgetInternal::__anona27e56e50202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 228 · function

```
SRCPanelExposedField::CreateEntityWidgetInternal::__anona27e56e50202()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает GetPropertyIdText()
```

<a id="sym-897427"></a>

## SRCPanelExposedField::GetFieldType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 236 · function

```
EExposedFieldType SRCPanelExposedField::GetFieldType() const
```

AST · строки 236–244

```
238 Если (TSharedPtr<FRemoteControlField> Field = WeakField.Pin())
240   Возвращает Field->FieldType
243 Возвращает EExposedFieldType::Invalid
```

<a id="sym-897428"></a>

## SRCPanelExposedField::SetIsHovered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 246 · function

```
void SRCPanelExposedField::SetIsHovered(bool bInIsHovered)
```

Выполняет присваивание bIsHovered из bInIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в bIsHovered значение bInIsHovered
```

<a id="sym-897429"></a>

## SRCPanelExposedField::GetProtocolWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 251 · function

```
TSharedRef<SWidget> SRCPanelExposedField::GetProtocolWidget(const FName ForColumnName,const FName InProtocolName)
```

AST · строки 251–356

```
253 Объявляет — const TSharedPtr<FRemoteControlField> RCField = WeakField.Pin();
254 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProperty = RCField.IsValid() ? StaticCastSharedPtr<FRemoteControlProperty>(RCField) : nullptr;
255 Если (!RCProperty.IsValid())
257   Возвращает SNullWidget::NullWidget
261 Объявляет — const FRemoteControlUIModule& RemoteControlUIModule = FModuleManager::GetModuleChecked<FRemoteControlUIModule>("RemoteControlUI");
262 Объявляет — const TSharedRef<IRCPanelExposedEntityWidgetFactory>* CustomFactoryPtr = RemoteControlUIModule.GetExposedEntityWidgetFactory(ForColumnName, InProtocolName);
263 Если (CustomFactoryPtr)
265   Объявляет — const FRCPanelExposedPropertyWidgetArgs Args( Preset, RCProperty.ToSharedRef() );
270   Возвращает (*CustomFactoryPtr)->MakePropertyWidget(Args)
273 Перебор — for (const FRemoteControlProtocolBinding& RCProtocolIter : RCProperty->ProtocolBindings)
275   Если (RCProtocolIter.GetProtocolName() == InProtocolName)
277     Если (TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> RCProtocolEntityPtr = RCProtocolIter.GetRemoteControlProtocolEntityPtr())
280       Если (ForColumnName == RemoteControlPresetColumns::BindingStatus)
282         Объявляет — TSharedPtr<SWidget> BindingStatusWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("RecordingButtonToolTip", "Status of the protocol entity binding")) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked_Lambda([RCProtocolEntityPtr]() { const ERCBindingStatus BindingStatus = (*RCProtocolEntityPtr)->ToggleBindingStatus(); IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get(); if (TSharedPtr<IRCProtocolBindingList> RCProtocolBindingList = RCProtocolWidgetsModule.GetProtocolBindingList()) { if (BindingStatus == ERCBindingStatus::Awaiting) { RCProtocolBindingList->OnStartRecording(RCProtocolEntityPtr); } else if (BindingStatus == ERCBindingStatus::Bound) { RCProtocolBindingList->OnStopRecording(RCProtocolEntityPtr); } else { checkNoEntry(); } } return FReply::Handled(); } ) .Content() [ SNew(SImage) .ColorAndOpacity_Lambda([RCProtocolEntityPtr]() { const ERCBindingStatus ActiveBindingStatus = (*RCProtocolEntityPtr)->GetBindingStatus(); switch (ActiveBindingStatus) { case ERCBindingStatus::Awaiting: return FLinearColor::Red; case ERCBindingStatus::Bound: return FLinearColor::Green; case ERCBindingStatus::Unassigned: return FLinearColor::Gray; default: checkNoEntry(); } return FLinearColor::Black; } ) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.FilledCircle"))) ];
336         Возвращает BindingStatusWidget.ToSharedRef()
338       Иначе
338         Если (TSharedPtr<FRCPanelWidgetRegistry> Registry = WidgetRegistry.Pin())
341           Если (TSharedPtr<IDetailTreeNode> Node = Registry->GetStructTreeNode(RCProtocolEntityPtr, (*RCProtocolEntityPtr)->GetPropertyName(ForColumnName).ToString(), ERCFindNodeMethod::Name))
343             Объявляет — FNodeWidgets NodeWidgets = Node->CreateNodeWidgets();
345             Если (NodeWidgets.ValueWidget)
347               Возвращает NodeWidgets.ValueWidget.ToSharedRef()
355 Возвращает SRCPanelTreeNode::GetProtocolWidget(ForColumnName, InProtocolName)
```

<a id="sym-897430"></a>

## SRCPanelExposedField::GetProtocolWidget::__anona27e56e50302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 287 · function

```
SRCPanelExposedField::GetProtocolWidget::__anona27e56e50302()
```

Лямбда AST · строки 287–309

```
286 Захват лямбды — [RCProtocolEntityPtr]
288 Объявляет — const ERCBindingStatus BindingStatus = (*RCProtocolEntityPtr)->ToggleBindingStatus();
290 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
292 Если (TSharedPtr<IRCProtocolBindingList> RCProtocolBindingList = RCProtocolWidgetsModule.GetProtocolBindingList())
294   Если (BindingStatus == ERCBindingStatus::Awaiting)
296     Вызывает RCProtocolBindingList->OnStartRecording(RCProtocolEntityPtr)
298   Иначе
298     Если (BindingStatus == ERCBindingStatus::Bound)
300       Вызывает RCProtocolBindingList->OnStopRecording(RCProtocolEntityPtr)
302     Иначе
304       Вызывает checkNoEntry()
308 Возвращает FReply::Handled()
```

<a id="sym-897431"></a>

## SRCPanelExposedField::GetProtocolWidget::__anona27e56e50402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 315 · function

```
SRCPanelExposedField::GetProtocolWidget::__anona27e56e50402()
```

Лямбда AST · строки 315–331

```
314 Захват лямбды — [RCProtocolEntityPtr]
316 Объявляет — const ERCBindingStatus ActiveBindingStatus = (*RCProtocolEntityPtr)->GetBindingStatus();
318 Выбор ветви — switch (ActiveBindingStatus)
320   Ветка ERCBindingStatus::Awaiting
321     Возвращает FLinearColor::Red
322   Ветка ERCBindingStatus::Bound
323     Возвращает FLinearColor::Green
324   Ветка ERCBindingStatus::Unassigned
325     Возвращает FLinearColor::Gray
326   Ветка default
327     Вызывает checkNoEntry()
330 Возвращает FLinearColor::Black
```

<a id="sym-897432"></a>

## SRCPanelExposedField::HasProtocolExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 358 · function

```
const bool SRCPanelExposedField::HasProtocolExtension() const
```

AST · строки 358–361

```
360 Возвращает GetFieldType() == EExposedFieldType::Property
```

<a id="sym-897433"></a>

## SRCPanelExposedField::GetProtocolBindingsNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 363 · function

```
const bool SRCPanelExposedField::GetProtocolBindingsNum() const
```

AST · строки 363–377

```
365 Объявляет — IRemoteControlProtocolModule& RCProtocolModule = IRemoteControlProtocolModule::Get();
367 Объявляет — const TArray<FName>& AvailableProtocols = RCProtocolModule.GetProtocolNames();
369 Если (AvailableProtocols.Num() < 2 || AvailableProtocols.IsEmpty())
371   Возвращает false
374 Объявляет — const TArray<FName>& SupportedProtocols = AvailableProtocols.FilterByPredicate([&](const FName& ThisProtocol) { return SupportsProtocol(ThisProtocol); });
376 Возвращает SupportedProtocols.Num() >= 2
```

<a id="sym-897434"></a>

## SRCPanelExposedField::GetProtocolBindingsNum::__anona27e56e50502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 374 · function

```
SRCPanelExposedField::GetProtocolBindingsNum::__anona27e56e50502(const FName& ThisProtocol)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [&]
374 Возвращает SupportsProtocol(ThisProtocol)
```

<a id="sym-897435"></a>

## SRCPanelExposedField::SupportsProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 379 · function

```
const bool SRCPanelExposedField::SupportsProtocol(const FName & InProtocolName) const
```

AST · строки 379–399

```
381 Если (TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
383   Если (const TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(RCField))
385     Если (RCProperty->ProtocolBindings.Num())
387       Цикл — for (TSet<FRemoteControlProtocolBinding>::TConstIterator RCProtocolIter(RCProperty->ProtocolBindings); RCProtocolIter; ++RCProtocolIter)
389         Если (RCProtocolIter->GetProtocolName() == InProtocolName)
391           Возвращает true
398 Возвращает false
```

<a id="sym-897436"></a>

## SRCPanelExposedField::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 401 · function

```
void SRCPanelExposedField::Refresh()
```

AST · строки 401–418

```
403 Вызывает SRCPanelExposedEntity::Refresh()
405 Если (TSharedPtr<FRemoteControlField> Field = WeakField.Pin())
407   Записывает в CachedLabel значение Field->GetLabel()
409   Если (Field->FieldType == EExposedFieldType::Property)
411     Вызывает ConstructPropertyWidget()
413   Иначе
413     Если (Field->FieldType == EExposedFieldType::Function)
415       Вызывает ConstructFunctionWidget()
```

<a id="sym-897437"></a>

## SRCPanelExposedField::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 420 · function

```
TSharedRef<SWidget> SRCPanelExposedField::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

AST · строки 420–457

```
422 Если (HasProtocolExtension())
424   Если (ForColumnName == RemoteControlPresetColumns::Status)
426     Возвращает SNew(STextBlock) .Text(LOCTEXT("StatusText", "!")) .TextStyle(&RCPanelStyle->HeaderTextStyle) .ToolTipText_Lambda([this]() { return GetProtocolBindingsNum() ? LOCTEXT("StatusTooltip", "Entity is bound to two or more protocols.") : FText::GetEmpty(); }) .Visibility_Lambda([this]() { return GetProtocolBindingsNum() ? EVisibility::Visible : EVisibility::Collapsed; })
432   Иначе
432     Если (!DefaultColumns.Contains(ForColumnName))
434       Возвращает GetProtocolWidget(ForColumnName, InActiveProtocol)
438 Если (ForColumnName == RemoteControlPresetColumns::Reset)
440   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SRCPanelTreeNode::GetWidget(ForColumnName, InActiveProtocol) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ CreateInUseWidget() ]
456 Возвращает SRCPanelTreeNode::GetWidget(ForColumnName, InActiveProtocol)
```

<a id="sym-897438"></a>

## SRCPanelExposedField::GetWidget::__anona27e56e50602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 429 · function

```
SRCPanelExposedField::GetWidget::__anona27e56e50602()
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — [this]
429 Возвращает GetProtocolBindingsNum() ? LOCTEXT("StatusTooltip", "Entity is bound to two or more protocols.") : FText::GetEmpty()
```

<a id="sym-897439"></a>

## SRCPanelExposedField::GetWidget::__anona27e56e50702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 430 · function

```
SRCPanelExposedField::GetWidget::__anona27e56e50702()
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [this]
430 Возвращает GetProtocolBindingsNum() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897440"></a>

## SRCPanelExposedField::GetBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 459 · function

```
void SRCPanelExposedField::GetBoundObjects(TSet<UObject * > & OutBoundObjects) const
```

AST · строки 459–465

```
461 Если (TSharedPtr<FRemoteControlField> Field = WeakField.Pin())
463   Вызывает OutBoundObjects.Append(Field->GetBoundObjects())
```

<a id="sym-897441"></a>

## SRCPanelExposedField::ConstructWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 467 · function

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructWidget()
```

AST · строки 467–640

```
469 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedField::ConstructWidget)
471 Если (TSharedPtr<FRemoteControlField> Field = WeakField.Pin())
474   Если (const URemoteControlPreset* RCPreset = Preset.Get(); RCPreset && RCPreset->SelectedWorld.IsValid())
477     Объявляет — UObject* Object = Field->GetBoundObjectForWorld(RCPreset->SelectedWorld.Get());
478     Если (Object && GetFieldType() == EExposedFieldType::Property)
480       Если (TSharedPtr<FRCPanelWidgetRegistry> Registry = WidgetRegistry.Pin())
482         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedField::BeforeGetObjectTreeNode)
484         Если (TSharedPtr<IDetailTreeNode> Node = Registry->GetObjectTreeNode(Object, Field->FieldPathInfo.ToPathPropertyString(), ERCFindNodeMethod::Path))
486           Объявляет — TSharedPtr<SWidget> ValueWidget = SNullWidget::NullWidget;
487           Объявляет — TSharedPtr<SWidget> EditConditionWidget = SNullWidget::NullWidget;
488           Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
489           Объявляет — TOptional<FResetToDefaultOverride> ResetToDefaultOverride;
490           Объявляет — bool bIsChildPropertyWidgetCreated = false;
492           Если (!ExposedFieldUtils::IsFieldPathMatchingWithNodePath(Node, Field))
494             Записывает в bIsChildPropertyWidgetCreated значение ExposedFieldUtils::TryCreateWidgetForChildProperty(Node, Field, PropertyHandle, ValueWidget, EditConditionWidget)
497           Если (!bIsChildPropertyWidgetCreated)
499             Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
500             Вызывает Node->GetChildren(ChildNodes)
501             Вызывает ChildWidgets.Reset(ChildNodes.Num())
503             Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
505               Вызывает ChildWidgets.Add(SNew(SRCPanelFieldChildNode, ChildNode, ColumnSizeData))
508             Вызывает ExposedFieldUtils::CreateWidgets(Node, ValueWidget, EditConditionWidget)
510             Записывает в PropertyHandle значение Node->CreatePropertyHandle()
515             Объявляет — FDetailWidgetRow WidgetRow;
516             Объявляет — TSharedPtr<FDetailTreeNode> DetailTreeNode = StaticCastSharedPtr<FDetailTreeNode>(Node);
517             Вызывает DetailTreeNode->GenerateStandaloneWidget(WidgetRow)
518             Записывает в ResetToDefaultOverride значение MoveTemp(WidgetRow.CustomResetToDefault)
521           Объявляет — TSharedPtr<SHorizontalBox> FieldWidget = SNew(SHorizontalBox);
522           Операция — FieldWidget->AddSlot() [ ValueWidget.ToSharedRef() ]
526           Если (PropertyHandle && PropertyHandle->IsValidHandle() && (PropertyHandle->GetParentHandle()->GetPropertyDisplayName().ToString() == FString("Transform") || PropertyHandle->GetOuterBaseClass() == UMaterialInstanceDynamic::StaticClass()))
530             Объявляет — void* ValuePtr;
531             Если (PropertyHandle->GetValueData(ValuePtr) == FPropertyAccess::Result::Success)
533               Вызывает DefaultValue.Reset(new uint8[PropertyHandle->GetProperty()->GetSize()])
534               Вызывает PropertyHandle->GetProperty()->CopyCompleteValue(DefaultValue.Get(), ValuePtr)
535               Вызывает PropertyHandle->GetProperty()->ClearValue(DefaultValue.Get())
538             Объявляет — TWeakPtr<SRCPanelExposedField> WeakFieldPtr = SharedThis(this);
539             Объявляет — auto IsVisible = [WeakFieldPtr, PropertyHandle]() { TSharedPtr<SRCPanelExposedField> FieldPtr = WeakFieldPtr.Pin(); if (FieldPtr && PropertyHandle && PropertyHandle->IsValidHandle()) { void* DataPtr; if (PropertyHandle->GetValueData(DataPtr) == FPropertyAccess::Result::Success) { FProperty* NodeProperty = PropertyHandle->GetProperty(); bool bVisible = !NodeProperty->Identical(FieldPtr->DefaultValue.Get(), DataPtr); return bVisible ? EVisibility::Visible : EVisibility::Hidden; } } return EVisibility::Hidden; };
555             Записывает в ResetButtonWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 4.f) [ SNew(SButton) .IsFocusable(false) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ContentPadding(RCPanelStyle->PanelPadding) .Visibility_Lambda(IsVisible) .OnClicked_Lambda([PropertyHandle, ResetToDefaultOverride]() { if (ResetToDefaultOverride.IsSet()) { ResetToDefaultOverride->OnResetToDefaultClicked(PropertyHandle); } else { PropertyHandle->ResetToDefault(); } return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
585           Иначе
587             Записывает в ResetButtonWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 4.f) [ ConstructResetToDefaultWidget(Object, PropertyHandle) ]
596           Возвращает MakeFieldWidget(FieldWidget.ToSharedRef(), EditConditionWidget.ToSharedRef())
598         Иначе
600           Объявляет — FString PropertyName = Field->FieldPathInfo.ToPathPropertyString();
601           Объявляет — FString TargetName = Object->GetName();
603           Объявляет — FRCFieldPathInfo& FieldPath = Field->FieldPathInfo;
605           Если (FieldPath.Resolve(Object))
607             Объявляет — FRCFieldResolvedData ResolvedData = FieldPath.GetResolvedData();
608             Объявляет — const FRCFieldPathSegment& LastSegment = FieldPath.GetFieldSegment(FieldPath.GetSegmentCount() - 1);
609             Если (LastSegment.ArrayIndex != INDEX_NONE)
611               Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedData.Field))
613                 Объявляет — FScriptArrayHelper_InContainer Helper(ArrayProperty, ResolvedData.ContainerAddress);
614                 Объявляет — int32 ArrayNum = Helper.Num();
615                 Если (!Helper.IsValidIndex(LastSegment.ArrayIndex))
617                   Записывает в PropertyName значение LastSegment.ToString()
619                   Если (FieldPath.GetSegmentCount() > 1)
621                     Записывает в TargetName значение Object->GetName() + TEXT(".") + FieldPath.ToString(FieldPath.GetSegmentCount() - 1)
628           Объявляет — FText ErrorText = FText::Format(LOCTEXT("ExposedPropertyInvalidErrorMessage", "Could not find property {0} on object {1}"), FText::FromString(PropertyName), FText::FromString(TargetName));
629           Вызывает IRemoteControlModule::BroadcastError(ErrorText.ToString())
631           Возвращает MakeFieldWidget(CreateInvalidWidget(ErrorText))
636   Возвращает MakeFieldWidget(CreateInvalidWidget())
639 Возвращает MakeFieldWidget(SNullWidget::NullWidget)
```

<a id="sym-897442"></a>

## SRCPanelExposedField::ConstructWidget::__anona27e56e50802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 540 · function

```
SRCPanelExposedField::ConstructWidget::__anona27e56e50802()
```

Лямбда AST · строки 540–553

```
539 Захват лямбды — [WeakFieldPtr, PropertyHandle]
541 Объявляет — TSharedPtr<SRCPanelExposedField> FieldPtr = WeakFieldPtr.Pin();
542 Если (FieldPtr && PropertyHandle && PropertyHandle->IsValidHandle())
544   Объявляет — void* DataPtr;
545   Если (PropertyHandle->GetValueData(DataPtr) == FPropertyAccess::Result::Success)
547     Объявляет — FProperty* NodeProperty = PropertyHandle->GetProperty();
548     Объявляет — bool bVisible = !NodeProperty->Identical(FieldPtr->DefaultValue.Get(), DataPtr);
549     Возвращает bVisible ? EVisibility::Visible : EVisibility::Hidden
552 Возвращает EVisibility::Hidden
```

<a id="sym-897443"></a>

## SRCPanelExposedField::ConstructWidget::__anona27e56e50902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 566 · function

```
SRCPanelExposedField::ConstructWidget::__anona27e56e50902()
```

Лямбда AST · строки 566–576

```
565 Захват лямбды — [PropertyHandle, ResetToDefaultOverride]
567 Если (ResetToDefaultOverride.IsSet())
569   Вызывает ResetToDefaultOverride->OnResetToDefaultClicked(PropertyHandle)
571 Иначе
573   Вызывает PropertyHandle->ResetToDefault()
575 Возвращает FReply::Handled()
```

<a id="sym-897444"></a>

## SRCPanelExposedField::MakeFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 642 · function

```
TSharedRef<SWidget> SRCPanelExposedField::MakeFieldWidget(const TSharedRef<SWidget> & InWidget,const TSharedRef<SWidget> & EditConditionWidget)
```

AST · строки 642–724

```
644 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelExposedField::MakeFieldWidget)
646 Объявляет — FText WarningMessage;
648 Если (const TSharedPtr<FRemoteControlField> RCField = GetRemoteControlField().Pin())
650   Объявляет — bool bIsEditorOnly = false, bIsEditableInPackaged = true, bIsCallableInPackaged = true, bIsEditableInEditor = true;
655   Объявляет — FString ErrorTextInEditor;
656   Если (RCField->FieldType == EExposedFieldType::Property)
658     Записывает в bIsEditableInEditor значение StaticCastSharedPtr<FRemoteControlProperty>(RCField)->IsEditableInEditor(&ErrorTextInEditor)
661   Объявляет — FString ErrorTextInPackage;
662   Если (GetDefault<URemoteControlSettings>()->bDisplayInEditorOnlyWarnings)
664     Записывает в bIsEditorOnly значение RCField->IsEditorOnly()
665     Если (RCField->FieldType == EExposedFieldType::Property)
667       Записывает в bIsEditableInPackaged значение StaticCastSharedPtr<FRemoteControlProperty>(RCField)->IsEditableInPackaged(&ErrorTextInPackage)
669     Иначе
671       Записывает в bIsCallableInPackaged значение StaticCastSharedPtr<FRemoteControlFunction>(RCField)->IsCallableInPackaged()
675   Объявляет — FTextBuilder Builder;
676   Если (bIsEditorOnly)
678     Вызывает Builder.AppendLine(LOCTEXT("EditorOnlyWarning", "This field will be unavailable in packaged projects."))
681   Объявляет — bool bEditorAndPackagedErrorEquals = false;
682   Если (!bIsEditableInPackaged)
684     Если (!bIsEditableInEditor)
686       Объявляет — const FName PackagedWarning = FName(ErrorTextInPackage);
687       Объявляет — const FName EditorWarning = FName(ErrorTextInEditor);
688       Если (PackagedWarning.IsEqual(EditorWarning))
690         Вызывает Builder.AppendLine(LOCTEXT("NonEditableInPackagedAndEditorWarning", "Packaged and Editor:"))
691         Записывает в bEditorAndPackagedErrorEquals значение true
695     Если (!bEditorAndPackagedErrorEquals)
697       Вызывает Builder.AppendLine(LOCTEXT("NonEditableInPackagedWarning", "Packaged:"))
700     Вызывает Builder.AppendLine(ErrorTextInPackage)
703   Если (!bIsEditableInEditor && !bEditorAndPackagedErrorEquals)
705     Если (!bIsEditableInPackaged)
708       Вызывает Builder.AppendLine()
711     Вызывает Builder.AppendLine(LOCTEXT("NonEditableInEditorWarning", "Editor:"))
712     Вызывает Builder.AppendLine(ErrorTextInEditor)
715   Если (!bIsCallableInPackaged)
717     Вызывает Builder.AppendLine(LOCTEXT("NotCallableInPackagedWarning", "This function will not be callable in packaged projects."))
720   Записывает в WarningMessage значение Builder.ToText()
723 Возвращает CreateEntityWidget(InWidget, ResetButtonWidget.ToSharedRef(), WarningMessage, EditConditionWidget)
```

<a id="sym-897445"></a>

## SRCPanelExposedField::ConstructPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 726 · function

```
void SRCPanelExposedField::ConstructPropertyWidget()
```

AST · строки 726–729

```
728 Вызывает ChildSlot.AttachWidget(ConstructWidget())
```

<a id="sym-897446"></a>

## SRCPanelExposedField::ConstructFunctionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 731 · function

```
void SRCPanelExposedField::ConstructFunctionWidget()
```

AST · строки 731–777

```
733 Объявляет — TSharedPtr<SRCPanelExposedField> ExposedFieldWidget;
735 Объявляет — URemoteControlPreset* RCPreset = Preset.Get();
736 Если (!RCPreset)
738   Завершает вызов без значения
741 Если (const TSharedPtr<FRemoteControlFunction> RCFunction = RCPreset->GetExposedEntity<FRemoteControlFunction>(EntityId).Pin())
743   Если (RCFunction->GetFunction() && RCFunction->GetBoundObjects().Num())
745     Если (TSharedPtr<FRCPanelWidgetRegistry> Registry = WidgetRegistry.Pin())
747       Вызывает Registry->Refresh(RCFunction->FunctionArguments)
749       Объявляет — TArray<TSharedPtr<SRCPanelFieldChildNode>> ChildNodes;
750       Цикл — for (TFieldIterator<FProperty> It(RCFunction->GetFunction()); It; ++It)
752         Объявляет — const bool Param = It->HasAnyPropertyFlags(CPF_Parm);
753         Объявляет — const bool OutParam = It->HasAnyPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_ConstParm);
754         Объявляет — const bool ReturnParam = It->HasAnyPropertyFlags(CPF_ReturnParm);
756         Если (!Param || OutParam || ReturnParam)
758           Переходит к следующей итерации — continue;
761         Если (TSharedPtr<IDetailTreeNode> PropertyNode = Registry->GetStructTreeNode(RCFunction->FunctionArguments, It->GetFName().ToString(), ERCFindNodeMethod::Name))
763           Вызывает ChildNodes.Add(SNew(SRCPanelFieldChildNode, PropertyNode.ToSharedRef(), ColumnSizeData))
767       Вызывает ChildSlot.AttachWidget(MakeFieldWidget(ConstructCallFunctionButton()))
768       Записывает в ChildWidgets значение ChildNodes
772     Завершает вызов без значения
776 Вызывает ChildSlot.AttachWidget(ConstructWidget())
```

<a id="sym-897447"></a>

## SRCPanelExposedField::ConstructResetToDefaultWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 779 · function

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructResetToDefaultWidget(UObject * InObject,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 779–857

```
781 Объявляет — TSharedPtr<SResetToDefaultPropertyEditor> ResetDefaultProperty = SNew(SResetToDefaultPropertyEditor, InPropertyHandle);
783 Объявляет — const TAttribute<bool> CanResetToDefaultValue = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this, InObject, InPropertyHandle]() { IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get(); if (RemoteControlModule.HasDefaultValueCustomization(InObject, InPropertyHandle->GetProperty())) { FRCResetToDefaultArgs Args; Args.Property = InPropertyHandle->GetProperty(); if (InPropertyHandle->IsValidHandle()) { Args.Path = InPropertyHandle->GetPropertyPath(); Args.ArrayIndex = InPropertyHandle->GetArrayIndex(); } Args.bCreateTransaction = false; return RemoteControlModule.CanResetToDefaultValue(InObject, Args); } return InPropertyHandle->DiffersFromDefault(); }) );
806 Объявляет — const FSimpleDelegate PerformValueReset = FSimpleDelegate::CreateLambda([this, InObject, InPropertyHandle]() { IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get(); if (RemoteControlModule.HasDefaultValueCustomization(InObject, InPropertyHandle->GetProperty())) { FRCResetToDefaultArgs Args; Args.Property = InPropertyHandle->GetProperty(); if (InPropertyHandle->IsValidHandle()) { Args.Path = InPropertyHandle->GetPropertyPath(); Args.ArrayIndex = InPropertyHandle->GetArrayIndex(); } Args.bCreateTransaction = true; RemoteControlModule.ResetToDefaultValue(InObject, Args); return; } InPropertyHandle->ResetToDefault(); } );
831 Объявляет — const FResetToDefaultOverride ResetValueOverride = FResetToDefaultOverride::Create(CanResetToDefaultValue, PerformValueReset);
833 Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(InObject))
835   Если (InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials) && MeshComponent->OverrideMaterials[InPropertyHandle->GetArrayIndex()] == NULL)
838     Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
840     Объявляет — FRCResetToDefaultArgs Args;
841     Записывает в Args.Property значение InPropertyHandle->GetProperty()
842     Записывает в Args.Path значение InPropertyHandle->GetPropertyPath()
843     Записывает в Args.ArrayIndex значение InPropertyHandle->GetArrayIndex()
845     Записывает в Args.bCreateTransaction значение false
846     Вызывает RemoteControlModule.ResetToDefaultValue(InObject, Args)
851 Вызывает ResetDefaultProperty.Reset()
853 Записывает в ResetDefaultProperty значение SNew(SResetToDefaultPropertyEditor, InPropertyHandle) .CustomResetToDefault(ResetValueOverride)
856 Возвращает ResetDefaultProperty.ToSharedRef()
```

<a id="sym-897448"></a>

## SRCPanelExposedField::ConstructResetToDefaultWidget::__anona27e56e50a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 784 · function

```
SRCPanelExposedField::ConstructResetToDefaultWidget::__anona27e56e50a02()
```

Лямбда AST · строки 784–803

```
783 Захват лямбды — [this, InObject, InPropertyHandle]
785 Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
787 Если (RemoteControlModule.HasDefaultValueCustomization(InObject, InPropertyHandle->GetProperty()))
789   Объявляет — FRCResetToDefaultArgs Args;
790   Записывает в Args.Property значение InPropertyHandle->GetProperty()
792   Если (InPropertyHandle->IsValidHandle())
794     Записывает в Args.Path значение InPropertyHandle->GetPropertyPath()
795     Записывает в Args.ArrayIndex значение InPropertyHandle->GetArrayIndex()
798   Записывает в Args.bCreateTransaction значение false
799   Возвращает RemoteControlModule.CanResetToDefaultValue(InObject, Args)
802 Возвращает InPropertyHandle->DiffersFromDefault()
```

<a id="sym-897449"></a>

## SRCPanelExposedField::ConstructResetToDefaultWidget::__anona27e56e50b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 807 · function

```
SRCPanelExposedField::ConstructResetToDefaultWidget::__anona27e56e50b02()
```

Лямбда AST · строки 807–828

```
806 Захват лямбды — [this, InObject, InPropertyHandle]
808 Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
810 Если (RemoteControlModule.HasDefaultValueCustomization(InObject, InPropertyHandle->GetProperty()))
812   Объявляет — FRCResetToDefaultArgs Args;
813   Записывает в Args.Property значение InPropertyHandle->GetProperty()
815   Если (InPropertyHandle->IsValidHandle())
817     Записывает в Args.Path значение InPropertyHandle->GetPropertyPath()
818     Записывает в Args.ArrayIndex значение InPropertyHandle->GetArrayIndex()
821   Записывает в Args.bCreateTransaction значение true
822   Вызывает RemoteControlModule.ResetToDefaultValue(InObject, Args)
824   Завершает вызов без значения
827 Вызывает InPropertyHandle->ResetToDefault()
```

<a id="sym-897450"></a>

## SRCPanelExposedField::ConstructCallFunctionButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 859 · function

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructCallFunctionButton(bool bIsEnabled)
```

AST · строки 859–876

```
861 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(2.0f) .AutoHeight() [ SNew(SButton) .IsEnabled(bIsEnabled) .VAlign(VAlign_Center) .OnClicked(this, &SRCPanelExposedField::OnClickFunctionButton) [ SNew(STextBlock) .Text(LOCTEXT("CallFunctionLabel", "Call Function")) ] ]
```

<a id="sym-897451"></a>

## SRCPanelExposedField::OnClickFunctionButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 878 · function

```
FReply SRCPanelExposedField::OnClickFunctionButton()
```

AST · строки 878–913

```
880 Если (URemoteControlPreset* RCPreset = Preset.Get())
882   Если (TSharedPtr<FRemoteControlFunction> Function = RCPreset->GetExposedEntity<FRemoteControlFunction>(EntityId).Pin())
884     Перебор — for (UObject* Object : Function->GetBoundObjects())
886       Если (Function->FunctionArguments && Function->FunctionArguments->IsValid())
888         Объявляет — FRCCallReference CallRef;
889         Записывает в CallRef.Object значение Object
890         Записывает в CallRef.Function значение Function->GetFunction()
892         Объявляет — FRCCall Call;
893         Записывает в Call.CallRef значение MoveTemp(CallRef)
894         Записывает в Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
895         Записывает в Call.ParamStruct значение FStructOnScope(Function->FunctionArguments->GetStruct(), Function->FunctionArguments->GetStructMemory())
897         Объявляет — TArray<uint8> FunctionPayload;
898         Объявляет — FMemoryWriter Writer(FunctionPayload);
899         Объявляет — FCborStructSerializerBackend SerializerBackend{ Writer, EStructSerializerBackendFlags::Default };
900         Вызывает FStructSerializer::Serialize(Function->FunctionArguments->GetStructMemory(), *const_cast<UStruct*>(Function->FunctionArguments->GetStruct()), SerializerBackend)
902         Вызывает IRemoteControlModule::Get().InvokeCall(Call, ERCPayloadType::Cbor, FunctionPayload)
904       Иначе
906         Вызывает ensureAlwaysMsgf(false, TEXT("Function default arguments could not be resolved."))
912 Возвращает FReply::Handled()
```

<a id="sym-897452"></a>

## SRCPanelExposedField::GetPropertyIdText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 915 · function

```
FText SRCPanelExposedField::GetPropertyIdText()
```

AST · строки 915–925

```
917 Если (const TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
919   Если (RCField->PropertyId != PropertyIdLabel)
921     Записывает в PropertyIdLabel значение RCField->PropertyId
924 Возвращает FText::FromName(PropertyIdLabel)
```

<a id="sym-897453"></a>

## SRCPanelExposedField::OnPropertyIdTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 927 · function

```
void SRCPanelExposedField::OnPropertyIdTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 927–943

```
929 Если (const URemoteControlPreset* RCPreset = Preset.Get())
931   Если (const TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
933     Объявляет — const FName NewId = FName(InText.ToString());
934     Если (RCField->PropertyId.Compare(NewId) != 0)
936       Записывает в RCField->PropertyId значение NewId
937       Записывает в PropertyIdLabel значение NewId
938       Вызывает RCPreset->UpdateIdentifiedField(RCField.ToSharedRef())
939       Вызывает OnPropertyIdRenamed().ExecuteIfBound(NewId)
```

<a id="sym-897454"></a>

## SRCPanelExposedField::CreateInUseWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 945 · function

```
TSharedRef<SWidget> SRCPanelExposedField::CreateInUseWidget()
```

AST · строки 945–996

```
947 Если (const TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
949   Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(12.f)) .Image_Lambda( [ThisWeak = AsWeak()] { if (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin())) { if (This->GetBoundCount() > 1) { return FAppStyle::Get().GetBrush("Icons.WarningWithColor"); } } return FAppStyle::Get().GetBrush("Icons.Link"); } ) .ToolTipText_Lambda( [ThisWeak = AsWeak()] { if (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin())) { if (This->GetBoundCount() > 1) { return LOCTEXT("PropertyBoundMultiple", "WARNING: Property is bound to multiple behaviors!"); } } return LOCTEXT("PropertyBound", "Property is bound to a controller."); } ) .Visibility_Lambda( [ThisWeak = AsWeak()] { if (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin())) { if (This->GetBoundCount() > 0) { return EVisibility::Visible; } } return EVisibility::Hidden; } )
995 Возвращает SNullWidget::NullWidget
```

<a id="sym-897455"></a>

## SRCPanelExposedField::CreateInUseWidget::__anona27e56e50c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 953 · function

```
SRCPanelExposedField::CreateInUseWidget::__anona27e56e50c02
```

Лямбда AST · строки 953–963

```
952 Захват лямбды — [ThisWeak = AsWeak()]
954 Если (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin()))
956   Если (This->GetBoundCount() > 1)
958     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
962 Возвращает FAppStyle::Get().GetBrush("Icons.Link")
```

<a id="sym-897456"></a>

## SRCPanelExposedField::CreateInUseWidget::__anona27e56e50d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 967 · function

```
SRCPanelExposedField::CreateInUseWidget::__anona27e56e50d02
```

Лямбда AST · строки 967–977

```
966 Захват лямбды — [ThisWeak = AsWeak()]
968 Если (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin()))
970   Если (This->GetBoundCount() > 1)
972     Возвращает LOCTEXT("PropertyBoundMultiple", "WARNING: Property is bound to multiple behaviors!")
976 Возвращает LOCTEXT("PropertyBound", "Property is bound to a controller.")
```

<a id="sym-897457"></a>

## SRCPanelExposedField::CreateInUseWidget::__anona27e56e50e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 981 · function

```
SRCPanelExposedField::CreateInUseWidget::__anona27e56e50e02
```

Лямбда AST · строки 981–991

```
980 Захват лямбды — [ThisWeak = AsWeak()]
982 Если (TSharedPtr<SRCPanelExposedField> This = StaticCastSharedPtr<SRCPanelExposedField>(ThisWeak.Pin()))
984   Если (This->GetBoundCount() > 0)
986     Возвращает EVisibility::Visible
990 Возвращает EVisibility::Hidden
```

<a id="sym-897458"></a>

## SRCPanelExposedField::GetBoundCount

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 998 · function

```
int32 SRCPanelExposedField::GetBoundCount() const
```

AST · строки 998–1014

```
1000 Если (TSharedPtr<FRemoteControlField> Field = WeakField.Pin())
1002   Если (URemoteControlPreset* NodePreset = Field->GetOwner())
1004     Объявляет — const FGuid Id = Field->GetId();
1006     Если (Id.IsValid())
1008       Возвращает NodePreset->GetEntityBoundCount(Id)
1013 Возвращает 0
```

<a id="sym-897459"></a>

## SRCPanelFieldChildNode::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 1016 · function

```
void SRCPanelFieldChildNode::Construct(const FArguments & InArgs,const TSharedRef<IDetailTreeNode> & InNode,FRCColumnSizeData InColumnSizeData)
```

AST · строки 1016–1034

```
1018 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
1019 Вызывает InNode->GetChildren(ChildNodes)
1021 Вызывает Algo::Transform(ChildNodes, ChildrenNodes, [InColumnSizeData](const TSharedRef<IDetailTreeNode>& ChildNode) { return SNew(SRCPanelFieldChildNode, ChildNode, InColumnSizeData); })
1023 Записывает в ColumnSizeData значение InColumnSizeData
1025 Объявляет — FNodeWidgets Widgets = InNode->CreateNodeWidgets();
1026 Объявляет — FMakeNodeWidgetArgs Args;
1027 Записывает в Args.NameWidget значение Widgets.NameWidget
1028 Объявляет — TSharedPtr<SWidget> EditConditionWidget;
1029 Вызывает ExposedFieldUtils::CreateWidgets(InNode, Args.ValueWidget, EditConditionWidget)
1030 Операция — ChildSlot [ MakeNodeWidget(Args) ]
```

<a id="sym-897460"></a>

## SRCPanelFieldChildNode::Construct::__anona27e56e50f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.cpp, строка 1021 · function

```
SRCPanelFieldChildNode::Construct::__anona27e56e50f02(const TSharedRef<IDetailTreeNode>& ChildNode)
```

Лямбда AST · строки 1021–1021

```
1021 Захват лямбды — [InColumnSizeData]
1021 Возвращает SNew(SRCPanelFieldChildNode, ChildNode, InColumnSizeData)
```

<a id="sym-897461"></a>

## SRCPanelExposedField::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 31 · function

```
SRCPanelExposedField::SLATE_BEGIN_ARGS(SRCPanelExposedField)
```

AST · строки 31–35

```
32 Инициализирует — : _LiveMode(false) , _HighlightText() , _Preset(nullptr)
35 Пустое тело функции.
```

<a id="sym-897462"></a>

## SRCPanelExposedField::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 36 · prototype

```
SRCPanelExposedField::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-897463"></a>

## SRCPanelExposedField::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 44 · prototype

```
void SRCPanelExposedField::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlField> Field,FRCColumnSizeData ColumnSizeData,TWeakPtr<FRCPanelWidgetRegistry> InWidgetRegistry)
```

[Разбор связанной реализации](symbols-0898.md#sym-897417)

<a id="sym-897464"></a>

## SRCPanelExposedField::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 47 · prototype

```
void SRCPanelExposedField::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897418)

Комментарий исходника

```
~ SRCPanelTreeNode Interface
```

<a id="sym-897465"></a>

## SRCPanelExposedField::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 48 · prototype

```
ENodeType SRCPanelExposedField::GetRCType() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897419)

<a id="sym-897466"></a>

## SRCPanelExposedField::FocusPropertyIdWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 49 · prototype

```
void SRCPanelExposedField::FocusPropertyIdWidget() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897420)

<a id="sym-897467"></a>

## SRCPanelExposedField::HasChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 50 · prototype

```
bool SRCPanelExposedField::HasChildren() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897421)

<a id="sym-897468"></a>

## SRCPanelExposedField::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 51 · prototype

```
void SRCPanelExposedField::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897436)

<a id="sym-897469"></a>

## SRCPanelExposedField::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 52 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

[Разбор связанной реализации](symbols-0898.md#sym-897437)

<a id="sym-897470"></a>

## SRCPanelExposedField::SetIsHovered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 56 · prototype

```
void SRCPanelExposedField::SetIsHovered(bool bIsBeingHovered)
```

[Разбор связанной реализации](symbols-0898.md#sym-897428)

Комментарий исходника

```
~ SRCPanelExposedEntity Interface
```

<a id="sym-897471"></a>

## SRCPanelExposedField::GetProtocolWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 60 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::GetProtocolWidget(const FName ForColumnName,const FName InProtocolName=NAME_None)
```

[Разбор связанной реализации](symbols-0898.md#sym-897429)

Комментарий исходника

```
~ BEGIN : IHasProtocolExtensibility Interface
```

<a id="sym-897472"></a>

## SRCPanelExposedField::HasProtocolExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 61 · prototype

```
const bool SRCPanelExposedField::HasProtocolExtension() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897432)

<a id="sym-897473"></a>

## SRCPanelExposedField::GetProtocolBindingsNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 62 · prototype

```
const bool SRCPanelExposedField::GetProtocolBindingsNum() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897433)

<a id="sym-897474"></a>

## SRCPanelExposedField::SupportsProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 63 · prototype

```
const bool SRCPanelExposedField::SupportsProtocol(const FName & InProtocolName) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897435)

<a id="sym-897475"></a>

## SRCPanelExposedField::GetRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 67 · function

```
TWeakPtr<FRemoteControlField> SRCPanelExposedField::GetRemoteControlField() const
```

AST · строки 67–67

```
67 Возвращает WeakField
```

<a id="sym-897476"></a>

## SRCPanelExposedField::GetFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 70 · prototype

```
FName SRCPanelExposedField::GetFieldLabel() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897422)

Комментарий исходника

```
Get this field's label.
```

<a id="sym-897477"></a>

## SRCPanelExposedField::GetFieldType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 73 · prototype

```
EExposedFieldType SRCPanelExposedField::GetFieldType() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897427)

Комментарий исходника

```
Get this field's type.
```

<a id="sym-897478"></a>

## SRCPanelExposedField::GetBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 76 · prototype

```
void SRCPanelExposedField::GetBoundObjects(TSet<UObject * > & OutBoundObjects) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897440)

Комментарий исходника

```
Returns this widget's underlying objects.
```

<a id="sym-897479"></a>

## SRCPanelExposedField::GetOwnerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 79 · prototype

```
FText SRCPanelExposedField::GetOwnerDisplayName() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897423)

Комментарий исходника

```
Get the owner display name of this field
```

<a id="sym-897480"></a>

## SRCPanelExposedField::GetOwnerPathName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 82 · prototype

```
FName SRCPanelExposedField::GetOwnerPathName() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897424)

Комментарий исходника

```
Get the owner path name of this field
```

<a id="sym-897481"></a>

## SRCPanelExposedField::CreateEntityWidgetInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 86 · prototype

```
FMakeNodeWidgetArgs SRCPanelExposedField::CreateEntityWidgetInternal(TSharedPtr<SWidget> ValueWidget,TSharedPtr<SWidget> ResetWidget=SNullWidget::NullWidget,const FText & OptionalWarningMessage=FText::GetEmpty (),TSharedRef<SWidget> EditConditionWidget=SNullWidget::NullWidget)
```

[Разбор связанной реализации](symbols-0898.md#sym-897425)

Комментарий исходника

```
Returns populated args to display this widget.
```

<a id="sym-897482"></a>

## SRCPanelExposedField::ConstructWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 90 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897441)

Комментарий исходника

```
Construct a property widget.
```

<a id="sym-897483"></a>

## SRCPanelExposedField::MakeFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 92 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::MakeFieldWidget(const TSharedRef<SWidget> & InWidget,const TSharedRef<SWidget> & EditConditionWidget=SNullWidget::NullWidget)
```

[Разбор связанной реализации](symbols-0898.md#sym-897444)

Комментарий исходника

```
Create the wrapper around the field value widget.
```

<a id="sym-897484"></a>

## SRCPanelExposedField::ConstructPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 94 · prototype

```
void SRCPanelExposedField::ConstructPropertyWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897445)

Комментарий исходника

```
Construct this field widget as a property widget.
```

<a id="sym-897485"></a>

## SRCPanelExposedField::ConstructFunctionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 96 · prototype

```
void SRCPanelExposedField::ConstructFunctionWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897446)

Комментарий исходника

```
Construct this field widget as a function widget.
```

<a id="sym-897486"></a>

## SRCPanelExposedField::ConstructResetToDefaultWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 98 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructResetToDefaultWidget(UObject * InObject,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0898.md#sym-897447)

Комментарий исходника

```
Construct the ResetToDefault Widget that can have CustomReset for certain Property (Right now only Light Intensity)
```

<a id="sym-897487"></a>

## SRCPanelExposedField::ConstructCallFunctionButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 104 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::ConstructCallFunctionButton(bool bIsEnabled=true)
```

[Разбор связанной реализации](symbols-0898.md#sym-897450)

Комментарий исходника

```
Construct a call function button
@param bIsEnabled Whether the button should be clickable or not.
@return The constructed widget.
```

<a id="sym-897488"></a>

## SRCPanelExposedField::OnClickFunctionButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 106 · prototype

```
FReply SRCPanelExposedField::OnClickFunctionButton()
```

[Разбор связанной реализации](symbols-0898.md#sym-897451)

Комментарий исходника

```
Handles calling an exposed function.
```

<a id="sym-897489"></a>

## SRCPanelExposedField::GetPropertyIdText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 109 · prototype

```
FText SRCPanelExposedField::GetPropertyIdText()
```

[Разбор связанной реализации](symbols-0898.md#sym-897452)

Комментарий исходника

```
Return the text to be displayed in the PropertyId column
```

<a id="sym-897490"></a>

## SRCPanelExposedField::OnPropertyIdTextCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 111 · prototype

```
void SRCPanelExposedField::OnPropertyIdTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0898.md#sym-897453)

Комментарий исходника

```
Handles committing a property id label.
```

<a id="sym-897491"></a>

## SRCPanelExposedField::CreateInUseWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 114 · prototype

```
TSharedRef<SWidget> SRCPanelExposedField::CreateInUseWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897454)

Комментарий исходника

```
Creates a widget which says whether this field is bound to a controller.
```

<a id="sym-897492"></a>

## SRCPanelExposedField::GetBoundCount

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 117 · prototype

```
int32 SRCPanelExposedField::GetBoundCount() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897458)

Комментарий исходника

```
Returns the number of behaviors bound to this field.
```

<a id="sym-897493"></a>

## SRCPanelFieldChildNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 140 · function

```
SRCPanelFieldChildNode::SLATE_BEGIN_ARGS(SRCPanelFieldChildNode)
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-897494"></a>

## SRCPanelFieldChildNode::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 142 · prototype

```
SRCPanelFieldChildNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-897495"></a>

## SRCPanelFieldChildNode::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 145 · function

```
void SRCPanelFieldChildNode::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

Возвращает результат OutChildren.Append с аргументами ChildrenNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает OutChildren.Append(ChildrenNodes)
```

<a id="sym-897496"></a>

## SRCPanelFieldChildNode::GetRCId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 146 · function

```
FGuid SRCPanelFieldChildNode::GetRCId() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает FGuid()
```

<a id="sym-897497"></a>

## SRCPanelFieldChildNode::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelExposedField.h, строка 147 · function

```
ENodeType SRCPanelFieldChildNode::GetRCType() const
```

AST · строки 147–147

```
147 Возвращает SRCPanelTreeNode::FieldChild
```

<a id="sym-897498"></a>

## SRCPanelGroup::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 25 · function

```
void SRCPanelGroup::Tick(const FGeometry &,const double,const float)
```

AST · строки 25–35

```
27 Если (bNeedsRename)
29   Если (NameTextBox)
31     Вызывает NameTextBox->EnterEditingMode()
33   Записывает в bNeedsRename значение false
```

<a id="sym-897499"></a>

## SRCPanelGroup::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 37 · function

```
void SRCPanelGroup::Construct(const FArguments & InArgs,URemoteControlPreset * InPreset,FRCColumnSizeData InColumnSizeData)
```

AST · строки 37–124

```
39 Записывает в CommandList значение MakeShared<FUICommandList>()
41 Если (InArgs._CommandList.IsValid())
43   Вызывает CommandList->Append(InArgs._CommandList.ToSharedRef())
46 Записывает в Preset значение InPreset
48 Записывает в Id значение InArgs._Id
49 Записывает в Name значение InArgs._Name
50 Записывает в Nodes значение InArgs._Children
51 Записывает в ColumnSizeData значение MoveTemp(InColumnSizeData)
53 Записывает в OnFieldDropEvent значение InArgs._OnFieldDropEvent
54 Записывает в OnGetGroupId значение InArgs._OnGetGroupId
55 Записывает в OnDeleteGroup значение InArgs._OnDeleteGroup
56 Записывает в bLiveMode значение InArgs._LiveMode
58 Объявляет — TSharedRef<SWidget> LeftColumn = SNew(SHorizontalBox) // Color band + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(0.f, 0.f, 2.f, 0.f) .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SRCPanelGroup::GetGroupColor) ] // Drag and drop handle + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(0.f, 4.f) .AutoWidth() [ SNew(SBox) .Padding(2.f, 0.f) .Visibility(this, &SRCPanelGroup::GetVisibilityAccordingToLiveMode, EVisibility::Collapsed) [ SNew(SRCPanelDragHandle<FFieldGroupDragDropOp>, Id) .Widget(SharedThis(this)) ] ] + SHorizontalBox::Slot() // Group name .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(6.f, 4.f) .AutoWidth() [ SAssignNew(NameTextBox, SInlineEditableTextBlock) .ColorAndOpacity(this, &SRCPanelGroup::GetGroupNameTextColor) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .Text(FText::FromName(Name)) .OnTextCommitted(this, &SRCPanelGroup::OnLabelCommitted) .OnVerifyTextChanged(this, &SRCPanelGroup::OnVerifyItemLabelChanged) .IsReadOnly_Lambda([this]() { return bLiveMode.Get(); }) ];
102 Операция — ChildSlot [ SNew(SBorder) .Padding(0.f) .BorderImage(this, &SRCPanelGroup::GetBorderImage) .VAlign(VAlign_Fill) [ SNew(SBox) .HeightOverride(32.f) [ SNew(SDropTarget) .VerticalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.VerticalDash")) .HorizontalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.HorizontalDash")) .OnDropped_Lambda([this](const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent) { return OnFieldDropGroup(InDragDropEvent.GetOperation(), nullptr); }) .OnAllowDrop(this, &SRCPanelGroup::OnAllowDropFromOtherGroup) .OnIsRecognized(this, &SRCPanelGroup::OnAllowDropFromOtherGroup) [ LeftColumn ] ] ] ]
```

<a id="sym-897500"></a>

## SRCPanelGroup::Construct::__anonc712a4fa0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 99 · function

```
SRCPanelGroup::Construct::__anonc712a4fa0102()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает bLiveMode.Get()
```

<a id="sym-897501"></a>

## SRCPanelGroup::Construct::__anonc712a4fa0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 115 · function

```
SRCPanelGroup::Construct::__anonc712a4fa0202(const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this]
115 Возвращает OnFieldDropGroup(InDragDropEvent.GetOperation(), nullptr)
```

<a id="sym-897502"></a>

## SRCPanelGroup::GetGroupName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 126 · function

```
FName SRCPanelGroup::GetGroupName() const
```

AST · строки 126–129

```
128 Возвращает Name
```

<a id="sym-897503"></a>

## SRCPanelGroup::SetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 131 · function

```
void SRCPanelGroup::SetName(FName InName)
```

AST · строки 131–135

```
133 Записывает в Name значение InName
134 Вызывает NameTextBox->SetText(FText::FromName(Name))
```

<a id="sym-897504"></a>

## SRCPanelGroup::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 137 · function

```
void SRCPanelGroup::EnterRenameMode()
```

Выполняет присваивание bNeedsRename из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bNeedsRename значение true
```

<a id="sym-897505"></a>

## SRCPanelGroup::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 142 · function

```
void SRCPanelGroup::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами Nodes. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает OutChildren.Append(Nodes)
```

<a id="sym-897506"></a>

## SRCPanelGroup::GetContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 147 · function

```
TSharedPtr<SWidget> SRCPanelGroup::GetContextMenu()
```

AST · строки 147–159

```
149 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection*/true, CommandList);
151 Вызывает MenuBuilder.BeginSection("Common")
153 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().RenameEntity, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Rename")))
154 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().DeleteEntity, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Delete")))
156 Вызывает MenuBuilder.EndSection()
158 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-897507"></a>

## SRCPanelGroup::GetRCId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 161 · function

```
FGuid SRCPanelGroup::GetRCId() const
```

AST · строки 161–164

```
163 Возвращает Id
```

<a id="sym-897508"></a>

## SRCPanelGroup::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 166 · function

```
SRCPanelTreeNode::ENodeType SRCPanelGroup::GetRCType() const
```

AST · строки 166–169

```
168 Возвращает SRCPanelTreeNode::Group
```

<a id="sym-897509"></a>

## SRCPanelGroup::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 171 · function

```
FReply SRCPanelGroup::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 171–181

```
173 Вызывает check(Preset.IsValid())
175 Если (Preset->Layout.IsDefaultGroup(Id))
177   Возвращает SCompoundWidget::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
180 Возвращает SRCPanelTreeNode::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-897510"></a>

## SRCPanelGroup::OnFieldDropGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 183 · function

```
FReply SRCPanelGroup::OnFieldDropGroup(const FDragDropEvent & Event,TSharedPtr<SRCPanelTreeNode> TargetField)
```

AST · строки 183–190

```
185 Если (const TSharedPtr<FExposedEntityDragDrop> DragDropOp = Event.GetOperationAs<FExposedEntityDragDrop>())
187   Возвращает OnFieldDropGroup(DragDropOp, TargetField)
189 Возвращает FReply::Unhandled()
```

<a id="sym-897511"></a>

## SRCPanelGroup::OnFieldDropGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 192 · function

```
FReply SRCPanelGroup::OnFieldDropGroup(TSharedPtr<FDragDropOperation> DragDropOperation,TSharedPtr<SRCPanelTreeNode> TargetField)
```

AST · строки 192–207

```
194 Если (DragDropOperation)
196   Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>() && OnFieldDropEvent.IsBound())
198     Возвращает OnFieldDropEvent.Execute(DragDropOperation, TargetField, StaticCastSharedRef<SRCPanelGroup>(AsShared()))
200   Иначе
200     Если (DragDropOperation->IsOfType<FFieldGroupDragDropOp>() && OnFieldDropEvent.IsBound())
202       Возвращает OnFieldDropEvent.Execute(DragDropOperation, nullptr, StaticCastSharedRef<SRCPanelGroup>(AsShared()))
206 Возвращает FReply::Unhandled()
```

<a id="sym-897512"></a>

## SRCPanelGroup::OnAllowDropFromOtherGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 209 · function

```
bool SRCPanelGroup::OnAllowDropFromOtherGroup(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 209–237

```
211 Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>())
213   Если (TSharedPtr<FExposedEntityDragDrop> DragDropOp = StaticCastSharedPtr<FExposedEntityDragDrop>(DragDropOperation))
215     Если (OnGetGroupId.IsBound())
217       Перебор — for (FGuid SelectedId : DragDropOp->GetSelectedFieldsId())
219         Объявляет — const FGuid OriginGroupId = OnGetGroupId.Execute(SelectedId);
220         Если (OriginGroupId != Id)
222           Возвращает true
228 Иначе
228   Если (DragDropOperation->IsOfType<FFieldGroupDragDropOp>())
230     Если (TSharedPtr<FFieldGroupDragDropOp> DragDropOp = StaticCastSharedPtr<FFieldGroupDragDropOp>(DragDropOperation))
232       Возвращает DragDropOp->GetGroupId() != Id
236 Возвращает false
```

<a id="sym-897513"></a>

## SRCPanelGroup::HandleDeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 239 · function

```
FReply SRCPanelGroup::HandleDeleteGroup()
```

AST · строки 239–243

```
241 Вызывает OnDeleteGroup.ExecuteIfBound(Id)
242 Возвращает FReply::Handled()
```

<a id="sym-897514"></a>

## SRCPanelGroup::GetGroupNameTextColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 245 · function

```
FSlateColor SRCPanelGroup::GetGroupNameTextColor() const
```

Возвращает результат FLinearColor с аргументами 1, 1, 1, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FLinearColor(1, 1, 1, 0.7f)
```

<a id="sym-897515"></a>

## SRCPanelGroup::GetBorderImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 250 · function

```
const FSlateBrush * SRCPanelGroup::GetBorderImage() const
```

AST · строки 250–253

```
252 Возвращает FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.TransparentBorder")
```

<a id="sym-897516"></a>

## SRCPanelGroup::GetVisibilityAccordingToLiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 255 · function

```
EVisibility SRCPanelGroup::GetVisibilityAccordingToLiveMode(EVisibility NonEditModeVisibility) const
```

AST · строки 255–258

```
257 Возвращает !bLiveMode.Get() ? EVisibility::Visible : NonEditModeVisibility
```

<a id="sym-897517"></a>

## SRCPanelGroup::OnVerifyItemLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 260 · function

```
bool SRCPanelGroup::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 260–272

```
262 Вызывает check(Preset.IsValid())
263 Объявляет — FName TentativeName = FName(*InLabel.ToString());
264 Если (TentativeName != Name && !!Preset->Layout.GetGroupByName(TentativeName))
266   Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyExists", "This name already exists.")
267   Вызывает IRemoteControlModule::BroadcastError(OutErrorMessage.ToString())
268   Возвращает false
271 Возвращает true
```

<a id="sym-897518"></a>

## SRCPanelGroup::OnLabelCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 274 · function

```
void SRCPanelGroup::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 274–280

```
276 Вызывает check(Preset.IsValid())
277 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameGroup", "Rename Group"));
278 Вызывает Preset->Modify()
279 Вызывает Preset->Layout.RenameGroup(Id, FName(*InLabel.ToString()))
```

<a id="sym-897519"></a>

## SRCPanelGroup::GetGroupColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.cpp, строка 282 · function

```
FSlateColor SRCPanelGroup::GetGroupColor() const
```

AST · строки 282–287

```
284 Возвращает Preset.IsValid() ? Preset->Layout.GetTagColor(Id) : FLinearColor::White
```

<a id="sym-897520"></a>

## SRCPanelGroup::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 31 · prototype

```
SRCPanelGroup::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnFieldDropEvent,const TSharedPtr<FDragDropOperation> &,const TSharedPtr<SRCPanelTreeNode> &,const TSharedPtr<SRCPanelTreeNode> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnFieldDropEvent,const TSharedPtr<FDragDropOperation> &,const TSharedPtr<SRCPanelTreeNode> &,const TSharedPtr<SRCPanelTreeNode> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-897521"></a>

## SRCPanelGroup::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 32 · prototype

```
SRCPanelGroup::DECLARE_DELEGATE_RetVal_OneParam(FGuid,FOnGetGroupId,const FGuid &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FGuid,FOnGetGroupId,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-897522"></a>

## SRCPanelGroup::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 33 · prototype

```
SRCPanelGroup::DECLARE_DELEGATE_OneParam(FOnDeleteGroup,const FGuid &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteGroup,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897523"></a>

## SRCPanelGroup::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 35 · function

```
SRCPanelGroup::SLATE_BEGIN_ARGS(SRCPanelGroup)
```

AST · строки 35–37

```
36 Инициализирует — : _LiveMode(false)
37 Пустое тело функции.
```

<a id="sym-897524"></a>

## SRCPanelGroup::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 38 · prototype

```
SRCPanelGroup::SLATE_ARGUMENT(FGuid,Id)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-897525"></a>

## SRCPanelGroup::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 49 · prototype

```
void SRCPanelGroup::Construct(const FArguments & InArgs,URemoteControlPreset * InPreset,FRCColumnSizeData IInColumnSizeData)
```

[Разбор связанной реализации](symbols-0898.md#sym-897499)

<a id="sym-897526"></a>

## SRCPanelGroup::GetGroupName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 52 · prototype

```
FName SRCPanelGroup::GetGroupName() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897502)

Комментарий исходника

```
Get this group's name.
```

<a id="sym-897527"></a>

## SRCPanelGroup::SetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 55 · prototype

```
void SRCPanelGroup::SetName(FName InName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897503)

Комментарий исходника

```
Set this widget's name.
```

<a id="sym-897528"></a>

## SRCPanelGroup::GetNodes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 58 · function

```
TArray<TSharedPtr<SRCPanelTreeNode>> & SRCPanelGroup::GetNodes()
```

Границы Ctags · строки 58–58

```
58 Возвращает Nodes
```

<a id="sym-897529"></a>

## SRCPanelGroup::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 61 · prototype

```
void SRCPanelGroup::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0898.md#sym-897504)

Комментарий исходника

```
Make the group name's text box editable.
```

<a id="sym-897530"></a>

## SRCPanelGroup::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 64 · prototype

```
void SRCPanelGroup::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897505)

Комментарий исходника

```
~ SRCPanelTreeNode Interface
```

<a id="sym-897531"></a>

## SRCPanelGroup::GetContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 65 · prototype

```
TSharedPtr<SWidget> SRCPanelGroup::GetContextMenu()
```

[Разбор связанной реализации](symbols-0898.md#sym-897506)

<a id="sym-897532"></a>

## SRCPanelGroup::GetRCId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 66 · prototype

```
FGuid SRCPanelGroup::GetRCId() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897507)

<a id="sym-897533"></a>

## SRCPanelGroup::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 67 · prototype

```
ENodeType SRCPanelGroup::GetRCType() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897508)

<a id="sym-897534"></a>

## SRCPanelGroup::OnMouseButtonDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 68 · prototype

```
FReply SRCPanelGroup::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897509)

<a id="sym-897535"></a>

## SRCPanelGroup::OnFieldDropGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 72 · prototype

```
FReply SRCPanelGroup::OnFieldDropGroup(const FDragDropEvent & Event,TSharedPtr<SRCPanelTreeNode> TargetField)
```

[Разбор связанной реализации](symbols-0898.md#sym-897510)

Комментарий исходника

```
~ Handle drag/drop events
```

<a id="sym-897536"></a>

## SRCPanelGroup::OnFieldDropGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 73 · prototype

```
FReply SRCPanelGroup::OnFieldDropGroup(TSharedPtr<FDragDropOperation> DragDropOperation,TSharedPtr<SRCPanelTreeNode> TargetField)
```

[Разбор связанной реализации](symbols-0898.md#sym-897511)

<a id="sym-897537"></a>

## SRCPanelGroup::OnAllowDropFromOtherGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 74 · prototype

```
bool SRCPanelGroup::OnAllowDropFromOtherGroup(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0898.md#sym-897512)

<a id="sym-897538"></a>

## SRCPanelGroup::HandleDeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 77 · prototype

```
FReply SRCPanelGroup::HandleDeleteGroup()
```

[Разбор связанной реализации](symbols-0898.md#sym-897513)

Комментарий исходника

```
Handles group deletion
```

<a id="sym-897539"></a>

## SRCPanelGroup::GetGroupNameTextColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 79 · prototype

```
FSlateColor SRCPanelGroup::GetGroupNameTextColor() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897514)

Комментарий исходника

```
Returns group name's text color according to the current selection.
```

<a id="sym-897540"></a>

## SRCPanelGroup::GetBorderImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 81 · prototype

```
const FSlateBrush * SRCPanelGroup::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897515)

Комментарий исходника

```
Get the border image according to the current selection.
```

<a id="sym-897541"></a>

## SRCPanelGroup::GetVisibilityAccordingToLiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 83 · prototype

```
EVisibility SRCPanelGroup::GetVisibilityAccordingToLiveMode(EVisibility DefaultHiddenVisibility) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897516)

Комментарий исходника

```
Get the visibility according to the panel's current mode.
```

<a id="sym-897542"></a>

## SRCPanelGroup::OnVerifyItemLabelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 85 · prototype

```
bool SRCPanelGroup::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0898.md#sym-897517)

<a id="sym-897543"></a>

## SRCPanelGroup::OnLabelCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 87 · prototype

```
void SRCPanelGroup::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0898.md#sym-897518)

<a id="sym-897544"></a>

## SRCPanelGroup::GetGroupColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 89 · prototype

```
FSlateColor SRCPanelGroup::GetGroupColor() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897519)

<a id="sym-897545"></a>

## FFieldGroupDragDropOp::FFieldGroupDragDropOp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 124 · function

```
FFieldGroupDragDropOp::FFieldGroupDragDropOp(TSharedPtr<SRCPanelGroup> InWidget,FGuid InId)
```

AST · строки 124–136

```
125 Инициализирует — : Id(MoveTemp(InId))
127 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
129 Записывает в DecoratorWidget значение SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ InWidget.ToSharedRef() ]
```

<a id="sym-897546"></a>

## FFieldGroupDragDropOp::GetGroupId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 138 · function

```
FGuid FFieldGroupDragDropOp::GetGroupId() const
```

AST · строки 138–141

```
140 Возвращает Id
```

<a id="sym-897547"></a>

## FFieldGroupDragDropOp::OnDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 143 · function

```
void FFieldGroupDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

Передаёт управление FDecoratedDragDropOp::OnDrop с аргументами bDropWasHandled, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-897548"></a>

## FFieldGroupDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFieldGroup.h, строка 148 · function

```
TSharedPtr<SWidget> FFieldGroupDragDropOp::GetDefaultDecorator() const
```

AST · строки 148–151

```
150 Возвращает DecoratorWidget
```

<a id="sym-897549"></a>

## FRCFunctionPickerTreeNode::~FRCFunctionPickerTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 29 · prototype

```
FRCFunctionPickerTreeNode::~FRCFunctionPickerTreeNode()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-897550"></a>

## FRCFunctionPickerTreeNode::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 30 · prototype

```
FText FRCFunctionPickerTreeNode::GetName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-897551"></a>

## FRCFunctionPickerTreeNode::IsFunctionNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 31 · prototype

```
bool FRCFunctionPickerTreeNode::IsFunctionNode() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-897552"></a>

## FRCFunctionPickerTreeNode::GetObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 32 · prototype

```
UObject * FRCFunctionPickerTreeNode::GetObject() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-897553"></a>

## FRCFunctionPickerTreeNode::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 33 · prototype

```
UFunction * FRCFunctionPickerTreeNode::GetFunction() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-897554"></a>

## FRCFunctionPickerTreeNode::GetChildNodes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 34 · prototype

```
void FRCFunctionPickerTreeNode::GetChildNodes(TArray<TSharedPtr<FRCFunctionPickerTreeNode>> & OutNodes) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-897555"></a>

## FunctionPickerUtils::GetExposableFunctions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 40 · function

```
TArray<UFunction * > FunctionPickerUtils::GetExposableFunctions(UClass * Class)
```

AST · строки 40–96

```
42 Объявляет — auto FunctionFilter = [](const UFunction* TestFunction) { return !TestFunction->HasAnyFunctionFlags(FUNC_Delegate | FUNC_MulticastDelegate) && (TestFunction->HasAnyFunctionFlags(FUNC_Public) || TestFunction->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_Event | FUNC_BlueprintEvent)); };
48 Объявляет — auto CategoryFilter = [] (const UFunction* TestFunction) { static TSet<FString> CategoriesDenyList = { TEXT("Replication"), TEXT("Tick"), TEXT("Rendering"), TEXT("Cooking"), TEXT("Material Parameters"), TEXT("HLOD"), TEXT("Collision"), TEXT("Input"), TEXT("Utilities")}; static const FName CategoryName("Category"); const FString& Category = TestFunction->GetMetaData(CategoryName); const bool bCanHaveEmptyCategory = TestFunction->HasAnyFunctionFlags(FUNC_BlueprintEvent); const bool bIsValid = (bCanHaveEmptyCategory || Category.Len() != 0) && !CategoriesDenyList.Contains(Category); return bIsValid; };
70 Объявляет — auto NameFilter = [](const UFunction* TestFunction) { static TSet<FName> NamesDenyList = { "ExecuteUbergraph", "ReceiveTick", "Destroyed", "UserConstructionScript"}; return !NamesDenyList.Contains(TestFunction->GetFName()); };
81 Объявляет — TArray<UFunction*> ExposableFunctions;
83 Цикл — for (TFieldIterator<UFunction> FunctionIter(Class, EFieldIteratorFlags::IncludeSuper); FunctionIter; ++FunctionIter)
85   Объявляет — UFunction* TestFunction = *FunctionIter;
86   Если (FunctionFilter(TestFunction) && CategoryFilter(TestFunction) && NameFilter(TestFunction))
88     Если (!ExposableFunctions.FindByPredicate([FunctionName = TestFunction->GetFName()](const UFunction* Func) { return Func->GetFName() == FunctionName; }))
90       Вызывает ExposableFunctions.Add(*FunctionIter)
95 Возвращает ExposableFunctions
```

<a id="sym-897556"></a>

## FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 43 · function

```
FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0102(const UFunction* TestFunction)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — []
44 Возвращает !TestFunction->HasAnyFunctionFlags(FUNC_Delegate | FUNC_MulticastDelegate) && (TestFunction->HasAnyFunctionFlags(FUNC_Public) || TestFunction->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_Event | FUNC_BlueprintEvent))
```

<a id="sym-897557"></a>

## FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 49 · function

```
FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0202(const UFunction* TestFunction)
```

Лямбда AST · строки 49–68

```
48 Захват лямбды — []
50 Объявляет — static TSet<FString> CategoriesDenyList = { TEXT("Replication"), TEXT("Tick"), TEXT("Rendering"), TEXT("Cooking"), TEXT("Material Parameters"), TEXT("HLOD"), TEXT("Collision"), TEXT("Input"), TEXT("Utilities")};
61 Объявляет — static const FName CategoryName("Category");
62 Объявляет — const FString& Category = TestFunction->GetMetaData(CategoryName);
63 Объявляет — const bool bCanHaveEmptyCategory = TestFunction->HasAnyFunctionFlags(FUNC_BlueprintEvent);
64 Объявляет — const bool bIsValid = (bCanHaveEmptyCategory || Category.Len() != 0) && !CategoriesDenyList.Contains(Category);
67 Возвращает bIsValid
```

<a id="sym-897558"></a>

## FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 71 · function

```
FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0302(const UFunction* TestFunction)
```

Лямбда AST · строки 71–79

```
70 Захват лямбды — []
72 Объявляет — static TSet<FName> NamesDenyList = { "ExecuteUbergraph", "ReceiveTick", "Destroyed", "UserConstructionScript"};
78 Возвращает !NamesDenyList.Contains(TestFunction->GetFName())
```

<a id="sym-897559"></a>

## FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 88 · function

```
FunctionPickerUtils::GetExposableFunctions::__anond589fa4d0402(const UFunction* Func)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [FunctionName = TestFunction->GetFName()]
88 Возвращает Func->GetFName() == FunctionName
```

<a id="sym-897560"></a>

## FunctionPickerUtils::FRCFunctionNode::FRCFunctionNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 103 · function

```
FunctionPickerUtils::FRCFunctionNode::FRCFunctionNode(UFunction * InFunction)
```

AST · строки 103–110

```
104 Инициализирует — : Function(InFunction)
106 Если (InFunction)
108   Записывает в Name значение Function->GetDisplayNameText()
```

<a id="sym-897561"></a>

## FunctionPickerUtils::FRCFunctionNode::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 113 · function

```
FText FunctionPickerUtils::FRCFunctionNode::GetName() const
```

AST · строки 113–113

```
113 Возвращает Name
```

<a id="sym-897562"></a>

## FunctionPickerUtils::FRCFunctionNode::IsFunctionNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 114 · function

```
bool FunctionPickerUtils::FRCFunctionNode::IsFunctionNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-897563"></a>

## FunctionPickerUtils::FRCFunctionNode::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 115 · function

```
UFunction * FunctionPickerUtils::FRCFunctionNode::GetFunction() const
```

Возвращает результат Function.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Function.Get()
```

<a id="sym-897564"></a>

## FunctionPickerUtils::FRCFunctionNode::GetObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 116 · function

```
UObject * FunctionPickerUtils::FRCFunctionNode::GetObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–116

```
116 Возвращает nullptr
```

<a id="sym-897565"></a>

## FunctionPickerUtils::FRCFunctionNode::GetChildNodes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 117 · function

```
void FunctionPickerUtils::FRCFunctionNode::GetChildNodes(TArray<TSharedPtr<FRCFunctionPickerTreeNode>> & OutNodes) const
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-897566"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::FRCFunctionNodeWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 129 · function

```
FunctionPickerUtils::FRCFunctionNodeWrapper::FRCFunctionNodeWrapper(TSharedPtr<FRCFunctionPickerTreeNode> InNode)
```

AST · строки 129–132

```
130 Инициализирует — : Node(InNode)
131 Пустое тело функции.
```

<a id="sym-897567"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 135 · function

```
FText FunctionPickerUtils::FRCFunctionNodeWrapper::GetName() const
```

AST · строки 135–135

```
135 Возвращает Node ? Node->GetName() : FText::GetEmpty()
```

<a id="sym-897568"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::IsFunctionNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 136 · function

```
bool FunctionPickerUtils::FRCFunctionNodeWrapper::IsFunctionNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-897569"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 137 · function

```
UFunction * FunctionPickerUtils::FRCFunctionNodeWrapper::GetFunction() const
```

AST · строки 137–137

```
137 Возвращает Node ? Node->GetFunction() : nullptr
```

<a id="sym-897570"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::GetObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 138 · function

```
UObject * FunctionPickerUtils::FRCFunctionNodeWrapper::GetObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-897571"></a>

## FunctionPickerUtils::FRCFunctionNodeWrapper::GetChildNodes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 139 · function

```
void FunctionPickerUtils::FRCFunctionNodeWrapper::GetChildNodes(TArray<TSharedPtr<FRCFunctionPickerTreeNode>> & OutNodes) const
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-897572"></a>

## FunctionPickerUtils::FRCObjectNode::FRCObjectNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 148 · function

```
FunctionPickerUtils::FRCObjectNode::FRCObjectNode(UObject * InObject,const TArray<TSharedPtr<FRCFunctionPickerTreeNode>> & InFunctionNodes)
```

AST · строки 148–177

```
149 Инициализирует — : WeakObject(InObject)
151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCObjectNode::FRCObjectNode())
153 Если (ensure(InObject && InObject->GetFName().IsValid() && InObject->GetFName() != NAME_None))
155   Объявляет — FString NameString;
157   Если (InObject->IsA<AActor>())
159     Записывает в NameString значение Cast<AActor>(InObject)->GetActorLabel()
161   Иначе
163     Записывает в NameString значение InObject->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || InObject->IsA<USubsystem>() ? InObject->GetClass()->GetName() : InObject->GetName()
164     Вызывает NameString.RemoveFromStart(DefaultPrefix, ESearchCase::CaseSensitive)
165     Вызывает NameString.RemoveFromEnd(CPostfix, ESearchCase::CaseSensitive)
168   Записывает в Name значение FText::FromString(NameString)
171   Вызывает ChildNodes.Reserve(InFunctionNodes.Num())
172   Перебор — for (const TSharedPtr<FRCFunctionPickerTreeNode>& FunctionNode : InFunctionNodes)
174     Вызывает ChildNodes.Add(MakeShared<FRCFunctionNodeWrapper>(FunctionNode))
```

<a id="sym-897573"></a>

## FunctionPickerUtils::FRCObjectNode::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 180 · function

```
FText FunctionPickerUtils::FRCObjectNode::GetName() const
```

AST · строки 180–180

```
180 Возвращает Name
```

<a id="sym-897574"></a>

## FunctionPickerUtils::FRCObjectNode::IsFunctionNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 181 · function

```
bool FunctionPickerUtils::FRCObjectNode::IsFunctionNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-897575"></a>

## FunctionPickerUtils::FRCObjectNode::GetObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 182 · function

```
UObject * FunctionPickerUtils::FRCObjectNode::GetObject() const
```

Возвращает результат WeakObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает WeakObject.Get()
```

<a id="sym-897576"></a>

## FunctionPickerUtils::FRCObjectNode::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 183 · function

```
UFunction * FunctionPickerUtils::FRCObjectNode::GetFunction() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 183–183

```
183 Возвращает nullptr
```

<a id="sym-897577"></a>

## FunctionPickerUtils::FRCObjectNode::GetChildNodes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 184 · function

```
void FunctionPickerUtils::FRCObjectNode::GetChildNodes(TArray<TSharedPtr<FRCFunctionPickerTreeNode>> & OutNodes) const
```

Передаёт управление OutNodes.Append с аргументами ChildNodes. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает OutNodes.Append(ChildNodes)
```

<a id="sym-897578"></a>

## SRCPanelFunctionPicker::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 200 · function

```
void SRCPanelFunctionPicker::Construct(const FArguments & InArgs)
```

AST · строки 200–244

```
202 Объявляет — using namespace FunctionPickerUtils;
204 Записывает в RemoteControlPanel значение InArgs._RemoteControlPanel
205 Записывает в ObjectClass значение InArgs._ObjectClass
206 Записывает в Label значение InArgs._Label
207 Записывает в bAllowDefaultObjects значение InArgs._AllowDefaultObjects
209 Объявляет — auto OnGetChildren = [] (TSharedPtr<FRCFunctionPickerTreeNode> Node, TArray<TSharedPtr<FRCFunctionPickerTreeNode>>& OutChildren) { Node->GetChildNodes(OutChildren); };
215 Записывает в OnSelectFunction значение InArgs._OnSelectFunction
216 Вызывает check(OnSelectFunction.IsBound())
218 Объявляет — static FText InvalidNameText = LOCTEXT("InvalidEntryText", "INVALID_ENTRY");
220 Операция — ChildSlot [ SNew(SBox) .WidthOverride(300.0f) .MaxDesiredHeight(200.0f) [ SAssignNew(ObjectsTreeView, SSearchableTreeView<TSharedPtr<FRCFunctionPickerTreeNode>>) .Items(&ObjectNodes) .OnGetChildren_Lambda(OnGetChildren) .OnGetDisplayName_Lambda([](TSharedPtr<FRCFunctionPickerTreeNode> InEntry) { return InEntry ? InEntry->GetName() : InvalidNameText; }) .IsSelectable_Lambda([](TSharedPtr<FRCFunctionPickerTreeNode> TreeNode) { return TreeNode ? TreeNode->IsFunctionNode() : false; }) .OnItemSelected_Lambda( [this] (TSharedPtr<FRCFunctionPickerTreeNode> TreeNode, TSharedPtr<FRCFunctionPickerTreeNode> ParentNode) { UObject* Owner = ParentNode->GetObject(); UFunction* Function = TreeNode->GetFunction(); if (Owner && Function) { OnSelectFunction.Execute(Owner, Function); FSlateApplication::Get().SetUserFocus(0, SharedThis(this)); } }) ] ]
```

<a id="sym-897579"></a>

## SRCPanelFunctionPicker::Construct::__anond589fa4d0502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 211 · function

```
SRCPanelFunctionPicker::Construct::__anond589fa4d0502(TSharedPtr<FRCFunctionPickerTreeNode> Node, TArray<TSharedPtr<FRCFunctionPickerTreeNode>>& OutChildren)
```

Лямбда AST · строки 211–213

```
209 Захват лямбды — []
212 Вызывает Node->GetChildNodes(OutChildren)
```

<a id="sym-897580"></a>

## SRCPanelFunctionPicker::Construct::__anond589fa4d0602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 229 · function

```
SRCPanelFunctionPicker::Construct::__anond589fa4d0602(TSharedPtr<FRCFunctionPickerTreeNode> InEntry)
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — []
229 Возвращает InEntry ? InEntry->GetName() : InvalidNameText
```

<a id="sym-897581"></a>

## SRCPanelFunctionPicker::Construct::__anond589fa4d0702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 230 · function

```
SRCPanelFunctionPicker::Construct::__anond589fa4d0702(TSharedPtr<FRCFunctionPickerTreeNode> TreeNode)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает TreeNode ? TreeNode->IsFunctionNode() : false
```

<a id="sym-897582"></a>

## SRCPanelFunctionPicker::Construct::__anond589fa4d0802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 233 · function

```
SRCPanelFunctionPicker::Construct::__anond589fa4d0802(TSharedPtr<FRCFunctionPickerTreeNode> TreeNode, TSharedPtr<FRCFunctionPickerTreeNode> ParentNode)
```

Лямбда AST · строки 233–241

```
232 Захват лямбды — [this]
234 Объявляет — UObject* Owner = ParentNode->GetObject();
235 Объявляет — UFunction* Function = TreeNode->GetFunction();
236 Если (Owner && Function)
238   Вызывает OnSelectFunction.Execute(Owner, Function)
239   Вызывает FSlateApplication::Get().SetUserFocus(0, SharedThis(this))
```

<a id="sym-897583"></a>

## SRCPanelFunctionPicker::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 246 · function

```
void SRCPanelFunctionPicker::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 246–257

```
248 Вызывает SWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
250 Объявляет — constexpr double MinimumTimeToSwitchFocus = 0.2;
251 Если (LastTimeSinceTick != 0.0 && InCurrentTime - LastTimeSinceTick > MinimumTimeToSwitchFocus)
253   Вызывает ObjectsTreeView->Focus()
256 Записывает в LastTimeSinceTick значение InCurrentTime
```

<a id="sym-897584"></a>

## SRCPanelFunctionPicker::OnFocusReceived

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 259 · function

```
FReply SRCPanelFunctionPicker::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 259–268

```
261 Если (InFocusEvent.GetCause() == EFocusCause::Navigation)
263   Вызывает ObjectsTreeView->Focus()
264   Возвращает FReply::Handled()
267 Возвращает FReply::Unhandled()
```

<a id="sym-897585"></a>

## SRCPanelFunctionPicker::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 270 · function

```
void SRCPanelFunctionPicker::Refresh()
```

AST · строки 270–360

```
272 Объявляет — using namespace FunctionPickerUtils;
274 Вызывает ObjectNodes.Reset()
276 Объявляет — auto Filter = [this](UObject* Object) { UClass* TestObjectClass = Object->GetClass(); FName ClassName = TestObjectClass->GetFName(); return TestObjectClass != UObject::StaticClass() && ClassName.IsValid() && ClassName != NAME_None && !TestObjectClass->HasAllClassFlags(CLASS_NewerVersionExists | CLASS_CompiledFromBlueprint) && !TestObjectClass->GetName().Contains(TEXT("SKEL"), ESearchCase::CaseSensitive) && !bAllowDefaultObjects ? Object != TestObjectClass->GetDefaultObject() : true; };
289 Объявляет — UClass* Class = ObjectClass.Get();
290 Если (!Class)
292   Записывает в Class значение UObject::StaticClass()
295 Объявляет — TMap<UClass*, TArray<TSharedPtr<FRCFunctionPickerTreeNode>>> CachedNodesPerClass;
297 Объявляет — auto MakeNode = [this, Filter, &CachedNodesPerClass](UObject* Object) { TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelFunctionPicker::MakeNode); if (Filter(Object)) { if (TArray<TSharedPtr<FRCFunctionPickerTreeNode>>* FunctionNodes = CachedNodesPerClass.Find(Object->GetClass())) { if (FunctionNodes->Num()) { ObjectNodes.Add(MakeShared<FRCObjectNode>(Object, *FunctionNodes)); } return; } TArray<UFunction*> Functions = GetExposableFunctions(Object->GetClass()); TArray<TSharedPtr<FRCFunctionPickerTreeNode>> FunctionNodes; FunctionNodes.Reserve(Functions.Num()); for (UFunction* Function : Functions) { FunctionNodes.Add(MakeShared<FRCFunctionNode>(Function)); } CachedNodesPerClass.Add(Object->GetClass(), FunctionNodes); if (FunctionNodes.Num()) { ObjectNodes.Add(MakeShared<FRCObjectNode>(Object, FunctionNodes)); } } };
331 Если (Class->IsChildOf(AActor::StaticClass()) && GEditor)
333   Объявляет — TArray<AActor*> ActorList;
334   Объявляет — constexpr bool bIgnorePIE = false;
337   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelFunctionPicker::GetAllActorsOfClass)
338   Вызывает UGameplayStatics::GetAllActorsOfClass(GetWorld(bIgnorePIE), Class, ActorList)
341   Вызывает ObjectNodes.Reserve(ActorList.Num())
343   Перебор — for (AActor* Actor : ActorList)
345     Вызывает MakeNode(Actor)
348 Иначе
350   Цикл — for (auto It = FUnsafeObjectIterator(Class, EObjectFlags::RF_NoFlags); It; ++It)
352     Вызывает MakeNode(*It)
356 Если (ObjectsTreeView)
358   Вызывает ObjectsTreeView->Refresh()
```

<a id="sym-897586"></a>

## SRCPanelFunctionPicker::Refresh::__anond589fa4d0902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 277 · function

```
SRCPanelFunctionPicker::Refresh::__anond589fa4d0902(UObject* Object)
```

Лямбда AST · строки 277–287

```
276 Захват лямбды — [this]
278 Объявляет — UClass* TestObjectClass = Object->GetClass();
279 Объявляет — FName ClassName = TestObjectClass->GetFName();
281 Возвращает TestObjectClass != UObject::StaticClass() && ClassName.IsValid() && ClassName != NAME_None && !TestObjectClass->HasAllClassFlags(CLASS_NewerVersionExists | CLASS_CompiledFromBlueprint) && !TestObjectClass->GetName().Contains(TEXT("SKEL"), ESearchCase::CaseSensitive) && !bAllowDefaultObjects ? Object != TestObjectClass->GetDefaultObject() : true
```

<a id="sym-897587"></a>

## SRCPanelFunctionPicker::Refresh::__anond589fa4d0a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 298 · function

```
SRCPanelFunctionPicker::Refresh::__anond589fa4d0a02(UObject* Object)
```

Лямбда AST · строки 298–327

```
297 Захват лямбды — [this, Filter, &CachedNodesPerClass]
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRCPanelFunctionPicker::MakeNode)
300 Если (Filter(Object))
302   Если (TArray<TSharedPtr<FRCFunctionPickerTreeNode>>* FunctionNodes = CachedNodesPerClass.Find(Object->GetClass()))
304     Если (FunctionNodes->Num())
306       Вызывает ObjectNodes.Add(MakeShared<FRCObjectNode>(Object, *FunctionNodes))
308     Завершает вызов без значения
312   Объявляет — TArray<UFunction*> Functions = GetExposableFunctions(Object->GetClass());
313   Объявляет — TArray<TSharedPtr<FRCFunctionPickerTreeNode>> FunctionNodes;
314   Вызывает FunctionNodes.Reserve(Functions.Num())
315   Перебор — for (UFunction* Function : Functions)
317     Вызывает FunctionNodes.Add(MakeShared<FRCFunctionNode>(Function))
320   Вызывает CachedNodesPerClass.Add(Object->GetClass(), FunctionNodes)
322   Если (FunctionNodes.Num())
324     Вызывает ObjectNodes.Add(MakeShared<FRCObjectNode>(Object, FunctionNodes))
```

<a id="sym-897588"></a>

## SRCPanelFunctionPicker::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.cpp, строка 362 · function

```
UWorld * SRCPanelFunctionPicker::GetWorld(bool bIgnorePIE) const
```

AST · строки 362–372

```
364 Объявляет — TSharedPtr<SRemoteControlPanel> RCP = RemoteControlPanel.Pin();
366 Если (RCP.IsValid())
368   Возвращает URemoteControlPreset::GetWorld(RCP->GetPreset(), !bIgnorePIE)
371 Возвращает URemoteControlPreset::GetWorld(nullptr, !bIgnorePIE)
```

<a id="sym-897589"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 7 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSelectFunction,UObject *,UFunction *)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectFunction,UObject *,UFunction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-897590"></a>

## SRCPanelFunctionPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 18 · function

```
SRCPanelFunctionPicker::SLATE_BEGIN_ARGS(SRCPanelFunctionPicker)
```

AST · строки 18–20

```
19 Инициализирует — : _AllowDefaultObjects(false)
20 Пустое тело функции.
```

<a id="sym-897591"></a>

## SRCPanelFunctionPicker::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 21 · prototype

```
SRCPanelFunctionPicker::SLATE_EVENT(FOnSelectFunction,OnSelectFunction)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-897592"></a>

## SRCPanelFunctionPicker::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 31 · prototype

```
void SRCPanelFunctionPicker::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0898.md#sym-897583)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-897593"></a>

## SRCPanelFunctionPicker::OnFocusReceived

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 34 · prototype

```
FReply SRCPanelFunctionPicker::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897584)

<a id="sym-897594"></a>

## SRCPanelFunctionPicker::SupportsKeyboardFocus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 35 · function

```
bool SRCPanelFunctionPicker::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-897595"></a>

## SRCPanelFunctionPicker::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 41 · prototype

```
void SRCPanelFunctionPicker::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897585)

Комментарий исходника

```
Regenerate the list of functions.
```

<a id="sym-897596"></a>

## SRCPanelFunctionPicker::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelFunctionPicker.h, строка 61 · prototype

```
UWorld * SRCPanelFunctionPicker::GetWorld(bool bIgnorePIE=false) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897588)

Комментарий исходника

```
Checks the remote control panel to get a reference to the preset world.
```

<a id="sym-897597"></a>

## SRCPanelPerPresetProtocolSettings::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 15 · function

```
void SRCPanelPerPresetProtocolSettings::Construct(const FArguments & InArgs,TWeakObjectPtr<URemoteControlPreset> InPreset)
```

AST · строки 15–34

```
17 Записывает в WeakPreset значение InPreset
19 Вызывает SetupCommandList()
21 Операция — ChildSlot [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HasDownArrow(false) .OnGetMenuContent(this, &SRCPanelPerPresetProtocolSettings::CreateSettingsMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-897598"></a>

## SRCPanelPerPresetProtocolSettings::SetupCommandList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 36 · function

```
void SRCPanelPerPresetProtocolSettings::SetupCommandList()
```

AST · строки 36–51

```
38 Записывает в CommandList значение MakeShared<FUICommandList>()
40 Вызывает CommandList->MapAction(FRemoteControlCommands::Get().ProtocolsGeneratePropertyChangeEvents, FExecuteAction::CreateSP(this, &SRCPanelPerPresetProtocolSettings::ToggleProtocolsGeneratePropertyChangeEvents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents) )
46 Вызывает CommandList->MapAction(FRemoteControlCommands::Get().ProtocolsGenerateTransactions, FExecuteAction::CreateSP(this, &SRCPanelPerPresetProtocolSettings::ToggleProtocolsGenerateTransactions), FCanExecuteAction::CreateSP(this, &SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents), FIsActionChecked::CreateSP(this, &SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingTransactions) )
```

<a id="sym-897599"></a>

## SRCPanelPerPresetProtocolSettings::CreateSettingsMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 53 · function

```
TSharedRef<SWidget> SRCPanelPerPresetProtocolSettings::CreateSettingsMenu() const
```

AST · строки 53–68

```
55 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
56 Объявляет — const FName NoExtensionHook = NAME_None;
58 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
60 Вызывает MenuBuilder.BeginSection("ProtocolSettingsSection", LOCTEXT("ProtocolsSectionLabel", "Protocol Performance"))
62 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().ProtocolsGeneratePropertyChangeEvents)
63 Вызывает MenuBuilder.AddMenuEntry(FRemoteControlCommands::Get().ProtocolsGenerateTransactions)
65 Вызывает MenuBuilder.EndSection()
67 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-897600"></a>

## SRCPanelPerPresetProtocolSettings::ToggleProtocolsGeneratePropertyChangeEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 70 · function

```
void SRCPanelPerPresetProtocolSettings::ToggleProtocolsGeneratePropertyChangeEvents()
```

AST · строки 70–87

```
72 Если (URemoteControlPreset* Preset = WeakPreset.Get())
74   Объявляет — ERCModifyOperationFlags Flags = Preset->GetModifyOperationFlagsForProtocols();
76   Если (EnumHasAnyFlags(Preset->GetModifyOperationFlagsForProtocols(), ERCModifyOperationFlags::SkipPropertyChangeEvents))
78     Вызывает EnumRemoveFlags(Flags, ERCModifyOperationFlags::SkipPropertyChangeEvents)
79     Вызывает Preset->SetModifyOperationFlagsForProtocols(Flags)
81   Иначе
83     Вызывает EnumAddFlags(Flags, ERCModifyOperationFlags::SkipPropertyChangeEvents)
84     Вызывает Preset->SetModifyOperationFlagsForProtocols(Flags)
```

<a id="sym-897601"></a>

## SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 89 · function

```
bool SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents()
```

AST · строки 89–97

```
91 Если (const URemoteControlPreset* Preset = WeakPreset.Get())
93   Возвращает !EnumHasAnyFlags(Preset->GetModifyOperationFlagsForProtocols(), ERCModifyOperationFlags::SkipPropertyChangeEvents)
96 Возвращает false
```

<a id="sym-897602"></a>

## SRCPanelPerPresetProtocolSettings::ToggleProtocolsGenerateTransactions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 99 · function

```
void SRCPanelPerPresetProtocolSettings::ToggleProtocolsGenerateTransactions()
```

AST · строки 99–116

```
101 Если (URemoteControlPreset* Preset = WeakPreset.Get())
103   Объявляет — ERCModifyOperationFlags Flags = Preset->GetModifyOperationFlagsForProtocols();
105   Если (EnumHasAnyFlags(Preset->GetModifyOperationFlagsForProtocols(), ERCModifyOperationFlags::SkipTransactions))
107     Вызывает EnumRemoveFlags(Flags, ERCModifyOperationFlags::SkipTransactions)
108     Вызывает Preset->SetModifyOperationFlagsForProtocols(Flags)
110   Иначе
112     Вызывает EnumAddFlags(Flags, ERCModifyOperationFlags::SkipTransactions)
113     Вызывает Preset->SetModifyOperationFlagsForProtocols(Flags)
```

<a id="sym-897603"></a>

## SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingTransactions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.cpp, строка 118 · function

```
bool SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingTransactions()
```

AST · строки 118–131

```
120 Если (!AreProtocolsGeneratingPropertyChangedEvents())
122   Возвращает false
125 Если (const URemoteControlPreset* Preset = WeakPreset.Get())
127   Возвращает !EnumHasAnyFlags(Preset->GetModifyOperationFlagsForProtocols(), ERCModifyOperationFlags::SkipTransactions)
130 Возвращает false
```

<a id="sym-897604"></a>

## SRCPanelPerPresetProtocolSettings::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 15 · function

```
SRCPanelPerPresetProtocolSettings::SLATE_BEGIN_ARGS(SRCPanelPerPresetProtocolSettings)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-897605"></a>

## SRCPanelPerPresetProtocolSettings::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 18 · prototype

```
SRCPanelPerPresetProtocolSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-897606"></a>

## SRCPanelPerPresetProtocolSettings::SetupCommandList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 25 · prototype

```
void SRCPanelPerPresetProtocolSettings::SetupCommandList()
```

[Разбор связанной реализации](symbols-0898.md#sym-897598)

Комментарий исходника

```
Creates the command list to use for this widget
```

<a id="sym-897607"></a>

## SRCPanelPerPresetProtocolSettings::CreateSettingsMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 28 · prototype

```
TSharedRef<SWidget> SRCPanelPerPresetProtocolSettings::CreateSettingsMenu() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897599)

Комментарий исходника

```
Creates the settings menu
```

<a id="sym-897608"></a>

## SRCPanelPerPresetProtocolSettings::ToggleProtocolsGeneratePropertyChangeEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 31 · prototype

```
void SRCPanelPerPresetProtocolSettings::ToggleProtocolsGeneratePropertyChangeEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897600)

Комментарий исходника

```
Called when the Protocols Generate Property Changed Events setting changed
```

<a id="sym-897609"></a>

## SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 34 · prototype

```
bool SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingPropertyChangedEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897601)

Комментарий исходника

```
Returns true if protocols are generating Property Changed Events
```

<a id="sym-897610"></a>

## SRCPanelPerPresetProtocolSettings::ToggleProtocolsGenerateTransactions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 37 · prototype

```
void SRCPanelPerPresetProtocolSettings::ToggleProtocolsGenerateTransactions()
```

[Разбор связанной реализации](symbols-0898.md#sym-897602)

Комментарий исходника

```
Called when the Protocols Generate Transactions setting changed
```

<a id="sym-897611"></a>

## SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingTransactions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelPerPresetProtocolSettings.h, строка 40 · prototype

```
bool SRCPanelPerPresetProtocolSettings::AreProtocolsGeneratingTransactions()
```

[Разбор связанной реализации](symbols-0898.md#sym-897603)

Комментарий исходника

```
Returns true if protocols are generating transactions
```

<a id="sym-897612"></a>

## SRCPanelTreeNode::GetProtocolWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 25 · function

```
TSharedRef<SWidget> SRCPanelTreeNode::GetProtocolWidget(const FName ForColumnName,const FName InProtocolName)
```

AST · строки 25–34

```
27 Если (ForColumnName == RemoteControlPresetColumns::BindingStatus)
29   Возвращает SNullWidget::NullWidget
32 Возвращает SNew(SEditableTextBox) .OnTextChanged(this, &SRCPanelTreeNode::OnProtocolTextChanged, InProtocolName)
```

<a id="sym-897613"></a>

## SRCPanelTreeNode::HasProtocolExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 36 · function

```
const bool SRCPanelTreeNode::HasProtocolExtension() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-897614"></a>

## SRCPanelTreeNode::GetProtocolBindingsNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 41 · function

```
const bool SRCPanelTreeNode::GetProtocolBindingsNum() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-897615"></a>

## SRCPanelTreeNode::SupportsProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 46 · function

```
const bool SRCPanelTreeNode::SupportsProtocol(const FName & InProtocolName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-897616"></a>

## SRCPanelTreeNode::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 51 · function

```
TSharedRef<SWidget> SRCPanelTreeNode::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

AST · строки 51–79

```
53 Если (ForColumnName == RemoteControlPresetColumns::PropertyIdentifier)
55   Возвращает PropertyIdWidget.ToSharedRef()
57 Иначе
57   Если (ForColumnName == RemoteControlPresetColumns::OwnerName)
59     Возвращает NodeOwnerNameWidget.ToSharedRef()
61   Иначе
61     Если (ForColumnName == RemoteControlPresetColumns::SubobjectPath)
63       Возвращает SubobjectPathWidget.ToSharedRef()
65     Иначе
65       Если (ForColumnName == RemoteControlPresetColumns::Description)
67         Возвращает NodeNameWidget.ToSharedRef()
69       Иначе
69         Если (ForColumnName == RemoteControlPresetColumns::Reset)
71           Возвращает ResetValueWidget.ToSharedRef()
73         Иначе
73           Если (ForColumnName == RemoteControlPresetColumns::Value)
75             Возвращает NodeValueWidget.ToSharedRef()
78 Возвращает SNullWidget::NullWidget
```

<a id="sym-897617"></a>

## SRCPanelTreeNode::GetDragAndDropWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 81 · function

```
TSharedRef<SWidget> SRCPanelTreeNode::GetDragAndDropWidget(int32 InSelectedEntitiesNum)
```

AST · строки 81–142

```
83 Если (NodeNameWidget && NodeValueWidget)
85   Объявляет — const TSharedRef<SWidget> LeftColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Field name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ NodeNameWidget.ToSharedRef() ];
95   Объявляет — const TSharedRef<SHorizontalBox> RightColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Node Value + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ NodeValueWidget.ToSharedRef() ] ];
110   Если (InSelectedEntitiesNum > 1)
112     Операция — RightColumn->AddSlot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(2, 2) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(FText::FromString("and {0} other item(s)"), InSelectedEntitiesNum - 1)) ] ]
126   Возвращает SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() [ LeftColumn ] + SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) [ RightColumn ]
141 Возвращает SNullWidget::NullWidget
```

<a id="sym-897618"></a>

## SRCPanelTreeNode::MakeSplitRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 144 · function

```
TSharedRef<SWidget> SRCPanelTreeNode::MakeSplitRow(TSharedRef<SWidget> LeftColumn,TSharedRef<SWidget> RightColumn)
```

AST · строки 144–167

```
146 Объявляет — TAttribute<float> LeftColumnAttribute;
147 Вызывает LeftColumnAttribute.Bind(this, &SRCPanelTreeNode::GetLeftColumnWidth)
148 Объявляет — TAttribute<float> RightColumnAttribute;
149 Вызывает RightColumnAttribute.Bind(this, &SRCPanelTreeNode::GetRightColumnWidth)
151 Возвращает SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(MoveTemp(LeftColumnAttribute)) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SRCPanelTreeNode::OnLeftColumnResized)) [ LeftColumn ] + SSplitter::Slot() .Value(MoveTemp(RightColumnAttribute)) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SRCPanelTreeNode::SetColumnWidth)) [ RightColumn ]
```

<a id="sym-897619"></a>

## SRCPanelTreeNode::MakeNodeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 169 · function

```
TSharedRef<SWidget> SRCPanelTreeNode::MakeNodeWidget(const FMakeNodeWidgetArgs & Args)
```

AST · строки 169–226

```
171 Вызывает MakeNodeWidgets(Args)
173 Объявляет — TSharedRef<SWidget> LeftColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Link identifier widget + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PropertyIdWidget.ToSharedRef() ] // Owner name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ NodeOwnerNameWidget.ToSharedRef() ] // Subobject Path + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SubobjectPathWidget.ToSharedRef() ] // Field name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ NodeNameWidget.ToSharedRef() ];
204 Объявляет — TSharedRef<SWidget> RightColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Node Value + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ NodeValueWidget.ToSharedRef() ] ] // Reset button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ ResetValueWidget.ToSharedRef() ];
225 Возвращает MakeSplitRow(LeftColumn, RightColumn)
```

<a id="sym-897620"></a>

## SRCPanelTreeNode::MakeNodeWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 228 · function

```
void SRCPanelTreeNode::MakeNodeWidgets(const FMakeNodeWidgetArgs & Args)
```

AST · строки 228–243

```
230 Объявляет — auto WidgetOrNull = [](const TSharedPtr<SWidget>& Widget) {return Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget; };
232 Записывает в PropertyIdWidget значение WidgetOrNull(Args.PropertyIdWidget)
234 Записывает в NodeOwnerNameWidget значение WidgetOrNull(Args.OwnerNameWidget)
236 Записывает в SubobjectPathWidget значение WidgetOrNull(Args.SubObjectPathWidget)
238 Записывает в NodeNameWidget значение WidgetOrNull(Args.NameWidget)
240 Записывает в NodeValueWidget значение WidgetOrNull(Args.ValueWidget)
242 Записывает в ResetValueWidget значение WidgetOrNull(Args.ResetButton)
```

<a id="sym-897621"></a>

## SRCPanelTreeNode::MakeNodeWidgets::__anonab79927f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 230 · function

```
SRCPanelTreeNode::MakeNodeWidgets::__anonab79927f0102(const TSharedPtr<SWidget>& Widget)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-897622"></a>

## SRCPanelTreeNode::OnLeftColumnResized

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 245 · function

```
void SRCPanelTreeNode::OnLeftColumnResized(float) const
```

AST · строки 245–249

```
246 Пустое тело функции.
```

<a id="sym-897623"></a>

## SRCPanelTreeNode::OnProtocolTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 251 · function

```
void SRCPanelTreeNode::OnProtocolTextChanged(const FText & InText,const FName InProtocolName)
```

AST · строки 251–256

```
253 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolsWidgets = IRemoteControlProtocolWidgetsModule::Get();
255 Вызывает RCProtocolsWidgets.AddProtocolBinding(InProtocolName)
```

<a id="sym-897624"></a>

## SRCPanelTreeNode::GetLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 258 · function

```
float SRCPanelTreeNode::GetLeftColumnWidth() const
```

AST · строки 258–262

```
260 Объявляет — const float Offset = GetRCType() == ENodeType::Group ? SplitterOffset : 0;
261 Возвращает FMath::Clamp(ColumnSizeData.LeftColumnWidth.Get() + Offset, 0.f, 1.f)
```

<a id="sym-897625"></a>

## SRCPanelTreeNode::GetRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 264 · function

```
float SRCPanelTreeNode::GetRightColumnWidth() const
```

AST · строки 264–268

```
266 Объявляет — const float Offset = GetRCType() == ENodeType::Group ? SplitterOffset : 0;
267 Возвращает FMath::Clamp(ColumnSizeData.RightColumnWidth.Get() - Offset, 0.f, 1.f)
```

<a id="sym-897626"></a>

## SRCPanelTreeNode::SetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.cpp, строка 270 · function

```
void SRCPanelTreeNode::SetColumnWidth(float InWidth)
```

AST · строки 270–274

```
272 Объявляет — const float Offset = GetRCType() == ENodeType::Group ? SplitterOffset : -SplitterOffset;
273 Вызывает ColumnSizeData.SetColumnWidth(FMath::Clamp(InWidth + SplitterOffset, 0.f, 1.f))
```

<a id="sym-897627"></a>

## SRCPanelTreeNode::~SRCPanelTreeNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 59 · function

```
SRCPanelTreeNode::~SRCPanelTreeNode()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-897628"></a>

## SRCPanelTreeNode::GetProtocolWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 62 · prototype

```
TSharedRef<SWidget> SRCPanelTreeNode::GetProtocolWidget(const FName ForColumnName,const FName InProtocolName=NAME_None)
```

[Разбор связанной реализации](symbols-0898.md#sym-897612)

Комментарий исходника

```
~ BEGIN : IHasProtocolExtensibility Interface
```

<a id="sym-897629"></a>

## SRCPanelTreeNode::HasProtocolExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 63 · prototype

```
const bool SRCPanelTreeNode::HasProtocolExtension() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897613)

<a id="sym-897630"></a>

## SRCPanelTreeNode::GetProtocolBindingsNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 64 · prototype

```
const bool SRCPanelTreeNode::GetProtocolBindingsNum() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897614)

<a id="sym-897631"></a>

## SRCPanelTreeNode::OnProtocolTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 65 · prototype

```
void SRCPanelTreeNode::OnProtocolTextChanged(const FText & InText,const FName InProtocolName)
```

[Разбор связанной реализации](symbols-0898.md#sym-897623)

<a id="sym-897632"></a>

## SRCPanelTreeNode::SupportsProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 66 · prototype

```
const bool SRCPanelTreeNode::SupportsProtocol(const FName & InProtocolName) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897615)

<a id="sym-897633"></a>

## SRCPanelTreeNode::GetNodeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 70 · function

```
void SRCPanelTreeNode::GetNodeChildren(TArray<TSharedPtr<SRCPanelTreeNode>> & OutChildren) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-897634"></a>

## SRCPanelTreeNode::GetRCId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 73 · function

```
FGuid SRCPanelTreeNode::GetRCId() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает FGuid()
```

<a id="sym-897635"></a>

## SRCPanelTreeNode::GetRCType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 76 · function

```
ENodeType SRCPanelTreeNode::GetRCType() const
```

AST · строки 76–76

```
76 Возвращает ENodeType::Invalid
```

<a id="sym-897636"></a>

## SRCPanelTreeNode::HasChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 79 · function

```
bool SRCPanelTreeNode::HasChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-897637"></a>

## SRCPanelTreeNode::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 82 · function

```
void SRCPanelTreeNode::Refresh()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-897638"></a>

## SRCPanelTreeNode::GetContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 85 · function

```
TSharedPtr<SWidget> SRCPanelTreeNode::GetContextMenu()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 85–85

```
85 Возвращает nullptr
```

<a id="sym-897639"></a>

## SRCPanelTreeNode::SetIsHovered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 88 · function

```
void SRCPanelTreeNode::SetIsHovered(bool bIsBeingHovered)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-897640"></a>

## SRCPanelTreeNode::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 91 · function

```
void SRCPanelTreeNode::EnterRenameMode()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-897641"></a>

## SRCPanelTreeNode::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 94 · function

```
FName SRCPanelTreeNode::GetPropertyId()
```

AST · строки 94–94

```
94 Возвращает FName(TEXT(""))
```

<a id="sym-897642"></a>

## SRCPanelTreeNode::SetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 97 · function

```
void SRCPanelTreeNode::SetPropertyId(FName InNewPropertyId)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-897643"></a>

## SRCPanelTreeNode::FocusPropertyIdWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 100 · function

```
void SRCPanelTreeNode::FocusPropertyIdWidget() const
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-897644"></a>

## SRCPanelTreeNode::SetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 103 · function

```
void SRCPanelTreeNode::SetName(FName InNewName)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-897645"></a>

## SRCPanelTreeNode::SetHighlightText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 106 · function

```
void SRCPanelTreeNode::SetHighlightText(const FText & InHightlightText=FText::GetEmpty ())
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-897646"></a>

## SRCPanelTreeNode::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 109 · prototype

```
TSharedRef<SWidget> SRCPanelTreeNode::GetWidget(const FName ForColumnName,const FName InActiveProtocol)
```

[Разбор связанной реализации](symbols-0898.md#sym-897616)

Комментарий исходника

```
Retrieves the referenced widget corresponding to the given column name.
```

<a id="sym-897647"></a>

## SRCPanelTreeNode::GetDragAndDropWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 112 · prototype

```
TSharedRef<SWidget> SRCPanelTreeNode::GetDragAndDropWidget(int32 InSelectedEntitiesNum=1)
```

[Разбор связанной реализации](symbols-0898.md#sym-897617)

Комментарий исходника

```
Retrieves the DragAndDropWidget if possible otherwise returns a NullWidget.
```

<a id="sym-897648"></a>

## SRCPanelTreeNode::OnLabelModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 115 · function

```
FOnLabelModified & SRCPanelTreeNode::OnLabelModified()
```

Границы Ctags · строки 115–115

```
115 Возвращает OnLabelModifiedDelegate
```

<a id="sym-897649"></a>

## SRCPanelTreeNode::OnPropertyIdRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 118 · function

```
FOnPropertyIdRenamed & SRCPanelTreeNode::OnPropertyIdRenamed()
```

Границы Ctags · строки 118–118

```
118 Возвращает OnPropertyIdRenamedDelegate
```

<a id="sym-897650"></a>

## SRCPanelTreeNode::MakeSplitRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 132 · prototype

```
TSharedRef<SWidget> SRCPanelTreeNode::MakeSplitRow(TSharedRef<SWidget> LeftColumn,TSharedRef<SWidget> RightColumn)
```

[Разбор связанной реализации](symbols-0898.md#sym-897618)

Комментарий исходника

```
Create a widget that represents a row with a splitter.
```

<a id="sym-897651"></a>

## SRCPanelTreeNode::MakeNodeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 135 · prototype

```
TSharedRef<SWidget> SRCPanelTreeNode::MakeNodeWidget(const FMakeNodeWidgetArgs & Args)
```

[Разбор связанной реализации](symbols-0898.md#sym-897619)

Комментарий исходника

```
Create a widget that represents a node in the panel tree hierarchy.
```

<a id="sym-897652"></a>

## SRCPanelTreeNode::MakeNodeWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 138 · prototype

```
void SRCPanelTreeNode::MakeNodeWidgets(const FMakeNodeWidgetArgs & Args)
```

[Разбор связанной реализации](symbols-0898.md#sym-897620)

Комментарий исходника

```
Creates cached copies of underlying widgets.
```

<a id="sym-897653"></a>

## SRCPanelTreeNode::OnLeftColumnResized

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 142 · prototype

```
void SRCPanelTreeNode::OnLeftColumnResized(float) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897622)

Комментарий исходника

```
Stub handler for column resize callback to prevent the splitter from handling it internally.
```

<a id="sym-897654"></a>

## SRCPanelTreeNode::GetLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 145 · prototype

```
float SRCPanelTreeNode::GetLeftColumnWidth() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897624)

Комментарий исходника

```
~ Wrappers around ColumnSizeData's delegate needed in order to offset the splitter for RC Groups.
```

<a id="sym-897655"></a>

## SRCPanelTreeNode::GetRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 146 · prototype

```
float SRCPanelTreeNode::GetRightColumnWidth() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897625)

<a id="sym-897656"></a>

## SRCPanelTreeNode::SetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRCPanelTreeNode.h, строка 147 · prototype

```
void SRCPanelTreeNode::SetColumnWidth(float InWidth)
```

[Разбор связанной реализации](symbols-0898.md#sym-897626)

<a id="sym-897657"></a>

## SRemoteControlPanel::CreateNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 91 · function

```
TSharedRef<SBox> SRemoteControlPanel::CreateNoneSelectedWidget()
```

AST · строки 91–103

```
93 Возвращает SNew(SBox) .Padding(0.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoneSelected", "Select an entity to view details.")) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .Justification(ETextJustify::Center) ]
```

<a id="sym-897658"></a>

## SRemoteControlPanel::AddReferencedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 105 · function

```
void SRemoteControlPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами LogicClipboardItems. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Collector.AddReferencedObjects(LogicClipboardItems)
```

<a id="sym-897659"></a>

## SRemoteControlPanel::ApplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 110 · function

```
void SRemoteControlPanel::ApplyProtocolBindings()
```

AST · строки 110–113

```
112 Вызывает IRemoteControlProtocolModule::Get().ApplyProtocolBindings(GetPreset())
```

<a id="sym-897660"></a>

## SRemoteControlPanel::UnapplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 115 · function

```
void SRemoteControlPanel::UnapplyProtocolBindings()
```

AST · строки 115–118

```
117 Вызывает IRemoteControlProtocolModule::Get().UnapplyProtocolBindings(GetPreset())
```

<a id="sym-897661"></a>

## RemoteControlPanelUtils::IsExposableActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 122 · function

```
bool RemoteControlPanelUtils::IsExposableActor(AActor * Actor)
```

AST · строки 122–130

```
124 Возвращает Actor->IsEditable() && Actor->IsListedInSceneOutliner() // Only add actors that are allowed to be selected and drawn in editor && !Actor->IsTemplate() // Should never happen, but we never want CDOs && !Actor->HasAnyFlags(RF_Transient) // Don't add transient actors in non-play worlds
            && !FActorEditorUtils::IsABuilderBrush(Actor)			// Don't add the builder brush && !Actor->IsA(AWorldSettings::StaticClass())
```

<a id="sym-897662"></a>

## RemoteControlPanelUtils::GetEntityOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 132 · function

```
TSharedPtr<FStructOnScope> RemoteControlPanelUtils::GetEntityOnScope(const TSharedPtr<FRemoteControlEntity> & Entity,const UScriptStruct * EntityType)
```

AST · строки 132–141

```
134 Если (ensure(Entity && EntityType))
136   Вызывает check(EntityType->IsChildOf(FRemoteControlEntity::StaticStruct()))
137   Возвращает MakeShared<FStructOnScope>(EntityType, reinterpret_cast<uint8*>(Entity.Get()))
140 Возвращает nullptr
```

<a id="sym-897663"></a>

## SRemoteControlPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 144 · function

```
void SRemoteControlPanel::Construct(const FArguments & InArgs,URemoteControlPreset * InPreset,TSharedPtr<IToolkitHost> InToolkitHost)
```

AST · строки 144–416

```
146 Записывает в OnLiveModeChange значение InArgs._OnLiveModeChange
147 Записывает в PresetWeak значение InPreset
148 Записывает в WidgetRegistry значение MakeShared<FRCPanelWidgetRegistry>()
149 Записывает в ToolkitHost значение InToolkitHost
151 Записывает в ActiveMode значение ERCPanelMode::Controller
153 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
155 Объявляет — TArray<TSharedRef<SWidget>> ExtensionWidgets;
156 Вызывает FRemoteControlUIModule::Get().GetExtensionGenerators().Broadcast(ExtensionWidgets)
158 Вызывает ApplyProtocolBindings()
160 Вызывает BindRemoteControlCommands()
162 Вызывает GenerateAuxiliaryToolbar()
164 Вызывает AddToolbarWidget(AuxiliaryToolbarWidgetContent.ToSharedRef())
167 Вызывает AddToolbarWidget(SNew(SButton) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ContentPadding(2.0f) .TextStyle(FRemoteControlPanelStyle::Get(), "RemoteControlPanel.Button.TextStyle") .OnClicked(this, &SRemoteControlPanel::OnClickSettingsButton) .ToolTipText(LOCTEXT("OpenRemoteControlSettings", "Open Remote Control settings.")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Toolbar.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ])
180 Вызывает AddToolbarWidget(SNew(SCheckBox) .Style(&RCPanelStyle->ToggleButtonStyle) .ToolTipText(LOCTEXT("ShowLogTooltip", "Show/Hide remote control log.")) .IsChecked_Lambda([]() { return FRemoteControlLogger::Get().IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SRemoteControlPanel::OnLogCheckboxToggle) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("ShowLogLabel", "Log")) .Justification(ETextJustify::Center) .TextStyle(&RCPanelStyle->PanelTextStyle) ] )
195 Перебор — for (const TSharedRef<SWidget>& Widget : ExtensionWidgets)
197   Вызывает AddToolbarWidget(Widget)
200 Вызывает GenerateToolbar()
201 Вызывает UpdateRebindButtonVisibility()
203 Записывает в EntityProtocolDetails значение SNew(SBox)
205 Записывает в EntityList значение SNew(SRCPanelExposedEntitiesList, InPreset, WidgetRegistry) .ExposeActorsComboButton(CreateExposeActorsButton()) .ExposeFunctionsComboButton(CreateExposeFunctionsButton()) .LiveMode(this, &SRemoteControlPanel::IsModeActive, ERCPanelMode::Live) .ProtocolsMode(this, &SRemoteControlPanel::IsModeActive, ERCPanelMode::Protocols) .OnEntityListUpdated_Lambda([this]() { UpdateEntityDetailsView(EntityList->GetSelectedEntity()); UpdateRebindButtonVisibility(); CachedExposedPropertyArgs.Reset(); }) .CommandList(CommandList)
218 Вызывает EntityList->OnSelectionChange().AddSP(this, &SRemoteControlPanel::UpdateEntityDetailsView)
220 Объявляет — const TAttribute<float> TreeBindingSplitRatioTop = TAttribute<float>::Create( TAttribute<float>::FGetter::CreateLambda([]() { URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); return Settings->TreeBindingSplitRatio; }));
227 Объявляет — const TAttribute<float> TreeBindingSplitRatioBottom = TAttribute<float>::Create( TAttribute<float>::FGetter::CreateLambda([]() { URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); return 1.0f - Settings->TreeBindingSplitRatio; }));
234 Объявляет — TSharedRef<SWidget> HeaderPanel = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(3.f, 0.f) .AutoHeight() [ ToolbarWidgetContent.ToSharedRef() ];
242 Объявляет — TSharedRef<SWidget> FooterPanel = SNew(SVerticalBox) // Use less CPU Warning +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.f, 8.f, 5.f, 5.f)) [ CreateCPUThrottleWarning() ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.f, 8.f, 5.f, 5.f)) [ CreateProtectedIgnoredWarning() ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.f, 8.f, 5.f, 5.f)) [ CreateGetterSetterIgnoredWarning() ];
264 Объявляет — TSharedRef<SRCMinorPanel> OutputLogDockPanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("LogPanelLabel", "Log")) [ SNew(SRCLogger) ];
270 Объявляет — TSharedRef<SWidget> OutputLogIcon = SNew(SImage) .Image(FAppStyle::Get().GetBrush("MessageLog.TabIcon")) .ColorAndOpacity(FSlateColor::UseForeground());
274 Вызывает OutputLogDockPanel->AddHeaderToolbarItem(EToolbar::Left, OutputLogIcon)
277 Объявляет — TSharedRef<SRCMajorPanel> LogicPanel = SNew(SRCMajorPanel) .EnableHeader(false) .EnableFooter(false);
282 Объявляет — TSharedRef<SRCMajorPanel> ControllersAndBehavioursPanel = SNew(SRCMajorPanel) .EnableHeader(false) .EnableFooter(false);
286 Объявляет — TSharedRef<SRemoteControlPanel> This = SharedThis(this);
289 Записывает в ActionPanel значение SNew(SRCActionPanel, This)
290 Записывает в BehaviorPanel значение SNew(SRCBehaviourPanel, This)
291 Записывает в ControllerPanel значение SNew(SRCControllerPanel, This) .LiveMode(this, &SRemoteControlPanel::IsModeActive, ERCPanelMode::Live)
294 Вызывает ControllersAndBehavioursPanel->AddPanel(ControllerPanel.ToSharedRef(), 0.8f)
295 Вызывает ControllersAndBehavioursPanel->AddPanel(BehaviorPanel.ToSharedRef(), 0.f, /*bResizable*/false)
298 Записывает в SignaturePanel значение SNew(SRCSignaturePanel, This) .LiveMode(this, &SRemoteControlPanel::IsModeActive, ERCPanelMode::Live)
303 Объявляет — const TAttribute<float> ActionPanelSplitRatioAttribute = TAttribute<float>::Create( TAttribute<float>::FGetter::CreateLambda([]() { const URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); return Settings->ActionPanelSplitRatio; }));
310 Объявляет — int32 ActionPanelSlotIndex = LogicPanel->AddPanel(ControllersAndBehavioursPanel, ActionPanelSplitRatioAttribute, true);
311 Вызывает LogicPanel->AddPanel(ActionPanel.ToSharedRef(), 1.0 - ActionPanelSplitRatioAttribute.Get(), true)
313 Если (ActionPanelSlotIndex >= 0)
315   Объявляет — const TWeakPtr<SRCMajorPanel> LogicPanelWeak = LogicPanel.ToWeakPtr();
319   Вызывает LogicPanel->OnSplitterFinishedResizing().BindLambda([ActionPanelSlotIndex, LogicPanelWeak]() { if (LogicPanelWeak.IsValid()) { if (const TSharedPtr<SRCMajorPanel> LogicPanelShared = LogicPanelWeak.Pin()) { const SSplitter::FSlot& Slot = LogicPanelShared->GetSplitterSlotAt(ActionPanelSlotIndex); URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); Settings->ActionPanelSplitRatio = Slot.GetSizeValue(); Settings->PostEditChange(); Settings->SaveConfig(); } } })
336 Объявляет — TSharedRef<SWidgetSwitcher> ContentPanel = SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this](){ return static_cast<int32>(ActiveMode); }) // 1. Logic Mode (Index: 0) + SWidgetSwitcher::Slot() [ BuildLogicModeContent(LogicPanel) ] // 2. Entity Details Mode (Index: 1) + SWidgetSwitcher::Slot() [ BuildEntityDetailsModeContent(TreeBindingSplitRatioTop, TreeBindingSplitRatioBottom) ] // 3. Protocols Mode (Index: 2) + SWidgetSwitcher::Slot() [ BuildProtocolsModeContent(TreeBindingSplitRatioTop, TreeBindingSplitRatioBottom) ] // 4. Output Log Mode (Index : 3) + SWidgetSwitcher::Slot() [ OutputLogDockPanel ] // 5. Live Mode (Index : 4) + SWidgetSwitcher::Slot() [ BuildLiveModeContent(LogicPanel) ] // 7. Signatures Mode (Index : 5) + SWidgetSwitcher::Slot() [ BuildSignaturesModeContent() ];
369 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ HeaderPanel ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ // Separator SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Thickness(5.f) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .FillHeight(1.f) [ ContentPanel ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ // Separator SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Thickness(5.f) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ FooterPanel ] ]
412 Вызывает RegisterEvents()
413 Вызывает CacheLevelClasses()
414 Вызывает Refresh()
415 Вызывает LoadSettings(InPreset->GetPresetId())
```

<a id="sym-897664"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 183 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10102()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает FRemoteControlLogger::Get().IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-897665"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 211 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10202()
```

Лямбда AST · строки 211–215

```
210 Захват лямбды — [this]
212 Вызывает UpdateEntityDetailsView(EntityList->GetSelectedEntity())
213 Вызывает UpdateRebindButtonVisibility()
214 Вызывает CachedExposedPropertyArgs.Reset()
```

<a id="sym-897666"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 222 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10302()
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — []
223 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
224 Возвращает Settings->TreeBindingSplitRatio
```

<a id="sym-897667"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 229 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10402()
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — []
230 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
231 Возвращает 1.0f - Settings->TreeBindingSplitRatio
```

<a id="sym-897668"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 305 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10502()
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — []
306 Объявляет — const URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
307 Возвращает Settings->ActionPanelSplitRatio
```

<a id="sym-897669"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 320 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10602()
```

Лямбда AST · строки 320–332

```
319 Захват лямбды — [ActionPanelSlotIndex, LogicPanelWeak]
321 Если (LogicPanelWeak.IsValid())
323   Если (const TSharedPtr<SRCMajorPanel> LogicPanelShared = LogicPanelWeak.Pin())
325     Объявляет — const SSplitter::FSlot& Slot = LogicPanelShared->GetSplitterSlotAt(ActionPanelSlotIndex);
326     Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
327     Записывает в Settings->ActionPanelSplitRatio значение Slot.GetSizeValue()
328     Вызывает Settings->PostEditChange()
329     Вызывает Settings->SaveConfig()
```

<a id="sym-897670"></a>

## SRemoteControlPanel::Construct::__anonb0a1edc10702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 337 · function

```
SRemoteControlPanel::Construct::__anonb0a1edc10702()
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — [this]
337 Возвращает static_cast<int32>(ActiveMode)
```

<a id="sym-897671"></a>

## SRemoteControlPanel::~SRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 418 · function

```
SRemoteControlPanel::~SRemoteControlPanel()
```

AST · строки 418–437

```
420 Вызывает UnapplyProtocolBindings()
422 Вызывает SaveSettings()
423 Вызывает UnregisterEvents()
426 Вызывает FRemoteControlLogger::Get().ClearLog()
429 Объявляет — IRemoteControlProtocolWidgetsModule& ProtocolWidgetsModule = FModuleManager::LoadModuleChecked<IRemoteControlProtocolWidgetsModule>("RemoteControlProtocolWidgets");
430 Вызывает ProtocolWidgetsModule.ResetProtocolBindingList()
433 Если (FModuleManager::Get().IsModuleLoaded("RemoteControlUI"))
435   Вызывает FRemoteControlUIModule::Get().UnregisterRemoteControlPanel(this)
```

<a id="sym-897672"></a>

## SRemoteControlPanel::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 439 · function

```
void SRemoteControlPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 439–446

```
441 Если (bMaterialsCompiledThisFrame)
443   Вызывает TriggerMaterialCompiledRefresh()
444   Записывает в bMaterialsCompiledThisFrame значение false
```

<a id="sym-897673"></a>

## SRemoteControlPanel::OnKeyDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 448 · function

```
FReply SRemoteControlPanel::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 448–455

```
450 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
452   Возвращает FReply::Handled()
454 Возвращает FReply::Unhandled()
```

<a id="sym-897674"></a>

## SRemoteControlPanel::IsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 457 · function

```
bool SRemoteControlPanel::IsExposed(const FRCExposesPropertyArgs & InPropertyArgs)
```

AST · строки 457–502

```
459 Если (!ensure(InPropertyArgs.IsValid()))
461   Возвращает false
464 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
466 Объявляет — auto CheckCachedExposedArgs = [this, InPropertyArgs](const TArray<UObject*> InOwnerObjects, const FString& InPath, bool bIsCheckIsBoundByFullPath) { if (CachedExposedPropertyArgs.Contains(InPropertyArgs)) { return true; } const bool bAllObjectsExposed = IsAllObjectsExposed(InOwnerObjects, InPath, bIsCheckIsBoundByFullPath); if (bAllObjectsExposed) { CachedExposedPropertyArgs.Emplace(InPropertyArgs); } return bAllObjectsExposed; };
483 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
485   Объявляет — TArray<UObject*> OuterObjects;
486   Вызывает InPropertyArgs.PropertyHandle->GetOuterObjects(OuterObjects)
487   Объявляет — const FString Path = InPropertyArgs.PropertyHandle->GeneratePathToProperty();
489   Объявляет — constexpr bool bIsCheckIsBoundByFullPath = true;
490   Возвращает CheckCachedExposedArgs({ OuterObjects }, Path, bIsCheckIsBoundByFullPath)
492 Иначе
492   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
494     Объявляет — constexpr bool bIsCheckIsBoundByFullPath = false;
495     Возвращает CheckCachedExposedArgs({ InPropertyArgs.OwnerObject.Get()}, InPropertyArgs.PropertyPath, bIsCheckIsBoundByFullPath)
499 Вызывает ensure(false)
501 Возвращает false
```

<a id="sym-897675"></a>

## SRemoteControlPanel::IsExposed::__anonb0a1edc10802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 467 · function

```
SRemoteControlPanel::IsExposed::__anonb0a1edc10802(const TArray<UObject*> InOwnerObjects, const FString& InPath, bool bIsCheckIsBoundByFullPath)
```

Лямбда AST · строки 467–481

```
466 Захват лямбды — [this, InPropertyArgs]
468 Если (CachedExposedPropertyArgs.Contains(InPropertyArgs))
470   Возвращает true
473 Объявляет — const bool bAllObjectsExposed = IsAllObjectsExposed(InOwnerObjects, InPath, bIsCheckIsBoundByFullPath);
475 Если (bAllObjectsExposed)
477   Вызывает CachedExposedPropertyArgs.Emplace(InPropertyArgs)
480 Возвращает bAllObjectsExposed
```

<a id="sym-897676"></a>

## SRemoteControlPanel::IsAllObjectsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 504 · function

```
bool SRemoteControlPanel::IsAllObjectsExposed(TArray<UObject * > InOuterObjects,const FString & InPath,bool bUsingDuplicatesInPath)
```

AST · строки 504–546

```
506 Объявляет — const URemoteControlPreset* const Preset = GetPreset();
507 Если (!Preset)
509   Возвращает false
512 Объявляет — TArray<TSharedPtr<const FRemoteControlProperty>, TInlineAllocator<1>> PotentialMatches;
513 Перебор — for (const TWeakPtr<const FRemoteControlProperty>& WeakProperty : Preset->GetExposedEntities<FRemoteControlProperty>())
515   Если (TSharedPtr<const FRemoteControlProperty> Property = WeakProperty.Pin())
519     Объявляет — const bool bIsBound = bUsingDuplicatesInPath ? Property->CheckIsBoundToPropertyPath(InPath) : Property->CheckIsBoundToString(InPath);
520     Если (bIsBound)
522       Вызывает PotentialMatches.Add(Property)
527 Объявляет — bool bAllObjectsExposed = true;
529 Перебор — for (UObject* OuterObject : InOuterObjects)
531   Объявляет — bool bFoundPropForObject = false;
533   Перебор — for (const TSharedPtr<const FRemoteControlProperty>& Property : PotentialMatches)
535     Если (Property->ContainsBoundObjects({ InOuterObjects } ))
537       Записывает в bFoundPropForObject значение true
538       Выходит из ближайшего цикла или switch — break;
542   Обновляет bAllObjectsExposed операцией &= с bFoundPropForObject
545 Возвращает bAllObjectsExposed
```

<a id="sym-897677"></a>

## SRemoteControlPanel::ExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 548 · function

```
void SRemoteControlPanel::ExecutePropertyAction(const FRCExposesPropertyArgs & InPropertyArgs,const FString & InDesiredName)
```

AST · строки 548–618

```
550 Если (!ensure(InPropertyArgs.IsValid()))
552   Завершает вызов без значения
555 Если (IsModeActive(ERCPanelMode::Signature))
557   Вызывает SignaturePanel->AddToSignature(InPropertyArgs)
558   Завершает вызов без значения
561 Объявляет — URemoteControlPreset* const Preset = GetPreset();
562 Если (!Preset)
564   Завершает вызов без значения
567 Если (IsExposed(InPropertyArgs))
569   Объявляет — FScopedTransaction Transaction(LOCTEXT("UnexposeProperty", "Unexpose Property"));
570   Вызывает Preset->Modify()
571   Вызывает Unexpose(InPropertyArgs)
572   Завершает вызов без значения
575 Объявляет — auto PostExpose = [this, InPropertyArgs]() { CachedExposedPropertyArgs.Emplace(InPropertyArgs); };
580 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
581 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
583   Объявляет — TSet<UObject*> UniqueOuterObjects;
586   Объявляет — TArray<UObject*> OuterObjects;
587   Вызывает InPropertyArgs.PropertyHandle->GetOuterObjects(OuterObjects)
588   Вызывает UniqueOuterObjects.Append(MoveTemp(OuterObjects))
591   Если (UniqueOuterObjects.Num())
593     Объявляет — FScopedTransaction Transaction(LOCTEXT("ExposeProperty", "Expose Property"));
594     Вызывает Preset->Modify()
596     Перебор — for (UObject* Object : UniqueOuterObjects)
598       Если (Object)
600         Объявляет — constexpr bool bCleanDuplicates = true;
601         Вызывает ExposeProperty(Object, FRCFieldPathInfo{ InPropertyArgs.PropertyHandle->GeneratePathToProperty(), bCleanDuplicates }, InDesiredName)
605     Вызывает PostExpose()
608 Иначе
608   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
610     Объявляет — FScopedTransaction Transaction(LOCTEXT("ExposeProperty", "Expose Property"));
611     Вызывает Preset->Modify()
613     Объявляет — constexpr bool bCleanDuplicates = true;
614     Вызывает ExposeProperty(InPropertyArgs.OwnerObject.Get(), FRCFieldPathInfo{InPropertyArgs.PropertyPath, bCleanDuplicates})
616     Вызывает PostExpose()
```

<a id="sym-897678"></a>

## SRemoteControlPanel::ExecutePropertyAction::__anonb0a1edc10902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 576 · function

```
SRemoteControlPanel::ExecutePropertyAction::__anonb0a1edc10902()
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — [this, InPropertyArgs]
577 Вызывает CachedExposedPropertyArgs.Emplace(InPropertyArgs)
```

<a id="sym-897679"></a>

## SRemoteControlPanel::GetSelectedGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 620 · function

```
FGuid SRemoteControlPanel::GetSelectedGroup() const
```

AST · строки 620–627

```
622 Если (TSharedPtr<SRCPanelTreeNode> Node = EntityList->GetSelectedGroup())
624   Возвращает Node->GetRCId()
626 Возвращает FGuid()
```

<a id="sym-897680"></a>

## SRemoteControlPanel::CanActivateMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 629 · function

```
bool SRemoteControlPanel::CanActivateMode(ERCPanelMode InPanelMode) const
```

AST · строки 629–636

```
631 Если (InPanelMode == ERCPanelMode::OutputLog)
633   Возвращает FRemoteControlLogger::Get().IsEnabled()
635 Возвращает true
```

<a id="sym-897681"></a>

## SRemoteControlPanel::IsModeActive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 638 · function

```
bool SRemoteControlPanel::IsModeActive(ERCPanelMode InPanelMode) const
```

Результат определяет оператор == для левого операнда ActiveMode и правого операнда InPanelMode.

AST · строки 638–641

```
640 Возвращает ActiveMode == InPanelMode
```

<a id="sym-897682"></a>

## SRemoteControlPanel::SetActiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 643 · function

```
void SRemoteControlPanel::SetActiveMode(ERCPanelMode InPanelMode)
```

AST · строки 643–661

```
645 Если (InPanelMode == ActiveMode)
647   Завершает вызов без значения
650 Записывает в ActiveMode значение InPanelMode
652 Если (EntityList.IsValid())
654   Объявляет — EEntitiesListMode EntitiesListMode = EEntitiesListMode::Default;
655   Если (IsModeActive(ERCPanelMode::Protocols))
657     Записывает в EntitiesListMode значение EEntitiesListMode::Protocols
659   Вызывает EntityList->RebuildListWithColumns(EntitiesListMode)
```

<a id="sym-897683"></a>

## SRemoteControlPanel::OnClickDisableUseLessCPU

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 663 · function

```
FReply SRemoteControlPanel::OnClickDisableUseLessCPU() const
```

AST · строки 663–670

```
665 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
666 Записывает в Settings->bThrottleCPUWhenNotForeground значение false
667 Вызывает Settings->PostEditChange()
668 Вызывает Settings->SaveConfig()
669 Возвращает FReply::Handled()
```

<a id="sym-897684"></a>

## SRemoteControlPanel::OnClickIgnoreWarnings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 672 · function

```
FReply SRemoteControlPanel::OnClickIgnoreWarnings() const
```

AST · строки 672–679

```
674 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
675 Записывает в Settings->bIgnoreWarnings значение true
676 Вызывает Settings->PostEditChange()
677 Вызывает Settings->SaveConfig()
678 Возвращает FReply::Handled()
```

<a id="sym-897685"></a>

## SRemoteControlPanel::CreateCPUThrottleWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 681 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateCPUThrottleWarning() const
```

AST · строки 681–709

```
683 Объявляет — FProperty* PerformanceThrottlingProperty = FindFieldChecked<FProperty>(UEditorPerformanceSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, bThrottleCPUWhenNotForeground));
684 Объявляет — FFormatNamedArguments Arguments;
685 Вызывает Arguments.Add(TEXT("PropertyName"), PerformanceThrottlingProperty->GetDisplayNameText())
686 Объявляет — FText PerformanceWarningText = FText::Format(LOCTEXT("RemoteControlPerformanceWarning", "Warning: The editor setting '{PropertyName}' is currently enabled\nThis will stop editor windows from updating in realtime while the editor is not in focus"), Arguments);
688 Возвращает SNew(SWarningOrErrorBox) .Visibility_Lambda([]() { return GetDefault<UEditorPerformanceSettings>()->bThrottleCPUWhenNotForeground && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed; }) .MessageStyle(EMessageStyle::Warning) .Message(PerformanceWarningText) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .OnClicked(this, &SRemoteControlPanel::OnClickDisableUseLessCPU) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("RemoteControlPerformanceWarningDisable", "Disable")) ] + SHorizontalBox::Slot() [ SNew(SButton) .OnClicked(this, &SRemoteControlPanel::OnClickIgnoreWarnings) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("RemoteControlIgnoreWarningEnable", "Ignore")) ] ]
```

<a id="sym-897686"></a>

## SRemoteControlPanel::CreateCPUThrottleWarning::__anonb0a1edc10a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 689 · function

```
SRemoteControlPanel::CreateCPUThrottleWarning::__anonb0a1edc10a02()
```

Лямбда AST · строки 689–689

```
689 Захват лямбды — []
689 Возвращает GetDefault<UEditorPerformanceSettings>()->bThrottleCPUWhenNotForeground && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897687"></a>

## SRemoteControlPanel::CreateProtectedIgnoredWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 711 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateProtectedIgnoredWarning() const
```

AST · строки 711–728

```
713 Объявляет — FProperty* IgnoreProtectedCheckProperty = FindFieldChecked<FProperty>(URemoteControlSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlSettings, bIgnoreProtectedCheck));
714 Объявляет — FFormatNamedArguments Arguments;
715 Вызывает Arguments.Add(TEXT("PropertyName"), IgnoreProtectedCheckProperty->GetDisplayNameText())
716 Объявляет — FText ProtectedIgnoredWarningText = FText::Format(LOCTEXT("RemoteControlProtectedIgnoredWarning", "Warning: The editor setting '{PropertyName}' is currently enabled\nThis will let properties with the protected flag be let through for certain checks"), Arguments);
718 Возвращает SNew(SWarningOrErrorBox) .Visibility_Lambda([](){ return GetDefault<URemoteControlSettings>()->bIgnoreProtectedCheck && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed; }) .MessageStyle(EMessageStyle::Warning) .Message(ProtectedIgnoredWarningText) [ SNew(SButton) .OnClicked(this, &SRemoteControlPanel::OnClickIgnoreWarnings) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("RemoteControlIgnoreWarningEnable", "Ignore")) ]
```

<a id="sym-897688"></a>

## SRemoteControlPanel::CreateProtectedIgnoredWarning::__anonb0a1edc10b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 719 · function

```
SRemoteControlPanel::CreateProtectedIgnoredWarning::__anonb0a1edc10b02()
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — []
719 Возвращает GetDefault<URemoteControlSettings>()->bIgnoreProtectedCheck && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897689"></a>

## SRemoteControlPanel::CreateGetterSetterIgnoredWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 730 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateGetterSetterIgnoredWarning() const
```

AST · строки 730–747

```
732 Объявляет — FProperty* IgnoreGetterSetterCheckProperty = FindFieldChecked<FProperty>(URemoteControlSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(URemoteControlSettings, bIgnoreGetterSetterCheck));
733 Объявляет — FFormatNamedArguments Arguments;
734 Вызывает Arguments.Add(TEXT("PropertyName"), IgnoreGetterSetterCheckProperty->GetDisplayNameText())
735 Объявляет — FText ProtectedIgnoredWarningText = FText::Format(LOCTEXT("RemoteControlGetterSetterIgnoredWarning", "Warning: The editor setting '{PropertyName}' is currently enabled\nThis will let properties which have Getter/Setter let through for certain checks"), Arguments);
737 Возвращает SNew(SWarningOrErrorBox) .Visibility_Lambda([](){ return GetDefault<URemoteControlSettings>()->bIgnoreGetterSetterCheck && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed; }) .MessageStyle(EMessageStyle::Warning) .Message(ProtectedIgnoredWarningText) [ SNew(SButton) .OnClicked(this, &SRemoteControlPanel::OnClickIgnoreWarnings) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("RemoteControlIgnoreWarningEnable", "Ignore")) ]
```

<a id="sym-897690"></a>

## SRemoteControlPanel::CreateGetterSetterIgnoredWarning::__anonb0a1edc10c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 738 · function

```
SRemoteControlPanel::CreateGetterSetterIgnoredWarning::__anonb0a1edc10c02()
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — []
738 Возвращает GetDefault<URemoteControlSettings>()->bIgnoreGetterSetterCheck && !GetDefault<URemoteControlSettings>()->bIgnoreWarnings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897691"></a>

## SRemoteControlPanel::CreateExposeFunctionsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 749 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeFunctionsButton()
```

AST · строки 749–838

```
751 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
753 Вызывает SAssignNew(BlueprintPicker, SRCPanelFunctionPicker) .RemoteControlPanel(SharedThis(this)) .AllowDefaultObjects(true) .Label(LOCTEXT("FunctionLibrariesLabel", "Function Libraries")) .ObjectClass(UBlueprintFunctionLibrary::StaticClass()) .OnSelectFunction(this, &SRemoteControlPanel::ExposeFunction)
760 Вызывает SAssignNew(SubsystemFunctionPicker, SRCPanelFunctionPicker) .RemoteControlPanel(SharedThis(this)) .Label(LOCTEXT("SubsystemFunctionLabel", "Subsystem Functions")) .ObjectClass(USubsystem::StaticClass()) .OnSelectFunction(this, &SRemoteControlPanel::ExposeFunction)
766 Вызывает SAssignNew(ActorFunctionPicker, SRCPanelFunctionPicker) .RemoteControlPanel(SharedThis(this)) .Label(LOCTEXT("ActorFunctionsLabel", "Actor Functions")) .ObjectClass(AActor::StaticClass()) .OnSelectFunction(this, &SRemoteControlPanel::ExposeFunction)
772 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ExposeHeader", "Expose"))
774 Объявляет — constexpr bool bNoIndent = true;
775 Объявляет — constexpr bool bSearchable = false;
777 Объявляет — auto CreatePickerSubMenu = [this, bNoIndent, bSearchable, &MenuBuilder] (const FText& Label, const FText& ToolTip, const TSharedRef<SWidget>& Widget) { MenuBuilder.AddSubMenu( Label, ToolTip, FNewMenuDelegate::CreateLambda( [this, bNoIndent, bSearchable, Widget](FMenuBuilder& MenuBuilder) { MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable); FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation); } ) ); };
792 Вызывает CreatePickerSubMenu( LOCTEXT("BlueprintFunctionLibraryFunctionSubMenu", "Blueprint Function Library Function"), LOCTEXT("FunctionLibraryFunctionSubMenuToolTip", "Expose a function from a blueprint function library."), BlueprintPicker.ToSharedRef() )
798 Вызывает CreatePickerSubMenu( LOCTEXT("SubsystemFunctionSubMenu", "Subsystem Function"), LOCTEXT("SubsystemFunctionSubMenuToolTip", "Expose a function from a subsytem."), SubsystemFunctionPicker.ToSharedRef() )
804 Вызывает CreatePickerSubMenu( LOCTEXT("ActorFunctionSubMenu", "Actor Function"), LOCTEXT("ActorFunctionSubMenuToolTip", "Expose an actor's function."), ActorFunctionPicker.ToSharedRef() )
811 Вызывает MenuBuilder.EndSection()
813 Возвращает SAssignNew(ExposeFunctionsComboButton, SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Expose Functions"))) .IsEnabled_Lambda([this]() { return !IsModeActive(ERCPanelMode::Live); }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("GraphEditor.Function_16x")) ] ] .MenuContent() [ MenuBuilder.MakeWidget() ]
```

<a id="sym-897692"></a>

## SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 778 · function

```
SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10d02(const FText& Label, const FText& ToolTip, const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 778–790

```
777 Захват лямбды — [this, bNoIndent, bSearchable, &MenuBuilder]
779 Вызывает MenuBuilder.AddSubMenu( Label, ToolTip, FNewMenuDelegate::CreateLambda( [this, bNoIndent, bSearchable, Widget](FMenuBuilder& MenuBuilder) { MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable); FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation); } ) )
```

<a id="sym-897693"></a>

## SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10d02::__anonb0a1edc10e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 784 · function

```
SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10d02::__anonb0a1edc10e02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 784–787

```
783 Захват лямбды — [this, bNoIndent, bSearchable, Widget]
785 Вызывает MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable)
786 Вызывает FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation)
```

<a id="sym-897694"></a>

## SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 815 · function

```
SRemoteControlPanel::CreateExposeFunctionsButton::__anonb0a1edc10f02()
```

Лямбда AST · строки 815–815

```
815 Захват лямбды — [this]
815 Возвращает !IsModeActive(ERCPanelMode::Live)
```

<a id="sym-897695"></a>

## SRemoteControlPanel::CreateExposeActorsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 840 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeActorsButton()
```

AST · строки 840–939

```
842 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
844 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ExposeHeader", "Expose"))
846 Объявляет — constexpr bool bNoIndent = true;
847 Объявляет — constexpr bool bSearchable = false;
849 Объявляет — auto CreatePickerSubMenu = [this, bNoIndent, bSearchable, &MenuBuilder] (const FText& Label, const FText& ToolTip, const TSharedRef<SWidget>& Widget) { MenuBuilder.AddSubMenu( Label, ToolTip, FNewMenuDelegate::CreateLambda( [this, bNoIndent, bSearchable, Widget](FMenuBuilder& MenuBuilder) { MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable); FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation); } ) ); };
864 Объявляет — URemoteControlPreset* const Preset = GetPreset();
867 Если (!Preset || !Preset->IsEmbeddedPreset())
869   Вызывает MenuBuilder.AddWidget( SNew(SObjectPropertyEntryBox) .AllowedClass(AActor::StaticClass()) .OnObjectChanged(this, &SRemoteControlPanel::OnExposeActor) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .NewAssetFactories(TArray<UFactory*>()), LOCTEXT("ActorEntry", "Actor"))
879 Иначе
881   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SelectActor", "Select Actor"), LOCTEXT("SelectActorTooltip", "Select an actor to Remote Control."), FNewMenuDelegate::CreateSPLambda(this, [This=this](FMenuBuilder& SubMenuBuilder) { FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner"); FSceneOutlinerInitializationOptions InitOptions; constexpr bool bAllowPIE = false; UWorld* PresetWorld = URemoteControlPreset::GetWorld(This->GetPreset(), bAllowPIE); SubMenuBuilder.AddWidget( SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateSP(This, &SRemoteControlPanel::ExposeActor), PresetWorld ), FText::GetEmpty(), true, false ); } ) )
905 Вызывает CreatePickerSubMenu( LOCTEXT("ClassPickerEntry", "Actors By Class"), LOCTEXT("ClassPickerEntrySubMenuToolTip", "Expose all actors of the chosen class."), CreateExposeByClassWidget() )
912 Вызывает MenuBuilder.EndSection()
914 Возвращает SAssignNew(ExposeActorsComboButton, SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Expose Actors"))) .IsEnabled_Lambda([this]() { return !IsModeActive(ERCPanelMode::Live); }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("ClassIcon.Actor")) ] ] .MenuContent() [ MenuBuilder.MakeWidget() ]
```

<a id="sym-897696"></a>

## SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 850 · function

```
SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11002(const FText& Label, const FText& ToolTip, const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 850–862

```
849 Захват лямбды — [this, bNoIndent, bSearchable, &MenuBuilder]
851 Вызывает MenuBuilder.AddSubMenu( Label, ToolTip, FNewMenuDelegate::CreateLambda( [this, bNoIndent, bSearchable, Widget](FMenuBuilder& MenuBuilder) { MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable); FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation); } ) )
```

<a id="sym-897697"></a>

## SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11002::__anonb0a1edc11102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 856 · function

```
SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11002::__anonb0a1edc11102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 856–859

```
855 Захват лямбды — [this, bNoIndent, bSearchable, Widget]
857 Вызывает MenuBuilder.AddWidget(Widget, FText::GetEmpty(), bNoIndent, bSearchable)
858 Вызывает FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::Navigation)
```

<a id="sym-897698"></a>

## SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 886 · function

```
SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 886–900

```
885 Захват лямбды — [This=this]
887 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
888 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
889 Объявляет — constexpr bool bAllowPIE = false;
890 Объявляет — UWorld* PresetWorld = URemoteControlPreset::GetWorld(This->GetPreset(), bAllowPIE);
892 Вызывает SubMenuBuilder.AddWidget( SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateSP(This, &SRemoteControlPanel::ExposeActor), PresetWorld ), FText::GetEmpty(), true, false )
```

<a id="sym-897699"></a>

## SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 916 · function

```
SRemoteControlPanel::CreateExposeActorsButton::__anonb0a1edc11302()
```

Лямбда AST · строки 916–916

```
916 Захват лямбды — [this]
916 Возвращает !IsModeActive(ERCPanelMode::Live)
```

<a id="sym-897700"></a>

## SRemoteControlPanel::CreateExposeByClassWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 941 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeByClassWidget()
```

AST · строки 941–1007

```
943 Операция — class FActorClassInLevelFilter : public IClassViewerFilter { public: FActorClassInLevelFilter(const TSet<TWeakObjectPtr<const UClass>>& InClasses) : Classes(InClasses) { } virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) override { return Classes.Contains(TWeakObjectPtr<const UClass>{InClass}); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs) override { return false; } public: const TSet<TWeakObjectPtr<const UClass>>& Classes; }
965 Объявляет — TSharedPtr<FActorClassInLevelFilter> Filter = MakeShared<FActorClassInLevelFilter>(CachedClassesInLevel);
967 Объявляет — FClassViewerInitializationOptions Options;
969 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
970 Записывает в Options.bIsPlaceableOnly значение true
971 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
972 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::ListView
973 Записывает в Options.bShowObjectRootClass значение true
974 Записывает в Options.bShowNoneOption значение false
975 Записывает в Options.bShowUnloadedBlueprints значение false
978 Объявляет — TSharedRef<SWidget> Widget = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSPLambda(this, [This=this](UClass* ChosenClass) { constexpr bool bAllowPIE = false; if (UWorld* World = URemoteControlPreset::GetWorld(This->GetPreset(), bAllowPIE)) { for (TActorIterator<AActor> It(World, ChosenClass, EActorIteratorFlags::SkipPendingKill); It; ++It) { if (RemoteControlPanelUtils::IsExposableActor(*It)) { This->ExposeActor(*It); } } } if (This->ExposeActorsComboButton) { This->ExposeActorsComboButton->SetIsOpen(false); } }));
1000 Записывает в ClassPicker значение StaticCastSharedRef<SClassViewer>(Widget)
1002 Возвращает SNew(SBox) .MinDesiredWidth(200.f) [ Widget ]
```

<a id="sym-897701"></a>

## SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::FActorClassInLevelFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 946 · function

```
SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::FActorClassInLevelFilter(const TSet<TWeakObjectPtr<const UClass>> & InClasses)
```

AST · строки 946–949

```
947 Инициализирует — : Classes(InClasses)
948 Пустое тело функции.
```

<a id="sym-897702"></a>

## SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::IsClassAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 951 · function

```
bool SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат Classes.Contains с аргументами TWeakObjectPtr<const UClass>{InClass}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–954

```
953 Возвращает Classes.Contains(TWeakObjectPtr<const UClass>{InClass})
```

<a id="sym-897703"></a>

## SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 956 · function

```
bool SRemoteControlPanel::CreateExposeByClassWidget::FActorClassInLevelFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 956–959

```
958 Возвращает false
```

<a id="sym-897704"></a>

## SRemoteControlPanel::CreateExposeByClassWidget::__anonb0a1edc11402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 980 · function

```
SRemoteControlPanel::CreateExposeByClassWidget::__anonb0a1edc11402(UClass* ChosenClass)
```

Лямбда AST · строки 980–998

```
979 Захват лямбды — [This=this]
981 Объявляет — constexpr bool bAllowPIE = false;
983 Если (UWorld* World = URemoteControlPreset::GetWorld(This->GetPreset(), bAllowPIE))
985   Цикл — for (TActorIterator<AActor> It(World, ChosenClass, EActorIteratorFlags::SkipPendingKill); It; ++It)
987     Если (RemoteControlPanelUtils::IsExposableActor(*It))
989       Вызывает This->ExposeActor(*It)
994 Если (This->ExposeActorsComboButton)
996   Вызывает This->ExposeActorsComboButton->SetIsOpen(false)
```

<a id="sym-897705"></a>

## SRemoteControlPanel::CacheLevelClasses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1009 · function

```
void SRemoteControlPanel::CacheLevelClasses()
```

AST · строки 1009–1026

```
1011 Вызывает CachedClassesInLevel.Empty()
1012 Объявляет — constexpr bool bAllowPIE = false;
1014 Если (UWorld* World = URemoteControlPreset::GetWorld(GetPreset(), bAllowPIE))
1016   Цикл — for (TActorIterator<AActor> It(World, AActor::StaticClass(), EActorIteratorFlags::SkipPendingKill); It; ++It)
1018     Вызывает CacheActorClass(*It)
1021   Если (ClassPicker)
1023     Вызывает ClassPicker->Refresh()
```

<a id="sym-897706"></a>

## SRemoteControlPanel::OnActorAddedToLevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1028 · function

```
void SRemoteControlPanel::OnActorAddedToLevel(AActor * Actor)
```

AST · строки 1028–1040

```
1030 Если (Actor)
1032   Вызывает CacheActorClass(Actor)
1033   Если (ClassPicker)
1035     Вызывает ClassPicker->Refresh()
1038   Вызывает UpdateActorFunctionPicker()
```

<a id="sym-897707"></a>

## SRemoteControlPanel::OnLevelActorsRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1042 · function

```
void SRemoteControlPanel::OnLevelActorsRemoved(AActor * Actor)
```

AST · строки 1042–1053

```
1044 Если (Actor)
1046   Если (ClassPicker)
1048     Вызывает ClassPicker->Refresh()
1051   Вызывает UpdateActorFunctionPicker()
```

<a id="sym-897708"></a>

## SRemoteControlPanel::OnLevelActorListChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1055 · function

```
void SRemoteControlPanel::OnLevelActorListChanged()
```

Передаёт управление UpdateActorFunctionPicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1058

```
1057 Вызывает UpdateActorFunctionPicker()
```

<a id="sym-897709"></a>

## SRemoteControlPanel::CacheActorClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1060 · function

```
void SRemoteControlPanel::CacheActorClass(AActor * Actor)
```

AST · строки 1060–1072

```
1062 Если (RemoteControlPanelUtils::IsExposableActor(Actor))
1064   Объявляет — UClass* Class = Actor->GetClass();
1065   Тело цикла — do
1067     Вызывает CachedClassesInLevel.Emplace(Class)
1068     Записывает в Class значение Class->GetSuperClass()
1065   Условие продолжения — (Class != UObject::StaticClass() && Class != nullptr)
```

<a id="sym-897710"></a>

## SRemoteControlPanel::OnMapChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1074 · function

```
void SRemoteControlPanel::OnMapChange(uint32)
```

AST · строки 1074–1099

```
1076 Вызывает CacheLevelClasses()
1078 Если (ClassPicker)
1080   Вызывает ClassPicker->Refresh()
1083 Вызывает UpdateRebindButtonVisibility()
1086 Вызывает WidgetRegistry->Clear()
1088 Объявляет — const URemoteControlPreset* const Preset = GetPreset();
1093 Если (GWorld && (!Preset || !Preset->SelectedWorld.IsValid()))
1095   Вызывает UpdatePanelForWorld(GWorld)
1098 Вызывает Refresh()
```

<a id="sym-897711"></a>

## SRemoteControlPanel::BuildLogicModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1101 · function

```
TSharedRef<SWidget> SRemoteControlPanel::BuildLogicModeContent(const TSharedRef<SWidget> & InLogicPanel)
```

AST · строки 1101–1124

```
1103 Возвращает SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return IsModeActive(ERCPanelMode::Live) ? 0 : 1; }) + SWidgetSwitcher::Slot() [ InLogicPanel ] + SWidgetSwitcher::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) +SSplitter::Slot() .Value(0.4) [ EntityList.ToSharedRef() ] +SSplitter::Slot() .Value(0.6) [ InLogicPanel ] ]
```

<a id="sym-897712"></a>

## SRemoteControlPanel::BuildLogicModeContent::__anonb0a1edc11502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1104 · function

```
SRemoteControlPanel::BuildLogicModeContent::__anonb0a1edc11502()
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — [this]
1104 Возвращает IsModeActive(ERCPanelMode::Live) ? 0 : 1
```

<a id="sym-897713"></a>

## SRemoteControlPanel::BuildEntityDetailsModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1126 · function

```
TSharedRef<SWidget> SRemoteControlPanel::BuildEntityDetailsModeContent(const TAttribute<float> & InRatioTop,const TAttribute<float> & InRatioBottom)
```

AST · строки 1126–1149

```
1128 Возвращает SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) // Exposed entities List + SSplitter::Slot() .Value(InRatioTop) .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([](float InNewSize) { URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); Settings->TreeBindingSplitRatio = InNewSize; Settings->PostEditChange(); Settings->SaveConfig(); })) [ EntityList.ToSharedRef() ] // Entity Details + SSplitter::Slot() .Value(InRatioBottom) [ CreateEntityDetailsView() ]
```

<a id="sym-897714"></a>

## SRemoteControlPanel::BuildEntityDetailsModeContent::__anonb0a1edc11602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1134 · function

```
SRemoteControlPanel::BuildEntityDetailsModeContent::__anonb0a1edc11602(float InNewSize)
```

Лямбда AST · строки 1134–1139

```
1133 Захват лямбды — []
1135 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
1136 Записывает в Settings->TreeBindingSplitRatio значение InNewSize
1137 Вызывает Settings->PostEditChange()
1138 Вызывает Settings->SaveConfig()
```

<a id="sym-897715"></a>

## SRemoteControlPanel::BuildProtocolsModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1151 · function

```
TSharedRef<SWidget> SRemoteControlPanel::BuildProtocolsModeContent(const TAttribute<float> & InRatioTop,const TAttribute<float> & InRatioBottom)
```

AST · строки 1151–1174

```
1153 Возвращает SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) // Exposed entities List + SSplitter::Slot() .Value(InRatioTop) .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([](float InNewSize) { URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>(); Settings->TreeBindingSplitRatio = InNewSize; Settings->PostEditChange(); Settings->SaveConfig(); })) [ EntityList.ToSharedRef() ] // Protocol Details + SSplitter::Slot() .Value(InRatioBottom) [ EntityProtocolDetails.ToSharedRef() ]
```

<a id="sym-897716"></a>

## SRemoteControlPanel::BuildProtocolsModeContent::__anonb0a1edc11702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1159 · function

```
SRemoteControlPanel::BuildProtocolsModeContent::__anonb0a1edc11702(float InNewSize)
```

Лямбда AST · строки 1159–1164

```
1158 Захват лямбды — []
1160 Объявляет — URemoteControlSettings* Settings = GetMutableDefault<URemoteControlSettings>();
1161 Записывает в Settings->TreeBindingSplitRatio значение InNewSize
1162 Вызывает Settings->PostEditChange()
1163 Вызывает Settings->SaveConfig()
```

<a id="sym-897717"></a>

## SRemoteControlPanel::BuildLiveModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1176 · function

```
TSharedRef<SWidget> SRemoteControlPanel::BuildLiveModeContent(const TSharedRef<SWidget> & InLogicPanel)
```

AST · строки 1176–1192

```
1178 Возвращает SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) // Exposed entities List + SSplitter::Slot() .Value(0.5f) [ EntityList.ToSharedRef() ] // Logic Panel + SSplitter::Slot() .Value(0.5f) [ InLogicPanel ]
```

<a id="sym-897718"></a>

## SRemoteControlPanel::BuildSignaturesModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1194 · function

```
TSharedRef<SWidget> SRemoteControlPanel::BuildSignaturesModeContent()
```

Возвращает результат SignaturePanel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1197

```
1196 Возвращает SignaturePanel.ToSharedRef()
```

<a id="sym-897719"></a>

## SRemoteControlPanel::BindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1199 · function

```
void SRemoteControlPanel::BindRemoteControlCommands()
```

AST · строки 1199–1275

```
1201 Записывает в CommandList значение MakeShared<FUICommandList>()
1203 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
1205 Вызывает CommandList->MapAction( Commands.SavePreset, FExecuteAction::CreateSP(this, &SRemoteControlPanel::SaveAsset), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRemoteControlPanel::CanSaveAsset))
1212 Вызывает CommandList->MapAction( FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &SRemoteControlPanel::FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SRemoteControlPanel::CanFindInContentBrowser))
1217 Объявляет — auto MapModeAction = [&CommandList = CommandList, This=this](const TSharedPtr<FUICommandInfo>& InCommand, ERCPanelMode InMode) { CommandList->MapAction( InCommand, FExecuteAction::CreateSP(This, &SRemoteControlPanel::SetActiveMode, InMode), FCanExecuteAction::CreateSP(This, &SRemoteControlPanel::CanActivateMode, InMode), FIsActionChecked::CreateSP(This, &SRemoteControlPanel::IsModeActive, InMode), FIsActionButtonVisible::CreateSP(This, &SRemoteControlPanel::CanActivateMode, InMode)); };
1227 Вызывает MapModeAction(Commands.ActivateLogicMode , ERCPanelMode::Controller)
1228 Вызывает MapModeAction(Commands.ActivateDetailsMode , ERCPanelMode::EntityDetails)
1229 Вызывает MapModeAction(Commands.ActivateSignatureMode, ERCPanelMode::Signature)
1230 Вызывает MapModeAction(Commands.ActivateProtocolsMode, ERCPanelMode::Protocols)
1231 Вызывает MapModeAction(Commands.ActivateOutputLogMode, ERCPanelMode::OutputLog)
1233 Вызывает CommandList->MapAction( Commands.DeleteEntity, FExecuteAction::CreateSP(this, &SRemoteControlPanel::DeleteEntity_Execute), FCanExecuteAction::CreateSP(this, &SRemoteControlPanel::CanDeleteEntity))
1238 Вызывает CommandList->MapAction( Commands.RenameEntity, FExecuteAction::CreateSP(this, &SRemoteControlPanel::RenameEntity_Execute), FCanExecuteAction::CreateSP(this, &SRemoteControlPanel::CanRenameEntity))
1243 Вызывает CommandList->MapAction( Commands.ChangePropId, FExecuteAction::CreateSP(this, &SRemoteControlPanel::ChangePropertyId_Execute), FCanExecuteAction::CreateSP(this, &SRemoteControlPanel::CanChangePropertyId))
1248 Вызывает CommandList->MapAction( Commands.CopyItem, FExecuteAction::CreateSP(this, &SRemoteControlPanel::CopyItem_Execute), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRemoteControlPanel::CanCopyItem))
1255 Вызывает CommandList->MapAction( Commands.PasteItem, FExecuteAction::CreateSP(this, &SRemoteControlPanel::PasteItem_Execute), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRemoteControlPanel::CanPasteItem))
1262 Вызывает CommandList->MapAction( Commands.DuplicateItem, FExecuteAction::CreateSP(this, &SRemoteControlPanel::DuplicateItem_Execute), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRemoteControlPanel::CanDuplicateItem))
1269 Вызывает CommandList->MapAction( Commands.UpdateValue, FExecuteAction::CreateSP(this, &SRemoteControlPanel::UpdateValue_Execute), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRemoteControlPanel::CanUpdateValue))
```

<a id="sym-897720"></a>

## SRemoteControlPanel::BindRemoteControlCommands::__anonb0a1edc11802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1218 · function

```
SRemoteControlPanel::BindRemoteControlCommands::__anonb0a1edc11802(const TSharedPtr<FUICommandInfo>& InCommand, ERCPanelMode InMode)
```

Лямбда AST · строки 1218–1225

```
1217 Захват лямбды — [&CommandList = CommandList, This=this]
1219 Вызывает CommandList->MapAction( InCommand, FExecuteAction::CreateSP(This, &SRemoteControlPanel::SetActiveMode, InMode), FCanExecuteAction::CreateSP(This, &SRemoteControlPanel::CanActivateMode, InMode), FIsActionChecked::CreateSP(This, &SRemoteControlPanel::IsModeActive, InMode), FIsActionButtonVisible::CreateSP(This, &SRemoteControlPanel::CanActivateMode, InMode))
```

<a id="sym-897721"></a>

## SRemoteControlPanel::OnObjectReplaced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1277 · function

```
void SRemoteControlPanel::OnObjectReplaced(const TMap<UObject *,UObject * > & InObjectReplaced)
```

AST · строки 1277–1299

```
1279 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1280 Если (!WidgetRegistry.IsValid() || !Preset || !Preset->SelectedWorld.IsValid())
1282   Завершает вызов без значения
1285 Перебор — for (TWeakPtr<FRemoteControlField> FieldWeak : Preset->GetExposedEntities<FRemoteControlField>())
1287   Если (const TSharedPtr<FRemoteControlField> Field = FieldWeak.Pin())
1289     Объявляет — const UObject* BoundObject = Field->GetBoundObjectForWorld(Preset->SelectedWorld.Get());
1290     Перебор — for (const TPair<UObject*, UObject*>& ObjectReplaced : InObjectReplaced)
1292       Если (ObjectReplaced.Value == BoundObject)
1294         Вызывает WidgetRegistry->UpdateGeneratorAndTreeCache(ObjectReplaced.Key, ObjectReplaced.Value, Field->FieldPathInfo.ToPathPropertyString())
```

<a id="sym-897722"></a>

## SRemoteControlPanel::PostPIEStarted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1301 · function

```
void SRemoteControlPanel::PostPIEStarted(const bool bInIsSimulating)
```

AST · строки 1301–1323

```
1303 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1306 Если (!Preset || bInIsSimulating)
1308   Завершает вызов без значения
1312 Объявляет — const UWorld* PresetWorld = Preset->SelectedWorld.Get();
1313 Если (PresetWorld && PresetWorld->WorldType == EWorldType::PIE)
1315   Завершает вызов без значения
1319 Если (FWorldContext* PIEWorldContext = GEditor->GetWorldContextFromPIEInstance(0))
1321   Вызывает UpdatePanelForWorld(PIEWorldContext->World())
```

<a id="sym-897723"></a>

## SRemoteControlPanel::PostLoadMapWithWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1325 · function

```
void SRemoteControlPanel::PostLoadMapWithWorld(UWorld * InWorld)
```

AST · строки 1325–1339

```
1327 Если (!InWorld || InWorld->WorldType != EWorldType::PIE)
1329   Завершает вызов без значения
1332 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1334 Объявляет — const UWorld* const SelectedWorld = Preset ? Preset->SelectedWorld.Get() : nullptr;
1335 Если (SelectedWorld && SelectedWorld->WorldType == EWorldType::PIE)
1337   Вызывает UpdatePanelForWorld(InWorld)
```

<a id="sym-897724"></a>

## SRemoteControlPanel::OnEndPIE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1341 · function

```
void SRemoteControlPanel::OnEndPIE(const bool bInIsSimulating)
```

AST · строки 1341–1363

```
1344 Если (bInIsSimulating)
1346   Завершает вызов без значения
1349 Если (URemoteControlPreset* const Preset = GetPreset())
1352   Объявляет — const UWorld* PresetWorld = Preset->SelectedWorld.Get();
1353   Если (PresetWorld && PresetWorld->WorldType != EWorldType::PIE)
1355     Завершает вызов без значения
1359 Если (GEditor)
1361   Вызывает UpdatePanelForWorld(GEditor->EditorWorld)
```

<a id="sym-897725"></a>

## SRemoteControlPanel::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1365 · function

```
void SRemoteControlPanel::RegisterEvents()
```

AST · строки 1365–1393

```
1367 Вызывает FEditorDelegates::MapChange.AddSP(this, &SRemoteControlPanel::OnMapChange)
1369 Если (GEditor)
1371   Вызывает GEditor->OnBlueprintReinstanced().AddSP(this, &SRemoteControlPanel::OnBlueprintReinstanced)
1374 Если (GEngine)
1376   Вызывает GEngine->OnLevelActorAdded().AddSP(this, &SRemoteControlPanel::OnActorAddedToLevel)
1377   Вызывает GEngine->OnLevelActorListChanged().AddSP(this, &SRemoteControlPanel::OnLevelActorListChanged)
1378   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SRemoteControlPanel::OnLevelActorsRemoved)
1381 Если (URemoteControlPreset* Preset = GetPreset())
1383   Вызывает Preset->OnEntityExposed().AddSP(this, &SRemoteControlPanel::OnEntityExposed)
1384   Вызывает Preset->OnEntityUnexposed().AddSP(this, &SRemoteControlPanel::OnEntityUnexposed)
1387 Вызывает UMaterial::OnMaterialCompilationFinished().AddSP(this, &SRemoteControlPanel::OnMaterialCompiled)
1388 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SRemoteControlPanel::OnObjectReplaced)
1390 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddSP(this, &SRemoteControlPanel::PostLoadMapWithWorld)
1391 Вызывает FEditorDelegates::PostPIEStarted.AddSP(this, &SRemoteControlPanel::PostPIEStarted)
1392 Вызывает FEditorDelegates::EndPIE.AddSP(this, &SRemoteControlPanel::OnEndPIE)
```

<a id="sym-897726"></a>

## SRemoteControlPanel::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1395 · function

```
void SRemoteControlPanel::UnregisterEvents()
```

AST · строки 1395–1422

```
1397 Если (URemoteControlPreset* Preset = GetPreset())
1399   Вызывает Preset->OnEntityExposed().RemoveAll(this)
1400   Вызывает Preset->OnEntityUnexposed().RemoveAll(this)
1403 Если (GEngine)
1405   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
1406   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
1407   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
1410 Если (GEditor)
1412   Вызывает GEditor->OnBlueprintReinstanced().RemoveAll(this)
1415 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
1416 Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
1417 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
1419 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
1420 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
1421 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-897727"></a>

## SRemoteControlPanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1424 · function

```
void SRemoteControlPanel::Refresh()
```

AST · строки 1424–1447

```
1426 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRemoteControlPanel::Refresh)
1429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRemoteControlPanel::RefreshBlueprintPicker)
1430 Вызывает BlueprintPicker->Refresh()
1433 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRemoteControlPanel::RefreshActorFunctionPicker)
1434 Вызывает ActorFunctionPicker->Refresh()
1437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRemoteControlPanel::RefreshSubsystemFunctionPicker)
1438 Вызывает SubsystemFunctionPicker->Refresh()
1441 Вызывает EntityList->Refresh()
1443 Если (ControllerPanel.IsValid())
1445   Вызывает ControllerPanel->Refresh()
```

<a id="sym-897728"></a>

## SRemoteControlPanel::AddToolbarWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1449 · function

```
void SRemoteControlPanel::AddToolbarWidget(TSharedRef<SWidget> Widget)
```

Передаёт управление ToolbarWidgets.AddUnique с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 1449–1452

```
1451 Вызывает ToolbarWidgets.AddUnique(Widget)
```

<a id="sym-897729"></a>

## SRemoteControlPanel::RemoveAllToolbarWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1454 · function

```
void SRemoteControlPanel::RemoveAllToolbarWidgets()
```

Передаёт управление ToolbarWidgets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1454–1457

```
1456 Вызывает ToolbarWidgets.Empty()
```

<a id="sym-897730"></a>

## SRemoteControlPanel::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1459 · function

```
void SRemoteControlPanel::Unexpose(const FRCExposesPropertyArgs & InPropertyArgs)
```

AST · строки 1459–1514

```
1461 Если (!InPropertyArgs.IsValid())
1463   Завершает вызов без значения
1466 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1467 Если (!Preset)
1469   Завершает вызов без значения
1472 Объявляет — auto CheckAndUnexpose = [Preset](TArray<UObject*> InOuterObjects, const FString& InPath, bool bInUsingDuplicatesInPath) { // Find an exposed property with the same path. TArray<TSharedPtr<FRemoteControlProperty>, TInlineAllocator<1>> PotentialMatches; for (const TWeakPtr<FRemoteControlProperty>& WeakProperty : Preset->GetExposedEntities<FRemoteControlProperty>()) { if (TSharedPtr<FRemoteControlProperty> Property = WeakProperty.Pin()) { // If that was exposed by property path it should be checked by the full path with duplicated like propertypath.propertypath[0] // If that was exposed by the owner object it should be without duplicated in the path, just propertypath[0] const bool bIsBound = bInUsingDuplicatesInPath ? Property->CheckIsBoundToPropertyPath(InPath) : Property->CheckIsBoundToString(InPath); if (bIsBound) { PotentialMatches.Add(Property); } } } for (const TSharedPtr<FRemoteControlProperty>& Property : PotentialMatches) { if (Property->ContainsBoundObjects(InOuterObjects)) { Preset->Unexpose(Property->GetId()); } } };
1499 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
1501 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
1503   Объявляет — TArray<UObject*> OuterObjects;
1504   Вызывает InPropertyArgs.PropertyHandle->GetOuterObjects(OuterObjects)
1506   Объявляет — constexpr bool bUsingDuplicatesInPath = true;
1507   Вызывает CheckAndUnexpose(OuterObjects, InPropertyArgs.PropertyHandle->GeneratePathToProperty(), bUsingDuplicatesInPath)
1509 Иначе
1509   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
1511     Объявляет — constexpr bool bUsingDuplicatesInPath = false;
1512     Вызывает CheckAndUnexpose({ InPropertyArgs.OwnerObject.Get()}, InPropertyArgs.PropertyPath, bUsingDuplicatesInPath)
```

<a id="sym-897731"></a>

## SRemoteControlPanel::Unexpose::__anonb0a1edc11902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1473 · function

```
SRemoteControlPanel::Unexpose::__anonb0a1edc11902(TArray<UObject*> InOuterObjects, const FString& InPath, bool bInUsingDuplicatesInPath)
```

Лямбда AST · строки 1473–1497

```
1472 Захват лямбды — [Preset]
1475 Объявляет — TArray<TSharedPtr<FRemoteControlProperty>, TInlineAllocator<1>> PotentialMatches;
1476 Перебор — for (const TWeakPtr<FRemoteControlProperty>& WeakProperty : Preset->GetExposedEntities<FRemoteControlProperty>())
1478   Если (TSharedPtr<FRemoteControlProperty> Property = WeakProperty.Pin())
1482     Объявляет — const bool bIsBound = bInUsingDuplicatesInPath ? Property->CheckIsBoundToPropertyPath(InPath) : Property->CheckIsBoundToString(InPath);
1483     Если (bIsBound)
1485       Вызывает PotentialMatches.Add(Property)
1490 Перебор — for (const TSharedPtr<FRemoteControlProperty>& Property : PotentialMatches)
1492   Если (Property->ContainsBoundObjects(InOuterObjects))
1494     Вызывает Preset->Unexpose(Property->GetId())
```

<a id="sym-897732"></a>

## SRemoteControlPanel::OnLogCheckboxToggle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1516 · function

```
void SRemoteControlPanel::OnLogCheckboxToggle(ECheckBoxState InState)
```

AST · строки 1516–1521

```
1518 Объявляет — const bool bEnableLog = InState == ECheckBoxState::Checked;
1519 Вызывает FRemoteControlLogger::Get().EnableLog(bEnableLog)
1520 Вызывает SetActiveMode(bEnableLog ? ERCPanelMode::OutputLog : ERCPanelMode::Controller)
```

<a id="sym-897733"></a>

## SRemoteControlPanel::OnBlueprintReinstanced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1523 · function

```
void SRemoteControlPanel::OnBlueprintReinstanced()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1523–1526

```
1525 Вызывает Refresh()
```

<a id="sym-897734"></a>

## SRemoteControlPanel::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1528 · function

```
void SRemoteControlPanel::ExposeProperty(UObject * Object,FRCFieldPathInfo Path,FString InDesiredName)
```

AST · строки 1528–1538

```
1530 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1531 Если (Preset && Path.Resolve(Object))
1533   Объявляет — FRemoteControlPresetExposeArgs Args;
1534   Записывает в Args.Label значение InDesiredName
1535   Записывает в Args.GroupId значение GetSelectedGroup()
1536   Вызывает Preset->ExposeProperty(Object, MoveTemp(Path), MoveTemp(Args))
```

<a id="sym-897735"></a>

## SRemoteControlPanel::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1540 · function

```
void SRemoteControlPanel::ExposeFunction(UObject * Object,UFunction * Function)
```

AST · строки 1540–1559

```
1542 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1543 Если (!Preset)
1545   Завершает вызов без значения
1548 Если (ExposeFunctionsComboButton)
1550   Вызывает ExposeFunctionsComboButton->SetIsOpen(false)
1553 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExposeFunction", "ExposeFunction"));
1554 Вызывает Preset->Modify()
1556 Объявляет — FRemoteControlPresetExposeArgs Args;
1557 Записывает в Args.GroupId значение GetSelectedGroup()
1558 Вызывает Preset->ExposeFunction(Object, Function, MoveTemp(Args))
```

<a id="sym-897736"></a>

## SRemoteControlPanel::OnExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1561 · function

```
void SRemoteControlPanel::OnExposeActor(const FAssetData & AssetData)
```

AST · строки 1561–1564

```
1563 Вызывает ExposeActor(Cast<AActor>(AssetData.GetAsset()))
```

<a id="sym-897737"></a>

## SRemoteControlPanel::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1566 · function

```
void SRemoteControlPanel::ExposeActor(AActor * Actor)
```

AST · строки 1566–1586

```
1568 Если (!Actor)
1570   Завершает вызов без значения
1573 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1574 Если (!Preset)
1576   Завершает вызов без значения
1579 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExposeActor", "Expose Actor"));
1580 Вызывает Preset->Modify()
1582 Объявляет — FRemoteControlPresetExposeArgs Args;
1583 Записывает в Args.GroupId значение GetSelectedGroup()
1585 Вызывает Preset->ExposeActor(Actor, Args)
```

<a id="sym-897738"></a>

## SRemoteControlPanel::CreateEntityDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1588 · function

```
TSharedRef<SWidget> SRemoteControlPanel::CreateEntityDetailsView()
```

AST · строки 1588–1633

```
1590 Записывает в WrappedEntityDetailsView значение SNew(SBorder) .BorderImage(&RCPanelStyle->ContentAreaBrush) .Padding(RCPanelStyle->PanelPadding)
1595 Объявляет — TSharedRef<SRCMinorPanel> EntityDetailsDockPanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("EntityDetailsLabel", "Details")) [ WrappedEntityDetailsView.ToSharedRef() ];
1602 Объявляет — const TSharedRef<SWidget> DetailsIcon = SNew(SImage) .Image(FAppStyle::Get().GetBrush("LevelEditor.Tabs.Details")) .ColorAndOpacity(FSlateColor::UseForeground());
1606 Вызывает EntityDetailsDockPanel->AddHeaderToolbarItem(EToolbar::Left, DetailsIcon)
1608 Объявляет — FDetailsViewArgs Args;
1609 Записывает в Args.bShowOptions значение false
1610 Записывает в Args.bAllowFavoriteSystem значение false
1611 Записывает в Args.bAllowSearch значение false
1612 Записывает в Args.bShowScrollBar значение false
1614 Записывает в EntityDetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateStructureDetailView(MoveTemp(Args), FStructureDetailsViewArgs(), nullptr)
1616 Вызывает UpdateEntityDetailsView(EntityList->GetSelectedEntity())
1618 Объявляет — const bool bCanShowDetailsView = LastSelectedEntity.IsValid() && (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::Group) && (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::FieldChild);
1620 Если (bCanShowDetailsView)
1622   Если (ensure(EntityDetailsView && EntityDetailsView->GetWidget()))
1624     Вызывает WrappedEntityDetailsView->SetContent(EntityDetailsView->GetWidget().ToSharedRef())
1627 Иначе
1629   Вызывает WrappedEntityDetailsView->SetContent(CreateNoneSelectedWidget())
1632 Возвращает EntityDetailsDockPanel
```

<a id="sym-897739"></a>

## SRemoteControlPanel::UpdateEntityDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1635 · function

```
void SRemoteControlPanel::UpdateEntityDetailsView(const TSharedPtr<SRCPanelTreeNode> & SelectedNode)
```

AST · строки 1635–1705

```
1637 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1638 Если (!Preset)
1640   Завершает вызов без значения
1643 Объявляет — TSharedPtr<FStructOnScope> SelectedEntityPtr;
1645 Записывает в LastSelectedEntity значение SelectedNode
1647 Если (LastSelectedEntity)
1649   Если (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::Group && LastSelectedEntity->GetRCType() != SRCPanelTreeNode::FieldChild && LastSelectedEntity->GetRCType() != SRCPanelTreeNode::FieldGroup)
1653     Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = Preset->GetExposedEntity<FRemoteControlEntity>(LastSelectedEntity->GetRCId()).Pin();
1654     Записывает в SelectedEntityPtr значение RemoteControlPanelUtils::GetEntityOnScope(Entity, Preset->GetExposedEntityType(LastSelectedEntity->GetRCId()))
1658 Объявляет — const bool bCanShowDetailsView = LastSelectedEntity.IsValid() && (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::Group) && (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::FieldChild);
1660 Если (bCanShowDetailsView)
1662   Если (EntityDetailsView)
1664     Вызывает EntityDetailsView->SetStructureData(SelectedEntityPtr)
1666     Вызывает WrappedEntityDetailsView->SetContent(EntityDetailsView->GetWidget().ToSharedRef())
1669 Иначе
1671   Если (EntityDetailsView)
1673     Вызывает EntityDetailsView->SetStructureData(nullptr)
1676   Вызывает WrappedEntityDetailsView->SetContent(CreateNoneSelectedWidget())
1679 Объявляет — static const FName ProtocolWidgetsModuleName = "RemoteControlProtocolWidgets";
1680 Если (LastSelectedEntity.IsValid() && FModuleManager::Get().IsModuleLoaded(ProtocolWidgetsModuleName))
1682   Если (const TSharedPtr<FRemoteControlEntity> RCEntity = Preset->GetExposedEntity(LastSelectedEntity->GetRCId()).Pin())
1684     Если (RCEntity->IsBound())
1686       Объявляет — IRemoteControlProtocolWidgetsModule& ProtocolWidgetsModule = FModuleManager::LoadModuleChecked<IRemoteControlProtocolWidgetsModule>(ProtocolWidgetsModuleName);
1687       Вызывает EntityProtocolDetails->SetContent(ProtocolWidgetsModule.GenerateDetailsForEntity(Preset, RCEntity->GetId()))
1689     Иначе
1691       Вызывает EntityProtocolDetails->SetContent(CreateNoneSelectedWidget())
1695 Иначе
1697   Вызывает EntityProtocolDetails->SetContent(CreateNoneSelectedWidget())
1701 Если (EntityList.IsValid())
1703   Вызывает EntityList->UpdateSearch()
```

<a id="sym-897740"></a>

## SRemoteControlPanel::UpdateRebindButtonVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1707 · function

```
void SRemoteControlPanel::UpdateRebindButtonVisibility()
```

AST · строки 1707–1725

```
1709 Если (URemoteControlPreset* Preset = GetPreset())
1711   Перебор — for (TWeakPtr<FRemoteControlEntity> WeakEntity : Preset->GetExposedEntities<FRemoteControlEntity>())
1713     Если (TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
1715       Если (!Entity->IsBound())
1717         Записывает в bShowRebindButton значение true
1718         Завершает вызов без значения
1724 Записывает в bShowRebindButton значение false
```

<a id="sym-897741"></a>

## SRemoteControlPanel::OnClickRebindAllButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1727 · function

```
FReply SRemoteControlPanel::OnClickRebindAllButton()
```

AST · строки 1727–1736

```
1729 Если (URemoteControlPreset* Preset = GetPreset())
1731   Вызывает Preset->RebindUnboundEntities()
1733   Вызывает UpdateRebindButtonVisibility()
1735 Возвращает FReply::Handled()
```

<a id="sym-897742"></a>

## SRemoteControlPanel::UpdateActorFunctionPicker

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1738 · function

```
void SRemoteControlPanel::UpdateActorFunctionPicker()
```

AST · строки 1738–1751

```
1740 Если (GEditor && ActorFunctionPicker && !NextTickTimerHandle.IsValid())
1742   Записывает в NextTickTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([WeakPanelPtr = TWeakPtr<SRemoteControlPanel>(StaticCastSharedRef<SRemoteControlPanel>(AsShared()))]() { if (TSharedPtr<SRemoteControlPanel> PanelPtr = WeakPanelPtr.Pin()) { PanelPtr->ActorFunctionPicker->Refresh(); PanelPtr->NextTickTimerHandle.Invalidate(); } }))
```

<a id="sym-897743"></a>

## SRemoteControlPanel::UpdateActorFunctionPicker::__anonb0a1edc11a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1743 · function

```
SRemoteControlPanel::UpdateActorFunctionPicker::__anonb0a1edc11a02()
```

Лямбда AST · строки 1743–1749

```
1742 Захват лямбды — [WeakPanelPtr = TWeakPtr<SRemoteControlPanel>(StaticCastSharedRef<SRemoteControlPanel>(AsShared()))]
1744 Если (TSharedPtr<SRemoteControlPanel> PanelPtr = WeakPanelPtr.Pin())
1746   Вызывает PanelPtr->ActorFunctionPicker->Refresh()
1747   Вызывает PanelPtr->NextTickTimerHandle.Invalidate()
```

<a id="sym-897744"></a>

## SRemoteControlPanel::OnEntityExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1753 · function

```
void SRemoteControlPanel::OnEntityExposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

Передаёт управление CachedExposedPropertyArgs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1753–1756

```
1755 Вызывает CachedExposedPropertyArgs.Empty()
```

<a id="sym-897745"></a>

## SRemoteControlPanel::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1758 · function

```
void SRemoteControlPanel::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

Передаёт управление CachedExposedPropertyArgs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1758–1761

```
1760 Вызывает CachedExposedPropertyArgs.Empty()
```

<a id="sym-897746"></a>

## SRemoteControlPanel::OnClickSettingsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1763 · function

```
FReply SRemoteControlPanel::OnClickSettingsButton()
```

AST · строки 1763–1767

```
1765 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Remote Control")
1766 Возвращает FReply::Handled()
```

<a id="sym-897747"></a>

## SRemoteControlPanel::OnMaterialCompiled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1769 · function

```
void SRemoteControlPanel::OnMaterialCompiled(UMaterialInterface * MaterialInterface)
```

Выполняет присваивание bMaterialsCompiledThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1769–1772

```
1771 Записывает в bMaterialsCompiledThisFrame значение true
```

<a id="sym-897748"></a>

## SRemoteControlPanel::TriggerMaterialCompiledRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1774 · function

```
void SRemoteControlPanel::TriggerMaterialCompiledRefresh()
```

AST · строки 1774–1808

```
1776 Объявляет — bool bTriggerRefresh = true;
1779 Если (TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)))
1781   Объявляет — const TArray<TSharedRef<SWindow>>& ChildWindows = Window->GetChildWindows();
1785   Если (ChildWindows.Num())
1787     Записывает в bTriggerRefresh значение false
1789     Если (!ChildWindows[0]->GetOnWindowClosedEvent().IsBound())
1791       Вызывает ChildWindows[0]->GetOnWindowClosedEvent().AddLambda([WeakThis = TWeakPtr<SRemoteControlPanel>(SharedThis(this))](const TSharedRef<SWindow>&) { if (TSharedPtr<SRemoteControlPanel> Panel = WeakThis.Pin()) { Panel->WidgetRegistry->Clear(); Panel->Refresh(); } })
1803 Если (bTriggerRefresh)
1805   Вызывает WidgetRegistry->Clear()
1806   Вызывает Refresh()
```

<a id="sym-897749"></a>

## SRemoteControlPanel::TriggerMaterialCompiledRefresh::__anonb0a1edc11b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1792 · function

```
SRemoteControlPanel::TriggerMaterialCompiledRefresh::__anonb0a1edc11b02(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 1792–1798

```
1791 Захват лямбды — [WeakThis = TWeakPtr<SRemoteControlPanel>(SharedThis(this))]
1793 Если (TSharedPtr<SRemoteControlPanel> Panel = WeakThis.Pin())
1795   Вызывает Panel->WidgetRegistry->Clear()
1796   Вызывает Panel->Refresh()
```

<a id="sym-897750"></a>

## SRemoteControlPanel::RegisterDefaultToolBar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1811 · function

```
void SRemoteControlPanel::RegisterDefaultToolBar()
```

AST · строки 1811–1825

```
1813 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1814 Если (!ToolMenus->IsMenuRegistered(DefaultRemoteControlPanelToolBarName))
1816   Объявляет — UToolMenu* ToolbarMenu = ToolMenus->RegisterMenu(DefaultRemoteControlPanelToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
1817   Вызывает check(ToolbarMenu)
1818   Записывает в ToolbarMenu->StyleName значение "AssetEditorToolbar"
1820   Объявляет — FToolMenuSection& AssetSection = ToolbarMenu->AddSection("Asset");
1821   Вызывает AssetSection.AddEntry(FToolMenuEntry::InitToolBarButton(FRemoteControlCommands::Get().SavePreset, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Save"))))
1822   Вызывает AssetSection.AddEntry(FToolMenuEntry::InitToolBarButton(FGlobalEditorCommonCommands::Get().FindInContentBrowser))
1823   Вызывает AssetSection.AddSeparator("Common")
```

<a id="sym-897751"></a>

## SRemoteControlPanel::GenerateToolbar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1827 · function

```
void SRemoteControlPanel::GenerateToolbar()
```

AST · строки 1827–1996

```
1829 Вызывает RegisterDefaultToolBar()
1831 Записывает в ToolbarWidgetContent значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0) [ SNullWidget::NullWidget ]
1838 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1840 Объявляет — UToolMenu* GeneratedToolbar = ToolMenus->FindMenu(DefaultRemoteControlPanelToolBarName);
1842 Записывает в GeneratedToolbar->Context значение FToolMenuContext(CommandList)
1844 Объявляет — TSharedRef<class SWidget> ToolBarWidget = ToolMenus->GenerateWidget(GeneratedToolbar);
1846 Объявляет — TSharedRef<SWidget> MiscWidgets = SNullWidget::NullWidget;
1848 Если (ToolbarWidgets.Num() > 0)
1850   Объявляет — TSharedRef<SHorizontalBox> MiscWidgetsHBox = SNew(SHorizontalBox);
1852   Цикл — for (int32 WidgetIdx = 0; WidgetIdx < ToolbarWidgets.Num(); ++WidgetIdx)
1854     Операция — MiscWidgetsHBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Thickness(1.5f) .Orientation(EOrientation::Orient_Vertical) ]
1865     Операция — MiscWidgetsHBox->AddSlot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ ToolbarWidgets[WidgetIdx] ]
1874   Записывает в MiscWidgets значение MiscWidgetsHBox
1877 Объявляет — URemoteControlPreset* const Preset = GetPreset();
1878 Если (Preset && !Preset->SelectedWorld.IsValid())
1880   Записывает в Preset->SelectedWorld значение Preset->GetWorld(true)
1883 Если (Preset && Preset->SelectedWorld.IsValid())
1885   Записывает в SelectedWorldName значение Preset->SelectedWorld->StreamingLevelsPrefix + Preset->SelectedWorld->GetName()
1887 Иначе
1889   Записывает в SelectedWorldName значение TEXT("WORLD NOT FOUND")
1892 Записывает в Toolbar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ToolBarWidget ] + SHorizontalBox::Slot() .Padding(5.f, 0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SRemoteControlPanel::HandlePresetName) ] + SHorizontalBox::Slot() .Padding(5.f, 0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .ToolTipText(LOCTEXT("RSWorldSelectorTooltip", "Select World to Control")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 1.f)) .OnGetMenuContent(this, &SRemoteControlPanel::OnGetSelectedWorldButtonContent) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this] () { return FText::FromString(SelectedWorldName); }) ] ] + SHorizontalBox::Slot() .Padding(5.f, 0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SSpacer) ] // Companion Separator (Rebind All) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Thickness(1.5f) .Orientation(EOrientation::Orient_Vertical) .Visibility_Lambda([this]() { return bShowRebindButton ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Rebind All (Statically added here as we cannot probagagte visibility to its companion separator when dynamically added.) + SHorizontalBox::Slot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .Visibility_Lambda([this]() { return bShowRebindButton ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked(this, &SRemoteControlPanel::OnClickRebindAllButton) .ContentPadding(2.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Link")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 2.f) .FillWidth(1.f) [ SNew(STextBlock) .ToolTipText(LOCTEXT("RebindButtonToolTip", "Attempt to rebind all unbound entites of the preset.")) .Text(LOCTEXT("RebindButtonText", "Rebind All")) .TextStyle(&RCPanelStyle->PanelTextStyle) ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ MiscWidgets ]
1992 Если (ToolbarWidgetContent.IsValid())
1994   Вызывает ToolbarWidgetContent->SetContent(Toolbar.ToSharedRef())
```

<a id="sym-897752"></a>

## SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1926 · function

```
SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11c02()
```

Лямбда AST · строки 1926–1926

```
1926 Захват лямбды — [this]
1926 Возвращает FText::FromString(SelectedWorldName)
```

<a id="sym-897753"></a>

## SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1947 · function

```
SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11d02()
```

Лямбда AST · строки 1947–1947

```
1947 Захват лямбды — [this]
1947 Возвращает bShowRebindButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897754"></a>

## SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1957 · function

```
SRemoteControlPanel::GenerateToolbar::__anonb0a1edc11e02()
```

Лямбда AST · строки 1957–1957

```
1957 Захват лямбды — [this]
1957 Возвращает bShowRebindButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-897755"></a>

## SRemoteControlPanel::RegisterAuxiliaryToolBar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 1998 · function

```
void SRemoteControlPanel::RegisterAuxiliaryToolBar()
```

AST · строки 1998–2028

```
2000 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2001 Если (!ToolMenus || ToolMenus->IsMenuRegistered(AuxiliaryRemoteControlPanelToolBarName))
2003   Завершает вызов без значения
2006 Объявляет — UToolMenu* ToolbarBuilder = ToolMenus->RegisterMenu(AuxiliaryRemoteControlPanelToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
2007 Если (!ensure(ToolbarBuilder))
2009   Завершает вызов без значения
2012 Записывает в ToolbarBuilder->StyleName значение "ContentBrowser.ToolBar"
2014 Объявляет — FToolMenuSection& ToolsSection = ToolbarBuilder->AddSection("Tools");
2016 Объявляет — auto AddModeEntry = [&ToolsSection](const TSharedPtr<FUICommandInfo>& InCommand, FSlateIcon InIcon) { ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(InCommand, TAttribute<FText>(), TAttribute<FText>(), InIcon)); };
2021 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
2023 Вызывает AddModeEntry(Commands.ActivateLogicMode , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GraphEditor.StateMachine_16x")))
2024 Вызывает AddModeEntry(Commands.ActivateDetailsMode , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.Tabs.Details")))
2025 Вызывает AddModeEntry(Commands.ActivateSignatureMode, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GraphEditor.Function_16x")))
2026 Вызывает AddModeEntry(Commands.ActivateProtocolsMode, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.Tabs.StatsViewer")))
2027 Вызывает AddModeEntry(Commands.ActivateOutputLogMode, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("MessageLog.TabIcon")))
```

<a id="sym-897756"></a>

## SRemoteControlPanel::RegisterAuxiliaryToolBar::__anonb0a1edc11f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2017 · function

```
SRemoteControlPanel::RegisterAuxiliaryToolBar::__anonb0a1edc11f02(const TSharedPtr<FUICommandInfo>& InCommand, FSlateIcon InIcon)
```

Лямбда AST · строки 2017–2019

```
2016 Захват лямбды — [&ToolsSection]
2018 Вызывает ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(InCommand, TAttribute<FText>(), TAttribute<FText>(), InIcon))
```

<a id="sym-897757"></a>

## SRemoteControlPanel::GenerateAuxiliaryToolbar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2030 · function

```
void SRemoteControlPanel::GenerateAuxiliaryToolbar()
```

AST · строки 2030–2061

```
2032 Вызывает RegisterAuxiliaryToolBar()
2034 Записывает в AuxiliaryToolbarWidgetContent значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0) [ SNullWidget::NullWidget ]
2041 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2043 Объявляет — UToolMenu* GeneratedToolbar = ToolMenus->FindMenu(AuxiliaryRemoteControlPanelToolBarName);
2045 Записывает в GeneratedToolbar->Context значение FToolMenuContext(CommandList)
2047 Объявляет — TSharedRef<class SWidget> ToolBarWidget = ToolMenus->GenerateWidget(GeneratedToolbar);
2049 Записывает в AuxiliaryToolbar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ToolBarWidget ]
2057 Если (AuxiliaryToolbarWidgetContent.IsValid())
2059   Вызывает AuxiliaryToolbarWidgetContent->SetContent(AuxiliaryToolbar.ToSharedRef())
```

<a id="sym-897758"></a>

## SRemoteControlPanel::HandlePresetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2063 · function

```
FText SRemoteControlPanel::HandlePresetName() const
```

AST · строки 2063–2071

```
2065 Если (const URemoteControlPreset* const Preset = GetPreset())
2067   Возвращает FText::FromString(Preset->GetName())
2070 Возвращает FText::GetEmpty()
```

<a id="sym-897759"></a>

## SRemoteControlPanel::CanSaveAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2073 · function

```
bool SRemoteControlPanel::CanSaveAsset() const
```

AST · строки 2073–2077

```
2075 Объявляет — const URemoteControlPreset* const Preset = GetPreset();
2076 Возвращает Preset && Preset->IsAsset()
```

<a id="sym-897760"></a>

## SRemoteControlPanel::SaveAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2079 · function

```
void SRemoteControlPanel::SaveAsset() const
```

AST · строки 2079–2100

```
2081 Если (const URemoteControlPreset* const Preset = GetPreset())
2083   Объявляет — TArray<UPackage*> PackagesToSave;
2085   Если (!Preset->IsAsset())
2088     Вызывает UE_LOGF(LogRemoteControl, Log, "Invalid object to save: %ls. Preset is not an asset", *Preset->GetFullName())
2090   Иначе
2092     Вызывает PackagesToSave.Add(Preset->GetOutermost())
2095   Объявляет — constexpr bool bCheckDirtyOnAssetSave = false;
2096   Объявляет — constexpr bool bPromptToSave = false;
2098   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirtyOnAssetSave, bPromptToSave)
```

<a id="sym-897761"></a>

## SRemoteControlPanel::CanFindInContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2102 · function

```
bool SRemoteControlPanel::CanFindInContentBrowser() const
```

AST · строки 2102–2105

```
2104 Возвращает !!GetPreset()
```

<a id="sym-897762"></a>

## SRemoteControlPanel::FindInContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2107 · function

```
void SRemoteControlPanel::FindInContentBrowser() const
```

AST · строки 2107–2113

```
2109 Если (const URemoteControlPreset* Preset = GetPreset())
2111   Вызывает GEditor->SyncBrowserToObject(Preset)
```

<a id="sym-897763"></a>

## SRemoteControlPanel::ShouldForceSmallIcons

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2115 · function

```
bool SRemoteControlPanel::ShouldForceSmallIcons()
```

AST · строки 2115–2133

```
2118 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
2119 Объявляет — TSharedPtr<FTabManager> EditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
2121 Если (TSharedPtr<SDockTab> Tab = EditorTabManager->FindExistingLiveTab(FRemoteControlUIModule::RemoteControlPanelTabName))
2123   Если (TSharedPtr<SWindow> Window = Tab->GetParentWindow())
2125     Объявляет — const FVector2D& ActualWindowSize = Window->GetSizeInScreen() / Window->GetDPIScaleFactor();
2128     Возвращает ActualWindowSize.X == SRemoteControlPanel::MinimumPanelWidth ? true : false
2132 Возвращает false
```

<a id="sym-897764"></a>

## SRemoteControlPanel::GetActiveLogicPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2135 · function

```
TSharedPtr<class SRCLogicPanelBase> SRemoteControlPanel::GetActiveLogicPanel() const
```

AST · строки 2135–2155

```
2137 Если (ControllerPanel->IsListFocused())
2139   Возвращает ControllerPanel
2141 Иначе
2141   Если (BehaviorPanel->IsListFocused())
2143     Возвращает BehaviorPanel
2145   Иначе
2145     Если (ActionPanel->IsListFocused())
2147       Возвращает ActionPanel
2149     Иначе
2149       Если (SignaturePanel->IsListFocused())
2151         Возвращает SignaturePanel
2154 Возвращает nullptr
```

<a id="sym-897765"></a>

## SRemoteControlPanel::DeleteEntity_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2157 · function

```
void SRemoteControlPanel::DeleteEntity_Execute()
```

AST · строки 2157–2225

```
2165 Если (TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2167   Вызывает ActiveLogicPanel->RequestDeleteSelectedItem()
2169   Завершает вызов без значения
2174 Если (LastSelectedEntity->GetRCType() == SRCPanelTreeNode::FieldChild)
2176   Завершает вызов без значения
2179 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2180 Если (!Preset)
2182   Завершает вызов без значения
2185 Если (LastSelectedEntity->GetRCType() == SRCPanelTreeNode::Group)
2187   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteGroup", "Delete Group"));
2188   Вызывает Preset->Modify()
2189   Вызывает Preset->Layout.DeleteGroup(LastSelectedEntity->GetRCId())
2191 Иначе
2193   Объявляет — FScopedTransaction Transaction(LOCTEXT("UnexposeFunction", "Unexpose remote control entity"));
2194   Вызывает Preset->Modify()
2196   Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> EntitiesToDelete = EntityList->GetSelectedEntities();
2199   Вызывает Algo::Reverse(EntitiesToDelete)
2201   Цикл с условием — while (!EntitiesToDelete.IsEmpty())
2203     Объявляет — TSharedPtr<SRCPanelTreeNode> EntityToDelete = EntitiesToDelete.Pop();
2204     Если (!EntityToDelete.IsValid())
2206       Переходит к следующей итерации — continue;
2209     Объявляет — const SRCPanelTreeNode::ENodeType RCType = EntityToDelete->GetRCType();
2210     Если (RCType == SRCPanelTreeNode::FieldGroup)
2213       Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> Children;
2214       Вызывает EntityToDelete->GetNodeChildren(Children)
2215       Вызывает EntitiesToDelete.Append(MoveTemp(Children))
2217     Иначе
2217       Если (RCType != SRCPanelTreeNode::FieldChild)
2219         Вызывает Preset->Unexpose(EntityToDelete->GetRCId())
2224 Вызывает EntityList->Refresh()
```

<a id="sym-897766"></a>

## SRemoteControlPanel::CanDeleteEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2227 · function

```
bool SRemoteControlPanel::CanDeleteEntity() const
```

AST · строки 2227–2247

```
2229 Если (IsModeActive(ERCPanelMode::Live))
2231   Возвращает false
2234 Если (const TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2236   Возвращает !ActiveLogicPanel->GetSelectedLogicItems().IsEmpty()
2239 Объявляет — const URemoteControlPreset* const Preset = GetPreset();
2240 Если (LastSelectedEntity.IsValid() && Preset)
2243   Возвращает !Preset->Layout.IsDefaultGroup(LastSelectedEntity->GetRCId())
2246 Возвращает false
```

<a id="sym-897767"></a>

## SRemoteControlPanel::RenameEntity_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2249 · function

```
void SRemoteControlPanel::RenameEntity_Execute() const
```

AST · строки 2249–2270

```
2251 Если (ControllerPanel->IsListFocused())
2253   Вызывает ControllerPanel->EnterRenameMode()
2254   Завершает вызов без значения
2257 Если (SignaturePanel->IsListFocused())
2259   Вызывает SignaturePanel->EnterRenameMode()
2260   Завершает вызов без значения
2263 Если (LastSelectedEntity->GetRCType() == SRCPanelTreeNode::FieldChild || LastSelectedEntity->GetRCType() == SRCPanelTreeNode::FieldGroup)
2266   Завершает вызов без значения
2269 Вызывает LastSelectedEntity->EnterRenameMode()
```

<a id="sym-897768"></a>

## SRemoteControlPanel::CanRenameEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2272 · function

```
bool SRemoteControlPanel::CanRenameEntity() const
```

AST · строки 2272–2297

```
2274 Если (IsModeActive(ERCPanelMode::Live))
2276   Возвращает false
2279 Если (ControllerPanel->IsListFocused())
2281   Возвращает true
2284 Если (SignaturePanel->IsListFocused())
2286   Возвращает true
2289 Объявляет — const URemoteControlPreset* const Preset = GetPreset();
2290 Если (LastSelectedEntity.IsValid() && Preset)
2293   Возвращает !Preset->Layout.IsDefaultGroup(LastSelectedEntity->GetRCId())
2296 Возвращает false
```

<a id="sym-897769"></a>

## SRemoteControlPanel::NumControllerItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2299 · function

```
int32 SRemoteControlPanel::NumControllerItems() const
```

AST · строки 2299–2306

```
2301 Если (ControllerPanel.IsValid())
2303   Возвращает ControllerPanel->NumControllerItems()
2305 Возвращает INDEX_NONE
```

<a id="sym-897770"></a>

## SRemoteControlPanel::ChangePropertyId_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2308 · function

```
void SRemoteControlPanel::ChangePropertyId_Execute() const
```

AST · строки 2308–2319

```
2310 Если (!LastSelectedEntity.IsValid())
2312   Завершает вызов без значения
2315 Если (LastSelectedEntity->GetRCType() == SRCPanelTreeNode::Field)
2317   Вызывает LastSelectedEntity->FocusPropertyIdWidget()
```

<a id="sym-897771"></a>

## SRemoteControlPanel::CanChangePropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2321 · function

```
bool SRemoteControlPanel::CanChangePropertyId() const
```

AST · строки 2321–2339

```
2323 Если (IsModeActive(ERCPanelMode::Live))
2325   Возвращает false
2328 Если (!LastSelectedEntity.IsValid())
2330   Возвращает false
2333 Если (LastSelectedEntity->GetRCType() != SRCPanelTreeNode::Field)
2335   Возвращает false
2338 Возвращает true
```

<a id="sym-897772"></a>

## SRemoteControlPanel::SetLogicClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2341 · function

```
void SRemoteControlPanel::SetLogicClipboardItems(const TArray<UObject * > & InItems,const TSharedPtr<SRCLogicPanelBase> & InSourcePanel)
```

AST · строки 2341–2345

```
2343 Записывает в LogicClipboardItems значение InItems
2344 Записывает в LogicClipboardItemSource значение InSourcePanel
```

<a id="sym-897773"></a>

## SRemoteControlPanel::CopyItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2347 · function

```
void SRemoteControlPanel::CopyItem_Execute()
```

AST · строки 2347–2353

```
2349 Если (const TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2351   Вызывает ActiveLogicPanel->CopySelectedPanelItems()
```

<a id="sym-897774"></a>

## SRemoteControlPanel::CanCopyItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2355 · function

```
bool SRemoteControlPanel::CanCopyItem() const
```

AST · строки 2355–2368

```
2357 Если (IsModeActive(ERCPanelMode::Live))
2359   Возвращает false
2362 Если (const TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2364   Возвращает ActiveLogicPanel->CanCopyItems()
2367 Возвращает false
```

<a id="sym-897775"></a>

## SRemoteControlPanel::PasteItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2370 · function

```
void SRemoteControlPanel::PasteItem_Execute()
```

AST · строки 2370–2376

```
2372 Если (const TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2374   Вызывает ActiveLogicPanel->PasteItemsFromClipboard()
```

<a id="sym-897776"></a>

## SRemoteControlPanel::CanPasteItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2378 · function

```
bool SRemoteControlPanel::CanPasteItem() const
```

AST · строки 2378–2398

```
2380 Если (IsModeActive(ERCPanelMode::Live))
2382   Возвращает false
2385 Если (!LogicClipboardItems.IsEmpty())
2387   Если (const TSharedPtr<SRCLogicPanelBase>& ActiveLogicPanel = GetActiveLogicPanel())
2390     Если (LogicClipboardItemSource == ActiveLogicPanel)
2392       Возвращает ActiveLogicPanel->CanPasteClipboardItems(LogicClipboardItems)
2397 Возвращает false
```

<a id="sym-897777"></a>

## SRemoteControlPanel::DuplicateItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2400 · function

```
void SRemoteControlPanel::DuplicateItem_Execute()
```

AST · строки 2400–2408

```
2402 Если (const TSharedPtr<SRCLogicPanelBase>& ActiveLogicPanel = GetActiveLogicPanel())
2404   Вызывает ActiveLogicPanel->DuplicateSelectedPanelItems()
2406   Завершает вызов без значения
```

<a id="sym-897778"></a>

## SRemoteControlPanel::CanDuplicateItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2410 · function

```
bool SRemoteControlPanel::CanDuplicateItem() const
```

AST · строки 2410–2423

```
2412 Если (IsModeActive(ERCPanelMode::Live))
2414   Возвращает false
2417 Если (const TSharedPtr<SRCLogicPanelBase>& ActiveLogicPanel = GetActiveLogicPanel())
2419   Возвращает ActiveLogicPanel->CanDuplicateItems()
2422 Возвращает false
```

<a id="sym-897779"></a>

## SRemoteControlPanel::UpdateValue_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2425 · function

```
void SRemoteControlPanel::UpdateValue_Execute()
```

AST · строки 2425–2431

```
2427 Если (const TSharedPtr<SRCLogicPanelBase>& ActiveLogicPanel = GetActiveLogicPanel())
2429   Вызывает ActiveLogicPanel->UpdateValue()
```

<a id="sym-897780"></a>

## SRemoteControlPanel::CanUpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2433 · function

```
bool SRemoteControlPanel::CanUpdateValue() const
```

AST · строки 2433–2446

```
2435 Если (IsModeActive(ERCPanelMode::Live))
2437   Возвращает false
2440 Если (const TSharedPtr<SRCLogicPanelBase> ActiveLogicPanel = GetActiveLogicPanel())
2442   Возвращает ActiveLogicPanel->CanUpdateValue()
2445 Возвращает false
```

<a id="sym-897781"></a>

## SRemoteControlPanel::LoadSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2448 · function

```
void SRemoteControlPanel::LoadSettings(const FGuid & InInstanceId) const
```

AST · строки 2448–2458

```
2450 Объявляет — const FString SettingsString = InInstanceId.ToString();
2453 Объявляет — const TSharedPtr<SRCPanelFilter> FilterPtr = EntityList->GetFilterPtr();
2454 Если (FilterPtr.IsValid())
2456   Вызывает FilterPtr->LoadSettings(GEditorPerProjectIni, IRemoteControlUIModule::SettingsIniSection, SettingsString)
```

<a id="sym-897782"></a>

## SRemoteControlPanel::SaveSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2460 · function

```
void SRemoteControlPanel::SaveSettings()
```

AST · строки 2460–2472

```
2462 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2464 Объявляет — const TSharedPtr<SRCPanelFilter> FilterPtr = EntityList->GetFilterPtr();
2465 Если (Preset && FilterPtr.IsValid())
2467   Объявляет — const FString SettingsString = Preset->GetPresetId().ToString();
2470   Вызывает FilterPtr->SaveSettings(GEditorPerProjectIni, IRemoteControlUIModule::SettingsIniSection, SettingsString)
```

<a id="sym-897783"></a>

## SRemoteControlPanel::OnGetSelectedWorldButtonContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2474 · function

```
TSharedRef<SWidget> SRemoteControlPanel::OnGetSelectedWorldButtonContent()
```

AST · строки 2474–2500

```
2476 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2478 Если (!ensure(ToolMenus))
2480   Возвращает SNullWidget::NullWidget
2483 Если (!ToolMenus->IsMenuRegistered(TargetWorldRemoteControlPanelMenuName))
2485   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(TargetWorldRemoteControlPanelMenuName, NAME_None, EMultiBoxType::Menu);
2487   Если (!ensure(Menu))
2489     Возвращает SNullWidget::NullWidget
2492   Вызывает Menu->AddDynamicSection(TEXT("Worlds"), FNewToolMenuDelegate::CreateStatic(&CreateTargetWorldButtonDynamicEntries))
2495 Объявляет — URemoteControlPanelMenuContext* RemoteControlContext = NewObject<URemoteControlPanelMenuContext>();
2496 Записывает в RemoteControlContext->RemoteControlPanel значение SharedThis(this)
2498 Объявляет — const FToolMenuContext Context(RemoteControlContext);
2499 Возвращает ToolMenus->GenerateWidget(TargetWorldRemoteControlPanelMenuName, Context)
```

<a id="sym-897784"></a>

## SRemoteControlPanel::UpdatePanelForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2502 · function

```
void SRemoteControlPanel::UpdatePanelForWorld(const UWorld * InWorld)
```

AST · строки 2502–2546

```
2504 Объявляет — URemoteControlPreset* const Preset = GetPreset();
2505 Если (!IsValid(InWorld) || (Preset && InWorld == Preset->SelectedWorld.Get()))
2507   Завершает вызов без значения
2510 Если (!Preset || Preset->IsEmbeddedPreset())
2512   Вызывает OpenPanelForEmbeddedPreset(InWorld)
2514 Иначе
2517   Объявляет — TMap<UObject*, UObject*> OldToNewObject;
2518   Перебор — for (const TObjectPtr<URemoteControlBinding>& Binding : Preset->Bindings)
2520     Объявляет — UObject* OldObject = Binding->ResolveForWorld(Preset->SelectedWorld.Get());
2521     Объявляет — UObject* NewObject = Binding->ResolveForWorld(InWorld);
2522     Вызывает OldToNewObject.Add(OldObject, NewObject)
2525   Перебор — for (TWeakPtr<FRemoteControlField> FieldWeak : Preset->GetExposedEntities<FRemoteControlField>())
2527     Если (const TSharedPtr<FRemoteControlField> Field = FieldWeak.Pin())
2530       Объявляет — UObject* BoundObject = Field->GetBoundObjectForWorld(Preset->SelectedWorld.Get());
2531       Если (UObject** NewObject = OldToNewObject.Find(BoundObject))
2533         Вызывает WidgetRegistry->UpdateGeneratorAndTreeCache(BoundObject, *NewObject, Field->FieldPathInfo.ToPathPropertyString())
2538   Если (EntityList.IsValid())
2540     Вызывает EntityList->Refresh()
2543   Записывает в SelectedWorldName значение InWorld->StreamingLevelsPrefix + InWorld->GetName()
2544   Записывает в Preset->SelectedWorld значение InWorld
```

<a id="sym-897785"></a>

## SRemoteControlPanel::OpenPanelForEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2548 · function

```
void SRemoteControlPanel::OpenPanelForEmbeddedPreset(const UWorld * InWorld)
```

AST · строки 2548–2579

```
2550 Объявляет — UAssetEditorSubsystem* const AssetSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
2551 Если (!AssetSubsystem)
2553   Завершает вызов без значения
2556 Объявляет — IRemoteControlModule& RCModule = IRemoteControlModule::Get();
2558 Объявляет — TArray<TWeakObjectPtr<URemoteControlPreset>> EmbeddedPresets;
2559 Вызывает RCModule.GetEmbeddedPresets(EmbeddedPresets)
2561 Объявляет — URemoteControlPreset* SelectedEmbeddedPreset = nullptr;
2563 Объявляет — const ULevel* const SelectedLevel = InWorld ? InWorld->GetCurrentLevel() : nullptr;
2565 Если (SelectedLevel)
2567   Перебор — for (TWeakObjectPtr<URemoteControlPreset> EmbeddedPresetWeak : EmbeddedPresets)
2569     Объявляет — URemoteControlPreset* const EmbeddedPreset = EmbeddedPresetWeak.Get();
2570     Если (EmbeddedPreset && EmbeddedPreset->GetTypedOuter<ULevel>() == SelectedLevel)
2572       Записывает в SelectedEmbeddedPreset значение EmbeddedPreset
2573       Выходит из ближайшего цикла или switch — break;
2578 Вызывает AssetSubsystem->OpenEditorForAsset(SelectedEmbeddedPreset)
```

<a id="sym-897786"></a>

## SRemoteControlPanel::CreateTargetWorldButtonDynamicEntries

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2581 · function

```
void SRemoteControlPanel::CreateTargetWorldButtonDynamicEntries(UToolMenu * InMenu)
```

AST · строки 2581–2619

```
2583 Объявляет — const URemoteControlPanelMenuContext* Context = InMenu->FindContext<URemoteControlPanelMenuContext>();
2585 Если (!Context || !Context->RemoteControlPanel.IsValid())
2587   Завершает вызов без значения
2590 Объявляет — const TSharedPtr<SRemoteControlPanel> CurrentPanel = Context->RemoteControlPanel.Pin();
2592 Объявляет — TSet<const UWorld*> Worlds;
2593 Если (GEngine)
2595   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
2597     Объявляет — const UWorld* CurrentWorld = WorldContext.World();
2598     Если (CurrentWorld && (CurrentWorld->WorldType == EWorldType::Editor || CurrentWorld->WorldType == EWorldType::PIE))
2600       Вызывает Worlds.Add(CurrentWorld)
2605 Если (!Worlds.IsEmpty())
2607   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("Worlds"));
2608   Перебор — for (const UWorld* World : Worlds)
2610     Вызывает Section.AddMenuEntry( FName(World->StreamingLevelsPrefix + World->GetName()), FText::FromString(World->StreamingLevelsPrefix + World->GetName()), LOCTEXT("RCSetTargetWorld_Tooltip", "Set this world as the target world for RC"), FSlateIcon(), FExecuteAction::CreateSP(CurrentPanel.Get(), &SRemoteControlPanel::UpdatePanelForWorld, World) )
```

<a id="sym-897787"></a>

## SRemoteControlPanel::DeleteEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2621 · function

```
void SRemoteControlPanel::DeleteEntity()
```

AST · строки 2621–2627

```
2623 Если (CanDeleteEntity())
2625   Вызывает DeleteEntity_Execute()
```

<a id="sym-897788"></a>

## SRemoteControlPanel::RenameEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.cpp, строка 2629 · function

```
void SRemoteControlPanel::RenameEntity()
```

AST · строки 2629–2635

```
2631 Если (CanRenameEntity())
2633   Вызывает RenameEntity_Execute()
```

<a id="sym-897789"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 69 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnLiveModeChange,TSharedPtr<SRemoteControlPanel>,bool)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveModeChange,TSharedPtr<SRemoteControlPanel>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-897790"></a>

## SRemoteControlPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 77 · function

```
SRemoteControlPanel::SLATE_BEGIN_ARGS(SRemoteControlPanel)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-897791"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 84 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnControllerAdded,const FName &)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerAdded,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897792"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 85 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnControllerSelectionChanged,TSharedPtr<FRCControllerModel>,ESelectInfo::Type)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerSelectionChanged,TSharedPtr<FRCControllerModel>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-897793"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 86 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnControllerValueChanged,TSharedPtr<FRCControllerModel>)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerValueChanged,TSharedPtr<FRCControllerModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897794"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 87 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBehaviourAdded,const URCBehaviour *)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBehaviourAdded,const URCBehaviour *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897795"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 88 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBehaviourSelectionChanged,TSharedPtr<FRCBehaviourModel>)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBehaviourSelectionChanged,TSharedPtr<FRCBehaviourModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897796"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 89 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActionAdded,URCAction *)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActionAdded,URCAction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-897797"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 91 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE(FOnEmptyControllers)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmptyControllers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-897798"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 92 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE(FOnEmptyBehaviours)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmptyBehaviours). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-897799"></a>

## SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 93 · prototype

```
SRemoteControlPanel::DECLARE_MULTICAST_DELEGATE(FOnEmptyActions)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmptyActions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-897800"></a>

## SRemoteControlPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 95 · prototype

```
void SRemoteControlPanel::Construct(const FArguments & InArgs,URemoteControlPreset * InPreset,TSharedPtr<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0898.md#sym-897663)

<a id="sym-897801"></a>

## SRemoteControlPanel::~SRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 96 · prototype

```
SRemoteControlPanel::~SRemoteControlPanel()
```

[Разбор связанной реализации](symbols-0898.md#sym-897671)

<a id="sym-897802"></a>

## SRemoteControlPanel::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 99 · prototype

```
void SRemoteControlPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0898.md#sym-897672)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-897803"></a>

## SRemoteControlPanel::OnKeyDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 100 · prototype

```
FReply SRemoteControlPanel::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897673)

<a id="sym-897804"></a>

## SRemoteControlPanel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 106 · function

```
URemoteControlPreset * SRemoteControlPanel::GetPreset()
```

Возвращает результат PresetWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает PresetWeak.Get()
```

<a id="sym-897805"></a>

## SRemoteControlPanel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 114 · function

```
const URemoteControlPreset * SRemoteControlPanel::GetPreset() const
```

Возвращает результат PresetWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает PresetWeak.Get()
```

<a id="sym-897806"></a>

## SRemoteControlPanel::IsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 123 · prototype

```
bool SRemoteControlPanel::IsExposed(const FRCExposesPropertyArgs & InArgs)
```

[Разбор связанной реализации](symbols-0898.md#sym-897674)

Комментарий исходника

```
@param InArgs extension arguments
@return Whether a property is exposed or not.
```

<a id="sym-897807"></a>

## SRemoteControlPanel::IsAllObjectsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 131 · prototype

```
bool SRemoteControlPanel::IsAllObjectsExposed(TArray<UObject * > InOuterObjects,const FString & InPropertyPath,bool bUsingDuplicatesInPath)
```

[Разбор связанной реализации](symbols-0898.md#sym-897676)

Комментарий исходника

```
@param InOuterObjects outer objects to check
@param InPropertyPath full property path
@param bUsingDuplicatesInPath whether duplications like property.property[1] should be exists or just property[1]
@return Whether objects is exposed or not.
```

<a id="sym-897808"></a>

## SRemoteControlPanel::ExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 138 · prototype

```
void SRemoteControlPanel::ExecutePropertyAction(const FRCExposesPropertyArgs & InArgs,const FString & InDesiredName=TEXT (""))
```

[Разбор связанной реализации](symbols-0898.md#sym-897677)

Комментарий исходника

```
Exposes or unexposes a property.
@param InArgs The extension arguments of the property to toggle.
@param InDesiredName Desired Name for this property if leaved empty RC will deduce it itself
```

<a id="sym-897809"></a>

## SRemoteControlPanel::GetSelectedGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 143 · prototype

```
FGuid SRemoteControlPanel::GetSelectedGroup() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897679)

Комментарий исходника

```
Get the selected group.
```

<a id="sym-897810"></a>

## SRemoteControlPanel::CanActivateMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 145 · prototype

```
bool SRemoteControlPanel::CanActivateMode(ERCPanelMode InPanelMode) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897680)

<a id="sym-897811"></a>

## SRemoteControlPanel::IsModeActive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 146 · prototype

```
bool SRemoteControlPanel::IsModeActive(ERCPanelMode InPanelMode) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897681)

<a id="sym-897812"></a>

## SRemoteControlPanel::SetActiveMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 147 · prototype

```
void SRemoteControlPanel::SetActiveMode(ERCPanelMode InPanelMode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897682)

<a id="sym-897813"></a>

## SRemoteControlPanel::GetEntityList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 152 · function

```
TSharedPtr<SRCPanelExposedEntitiesList> SRemoteControlPanel::GetEntityList()
```

AST · строки 152–152

```
152 Возвращает EntityList
```

<a id="sym-897814"></a>

## SRemoteControlPanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 155 · prototype

```
void SRemoteControlPanel::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897727)

Комментарий исходника

```
Re-create the sections of the panel.
```

<a id="sym-897815"></a>

## SRemoteControlPanel::AddToolbarWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 158 · prototype

```
void SRemoteControlPanel::AddToolbarWidget(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0898.md#sym-897728)

Комментарий исходника

```
Adds or removes widgets from the default toolbar in this asset editor
```

<a id="sym-897816"></a>

## SRemoteControlPanel::RemoveAllToolbarWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 159 · prototype

```
void SRemoteControlPanel::RemoveAllToolbarWidgets()
```

[Разбор связанной реализации](symbols-0898.md#sym-897729)

<a id="sym-897817"></a>

## SRemoteControlPanel::DeleteEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 162 · prototype

```
void SRemoteControlPanel::DeleteEntity()
```

[Разбор связанной реализации](symbols-0898.md#sym-897787)

Комментарий исходника

```
Public Workaround Delete for Key Handling Issues when Docked
```

<a id="sym-897818"></a>

## SRemoteControlPanel::RenameEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 163 · prototype

```
void SRemoteControlPanel::RenameEntity()
```

[Разбор связанной реализации](symbols-0898.md#sym-897788)

<a id="sym-897819"></a>

## SRemoteControlPanel::GetLogicActionPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 166 · function

```
TSharedPtr<SRCActionPanel> SRemoteControlPanel::GetLogicActionPanel()
```

AST · строки 166–169

```
168 Возвращает ActionPanel
```

<a id="sym-897820"></a>

## SRemoteControlPanel::GetCommandList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 171 · function

```
TSharedPtr<FUICommandList> SRemoteControlPanel::GetCommandList() const
```

AST · строки 171–174

```
173 Возвращает CommandList
```

<a id="sym-897821"></a>

## SRemoteControlPanel::NumControllerItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 177 · prototype

```
int32 SRemoteControlPanel::NumControllerItems() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897769)

Комментарий исходника

```
Retrieves the number of controllers.
```

<a id="sym-897822"></a>

## SRemoteControlPanel::SetLogicClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 180 · prototype

```
void SRemoteControlPanel::SetLogicClipboardItems(const TArray<UObject * > & InItems,const TSharedPtr<SRCLogicPanelBase> & SourcePanel)
```

[Разбор связанной реализации](symbols-0898.md#sym-897772)

Комментарий исходника

```
For Copy UI command - Sets the logic clipboard item and source
```

<a id="sym-897823"></a>

## SRemoteControlPanel::GetLogicClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 183 · function

```
TArray<UObject * > SRemoteControlPanel::GetLogicClipboardItems()
```

AST · строки 183–186

```
185 Возвращает LogicClipboardItems
```

<a id="sym-897824"></a>

## SRemoteControlPanel::AddReferencedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 189 · prototype

```
void SRemoteControlPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0898.md#sym-897658)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-897825"></a>

## SRemoteControlPanel::ApplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 193 · prototype

```
void SRemoteControlPanel::ApplyProtocolBindings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897659)

Комментарий исходника

```
Applies all the protocol bindings within this widget's owning preset to their respective protocols
```

<a id="sym-897826"></a>

## SRemoteControlPanel::UnapplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 196 · prototype

```
void SRemoteControlPanel::UnapplyProtocolBindings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897660)

Комментарий исходника

```
Unapplies all the protocol bindings within this widget's owning preset to their respective protocols
```

<a id="sym-897827"></a>

## SRemoteControlPanel::CreateNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 199 · prototype

```
TSharedRef<SBox> SRemoteControlPanel::CreateNoneSelectedWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897657)

Комментарий исходника

```
Returns a Helper widget for entity details view and protocol details view.
```

<a id="sym-897828"></a>

## SRemoteControlPanel::BuildLogicModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 201 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::BuildLogicModeContent(const TSharedRef<SWidget> & InLogicPanel)
```

[Разбор связанной реализации](symbols-0898.md#sym-897711)

<a id="sym-897829"></a>

## SRemoteControlPanel::BuildEntityDetailsModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 202 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::BuildEntityDetailsModeContent(const TAttribute<float> & InRatioTop,const TAttribute<float> & InRatioBottom)
```

[Разбор связанной реализации](symbols-0898.md#sym-897713)

<a id="sym-897830"></a>

## SRemoteControlPanel::BuildProtocolsModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 203 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::BuildProtocolsModeContent(const TAttribute<float> & InRatioTop,const TAttribute<float> & InRatioBottom)
```

[Разбор связанной реализации](symbols-0898.md#sym-897715)

<a id="sym-897831"></a>

## SRemoteControlPanel::BuildLiveModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 204 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::BuildLiveModeContent(const TSharedRef<SWidget> & InLogicPanel)
```

[Разбор связанной реализации](symbols-0898.md#sym-897717)

<a id="sym-897832"></a>

## SRemoteControlPanel::BuildSignaturesModeContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 205 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::BuildSignaturesModeContent()
```

[Разбор связанной реализации](symbols-0898.md#sym-897718)

<a id="sym-897833"></a>

## SRemoteControlPanel::BindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 208 · prototype

```
void SRemoteControlPanel::BindRemoteControlCommands()
```

[Разбор связанной реализации](symbols-0898.md#sym-897719)

Комментарий исходника

```
~ Remote Control Commands
```

<a id="sym-897834"></a>

## SRemoteControlPanel::OnObjectReplaced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 211 · prototype

```
void SRemoteControlPanel::OnObjectReplaced(const TMap<UObject *,UObject * > & InObjectReplaced)
```

[Разбор связанной реализации](symbols-0898.md#sym-897721)

Комментарий исходника

```
Called when object are replaced, blueprint for example
```

<a id="sym-897835"></a>

## SRemoteControlPanel::PostPIEStarted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 214 · prototype

```
void SRemoteControlPanel::PostPIEStarted(const bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0898.md#sym-897722)

Комментарий исходника

```
Called when PIE begins
```

<a id="sym-897836"></a>

## SRemoteControlPanel::PostLoadMapWithWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 217 · prototype

```
void SRemoteControlPanel::PostLoadMapWithWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0898.md#sym-897723)

Комментарий исходника

```
Called at the end of LoadMap to keep the remote control preset panel up-to-date with current PIE world
```

<a id="sym-897837"></a>

## SRemoteControlPanel::OnEndPIE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 220 · prototype

```
void SRemoteControlPanel::OnEndPIE(const bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0898.md#sym-897724)

Комментарий исходника

```
Called when PIE ends
```

<a id="sym-897838"></a>

## SRemoteControlPanel::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 223 · prototype

```
void SRemoteControlPanel::RegisterEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897725)

Комментарий исходника

```
Register editor events needed to handle reloading objects and blueprint libraries.
```

<a id="sym-897839"></a>

## SRemoteControlPanel::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 225 · prototype

```
void SRemoteControlPanel::UnregisterEvents()
```

[Разбор связанной реализации](symbols-0898.md#sym-897726)

Комментарий исходника

```
Unregister editor events
```

<a id="sym-897840"></a>

## SRemoteControlPanel::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 228 · prototype

```
void SRemoteControlPanel::Unexpose(const FRCExposesPropertyArgs & InArgs)
```

[Разбор связанной реализации](symbols-0898.md#sym-897730)

Комментарий исходника

```
Unexpose a field from the preset.
```

<a id="sym-897841"></a>

## SRemoteControlPanel::OnBlueprintReinstanced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 231 · prototype

```
void SRemoteControlPanel::OnBlueprintReinstanced()
```

[Разбор связанной реализации](symbols-0898.md#sym-897733)

Комментарий исходника

```
Handler called when a blueprint is reinstanced.
```

<a id="sym-897842"></a>

## SRemoteControlPanel::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 234 · prototype

```
void SRemoteControlPanel::ExposeProperty(UObject * Object,FRCFieldPathInfo FieldPath,FString InDesiredName=TEXT (""))
```

[Разбор связанной реализации](symbols-0898.md#sym-897734)

Комментарий исходника

```
Expose a property using its handle.
```

<a id="sym-897843"></a>

## SRemoteControlPanel::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 237 · prototype

```
void SRemoteControlPanel::ExposeFunction(UObject * Object,UFunction * Function)
```

[Разбор связанной реализации](symbols-0898.md#sym-897735)

Комментарий исходника

```
Exposes a function.
```

<a id="sym-897844"></a>

## SRemoteControlPanel::OnExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 240 · prototype

```
void SRemoteControlPanel::OnExposeActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0898.md#sym-897736)

Комментарий исходника

```
Handles exposing an actor from asset data.
```

<a id="sym-897845"></a>

## SRemoteControlPanel::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 243 · prototype

```
void SRemoteControlPanel::ExposeActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897737)

Комментарий исходника

```
Handle exposing an actor.
```

<a id="sym-897846"></a>

## SRemoteControlPanel::OnClickDisableUseLessCPU

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 246 · prototype

```
FReply SRemoteControlPanel::OnClickDisableUseLessCPU() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897683)

Комментарий исходника

```
Handles disabling CPU throttling.
```

<a id="sym-897847"></a>

## SRemoteControlPanel::OnClickIgnoreWarnings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 249 · prototype

```
FReply SRemoteControlPanel::OnClickIgnoreWarnings() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897684)

Комментарий исходника

```
Handles ignoring Warnings.
```

<a id="sym-897848"></a>

## SRemoteControlPanel::CreateCPUThrottleWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 252 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateCPUThrottleWarning() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897685)

Комментарий исходника

```
Creates a widget that warns the user when CPU throttling is enabled.
```

<a id="sym-897849"></a>

## SRemoteControlPanel::CreateProtectedIgnoredWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 255 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateProtectedIgnoredWarning() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897687)

Комментарий исходника

```
Creates a widget that warns the user when the settings are currently ignoring the Protected flag is enabled.
```

<a id="sym-897850"></a>

## SRemoteControlPanel::CreateGetterSetterIgnoredWarning

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 258 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateGetterSetterIgnoredWarning() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897689)

Комментарий исходника

```
Creates a widget that warns the user when the settings are currently ignoring the Getter/Setter is enabled.
```

<a id="sym-897851"></a>

## SRemoteControlPanel::CreateExposeFunctionsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 261 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeFunctionsButton()
```

[Разбор связанной реализации](symbols-0898.md#sym-897691)

Комментарий исходника

```
Create expose button, allowing to expose blueprints and actor functions.
```

<a id="sym-897852"></a>

## SRemoteControlPanel::CreateExposeActorsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 264 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeActorsButton()
```

[Разбор связанной реализации](symbols-0898.md#sym-897695)

Комментарий исходника

```
Create expose button, allowing to expose actors.
```

<a id="sym-897853"></a>

## SRemoteControlPanel::CreateExposeByClassWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 267 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateExposeByClassWidget()
```

[Разбор связанной реализации](symbols-0898.md#sym-897700)

Комментарий исходника

```
Create expose by class menu content
```

<a id="sym-897854"></a>

## SRemoteControlPanel::CacheLevelClasses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 270 · prototype

```
void SRemoteControlPanel::CacheLevelClasses()
```

[Разбор связанной реализации](symbols-0898.md#sym-897705)

Комментарий исходника

```
Cache the classes (and parent classes) of all actors in the level.
```

<a id="sym-897855"></a>

## SRemoteControlPanel::OnActorAddedToLevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 273 · prototype

```
void SRemoteControlPanel::OnActorAddedToLevel(AActor * Actor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897706)

Комментарий исходника

```
~ Handlers for various level actor events.
```

<a id="sym-897856"></a>

## SRemoteControlPanel::OnLevelActorsRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 274 · prototype

```
void SRemoteControlPanel::OnLevelActorsRemoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897707)

<a id="sym-897857"></a>

## SRemoteControlPanel::OnLevelActorListChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 275 · prototype

```
void SRemoteControlPanel::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-0898.md#sym-897708)

<a id="sym-897858"></a>

## SRemoteControlPanel::CacheActorClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 278 · prototype

```
void SRemoteControlPanel::CacheActorClass(AActor * Actor)
```

[Разбор связанной реализации](symbols-0898.md#sym-897709)

Комментарий исходника

```
Handles caching an actor's class and parent classes.
```

<a id="sym-897859"></a>

## SRemoteControlPanel::OnMapChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 281 · prototype

```
void SRemoteControlPanel::OnMapChange(uint32)
```

[Разбор связанной реализации](symbols-0898.md#sym-897710)

Комментарий исходника

```
Handles refreshing the class picker when the map is changed.
```

<a id="sym-897860"></a>

## SRemoteControlPanel::CreateEntityDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 284 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::CreateEntityDetailsView()
```

[Разбор связанной реализации](symbols-0898.md#sym-897738)

Комментарий исходника

```
Create the details view for the entity currently selected.
```

<a id="sym-897861"></a>

## SRemoteControlPanel::UpdateEntityDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 287 · prototype

```
void SRemoteControlPanel::UpdateEntityDetailsView(const TSharedPtr<SRCPanelTreeNode> & SelectedNode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897739)

Комментарий исходника

```
Update the details view following entity selection change.
```

<a id="sym-897862"></a>

## SRemoteControlPanel::UpdateRebindButtonVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 290 · prototype

```
void SRemoteControlPanel::UpdateRebindButtonVisibility()
```

[Разбор связанной реализации](symbols-0898.md#sym-897740)

Комментарий исходника

```
Returns whether the preset has any unbound property or function.
```

<a id="sym-897863"></a>

## SRemoteControlPanel::OnClickRebindAllButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 293 · prototype

```
FReply SRemoteControlPanel::OnClickRebindAllButton()
```

[Разбор связанной реализации](symbols-0898.md#sym-897741)

Комментарий исходника

```
Handle user clicking on the rebind all button.
```

<a id="sym-897864"></a>

## SRemoteControlPanel::OnEntityExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 296 · prototype

```
void SRemoteControlPanel::OnEntityExposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897744)

Комментарий исходника

```
~ Handlers called in order to clear the exposed property cache.
```

<a id="sym-897865"></a>

## SRemoteControlPanel::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 297 · prototype

```
void SRemoteControlPanel::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0898.md#sym-897745)

<a id="sym-897866"></a>

## SRemoteControlPanel::OnLogCheckboxToggle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 300 · prototype

```
void SRemoteControlPanel::OnLogCheckboxToggle(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0898.md#sym-897732)

Комментарий исходника

```
Toggles the logging part of UI
```

<a id="sym-897867"></a>

## SRemoteControlPanel::UpdateActorFunctionPicker

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 303 · prototype

```
void SRemoteControlPanel::UpdateActorFunctionPicker()
```

[Разбор связанной реализации](symbols-0898.md#sym-897742)

Комментарий исходника

```
Triggers a next frame update of the actor function picker to ensure that added actors are valid.
```

<a id="sym-897868"></a>

## SRemoteControlPanel::OnClickSettingsButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 306 · prototype

```
FReply SRemoteControlPanel::OnClickSettingsButton()
```

[Разбор связанной реализации](symbols-0898.md#sym-897746)

Комментарий исходника

```
Handle clicking on the setting button.
```

<a id="sym-897869"></a>

## SRemoteControlPanel::OnMaterialCompiled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 309 · prototype

```
void SRemoteControlPanel::OnMaterialCompiled(class UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-0898.md#sym-897747)

Комментарий исходника

```
Handle triggers each time when any material has been recompiled
```

<a id="sym-897870"></a>

## SRemoteControlPanel::TriggerMaterialCompiledRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 312 · prototype

```
void SRemoteControlPanel::TriggerMaterialCompiledRefresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897748)

Комментарий исходника

```
Refreshed called at max once per frame when a material is compiled.
```

<a id="sym-897871"></a>

## SRemoteControlPanel::RegisterDefaultToolBar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 315 · prototype

```
void SRemoteControlPanel::RegisterDefaultToolBar()
```

[Разбор связанной реализации](symbols-0898.md#sym-897750)

Комментарий исходника

```
Registers default tool bar
```

<a id="sym-897872"></a>

## SRemoteControlPanel::GenerateToolbar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 318 · prototype

```
void SRemoteControlPanel::GenerateToolbar()
```

[Разбор связанной реализации](symbols-0898.md#sym-897751)

Комментарий исходника

```
Makes a default asset editing toolbar
```

<a id="sym-897873"></a>

## SRemoteControlPanel::RegisterAuxiliaryToolBar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 321 · prototype

```
void SRemoteControlPanel::RegisterAuxiliaryToolBar()
```

[Разбор связанной реализации](symbols-0898.md#sym-897755)

Комментарий исходника

```
Registers Auxiliary tool bar
```

<a id="sym-897874"></a>

## SRemoteControlPanel::GenerateAuxiliaryToolbar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 324 · prototype

```
void SRemoteControlPanel::GenerateAuxiliaryToolbar()
```

[Разбор связанной реализации](symbols-0898.md#sym-897757)

Комментарий исходника

```
Makes a Auxiliary asset editing toolbar
```

<a id="sym-897875"></a>

## SRemoteControlPanel::HandlePresetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 326 · prototype

```
FText SRemoteControlPanel::HandlePresetName() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897758)

<a id="sym-897876"></a>

## SRemoteControlPanel::CanSaveAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 329 · prototype

```
bool SRemoteControlPanel::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897759)

Комментарий исходника

```
Called to test if "Save" should be enabled for this asset
```

<a id="sym-897877"></a>

## SRemoteControlPanel::SaveAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 332 · prototype

```
void SRemoteControlPanel::SaveAsset() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897760)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-897878"></a>

## SRemoteControlPanel::CanFindInContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 335 · prototype

```
bool SRemoteControlPanel::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897761)

Комментарий исходника

```
Called to test if "Find in Content Browser" should be enabled for this asset
```

<a id="sym-897879"></a>

## SRemoteControlPanel::FindInContentBrowser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 338 · prototype

```
void SRemoteControlPanel::FindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897762)

Комментарий исходника

```
Called when "Find in Content Browser" is clicked for this asset
```

<a id="sym-897880"></a>

## SRemoteControlPanel::ShouldForceSmallIcons

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 340 · prototype

```
bool SRemoteControlPanel::ShouldForceSmallIcons()
```

[Разбор связанной реализации](symbols-0898.md#sym-897763)

<a id="sym-897881"></a>

## SRemoteControlPanel::DeleteEntity_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 343 · prototype

```
void SRemoteControlPanel::DeleteEntity_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897765)

Комментарий исходника

```
Called when user attempts to delete a group/exposed entity.
```

<a id="sym-897882"></a>

## SRemoteControlPanel::CanDeleteEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 346 · prototype

```
bool SRemoteControlPanel::CanDeleteEntity() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897766)

Комментарий исходника

```
Called to test if user is able to delete a group/exposed entity.
```

<a id="sym-897883"></a>

## SRemoteControlPanel::RenameEntity_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 349 · prototype

```
void SRemoteControlPanel::RenameEntity_Execute() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897767)

Комментарий исходника

```
Called when user attempts to rename a group/exposed entity.
```

<a id="sym-897884"></a>

## SRemoteControlPanel::CanRenameEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 352 · prototype

```
bool SRemoteControlPanel::CanRenameEntity() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897768)

Комментарий исходника

```
Called to test if user is able to rename a group/exposed entity.
```

<a id="sym-897885"></a>

## SRemoteControlPanel::ChangePropertyId_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 355 · prototype

```
void SRemoteControlPanel::ChangePropertyId_Execute() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897770)

Комментарий исходника

```
Called when user attempts to change property Ids.
```

<a id="sym-897886"></a>

## SRemoteControlPanel::CanChangePropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 358 · prototype

```
bool SRemoteControlPanel::CanChangePropertyId() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897771)

Комментарий исходника

```
Called to test if user is able to change property Ids.
```

<a id="sym-897887"></a>

## SRemoteControlPanel::CopyItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 361 · prototype

```
void SRemoteControlPanel::CopyItem_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897773)

Комментарий исходника

```
Called when user attempts to Copy a logic UI item.
```

<a id="sym-897888"></a>

## SRemoteControlPanel::CanCopyItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 364 · prototype

```
bool SRemoteControlPanel::CanCopyItem() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897774)

Комментарий исходника

```
Called to test if user is able to Copy a logic UI item.
```

<a id="sym-897889"></a>

## SRemoteControlPanel::PasteItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 367 · prototype

```
void SRemoteControlPanel::PasteItem_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897775)

Комментарий исходника

```
Called when user attempts to Paste a logic UI item.
```

<a id="sym-897890"></a>

## SRemoteControlPanel::CanPasteItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 370 · prototype

```
bool SRemoteControlPanel::CanPasteItem() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897776)

Комментарий исходника

```
Called to test if user is able to Paste a logic UI item.
```

<a id="sym-897891"></a>

## SRemoteControlPanel::DuplicateItem_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 373 · prototype

```
void SRemoteControlPanel::DuplicateItem_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897777)

Комментарий исходника

```
Called when user attempts to Duplicate a logic UI item.
```

<a id="sym-897892"></a>

## SRemoteControlPanel::CanDuplicateItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 376 · prototype

```
bool SRemoteControlPanel::CanDuplicateItem() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897778)

Комментарий исходника

```
Called to test if user is able to Duplicate a logic UI item.
```

<a id="sym-897893"></a>

## SRemoteControlPanel::UpdateValue_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 379 · prototype

```
void SRemoteControlPanel::UpdateValue_Execute()
```

[Разбор связанной реализации](symbols-0898.md#sym-897779)

Комментарий исходника

```
Called when user attempts to Update a logic UI item.
```

<a id="sym-897894"></a>

## SRemoteControlPanel::CanUpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 382 · prototype

```
bool SRemoteControlPanel::CanUpdateValue() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897780)

Комментарий исходника

```
Called to test if user is able to Update a logic UI item.
```

<a id="sym-897895"></a>

## SRemoteControlPanel::LoadSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 385 · prototype

```
void SRemoteControlPanel::LoadSettings(const FGuid & InInstanceId) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897781)

Комментарий исходника

```
Loads settings from config based on the preset identifier.
```

<a id="sym-897896"></a>

## SRemoteControlPanel::SaveSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 388 · prototype

```
void SRemoteControlPanel::SaveSettings()
```

[Разбор связанной реализации](symbols-0898.md#sym-897782)

Комментарий исходника

```
Saves settings from config based on the preset identifier.
```

<a id="sym-897897"></a>

## SRemoteControlPanel::GetActiveLogicPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 391 · prototype

```
TSharedPtr<SRCLogicPanelBase> SRemoteControlPanel::GetActiveLogicPanel() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897764)

Комментарий исходника

```
Retrieves active logic panel.
```

<a id="sym-897898"></a>

## SRemoteControlPanel::OnGetSelectedWorldButtonContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 394 · prototype

```
TSharedRef<SWidget> SRemoteControlPanel::OnGetSelectedWorldButtonContent()
```

[Разбор связанной реализации](symbols-0898.md#sym-897783)

Комментарий исходника

```
Get the menu content for the SelectedWorld button
```

<a id="sym-897899"></a>

## SRemoteControlPanel::UpdatePanelForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 397 · prototype

```
void SRemoteControlPanel::UpdatePanelForWorld(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0898.md#sym-897784)

Комментарий исходника

```
Update the panel for the new World
```

<a id="sym-897900"></a>

## SRemoteControlPanel::OpenPanelForEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 400 · prototype

```
void SRemoteControlPanel::OpenPanelForEmbeddedPreset(const UWorld * World)
```

[Разбор связанной реализации](symbols-0898.md#sym-897785)

Комментарий исходника

```
Handle the TargetWorld change for embedded presets
```

<a id="sym-897901"></a>

## SRemoteControlPanel::CreateTargetWorldButtonDynamicEntries

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 403 · prototype

```
void SRemoteControlPanel::CreateTargetWorldButtonDynamicEntries(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0898.md#sym-897786)

Комментарий исходника

```
Handle the TargetWorld ComboButton entries creation
```

<a id="sym-897902"></a>

## SRemoteControlPanel::GetReferencerName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SRemoteControlPanel.h, строка 488 · function

```
FString SRemoteControlPanel::GetReferencerName() const
```

AST · строки 488–488

```
488 Возвращает "RemoteControlPanel"
```

<a id="sym-897903"></a>

## SSearchableItemList::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 23 · function

```
SSearchableItemList::DECLARE_DELEGATE_OneParam(FOnItemSelected,ItemType)
```

Границы Ctags · строки 23–26

```
26 Пустое тело функции.
```

<a id="sym-897904"></a>

## SSearchableItemList::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 27 · function

```
SSearchableItemList::SLATE_EVENT(FOnGetDisplayName,OnGetDisplayName)
```

Границы Ctags · строки 27–66

```
34 Записывает в bNeedsRefresh значение true
35 Записывает в bNeedsFocus значение true
36 Записывает в Items значение InArgs._Items
38 Записывает в OnItemSelected значение InArgs._OnItemSelected
39 Записывает в OnGetDisplayName значение InArgs._OnGetDisplayName
40 Записывает в ListView значение SNew(SListView<ItemType>) .ItemHeight(24) .ListItemsSource(&FilteredItems) .OnGenerateRow(this, &SSearchableItemList::OnGenerateRow) .OnSelectionChanged(this, &SSearchableItemList::OnSelectionChanged) .SelectionMode(ESelectionMode::Single)
47 Записывает в SearchBoxFilter значение MakeShared<TTextFilter<ItemType>>(TTextFilter<ItemType>::FItemToStringArray::CreateSP(this, &SSearchableItemList::TransformElementToString))
49 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(7.0f, 6.0f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SSearchableItemList::OnFilterTextChanged) .OnKeyDownHandler(this, &SSearchableItemList::OnKeyDown) ] + SVerticalBox::Slot() [ ListView.ToSharedRef() ] ]
```

<a id="sym-897905"></a>

## SSearchableItemList::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 68 · function

```
void SSearchableItemList::Tick(const FGeometry &,const double,const float DeltaTime)
```

AST · строки 68–81

```
70 Если (bNeedsFocus)
72   Записывает в bNeedsFocus значение false
73   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
76 Если (bNeedsRefresh)
78   Записывает в bNeedsRefresh значение false
79   Вызывает Populate()
```

<a id="sym-897906"></a>

## SSearchableItemList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 85 · function

```
void SSearchableItemList::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в bNeedsRefresh значение true
```

<a id="sym-897907"></a>

## SSearchableItemList::Populate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 91 · function

```
void SSearchableItemList::Populate()
```

AST · строки 91–100

```
93 Вызывает FilteredItems.Empty()
95 Перебор — for (const ItemType& Object : Items)
97   Вызывает ConstructRow(Object)
99 Вызывает ListView->RequestListRefresh()
```

<a id="sym-897908"></a>

## SSearchableItemList::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 103 · function

```
TSharedRef<ITableRow> SSearchableItemList::OnGenerateRow(ItemType InObject,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 103–125

```
105 Возвращает SNew(STableRow<ItemType>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GraphEditor.Function_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(STextBlock) .HighlightText(this, &SSearchableItemList::GetFilterHighlightText) .Text(FText::FromString(OnGetDisplayName.Execute(MoveTemp(InObject)))) ] ]
```

<a id="sym-897909"></a>

## SSearchableItemList::OnFilterTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 128 · function

```
void SSearchableItemList::OnFilterTextChanged(const FText & Text)
```

AST · строки 128–132

```
130 Вызывает SearchBoxFilter->SetRawFilterText(Text)
131 Вызывает Refresh()
```

<a id="sym-897910"></a>

## SSearchableItemList::ConstructRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 135 · function

```
void SSearchableItemList::ConstructRow(ItemType Object)
```

AST · строки 135–141

```
137 Если (SearchBoxFilter->PassesFilter(Object))
139   Вызывает FilteredItems.Add(Object)
```

<a id="sym-897911"></a>

## SSearchableItemList::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 144 · function

```
void SSearchableItemList::OnSelectionChanged(ItemType SelectedObject,ESelectInfo::Type SelectInfo)
```

AST · строки 144–151

```
146 Если (SelectInfo != ESelectInfo::OnNavigation && SelectInfo != ESelectInfo::Direct)
148   Вызывает OnItemSelected.ExecuteIfBound(SelectedObject)
149   Вызывает ListView->ClearSelection()
```

<a id="sym-897912"></a>

## SSearchableItemList::TransformElementToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 154 · function

```
void SSearchableItemList::TransformElementToString(ItemType InObject,TArray<FString> & OutStrings)
```

AST · строки 154–157

```
156 Вызывает OutStrings.Add(OnGetDisplayName.Execute(InObject))
```

<a id="sym-897913"></a>

## SSearchableItemList::GetFilterHighlightText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 160 · function

```
FText SSearchableItemList::GetFilterHighlightText() const
```

Возвращает результат SearchBoxFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает SearchBoxFilter->GetRawFilterText()
```

<a id="sym-897914"></a>

## SSearchableItemList::OnKeyDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableItemList.h, строка 166 · function

```
FReply SSearchableItemList::OnKeyDown(const FGeometry &,const FKeyEvent & KeyEvent)
```

AST · строки 166–183

```
168 Если (KeyEvent.GetKey() == EKeys::Escape)
170   Вызывает FSlateApplication::Get().DismissAllMenus()
171   Возвращает FReply::Handled()
173 Иначе
173   Если (KeyEvent.GetKey() == EKeys::Enter)
175     Если (FilteredItems.Num() > 0)
177       Вызывает OnSelectionChanged(FilteredItems[0], ESelectInfo::Type::Direct)
179     Возвращает FReply::Handled()
182 Возвращает FReply::Unhandled()
```

<a id="sym-897915"></a>

## SSearchableTreeView::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 23 · function

```
SSearchableTreeView::DECLARE_DELEGATE_TwoParams(FOnItemSelected,ItemType,ItemType)
```

Границы Ctags · строки 23–28

```
28 Пустое тело функции.
```

<a id="sym-897916"></a>

## SSearchableTreeView::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 29 · function

```
SSearchableTreeView::SLATE_EVENT(FOnGetDisplayName,OnGetDisplayName)
```

Границы Ctags · строки 29–76

```
38 Записывает в bNeedsRefresh значение true
39 Записывает в bNeedsFocus значение true
40 Записывает в Items значение InArgs._Items
42 Вызывает checkSlow(Items)
44 Записывает в OnItemSelected значение InArgs._OnItemSelected
45 Записывает в OnGetDisplayName значение InArgs._OnGetDisplayName
46 Записывает в OnGetChildrenDelegate значение InArgs._OnGetChildren
47 Записывает в IsSelectable значение InArgs._IsSelectable
49 Записывает в TreeView значение SNew(STreeView<ItemType>) .TreeItemsSource(&FilteredItems) .OnGenerateRow(this, &SSearchableTreeView::OnGenerateRow) .OnGetChildren(this, &SSearchableTreeView::OnGetChildren) .OnSelectionChanged(this, &SSearchableTreeView::OnSelectionChanged) .OnMouseButtonClick(this, &SSearchableTreeView::OnMouseClick)
56 Записывает в SearchBoxFilter значение MakeShared<TTextFilter<ItemType>>(TTextFilter<ItemType>::FItemToStringArray::CreateSP(this, &SSearchableTreeView::TransformElementToString))
58 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(7.0f, 6.0f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SSearchableTreeView::OnFilterTextChanged) .OnKeyDownHandler(this, &SSearchableTreeView::OnKeyDown) ] + SVerticalBox::Slot() [ TreeView.ToSharedRef() ] ]
75 Вызывает SearchBox->SetSelectAllTextWhenFocused(false)
```

<a id="sym-897917"></a>

## SSearchableTreeView::Tick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 78 · function

```
void SSearchableTreeView::Tick(const FGeometry &,const double,const float DeltaTime)
```

AST · строки 78–91

```
80 Если (bNeedsRefresh)
82   Записывает в bNeedsRefresh значение false
83   Вызывает Populate()
86 Если (bNeedsFocus)
88   Записывает в bNeedsFocus значение false
89   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-897918"></a>

## SSearchableTreeView::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 94 · function

```
void SSearchableTreeView::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в bNeedsRefresh значение true
```

<a id="sym-897919"></a>

## SSearchableTreeView::Focus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 100 · function

```
void SSearchableTreeView::Focus()
```

Выполняет присваивание bNeedsFocus из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bNeedsFocus значение true
```

<a id="sym-897920"></a>

## SSearchableTreeView::ClearSearchBox

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 106 · function

```
void SSearchableTreeView::ClearSearchBox()
```

AST · строки 106–110

```
108 Вызывает SearchBox->SetText(FText())
109 Вызывает Refresh()
```

<a id="sym-897921"></a>

## SSearchableTreeView::Populate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 114 · function

```
void SSearchableTreeView::Populate()
```

AST · строки 114–125

```
116 Вызывает FilteredItems.Empty()
117 Если (Items)
119   Перебор — for (const ItemType& Object : *Items)
121     Вызывает ConstructRow(Object)
124 Вызывает TreeView->RequestListRefresh()
```

<a id="sym-897922"></a>

## SSearchableTreeView::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 128 · function

```
TSharedRef<ITableRow> SSearchableTreeView::OnGenerateRow(ItemType InObject,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 128–150

```
130 Возвращает SNew(STableRow<ItemType>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GraphEditor.Function_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(STextBlock) .HighlightText(this, &SSearchableTreeView::GetFilterHighlightText) .Text(OnGetDisplayName.Execute(MoveTemp(InObject))) ] ]
```

<a id="sym-897923"></a>

## SSearchableTreeView::OnGetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 152 · function

```
void SSearchableTreeView::OnGetChildren(ItemType Item,TArray<ItemType> & OutChildren) const
```

AST · строки 152–165

```
154 Объявляет — TArray<ItemType> UnfilteredChildren;
155 Вызывает OnGetChildrenDelegate.ExecuteIfBound(Item, UnfilteredChildren)
156 Объявляет — TArrayView<ItemType> FilteredChildren(UnfilteredChildren);
157 Если (SearchBoxFilter->PassesFilter(Item))
159   Вызывает OutChildren.Append(UnfilteredChildren)
161 Иначе
163   Вызывает OutChildren.Append(FilteredChildren.FilterByPredicate([this](const ItemType& ChildItem){ return SearchBoxFilter->PassesFilter(ChildItem); }))
```

<a id="sym-897924"></a>

## SSearchableTreeView::OnGetChildren::__anon0d720ebe0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 163 · function

```
SSearchableTreeView::OnGetChildren::__anon0d720ebe0102(const ItemType& ChildItem)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [this]
163 Возвращает SearchBoxFilter->PassesFilter(ChildItem)
```

<a id="sym-897925"></a>

## SSearchableTreeView::OnFilterTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 168 · function

```
void SSearchableTreeView::OnFilterTextChanged(const FText & Text)
```

AST · строки 168–172

```
170 Вызывает SearchBoxFilter->SetRawFilterText(Text)
171 Вызывает Refresh()
```

<a id="sym-897926"></a>

## SSearchableTreeView::ConstructRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 175 · function

```
void SSearchableTreeView::ConstructRow(ItemType Object)
```

AST · строки 175–201

```
177 Объявляет — bool ChildPassesFilter = false;
179 Объявляет — TArray<ItemType> Children;
180 Вызывает OnGetChildrenDelegate.ExecuteIfBound(Object, Children)
182 Если (!SearchBoxFilter->GetRawFilterText().IsEmpty())
184   Записывает в ChildPassesFilter значение Children.ContainsByPredicate([this](const ItemType& InItem) { return SearchBoxFilter->PassesFilter(InItem); })
190 Если (SearchBoxFilter->PassesFilter(Object))
192   Вызывает FilteredItems.Add(Object)
195 Если (ChildPassesFilter)
197   Вызывает FilteredItems.AddUnique(Object)
198   Объявляет — constexpr bool bInShouldExpandItem = true;
199   Вызывает TreeView->SetItemExpansion(Object, bInShouldExpandItem)
```

<a id="sym-897927"></a>

## SSearchableTreeView::ConstructRow::__anon0d720ebe0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 185 · function

```
SSearchableTreeView::ConstructRow::__anon0d720ebe0202(const ItemType& InItem)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this]
186 Возвращает SearchBoxFilter->PassesFilter(InItem)
```

<a id="sym-897928"></a>

## SSearchableTreeView::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 204 · function

```
void SSearchableTreeView::OnSelectionChanged(ItemType SelectedObject,ESelectInfo::Type SelectInfo)
```

AST · строки 204–218

```
206 Если (SelectInfo != ESelectInfo::OnNavigation && SelectedObject)
208   Если (IsSelectable.IsBound() && IsSelectable.Execute(SelectedObject))
210     Вызывает OnItemSelected.ExecuteIfBound(SelectedObject, GetParent(SelectedObject))
211     Вызывает TreeView->ClearSelection()
213   Иначе
215     Вызывает TreeView->SetItemExpansion(SelectedObject, !TreeView->IsItemExpanded(SelectedObject))
```

<a id="sym-897929"></a>

## SSearchableTreeView::OnMouseClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 221 · function

```
void SSearchableTreeView::OnMouseClick(ItemType SelectedObject)
```

AST · строки 221–233

```
224 Если (TreeView->GetNumItemsSelected() == 1 && SelectedObject)
226   Объявляет — TArray<ItemType> SelectedObjects;
227   Вызывает TreeView->GetSelectedItems(SelectedObjects)
228   Если (SelectedObject == SelectedObjects[0])
230     Вызывает TreeView->SetItemExpansion(SelectedObject, false)
```

<a id="sym-897930"></a>

## SSearchableTreeView::TransformElementToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 236 · function

```
void SSearchableTreeView::TransformElementToString(ItemType InObject,TArray<FString> & OutStrings)
```

AST · строки 236–239

```
238 Вызывает OutStrings.Add(OnGetDisplayName.Execute(InObject).ToString())
```

<a id="sym-897931"></a>

## SSearchableTreeView::GetFilterHighlightText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 242 · function

```
FText SSearchableTreeView::GetFilterHighlightText() const
```

Возвращает результат SearchBoxFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает SearchBoxFilter->GetRawFilterText()
```

<a id="sym-897932"></a>

## SSearchableTreeView::OnKeyDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 248 · function

```
FReply SSearchableTreeView::OnKeyDown(const FGeometry &,const FKeyEvent & KeyEvent)
```

AST · строки 248–270

```
250 Если (KeyEvent.GetKey() == EKeys::Escape)
252   Вызывает FSlateApplication::Get().DismissAllMenus()
253   Возвращает FReply::Handled()
255 Иначе
255   Если (KeyEvent.GetKey() == EKeys::Enter)
257     Если (FilteredItems.Num() > 0)
259       Объявляет — TArray<ItemType> SelectedObjects;
260       Вызывает TreeView->GetSelectedItems(SelectedObjects)
261       Если (SelectedObjects.Num() == 1)
263         Вызывает OnSelectionChanged(SelectedObjects[0], ESelectInfo::Type::Direct)
266     Возвращает FReply::Handled()
269 Возвращает FReply::Unhandled()
```

<a id="sym-897933"></a>

## SSearchableTreeView::GetParent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/SSearchableTreeView.h, строка 272 · function

```
ItemType SSearchableTreeView::GetParent(const ItemType & InItem)
```

AST · строки 272–292

```
274 Если (Items)
276   Перебор — for (const ItemType& Item : *Items)
278     Объявляет — TArray<ItemType> Children;
279     Вызывает OnGetChildrenDelegate.ExecuteIfBound(Item, Children)
281     Перебор — for (const ItemType& Child : Children)
283       Если (Child == InItem)
285         Возвращает Item
291 Возвращает ItemType()
```

<a id="sym-897934"></a>

## FRCSignatureActionColumn::FRCSignatureActionColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 14 · function

```
FRCSignatureActionColumn::FRCSignatureActionColumn(const TAttribute<bool> & InLiveMode)
```

AST · строки 14–17

```
15 Инициализирует — : LiveMode(InLiveMode)
16 Пустое тело функции.
```

<a id="sym-897935"></a>

## FRCSignatureActionColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 19 · function

```
FName FRCSignatureActionColumn::GetColumnId() const
```

Возвращает результат TEXT с аргументами "FRCSignatureActionColumn". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("FRCSignatureActionColumn")
```

<a id="sym-897936"></a>

## FRCSignatureActionColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 24 · function

```
bool FRCSignatureActionColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-897937"></a>

## FRCSignatureActionColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 29 · function

```
SHeaderRow::FColumn::FArguments FRCSignatureActionColumn::ConstructHeaderRowColumn()
```

AST · строки 29–34

```
31 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("DisplayName", "Actions"))
```

<a id="sym-897938"></a>

## FRCSignatureActionColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 36 · function

```
TSharedRef<SWidget> FRCSignatureActionColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 36–42

```
38 Возвращает SNew(SRCSignatureActionBox, InItem.ToSharedRef(), InRow) .LiveMode(LiveMode) .ActionTypesSource(&ActionTypes) .OnRefreshActionTypes(this, &FRCSignatureActionColumn::RefreshActionTypes)
```

<a id="sym-897939"></a>

## FRCSignatureActionColumn::RefreshActionTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.cpp, строка 44 · function

```
void FRCSignatureActionColumn::RefreshActionTypes(const TSharedRef<FRCSignatureTreeFieldItem> & InFieldItem)
```

AST · строки 44–89

```
46 Вызывает ActionTypes.Reset()
48 Если (!UObjectInitialized())
50   Завершает вызов без значения
53 Объявляет — const FRCSignatureField* Field = InFieldItem->FindField();
54 Если (!Field)
56   Завершает вызов без значения
59 Объявляет — const FName HiddenMetaData(TEXT("Hidden"));
61 Перебор — for (UScriptStruct* ScriptStruct : TObjectRange<UScriptStruct>())
63   Если (ScriptStruct->HasMetaData(HiddenMetaData))
65     Переходит к следующей итерации — continue;
68   Если (ScriptStruct->IsChildOf(TBaseStructure<FRCSignatureAction>::Get()))
71     Объявляет — TInstancedStruct<FRCSignatureAction> Instance;
72     Вызывает Instance.InitializeAsScriptStruct(ScriptStruct, /*StructMemory*/nullptr)
74     Объявляет — const FRCSignatureAction& Action = Instance.Get();
76     Если (!Action.IsSupported(*Field))
78       Переходит к следующей итерации — continue;
81     Объявляет — TSharedRef<FRCSignatureActionType> ActionType = MakeShared<FRCSignatureActionType>();
82     Записывает в ActionType->Type значение ScriptStruct
83     Записывает в ActionType->Title значение ScriptStruct->GetDisplayNameText()
84     Записывает в ActionType->Icon значение Action.GetIcon()
86     Вызывает ActionTypes.Add(MoveTemp(ActionType))
```

<a id="sym-897940"></a>

## FRCSignatureActionColumn::FRCSignatureActionColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 13 · prototype

```
FRCSignatureActionColumn::FRCSignatureActionColumn(const TAttribute<bool> & InLiveMode)
```

[Разбор связанной реализации](symbols-0898.md#sym-897934)

<a id="sym-897941"></a>

## FRCSignatureActionColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 17 · prototype

```
FName FRCSignatureActionColumn::GetColumnId() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897935)

Комментарий исходника

```
~ Begin IRCSignatureColumn
```

<a id="sym-897942"></a>

## FRCSignatureActionColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 18 · prototype

```
bool FRCSignatureActionColumn::ShouldShowColumnByDefault() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897936)

<a id="sym-897943"></a>

## FRCSignatureActionColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 19 · prototype

```
SHeaderRow::FColumn::FArguments FRCSignatureActionColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0898.md#sym-897937)

<a id="sym-897944"></a>

## FRCSignatureActionColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 20 · prototype

```
TSharedRef<SWidget> FRCSignatureActionColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

[Разбор связанной реализации](symbols-0898.md#sym-897938)

<a id="sym-897945"></a>

## FRCSignatureActionColumn::RefreshActionTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/RCSignatureActionColumn.h, строка 23 · prototype

```
void FRCSignatureActionColumn::RefreshActionTypes(const TSharedRef<FRCSignatureTreeFieldItem> & InFieldItem)
```

[Разбор связанной реализации](symbols-0898.md#sym-897939)

<a id="sym-897946"></a>

## SRCSignatureAction::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 12 · function

```
void SRCSignatureAction::Construct(const FArguments & InArgs,const TSharedRef<FRCSignatureTreeActionItem> & InActionItem)
```

AST · строки 12–27

```
14 Записывает в ActionItemWeak значение InActionItem
15 Записывает в CheckBoxStyle значение &FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(TEXT("SlimToolBar")).ToggleButton
17 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SRCSignatureAction::GetBackgroundBrush) .Padding(5.f, 4.f) [ SAssignNew(ActionImage, SRCSignatureActionIcon) .ActionIcon(InActionItem->GetIcon()) ] ]
```

<a id="sym-897947"></a>

## SRCSignatureAction::OnMouseButtonDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 29 · function

```
FReply SRCSignatureAction::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 29–43

```
31 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
33   Вызывает SetPressed(true)
35   Объявляет — TSharedRef<SRCSignatureAction> This = SharedThis(this);
37   Возвращает FReply::Handled() .DetectDrag(This, InMouseEvent.GetEffectingButton()) .CaptureMouse(This) .SetUserFocus(This, EFocusCause::Mouse)
42 Возвращает FReply::Unhandled()
```

<a id="sym-897948"></a>

## SRCSignatureAction::OnMouseButtonUp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 45 · function

```
FReply SRCSignatureAction::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 45–85

```
47 Объявляет — FReply Reply = FReply::Unhandled();
49 Если (IsPressed() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
51   Вызывает SetPressed(false)
53   Объявляет — bool bEventOverButton = IsHovered();
54   Если (!bEventOverButton && InMouseEvent.IsTouchEvent())
56     Записывает в bEventOverButton значение InGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition())
59   Если (bEventOverButton && HasMouseCapture())
61     Если (TSharedPtr<FRCSignatureTreeActionItem> ActionItem = ActionItemWeak.Pin())
63       Объявляет — bool bShouldSelect = true;
65       Объявляет — const bool bIsMultiSelection = InMouseEvent.IsControlDown();
68       Если (bIsMultiSelection && ActionItem->IsSelected())
70         Записывает в bShouldSelect значение false
73       Вызывает ActionItem->SetSelected(bShouldSelect, bIsMultiSelection)
75     Записывает в Reply значение FReply::Handled()
79 Если (HasMouseCapture())
81   Вызывает Reply.ReleaseMouseCapture()
84 Возвращает Reply
```

<a id="sym-897949"></a>

## SRCSignatureAction::OnMouseCaptureLost

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 87 · function

```
void SRCSignatureAction::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

Передаёт управление SetPressed с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SetPressed(false)
```

<a id="sym-897950"></a>

## SRCSignatureAction::IsPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 92 · function

```
bool SRCSignatureAction::IsPressed() const
```

AST · строки 92–95

```
94 Возвращает bIsPressed
```

<a id="sym-897951"></a>

## SRCSignatureAction::SetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 97 · function

```
void SRCSignatureAction::SetPressed(bool bInPressed)
```

Выполняет присваивание bIsPressed из bInPressed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в bIsPressed значение bInPressed
```

<a id="sym-897952"></a>

## SRCSignatureAction::GetBackgroundBrush

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.cpp, строка 102 · function

```
const FSlateBrush * SRCSignatureAction::GetBackgroundBrush() const
```

AST · строки 102–127

```
104 Вызывает check(CheckBoxStyle)
106 Объявляет — TSharedPtr<FRCSignatureTreeActionItem> ActionItem = ActionItemWeak.Pin();
108 Объявляет — const bool bIsSelected = ActionItem.IsValid() && ActionItem->IsSelected();
110 Если (IsPressed())
112   Возвращает bIsSelected ? &CheckBoxStyle->CheckedPressedImage : &CheckBoxStyle->UncheckedPressedImage
117 Если (IsHovered())
119   Возвращает bIsSelected ? &CheckBoxStyle->CheckedHoveredImage : &CheckBoxStyle->UncheckedHoveredImage
124 Возвращает bIsSelected ? &CheckBoxStyle->CheckedImage : &CheckBoxStyle->UncheckedImage
```

<a id="sym-897953"></a>

## SRCSignatureAction::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 14 · function

```
SRCSignatureAction::SLATE_BEGIN_ARGS(SRCSignatureAction)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-897954"></a>

## SRCSignatureAction::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 15 · prototype

```
SRCSignatureAction::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-897955"></a>

## SRCSignatureAction::OnMouseButtonDown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 21 · prototype

```
FReply SRCSignatureAction::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897947)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-897956"></a>

## SRCSignatureAction::OnMouseButtonUp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 22 · prototype

```
FReply SRCSignatureAction::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897948)

<a id="sym-897957"></a>

## SRCSignatureAction::OnMouseCaptureLost

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 23 · prototype

```
void SRCSignatureAction::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-897949)

<a id="sym-897958"></a>

## SRCSignatureAction::IsPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 27 · prototype

```
bool SRCSignatureAction::IsPressed() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897950)

<a id="sym-897959"></a>

## SRCSignatureAction::SetPressed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 28 · prototype

```
void SRCSignatureAction::SetPressed(bool bInPressed)
```

[Разбор связанной реализации](symbols-0898.md#sym-897951)

<a id="sym-897960"></a>

## SRCSignatureAction::GetBackgroundBrush

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureAction.h, строка 30 · prototype

```
const FSlateBrush * SRCSignatureAction::GetBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897952)

<a id="sym-897961"></a>

## SRCSignatureActionBox::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 18 · function

```
void SRCSignatureActionBox::Construct(const FArguments & InArgs,const TSharedRef<FRCSignatureTreeItemBase> & InItem,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 18–52

```
20 Записывает в ItemWeak значение InItem
21 Записывает в LiveMode значение InArgs._LiveMode
22 Записывает в OnRefreshActionTypes значение InArgs._OnRefreshActionTypes
24 Записывает в IsHovered значение TAttribute<bool>(InRow, &SRCSignatureRow::IsHovered)
25 Записывает в IsSelected значение TAttribute<bool>(InRow, &SRCSignatureRow::IsSelected)
27 Записывает в ActionTypesComboBox значение SNew(SComboBox<TSharedPtr<FRCSignatureActionType>>) .IsEnabled(this, &SRCSignatureActionBox::CanAddAction) .Visibility(this, &SRCSignatureActionBox::GetAddActionVisibility) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("SimpleComboBox")) .OptionsSource(InArgs.GetActionTypesSource()) .OnComboBoxOpening(this, &SRCSignatureActionBox::OnComboBoxOpening) .OnGenerateWidget(this, &SRCSignatureActionBox::GenerateActionTypeWidget) .OnSelectionChanged(this, &SRCSignatureActionBox::OnActionTypeSelected) .ContentPadding(0) .HasDownArrow(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .DesiredSizeOverride(FVector2D(SRCSignatureActionIcon::IconSize)) ]
43 Операция — ChildSlot [ SAssignNew(ActionListBox, SScrollBox) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarThickness(FVector2D(2.f)) ]
51 Вызывает Refresh()
```

<a id="sym-897962"></a>

## SRCSignatureActionBox::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 54 · function

```
void SRCSignatureActionBox::Refresh()
```

AST · строки 54–95

```
56 Вызывает ActionListBox->ClearChildren()
58 Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
59 Если (!Item.IsValid())
61   Завершает вызов без значения
64 Объявляет — TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = Item->MutableCast<FRCSignatureTreeFieldItem>();
65 Если (!FieldItem.IsValid())
67   Завершает вызов без значения
71 Вызывает FieldItem->RebuildChildren()
73 Объявляет — TConstArrayView<TSharedPtr<FRCSignatureTreeItemBase>> FieldChildren = Item->GetChildren();
75 Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& FieldChild : FieldChildren)
77   Объявляет — TSharedPtr<FRCSignatureTreeActionItem> ActionItem = FieldChild->MutableCast<FRCSignatureTreeActionItem>();
78   Если (!ActionItem.IsValid())
80     Переходит к следующей итерации — continue;
83   Операция — ActionListBox->AddSlot() .Padding(0.f, 1.f) [ SNew(SRCSignatureAction, ActionItem.ToSharedRef()) ]
91 Операция — ActionListBox->AddSlot() [ ActionTypesComboBox.ToSharedRef() ]
```

<a id="sym-897963"></a>

## SRCSignatureActionBox::OnComboBoxOpening

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 97 · function

```
void SRCSignatureActionBox::OnComboBoxOpening()
```

AST · строки 97–117

```
99 Если (!OnRefreshActionTypes.IsBound())
101   Завершает вызов без значения
104 Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
105 Если (!Item.IsValid())
107   Завершает вызов без значения
110 Объявляет — TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = Item->MutableCast<FRCSignatureTreeFieldItem>();
111 Если (!FieldItem.IsValid())
113   Завершает вызов без значения
116 Вызывает OnRefreshActionTypes.Execute(FieldItem.ToSharedRef())
```

<a id="sym-897964"></a>

## SRCSignatureActionBox::CanAddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 119 · function

```
bool SRCSignatureActionBox::CanAddAction() const
```

AST · строки 119–123

```
121 Объявляет — const bool bIsLive = LiveMode.Get(false);
122 Возвращает !bIsLive
```

<a id="sym-897965"></a>

## SRCSignatureActionBox::GetAddActionVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 125 · function

```
EVisibility SRCSignatureActionBox::GetAddActionVisibility() const
```

AST · строки 125–143

```
127 Если (!CanAddAction())
129   Возвращает EVisibility::Collapsed
132 Если (ActionTypesComboBox->IsOpen())
134   Возвращает EVisibility::Visible
137 Если (IsSelected.Get(false) || IsHovered.Get(false))
139   Возвращает EVisibility::Visible
142 Возвращает EVisibility::Collapsed
```

<a id="sym-897966"></a>

## SRCSignatureActionBox::GenerateActionTypeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 145 · function

```
TSharedRef<SWidget> SRCSignatureActionBox::GenerateActionTypeWidget(TSharedPtr<FRCSignatureActionType> InActionType)
```

AST · строки 145–173

```
147 Вызывает check(InActionType.IsValid())
148 Возвращает SNew(SBox) .WidthOverride(200.f) .Padding(0.f, 5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SRCSignatureActionIcon) .ActionIcon(InActionType->Icon) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InActionType->Title) .Justification(ETextJustify::Left) ] ]
```

<a id="sym-897967"></a>

## SRCSignatureActionBox::OnActionTypeSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.cpp, строка 175 · function

```
void SRCSignatureActionBox::OnActionTypeSelected(TSharedPtr<FRCSignatureActionType> InActionType,ESelectInfo::Type InSelectType)
```

AST · строки 175–197

```
177 Если (!InActionType.IsValid() || !ensure(InActionType->Type))
179   Завершает вызов без значения
182 Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
183 Если (!Item.IsValid())
185   Завершает вызов без значения
188 Объявляет — TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = Item->MutableCast<FRCSignatureTreeFieldItem>();
189 Если (!FieldItem.IsValid())
191   Завершает вызов без значения
194 Вызывает FieldItem->AddAction(InActionType->Type)
195 Вызывает ActionTypesComboBox->ClearSelection()
196 Вызывает Refresh()
```

<a id="sym-897968"></a>

## SRCSignatureActionBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 20 · function

```
SRCSignatureActionBox::SLATE_BEGIN_ARGS(SRCSignatureActionBox)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-897969"></a>

## SRCSignatureActionBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 21 · prototype

```
SRCSignatureActionBox::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-897970"></a>

## SRCSignatureActionBox::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 29 · prototype

```
void SRCSignatureActionBox::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897962)

<a id="sym-897971"></a>

## SRCSignatureActionBox::OnComboBoxOpening

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 31 · prototype

```
void SRCSignatureActionBox::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0898.md#sym-897963)

<a id="sym-897972"></a>

## SRCSignatureActionBox::CanAddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 33 · prototype

```
bool SRCSignatureActionBox::CanAddAction() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897964)

<a id="sym-897973"></a>

## SRCSignatureActionBox::GetAddActionVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 35 · prototype

```
EVisibility SRCSignatureActionBox::GetAddActionVisibility() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897965)

<a id="sym-897974"></a>

## SRCSignatureActionBox::GenerateActionTypeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 37 · prototype

```
TSharedRef<SWidget> SRCSignatureActionBox::GenerateActionTypeWidget(TSharedPtr<FRCSignatureActionType> InActionType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897966)

<a id="sym-897975"></a>

## SRCSignatureActionBox::OnActionTypeSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionBox.h, строка 39 · prototype

```
void SRCSignatureActionBox::OnActionTypeSelected(TSharedPtr<FRCSignatureActionType> InActionType,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-0898.md#sym-897967)

<a id="sym-897976"></a>

## UE::RemoteControlUI::Private::GetActionIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.cpp, строка 10 · function

```
FSlateIcon UE::RemoteControlUI::Private::GetActionIcon(const FRCSignatureActionIcon & In)
```

Возвращает результат FSlateIcon с аргументами In.StyleSetName, In.StyleName, NAME_None, In.OverlayStyleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FSlateIcon(In.StyleSetName, In.StyleName, NAME_None, In.OverlayStyleName)
```

<a id="sym-897977"></a>

## SRCSignatureActionIcon::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.cpp, строка 16 · function

```
void SRCSignatureActionIcon::Construct(const FArguments & InArgs)
```

AST · строки 16–27

```
18 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(LayeredImage, SLayeredImage) .DesiredSizeOverride(FVector2D(SRCSignatureActionIcon::IconSize)) ]
26 Вызывает SetActionIcon(InArgs._ActionIcon)
```

<a id="sym-897978"></a>

## SRCSignatureActionIcon::SetActionIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.cpp, строка 29 · function

```
void SRCSignatureActionIcon::SetActionIcon(const FRCSignatureActionIcon & InActionIcon)
```

AST · строки 29–47

```
31 Объявляет — const FSlateIcon Icon = UE::RemoteControlUI::Private::GetActionIcon(InActionIcon);
33 Вызывает LayeredImage->RemoveAllLayers()
36 Вызывает LayeredImage->SetImage(Icon.GetIcon())
37 Вызывает LayeredImage->SetLayerColor(0, InActionIcon.BaseColor)
40 Если (const FSlateBrush* OverlayIcon = Icon.GetOverlayIcon())
42   Вызывает LayeredImage->AddLayer(OverlayIcon)
45   Вызывает LayeredImage->SetLayerColor(1, InActionIcon.OverlayColor.Get(InActionIcon.BaseColor))
```

<a id="sym-897979"></a>

## SRCSignatureActionIcon::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.h, строка 13 · function

```
SRCSignatureActionIcon::SLATE_BEGIN_ARGS(SRCSignatureActionIcon)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-897980"></a>

## SRCSignatureActionIcon::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.h, строка 14 · prototype

```
SRCSignatureActionIcon::SLATE_ARGUMENT(FRCSignatureActionIcon,ActionIcon)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-897981"></a>

## SRCSignatureActionIcon::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.h, строка 19 · prototype

```
void SRCSignatureActionIcon::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0898.md#sym-897977)

<a id="sym-897982"></a>

## SRCSignatureActionIcon::SetActionIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Actions/SRCSignatureActionIcon.h, строка 21 · prototype

```
void SRCSignatureActionIcon::SetActionIcon(const FRCSignatureActionIcon & InActionIcon)
```

[Разбор связанной реализации](symbols-0898.md#sym-897978)

<a id="sym-897983"></a>

## FRCSignatureDescriptionColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.cpp, строка 8 · function

```
FName FRCSignatureDescriptionColumn::GetColumnId() const
```

Возвращает результат TEXT с аргументами "FRCSignatureDescriptionColumn". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает TEXT("FRCSignatureDescriptionColumn")
```

<a id="sym-897984"></a>

## FRCSignatureDescriptionColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.cpp, строка 13 · function

```
bool FRCSignatureDescriptionColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–16

```
15 Возвращает false
```

<a id="sym-897985"></a>

## FRCSignatureDescriptionColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.cpp, строка 18 · function

```
SHeaderRow::FColumn::FArguments FRCSignatureDescriptionColumn::ConstructHeaderRowColumn()
```

AST · строки 18–23

```
20 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("DisplayName", "Description"))
```

<a id="sym-897986"></a>

## FRCSignatureDescriptionColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.cpp, строка 25 · function

```
TSharedRef<SWidget> FRCSignatureDescriptionColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 25–30

```
29 Возвращает SNew(SRCSignatureDescription, InItem.ToSharedRef())
```

<a id="sym-897987"></a>

## FRCSignatureDescriptionColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.h, строка 10 · prototype

```
FName FRCSignatureDescriptionColumn::GetColumnId() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897983)

Комментарий исходника

```
~ Begin IRCSignatureColumn
```

<a id="sym-897988"></a>

## FRCSignatureDescriptionColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.h, строка 11 · prototype

```
bool FRCSignatureDescriptionColumn::ShouldShowColumnByDefault() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897984)

<a id="sym-897989"></a>

## FRCSignatureDescriptionColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.h, строка 12 · prototype

```
SHeaderRow::FColumn::FArguments FRCSignatureDescriptionColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0898.md#sym-897985)

<a id="sym-897990"></a>

## FRCSignatureDescriptionColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/RCSignatureDescriptionColumn.h, строка 13 · prototype

```
TSharedRef<SWidget> FRCSignatureDescriptionColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

[Разбор связанной реализации](symbols-0898.md#sym-897986)

<a id="sym-897991"></a>

## SRCSignatureDescription::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/SRCSignatureDescription.cpp, строка 7 · function

```
void SRCSignatureDescription::Construct(const FArguments & InArgs,const TSharedRef<FRCSignatureTreeItemBase> & InItem)
```

AST · строки 7–19

```
9 Записывает в ItemWeak значение InItem
11 Операция — ChildSlot .VAlign(VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SRCSignatureDescription::GetDescription) .Justification(ETextJustify::Left) ]
```

<a id="sym-897992"></a>

## SRCSignatureDescription::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/SRCSignatureDescription.cpp, строка 21 · function

```
FText SRCSignatureDescription::GetDescription() const
```

AST · строки 21–29

```
23 Если (!CachedDescription.IsSet())
25   Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
26   Записывает в CachedDescription значение Item.IsValid() ? Item->GetDescription() : FText::GetEmpty()
28 Возвращает *CachedDescription
```

<a id="sym-897993"></a>

## SRCSignatureDescription::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/SRCSignatureDescription.h, строка 12 · function

```
SRCSignatureDescription::SLATE_BEGIN_ARGS(SRCSignatureDescription)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-897994"></a>

## SRCSignatureDescription::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/SRCSignatureDescription.h, строка 13 · prototype

```
SRCSignatureDescription::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-897995"></a>

## SRCSignatureDescription::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Description/SRCSignatureDescription.h, строка 18 · prototype

```
FText SRCSignatureDescription::GetDescription() const
```

[Разбор связанной реализации](symbols-0898.md#sym-897992)

<a id="sym-897996"></a>

## SRCSignatureDetails::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 16 · function

```
void SRCSignatureDetails::Construct(const FArguments & InArgs,URCSignatureRegistry * InSignatureRegistry,const TSharedRef<FRCSignatureTreeItemSelection> & InSelection)
```

AST · строки 16–37

```
18 Записывает в SignatureRegistryWeak значение InSignatureRegistry
19 Записывает в SelectionWeak значение InSelection
21 Вызывает InSelection->OnSelectionChanged().AddSP(this, &SRCSignatureDetails::Refresh)
23 Объявляет — FDetailsViewArgs DetailsViewArgs;
24 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
25 Записывает в DetailsViewArgs.NotifyHook значение this
27 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Записывает в StructDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, FStructureDetailsViewArgs(), /*StructOnScope*/nullptr)
29 Вызывает StructDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &SRCSignatureDetails::OnFinishedChangingProperties)
31 Операция — ChildSlot [ StructDetailsView->GetWidget().ToSharedRef() ]
36 Вызывает Refresh()
```

<a id="sym-897997"></a>

## SRCSignatureDetails::~SRCSignatureDetails

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 39 · function

```
SRCSignatureDetails::~SRCSignatureDetails()
```

AST · строки 39–45

```
41 Если (TSharedPtr<FRCSignatureTreeItemSelection> Selection = SelectionWeak.Pin())
43   Вызывает Selection->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-897998"></a>

## SRCSignatureDetails::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 47 · function

```
void SRCSignatureDetails::Refresh()
```

AST · строки 47–57

```
49 Объявляет — TSharedRef<FStructOnScopeStructureDataProvider> StructProvider = MakeShared<FStructOnScopeStructureDataProvider>();
51 Объявляет — TArray<TSharedPtr<FStructOnScope>> StructOnScopes;
52 Вызывает GatherStructOnScopes(StructOnScopes, ViewedItems)
54 Вызывает StructProvider->SetStructData(StructOnScopes)
56 Вызывает StructDetailsView->SetStructureProvider(StructProvider)
```

<a id="sym-897999"></a>

## SRCSignatureDetails::GatherStructOnScopes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 59 · function

```
void SRCSignatureDetails::GatherStructOnScopes(TArray<TSharedPtr<FStructOnScope>> & OutStructOnScopes,TArray<TWeakPtr<FRCSignatureTreeItemBase>> & OutItems) const
```

AST · строки 59–92

```
61 Вызывает OutStructOnScopes.Reset()
62 Вызывает OutItems.Reset()
64 Объявляет — TSharedPtr<FRCSignatureTreeItemSelection> Selection = SelectionWeak.Pin();
65 Если (!Selection.IsValid())
67   Завершает вызов без значения
70 Объявляет — TConstArrayView<TWeakPtr<FRCSignatureTreeItemBase>> SelectedItems = Selection->GetSelectedItemsView();
72 Вызывает OutStructOnScopes.Reserve(SelectedItems.Num())
73 Вызывает OutItems.Reserve(SelectedItems.Num())
75 Перебор — for (const TWeakPtr<FRCSignatureTreeItemBase>& SelectedItemWeak : SelectedItems)
77   Объявляет — TSharedPtr<FRCSignatureTreeItemBase> SelectedItem = SelectedItemWeak.Pin();
78   Если (!SelectedItem.IsValid())
80     Переходит к следующей итерации — continue;
83   Объявляет — TSharedPtr<FStructOnScope> StructOnScope = SelectedItem->MakeSelectionStruct();
84   Если (!StructOnScope.IsValid())
86     Переходит к следующей итерации — continue;
89   Вызывает OutStructOnScopes.Add(MoveTemp(StructOnScope))
90   Вызывает OutItems.Add(SelectedItem)
```

<a id="sym-898000"></a>

## SRCSignatureDetails::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 94 · function

```
void SRCSignatureDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InChangeEvent)
```

Передаёт управление CurrentTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–98

```
97 Вызывает CurrentTransaction.Reset()
```

